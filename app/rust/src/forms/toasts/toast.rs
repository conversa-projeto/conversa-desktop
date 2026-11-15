//! Os eventos do form frmToast: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! O toast de mensagem (5.3): um form destes por conversa, sem janela, só com o `Notification`.
//! Quem mostra e fecha é o `telas::toasts::ligacao`; aqui, o clique e os botões (5.4).

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmToast;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// A conversa do toast.
    pub conversa_id: i64,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmToast {
    /// O clique no corpo do toast: abre a conversa.
    pub fn ntfMensagem_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let conversa_id = self.data.conversa_id;
        // Fora deste handler: abrir a conversa mexe em outros forms (e solta este).
        ui.poster()
            .post(move |ui| crate::telas::toasts::ligacao::ao_clicar(ui, conversa_id));
    }

    /// Um botão do toast (5.4): "Marcar como lida" ou "Responder", pelo identificador.
    pub fn ntfMensagem_action(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Text(acao) = args else {
            return;
        };
        let (conversa_id, acao) = (self.data.conversa_id, acao.clone());
        ui.poster()
            .post(move |ui| crate::telas::toasts::ligacao::ao_tocar_no_botao(ui, conversa_id, &acao));
    }
}
