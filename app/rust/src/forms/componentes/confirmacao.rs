//! Os eventos do form frmConfirmacao: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! O diálogo de confirmação (GER-03). Quem abre e preenche é o `componentes::dialogos`; os
//! botões fecham pelo `modal_result` (`ok`, `cancel`), e aqui fica só o Esc.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmConfirmacao;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmConfirmacao {
    /// `on_key_down` (com `key_preview`, o form recebe antes do botão): o Esc cancela.
    pub fn form_key_down(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) -> Result<(), String> {
        if let EventArgs::Key(tecla) = args
            && tecla.key == Key::Escape
        {
            ui.set_modal_result(self.form.id, ModalResult::Cancel);
        }
        Ok(())
    }
}
