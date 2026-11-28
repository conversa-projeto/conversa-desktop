//! O começo do app pelos argumentos da linha de comando (`conversa_sistema::argumentos`), os do
//! próprio processo (o `main`) e os que outra instância repassa (o [`super::ligacao::abrir_de_novo`],
//! pela instância única da 1.17):
//! - o `--minimizado` do iniciar com o Windows (TODO 5.7, FC-615, DSK-08): a janela principal nasce
//!   escondida, só na bandeja, como a escondida pelo X (2.19); o clique no ícone e o "Abrir
//!   Conversa" a trazem. Repassado por outra instância, a janela fica onde está;
//! - o link do `conversa://` (TODO 5.8, o [`super::links`]): a conversa abre quando a lista da
//!   sessão chega. O link recusado não abre nada (no começo, a janela abre como sempre);
//! - as tarefas da Jump List (TODO 9.10, o [`super::jump_list`]): a "Nova conversa" espera a lista
//!   como o link; o "Sair do Conversa" no começo sai antes, no `main`;
//! - o `-ToastActivated` do ativador COM do toast (IR-19): o app sobe na bandeja, como o
//!   `--minimizado`, e o toque chega pela fábrica (o `crate::telas::toasts::ativacao`).

use aylis::prelude::*;
use conversa_sistema::argumentos::ArgumentosDoApp;

use crate::generated::FrmPrincipal;

/// Os argumentos do começo (o `main`, antes do `run`): com o `--minimizado`, a janela principal
/// nasce escondida (o `set_start_hidden` do Aylis: o form abre, sem janela à mostra), e a minha
/// presença e a recarga da lista vão como as da janela escondida na bandeja (2.16, 2.7). O link do
/// `conversa://` fica guardado até a lista carregar.
pub fn usar_os_argumentos(ui: &mut Ui, argumentos: &ArgumentosDoApp) {
    if argumentos.recusados > 0 {
        tracing::info!(
            recusados = argumentos.recusados,
            "o link do conversa:// não está no formato: nada abre"
        );
    }
    if let Some(link) = argumentos.link {
        super::links::guardar(ui, link);
    }
    // A "Nova conversa" da Jump List (9.10) espera a lista da sessão, como o link.
    if argumentos.nova_conversa {
        super::jump_list::guardar_a_nova_conversa(ui);
    }
    // O toque no toast vindo nos argumentos (o repassado; o do ativador COM chega pela fábrica)
    // também espera a lista.
    if let Some(toque) = argumentos.toque.clone() {
        crate::telas::toasts::ativacao::ao_tocar(ui, toque);
    }
    if !argumentos.minimizado {
        return;
    }
    let Some(principal) = FrmPrincipal::components(ui).map(|c| c.form.id) else {
        return;
    };
    ui.set_start_hidden(principal, true);
    if let Some(nucleo) = crate::telas::nucleo(ui) {
        nucleo.definir_janela_visivel(false);
    }
    crate::telas::janela_escondida::definir(ui, false);
    tracing::info!("o app abre na bandeja, sem janela (o iniciar com o Windows)");
}

/// Se o pedido de outra instância traz a janela para a frente: sim, menos com o `--minimizado` (o
/// iniciar com o Windows de novo, com o app já aberto: ele continua onde está) e com o link do
/// `conversa://` recusado (nada acontece) e com o "Sair do Conversa" da Jump List (o app fecha).
pub fn trazer_a_janela(argumentos: &ArgumentosDoApp) -> bool {
    argumentos.recusados == 0 && !argumentos.minimizado && !argumentos.sair
}
