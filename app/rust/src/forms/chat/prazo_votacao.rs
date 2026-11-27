//! Os eventos do form frmPrazoVotacao: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A janela "Data final" da votação (7.15; W o "Definir data final"/"Alterar data final" do
//! `BolhaEnquete.vue`, com o `CampoDataHora`). Quem abre e manda a data é o
//! `telas::chat::enquete`; o × e o "Cancelar" fecham pelo `modal_result`, e aqui ficam o Esc, a
//! conferência de cada mudança, o "Salvar" e o "Tirar data".

#[allow(unused_imports)]
use aylis::prelude::*;

use time::OffsetDateTime;

use crate::generated::FrmPrazoVotacao;
use crate::telas::chat::enquete;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// A escolha, posta pelo "Salvar" (`Some(Some)`, já conferida com o relógio da hora do clique)
    /// ou pelo "Tirar data" (`Some(None)`).
    pub(crate) escolha: Option<Option<OffsetDateTime>>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmPrazoVotacao {
    /// `on_key_down` (com `key_preview`): o Esc fecha sem mudar, como o "Cancelar" do web.
    pub fn form_key_down(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Form,
        value: aylis::prelude::KeyEvent,
    ) -> Result<(), String> {
        if value.key == Key::Escape {
            let form = self.form.id;
            ui.poster().post(move |ui| {
                if ui.contains(form) {
                    ui.set_modal_result(form, ModalResult::Cancel);
                }
            });
        }
        Ok(())
    }

    /// A data ou a hora mudou: o erro e o "Salvar" acompanham (W `erroNovoPrazo`).
    pub fn prazo_change(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(p) = FrmPrazoVotacao::components_of(ui, self.form.id) {
            enquete::conferir_o_prazo(ui, &p);
        }
    }

    /// "Salvar": confere de novo (o relógio andou com a janela aberta) e, valendo, fecha; quem abriu
    /// manda a data no fechar.
    pub fn btnSalvarPrazo_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(p) = FrmPrazoVotacao::components_of(ui, self.form.id) else {
            return;
        };
        let Some(quando) = enquete::conferir_o_prazo(ui, &p) else {
            return;
        };
        self.data.escolha = Some(Some(quando));
        self.fechar_com_ok(ui);
    }

    /// "Tirar data": a votação fica sem data final.
    pub fn btnTirarPrazo_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.data.escolha = Some(None);
        self.fechar_com_ok(ui);
    }
}

impl FrmPrazoVotacao {
    /// Fecha com o "OK" depois do handler (a instância do form está com ele).
    fn fechar_com_ok(&self, ui: &mut Ui) {
        let form = self.form.id;
        ui.poster().post(move |ui| {
            if ui.contains(form) {
                ui.set_modal_result(form, ModalResult::Ok);
            }
        });
    }
}
