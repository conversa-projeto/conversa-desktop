//! A Jump List (TODO 9.10, FC-908, DSK-28): "Nova conversa" e "Sair do Conversa" no menu do clique
//! direito no botão do app na barra de tarefas. As tarefas estão no form (o `tasks` do `tskBarra`
//! do `principal.json`, aplicadas pelo `Taskbar` do Aylis); cada uma abre o executável com o
//! argumento dela (`conversa_sistema::argumentos`, o [`ARGUMENTO_NOVA_CONVERSA`] e o
//! [`ARGUMENTO_SAIR`]).
//!
//! - **Com o app aberto**, a instância nova repassa os argumentos pela instância única (o contorno
//!   da IR-16, 1.17) e sai; o `abrir_de_novo` da janela principal traz a janela e pede a tarefa
//!   aqui: a "Nova conversa" é a busca da lista (o Ctrl+K, 8.10), e o "Sair do Conversa" é o da
//!   bandeja (com a pergunta antes, se há arquivo subindo).
//! - **Com o app fechado** (a Jump List fica no botão fixado), a "Nova conversa" abre o app e espera
//!   a lista da sessão, como o link do `conversa://` (5.8); o "Sair do Conversa" sai no `main`, antes
//!   de abrir qualquer coisa.
//!
//! [`ARGUMENTO_NOVA_CONVERSA`]: conversa_sistema::argumentos::ARGUMENTO_NOVA_CONVERSA
//! [`ARGUMENTO_SAIR`]: conversa_sistema::argumentos::ARGUMENTO_SAIR

use aylis::prelude::*;
use conversa_modelo::atalhos::Atalho;

/// A "Nova conversa" que espera a lista da sessão.
#[derive(Debug, Default)]
struct NovaConversaGuardada(bool);

/// A "Nova conversa" do começo do app (o `main`): fica guardada até a lista carregar.
pub fn guardar_a_nova_conversa(ui: &mut Ui) {
    ui.extension::<NovaConversaGuardada>().0 = true;
}

/// A "Nova conversa" que outra instância repassou: agora, com a lista já carregada; senão, fica
/// guardada até ela.
pub fn pedir_a_nova_conversa(ui: &mut Ui) {
    let carregada = crate::telas::nucleo(ui).is_some_and(|nucleo| *nucleo.conversas().assinar_carregada().borrow());
    if carregada {
        abrir_a_nova_conversa(ui);
    } else {
        guardar_a_nova_conversa(ui);
    }
}

/// A lista da sessão carregou: a "Nova conversa" guardada vai.
pub fn ao_carregar(ui: &mut Ui, carregada: bool) {
    if !carregada || !std::mem::take(&mut ui.extension::<NovaConversaGuardada>().0) {
        return;
    }
    abrir_a_nova_conversa(ui);
}

fn abrir_a_nova_conversa(ui: &mut Ui) {
    tracing::info!("a \"Nova conversa\" da Jump List abre a busca da lista");
    super::atalhos::executar(ui, Atalho::NovaConversa);
}

/// O "Sair do Conversa" que outra instância repassou: o mesmo da bandeja.
pub fn sair(ui: &mut Ui) {
    tracing::info!("o \"Sair do Conversa\" da Jump List fecha o app");
    crate::generated::principal::pedir_a_saida(ui);
}
