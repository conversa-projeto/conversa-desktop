//! Os eventos do form frmSelecaoNoChat: o código é seu. A IDE só acrescenta, no fim do `impl`, os
//! handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A barra "N selecionadas" com "Pôr na pasta" e o "×" (7.27, FC-527, ENV-29), no alto das
//! mensagens do chat da direta. Quem a cria, mostra e esconde é o `telas::chat::selecao`, onde
//! estão as regras; a lista das pastas (o `Popover`) é ligada lá, pelo código.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmSelecaoNoChat;
use crate::telas::chat::{ligacao, selecao};

/// O estado do form: a seleção fica no `Ui` (o `telas::chat::selecao`).
#[derive(Default)]
pub struct Data {}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmSelecaoNoChat {
    /// O Esc com o foco na barra: a seleção sai, e o foco volta ao campo (W `aoTeclarSelecao`).
    pub fn form_key_down(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Key(tecla) = args else {
            return;
        };
        if tecla.key == Key::Escape && tecla.modifiers == Modifiers::default() {
            ui.reply("handled", true);
            limpar_o_chat(ui);
        }
    }

    /// O "×": a seleção sai, e o foco volta ao campo.
    pub fn btnLimparSelecaoNoChat_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        limpar_o_chat(ui);
    }

    /// "Pôr na pasta": a lista das pastas da conversa abre embaixo do botão (ou fecha).
    pub fn btnPorNaPasta_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let barra = self.form.id;
        ui.poster()
            .post(move |ui| selecao::alternar_o_menu_das_pastas(ui, barra));
    }
}

/// A seleção do chat aberto sai, e o foco volta ao campo dele, depois do handler.
fn limpar_o_chat(ui: &mut Ui) {
    ui.poster().post(|ui| {
        if let Some((c, _)) = ligacao::aberto(ui) {
            selecao::limpar(ui, c.form.id);
        }
        ligacao::focar_o_campo(ui);
    });
}
