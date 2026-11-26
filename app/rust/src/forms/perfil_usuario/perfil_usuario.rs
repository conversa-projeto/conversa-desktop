//! Os eventos do form frmPerfilUsuario: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! O perfil de outra pessoa (8.8, FC-803, AUT-10, AUT-11; W `UserInfoModal.vue`; K `core/ui`
//! `PerfilUsuario.kt`). Quem abre e preenche é o `telas::perfil_usuario::ligacao`. Os botões
//! fecham pelo `modal_result` (o × com `cancel`, o "Ligar" com `yes` e o "Ver anexos" com `ok`),
//! e o fechar da janela decide o que fazer; aqui fica só o Esc.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmPerfilUsuario;

/// O estado do form: a janela não guarda nada além dos componentes (o que ela mostra vem pronto
/// do `abrir`, e o fechar sabe a conversa).
#[derive(Default)]
pub struct Data {}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmPerfilUsuario {
    /// `on_key_down` (com `key_preview`, o form recebe antes dos botões): o Esc fecha, como o ×.
    /// Fecha depois do handler, como a janela de encaminhar.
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
}
