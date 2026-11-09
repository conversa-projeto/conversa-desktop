//! O que a IDE do Iron refaz a cada "Gerar código" (não edite): o acesso tipado aos
//! componentes, a struct de cada form e o registro. O código dos forms é seu, em
//! `src/forms/`.

use iron::prelude::Ui;
use iron::prelude::instances::form_handler;

pub mod components;
pub use components::*;

#[path = "../src/forms/principal.rs"]
pub mod principal;

/// Registra as classes dos forms (cada form aberto ganha a instância dele), os handlers e
/// as classes dos pacotes de código.
pub fn register(ui: &mut Ui) {
    ui.register_form_class("frmPrincipal", FrmPrincipal::bind);
    ui.register_handler(
        "frmPrincipal.trayIcone_click",
        form_handler(FrmPrincipal::trayIcone_click),
    );
    ui.register_handler(
        "frmPrincipal.trayIcone_menu",
        form_handler(FrmPrincipal::trayIcone_menu),
    );
}
