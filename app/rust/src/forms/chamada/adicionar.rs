//! Os eventos do form frmAdicionarAChamada: o código é seu. A IDE só acrescenta, no fim do
//! `impl`, os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A janela "Adicionar à chamada" (6.19, CHA-14; W `CallWindow.vue`, o modal "Adicionar à
//! chamada"). Quem abre e manda adicionar é o `telas::chamada::adicionar`; o × e o "Cancelar"
//! fecham pelo `modal_result`, e aqui ficam o Esc, o filtro, o preenchimento das linhas e o
//! "Adicionar".

#[allow(unused_imports)]
use aylis::prelude::*;

use aylis::controls::VirtualList;

use crate::generated::FrmAdicionarAChamada;
use crate::telas::chamada::adicionar::{self, Escolha};

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// Os contatos fora da chamada, o filtro e os marcados, postos pelo `abrir`.
    pub(crate) escolha: Escolha,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmAdicionarAChamada {
    /// `on_key_down` (com `key_preview`): o Esc fecha sem adicionar. Fecha depois do handler (a
    /// instância do form está com ele).
    pub fn form_key_down(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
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
    }

    /// O "Filtrar por nome" mudou: a lista filtra a cada letra, sem desmarcar.
    pub fn edtFiltroAdicionar_change(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let termo = self.edtFiltroAdicionar.text(ui);
        self.data.escolha.quem.filtrar(&termo);
        if let Some(c) = FrmAdicionarAChamada::components_of(ui, self.form.id) {
            adicionar::mostrar_com(ui, &c, &self.data.escolha.quem);
        }
    }

    /// A lista pôs a linha `i` à vista (ou a reaproveitou para ela).
    pub fn lstAdicionar_bind(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(indice)) = args else {
            return;
        };
        let Ok(indice) = usize::try_from(*indice) else {
            return;
        };
        let visiveis = self.data.escolha.quem.visiveis();
        let (Some(&contato), Some(linha)) = (
            visiveis.get(indice),
            VirtualList::item(ui, self.lstAdicionar.id, indice),
        ) else {
            return;
        };
        let contato = contato.clone();
        let marcado = self.data.escolha.quem.marcado(contato.usuario_id);
        adicionar::preencher(ui, self.form.id, linha, &contato, marcado);
    }

    /// "Adicionar": com alguém marcado, guarda que foi ele e fecha; quem abriu manda adicionar.
    pub fn btnConfirmarAdicionar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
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
