//! Os eventos do form frmEncaminhar: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A janela "Encaminhar mensagem" (7.9, FC-506, ENV-08; W `ForwardMessageModal.vue`). Quem abre e
//! preenche é o `telas::chat::encaminhar`; o × fecha pelo `modal_result`, e aqui ficam o Esc, a
//! busca e o preenchimento das linhas.

#[allow(unused_imports)]
use aylis::prelude::*;

use aylis::controls::VirtualList;

use crate::generated::FrmEncaminhar;
use crate::telas::chat::encaminhar::{self, Escolha};

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// Os destinos, a busca e o escolhido, postos pelo `abrir`.
    pub(crate) escolha: Escolha,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmEncaminhar {
    /// `on_key_down` (com `key_preview`, o form recebe antes dos campos): o Esc fecha sem
    /// encaminhar, como o × do web. Fecha depois do handler: dentro dele, a instância do form está
    /// com o handler, e o fechar (que lê a escolha e libera o form) não a acharia.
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

    /// O "Buscar destino" mudou: a lista filtra a cada letra (W `destinosFiltrados`).
    pub fn edtBuscaDestino_change(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let termo = self.edtBuscaDestino.text(ui);
        self.data.escolha.buscar(&termo);
        if let Some(c) = FrmEncaminhar::components_of(ui, self.form.id) {
            encaminhar::mostrar_as_linhas(ui, &c, self.data.escolha.quantas());
        }
    }

    /// A lista pôs a linha `i` à vista (ou a reaproveitou para ela).
    pub fn lstDestinos_bind(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(indice)) = args else {
            return;
        };
        let Ok(indice) = usize::try_from(*indice) else {
            return;
        };
        let (Some(destino), Some(linha)) = (
            self.data.escolha.linha(indice),
            VirtualList::item(ui, self.lstDestinos.id, indice),
        ) else {
            return;
        };
        encaminhar::preencher(ui, self.form.id, linha, indice, destino);
    }
}
