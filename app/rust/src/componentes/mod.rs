//! Os componentes base do Conversa (TODO 1.6, FC-104): o que toda tela usa.
//!
//! - [`avatar`]: a classe `AvatarConversa` (GER-07), registrada no `Ui` por [`registrar`];
//! - [`dialogos`]: a confirmação, com a variante perigo, e o aviso (GER-03);
//! - [`faixa`]: a faixa de aviso não modal, no `Banner` do Aylis (GER-01);
//! - [`estado`]: Carregando, Vazio e Erro, no `frmEstado` (`forms/componentes/estado.json`) embutido na tela
//!   que precisa;
//! - [`seletor_de_emojis`]: os "Recentes" dos seletores de emoji, os mesmos em todos (7.28).
//!
//! Cores só pelos nomes da paleta (`docs/design/cores.md` §7.8) e textos só pelo `tr`
//! (`locales/pt-BR.json`). O teste `textos_e_cores` confere os dois.

pub mod avatar;
pub mod dialogos;
pub mod estado;
pub mod faixa;
pub mod seletor_de_emojis;

use aylis::core::Ui;

/// Põe no `Ui` as classes do app, antes de os forms carregarem (`app()` em `lib.rs`).
pub fn registrar(ui: &mut Ui) {
    ui.register_class::<avatar::AvatarConversa>("Conversa");
}
