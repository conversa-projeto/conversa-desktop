//! Os eventos do form frmPrincipal: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! Protótipo P1 (TODO 0.5): a janela principal vazia, com o tema do projeto e o ícone de
//! bandeja. O que a bandeja faz de verdade (fechar para a bandeja, contador) é a Etapa 2.19.

#[allow(unused_imports)]
use iron::prelude::*;

use crate::generated::{FrmPrincipal, servidor};
use crate::telas;

/// Os itens do menu da bandeja (`menu_items` do `trayIcone` em `forms/principal.json`).
pub const MENU_ABRIR: &str = "Abrir Conversa";
pub const MENU_SAIR: &str = "Sair do Conversa";

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O assistente do servidor já foi conferido (mostrar de novo, pela bandeja, não reabre).
    assistente_visto: bool,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmPrincipal {
    /// Clique no ícone da bandeja: traz a janela para a frente.
    pub fn trayIcone_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.trazer_para_frente(ui);
    }

    /// Menu da bandeja: "Abrir Conversa" traz a janela; "Sair do Conversa" fecha o app.
    pub fn trayIcone_menu(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Text(item) = args else { return };
        match item.as_str() {
            MENU_ABRIR => self.trazer_para_frente(ui),
            // Fechar o form principal encerra o aplicativo (`Ui::close`).
            MENU_SAIR => {
                ui.close(self.form.id);
            }
            _ => {}
        }
    }

    fn trazer_para_frente(&self, ui: &mut Ui) {
        // Já aberto, o `show` só traz para a frente.
        let _ = ui.show(self.form.id);
    }

    /// Ao mostrar a janela pela primeira vez: sem servidor salvo, o assistente do servidor
    /// (TODO 1.13). Fechar o assistente sem salvar fecha o app, como voltar da primeira tela no
    /// Kotlin: sem o servidor, nada funciona.
    pub fn form_show(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if self.data.assistente_visto {
            return;
        }
        self.data.assistente_visto = true;
        let Some(nucleo) = telas::nucleo(ui) else {
            return; // os testes de tela sem o núcleo
        };
        if nucleo.servidor().atual().is_some() {
            return;
        }
        let principal = self.form.id;
        let aberto = servidor::abrir_assistente(ui, move |ui, salvo| {
            if !salvo {
                tracing::info!("o assistente do servidor fechou sem salvar: o app fecha");
                ui.close(principal);
            }
        });
        if let Err(erro) = aberto {
            tracing::error!(%erro, "o assistente do servidor não abriu");
        }
    }
}
