//! A sugestão de texto da IA no campo de mensagem (TODO 7.30, FC-523, ENV-25; W
//! `composables/useSugestaoIa.ts` e `editor/sugestao.ts`; K `feature/chat` `SugestaoIa.kt`).
//!
//! - **Quando pede:** a cada mudança no campo, a espera recomeça; depois de 600 ms parado
//!   ([`ESPERA_SUGESTAO`]), com o cursor no fim, sem seleção, com 3 caracteres ou mais e sem a
//!   lista do "@" aberta, o `POST /ia/sugestao` leva o texto até o cursor. Só com a IA do servidor
//!   e a escolha da pessoa ligadas (o `SugestoesRepositorio`). Voltar a digitar larga o pedido de
//!   antes (o servidor cancela o da IA).
//! - **Como mostra:** o `Memo` do Aylis não desenha texto fantasma depois do cursor (o web põe a
//!   continuação em cinza dentro do editor); aqui ela vai numa faixa logo acima do campo, com o ✨
//!   e "Tab para aceitar" (o chip do Kotlin, com a tecla do web).
//! - **Aceitar:** o Tab no campo (como o web no computador) ou o clique na faixa acrescenta a
//!   continuação no fim do texto, com o cursor depois dela, como se fosse digitada (o rascunho e o
//!   "digitando" acompanham). A sugestão só vale enquanto o campo continua como estava quando ela
//!   foi pedida: qualquer mudança a tira.
//! - O texto e a sugestão nunca vão ao registro.

use aylis::controls::Memo;
use aylis::prelude::*;
use conversa_modelo::sugestao::{ESPERA_SUGESTAO, pode_pedir_sugestao, texto_para_sugestao};
use tokio::task::AbortHandle;

use super::mencoes;
use crate::generated::{FrmChat, FrmChatComponents};

/// A sugestão do chat aberto, no `Ui` (um chat por vez).
#[derive(Default)]
struct SugestaoDoChat {
    /// O form do chat dela.
    form: Option<ComponentId>,
    /// A espera e o pedido em andamento: largados a cada mudança.
    pedido: Option<AbortHandle>,
    /// A sugestão à mostra: o texto do campo quando foi pedida e a continuação.
    atual: Option<(String, String)>,
}

impl SugestaoDoChat {
    fn largar(&mut self) {
        if let Some(pedido) = self.pedido.take() {
            pedido.abort();
        }
        self.atual = None;
    }
}

/// O texto, o começo e o fim da seleção do campo (em caracteres).
fn campo(ui: &Ui, c: &FrmChatComponents) -> Option<(String, usize, usize)> {
    let memo = ui.get::<Memo>(c.memMensagem.id)?;
    let inicio = memo.sel_start();
    Some((memo.text.clone(), inicio, inicio + memo.sel_length()))
}

/// A continuação à mostra no chat `form`, se o campo ainda está como quando ela foi pedida.
pub fn atual(ui: &Ui, form: ComponentId) -> Option<String> {
    let estado = ui.extension_ref::<SugestaoDoChat>()?;
    let (texto, continuacao) = estado.atual.as_ref().filter(|_| estado.form == Some(form))?;
    let c = FrmChat::components_of(ui, form)?;
    let (agora, inicio, fim) = campo(ui, &c)?;
    let no_fim = inicio == fim && fim == agora.chars().count();
    (agora == *texto && no_fim).then(|| continuacao.clone())
}

/// O campo do chat `form` mudou (o `memMensagem_change`): a sugestão de antes sai, e a espera
/// recomeça; passados os 600 ms, pede a nova, fora da tela.
pub(crate) fn campo_mudou(ui: &mut Ui, form: ComponentId) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    {
        let estado = ui.extension::<SugestaoDoChat>();
        estado.largar();
        estado.form = Some(form);
    }
    esconder(ui, &c);
    // A conversa do chat `form` (o da principal ou o de uma janela separada, 9.6).
    let (Some(nucleo), Some((_, conversa_id))) = (crate::telas::nucleo(ui), super::ligacao::chat_de(ui, form)) else {
        return;
    };
    let sugestoes = nucleo.sugestoes().clone();
    if !sugestoes.ligadas() || mencoes::lista_aberta(ui, c.memMensagem.id) {
        return;
    }
    let Some((texto, inicio, fim)) = campo(ui, &c) else {
        return;
    };
    if !pode_pedir_sugestao(&texto, inicio, fim) {
        return;
    }
    let enviado = texto_para_sugestao(&texto, fim);
    let poster = ui.poster();
    let tarefa = nucleo.rt().spawn(async move {
        tokio::time::sleep(ESPERA_SUGESTAO).await;
        let continuacao = sugestoes.sugerir(conversa_id, enviado).await;
        if continuacao.trim().is_empty() {
            return;
        }
        poster.post_to(form, move |ui| chegou(ui, form, texto, continuacao));
    });
    ui.extension::<SugestaoDoChat>().pedido = Some(tarefa.abort_handle());
}

/// A sugestão chegou: aparece se o campo ainda está como quando ela foi pedida (W: "mudou alguma
/// coisa enquanto a IA pensava: a sugestão não vale mais").
fn chegou(ui: &mut Ui, form: ComponentId, texto: String, continuacao: String) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let Some((agora, inicio, fim)) = campo(ui, &c) else {
        return;
    };
    if agora != texto || inicio != fim || fim != agora.chars().count() || mencoes::lista_aberta(ui, c.memMensagem.id) {
        return;
    }
    {
        let estado = ui.extension::<SugestaoDoChat>();
        if estado.form != Some(form) {
            return;
        }
        estado.pedido = None;
        estado.atual = Some((texto, continuacao.clone()));
    }
    c.lblSugestaoIa.set_text(ui, continuacao.trim());
    c.lblSugestaoIa.set_hint(ui, continuacao.trim());
    c.pnlSugestaoIa.set_visible(ui, true);
    ui.invalidate();
}

/// Tira a faixa da sugestão.
fn esconder(ui: &mut Ui, c: &FrmChatComponents) {
    if c.pnlSugestaoIa.visible(ui) {
        c.pnlSugestaoIa.set_visible(ui, false);
        ui.invalidate();
    }
}

/// O Tab no campo do chat `form` (o `memMensagem_key_down`), com a sugestão à mostra: a tecla
/// fica com a sugestão (`true`; quem chama responde `handled`) e a continuação entra depois do
/// evento. Sem sugestão, o Tab fica com o campo.
pub(crate) fn tab(ui: &mut Ui, form: ComponentId) -> bool {
    if atual(ui, form).is_none() {
        return false;
    }
    ui.poster().post(move |ui| {
        aceitar(ui, form);
    });
    true
}

/// Aceita a sugestão à mostra no chat `form` (o Tab, ou o clique na faixa): a continuação entra no
/// fim do texto, com o cursor depois dela, e o campo segue como se ela fosse digitada (o
/// `memMensagem_change`). Devolve se entrou.
pub(crate) fn aceitar(ui: &mut Ui, form: ComponentId) -> bool {
    let Some(continuacao) = atual(ui, form) else {
        return false;
    };
    let Some(c) = FrmChat::components_of(ui, form) else {
        return false;
    };
    ui.extension::<SugestaoDoChat>().largar();
    esconder(ui, &c);
    let Some(memo) = ui.get_mut::<Memo>(c.memMensagem.id) else {
        return false;
    };
    let fim = memo.text.chars().count();
    memo.select(fim, fim);
    memo.insert_text(&continuacao);
    let fim = memo.text.chars().count();
    memo.select(fim, fim);
    ui.set_focus(c.memMensagem.id);
    // O `insert_text` direto no controle não dispara o `on_change`: o handler do campo roda aqui,
    // para o enviar, o "digitando", as menções e o rascunho seguirem.
    let campo = c.memMensagem.id;
    ui.with_form::<FrmChat>(form, move |frm, ui| frm.memMensagem_change(ui, campo, &EventArgs::None));
    ui.invalidate();
    true
}
