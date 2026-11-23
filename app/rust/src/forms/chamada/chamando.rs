//! Os eventos do form frmChamando: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A janela de quem liga e da chamada sem a janela dela (6.6, até a 6.13): quem mostra e fecha é o
//! `telas::chamada::chamando`, pelo estado do gerenciador; aqui, o botão vermelho e o "×". Cada um
//! vai para fora do handler: o que ele faz mexe neste form (ou o solta).

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmChamando;
use crate::telas::chamada::chamando;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmChamando {
    /// O "×" (e o Alt+F4): a chamada continua, e a janela vai para a barra de tarefas. Só o botão
    /// vermelho (ou o fim da chamada) a fecha.
    pub fn form_close_query(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ui.cancel_close();
        let form = self.form.id;
        ui.poster().post(move |ui| chamando::minimizar(ui, form));
    }

    /// O botão vermelho: "Cancelar" enquanto chama, "Sair da chamada" nela (o comando único).
    pub fn btnDesligar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ui.poster().post(crate::telas::chamada::desligar);
    }

    /// Um botão da miniatura da barra de tarefas (6.12): o primeiro é o botão vermelho, o mesmo
    /// comando da janela e da bandeja. Até a IR-80 (o ícone do app na miniatura), o `buttons` do
    /// `tskChamando` fica vazio e nenhum botão aparece.
    pub fn tskChamando_button(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        if matches!(args, EventArgs::Value(aylis::core::PropValue::Int(0))) {
            ui.poster().post(crate::telas::chamada::desligar);
        }
    }
}
