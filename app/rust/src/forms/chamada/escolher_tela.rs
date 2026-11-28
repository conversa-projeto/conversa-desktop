//! Os eventos do form frmEscolherTela: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A escolha da tela ou da janela (TODO 6.31, CHA-02, CHA-15; o seletor do `getDisplayMedia` do
//! web). Quem abre, preenche e fecha é o `telas::chamada::escolha`, pelo estado do gerenciador; o
//! × e o "Cancelar" fecham pelo `modal_result`, e aqui ficam o Esc e o preenchimento das linhas.

#[allow(unused_imports)]
use aylis::prelude::*;

use aylis::controls::VirtualList;

use crate::generated::FrmEscolherTela;
use crate::telas::chamada::escolha;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// As fontes mostradas e a escolhida (posta pelo clique numa linha).
    pub(crate) fontes: escolha::FontesNaTela,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmEscolherTela {
    /// `on_key_down` (com `key_preview`): o Esc fecha sem compartilhar nada. Fecha depois do
    /// handler (dentro dele, a instância do form está com o handler).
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
    pub fn lstFontes_bind(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(indice)) = args else {
            return;
        };
        let Ok(indice) = usize::try_from(*indice) else {
            return;
        };
        let (Some(fonte), Some(linha)) = (
            self.data.fontes.linha(indice).cloned(),
            VirtualList::item(ui, self.lstFontes.id, indice),
        ) else {
            return;
        };
        escolha::preencher(ui, self.form.id, linha, indice, &fonte);
    }
}
