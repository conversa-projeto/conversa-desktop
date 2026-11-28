//! Os eventos do form frmInserirCodigo: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A janela "Inserir código" (7.29, FC-515, ENV-10; W `CodigoModal.vue`; K `InserirCodigo.kt`).
//! Quem abre e decide o que fazer no fechar é o `telas::chat::codigo`; o × e o "Cancelar" fecham
//! pelo `modal_result`, e aqui ficam o Esc, o Ctrl+Enter, a linguagem, a conferência do código e
//! os dois botões.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmInserirCodigo;
use crate::telas::chat::codigo_no_campo::{self as codigo, Escolha, Origem};

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O chat que abriu a janela (o código vai para ele).
    pub(crate) chat: Option<ComponentId>,
    /// De onde veio o código: o "+" › "Código", o texto longo colado ou a peça do campo.
    pub(crate) origem: Origem,
    /// O botão que fechou a janela (`None`: o Esc, o × ou o "Cancelar").
    pub(crate) escolha: Option<Escolha>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmInserirCodigo {
    /// `on_key_down` (com `key_preview`, o form recebe antes do editor): o Esc fecha como o
    /// "Cancelar"; o Ctrl+Enter é o "Inserir na mensagem" (e, editando a peça, o "Salvar"), como
    /// o `Mod-Enter` do CodeMirror do web.
    pub fn form_key_down(
        &mut self,
        ui: &mut Ui,
        sender: crate::generated::Form,
        value: aylis::prelude::KeyEvent,
    ) -> Result<(), String> {
        let _ = sender;
        let form = self.form.id;
        let sem_outras = !value.modifiers.alt && !value.modifiers.shift && !value.modifiers.meta;
        if value.key == Key::Escape && !value.modifiers.ctrl && sem_outras {
            ui.suppress_key();
            ui.poster().post(move |ui| {
                if ui.contains(form) {
                    ui.set_modal_result(form, ModalResult::Cancel);
                }
            });
        } else if value.key == Key::Enter && value.modifiers.ctrl && sem_outras {
            ui.suppress_key();
            let escolha = if matches!(self.data.origem, Origem::Editando(_)) {
                Escolha::Salvar
            } else {
                Escolha::Inserir
            };
            codigo::escolher(ui, &mut self.data, form, escolha);
        }
        Ok(())
    }

    /// A linguagem mudou: o realce do editor acompanha (W o `langCompartment`).
    pub fn cbxLinguagemCodigo_change(&mut self, ui: &mut Ui, sender: crate::generated::ComboBox, value: String) {
        let _ = (sender, value);
        if let Some(v) = FrmInserirCodigo::components_of(ui, self.form.id) {
            codigo::trocou_a_linguagem(ui, &v);
        }
    }

    /// "Enviar" (editando a peça, "Salvar"): o código vai sozinho, na hora, e a janela fecha.
    pub fn btnEnviarCodigo_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        let escolha = if matches!(self.data.origem, Origem::Editando(_)) {
            Escolha::Salvar
        } else {
            Escolha::Enviar
        };
        codigo::escolher(ui, &mut self.data, self.form.id, escolha);
    }

    /// "Inserir na mensagem": o código vira uma peça no campo, e a janela fecha.
    pub fn btnInserirCodigo_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let _ = sender;
        codigo::escolher(ui, &mut self.data, self.form.id, Escolha::Inserir);
    }

    /// O código mudou: os botões só com código (W `temCodigo`).
    pub fn memCodigo_change(&mut self, ui: &mut Ui, sender: crate::generated::Memo, value: String) {
        let _ = (sender, value);
        if let Some(v) = FrmInserirCodigo::components_of(ui, self.form.id) {
            codigo::conferir(ui, &v);
        }
    }
}
