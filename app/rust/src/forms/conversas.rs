//! Os eventos do form frmConversas: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A lista de conversas (TODO 2.6, FC-204, CON-01), com o "Pesquisar..." e a "Nova conversa"
//! (2.9, FC-206, CON-02), embutida no `pnlLista` da janela principal quando a conta aparece.
//! Quem embute é o `telas::principal::ligacao::mostrar_conta`; o resto da tela está em
//! `crate::telas::conversas`.

#[allow(unused_imports)]
use iron::prelude::*;

use iron::controls::VirtualList;

use crate::generated::FrmConversas;
use crate::telas::conversas::LinhaDaLista;
use crate::telas::conversas::ligacao::{self, Tela};

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O ViewModel e a ponte, postos pelo `embutir`. Caem com o form.
    pub(crate) tela: Option<Tela>,
    /// As linhas à mostra, na ordem da lista (o `on_bind` preenche a linha `i` com a `i`).
    pub(crate) linhas: Vec<LinhaDaLista>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmConversas {
    /// A lista pôs a linha `i` à vista (ou a reaproveitou para ela).
    pub fn lstConversas_bind(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(indice)) = args else {
            return;
        };
        let Ok(indice) = usize::try_from(*indice) else {
            return;
        };
        let (Some(conteudo), Some(linha)) = (
            self.data.linhas.get(indice),
            VirtualList::item(ui, self.lstConversas.id, indice),
        ) else {
            return;
        };
        ligacao::preencher(ui, self.form.id, linha, conteudo);
    }

    /// O "Pesquisar..." mudou: a lista filtra a cada letra (2.9, CON-02).
    pub fn edtBusca_change(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let termo = self.edtBusca.text(ui);
        if let Some(tela) = &self.data.tela {
            tela.vm.definir_termo(&termo);
        }
    }
}
