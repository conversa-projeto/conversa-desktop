//! Os eventos do form frmQuemPrecisaConfirmar: o código é seu. A IDE só acrescenta, no fim do
//! `impl`, os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A janela "Quem precisa confirmar" (7.19 e 7.26, ENV-24, ENV-27; W
//! `ConfirmacaoLeituraModal.vue`). Quem abre e lê a escolha é o
//! `telas::chat::quem_precisa_confirmar`; o × e o "Cancelar" fecham pelo `modal_result`, e aqui
//! ficam o Esc, o filtro, o preenchimento das linhas e o botão de confirmar.

#[allow(unused_imports)]
use aylis::prelude::*;

use aylis::controls::VirtualList;

use crate::generated::FrmQuemPrecisaConfirmar;
use crate::telas::chat::quem_precisa_confirmar::{self, Escolha};

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// Os membros, o filtro e os marcados, postos pelo `abrir`.
    pub(crate) escolha: Escolha,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmQuemPrecisaConfirmar {
    /// `on_key_down` (com `key_preview`, o form recebe antes dos campos): o Esc fecha sem escolher,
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

    /// O "Filtrar por nome" mudou: a lista filtra a cada letra (W `filtrados`), sem desmarcar.
    pub fn edtFiltroConfirmacao_change(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let termo = self.edtFiltroConfirmacao.text(ui);
        self.data.escolha.quem.filtrar(&termo);
        if let Some(c) = FrmQuemPrecisaConfirmar::components_of(ui, self.form.id) {
            quem_precisa_confirmar::mostrar_com(ui, &c, &self.data.escolha.quem);
        }
    }

    /// A lista pôs a linha `i` à vista (ou a reaproveitou para ela).
    pub fn lstQuemConfirma_bind(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(indice)) = args else {
            return;
        };
        let Ok(indice) = usize::try_from(*indice) else {
            return;
        };
        let visiveis = self.data.escolha.quem.visiveis();
        let (Some(&membro), Some(linha)) = (
            visiveis.get(indice),
            VirtualList::item(ui, self.lstQuemConfirma.id, indice),
        ) else {
            return;
        };
        let membro = membro.clone();
        let marcado = self.data.escolha.quem.marcado(membro.usuario_id);
        quem_precisa_confirmar::preencher(ui, self.form.id, linha, &membro, marcado);
    }

    /// O botão de confirmar ("Pronto" ou "Pedir confirmação"): com alguém marcado, guarda que foi
    /// ele e fecha; quem abriu lê a escolha no fechar.
    pub fn btnConfirmarEscolha_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if !self.data.escolha.quem.pode_confirmar() {
            return;
        }
        self.data.escolha.confirmada = true;
        let form = self.form.id;
        ui.poster().post(move |ui| {
            if ui.contains(form) {
                ui.set_modal_result(form, ModalResult::Ok);
            }
        });
    }
}
