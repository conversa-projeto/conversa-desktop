//! Os eventos do form frmCores: o código é seu. A IDE só acrescenta, no fim do `impl`, os
//! handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! O quadro das cores da aba Aparência › Tema das Configurações, embaixo do quadro "Tema" (8.13):
//! o tema pronto (8.22, FC-821). Quem embute e pinta é o `telas::configuracoes::cores::ligacao`;
//! as regras ficam no `conversa_modelo::temas_prontos`, e quem põe as cores nas janelas é o
//! `telas::configuracoes::tema::ligacao`.

#[allow(unused_imports)]
use aylis::prelude::*;

use conversa_modelo::temas_prontos::TemaPronto;

use crate::generated::FrmCores;

/// O estado do form (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O tema pronto à mostra no seletor (a chave). O `on_change` do valor posto pelo código volta
    /// com ele e não vale.
    pub(crate) tema_pronto: Option<&'static str>,
}

// Os handlers têm o nome do componente (`segTemaPronto_change`).
#[allow(non_snake_case)]
impl FrmCores {
    /// O seletor do tema pronto (8.22): "Padrão", "Teams", "WhatsApp" ou "Messenger".
    pub fn segTemaPronto_change(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(indice)) = args else {
            return;
        };
        // Só a troca do valor conhecido vale (o mesmo de novo não grava nem repinta).
        let Some(tema) = usize::try_from(*indice)
            .ok()
            .and_then(TemaPronto::do_indice)
            .filter(|tema| self.data.tema_pronto != Some(tema.id))
        else {
            return;
        };
        self.data.tema_pronto = Some(tema.id);
        crate::telas::configuracoes::tema::ligacao::escolher_o_tema_pronto(ui, tema);
    }
}
