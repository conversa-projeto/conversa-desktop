//! Os eventos do form frmEstado: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! O painel de Carregando/Vazio/Erro que a tela embute (TODO 1.6). Quem mexe nele é o
//! `componentes::estado::PainelDeEstado`; aqui fica só o "Tentar de novo".

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::componentes::estado::TentarDeNovo;
use crate::generated::FrmEstado;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O que o "Tentar de novo" do erro faz (a tela que embutiu o painel diz).
    pub tentar_de_novo: Option<TentarDeNovo>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmEstado {
    /// O "Tentar de novo" do erro.
    pub fn estErro_action(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(tentar) = self.data.tentar_de_novo.clone() {
            tentar(ui);
        }
    }
}
