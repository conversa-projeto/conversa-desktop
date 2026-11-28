//! Os eventos do form frmJanelaConversa: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A janela de conversa separada (TODO 9.6, FC-903, CON-10, DSK-16; doc 03 §7.5): um `frmChat`
//! dentro da zona de soltar arquivos, no mesmo processo, com o mesmo núcleo (o mesmo socket e o
//! mesmo banco) da janela principal. Quem abre, fecha e guarda o lugar é o
//! `telas::janela_conversa::ligacao`; aqui, o foco, o minimizar, o × e as teclas.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmJanelaConversa;
use crate::telas::janela_conversa::ligacao;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmJanelaConversa {
    /// A janela ganhou o foco: a conversa dela vira a aberta e a em foco (o toast dela não sai, a
    /// presença diz esta conversa), e o chat vê de novo o que está à mostra (3.10).
    pub fn form_activate(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let janela = self.form.id;
        ligacao::ativou(ui, janela, true);
    }

    /// A janela perdeu o foco: nada mais é visto nela até voltar, e o toast da conversa volta a
    /// sair (a não ser que a principal, com a mesma conversa, esteja com o foco).
    pub fn form_deactivate(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let janela = self.form.id;
        ligacao::ativou(ui, janela, false);
    }

    /// Minimizou: como sem o foco (e a presença considera as outras janelas).
    pub fn form_minimize(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let janela = self.form.id;
        ligacao::minimizou(ui, janela, true);
    }

    /// Voltou de minimizada.
    pub fn form_restore(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let janela = self.form.id;
        ligacao::minimizou(ui, janela, false);
    }

    /// O × (e o Alt+F4): a janela já escondeu; o lugar dela fica guardado e o form sai, depois
    /// deste handler.
    pub fn form_close(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let janela = self.form.id;
        ui.poster().post(move |ui| ligacao::fechar(ui, janela));
    }

    /// Uma tecla que nenhum controle usou (3.19): a letra digitada fora de um campo de texto vai
    /// para o campo de mensagem do chat desta janela.
    pub fn form_key_down(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        if let EventArgs::Key(tecla) = args {
            ligacao::levar_a_tecla_ao_campo(ui, self.form.id, tecla);
        }
    }

    /// Arquivos soltos sobre a janela (4.14; doc 03 §7.2, "a janela de conversa separada aceita
    /// soltar no campo"): vão para a faixa do campo do chat dela, sem enviar.
    pub fn zonJanelaConversa_change(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        if let EventArgs::Text(juntos) = args {
            ligacao::soltar(ui, self.form.id, sender, juntos);
        }
    }

    /// Arquivos do sistema passando por cima da janela (4.14): a camada "Solte para enviar o
    /// arquivo", como na principal.
    pub fn zonJanelaConversa_file_enter(&mut self, ui: &mut Ui, sender: ComponentId, _args: &EventArgs) {
        crate::telas::chat::soltar::mostrar_a_camada_em(ui, sender, true);
    }

    /// Saíram, foram soltos ou o arrasto acabou (4.14): a camada some.
    pub fn zonJanelaConversa_file_leave(&mut self, ui: &mut Ui, sender: ComponentId, _args: &EventArgs) {
        crate::telas::chat::soltar::mostrar_a_camada_em(ui, sender, false);
    }
}
