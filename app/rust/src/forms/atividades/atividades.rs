//! Os eventos do form frmAtividades: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A seção Atividades (8.4, FC-800, ATV-01). Quem embute e mostra é o `telas::atividades::ligacao`;
//! as regras estão em `crate::telas::atividades`. O clique na atividade e o ✓ são ligados pelo
//! código a cada linha (as linhas são cópias do modelo).

#[allow(unused_imports)]
use aylis::prelude::*;

use aylis::controls::VirtualList;

use crate::generated::FrmAtividades;
use crate::telas::atividades::ligacao::{self, Tela};
use crate::telas::atividades::{LinhaDasAtividades, PERTO_DO_FIM, ultima_atividade};

/// O estado do form: um por sessão (`self.data`).
#[derive(Default)]
pub struct Data {
    /// A ponte da lista, posta ao embutir. Cai com o form.
    pub(crate) tela: Option<Tela>,
    /// As linhas à mostra, na ordem da lista (o `on_bind` preenche a linha `i` com a `i`).
    pub(crate) linhas: Vec<LinhaDasAtividades>,
    /// A última atividade da lista quando a página seguinte foi pedida: a mesma não pede de novo.
    pub(crate) pediu_mais_depois_de: Option<i64>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmAtividades {
    /// A lista pôs a linha `i` à vista (ou a reaproveitou para ela). Perto do fim, pede as
    /// anteriores (W `aoRolar`).
    pub fn lstAtividades_bind(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(indice)) = args else {
            return;
        };
        let Ok(indice) = usize::try_from(*indice) else {
            return;
        };
        let (Some(item), Some(linha)) = (
            self.data.linhas.get(indice),
            VirtualList::item(ui, self.lstAtividades.id, indice),
        ) else {
            return;
        };
        ligacao::preencher_linha(ui, linha, item);
        if indice + PERTO_DO_FIM >= self.data.linhas.len() {
            let ultima = ultima_atividade(&self.data.linhas);
            if ultima.is_some() && ultima != self.data.pediu_mais_depois_de {
                self.data.pediu_mais_depois_de = ultima;
                ui.poster().post(ligacao::pedir_mais);
            }
        }
    }
}
