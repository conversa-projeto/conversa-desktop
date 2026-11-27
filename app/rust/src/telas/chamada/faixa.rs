//! A faixa "Voltar para a chamada" no alto da janela principal (TODO 6.17, FC-717, CHA-13; K
//! `feature/chamada` `BannerChamada.kt`; W `components/CallBar.vue`): aparece enquanto chamo, conecto
//! ou estou na chamada (as fases do `ComBannerDaChamada` do Kotlin), com a duração na ativa, e o
//! clique (ou o Enter, com o foco nela) traz a janela da chamada para a frente, mesmo minimizada.
//! O `pnlFaixaDaChamada` fica no `principal.json`; aqui, só o que mexe nele.

use aylis::core::WindowCommand;
use aylis::prelude::*;
use conversa_chamada::{EstadoChamada, FaseChamada};

use super::chamando;
use crate::generated::{FrmChamando, FrmPrincipal};

/// A faixa aparece nestas fases (sem o "Encerrando...", como o Kotlin).
pub fn com_a_faixa(fase: FaseChamada) -> bool {
    matches!(
        fase,
        FaseChamada::Chamando | FaseChamada::Conectando | FaseChamada::Ativa
    )
}

/// O estado do gerenciador mudou (pela ponte da janela principal).
pub fn ao_mudar(ui: &mut Ui, estado: &EstadoChamada) {
    let Some(p) = FrmPrincipal::components(ui) else {
        return;
    };
    let mostrar = com_a_faixa(estado.fase);
    if p.pnlFaixaDaChamada.visible(ui) != mostrar {
        p.pnlFaixaDaChamada.set_visible(ui, mostrar);
    }
    let duracao = estado
        .ativa_desde
        .filter(|_| estado.fase == FaseChamada::Ativa)
        .map(|desde| chamando::texto_da_duracao(chamando::segundos_desde(desde, super::agora(ui))));
    mostrar_a_duracao(ui, duracao);
}

/// A duração na faixa (`None`: fora da ativa, sem a duração). O relógio da janela da chamada a
/// atualiza a cada segundo.
pub fn mostrar_a_duracao(ui: &mut Ui, duracao: Option<String>) {
    let Some(p) = FrmPrincipal::components(ui) else {
        return;
    };
    p.lblDuracaoNaFaixa.set_visible(ui, duracao.is_some());
    let nome = match &duracao {
        Some(texto) => aylis::tr_with("Voltar para a chamada ({0})", &[texto]),
        None => aylis::tr("Voltar para a chamada"),
    };
    p.btnVoltarParaAChamada.set_accessible_name(ui, nome);
    if let Some(texto) = duracao {
        p.lblDuracaoNaFaixa.set_text(ui, texto);
    }
}

/// O clique na faixa: a janela da chamada aparece (minimizada, volta) e vem para a frente com o
/// foco (foi a pessoa quem pediu).
pub fn voltar(ui: &mut Ui) {
    let Some(form) = chamando::aberta(ui) else {
        return;
    };
    let Some(c) = FrmChamando::components_of(ui, form) else {
        return;
    };
    ui.window_command(form, WindowCommand::Show);
    match c.form.bring_to_front(ui) {
        Ok(()) => tracing::info!("a faixa trouxe a janela da chamada"),
        Err(erro) => tracing::warn!(%erro, "a janela da chamada não veio para a frente"),
    }
}
