//! Os eventos do form frmAgendar: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A janela "Agendar mensagem" (7.24, FC-514, ENV-13; W `AgendarMensagemModal.vue`; K
//! `AgendarMensagem`). Quem abre e lê o horário escolhido é o `telas::chat::agendadas`; o × e o
//! "Cancelar" fecham pelo `modal_result`, e aqui ficam o Esc, a conferência de cada mudança e o
//! "Agendar".

#[allow(unused_imports)]
use aylis::prelude::*;

use time::OffsetDateTime;

use crate::generated::FrmAgendar;
use crate::telas::chat::agendadas;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O instante escolhido, posto pelo "Agendar" (já conferido com o relógio da hora do clique).
    pub(crate) quando: Option<OffsetDateTime>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmAgendar {
    /// `on_key_down` (com `key_preview`, o form recebe antes dos campos): o Esc fecha sem agendar,
    /// como o × do web. Fecha depois do handler (a instância do form está com ele).
    pub fn form_key_down(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) -> Result<(), String> {
        if let EventArgs::Key(tecla) = args
            && tecla.key == Key::Escape
        {
            let form = self.form.id;
            ui.poster().post(move |ui| {
                if ui.contains(form) {
                    ui.set_modal_result(form, ModalResult::Cancel);
                }
            });
        }
        Ok(())
    }

    /// A "Data" mudou: o erro e o "Agendar" acompanham (W `erro`, um `computed`).
    pub fn dteData_change(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(a) = FrmAgendar::components_of(ui, self.form.id) {
            agendadas::conferir(ui, &a);
        }
    }

    /// A "Hora" mudou: o mesmo da "Data".
    pub fn tmeHora_change(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(a) = FrmAgendar::components_of(ui, self.form.id) {
            agendadas::conferir(ui, &a);
        }
    }

    /// "Agendar": confere de novo (o relógio andou com a janela aberta, como no Kotlin) e, valendo,
    /// guarda o instante e fecha; quem abriu manda a mensagem no fechar.
    pub fn btnConfirmarAgendar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let Some(a) = FrmAgendar::components_of(ui, self.form.id) else {
            return;
        };
        let Some(quando) = agendadas::conferir(ui, &a) else {
            return;
        };
        self.data.quando = Some(quando);
        let form = self.form.id;
        ui.poster().post(move |ui| {
            if ui.contains(form) {
                ui.set_modal_result(form, ModalResult::Ok);
            }
        });
    }
}
