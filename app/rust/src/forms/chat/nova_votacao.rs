//! Os eventos do form frmNovaVotacao: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A janela "Nova votação" (7.16, FC-517, ENV-22; W `EnqueteModal.vue`; K `NovaVotacao.kt`). Quem
//! abre, confere e cria é o `telas::chat::nova_votacao`; o × e o "Cancelar" fecham pelo
//! `modal_result`, e aqui ficam o Esc e o repasse de cada mudança.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmNovaVotacao;
use crate::telas::chat::nova_votacao;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O chat que abriu a janela.
    pub(crate) chat: Option<ComponentId>,
    /// A conversa (o grupo) da votação.
    pub(crate) conversa_id: i64,
    /// O `PUT /enquete` no ar: o "Criar votação" fica desligado.
    pub(crate) criando: bool,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmNovaVotacao {
    /// `on_key_down` (com `key_preview`, o form recebe antes dos campos): o Esc fecha sem criar,
    /// como o clique fora do web. Fecha depois do handler (a instância do form está com ele).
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

    /// "Criar votação": confere de novo e manda (depois do handler, com o form livre).
    pub fn btnCriarVotacao_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let form = self.form.id;
        ui.poster().post(move |ui| {
            if let Some(v) = FrmNovaVotacao::components_of(ui, form) {
                nova_votacao::criar(ui, &v);
            }
        });
    }

    /// A pergunta mudou: o "Criar votação" acompanha (W `valida`, um `computed`).
    pub fn edtPergunta_change(&mut self, ui: &mut Ui, _sender: crate::generated::Edit, _value: String) {
        self.conferir_depois(ui);
    }

    /// O × de uma opção: ela sai, e as de baixo sobem.
    pub fn btnRemoverOpcao_click(&mut self, ui: &mut Ui, sender: crate::generated::Button) {
        let (form, botao) = (self.form.id, sender.id);
        ui.poster().post(move |ui| {
            if let Some(v) = FrmNovaVotacao::components_of(ui, form) {
                nova_votacao::remover(ui, &v, botao);
            }
        });
    }

    /// Uma opção mudou: o mesmo da pergunta.
    pub fn edtOpcao_change(&mut self, ui: &mut Ui, _sender: crate::generated::Edit, _value: String) {
        self.conferir_depois(ui);
    }

    /// "+ Adicionar opção": a próxima linha, até 12.
    pub fn btnAdicionarOpcao_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let form = self.form.id;
        ui.poster().post(move |ui| {
            if let Some(v) = FrmNovaVotacao::components_of(ui, form) {
                nova_votacao::adicionar(ui, &v);
            }
        });
    }

    /// "Permitir várias escolhas": não muda o que vale, mas vai no pedido.
    pub fn chkMultipla_change(&mut self, ui: &mut Ui, _sender: crate::generated::CheckBox, _value: bool) {
        self.conferir_depois(ui);
    }

    /// "Definir data final": a data e a hora aparecem (ou somem), com o erro delas.
    pub fn chkComPrazo_change(&mut self, ui: &mut Ui, _sender: crate::generated::CheckBox, _value: bool) {
        self.conferir_depois(ui);
    }

    /// A data ou a hora mudou.
    pub fn prazo_change(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.conferir_depois(ui);
    }
}

impl FrmNovaVotacao {
    /// Confere a janela depois do handler (a instância do form está com ele: o `criando` só se lê
    /// com o form livre).
    fn conferir_depois(&self, ui: &mut Ui) {
        let form = self.form.id;
        ui.poster().post(move |ui| {
            if let Some(v) = FrmNovaVotacao::components_of(ui, form) {
                nova_votacao::conferir(ui, &v);
            }
        });
    }
}
