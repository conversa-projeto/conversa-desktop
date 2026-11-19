//! A virada do dia no chat aberto (TODO 3.8, FC-306, MSG-02; W `MessageList.vue`, que refaz os
//! rótulos a cada desenho; K `ChatTela.kt`, que recalcula o "hoje" a cada composição): com o chat
//! aberto na meia-noite, o separador "Hoje" passa a "Ontem", e o "Ontem" passa à data.
//!
//! - **Um temporizador** (o `tmrVirada` do form, de um disparo só) espera até a próxima meia-noite
//!   local, com um segundo de folga ([`espera_ate_a_virada`]). Na virada, a lista refaz as linhas à
//!   mostra (as outras se fazem ao aparecer, com o dia novo), e ele arma de novo.
//! - **Com a janela escondida** ([`janela_escondida`](crate::telas::janela_escondida)), ele para:
//!   ninguém vê os rótulos. Na volta, se o dia mudou, a lista refaz, e ele arma de novo
//!   ([`janela_voltou`]).
//! - **O relógio** é o do `Ui` ([`usar_o_relogio`]): o do sistema e, nos testes, um controlado. O
//!   rótulo do dia ([`hoje`]) e a espera saem dele.

use std::sync::Arc;

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, Ui};
use conversa_modelo::{Relogio, RelogioDoSistema};
use time::{Date, OffsetDateTime, Time, UtcOffset};

use crate::generated::{FrmChat, FrmChatComponents};

/// A folga depois da meia-noite: o temporizador do sistema pode adiantar alguns milissegundos.
const FOLGA_MS: i128 = 1000;
/// A espera mais curta (um temporizador atrasado, um relógio que pulou).
const ESPERA_MINIMA_MS: i128 = 1000;
/// A espera mais longa: um dia de 25 horas (a volta do horário de verão) e a folga.
const ESPERA_MAXIMA_MS: i128 = 25 * 3600 * 1000 + FOLGA_MS;

/// O relógio da tela, no `Ui`.
struct RelogioDaTela(Arc<dyn Relogio>);

impl Default for RelogioDaTela {
    fn default() -> Self {
        Self(Arc::new(RelogioDoSistema))
    }
}

/// O dia dos rótulos à mostra no chat (o "hoje" de quando a lista foi feita ou refeita).
#[derive(Default)]
struct DiaDosRotulos(Option<Date>);

/// Os rótulos do dia passam a usar `relogio` (nos testes, o controlado; o padrão é o do sistema).
pub fn usar_o_relogio(ui: &mut Ui, relogio: Arc<dyn Relogio>) {
    ui.extension::<RelogioDaTela>().0 = relogio;
}

/// A hora de agora, pelo relógio da tela.
pub fn agora(ui: &Ui) -> OffsetDateTime {
    ui.extension_ref::<RelogioDaTela>()
        .map_or_else(|| RelogioDoSistema.agora(), |relogio| relogio.0.agora())
}

/// O dia de hoje no fuso local, pelo relógio da tela.
pub fn hoje(ui: &Ui) -> Date {
    let agora = agora(ui);
    agora.to_offset(conversa_registro::fuso_local(agora)).date()
}

/// Quantos milissegundos de `agora` até o começo do dia seguinte no fuso `fuso`, mais a folga. O
/// horário de verão pode mudar o fuso no caminho: a meia-noite do fuso novo vale quando existe (na
/// volta do horário, ela vem uma hora depois); na ida à meia-noite, ela não existe, e o dia começa
/// na hora da mudança, a meia-noite do fuso de agora.
pub fn espera_ate_a_virada(agora: OffsetDateTime, fuso: impl Fn(OffsetDateTime) -> UtcOffset) -> u32 {
    let local = agora.to_offset(fuso(agora));
    let amanha = local.date().next_day().unwrap_or(Date::MAX);
    let meia_noite = amanha.with_time(Time::MIDNIGHT);
    let no_fuso_de_agora = meia_noite.assume_offset(local.offset());
    let fuso_de_la = fuso(no_fuso_de_agora);
    let no_fuso_de_la = meia_noite.assume_offset(fuso_de_la);
    let virada = if fuso_de_la != local.offset() && fuso(no_fuso_de_la) == fuso_de_la {
        no_fuso_de_la
    } else {
        no_fuso_de_agora
    };
    let espera = (virada - agora).whole_milliseconds() + FOLGA_MS;
    let espera = espera.clamp(ESPERA_MINIMA_MS, ESPERA_MAXIMA_MS);
    u32::try_from(espera).unwrap_or(u32::MAX)
}

/// O form do chat acaba de ser criado: o `tmrVirada` refaz os rótulos na virada, e já arma.
pub(crate) fn ligar(ui: &mut Ui, c: &FrmChatComponents) {
    let form = c.form.id;
    ui.on(c.tmrVirada.id, "on_timer", move |ui, _, _| virou(ui, form));
    ui.extension::<DiaDosRotulos>().0 = Some(hoje(ui));
    armar(ui, c);
}

/// Arma o `tmrVirada` para a próxima meia-noite (parado com a janela escondida).
fn armar(ui: &mut Ui, c: &FrmChatComponents) {
    let agora = agora(ui);
    let espera = espera_ate_a_virada(agora, conversa_registro::fuso_local);
    c.tmrVirada.set_interval(ui, f64::from(espera));
    if crate::telas::janela_escondida::escondida(ui) {
        c.tmrVirada.set_enabled(ui, false);
    } else if let Err(erro) = c.tmrVirada.restart(ui) {
        tracing::warn!("o temporizador da virada do dia não armou: {erro}");
    }
}

/// Se o dia mudou desde os rótulos à mostra, a lista refaz as linhas.
fn refazer_se_virou(ui: &mut Ui, c: &FrmChatComponents) {
    let hoje = hoje(ui);
    let antes = ui.extension::<DiaDosRotulos>().0.replace(hoje);
    if antes != Some(hoje) {
        VirtualList::refresh(ui, c.lstMensagens.id);
        tracing::info!("o dia virou: os rótulos do chat foram refeitos");
    }
}

/// O disparo do `tmrVirada` do chat `form`: refaz, se o dia já virou (o disparo adiantado só
/// arma de novo), e arma para a próxima.
fn virou(ui: &mut Ui, form: ComponentId) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    refazer_se_virou(ui, &c);
    armar(ui, &c);
}

/// A janela escondeu: o `tmrVirada` do chat aberto para.
pub fn janela_escondida(ui: &mut Ui) {
    if let Some((c, _)) = super::ligacao::aberto(ui) {
        c.tmrVirada.set_enabled(ui, false);
    }
}

/// A janela voltou: se o dia mudou enquanto ela estava escondida, a lista refaz; o `tmrVirada`
/// arma de novo.
pub fn janela_voltou(ui: &mut Ui) {
    if let Some((c, _)) = super::ligacao::aberto(ui) {
        refazer_se_virou(ui, &c);
        armar(ui, &c);
    }
}

#[cfg(test)]
mod testes {
    use time::macros::{datetime, offset};

    use super::*;

    #[test]
    fn a_espera_vai_ate_a_meia_noite_local_com_a_folga() {
        let brasilia = |_| offset!(-3);
        // 23:59:30 em Brasília = 02:59:30 UTC.
        assert_eq!(
            espera_ate_a_virada(datetime!(2026-11-17 02:59:30 UTC), brasilia),
            30_000 + 1000
        );
        // Meio-dia: doze horas.
        assert_eq!(
            espera_ate_a_virada(datetime!(2026-11-17 15:00 UTC), brasilia),
            12 * 3600 * 1000 + 1000
        );
        // Na meia-noite exata, a próxima.
        assert_eq!(
            espera_ate_a_virada(datetime!(2026-11-17 03:00 UTC), brasilia),
            24 * 3600 * 1000 + 1000
        );
        // Em UTC, o dia vira em outra hora.
        assert_eq!(
            espera_ate_a_virada(datetime!(2026-11-17 23:00 UTC), |_| UtcOffset::UTC),
            3600 * 1000 + 1000
        );
    }

    /// O fuso `antes` até `mudanca` e `depois` dali em diante.
    fn muda(mudanca: OffsetDateTime, antes: UtcOffset, depois: UtcOffset) -> impl Fn(OffsetDateTime) -> UtcOffset {
        move |m| if m < mudanca { antes } else { depois }
    }

    #[test]
    fn no_horario_de_verao_o_dia_comeca_quando_o_relogio_diz() {
        // A ida, à meia-noite (de -3 para -2, às 03:00 UTC): a meia-noite não existe, e o dia 18
        // começa à 01:00 de -2, a mudança.
        let ida = muda(datetime!(2026-11-18 03:00 UTC), offset!(-3), offset!(-2));
        assert_eq!(
            espera_ate_a_virada(datetime!(2026-11-17 22:00 -3), ida),
            2 * 3600 * 1000 + 1000
        );
        // A volta, à meia-noite (de -2 para -3, às 02:00 UTC): o relógio volta às 23:00, e a
        // meia-noite vem uma hora depois.
        let volta = muda(datetime!(2026-11-18 02:00 UTC), offset!(-2), offset!(-3));
        assert_eq!(
            espera_ate_a_virada(datetime!(2026-11-17 22:00 -2), volta),
            3 * 3600 * 1000 + 1000
        );
        // A mudança no meio da tarde: a meia-noite já no fuso novo.
        let tarde = muda(datetime!(2026-11-17 18:00 UTC), offset!(-3), offset!(-2));
        assert_eq!(
            espera_ate_a_virada(datetime!(2026-11-17 12:00 -3), tarde),
            11 * 3600 * 1000 + 1000
        );
    }

    #[test]
    fn a_espera_fica_entre_um_segundo_e_um_dia_de_25_horas() {
        let pulo = muda(datetime!(2026-11-18 00:00 UTC), offset!(+12), offset!(-12));
        let espera = espera_ate_a_virada(datetime!(2026-11-17 11:59:59.9 UTC), pulo);
        assert!((1000..=25 * 3600 * 1000 + 1000).contains(&espera), "{espera}");
        let espera = espera_ate_a_virada(datetime!(2026-11-17 23:59:59.9995 UTC), |_| UtcOffset::UTC);
        assert_eq!(espera, 1000, "a espera mais curta");
    }
}
