//! Agendar mensagem e as agendadas que ainda não saíram (TODO 7.24, FC-514, ENV-13, ENV-14,
//! MSG-17; ≈ K `core/model` `Agendamento.kt`; W `components/AgendarMensagemModal.vue`,
//! `components/MensagensAgendadasModal.vue` e o `agendadasAtivas` de `stores/chat.ts`; doc 01
//! §10.8):
//!
//! - **a sugestão** ao abrir o "Agendar mensagem": amanhã às 08:00 ([`sugestao_agendamento`]);
//! - **o intervalo** aceito: de 5 minutos a 1 ano no futuro, como o web e o servidor
//!   ([`validar_agendamento`]);
//! - **o `visivel_em`** do `PUT /mensagem`, em ISO UTC, como o `toISOString` do web
//!   ([`visivel_em_iso`]);
//! - **as agendadas fora do chat** até a hora, na ordem do horário ([`separar_agendadas`]; 🆕 web
//!   `7322e83`: elas ficam no relógio ao lado do microfone);
//! - **o prazo** da lista "Mensagens agendadas": "hoje 18:00", "amanhã 08:30", "12/10 18:00" ou,
//!   em outro ano, "05/01/2027 08:00" ([`quando_prazo`], o `formatarPrazo` do web).
//!
//! As datas chegam em UTC; o fuso é de quem chama (`fuso`, o `conversa_registro::fuso_local` na
//! tela, um fixo nos testes), como no [`crate::historico_chamadas`].

use time::{Date, Duration, Month, OffsetDateTime, PrimitiveDateTime, Time, UtcOffset};

use crate::mensagem::Mensagem;

/// O mínimo de antecedência do envio agendado (o web e o servidor, doc 01 §10.8).
pub const ANTECEDENCIA_MINIMA: Duration = Duration::minutes(5);

/// Por que o horário escolhido não vale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroAgendamento {
    /// Menos de 5 minutos no futuro (ou no passado).
    MuitoCedo,
    /// Mais de 1 ano no futuro.
    MuitoLonge,
}

/// O instante de `quando`, um dia e uma hora no fuso local (o fuso de perto dele: a troca de
/// horário de verão é de madrugada).
pub fn instante_local(quando: PrimitiveDateTime, fuso: impl Fn(OffsetDateTime) -> UtcOffset) -> OffsetDateTime {
    quando.assume_offset(fuso(quando.assume_utc()))
}

/// A sugestão ao abrir o "Agendar mensagem" (W `watch(aberta)`; K `sugestaoAgendamento`): amanhã,
/// no fuso local, às 08:00.
pub fn sugestao_agendamento(agora: OffsetDateTime, fuso: impl Fn(OffsetDateTime) -> UtcOffset) -> PrimitiveDateTime {
    let hoje = agora.to_offset(fuso(agora)).date();
    let amanha = hoje.next_day().unwrap_or(hoje);
    PrimitiveDateTime::new(amanha, oito_horas())
}

fn oito_horas() -> Time {
    Time::from_hms(8, 0, 0).unwrap_or(Time::MIDNIGHT)
}

/// O horário `quando` (no fuso local) vale para agendar em `agora`: pelo menos 5 minutos no futuro
/// e no máximo 1 ano (o ano do calendário local, como o `setFullYear` do web; o 29 de fevereiro
/// vira 28). `None`: vale.
pub fn validar_agendamento(
    quando: PrimitiveDateTime,
    agora: OffsetDateTime,
    fuso: impl Fn(OffsetDateTime) -> UtcOffset,
) -> Option<ErroAgendamento> {
    let instante = instante_local(quando, &fuso);
    if instante < agora + ANTECEDENCIA_MINIMA {
        Some(ErroAgendamento::MuitoCedo)
    } else if instante > daqui_a_um_ano(agora, &fuso) {
        Some(ErroAgendamento::MuitoLonge)
    } else {
        None
    }
}

/// `agora` mais um ano no calendário local.
fn daqui_a_um_ano(agora: OffsetDateTime, fuso: impl Fn(OffsetDateTime) -> UtcOffset) -> OffsetDateTime {
    let local = agora.to_offset(fuso(agora));
    let ano = local.year().saturating_add(1);
    local
        .replace_year(ano)
        .or_else(|_| local.replace_day(28).and_then(|dia| dia.replace_year(ano)))
        .unwrap_or(local + Duration::days(365))
}

/// O `visivel_em` do `PUT /mensagem` (doc 01 §10.8): ISO-8601 em UTC, cortado no minuto (o servidor
/// corta também), como o `toISOString` do web: `2026-10-09T11:00:00.000Z`.
pub fn visivel_em_iso(instante: OffsetDateTime) -> String {
    let utc = instante.to_offset(UtcOffset::UTC);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:00.000Z",
        utc.year(),
        u8::from(utc.month()),
        utc.day(),
        utc.hour(),
        utc.minute()
    )
}

/// A data do campo "Data" (ISO, `2026-10-24`, a do `DateEdit` do Aylis) e a hora do campo "Hora"
/// (`08:00`, a do `TimeEdit`) juntas. Um dos dois vazio ou fora do formato: `None` (o "Agendar"
/// fica desligado, como o `:disabled` do web).
pub fn ler_data_e_hora(data: &str, hora: &str) -> Option<PrimitiveDateTime> {
    let mut partes = data.trim().splitn(3, '-');
    let ano: i32 = partes.next()?.parse().ok()?;
    let mes: u8 = partes.next()?.parse().ok()?;
    let dia: u8 = partes.next()?.parse().ok()?;
    let data = Date::from_calendar_date(ano, Month::try_from(mes).ok()?, dia).ok()?;
    let mut partes = hora.trim().splitn(3, ':');
    let horas: u8 = partes.next()?.parse().ok()?;
    let minutos: u8 = partes.next()?.parse().ok()?;
    let hora = Time::from_hms(horas, minutos, 0).ok()?;
    Some(PrimitiveDateTime::new(data, hora))
}

/// A data no formato do campo "Data" (ISO, `2026-10-24`).
pub fn data_do_campo(quando: PrimitiveDateTime) -> String {
    format!(
        "{:04}-{:02}-{:02}",
        quando.year(),
        u8::from(quando.month()),
        quando.day()
    )
}

/// A hora no formato do campo "Hora" (`08:00`).
pub fn hora_do_campo(quando: PrimitiveDateTime) -> String {
    format!("{:02}:{:02}", quando.hour(), quando.minute())
}

/// A agendada que ainda não saiu em `agora` (K `agendadaFutura`; W `agendadasAtivas`): o
/// `visivel_em` depois de agora. Na hora exata, já saiu. A que falhou fica no chat, com o
/// "Reenviar" e o "Apagar" da bolha (o servidor a recusou: ninguém vai mandá-la na hora).
pub fn agendada_futura(mensagem: &Mensagem, agora: OffsetDateTime) -> bool {
    !mensagem.falhou && mensagem.visivel_em.is_some_and(|visivel| visivel > agora)
}

/// O chat sem as agendadas e, à parte, as agendadas.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MensagensSeparadas {
    /// Na ordem em que vieram.
    pub visiveis: Vec<Mensagem>,
    /// Na ordem do horário de saída (a mais próxima primeiro; o id desempata).
    pub agendadas: Vec<Mensagem>,
}

impl MensagensSeparadas {
    /// Quando a próxima agendada sai (e entra no chat).
    pub fn proxima_saida(&self) -> Option<OffsetDateTime> {
        self.agendadas.first().and_then(|m| m.visivel_em)
    }
}

/// Separa as agendadas que ainda não saíram em `agora` (K `separarAgendadas`; W
/// `idsAgendadasAtivas`, fora do `MessageList`): elas ficam no relógio ao lado do microfone até a
/// hora, e então entram no chat.
pub fn separar_agendadas(mensagens: &[Mensagem], agora: OffsetDateTime) -> MensagensSeparadas {
    let (mut agendadas, visiveis): (Vec<Mensagem>, Vec<Mensagem>) =
        mensagens.iter().cloned().partition(|m| agendada_futura(m, agora));
    agendadas.sort_by_key(|m| (m.visivel_em, m.id));
    MensagensSeparadas { visiveis, agendadas }
}

/// O dia do prazo, sem a palavra (o "hoje"/"amanhã" é da tela, traduzido).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiaPrazo {
    Hoje,
    Amanha,
    Outro,
}

/// O prazo da lista "Mensagens agendadas" (W `formatarPrazo`; K `quandoPrazo`): hoje e amanhã só
/// com a hora (`18:00`); outro dia, `12/10 18:00`; outro ano, `05/01/2027 08:00`.
pub fn quando_prazo(
    instante: OffsetDateTime,
    agora: OffsetDateTime,
    fuso: impl Fn(OffsetDateTime) -> UtcOffset,
) -> (DiaPrazo, String) {
    let local = instante.to_offset(fuso(instante));
    let hoje = agora.to_offset(fuso(agora)).date();
    let hora = format!("{:02}:{:02}", local.hour(), local.minute());
    if local.date() == hoje {
        (DiaPrazo::Hoje, hora)
    } else if hoje.next_day() == Some(local.date()) {
        (DiaPrazo::Amanha, hora)
    } else if local.year() == hoje.year() {
        (
            DiaPrazo::Outro,
            format!("{:02}/{:02} {hora}", local.day(), u8::from(local.month())),
        )
    } else {
        (
            DiaPrazo::Outro,
            format!(
                "{:02}/{:02}/{:04} {hora}",
                local.day(),
                u8::from(local.month()),
                local.year()
            ),
        )
    }
}

#[cfg(test)]
mod testes {
    use time::macros::{datetime, offset};

    use super::*;

    /// 12:00 em São Paulo (os testes do `AgendamentoTest.kt`).
    const AGORA: OffsetDateTime = datetime!(2026-10-08 15:00 UTC);

    fn sao_paulo(_: OffsetDateTime) -> UtcOffset {
        offset!(-3)
    }

    fn mensagem(id: i64, visivel_em: Option<OffsetDateTime>) -> Mensagem {
        Mensagem {
            id,
            remetente_id: 1,
            remetente: "Ana".into(),
            conversa_id: 1,
            inserida: AGORA,
            visivel_em,
            excluida_em: None,
            referencia: None,
            recebida: false,
            visualizada: false,
            reproduzida: false,
            conteudos: Vec::new(),
            reacoes: Vec::new(),
            enviando: false,
            falhou: false,
            postagem: None,
            confirmacao: None,
            postagem_id: None,
            pastas: Vec::new(),
        }
    }

    #[test]
    fn a_sugestao_e_amanha_as_8h_no_fuso_local() {
        assert_eq!(sugestao_agendamento(AGORA, sao_paulo), datetime!(2026-10-09 8:00));
        // 23:30 em São Paulo já é o dia seguinte em UTC: o "amanhã" é o do fuso local.
        assert_eq!(
            sugestao_agendamento(datetime!(2026-10-09 02:30 UTC), sao_paulo),
            datetime!(2026-10-09 8:00)
        );
    }

    #[test]
    fn no_minimo_5_minutos_e_no_maximo_1_ano() {
        let validar = |quando| validar_agendamento(quando, AGORA, sao_paulo);
        assert_eq!(validar(datetime!(2026-10-08 12:04)), Some(ErroAgendamento::MuitoCedo));
        assert_eq!(validar(datetime!(2026-10-08 12:05)), None);
        assert_eq!(validar(datetime!(2026-10-07 18:00)), Some(ErroAgendamento::MuitoCedo));
        assert_eq!(validar(datetime!(2027-10-08 12:00)), None);
        assert_eq!(validar(datetime!(2027-10-08 12:01)), Some(ErroAgendamento::MuitoLonge));
    }

    #[test]
    fn um_ano_depois_de_29_de_fevereiro_e_28_de_fevereiro() {
        let agora = datetime!(2028-02-29 15:00 UTC);
        assert_eq!(validar_agendamento(datetime!(2029-02-28 12:00), agora, sao_paulo), None);
        assert_eq!(
            validar_agendamento(datetime!(2029-02-28 12:01), agora, sao_paulo),
            Some(ErroAgendamento::MuitoLonge)
        );
    }

    #[test]
    fn o_visivel_em_vai_em_utc_cortado_no_minuto_como_o_do_web() {
        let quando = instante_local(datetime!(2026-10-09 8:00), sao_paulo);
        assert_eq!(visivel_em_iso(quando), "2026-10-09T11:00:00.000Z");
        assert_eq!(
            visivel_em_iso(datetime!(2026-12-31 22:30:59 -3)),
            "2027-01-01T01:30:00.000Z"
        );
    }

    #[test]
    fn os_campos_de_data_e_hora_vao_e_voltam() {
        let quando = datetime!(2026-10-09 8:05);
        assert_eq!(data_do_campo(quando), "2026-10-09");
        assert_eq!(hora_do_campo(quando), "08:05");
        assert_eq!(ler_data_e_hora("2026-10-09", "08:05"), Some(quando));
        assert_eq!(ler_data_e_hora("", "08:05"), None);
        assert_eq!(ler_data_e_hora("2026-10-09", ""), None);
        assert_eq!(ler_data_e_hora("2026-02-30", "08:05"), None);
        assert_eq!(ler_data_e_hora("2026-10-09", "24:00"), None);
    }

    #[test]
    fn prazo_hoje_amanha_com_a_data_e_com_o_ano_se_for_outro() {
        let prazo = |instante| quando_prazo(instante, AGORA, sao_paulo);
        assert_eq!(prazo(datetime!(2026-10-08 21:00 UTC)), (DiaPrazo::Hoje, "18:00".into()));
        assert_eq!(
            prazo(datetime!(2026-10-09 11:30 UTC)),
            (DiaPrazo::Amanha, "08:30".into())
        );
        assert_eq!(
            prazo(datetime!(2026-10-12 21:00 UTC)),
            (DiaPrazo::Outro, "12/10 18:00".into())
        );
        assert_eq!(
            prazo(datetime!(2027-01-05 11:00 UTC)),
            (DiaPrazo::Outro, "05/01/2027 08:00".into())
        );
    }

    #[test]
    fn as_agendadas_saem_do_chat_em_ordem_de_horario_e_voltam_na_hora_exata() {
        let depois = mensagem(2, Some(AGORA + Duration::seconds(120)));
        let antes = mensagem(3, Some(AGORA + Duration::seconds(60)));
        let normal = mensagem(4, None);
        let ja_saiu = mensagem(5, Some(AGORA));

        let separadas = separar_agendadas(&[depois, normal, antes.clone(), ja_saiu], AGORA);

        let ids = |lista: &[Mensagem]| lista.iter().map(|m| m.id).collect::<Vec<_>>();
        assert_eq!(ids(&separadas.visiveis), [4, 5]);
        assert_eq!(ids(&separadas.agendadas), [3, 2]);
        assert_eq!(separadas.proxima_saida(), Some(AGORA + Duration::seconds(60)));
        let na_hora = separar_agendadas(&[antes], AGORA + Duration::seconds(60));
        assert!(na_hora.agendadas.is_empty());
        assert_eq!(na_hora.proxima_saida(), None);
    }

    #[test]
    fn a_agendada_que_falhou_fica_no_chat_com_o_reenviar() {
        let mut falhou = mensagem(-7, Some(AGORA + Duration::hours(1)));
        falhou.falhou = true;
        let saindo = Mensagem {
            enviando: true,
            ..mensagem(-8, Some(AGORA + Duration::hours(2)))
        };

        let separadas = separar_agendadas(&[falhou, saindo], AGORA);

        assert_eq!(separadas.visiveis.iter().map(|m| m.id).collect::<Vec<_>>(), [-7]);
        assert_eq!(separadas.agendadas.iter().map(|m| m.id).collect::<Vec<_>>(), [-8]);
    }
}
