//! Os eventos do form frmSistema: o código é seu. A IDE só acrescenta, no fim do `impl`, os
//! handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! O Sistema das abas Administração › Sistema e Sistema › Inteligência artificial das
//! Configurações (8.11 e 8.17; FC-808, FC-812; CFG-07). Quem embute
//! e mostra é o `telas::configuracoes::sistema::ligacao`; as regras estão em
//! `conversa_modelo::parametros`.

#[allow(unused_imports)]
use aylis::prelude::*;

use conversa_modelo::parametros::ParametrosDoSistema;

use crate::generated::FrmSistema;
use crate::telas::configuracoes::sistema::ParteDoSistema;
use crate::telas::configuracoes::sistema::ligacao::Tela;

/// O estado do form (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O ViewModel e a ponte, postos ao embutir. Caem com o form.
    pub(crate) tela: Option<Tela>,
    /// O que o servidor tem, da última chegada (a base do "só o que mudou").
    pub(crate) original: Option<ParametrosDoSistema>,
    /// A chegada que está nos campos (a próxima os repõe).
    pub(crate) geracao: u64,
    /// O "Salvar" indo ao servidor.
    pub(crate) salvando: bool,
    /// A parte que a aba mostra (a geral ou a da IA).
    pub(crate) parte: ParteDoSistema,
    /// "Remover o token" da IA marcado (vai `""` ao salvar).
    pub(crate) remover_token_ia: bool,
    /// "Remover o token" dos embeddings marcado.
    pub(crate) remover_token_embeddings: bool,
    /// Os testes indo: (o da IA, o dos embeddings).
    pub(crate) testando: (bool, bool),
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmSistema {
    /// Um campo de texto mudou (todos usam este handler): o "Salvar" confere de novo.
    pub fn edtSistema_change(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.mexeu(ui);
    }

    /// Uma caixa de marcar mudou (todas usam este handler; o `on_click` só vem da pessoa).
    pub fn chkSistema_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.mexeu(ui);
    }

    /// "Salvar".
    pub fn btnSalvarSistema_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.salvar(ui);
    }

    /// "Remover o token" / "Manter o token" da IA.
    pub fn btnRemoverTokenIa_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.alternar_o_remover(ui, false);
    }

    /// "Remover o token" / "Manter o token" dos embeddings.
    pub fn btnRemoverTokenEmbeddings_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.alternar_o_remover(ui, true);
    }

    /// "Testar conexão".
    pub fn btnTestarIa_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.testar(ui, false);
    }

    /// "Testar embeddings".
    pub fn btnTestarEmbeddings_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.testar(ui, true);
    }
}
