//! Os eventos do form frmPesquisa: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A pesquisa em todos os chats (8.5, FC-801, PES-02), no lugar da lista de conversas. Quem embute
//! e mostra é o `telas::pesquisa::ligacao`; as regras estão em `crate::telas::pesquisa`. O clique
//! num resultado é ligado pelo código a cada linha (as linhas são cópias do modelo).

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmPesquisa;
use crate::telas::pesquisa::LinhaDaPesquisa;
use crate::telas::pesquisa::ligacao::{self, Tela};

/// O estado do form: um por pesquisa aberta (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O ViewModel e a ponte, postos ao abrir. Caem com o form.
    pub(crate) tela: Option<Tela>,
    /// As linhas à mostra, na ordem da lista (o `on_bind` preenche a linha `i` com a `i`).
    pub(crate) linhas: Vec<LinhaDaPesquisa>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmPesquisa {
    /// O × ("Cancelar"): a pesquisa fecha e a lista de conversas volta.
    pub fn btnCancelarPesquisa_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ligacao::cancelar(ui);
    }

    /// O Enter pesquisa o que está no campo (o `@keyup.enter` do web); o Esc fecha, como o ×.
    pub fn edtPesquisaTodos_key_down(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Key(tecla) = args else {
            return;
        };
        let sem_modificador = !tecla.modifiers.shift && !tecla.modifiers.ctrl && !tecla.modifiers.alt;
        match tecla.key {
            Key::Enter if sem_modificador => {
                ui.reply("handled", true);
                if !tecla.repeat {
                    let termo = self.edtPesquisaTodos.text(ui);
                    if let Some(tela) = &self.data.tela {
                        tela.vm.pesquisar(&termo);
                    }
                }
            }
            Key::Escape => {
                ui.reply("handled", true);
                ligacao::cancelar(ui);
            }
            _ => {}
        }
    }

    /// A lista pôs a linha `i` à vista (ou a reaproveitou para ela).
    pub fn lstResultados_bind(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(indice)) = args else {
            return;
        };
        let Ok(indice) = usize::try_from(*indice) else {
            return;
        };
        let (Some(linha), Some(c)) = (
            self.data.linhas.get(indice),
            FrmPesquisa::components_of(ui, self.form.id),
        ) else {
            return;
        };
        ligacao::preencher_linha(ui, &c, indice, linha);
    }
}
