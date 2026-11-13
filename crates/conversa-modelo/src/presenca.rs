//! A presença (≈ K `core/model` `Presenca.kt`; doc 01 §15.1):
//! - **a dos contatos:** ativo, ausente ou offline, e o "visto por último". Vem da lista (`GET
//!   /contatos/presenca`) e de cada WS 60 ([`PresencaContato::do_status`], 2.15);
//! - **a minha:** o WS 63 que o app manda ([`MinhaPresenca::de`], 2.16), com a janela, a sessão do
//!   Windows, a conversa aberta e o tempo parado.

use std::time::Duration;

use time::OffsetDateTime;

/// Sem teclado nem mouse por isso, a pessoa está parada: ausente para os outros, ainda com a
/// conversa aberta (o `TEMPO_OCIOSO_MS` do web, `17c49a4`; o `TEMPO_PARADO_MS` do Kotlin).
pub const TEMPO_PARADO: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EstadoPresenca {
    Ativo,
    Ausente,
    Offline,
}

impl EstadoPresenca {
    /// O texto do servidor (`ativo`, `ausente`, `offline`); outro valor = `None`.
    pub fn de(texto: &str) -> Option<Self> {
        match texto {
            "ativo" => Some(Self::Ativo),
            "ausente" => Some(Self::Ausente),
            "offline" => Some(Self::Offline),
            _ => None,
        }
    }
}

/// O estado de um contato. `visto_em` vem `None` quando a pessoa esconde.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PresencaContato {
    pub estado: EstadoPresenca,
    pub visto_em: Option<OffsetDateTime>,
}

impl PresencaContato {
    /// O WS 60 (≈ K `PresencaRepositorio.tratar`): o `estado` do servidor e, sem ele (servidor
    /// antigo) ou com outro texto, o `online`. O "visto por último" só vem quando muda: sem ele,
    /// fica o do `anterior` (como o web e o Kotlin).
    pub fn do_status(
        estado: Option<&str>,
        online: bool,
        visto_em: Option<OffsetDateTime>,
        anterior: Option<&PresencaContato>,
    ) -> Self {
        let estado = estado.and_then(EstadoPresenca::de).unwrap_or(if online {
            EstadoPresenca::Ativo
        } else {
            EstadoPresenca::Offline
        });
        Self {
            estado,
            visto_em: visto_em.or(anterior.and_then(|a| a.visto_em)),
        }
    }
}

/// Onde o app está, para a minha presença (2.16, DSK-34).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SituacaoDoApp {
    /// A janela está à mostra: nem minimizada nem escondida na bandeja. Coberta por outra janela
    /// ainda conta como à mostra (como a aba visível do web).
    pub janela_a_mostra: bool,
    /// A sessão do Windows está bloqueada (Win+L).
    pub sessao_bloqueada: bool,
    /// A conversa aberta na tela (com várias janelas, a da janela ativa: E4, Etapa 9).
    pub conversa_aberta: Option<i64>,
}

impl Default for SituacaoDoApp {
    /// A janela aparece ao abrir o app, sem conversa aberta.
    fn default() -> Self {
        Self {
            janela_a_mostra: true,
            sessao_bloqueada: false,
            conversa_aberta: None,
        }
    }
}

/// A minha presença, o WS 63 `{ativo, conversa_id}` (PRE-02).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MinhaPresenca {
    pub ativo: bool,
    pub conversa_id: Option<i64>,
}

impl MinhaPresenca {
    /// A regra do web e do Kotlin: ativo com o app à mostra (a janela, com a sessão desbloqueada)
    /// e em uso; a conversa aberta enquanto o app está à mostra, mesmo parado. Escondido ou
    /// bloqueado, a conversa vai `null` (servidor `331083b`: sem o `null`, a pessoa fica "nesta
    /// conversa" o dia todo). Só a aberta: o servidor não confere (S22).
    pub fn de(situacao: &SituacaoDoApp, parado: bool) -> Self {
        let a_mostra = situacao.janela_a_mostra && !situacao.sessao_bloqueada;
        Self {
            ativo: a_mostra && !parado,
            conversa_id: situacao.conversa_aberta.filter(|_| a_mostra),
        }
    }
}

#[cfg(test)]
mod testes {
    use time::macros::datetime;

    use super::*;

    #[test]
    fn a_minha_presenca_pela_janela_pela_sessao_e_pelo_parado() {
        let na_conversa = SituacaoDoApp {
            conversa_aberta: Some(42),
            ..SituacaoDoApp::default()
        };
        let presenca = |ativo, conversa_id| MinhaPresenca { ativo, conversa_id };
        assert_eq!(MinhaPresenca::de(&na_conversa, false), presenca(true, Some(42)));
        assert_eq!(
            MinhaPresenca::de(&na_conversa, true),
            presenca(false, Some(42)),
            "parado à mostra: ausente, ainda na conversa"
        );
        let minimizada = SituacaoDoApp {
            janela_a_mostra: false,
            ..na_conversa
        };
        let bloqueada = SituacaoDoApp {
            sessao_bloqueada: true,
            ..na_conversa
        };
        for situacao in [minimizada, bloqueada] {
            for parado in [false, true] {
                assert_eq!(
                    MinhaPresenca::de(&situacao, parado),
                    presenca(false, None),
                    "{situacao:?} parado={parado}"
                );
            }
        }
        assert_eq!(
            MinhaPresenca::de(&SituacaoDoApp::default(), false),
            presenca(true, None),
            "o começo: à mostra, sem conversa"
        );
    }

    #[test]
    fn o_60_usa_o_estado_e_sem_ele_o_online() {
        let ativo = PresencaContato::do_status(Some("ausente"), true, None, None);
        assert_eq!(ativo.estado, EstadoPresenca::Ausente, "o estado vence o online");
        let antigo = PresencaContato::do_status(None, true, None, None);
        assert_eq!(antigo.estado, EstadoPresenca::Ativo, "servidor antigo, online");
        let saiu = PresencaContato::do_status(None, false, None, None);
        assert_eq!(saiu.estado, EstadoPresenca::Offline, "servidor antigo, offline");
        let outro = PresencaContato::do_status(Some("ocupado"), false, None, None);
        assert_eq!(
            outro.estado,
            EstadoPresenca::Offline,
            "texto que não se conhece: o online"
        );
    }

    #[test]
    fn o_visto_por_ultimo_so_muda_quando_vem() {
        let antes = datetime!(2026-10-15 10:00 UTC);
        let depois = datetime!(2026-10-15 11:30 UTC);
        let anterior = PresencaContato {
            estado: EstadoPresenca::Offline,
            visto_em: Some(antes),
        };
        let sem = PresencaContato::do_status(Some("ativo"), true, None, Some(&anterior));
        assert_eq!(sem.visto_em, Some(antes), "sem o visto_em, fica o anterior");
        let com = PresencaContato::do_status(Some("offline"), false, Some(depois), Some(&anterior));
        assert_eq!(com.visto_em, Some(depois));
        let primeiro = PresencaContato::do_status(Some("ativo"), true, None, None);
        assert_eq!(primeiro.visto_em, None);
    }

    #[test]
    fn os_textos_do_servidor() {
        assert_eq!(EstadoPresenca::de("ativo"), Some(EstadoPresenca::Ativo));
        assert_eq!(EstadoPresenca::de("ausente"), Some(EstadoPresenca::Ausente));
        assert_eq!(EstadoPresenca::de("offline"), Some(EstadoPresenca::Offline));
        assert_eq!(EstadoPresenca::de("Ativo"), None, "como o Kotlin: o texto exato");
        assert_eq!(EstadoPresenca::de(""), None);
    }
}
