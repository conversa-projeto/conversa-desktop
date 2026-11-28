//! As impressões dos certificados fixados (registro `2026-11-28-60`; a regra está no
//! `conversa_rede::certificado_local`), nas preferências deste computador
//! (`Preferencias::certificados_fixados`), por host. Sem as preferências, só na memória.

use std::sync::Arc;

use conversa_rede::certificado_local::{ImpressoesGuardadas, ImpressoesNaMemoria, chave_do_host};
use conversa_sessao::PreferenciasStore;

/// As impressões nas preferências.
#[derive(Debug)]
pub struct ImpressoesNasPreferencias {
    preferencias: Arc<PreferenciasStore>,
}

impl ImpressoesNasPreferencias {
    pub fn new(preferencias: Arc<PreferenciasStore>) -> Self {
        Self { preferencias }
    }
}

impl ImpressoesGuardadas for ImpressoesNasPreferencias {
    fn impressao(&self, host: &str) -> Option<String> {
        self.preferencias
            .ler()
            .certificados_fixados
            .get(&chave_do_host(host))
            .cloned()
    }

    fn guardar(&self, host: &str, impressao: &str) {
        let (chave, impressao) = (chave_do_host(host), impressao.to_owned());
        if let Err(erro) = self.preferencias.alterar(|p| {
            p.certificados_fixados.insert(chave, impressao);
        }) {
            tracing::warn!(%erro, servidor = host, "a impressão do certificado não foi gravada");
        }
    }

    fn esquecer(&self, host: &str) {
        let chave = chave_do_host(host);
        if let Err(erro) = self.preferencias.alterar(|p| {
            p.certificados_fixados.remove(&chave);
        }) {
            tracing::warn!(%erro, servidor = host, "a impressão do certificado não foi esquecida");
        }
    }
}

/// As do núcleo: nas preferências, se houver; senão, na memória.
pub(crate) fn impressoes(preferencias: Option<&Arc<PreferenciasStore>>) -> Arc<dyn ImpressoesGuardadas> {
    match preferencias {
        Some(preferencias) => Arc::new(ImpressoesNasPreferencias::new(Arc::clone(preferencias))),
        None => Arc::new(ImpressoesNaMemoria::default()),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn guarda_le_e_esquece_nas_preferencias_por_host() {
        let pasta = tempfile::tempdir().expect("pasta");
        let caminho = pasta.path().join("preferencias.json");
        let store = Arc::new(PreferenciasStore::abrir(caminho.clone()).expect("preferências"));
        let impressoes = ImpressoesNasPreferencias::new(Arc::clone(&store));
        impressoes.guardar("[::1]", "AA:BB");
        impressoes.guardar("Servidor.LAN", "CC:DD");
        assert_eq!(impressoes.impressao("::1").as_deref(), Some("AA:BB"));
        // Sobrevive a reabrir o arquivo.
        let de_novo = ImpressoesNasPreferencias::new(Arc::new(PreferenciasStore::abrir(caminho).expect("de novo")));
        assert_eq!(de_novo.impressao("servidor.lan").as_deref(), Some("CC:DD"));
        impressoes.esquecer("::1");
        assert_eq!(impressoes.impressao("[::1]"), None);
        assert_eq!(impressoes.impressao("servidor.lan").as_deref(), Some("CC:DD"));
    }
}
