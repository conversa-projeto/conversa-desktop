//! Os eventos do form frmPastas: o código é seu. A IDE só acrescenta, no fim do `impl`, os
//! handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! O painel "Pastas" da conversa direta (3.21, FC-223, CON-17), à direita do chat. Quem abre e
//! fecha é o `telas::pastas::ligacao` (o botão "Pastas de mensagens" do cabeçalho do chat); as
//! regras estão em `crate::telas::pastas`. O que a linha da lista e o menu da pasta fazem é ligado
//! pelo código (`ligacao`): as linhas são cópias do modelo, e o menu sai do form ao abrir. No pé,
//! as sugestões da IA (3.23, FC-225, CON-18).

#[allow(unused_imports)]
use aylis::prelude::*;

use aylis::controls::VirtualList;

use crate::generated::FrmPastas;
use crate::telas::pastas::ligacao::{self, Tela};
use crate::telas::pastas::{PastaNaTela, SugestaoNaTela};

/// O estado do form: cada painel aberto tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O ViewModel e a ponte, postos pelo `abrir`. Caem com o form.
    pub(crate) tela: Option<Tela>,
    /// As pastas à mostra, na ordem da lista (o `on_bind` preenche a linha `i` com a `i`).
    pub(crate) pastas: Vec<PastaNaTela>,
    /// O nome da outra pessoa da direta, para as dicas e os textos do menu.
    pub(crate) outra_pessoa: String,
    /// As sugestões da IA pendentes, na ordem da lista delas.
    pub(crate) sugestoes: Vec<SugestaoNaTela>,
    /// Pondo sugestões na pasta: o ✓ espera.
    pub(crate) aceitando: bool,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmPastas {
    /// O X, e o Esc que ninguém usou (o X é o `cancel_button` do form): o painel fecha, depois do
    /// clique (não se libera o form no meio do handler dele), e o foco vai para o campo de
    /// mensagem do chat aberto.
    pub fn btnFechar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ui.poster().post(|ui| {
            ligacao::fechar(ui);
            crate::telas::chat::ligacao::focar_o_campo(ui);
        });
    }

    /// "Nova pasta": o campo do nome no topo, com o foco.
    pub fn btnNovaPasta_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(c) = FrmPastas::components_of(ui, self.form.id) {
            ligacao::comecar_a_criar(ui, &c);
        }
    }

    /// No nome da pasta nova, o Enter cria e o Esc desiste (só do campo: o painel fica). Tudo aqui
    /// dentro: esconder o campo tira o foco dele, e a saída (`on_exit`, deste form) espera o
    /// handler terminar sem levar a resposta da tecla (o `claim_question` do Aylis 0.12; era o
    /// contorno da IR-46), e acha o campo já escondido.
    pub fn edtNovaPasta_key_down(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Key(tecla) = args else {
            return;
        };
        let criar = match tecla.key {
            Key::Enter if !tecla.repeat => true,
            Key::Escape => false,
            _ => return,
        };
        ui.reply("handled", true);
        if let Some(c) = FrmPastas::components_of(ui, self.form.id) {
            let vm = self.data.tela.as_ref().map(|tela| &tela.vm);
            ligacao::terminar_a_criacao(ui, &c, vm, self.data.pastas.is_empty(), criar);
        }
    }

    /// O foco saiu do nome da pasta nova: cria, como o Enter (o `blur` do web).
    pub fn edtNovaPasta_exit(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let (Some(c), Some(tela)) = (FrmPastas::components_of(ui, self.form.id), &self.data.tela) {
            ligacao::confirmar_a_criacao(ui, &c, &tela.vm, self.data.pastas.is_empty());
        }
    }

    /// A lista pôs a linha `i` à vista (ou a reaproveitou para ela).
    pub fn lstPastas_bind(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(indice)) = args else {
            return;
        };
        let Ok(indice) = usize::try_from(*indice) else {
            return;
        };
        let (Some(pasta), Some(linha)) = (
            self.data.pastas.get(indice),
            VirtualList::item(ui, self.lstPastas.id, indice),
        ) else {
            return;
        };
        ligacao::preencher_pasta(ui, self.form.id, linha, pasta, &self.data.outra_pessoa);
    }

    /// "Sugerir pastas": a IA analisa as mensagens recentes que ainda não estão em pasta.
    pub fn btnSugerirPastas_click(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(tela) = &self.data.tela {
            tela.vm.sugerir();
        }
    }

    /// A lista das sugestões pôs a linha `i` à vista (ou a mediu, ou a reaproveitou).
    pub fn lstSugestoes_bind(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(indice)) = args else {
            return;
        };
        let Ok(indice) = usize::try_from(*indice) else {
            return;
        };
        let (Some(sugestao), Some(linha)) = (
            self.data.sugestoes.get(indice),
            VirtualList::item(ui, self.lstSugestoes.id, indice),
        ) else {
            return;
        };
        ligacao::preencher_sugestao(ui, self.form.id, linha, sugestao, self.data.aceitando);
    }

    /// "Aceitar todas": as pendentes vão para as pastas, uma chamada por pasta.
    pub fn btnAceitarTodas_click(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(tela) = &self.data.tela {
            tela.vm.aceitar_todas();
        }
    }
}
