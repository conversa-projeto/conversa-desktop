//! O toque no toast pelo ativador COM (IR-19, resolvida no app; CON-12, DSK-05): o "Marcar como
//! lida" e o "Responder" com o texto digitado no toast, que o Windows entrega ao
//! `conversa_sistema::ativador` (também com o app fechado) ou que outra instância repassa (o
//! `abrir_de_novo`). Os argumentos dizem a ação e a conversa (com o app fechado, não há o form do
//! toast para dizer); o [`conversa_sistema::ativador::ler_toque`] os valida.
//!
//! - **antes de a lista da sessão chegar** (o app que o COM acabou de começar, na bandeja), o toque
//!   fica guardado e é tratado quando ela chega (o [`ao_carregar`], pela ponte da janela
//!   principal), como o link do `conversa://`;
//! - **só a conversa da lista da conta**: o toque de outra fica de fora;
//! - **"Marcar como lida"**: as não lidas vão ao servidor pelo núcleo, sem abrir a janela;
//! - **"Responder" com texto**: o texto vai pela fila de envio (`ToastsDeMensagem::responder`, que
//!   também marca a conversa como lida), sem abrir a janela; **sem texto**, a conversa abre com o
//!   campo focado, como o clique no toast.
//!
//! O texto é conteúdo de mensagem: nunca vai ao registro do app (só a conversa e o que aconteceu).

use aylis::prelude::*;
use conversa_dados::Nucleo;
use conversa_sistema::ativador::{AcaoDoToast, PedidoDoToque, ToqueNoToast, ler_toque};

use super::CAMPO_DA_RESPOSTA;

/// Os toques que esperam a lista da sessão, na ordem.
#[derive(Debug, Default)]
struct ToquesGuardados(Vec<PedidoDoToque>);

/// O toque no toast (o do ativador, posto na tela, ou o repassado por outra instância).
pub fn ao_tocar(ui: &mut Ui, toque: ToqueNoToast) {
    let Some(pedido) = ler_toque(&toque, CAMPO_DA_RESPOSTA) else {
        tracing::info!("o toque do toast não é de um botão do ativador: nada acontece");
        return;
    };
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    if *nucleo.conversas().assinar_carregada().borrow() {
        tratar(ui, &nucleo, pedido);
    } else {
        tracing::info!(
            conversa = pedido.conversa_id,
            "o toque do toast espera a lista da sessão"
        );
        ui.extension::<ToquesGuardados>().0.push(pedido);
    }
}

/// A lista da sessão carregou (`carregada`): os toques guardados são tratados.
pub fn ao_carregar(ui: &mut Ui, carregada: bool) {
    if !carregada {
        return;
    }
    let guardados = std::mem::take(&mut ui.extension::<ToquesGuardados>().0);
    if guardados.is_empty() {
        return;
    }
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    for pedido in guardados {
        tratar(ui, &nucleo, pedido);
    }
}

fn tratar(ui: &mut Ui, nucleo: &Nucleo, pedido: PedidoDoToque) {
    let conversa_id = pedido.conversa_id;
    if !nucleo.conversas().atuais().iter().any(|c| c.id == conversa_id) {
        tracing::info!(
            conversa = conversa_id,
            "o toque do toast é de uma conversa fora da lista da conta: nada acontece"
        );
        return;
    }
    match (pedido.acao, pedido.texto) {
        (AcaoDoToast::MarcarComoLida, _) => super::ligacao::marcar_como_lida(ui, conversa_id),
        (AcaoDoToast::Responder, Some(texto)) => responder(nucleo, conversa_id, texto),
        (AcaoDoToast::Responder, None) => {
            tracing::info!(conversa = conversa_id, "o Responder do toast sem texto abre a conversa");
            super::ligacao::ao_clicar(ui, conversa_id);
        }
    }
}

/// A resposta digitada no toast: pela fila de envio, fora da tela; a janela fica como estava.
fn responder(nucleo: &Nucleo, conversa_id: i64, texto: String) {
    let Some(toasts) = nucleo.toasts().cloned() else {
        return;
    };
    tracing::info!(conversa = conversa_id, "a resposta do toast vai para a fila de envio");
    nucleo.rt().spawn(async move {
        if let Err(erro) = toasts.responder(conversa_id, &texto).await {
            tracing::warn!(
                conversa = conversa_id,
                ?erro,
                "a resposta do toast não entrou na fila de envio"
            );
        }
    });
}
