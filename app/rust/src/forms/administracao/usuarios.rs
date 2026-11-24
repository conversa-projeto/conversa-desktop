//! Os eventos do form frmUsuarios: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A aba Pessoas › Usuários das Configurações (8.18 e 8.19, FC-815, FC-817). Quem embute e mostra
//! é o `telas::administracao::ligacao`; as regras estão em `crate::telas::administracao` e no
//! `conversa_modelo::administracao`.

#[allow(unused_imports)]
use aylis::prelude::*;

use aylis::controls::VirtualList;

use crate::generated::FrmUsuarios;
use crate::telas::administracao::PessoaNaLista;
use crate::telas::administracao::ligacao::{self, TelaDosUsuarios};

/// O estado do form: um por vez que a aba aparece (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O ViewModel e a ponte, postos ao embutir. Caem com o form.
    pub(crate) tela: Option<TelaDosUsuarios>,
    /// As pessoas à mostra, na ordem da lista (o `on_bind` preenche a linha `i` com a `i`).
    pub(crate) pessoas: Vec<PessoaNaLista>,
    /// A pessoa aberta (a linha marcada).
    pub(crate) escolhida: Option<i64>,
    /// "É um bot de IA" no "Novo usuário", posto pela pessoa ou pelo código.
    pub(crate) bot_novo: bool,
    /// Um "Novo usuário" indo ao servidor.
    pub(crate) criando: bool,
    /// A versão do "Novo usuário" já posta nos campos (a nova os esvazia).
    pub(crate) versao_do_novo: u64,
    /// A pessoa e a versão do ramal já postas nos campos (a nova os preenche).
    pub(crate) versao_do_ramal: Option<(i64, u64)>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmUsuarios {
    /// "Novo usuário": o formulário vazio.
    pub fn btnNovoUsuario_click(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(tela) = &self.data.tela {
            tela.vm.abrir_o_novo();
        }
    }

    /// "Cancelar": o formulário fecha.
    pub fn btnCancelarNovo_click(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(tela) = &self.data.tela {
            tela.vm.fechar_o_novo();
        }
    }

    /// "Criar".
    pub fn btnCriarUsuario_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.criar(ui);
    }

    /// "É um bot de IA": troca os campos (pessoa ou bot).
    pub fn swtBotNovo_change(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Bool(bot)) = args else {
            return;
        };
        // O `on_change` do `set_checked` pelo código também vem: só a troca do valor conhecido vale.
        if self.data.bot_novo == *bot {
            return;
        }
        self.data.bot_novo = *bot;
        let ia = self.data.tela.as_ref().is_some_and(|t| t.vm.ia());
        self.conferir_o_novo(ui, ia);
        ui.invalidate();
    }

    /// Um campo do "Novo usuário" mudou (os cinco usam este handler): o "Criar" só com tudo.
    pub fn edtNovo_change(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let ia = self.data.tela.as_ref().is_some_and(|t| t.vm.ia());
        self.conferir_o_novo(ui, ia);
    }

    /// "Atualizar": lê a lista de novo.
    pub fn btnAtualizarUsuarios_click(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(tela) = &self.data.tela {
            tela.vm.carregar();
        }
    }

    /// "Salvar ramal" / "Criar ramal".
    pub fn btnSalvarRamal_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.salvar_o_ramal(ui);
    }

    /// "Excluir ramal": confirma e apaga.
    pub fn btnExcluirRamal_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.excluir_o_ramal(ui);
    }

    /// A lista pôs a linha `i` à vista (ou a reaproveitou para ela).
    pub fn lstUsuarios_bind(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(indice)) = args else {
            return;
        };
        let Ok(indice) = usize::try_from(*indice) else {
            return;
        };
        let (Some(pessoa), Some(linha)) = (
            self.data.pessoas.get(indice),
            VirtualList::item(ui, self.lstUsuarios.id, indice),
        ) else {
            return;
        };
        let aberta = self.data.escolhida == Some(pessoa.id);
        ligacao::preencher_linha(ui, self.form.id, linha, pessoa, aberta);
    }
}
