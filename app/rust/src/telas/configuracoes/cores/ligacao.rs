//! O quadro das cores no form (`forms/configuracoes/cores.json`, o `frmCores`), embutido no
//! `pnlCoresEmbutido` da aba Aparência › Tema das Configurações na primeira vez que ela aparece, e
//! pintado de novo a cada vez (e quando o tema ou as cores mudam, de onde for). Os handlers ficam
//! no `src/forms/configuracoes/cores.rs`.
//!
//! As cores editadas (9.12): cada `ColorEdit` do quadro tem o token dele (o [`campos`]) e mostra a
//! cor com o nome do token, que o `Ui` recalcula quando a paleta muda; o "Restaurar grupo" só
//! aparece com uma cor do grupo editada no tema de agora, e o "Restaurar todas" só vale com alguma.

use aylis::prelude::handles::ColorRef;
use aylis::prelude::*;

use conversa_modelo::cores_personalizadas::{GrupoDeCores, ModoDasCores, grupo};

use crate::generated::{Button, ColorEdit, FrmCores, FrmCoresComponents};
use crate::telas::configuracoes::tema::ligacao as tema;

/// Os campos de cor do quadro e o token de cada um (na ordem do `GRUPOS_DE_CORES`).
pub(crate) fn campos(c: &FrmCoresComponents) -> [(ColorEdit, &'static str); 17] {
    [
        (c.corPrimaria, "primaria"),
        (c.corItemSelecionado, "item_selecionado"),
        (c.corBadgeNaoLidas, "badge_nao_lidas"),
        (c.corStatusLida, "status_lida"),
        (c.corFundo, "fundo"),
        (c.corSuperficie, "superficie"),
        (c.corTopo, "topo"),
        (c.corMenuLateral, "menu_lateral"),
        (c.corDivisor, "divisor"),
        (c.corTextoPrimario, "texto_primario"),
        (c.corTextoSecundario, "texto_secundario"),
        (c.corBolhaPropria, "bolha_propria"),
        (c.corTextoBolhaPropria, "texto_bolha_propria"),
        (c.corBolhaOutro, "bolha_outro"),
        (c.corTextoBolhaOutro, "texto_bolha_outro"),
        (c.corErro, "erro"),
        (c.corOnline, "online"),
    ]
}

/// O "Restaurar grupo" de cada grupo e a chave dele.
pub(crate) fn botoes_dos_grupos(c: &FrmCoresComponents) -> [(Button, &'static str); 4] {
    [
        (c.btnRestaurarPrincipal, "principal"),
        (c.btnRestaurarSuperficies, "superficies"),
        (c.btnRestaurarBaloes, "baloes"),
        (c.btnRestaurarAvisos, "avisos"),
    ]
}

/// O token do campo de cor `sender`, se for um deles.
pub(crate) fn token_do_campo(c: &FrmCoresComponents, sender: ComponentId) -> Option<&'static str> {
    campos(c)
        .into_iter()
        .find(|(campo, _)| campo.id == sender)
        .map(|(_, token)| token)
}

/// O grupo do "Restaurar grupo" `sender`, se for um deles.
pub(crate) fn grupo_do_botao(c: &FrmCoresComponents, sender: ComponentId) -> Option<&'static GrupoDeCores> {
    botoes_dos_grupos(c)
        .into_iter()
        .find(|(botao, _)| botao.id == sender)
        .and_then(|(_, id)| grupo(id))
}

/// O quadro embutido no `pai`, se está.
pub fn embutido(ui: &Ui, pai: ComponentId) -> Option<FrmCoresComponents> {
    ui.children(pai)
        .iter()
        .find_map(|&form| FrmCores::components_of(ui, form))
}

/// Embute o quadro no `pai` (a aba Tema), se ainda não está, e o pinta com as escolhas de agora.
pub fn mostrar_em(ui: &mut Ui, pai: ComponentId) {
    let form = match embutido(ui, pai) {
        Some(c) => c.form.id,
        None => match FrmCores::create_in(ui, pai) {
            Ok(c) => {
                c.form.set_align(ui, Align::Client);
                c.form.id
            }
            Err(erro) => {
                tracing::error!(%erro, "as cores não entraram nas Configurações");
                return;
            }
        },
    };
    ui.with_form::<FrmCores>(form, |frm, ui| frm.pintar(ui));
}

/// O quadro embutido nas Configurações abertas, se está.
pub fn aberto(ui: &Ui) -> Option<FrmCoresComponents> {
    let configuracoes = super::super::ligacao::aberto(ui)?;
    embutido(ui, configuracoes.pnlCoresEmbutido.id)
}

/// O tema ou as cores mudaram: o quadro, se está nas Configurações, mostra os de agora. Num
/// handler do próprio quadro, a pintura vem logo depois dele.
pub fn repintar_se_aberto(ui: &mut Ui) {
    if let Some(c) = aberto(ui) {
        ui.with_form::<FrmCores>(c.form.id, |frm, ui| frm.pintar(ui));
    }
}

// O que está à mostra fica no `Data` do form: quem mexe nele é um método dele.
impl FrmCores {
    /// Pinta o quadro com as escolhas de agora: o tema pronto no seletor (e no `Data`, para o
    /// `on_change` que volta não valer). As amostras dos balões seguem a paleta sozinhas (as cores
    /// escritas com nome).
    pub(crate) fn pintar(&mut self, ui: &mut Ui) {
        let Some(c) = FrmCores::components_of(ui, self.form.id) else {
            return;
        };
        let pronto = tema::tema_pronto_escolhido(ui);
        self.data.tema_pronto = Some(pronto.id);
        c.segTemaPronto
            .set_item_index(ui, i64::try_from(pronto.indice()).unwrap_or_default());

        // As cores editadas (9.12), no tema de agora.
        let modo = tema::modo_de_agora(ui);
        let minhas = tema::cores_personalizadas(ui);
        c.lblEditandoCores.set_text(
            ui,
            match modo {
                ModoDasCores::Claro => aylis::tr(
                    "Editando as cores do tema claro. As alterações valem na hora e ficam salvas neste computador. Para editar o outro tema, troque entre claro e escuro acima.",
                ),
                ModoDasCores::Escuro => aylis::tr(
                    "Editando as cores do tema escuro. As alterações valem na hora e ficam salvas neste computador. Para editar o outro tema, troque entre claro e escuro acima.",
                ),
            },
        );
        c.btnRestaurarCores.set_enabled(ui, !minhas.do_modo(modo).is_empty());
        for (botao, id) in botoes_dos_grupos(&c) {
            let editado = grupo(id).is_some_and(|grupo| minhas.grupo_editado(modo, grupo));
            botao.set_visible(ui, editado);
        }
        // A cor pelo nome do token: o campo acompanha a paleta (e o `on_change` que volta, com a
        // cor de agora, não vale).
        for (campo, token) in campos(&c) {
            campo.set_color(ui, ColorRef::token(token));
        }
    }
}
