//! Os eventos do form frmAcessos: o código é seu. A IDE só acrescenta, no fim do `impl`, os
//! handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! Pessoas › Usuários das Configurações (8.11, 8.12, 8.18 e 8.19; FC-808, FC-813, FC-815, FC-817;
//! CFG-08, CFG-11). Quem embute e mostra é o `telas::configuracoes::acessos::ligacao`; as regras
//! estão em `conversa_modelo::acessos` e em `conversa_modelo::administracao`.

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
    /// "É um bot de IA" no "Novo usuário", posto pela pessoa ou pelo código.
    pub(crate) bot_novo: bool,
    /// A versão do "Novo usuário" já posta nos campos (a nova os esvazia).
    pub(crate) versao_do_novo: u64,
    /// A pessoa e a versão do ramal já postas nos campos (a nova os preenche).
    pub(crate) versao_do_ramal: Option<(i64, u64)>,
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

    /// "Novo usuário": o formulário vazio.
    pub fn btnNovoUsuario_click(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(tela) = &self.data.tela {
            tela.vm.abrir_o_novo();
        }
    }

    /// "Atualizar": lê a lista de novo.
    pub fn btnAtualizarUsuarios_click(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(tela) = &self.data.tela {
            tela.vm.carregar();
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
        self.conferir_o_novo(ui);
        ui.invalidate();
    }

    /// Um campo do "Novo usuário" mudou (os cinco usam este handler): o "Criar" só com tudo.
    pub fn edtNovo_change(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.conferir_o_novo(ui);
    }

    /// "Salvar ramal" / "Criar ramal".
    pub fn btnSalvarRamal_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.salvar_o_ramal(ui);
    }

    /// "Excluir ramal": confirma e apaga.
    pub fn btnExcluirRamal_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.excluir_o_ramal(ui);
    }
}
