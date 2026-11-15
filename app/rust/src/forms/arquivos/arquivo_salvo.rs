//! Os eventos do form frmArquivoSalvo: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! O aviso de arquivo salvo (4.10): quem abre e preenche é o `telas::arquivos::ligacao`; os botões
//! fecham pelo `modal_result` (`ok` abre o arquivo, `yes` abre a pasta, `cancel` fecha), e aqui
//! fica só o Esc.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmArquivoSalvo;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmArquivoSalvo {
    /// `on_key_down` (com `key_preview`, o form recebe antes do botão): o Esc fecha.
    pub fn form_key_down(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) -> Result<(), String> {
        if let EventArgs::Key(tecla) = args
            && tecla.key == Key::Escape
        {
            ui.set_modal_result(self.form.id, ModalResult::Cancel);
        }
        Ok(())
    }
}
