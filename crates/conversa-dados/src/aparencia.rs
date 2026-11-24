//! O tema escolhido (TODO 8.13, FC-805, CFG-02, DSK-13; ≈ K `core/data`
//! `preferencias/PreferenciasRepositorio.kt`, o `tema`): a escolha da aba Aparência › Tema, guardada
//! nas preferências deste computador (`Preferencias::tema`, com as chaves do Kotlin), para todas as
//! contas. Quem aplica nas janelas e escuta o Windows é o app; o padrão é o claro
//! ([`PreferenciaTema`]).
//!
//! Como a barra oculta (2.30): a escolha vale na hora, e a gravação, fora da thread da tela, leva o
//! valor de quando grava (o último clique ganha).

use std::sync::Arc;

use conversa_modelo::aparencia::PreferenciaTema;
use conversa_sessao::PreferenciasStore;
use tokio::runtime::Handle;

use crate::Estado;

/// O tema escolhido e a gravação dele.
#[derive(Clone)]
pub struct AparenciaRepositorio {
    preferencias: Option<Arc<PreferenciasStore>>,
    rt: Handle,
    tema: Arc<Estado<PreferenciaTema>>,
}

impl AparenciaRepositorio {
    /// Lê o tema guardado (sem as preferências, ou sem a chave, o padrão).
    pub fn new(preferencias: Option<Arc<PreferenciasStore>>, rt: Handle) -> Self {
        let guardado = preferencias.as_ref().and_then(|p| p.ler().tema);
        let tema = PreferenciaTema::de(guardado.as_deref());
        Self {
            preferencias,
            rt,
            tema: Arc::new(Estado::new(tema)),
        }
    }

    /// O tema escolhido agora.
    pub fn tema(&self) -> PreferenciaTema {
        self.tema.atual()
    }

    /// Troca o tema. Vale na hora; o mesmo de agora não grava. A gravação vai às preferências
    /// fora da thread de quem chama, com o tema de quando grava.
    pub fn definir(&self, tema: PreferenciaTema) {
        if !self.tema.definir(tema) {
            return;
        }
        let Some(preferencias) = self.preferencias.clone() else {
            return;
        };
        let atual = Arc::clone(&self.tema);
        self.rt.spawn_blocking(move || {
            let tema = atual.atual();
            if let Err(erro) = preferencias.alterar(|p| p.tema = Some(tema.chave().to_owned())) {
                tracing::warn!(%erro, tema = tema.chave(), "o tema não foi guardado: ele volta ao de antes na próxima abertura");
            }
        });
    }
}
