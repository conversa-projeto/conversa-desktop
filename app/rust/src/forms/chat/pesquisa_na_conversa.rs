//! Os eventos do form frmPesquisaNaConversa: o código é seu. A IDE só acrescenta, no fim do
//! `impl`, os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A barra da pesquisa na conversa (8.6, FC-524, PES-01), embaixo do cabeçalho do chat. Quem a
//! cria, abre, fecha e preenche é o `telas::chat::pesquisa`; aqui ficam o Enter e o Esc do campo,
//! a lupa, o × e o preenchimento das linhas. O trabalho vai depois do handler: dentro dele, a
//! instância do form está com o handler, e a pesquisa (que está no `Data`) não seria achada.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmPesquisaNaConversa;
use crate::telas::chat::pesquisa::{self, PesquisaNaConversa};

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// A conversa, o termo pesquisado e os resultados.
    pub(crate) pesquisa: PesquisaNaConversa,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmPesquisaNaConversa {
    /// O Enter pesquisa o que está no campo (W `@keyup.enter`); o Esc fecha a barra e limpa. Os
    /// dois ficam com a tecla (o Esc não chega ao `cancel_button` da janela).
    pub fn edtPesquisaNaConversa_key_down(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Key(tecla) = args else {
            return;
        };
        let pesquisar = match tecla.key {
            Key::Enter if !tecla.repeat => true,
            Key::Escape => false,
            _ => return,
        };
        ui.reply("handled", true);
        let form = self.form.id;
        if pesquisar {
            ui.poster().post(move |ui| pesquisa::pesquisar_o_campo(ui, form));
        } else {
            ui.poster().post(move |ui| pesquisa::fechar_a_barra(ui, form));
        }
    }

    /// A lupa: pesquisa o que está no campo, como o Enter.
    pub fn btnBuscarNaConversa_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let form = self.form.id;
        ui.poster().post(move |ui| pesquisa::pesquisar_o_campo(ui, form));
    }

    /// O ×: fecha a barra e limpa a pesquisa.
    pub fn btnFecharPesquisa_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let form = self.form.id;
        ui.poster().post(move |ui| pesquisa::fechar_a_barra(ui, form));
    }

    /// A lista pôs a linha `i` à vista (ou a reaproveitou para ela).
    pub fn lstResultadosPesquisa_bind(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(indice)) = args else {
            return;
        };
        let Ok(indice) = usize::try_from(*indice) else {
            return;
        };
        let (Some(linha), Some(p)) = (
            self.data.pesquisa.linhas().get(indice).cloned(),
            FrmPesquisaNaConversa::components_of(ui, self.form.id),
        ) else {
            return;
        };
        let termo = self.data.pesquisa.termo().to_owned();
        pesquisa::preencher(ui, &p, indice, &linha, &termo);
    }
}
