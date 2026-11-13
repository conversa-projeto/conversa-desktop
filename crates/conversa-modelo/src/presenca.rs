//! A presença (≈ K `core/model` `Presenca.kt`; doc 01 §15.1):
//! - **a dos contatos:** ativo, ausente ou offline, e o "visto por último". Vem da lista (`GET
//!   /contatos/presenca`) e de cada WS 60 ([`PresencaContato::do_status`], 2.15);
//! - **a minha:** o WS 63 que o app manda ([`MinhaPresenca::de`], 2.16), com a janela, a sessão do
//!   Windows, a conversa aberta e o tempo parado;
//! - **o subtítulo da conversa direta** ([`subtitulo_presenca`], 2.21; W `ChatHeader.vue`): "nesta
//!   conversa", "ativo agora", "ausente" e o "visto por último".

use std::time::Duration;

use time::{OffsetDateTime, UtcOffset};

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

/// Um "visto por último …" (≈ K `VistoPorUltimo`): sozinho (offline) ou depois do "ausente" e do
/// "nesta conversa" (" · "). A data e a hora já vão no fuso local, em pt-BR.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VistoPorUltimo {
    /// "visto por último hoje às HH:MM".
    Hoje { hora: String },
    /// "visto por último ontem às HH:MM".
    Ontem { hora: String },
    /// "visto por último em dd/MM às HH:MM" (`dd/MM/aaaa` se não for deste ano).
    Em { data: String, hora: String },
}

/// O subtítulo da conversa direta, na ordem do web (`ChatHeader.vue`; ≈ K `SubtituloPresenca`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubtituloPresenca {
    /// A outra pessoa está com esta conversa aberta; ausente, vem também o "visto por último"
    /// (web `17c49a4`).
    NestaConversa(Option<VistoPorUltimo>),
    AtivoAgora,
    /// "ausente", com o "visto por último" quando se sabe (web `17c49a4`).
    Ausente(Option<VistoPorUltimo>),
    /// Offline, com o "visto por último".
    Visto(VistoPorUltimo),
    /// Offline sem o "visto por último" (ou escondido), ou sem presença: nada.
    Nenhum,
}

/// O subtítulo da direta com a pessoa de `presenca` (`None`: offline). `fuso` dá o deslocamento
/// local de cada instante (o do sistema no app, `conversa_registro::fuso_local`): o "visto por
/// último" vai no fuso do dia em que foi, e o "hoje" no de `agora`.
pub fn subtitulo_presenca(
    presenca: Option<&PresencaContato>,
    nesta_conversa: bool,
    agora: OffsetDateTime,
    fuso: impl Fn(OffsetDateTime) -> UtcOffset,
) -> SubtituloPresenca {
    let visto = presenca
        .and_then(|p| p.visto_em)
        .map(|visto| visto_por_ultimo(visto, agora, &fuso));
    let ausente = presenca.is_some_and(|p| p.estado == EstadoPresenca::Ausente);
    if nesta_conversa {
        // Ativa na conversa: só "nesta conversa", mesmo com o visto de uma saída anterior.
        return SubtituloPresenca::NestaConversa(visto.filter(|_| ausente));
    }
    match presenca.map(|p| p.estado) {
        Some(EstadoPresenca::Ativo) => SubtituloPresenca::AtivoAgora,
        Some(EstadoPresenca::Ausente) => SubtituloPresenca::Ausente(visto),
        _ => visto.map_or(SubtituloPresenca::Nenhum, SubtituloPresenca::Visto),
    }
}

/// O "visto por último" de `visto`, pela **data** local dele e a de `agora` (como o Kotlin).
fn visto_por_ultimo(
    visto: OffsetDateTime,
    agora: OffsetDateTime,
    fuso: &impl Fn(OffsetDateTime) -> UtcOffset,
) -> VistoPorUltimo {
    let momento = visto.to_offset(fuso(visto));
    let hoje = agora.to_offset(fuso(agora)).date();
    let dia = momento.date();
    let hora = format!("{:02}:{:02}", momento.hour(), momento.minute());
    if dia == hoje {
        VistoPorUltimo::Hoje { hora }
    } else if hoje.previous_day() == Some(dia) {
        VistoPorUltimo::Ontem { hora }
    } else {
        let dia_e_mes = format!("{:02}/{:02}", dia.day(), u8::from(dia.month()));
        let data = if dia.year() == hoje.year() {
            dia_e_mes
        } else {
            format!("{dia_e_mes}/{}", dia.year())
        };
        VistoPorUltimo::Em { data, hora }
    }
}

#[cfg(test)]
mod testes {
    use time::macros::{datetime, offset};

    use super::*;

    /// São Paulo (sem horário de verão desde 2019), como o teste do Kotlin.
    fn sao_paulo(_: OffsetDateTime) -> UtcOffset {
        offset!(-3)
    }

    /// 12:00 em São Paulo.
    const AGORA: OffsetDateTime = datetime!(2026-10-15 15:00 UTC);

    fn contato(estado: EstadoPresenca, visto_em: Option<OffsetDateTime>) -> PresencaContato {
        PresencaContato { estado, visto_em }
    }

    #[test]
    fn nesta_conversa_vem_antes_do_estado_e_depois_ativo_e_ausente() {
        let ativo = contato(EstadoPresenca::Ativo, None);
        assert_eq!(
            subtitulo_presenca(Some(&ativo), true, AGORA, sao_paulo),
            SubtituloPresenca::NestaConversa(None)
        );
        assert_eq!(
            subtitulo_presenca(Some(&ativo), false, AGORA, sao_paulo),
            SubtituloPresenca::AtivoAgora
        );
        assert_eq!(
            subtitulo_presenca(Some(&contato(EstadoPresenca::Ausente, None)), false, AGORA, sao_paulo),
            SubtituloPresenca::Ausente(None)
        );
    }

    #[test]
    fn ausente_e_nesta_conversa_com_a_pessoa_ausente_levam_o_visto_por_ultimo() {
        // 11:05 em São Paulo.
        let visto = Some(datetime!(2026-10-15 14:05 UTC));
        let hoje = VistoPorUltimo::Hoje { hora: "11:05".into() };
        let ausente = contato(EstadoPresenca::Ausente, visto);
        assert_eq!(
            subtitulo_presenca(Some(&ausente), false, AGORA, sao_paulo),
            SubtituloPresenca::Ausente(Some(hoje.clone()))
        );
        assert_eq!(
            subtitulo_presenca(Some(&ausente), true, AGORA, sao_paulo),
            SubtituloPresenca::NestaConversa(Some(hoje))
        );
        assert_eq!(
            subtitulo_presenca(Some(&contato(EstadoPresenca::Ativo, visto)), true, AGORA, sao_paulo),
            SubtituloPresenca::NestaConversa(None),
            "ativa na conversa: só \"nesta conversa\", mesmo com o visto de uma saída anterior"
        );
    }

    #[test]
    fn offline_mostra_o_visto_por_ultimo_de_hoje_de_ontem_e_com_a_data_no_fuso_local() {
        let visto = |instante| {
            subtitulo_presenca(
                Some(&contato(EstadoPresenca::Offline, Some(instante))),
                false,
                AGORA,
                sao_paulo,
            )
        };
        let hora = |h: &str| h.to_string();
        assert_eq!(
            visto(datetime!(2026-10-15 13:05 UTC)),
            SubtituloPresenca::Visto(VistoPorUltimo::Hoje { hora: hora("10:05") })
        );
        assert_eq!(
            visto(datetime!(2026-10-15 01:30 UTC)),
            SubtituloPresenca::Visto(VistoPorUltimo::Ontem { hora: hora("22:30") }),
            "01:30 UTC do dia 15 ainda é dia 14 em São Paulo: ontem"
        );
        assert_eq!(
            visto(datetime!(2026-10-10 12:00 UTC)),
            SubtituloPresenca::Visto(VistoPorUltimo::Em {
                data: "10/10".into(),
                hora: hora("09:00")
            })
        );
        assert_eq!(
            visto(datetime!(2025-12-31 12:00 UTC)),
            SubtituloPresenca::Visto(VistoPorUltimo::Em {
                data: "31/12/2025".into(),
                hora: hora("09:00")
            })
        );
        // 22:00 do dia 15 em São Paulo já é dia 16 em UTC: o "hoje" é o daqui.
        let noite = datetime!(2026-10-16 01:00 UTC);
        let offline = contato(EstadoPresenca::Offline, Some(datetime!(2026-10-15 13:05 UTC)));
        assert_eq!(
            subtitulo_presenca(Some(&offline), false, noite, sao_paulo),
            SubtituloPresenca::Visto(VistoPorUltimo::Hoje { hora: hora("10:05") })
        );
    }

    #[test]
    fn o_visto_por_ultimo_vai_no_fuso_do_dia_em_que_foi() {
        // Um fuso com horário de verão até o dia 14 (-02) e sem ele depois (-03).
        let com_verao = |instante: OffsetDateTime| {
            if instante < datetime!(2026-10-14 03:00 UTC) {
                offset!(-2)
            } else {
                offset!(-3)
            }
        };
        let offline = contato(EstadoPresenca::Offline, Some(datetime!(2026-10-13 12:00 UTC)));
        assert_eq!(
            subtitulo_presenca(Some(&offline), false, AGORA, com_verao),
            SubtituloPresenca::Visto(VistoPorUltimo::Em {
                data: "13/10".into(),
                hora: "10:00".into()
            }),
            "o do dia 13 com o -02 daquele dia"
        );
        // 02:30 UTC do dia 15 é 23:30 do dia 14 no -03 de hoje.
        let ontem = contato(EstadoPresenca::Offline, Some(datetime!(2026-10-15 02:30 UTC)));
        assert_eq!(
            subtitulo_presenca(Some(&ontem), false, AGORA, com_verao),
            SubtituloPresenca::Visto(VistoPorUltimo::Ontem { hora: "23:30".into() })
        );
    }

    #[test]
    fn offline_sem_visto_por_ultimo_ou_sem_presenca_nao_mostra_nada() {
        assert_eq!(
            subtitulo_presenca(Some(&contato(EstadoPresenca::Offline, None)), false, AGORA, sao_paulo),
            SubtituloPresenca::Nenhum
        );
        assert_eq!(
            subtitulo_presenca(None, false, AGORA, sao_paulo),
            SubtituloPresenca::Nenhum
        );
        assert_eq!(
            subtitulo_presenca(None, true, AGORA, sao_paulo),
            SubtituloPresenca::NestaConversa(None),
            "sem presença, mas na conversa"
        );
    }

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
