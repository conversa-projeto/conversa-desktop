//! As regras do "não perturbe" (TODO 5.10, FC-614, DSK-07; doc 07 D15), sem relógio nem disco:
//!
//! - **o modo do app**, ligado por um prazo do item "Não perturbe" do menu da bandeja (o web não
//!   tem o modo: os prazos são deste app, os curtos e o "até as 8h" da manhã seguinte);
//! - **o estado do Windows** ([`Atencao`], o `SHQueryUserNotificationState`): o "não incomodar",
//!   o modo de apresentação e o app em tela cheia também calam o app. A sessão bloqueada
//!   (`Ausente`) não cala: a pessoa pode estar perto, e a mensagem toca como no web;
//! - **a decisão** ([`silencio`]): calado, sem toast e sem som de mensagem. A chamada recebida
//!   (Etapa 6) no silêncio é escolha da pessoa ([`ChamadaNoSilencio`]): tocar (o padrão) ou só
//!   piscar a barra de tarefas.

use time::{Duration, OffsetDateTime, Time, UtcOffset};

use crate::sistema::Atencao;

/// A hora do "até as 8h", na hora local.
pub const HORA_DO_FIM_DA_NOITE: Time = match Time::from_hms(8, 0, 0) {
    Ok(hora) => hora,
    Err(_) => Time::MIDNIGHT,
};

/// Os prazos do "Não perturbe" do menu da bandeja.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PrazoDoNaoPerturbe {
    MeiaHora,
    UmaHora,
    DuasHoras,
    /// Até as 8h da manhã (a próxima, na hora local): a noite.
    AteAsOito,
}

impl PrazoDoNaoPerturbe {
    /// Todos, na ordem do menu.
    pub const TODOS: [Self; 4] = [Self::MeiaHora, Self::UmaHora, Self::DuasHoras, Self::AteAsOito];

    /// Quando o modo ligado `agora` acaba (o "até as 8h" no `fuso` local: as próximas 8h, hoje
    /// se ainda é madrugada, amanhã depois delas).
    pub fn fim(self, agora: OffsetDateTime, fuso: UtcOffset) -> OffsetDateTime {
        match self {
            Self::MeiaHora => agora + Duration::minutes(30),
            Self::UmaHora => agora + Duration::hours(1),
            Self::DuasHoras => agora + Duration::hours(2),
            Self::AteAsOito => {
                let local = agora.to_offset(fuso);
                let hoje = local.date().with_time(HORA_DO_FIM_DA_NOITE).assume_offset(fuso);
                if hoje > agora {
                    return hoje;
                }
                match local.date().next_day() {
                    Some(amanha) => amanha.with_time(HORA_DO_FIM_DA_NOITE).assume_offset(fuso),
                    None => agora + Duration::days(1),
                }
            }
        }
    }
}

/// Por que o app está calado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotivoDoSilencio {
    /// O "Não perturbe" do app, até o fim do prazo.
    DoApp { ate: OffsetDateTime },
    /// O Windows: o "não incomodar", a apresentação ou a tela cheia.
    DoWindows(Atencao),
}

impl MotivoDoSilencio {
    /// O nome no registro do app.
    pub fn nome(self) -> &'static str {
        match self {
            Self::DoApp { .. } => "o não perturbe do app",
            Self::DoWindows(Atencao::NaoPerturbe) => "o não incomodar do Windows",
            Self::DoWindows(Atencao::Apresentacao) => "a apresentação do Windows",
            Self::DoWindows(Atencao::TelaCheia) => "um app em tela cheia",
            Self::DoWindows(_) => "o Windows",
        }
    }
}

/// **A decisão:** se o app está calado `agora` (sem toast e sem som de mensagem), pelo modo do app
/// ligado até `modo_ate` ou pela `atencao` do Windows. O modo vence (o prazo diz até quando); o
/// prazo que acabou não cala mais (o modo volta sozinho, sem ninguém desligar).
pub fn silencio(modo_ate: Option<OffsetDateTime>, atencao: Atencao, agora: OffsetDateTime) -> Option<MotivoDoSilencio> {
    if let Some(ate) = modo_ate.filter(|&ate| agora < ate) {
        return Some(MotivoDoSilencio::DoApp { ate });
    }
    match atencao {
        Atencao::NaoPerturbe | Atencao::Apresentacao | Atencao::TelaCheia => Some(MotivoDoSilencio::DoWindows(atencao)),
        Atencao::Livre | Atencao::Ausente => None,
    }
}

/// A chamada recebida no silêncio (a escolha da pessoa; a tela é da Etapa 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChamadaNoSilencio {
    /// Toca como sempre (o padrão: a chamada é urgente, como as prioritárias do Windows).
    #[default]
    Tocar,
    /// Só pisca a barra de tarefas, sem o toque.
    SoPiscar,
}

/// O que a chamada recebida faz agora (Etapa 6; o piscar é o `piscar_pela_chamada` da 5.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AvisoDaChamada {
    /// O toque e o piscar.
    TocarEPiscar,
    /// Só o piscar.
    SoPiscar,
}

/// A chamada recebida no `silencio` de agora, com a `escolha` da pessoa.
pub fn aviso_da_chamada(silencio: Option<MotivoDoSilencio>, escolha: ChamadaNoSilencio) -> AvisoDaChamada {
    match (silencio, escolha) {
        (Some(_), ChamadaNoSilencio::SoPiscar) => AvisoDaChamada::SoPiscar,
        _ => AvisoDaChamada::TocarEPiscar,
    }
}

#[cfg(test)]
mod testes {
    use time::macros::{datetime, offset};

    use super::*;

    const BRASILIA: UtcOffset = offset!(-3);

    #[test]
    fn os_prazos_curtos_contam_de_agora() {
        let agora = datetime!(2026-11-15 14:00 UTC);
        assert_eq!(
            PrazoDoNaoPerturbe::MeiaHora.fim(agora, BRASILIA),
            datetime!(2026-11-15 14:30 UTC)
        );
        assert_eq!(
            PrazoDoNaoPerturbe::UmaHora.fim(agora, BRASILIA),
            datetime!(2026-11-15 15:00 UTC)
        );
        assert_eq!(
            PrazoDoNaoPerturbe::DuasHoras.fim(agora, BRASILIA),
            datetime!(2026-11-15 16:00 UTC)
        );
    }

    #[test]
    fn ate_as_oito_e_a_proxima_manha_na_hora_local() {
        // 22h em Brasília (01h UTC do dia 16): até as 8h do dia 16 em Brasília (11h UTC).
        let noite = datetime!(2026-11-16 01:00 UTC);
        assert_eq!(
            PrazoDoNaoPerturbe::AteAsOito.fim(noite, BRASILIA),
            datetime!(2026-11-16 08:00 -3)
        );
        // 02h da madrugada em Brasília: as 8h de hoje.
        let madrugada = datetime!(2026-11-16 05:00 UTC);
        assert_eq!(
            PrazoDoNaoPerturbe::AteAsOito.fim(madrugada, BRASILIA),
            datetime!(2026-11-16 08:00 -3)
        );
        // 8h em ponto e 10h: as 8h de amanhã.
        let oito = datetime!(2026-11-16 08:00 -3);
        assert_eq!(
            PrazoDoNaoPerturbe::AteAsOito.fim(oito, BRASILIA),
            datetime!(2026-11-17 08:00 -3)
        );
        let manha = datetime!(2026-11-16 10:00 -3);
        assert_eq!(
            PrazoDoNaoPerturbe::AteAsOito.fim(manha, BRASILIA),
            datetime!(2026-11-17 08:00 -3)
        );
        // No fim do ano: o dia seguinte é o do ano novo.
        let reveillon = datetime!(2026-12-31 23:00 -3);
        assert_eq!(
            PrazoDoNaoPerturbe::AteAsOito.fim(reveillon, BRASILIA),
            datetime!(2027-01-01 08:00 -3)
        );
        for prazo in PrazoDoNaoPerturbe::TODOS {
            assert!(prazo.fim(manha, BRASILIA) > manha, "{prazo:?}");
        }
    }

    #[test]
    fn o_modo_do_app_cala_ate_o_fim_do_prazo() {
        let agora = datetime!(2026-11-15 14:00 UTC);
        let ate = datetime!(2026-11-15 15:00 UTC);
        assert_eq!(
            silencio(Some(ate), Atencao::Livre, agora),
            Some(MotivoDoSilencio::DoApp { ate })
        );
        assert_eq!(
            silencio(Some(ate), Atencao::Livre, ate - Duration::seconds(1)),
            Some(MotivoDoSilencio::DoApp { ate })
        );
        // No fim do prazo, volta sozinho.
        assert_eq!(silencio(Some(ate), Atencao::Livre, ate), None);
        assert_eq!(silencio(Some(ate), Atencao::Livre, ate + Duration::hours(3)), None);
        assert_eq!(silencio(None, Atencao::Livre, agora), None);
        // O modo vence o Windows (o prazo diz até quando).
        assert_eq!(
            silencio(Some(ate), Atencao::TelaCheia, agora),
            Some(MotivoDoSilencio::DoApp { ate })
        );
    }

    #[test]
    fn o_windows_cala_no_nao_incomodar_na_apresentacao_e_na_tela_cheia() {
        let agora = datetime!(2026-11-15 14:00 UTC);
        let acabou = Some(datetime!(2026-11-15 13:00 UTC));
        for atencao in [Atencao::NaoPerturbe, Atencao::Apresentacao, Atencao::TelaCheia] {
            assert_eq!(
                silencio(None, atencao, agora),
                Some(MotivoDoSilencio::DoWindows(atencao)),
                "{atencao:?}"
            );
            assert_eq!(
                silencio(acabou, atencao, agora),
                Some(MotivoDoSilencio::DoWindows(atencao)),
                "{atencao:?}"
            );
        }
        // A sessão bloqueada não cala (a pessoa pode estar perto).
        assert_eq!(silencio(None, Atencao::Ausente, agora), None);
        assert_eq!(silencio(None, Atencao::Livre, agora), None);
    }

    #[test]
    fn a_chamada_no_silencio_toca_ou_so_pisca_pela_escolha() {
        let calado = Some(MotivoDoSilencio::DoWindows(Atencao::NaoPerturbe));
        assert_eq!(ChamadaNoSilencio::default(), ChamadaNoSilencio::Tocar);
        assert_eq!(
            aviso_da_chamada(calado, ChamadaNoSilencio::Tocar),
            AvisoDaChamada::TocarEPiscar
        );
        assert_eq!(
            aviso_da_chamada(calado, ChamadaNoSilencio::SoPiscar),
            AvisoDaChamada::SoPiscar
        );
        // Fora do silêncio, toca sempre.
        assert_eq!(
            aviso_da_chamada(None, ChamadaNoSilencio::SoPiscar),
            AvisoDaChamada::TocarEPiscar
        );
    }

    #[test]
    fn cada_motivo_tem_um_nome_no_registro() {
        let ate = datetime!(2026-11-15 15:00 UTC);
        let nomes: std::collections::HashSet<_> = [
            MotivoDoSilencio::DoApp { ate },
            MotivoDoSilencio::DoWindows(Atencao::NaoPerturbe),
            MotivoDoSilencio::DoWindows(Atencao::Apresentacao),
            MotivoDoSilencio::DoWindows(Atencao::TelaCheia),
        ]
        .into_iter()
        .map(MotivoDoSilencio::nome)
        .collect();
        assert_eq!(nomes.len(), 4);
    }
}
