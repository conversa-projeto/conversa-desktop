//! O toast de mensagem com o `Notification` do Aylis (TODO 5.3, FC-603): **um `frmToast` por
//! conversa**, com o número dela ([`super::id_da_notificacao`]), porque o clique no corpo do toast
//! (o `on_click`) não diz qual toast foi: o form diz a conversa. Mostrar de novo troca o toast da
//! conversa (o mesmo número); fechar tira o toast e solta o form.
//!
//! - o toast segue o núcleo ([`ao_avisar`], ligado pela ponte da janela principal), que também diz
//!   quando ele fecha (5.5: o contador zerado, a arquivada, a conversa aberta e, todos, o fim da
//!   sessão);
//! - o clique traz a janela (também da bandeja), mostra o Chat e abre a conversa recarregando
//!   (3.13, FC-314), pelo mesmo caminho do link do `conversa://` (5.8): só a da lista da conta.
//!   Desde a ativação por protocolo (CON-12, o [`super::servico`]), o clique e o "Responder" chegam
//!   como o link (o `abrir_de_novo`, também com o app fechado); o [`ao_clicar`] fica para o toque
//!   que ainda vier pelo `Activated` com o [`conversa_sistema::toast::CLIQUE`];
//! - com o "não perturbe" (5.10), nada sai (o [`super::deve_mostrar`]);
//! - os botões (5.4, FC-604): "Marcar como lida" vê as não lidas da conversa pelo núcleo, sem abrir
//!   a janela; "Responder" abre a conversa com o campo focado, como o clique; com o ativador COM
//!   (IR-19, o [`super::ativacao`]), os dois vão em segundo plano, e o texto digitado no toast vai
//!   pela fila de envio, também com o app fechado;
//! - sem o serviço de notificações do sistema (os testes de tela que não o põem, o app sem
//!   plataforma), nada sai: o Aylis mostraria o texto dentro da janela, e o toast não é isso.

use std::collections::BTreeMap;

use aylis::prelude::*;
use conversa_dados::{AvisoDeToast, Nucleo};
use conversa_modelo::permissoes_do_windows::Uso;
use conversa_modelo::toast::ToastDeMensagem;

use super::{
    ACAO_LIDA, ACAO_RESPONDER, acoes_do_toast, corpo_do_toast, deve_mostrar, id_da_notificacao, titulo_do_toast,
};
use crate::generated::{FrmPrincipal, FrmToast};
use crate::telas::principal::hora_local;
use crate::telas::principal::ligacao::{abrir_a_conversa_da_conta, trazer_para_frente};

/// Os `frmToast` abertos, por conversa.
#[derive(Default)]
struct ToastsNaTela(BTreeMap<i64, ComponentId>);

/// O aviso do núcleo: mostra ou fecha o toast da conversa.
pub fn ao_avisar(ui: &mut Ui, aviso: &AvisoDeToast) {
    match aviso {
        AvisoDeToast::Mostrar(toast) => mostrar(ui, toast),
        AvisoDeToast::Fechar(conversa_id) => fechar(ui, *conversa_id),
        AvisoDeToast::FecharTodos => fechar_todos(ui),
    }
}

/// O form do toast da conversa: o aberto, ou um novo.
fn form_da_conversa(ui: &mut Ui, conversa_id: i64) -> Option<ComponentId> {
    if let Some(&form) = ui.extension_ref::<ToastsNaTela>().and_then(|t| t.0.get(&conversa_id)) {
        return Some(form);
    }
    let form = match ui.create_form_instance("frmToast") {
        Ok(form) => form,
        Err(erro) => {
            tracing::warn!(conversa = conversa_id, %erro, "o form do toast não abriu");
            return None;
        }
    };
    ui.with_form::<FrmToast>(form, move |frm, _| frm.data.conversa_id = conversa_id);
    ui.extension::<ToastsNaTela>().0.insert(conversa_id, form);
    Some(form)
}

fn mostrar(ui: &mut Ui, toast: &ToastDeMensagem) {
    let conversa_id = toast.conversa_id;
    if !deve_mostrar(ui, toast) {
        tracing::debug!(conversa = conversa_id, "o toast não sai agora");
        return;
    }
    if ui.services().notifications.is_none() {
        tracing::debug!(
            conversa = conversa_id,
            "sem as notificações do sistema: o toast não sai"
        );
        return;
    }
    // As notificações desligadas no Windows (8.9): o aviso, uma vez por abertura; o toast vai do
    // mesmo jeito (o Windows o descarta, e a leitura errada não cala ninguém). A leitura vai de
    // novo, para o próximo.
    if crate::telas::permissoes::avisar_se_bloqueado(ui, Uso::Notificar) {
        tracing::info!(conversa = conversa_id, "as notificações do Windows estão desligadas");
    } else {
        crate::telas::permissoes::conferir(ui);
    }
    let Some(numero) = id_da_notificacao(conversa_id) else {
        return;
    };
    let Some(c) = form_da_conversa(ui, conversa_id).and_then(|form| FrmToast::components_of(ui, form)) else {
        return;
    };
    let hora = hora_local(toast.quando, conversa_registro::fuso_local(toast.quando));
    c.ntfMensagem.set_title(ui, titulo_do_toast(toast, &hora));
    c.ntfMensagem.set_text(ui, corpo_do_toast(&toast.corpo));
    let foto = toast
        .avatar
        .as_ref()
        .filter(|foto| foto.is_file())
        .map(|foto| foto.display().to_string());
    c.ntfMensagem.set_image(ui, foto.unwrap_or_default());
    c.ntfMensagem.set_notification_id(ui, i64::from(numero));
    c.ntfMensagem.set_actions(ui, &acoes_do_toast());
    // Só os ids no registro: nada do título nem do corpo.
    match aylis::controls::Notification::show(ui, c.ntfMensagem.id) {
        Ok(()) => tracing::info!(conversa = conversa_id, mensagem = toast.mensagem_id, "o toast apareceu"),
        Err(erro) => tracing::warn!(conversa = conversa_id, %erro, "o toast não apareceu"),
    }
}

/// Tira o toast da conversa e solta o form dele.
fn fechar(ui: &mut Ui, conversa_id: i64) {
    let Some(form) = ui.extension::<ToastsNaTela>().0.remove(&conversa_id) else {
        return;
    };
    if let Some(c) = FrmToast::components_of(ui, form)
        && let Err(erro) = aylis::controls::Notification::cancel(ui, c.ntfMensagem.id)
    {
        tracing::warn!(conversa = conversa_id, %erro, "o toast não saiu da central de notificações");
    }
    ui.free(form);
}

/// O fim da sessão (5.5): todos os toasts saem da central, e os forms deles são soltos.
fn fechar_todos(ui: &mut Ui) {
    let conversas: Vec<i64> = ui.extension::<ToastsNaTela>().0.keys().copied().collect();
    for conversa_id in conversas {
        fechar(ui, conversa_id);
    }
}

/// O clique no toast (o `on_click` do `frmToast`): o toast fecha, a janela vem para a frente no
/// Chat e a conversa abre, recarregando as mensagens se já estava aberta (3.13, FC-314).
pub fn ao_clicar(ui: &mut Ui, conversa_id: i64) {
    tracing::info!(conversa = conversa_id, "clique no toast");
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    if let Some(toasts) = nucleo.toasts() {
        toasts.fechar(conversa_id);
    }
    abrir_a_conversa(ui, &nucleo, conversa_id);
}

/// Um botão do toast (o `on_action` do `frmToast`, com o identificador do botão).
pub fn ao_tocar_no_botao(ui: &mut Ui, conversa_id: i64, acao: &str) {
    match acao {
        ACAO_LIDA => marcar_como_lida(ui, conversa_id),
        // Pelo `Activated` (sem o ativador COM), sem o texto: abre a conversa com o campo focado,
        // como o clique. Com o ativador, o texto chega pelo `super::ativacao`.
        ACAO_RESPONDER => ao_clicar(ui, conversa_id),
        _ => tracing::warn!(conversa = conversa_id, "botão de toast desconhecido"),
    }
}

/// "Marcar como lida": o núcleo fecha o toast e vê as não lidas da conversa, fora da tela; a janela
/// fica como estava.
pub(crate) fn marcar_como_lida(ui: &mut Ui, conversa_id: i64) {
    tracing::info!(conversa = conversa_id, "o botão do toast marca a conversa como lida");
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    let Some(toasts) = nucleo.toasts().cloned() else {
        return;
    };
    nucleo.rt().spawn(async move {
        toasts.marcar_como_lida(conversa_id).await;
    });
}

/// A janela à frente (também a escondida na bandeja, pelo X ou pelo `--minimizado` da 5.7), no Chat,
/// com a conversa aberta (e o campo focado), pelo mesmo caminho do link do `conversa://` (5.8): a
/// conversa que não está na lista da conta não abre, e a seção fica.
fn abrir_a_conversa(ui: &mut Ui, nucleo: &Nucleo, conversa_id: i64) {
    let Some(principal) = FrmPrincipal::components(ui).map(|c| c.form.id) else {
        return;
    };
    trazer_para_frente(ui, principal);
    match abrir_a_conversa_da_conta(ui, nucleo, conversa_id) {
        Ok(true) => {}
        Ok(false) => tracing::info!(
            conversa = conversa_id,
            "a conversa do toast não está na lista da conta: nada abre"
        ),
        Err(erro) => tracing::warn!(conversa = conversa_id, %erro, "a conversa do toast não abriu"),
    }
}
