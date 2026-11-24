//! Os eventos do form frmFigurinhas: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! O seletor de figurinhas (7.13, FC-509, ENV-04; W a aba "Figurinhas" do `EmojiPicker.vue`; K
//! `SeletorDeFigurinhas`). Quem abre e preenche é o `telas::chat::figurinhas`; o × fecha pelo
//! `modal_result`, e aqui ficam o Esc, o crédito da licença e o preenchimento das figurinhas.

#[allow(unused_imports)]
use aylis::prelude::*;

use aylis::controls::VirtualList;

use crate::generated::FrmFigurinhas;
use crate::telas::chat::figurinhas;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O chat que abriu o seletor (a figurinha vai por ele).
    pub(crate) chat: Option<ComponentId>,
    /// A figurinha escolhida (`pacote/nome`), lida no fechar.
    pub(crate) escolhida: Option<&'static str>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmFigurinhas {
    /// `on_key_down` (com `key_preview`): o Esc fecha sem mandar. Fecha depois do handler, como o
    /// `frmEncaminhar` (dentro dele, a instância do form está com o handler).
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

    /// O crédito que a licença CC BY pede (S5): abre a licença no navegador, como o link do web.
    pub fn lblCredito_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        figurinhas::abrir_a_licenca(ui);
    }

    /// A lista pôs a figurinha `i` à vista (ou reaproveitou a célula para ela).
    pub fn lstFigurinhas_bind(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(indice)) = args else {
            return;
        };
        let Ok(indice) = usize::try_from(*indice) else {
            return;
        };
        let Some(celula) = VirtualList::item(ui, self.lstFigurinhas.id, indice) else {
            return;
        };
        figurinhas::preencher_a_celula(ui, self.form.id, celula, indice);
    }
}
