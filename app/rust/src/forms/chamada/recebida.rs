//! Os eventos do form frmChamadaRecebida: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A janela da chamada recebida (6.7) e o toast dela: quem mostra e fecha é o
//! `telas::chamada::ligacao`, pelo estado do gerenciador; aqui, os botões, o "×" e o toque no toast.
//! Cada um vai para fora do handler: o que ele faz mexe neste form (ou o solta).

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmChamadaRecebida;
use crate::telas::chamada::ligacao;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmChamadaRecebida {
    /// O "×" da janela: ela só esconde, e o toque continua (o toast a traz de volta).
    pub fn form_close(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ui.poster().post(ligacao::escondida_pelo_x);
    }

    pub fn btnRecusar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ui.poster().post(ligacao::recusar);
    }

    pub fn btnAtender_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ui.poster().post(|ui| ligacao::atender(ui, false));
    }

    /// "Atender só assistindo" (só na chamada de vídeo): entra com a câmera desligada.
    pub fn btnSoAssistir_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ui.poster().post(|ui| ligacao::atender(ui, true));
    }

    /// O clique no corpo do toast: a janela volta para a frente.
    pub fn ntfChamada_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ui.poster().post(ligacao::ao_clicar_no_toast);
    }

    /// Um botão do toast ("Atender" ou "Recusar"), pelo identificador.
    pub fn ntfChamada_action(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Text(acao) = args else {
            return;
        };
        let acao = acao.clone();
        ui.poster().post(move |ui| ligacao::ao_tocar_no_botao(ui, &acao));
    }
}
