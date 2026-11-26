//! A faixa de aviso não modal (GER-01; W `App.vue`, o `erro` no topo com ×; K `AvisosGlobais.kt`).
//!
//! É o `Banner` do Aylis que a tela põe no topo (`align: top`, `closable`, escondido no
//! começo). As cores vêm da paleta: na variante `danger`, o `erro` na faixa e no ícone e o
//! `danger_soft` (o `erro` a 10 %) no fundo (`docs/design/cores.md` §7.8). O `Snackbar` do Aylis
//! ficou de fora porque tem as cores dele, fora da paleta.
//!
//! Como no web, a faixa fica até a pessoa fechar no ×, e uma mensagem nova toma o lugar da
//! anterior.

use aylis::core::Ui;

use crate::generated::{Banner, BannerStyle};

/// O tipo do aviso: a variante do `Banner` (a cor e o ícone).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tom {
    Erro,
    Aviso,
    Informacao,
}

impl Tom {
    fn variante(self) -> BannerStyle {
        match self {
            Tom::Erro => BannerStyle::Danger,
            Tom::Aviso => BannerStyle::Warning,
            // A variante padrão do `Banner` é a de informação.
            Tom::Informacao => BannerStyle::Default,
        }
    }
}

/// Mostra `mensagem` na faixa (e `detalhe` abaixo, se houver), no lugar do que estava nela.
pub fn mostrar(ui: &mut Ui, faixa: Banner, tom: Tom, mensagem: &str, detalhe: &str) {
    faixa.set_style(ui, tom.variante());
    faixa.set_title(ui, mensagem);
    faixa.set_text(ui, detalhe);
    faixa.set_closable(ui, true);
    faixa.set_visible(ui, true);
}

/// O erro global (GER-01): a mensagem sozinha, na variante `danger`.
pub fn mostrar_erro(ui: &mut Ui, faixa: Banner, mensagem: &str) {
    mostrar(ui, faixa, Tom::Erro, mensagem, "");
}

/// Esconde a faixa (o × faz isso sozinho).
pub fn esconder(ui: &mut Ui, faixa: Banner) {
    faixa.set_visible(ui, false);
}

/// A faixa está na tela?
pub fn visivel(ui: &Ui, faixa: Banner) -> bool {
    faixa.visible(ui)
}
