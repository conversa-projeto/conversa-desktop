//! O "Não perturbe" no menu da bandeja (TODO 5.10, FC-614, DSK-07; doc 07 D15): o item
//! `mniNaoPerturbe` do `pmnBandeja` (o menu do `trayIcone`, 2.19) com os prazos (30 minutos, 1 hora,
//! 2 horas e até as 8h) e o "Desligar". Ligado, o item diz até quando ("Não perturbe até 15:00"),
//! com a marca. Quando o prazo acaba, o modo volta sozinho (o núcleo olha o relógio), e o menu
//! fica certo na hora de abrir: o clique direito no ícone confere o prazo antes (o `on_context`
//! do `trayIcone`, que o Aylis 0.12 dispara antes do menu; até lá, a IR-64, era um tique de 30 s).
//!
//! A decisão é do núcleo (`Nucleo::nao_perturbe`, o `NaoPerturbe::calado_agora`, que junta o modo e
//! o Windows); aqui só o menu e a chamada da Etapa 6 ([`chamada_recebida`]).

use aylis::prelude::*;
use conversa_dados::Nucleo;
use conversa_modelo::nao_perturbe::{AvisoDaChamada, PrazoDoNaoPerturbe};
use time::{OffsetDateTime, UtcOffset};

use crate::generated::FrmPrincipal;

/// O texto do item: "Não perturbe", ou, ligado, "Não perturbe até 15:00" (a hora local do fim; o
/// prazo mais longo não passa de um dia, e a hora basta).
pub fn texto_do_item(ligado_ate: Option<OffsetDateTime>, fuso: UtcOffset) -> String {
    match ligado_ate {
        None => aylis::tr("Não perturbe"),
        Some(ate) => aylis::tr_with("Não perturbe até {0}", &[&super::hora_local(ate, fuso)]),
    }
}

/// O fuso local de agora.
fn fuso() -> UtcOffset {
    conversa_registro::fuso_local(OffsetDateTime::now_utc())
}

/// Um prazo do menu: liga o modo (na hora), grava fora da thread da tela e mostra no menu.
pub fn ligar(ui: &mut Ui, prazo: PrazoDoNaoPerturbe) {
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    nucleo.nao_perturbe().ligar(prazo, fuso());
    tracing::info!(?prazo, "o não perturbe do app foi ligado");
    gravar(&nucleo);
    mostrar(ui);
}

/// O "Desligar" do menu.
pub fn desligar(ui: &mut Ui) {
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    nucleo.nao_perturbe().desligar();
    tracing::info!("o não perturbe do app foi desligado");
    gravar(&nucleo);
    mostrar(ui);
}

/// Confere o prazo (no `form_show` e antes de o menu da bandeja abrir): o que acabou sai da memória e
/// das preferências (o modo já tinha voltado sozinho), e o menu mostra o de agora.
pub fn conferir(ui: &mut Ui) {
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    if nucleo.nao_perturbe().acabou_o_prazo() {
        tracing::info!("o prazo do não perturbe acabou: o app volta a avisar");
        nucleo.nao_perturbe().desligar();
        gravar(&nucleo);
    }
    mostrar(ui);
}

/// O item do menu e o "Desligar" como o modo está agora.
pub fn mostrar(ui: &mut Ui) {
    let (Some(c), Some(nucleo)) = (FrmPrincipal::components(ui), crate::telas::nucleo(ui)) else {
        return;
    };
    let ligado_ate = nucleo.nao_perturbe().ligado_ate();
    let ligado = ligado_ate.is_some();
    c.mniNaoPerturbe.set_text(ui, texto_do_item(ligado_ate, fuso()));
    c.mniNaoPerturbe.set_checked(ui, ligado);
    c.mniNaoPerturbeDesligar.set_visible(ui, ligado);
}

/// O disco fora da thread da tela (o valor de quando grava: o último clique ganha).
fn gravar(nucleo: &Nucleo) {
    let modo = nucleo.nao_perturbe().clone();
    nucleo.rt().spawn_blocking(move || {
        if let Err(erro) = modo.gravar() {
            tracing::warn!(%erro, "o não perturbe não foi guardado: ele vale até o app fechar");
        }
    });
}

/// A chamada recebida (Etapa 6, pronta aqui): o botão da barra de tarefas pisca sempre (o
/// `piscar_pela_chamada` da 5.6), e o que volta diz se o toque sai: no silêncio (o modo do app ou o
/// Windows), com a escolha de só piscar, não sai.
pub fn chamada_recebida(ui: &mut Ui) -> AvisoDaChamada {
    super::barra_de_tarefas::piscar_pela_chamada(ui, true);
    let aviso = crate::telas::nucleo(ui).map_or(AvisoDaChamada::TocarEPiscar, |nucleo| {
        nucleo.nao_perturbe().aviso_da_chamada_agora()
    });
    if aviso == AvisoDaChamada::SoPiscar {
        tracing::info!("chamada no silêncio: só pisca, sem o toque");
    }
    aviso
}

#[cfg(test)]
mod testes {
    use time::macros::{datetime, offset};

    use super::*;

    #[test]
    fn o_item_diz_ate_quando_na_hora_local() {
        assert_eq!(texto_do_item(None, offset!(-3)), "Não perturbe");
        let ate = datetime!(2026-11-15 18:00 UTC);
        assert_eq!(texto_do_item(Some(ate), offset!(-3)), "Não perturbe até 15:00");
        assert_eq!(texto_do_item(Some(ate), UtcOffset::UTC), "Não perturbe até 18:00");
    }
}
