//! Os eventos do form frmAgendadas: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A janela "Mensagens agendadas" (7.24, ENV-14, MSG-17; W `MensagensAgendadasModal.vue`; K
//! `MensagensAgendadas`). Quem abre, acompanha a lista e fecha é o `telas::chat::agendadas`; o ×
//! fecha pelo `modal_result`, e aqui ficam o Esc e o preenchimento das linhas.

#[allow(unused_imports)]
use aylis::prelude::*;

use aylis::controls::VirtualList;
use conversa_modelo::mensagem::Mensagem;

use crate::generated::FrmAgendadas;
use crate::telas::chat::agendadas;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O chat das agendadas (o "Cancelar" vai ao ViewModel dele).
    pub(crate) chat: Option<ComponentId>,
    /// As agendadas à mostra, na ordem do horário.
    pub(crate) agendadas: Vec<Mensagem>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmAgendadas {
    /// `on_key_down` (com `key_preview`): o Esc fecha, como o × do web.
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

    /// A lista pôs a linha `i` à vista (ou a reaproveitou para ela).
    pub fn lstAgendadas_bind(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(indice)) = args else {
            return;
        };
        let Ok(indice) = usize::try_from(*indice) else {
            return;
        };
        let (Some(chat), Some(mensagem), Some(linha)) = (
            self.data.chat,
            self.data.agendadas.get(indice),
            VirtualList::item(ui, self.lstAgendadas.id, indice),
        ) else {
            return;
        };
        agendadas::preencher(ui, chat, linha, mensagem);
    }
}
