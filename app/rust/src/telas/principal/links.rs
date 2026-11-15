//! O link do `conversa://` (TODO 5.8, FC-617, CON-12, DSK-28): `conversa://conversa/<id>` abre a
//! conversa ao lado da lista, na seção Chat (o mesmo do clique na linha, 3.13; W `App.vue`
//! `abrirConversaPorId`). O `?mensagem=` é o salto do FC-505 (Etapa 7): até lá, só a conversa.
//!
//! O link já chega validado (`conversa_sistema::protocolo::ler_link`: só ids numéricos) e ainda é
//! de fora: só abre a conversa que está na lista da conta (as arquivadas também). Antes de a lista
//! da sessão carregar (o app que acabou de abrir, o login), o link fica guardado e abre quando ela
//! chega (o [`ao_carregar`], pela ponte da janela principal); um só, o mais novo. Os ids não vão
//! ao registro do app.

use aylis::prelude::*;
use conversa_dados::Nucleo;
use conversa_sistema::protocolo::LinkDoConversa;

use super::Secao;

/// O link que espera a lista da sessão.
#[derive(Debug, Default)]
struct LinkGuardado(Option<LinkDoConversa>);

/// O link do começo do app (o `main`): fica guardado até a lista carregar (a janela principal
/// ainda não abriu).
pub fn guardar(ui: &mut Ui, link: LinkDoConversa) {
    ui.extension::<LinkGuardado>().0 = Some(link);
}

/// O link que outra instância repassou: abre agora, com a lista já carregada; senão, fica
/// guardado até ela.
pub fn pedir(ui: &mut Ui, link: LinkDoConversa) {
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    if *nucleo.conversas().assinar_carregada().borrow() {
        abrir(ui, &nucleo, link);
    } else {
        guardar(ui, link);
    }
}

/// A lista da sessão carregou (`carregada`): o link guardado abre, ou fica de fora se a conversa
/// não é da conta.
pub fn ao_carregar(ui: &mut Ui, carregada: bool) {
    if !carregada {
        return;
    }
    let Some(link) = ui.extension::<LinkGuardado>().0.take() else {
        return;
    };
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    abrir(ui, &nucleo, link);
}

/// Abre a conversa do link, se ela está na lista da conta.
fn abrir(ui: &mut Ui, nucleo: &Nucleo, link: LinkDoConversa) {
    let da_conta = nucleo
        .conversas()
        .atuais()
        .iter()
        .any(|conversa| conversa.id == link.conversa_id);
    if !da_conta {
        tracing::info!("o link do conversa:// é de uma conversa fora da lista da conta: nada abre");
        return;
    }
    super::ligacao::mostrar_secao(ui, Secao::Chat);
    match crate::telas::chat::ligacao::abrir(ui, nucleo, link.conversa_id) {
        Ok(_) => tracing::info!(
            com_mensagem = link.mensagem_id.is_some(),
            "o link do conversa:// abriu a conversa"
        ),
        Err(erro) => tracing::error!(%erro, "a conversa do link não abriu"),
    }
}
