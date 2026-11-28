//! Os eventos do form frmChatDaLigacao: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A janela do chat de uma ligação, só para ler (TODO 6.29, FC-727, CHA-26): quem abre, preenche e
//! fecha é o `telas::chat_da_ligacao::ligacao`; aqui, o "Abrir o chat completo", o Esc e o "×".

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmChatDaLigacao;
use crate::telas::chat_da_ligacao::ligacao;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmChatDaLigacao {
    /// O "×": o chat sai com a janela.
    pub fn form_close(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let janela = self.form.id;
        ui.poster().post(move |ui| ligacao::fechar(ui, janela));
    }

    /// O Esc fecha a janela (o menu ou a seleção do chat ficam com ele antes).
    pub fn form_key_down(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        if let EventArgs::Key(tecla) = args
            && tecla.key == Key::Escape
            && tecla.modifiers == Modifiers::default()
        {
            let janela = self.form.id;
            ui.poster().post(move |ui| ligacao::fechar(ui, janela));
            ui.reply("handled", true);
        }
    }

    /// "Abrir o chat completo" (W `ChatDaChamada.vue`, o `emit('abrir')`): a conversa do grupo
    /// abre na janela principal, e esta fecha.
    pub fn btnAbrirChatCompleto_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let janela = self.form.id;
        ui.poster().post(move |ui| ligacao::abrir_o_completo(ui, janela));
    }
}
