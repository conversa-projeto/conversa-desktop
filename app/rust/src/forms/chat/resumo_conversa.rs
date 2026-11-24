//! Os eventos do form frmResumoConversa: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A janela "Resumo da conversa" (7.21, FC-811, CON-14; W `ResumoConversaModal.vue`). Quem abre e
//! preenche é o `telas::chat::resumo`; o × fecha pelo `modal_result`, e aqui ficam o Esc, as
//! pílulas, o "Resumir" e o preenchimento dos assuntos.

#[allow(unused_imports)]
use aylis::prelude::*;

use aylis::controls::VirtualList;
use conversa_modelo::resumo::PeriodoResumo;

use crate::generated::FrmResumoConversa;
use crate::telas::chat::resumo::{self, JanelaDoResumo};

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// A conversa, o período, o resumo à mostra e a consulta, postos pelo `abrir`.
    pub(crate) janela: JanelaDoResumo,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmResumoConversa {
    /// `on_key_down` (com `key_preview`): o Esc fecha, como o × (o mesmo do encaminhar: fecha
    /// depois do handler, que está com a instância do form).
    pub fn form_key_down(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) -> Result<(), String> {
        if let EventArgs::Key(tecla) = args
            && tecla.key == Key::Escape
        {
            let form = self.form.id;
            ui.poster().post(move |ui| {
                if ui.contains(form) {
                    ui.set_modal_result(form, ModalResult::Cancel);
                }
            });
        }
        Ok(())
    }

    pub fn btnPeriodo24h_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        resumo::escolher(ui, self.form.id, &mut self.data.janela, PeriodoResumo::Horas24);
    }

    pub fn btnPeriodo7d_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        resumo::escolher(ui, self.form.id, &mut self.data.janela, PeriodoResumo::Dias7);
    }

    pub fn btnPeriodo30d_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        resumo::escolher(ui, self.form.id, &mut self.data.janela, PeriodoResumo::Dias30);
    }

    pub fn btnPeriodoRecentes_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        resumo::escolher(ui, self.form.id, &mut self.data.janela, PeriodoResumo::Recentes);
    }

    /// "Resumir" / "Resumir de novo": o pedido vai fora da tela.
    pub fn btnResumir_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        resumo::resumir(ui, self.form.id, &mut self.data.janela);
    }

    /// A lista pôs o assunto `i` à vista (ou reaproveitou a linha para ele).
    pub fn lstAssuntos_bind(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(indice)) = args else {
            return;
        };
        let Ok(indice) = usize::try_from(*indice) else {
            return;
        };
        let (Some(assunto), Some(linha)) = (
            self.data.janela.assuntos().get(indice).cloned(),
            VirtualList::item(ui, self.lstAssuntos.id, indice),
        ) else {
            return;
        };
        resumo::preencher(ui, self.form.id, linha, &assunto);
    }
}
