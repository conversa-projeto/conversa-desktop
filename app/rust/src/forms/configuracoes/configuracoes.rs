//! Os eventos do form frmConfiguracoes: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! As Configurações da seção da barra (8.2, FC-804, CFG-01). Quem embute e mostra é o
//! `telas::configuracoes::ligacao`; as regras (os menus, as abas e as permissões) estão em
//! `crate::telas::configuracoes`.

#[allow(unused_imports)]
use aylis::prelude::*;

use conversa_modelo::permissoes::PermissoesDeUso;

use crate::generated::{FrmConfiguracoes, FrmConfiguracoesComponents};
use crate::telas::configuracoes::Aba;
use crate::telas::configuracoes::ligacao::{self, Tela};

/// O estado do form: um por sessão (`self.data`).
#[derive(Default)]
pub struct Data {
    /// A ponte das permissões, posta ao embutir. Cai com o form.
    pub(crate) tela: Option<Tela>,
    /// A aba à mostra.
    pub(crate) aba: Aba,
    /// As permissões de agora (as abas que a pessoa vê).
    pub(crate) permissoes: PermissoesDeUso,
    /// O que o Windows tem no `Run` (5.7), pela última conferência ou mudança; `None` antes de
    /// conferir ou quando não deu.
    pub(crate) iniciar: Option<bool>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmConfiguracoes {
    /// Um menu à esquerda (os dez usam este handler): a primeira aba dele que a pessoa vê.
    pub fn btnGrupo_click(&mut self, ui: &mut Ui, sender: ComponentId, _args: &EventArgs) {
        let Some(c) = self.componentes(ui) else {
            return;
        };
        if let Some(grupo) = ligacao::grupo_do_botao(&c, sender) {
            self.abrir_o_grupo(ui, grupo);
        }
    }

    /// Uma sub-aba (as treze usam este handler).
    pub fn btnAba_click(&mut self, ui: &mut Ui, sender: ComponentId, _args: &EventArgs) {
        let Some(c) = self.componentes(ui) else {
            return;
        };
        if let Some(aba) = ligacao::aba_do_botao(&c, sender) {
            self.mostrar_a_aba(ui, aba);
        }
    }

    /// "Iniciar com o Windows" (5.7): a pessoa ligou ou desligou a chave.
    pub fn swtIniciarComOWindows_change(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let (EventArgs::Value(PropValue::Bool(ligar)), Some(c)) = (args, self.componentes(ui)) else {
            return;
        };
        // O `on_change` também vem do código (a conferência e a volta da recusa põem na chave o
        // que o Windows tem): só a troca do valor conhecido vai ao Windows.
        if self.data.iniciar != Some(!*ligar) {
            return;
        }
        ligacao::definir_o_iniciar(ui, c, *ligar);
    }

    /// "Limpar cache" (4.6).
    pub fn btnLimparCache_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(c) = self.componentes(ui) {
            ligacao::limpar_o_cache(ui, c);
        }
    }

    fn componentes(&self, ui: &Ui) -> Option<FrmConfiguracoesComponents> {
        FrmConfiguracoes::components_of(ui, self.form.id)
    }
}
