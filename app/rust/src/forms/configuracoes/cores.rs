//! Os eventos do form frmCores: o código é seu. A IDE só acrescenta, no fim do `impl`, os
//! handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! O quadro das cores da aba Aparência › Tema das Configurações, embaixo do quadro "Tema" (8.13):
//! o tema pronto (8.22, FC-821) e as cores editadas à mão (9.12, FC-904). Quem embute e pinta é o
//! `telas::configuracoes::cores::ligacao`; as regras ficam no `conversa_modelo::temas_prontos` e no
//! `conversa_modelo::cores_personalizadas`, e quem põe as cores nas janelas é o
//! `telas::configuracoes::tema::ligacao`.

#[allow(unused_imports)]
use aylis::prelude::*;

use conversa_modelo::temas_prontos::TemaPronto;

use crate::generated::FrmCores;
use crate::telas::configuracoes::cores::ligacao;
use crate::telas::configuracoes::tema::ligacao as tema;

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
        let Some(pronto) = usize::try_from(*indice)
            .ok()
            .and_then(TemaPronto::do_indice)
            .filter(|pronto| self.data.tema_pronto != Some(pronto.id))
        else {
            return;
        };
        self.data.tema_pronto = Some(pronto.id);
        tema::escolher_o_tema_pronto(ui, pronto);
    }

    /// Um campo de cor (9.12; os 17 usam este handler): a pessoa escolheu outra cor para o token
    /// dele, no tema de agora.
    pub fn corPersonalizada_change(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let (EventArgs::Value(PropValue::String(cor)), Some(c)) = (args, FrmCores::components_of(ui, self.form.id))
        else {
            return;
        };
        let Some(token) = ligacao::token_do_campo(&c, sender) else {
            return;
        };
        // O `on_change` da cor posta pela tela (a do token agora) volta e não vale.
        if aylis::core::Color::from_hex(cor) == Some(ui.theme().color(token)) {
            return;
        }
        tema::definir_cor(ui, token, cor);
    }

    /// "Restaurar grupo" (9.12; os quatro usam este handler): as cores do grupo voltam às do tema
    /// pronto, no tema de agora.
    pub fn btnRestaurarGrupo_click(&mut self, ui: &mut Ui, sender: ComponentId, _args: &EventArgs) {
        let Some(grupo) = FrmCores::components_of(ui, self.form.id).and_then(|c| ligacao::grupo_do_botao(&c, sender))
        else {
            return;
        };
        let tokens: Vec<&str> = grupo.tons.iter().map(|tom| tom.token).collect();
        tema::restaurar_cores(ui, Some(&tokens));
    }

    /// "Restaurar todas" (9.12): todas as cores do tema de agora voltam às do tema pronto.
    pub fn btnRestaurarCores_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        tema::restaurar_cores(ui, None);
    }
}
