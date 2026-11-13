//! Os eventos do form frmChat: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A conversa aberta (3.2, FC-300, CON-09), ao lado da lista. Quem abre e fecha é o
//! `telas::chat::ligacao` (o clique na linha da lista e a direta da "Nova conversa"); as regras
//! estão em `crate::telas::chat`.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmChat;
use crate::telas::chat::ligacao::{self, Tela};

/// O estado do form: cada chat aberto tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O ViewModel e a ponte, postos pelo `abrir`. Caem com o form.
    pub(crate) tela: Option<Tela>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmChat {
    /// O avatar: no grupo, o "Dados do grupo" (2.14).
    pub fn pnlAvatar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) -> Result<(), String> {
        let Some(tela) = &self.data.tela else {
            return Ok(());
        };
        ligacao::abrir_o_grupo(ui, &tela.vm).map_err(|erro| erro.to_string())
    }

    /// "Participantes e anexos" (só no grupo): o mesmo painel do avatar.
    pub fn btnParticipantes_click(
        &mut self,
        ui: &mut Ui,
        _sender: ComponentId,
        _args: &EventArgs,
    ) -> Result<(), String> {
        let Some(tela) = &self.data.tela else {
            return Ok(());
        };
        ligacao::abrir_o_grupo(ui, &tela.vm).map_err(|erro| erro.to_string())
    }

    /// A linha do título mudou de largura (a janela, o painel do grupo): o título vai até onde
    /// cabe, com a pílula "Bot" logo depois.
    pub fn lytLinhaTitulo_resize(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(c) = FrmChat::components_of(ui, self.form.id) {
            ligacao::ajustar_o_titulo(ui, &c);
        }
    }
}
