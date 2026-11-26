//! A privacidade da própria conta (TODO 8.16, FC-810, CFG-09; ≈ K `core/model` `Privacidade.kt` e
//! o `PrivacidadeTela.kt`; W `components/ConfiguracaoPrivacidade.vue`): as três chaves do servidor
//! (`GET /usuario/privacidade`, `PATCH /usuario` só com a que mudou) e quando cada uma deixa mudar.

/// As três chaves, como o servidor guarda (o padrão é o do servidor: o visto e a conversa à mostra,
/// sem aparecer offline).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Privacidade {
    pub mostrar_visto_em: bool,
    pub mostrar_na_conversa: bool,
    pub aparecer_offline: bool,
}

impl Default for Privacidade {
    fn default() -> Self {
        Self {
            mostrar_visto_em: true,
            mostrar_na_conversa: true,
            aparecer_offline: false,
        }
    }
}

/// Uma das três chaves, na ordem e com os textos do web.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpcaoPrivacidade {
    /// "Aparecer offline"
    AparecerOffline,
    /// "Mostrar o visto por último"
    MostrarVisto,
    /// "Mostrar quando estou na conversa"
    MostrarNaConversa,
}

impl OpcaoPrivacidade {
    /// Todas, na ordem da tela.
    pub const TODAS: [Self; 3] = [Self::AparecerOffline, Self::MostrarVisto, Self::MostrarNaConversa];
}

impl Privacidade {
    /// O valor da chave.
    pub fn valor(&self, opcao: OpcaoPrivacidade) -> bool {
        match opcao {
            OpcaoPrivacidade::AparecerOffline => self.aparecer_offline,
            OpcaoPrivacidade::MostrarVisto => self.mostrar_visto_em,
            OpcaoPrivacidade::MostrarNaConversa => self.mostrar_na_conversa,
        }
    }

    /// A mesma privacidade com a chave mudada.
    pub fn com(mut self, opcao: OpcaoPrivacidade, valor: bool) -> Self {
        match opcao {
            OpcaoPrivacidade::AparecerOffline => self.aparecer_offline = valor,
            OpcaoPrivacidade::MostrarVisto => self.mostrar_visto_em = valor,
            OpcaoPrivacidade::MostrarNaConversa => self.mostrar_na_conversa = valor,
        }
        self
    }

    /// A chave deixa mudar agora (o `disabled` do web): com a permissão `privacidade`, sem um
    /// salvar no meio e, aparecendo offline, só o próprio "Aparecer offline" (as outras duas não
    /// valem).
    pub fn pode_mudar(&self, opcao: OpcaoPrivacidade, com_permissao: bool, salvando: bool) -> bool {
        com_permissao && !salvando && (opcao == OpcaoPrivacidade::AparecerOffline || !self.aparecer_offline)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_padrao_e_o_do_servidor_e_a_chave_muda_sozinha() {
        let padrao = Privacidade::default();
        assert!(padrao.mostrar_visto_em && padrao.mostrar_na_conversa && !padrao.aparecer_offline);
        let offline = padrao.com(OpcaoPrivacidade::AparecerOffline, true);
        assert_eq!(
            offline,
            Privacidade {
                aparecer_offline: true,
                ..padrao
            }
        );
        for opcao in OpcaoPrivacidade::TODAS {
            assert!(!padrao.com(opcao, false).valor(opcao));
            assert!(padrao.com(opcao, true).valor(opcao));
        }
    }

    #[test]
    fn aparecendo_offline_so_o_offline_muda_e_sem_permissao_nada() {
        let normal = Privacidade::default();
        let offline = normal.com(OpcaoPrivacidade::AparecerOffline, true);
        for opcao in OpcaoPrivacidade::TODAS {
            assert!(normal.pode_mudar(opcao, true, false), "{opcao:?} muda");
            assert!(
                !normal.pode_mudar(opcao, false, false),
                "sem a permissão, {opcao:?} não muda"
            );
            assert!(!normal.pode_mudar(opcao, true, true), "salvando, {opcao:?} espera");
        }
        assert!(offline.pode_mudar(OpcaoPrivacidade::AparecerOffline, true, false));
        assert!(!offline.pode_mudar(OpcaoPrivacidade::MostrarVisto, true, false));
        assert!(!offline.pode_mudar(OpcaoPrivacidade::MostrarNaConversa, true, false));
    }
}
