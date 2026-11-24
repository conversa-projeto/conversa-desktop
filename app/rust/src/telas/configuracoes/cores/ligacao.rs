//! O quadro das cores no form (`forms/configuracoes/cores.json`, o `frmCores`), embutido no
//! `pnlCoresEmbutido` da aba Aparência › Tema das Configurações na primeira vez que ela aparece, e
//! pintado de novo a cada vez (e quando o tema ou as cores mudam, de onde for). Os handlers ficam
//! no `src/forms/configuracoes/cores.rs`.

use aylis::prelude::*;

use crate::generated::{FrmCores, FrmCoresComponents};

/// O quadro embutido no `pai`, se está.
pub fn embutido(ui: &Ui, pai: ComponentId) -> Option<FrmCoresComponents> {
    ui.children(pai)
        .iter()
        .find_map(|&form| FrmCores::components_of(ui, form))
}

/// Embute o quadro no `pai` (a aba Tema), se ainda não está, e o pinta com as escolhas de agora.
pub fn mostrar_em(ui: &mut Ui, pai: ComponentId) {
    let form = match embutido(ui, pai) {
        Some(c) => c.form.id,
        None => match FrmCores::create_in(ui, pai) {
            Ok(c) => {
                c.form.set_align(ui, "client");
                c.form.id
            }
            Err(erro) => {
                tracing::error!(%erro, "as cores não entraram nas Configurações");
                return;
            }
        },
    };
    ui.with_form::<FrmCores>(form, |frm, ui| frm.pintar(ui));
}

/// O quadro embutido nas Configurações abertas, se está.
pub fn aberto(ui: &Ui) -> Option<FrmCoresComponents> {
    let configuracoes = super::super::ligacao::aberto(ui)?;
    embutido(ui, configuracoes.pnlCoresEmbutido.id)
}

/// O tema ou as cores mudaram: o quadro, se está nas Configurações, mostra os de agora. Num
/// handler do próprio quadro, a pintura vem logo depois dele.
pub fn repintar_se_aberto(ui: &mut Ui) {
    if let Some(c) = aberto(ui) {
        ui.with_form::<FrmCores>(c.form.id, |frm, ui| frm.pintar(ui));
    }
}

// O que está à mostra fica no `Data` do form: quem mexe nele é um método dele.
impl FrmCores {
    /// Pinta o quadro com as escolhas de agora: o tema pronto no seletor (e no `Data`, para o
    /// `on_change` que volta não valer). As amostras dos balões seguem a paleta sozinhas (as cores
    /// escritas com nome).
    pub(crate) fn pintar(&mut self, ui: &mut Ui) {
        let Some(c) = FrmCores::components_of(ui, self.form.id) else {
            return;
        };
        let pronto = super::super::tema::ligacao::tema_pronto_escolhido(ui);
        self.data.tema_pronto = Some(pronto.id);
        c.segTemaPronto
            .set_item_index(ui, i64::try_from(pronto.indice()).unwrap_or_default());
    }
}
