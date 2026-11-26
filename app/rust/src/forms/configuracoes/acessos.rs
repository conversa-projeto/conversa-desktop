//! Os eventos do form frmAcessos: o código é seu. A IDE só acrescenta, no fim do `impl`, os
//! handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! Pessoas › Usuários das Configurações (8.11 e 8.12, FC-808, FC-813, CFG-08). Quem embute e
//! mostra é o `telas::configuracoes::acessos::ligacao`; as regras estão em
//! `conversa_modelo::acessos`.

#[allow(unused_imports)]
use aylis::prelude::*;

use aylis::controls::VirtualList;
use conversa_modelo::acessos::LinhaDeAcessos;

use crate::generated::FrmAcessos;
use crate::telas::configuracoes::acessos::EstadoDosAcessos;
use crate::telas::configuracoes::acessos::ligacao::{self, Tela};

/// O estado do form (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O ViewModel e a ponte, postos ao embutir. Caem com o form.
    pub(crate) tela: Option<Tela>,
    /// Quem está na sessão (o "(você)" e as próprias travadas).
    pub(crate) eu: Option<i64>,
    /// O último estado do ViewModel na tela.
    pub(crate) estado: EstadoDosAcessos,
    /// O texto da busca.
    pub(crate) busca: String,
    /// A pessoa aberta (o id).
    pub(crate) aberta: Option<i64>,
    /// As linhas à mostra, na ordem da lista (o `on_bind` preenche a linha `i` com a `i`).
    pub(crate) linhas: Vec<LinhaDeAcessos>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmAcessos {
    /// "Buscar usuário": o nome ou o login.
    pub fn edtBuscaAcessos_change(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let texto = self.edtBuscaAcessos.text(ui);
        self.buscar(ui, texto);
    }

    /// A lista pôs a linha `i` à vista (ou a reaproveitou para ela).
    pub fn lstAcessos_bind(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(indice)) = args else {
            return;
        };
        let Ok(indice) = usize::try_from(*indice) else {
            return;
        };
        let Some(linha) = VirtualList::item(ui, self.lstAcessos.id, indice) else {
            return;
        };
        ligacao::preencher_linha(ui, self, linha, indice);
    }
}
