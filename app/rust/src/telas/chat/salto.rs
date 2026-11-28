//! Ir para a mensagem (TODO 7.8, FC-505, MSG-06; W `irParaMensagem` e `destacarMensagem` do
//! `useScrollManager.ts` e o `irParaReferencia` do `MessageList.vue`; K `irParaMensagem` e
//! `chegouNaMensagem` do `ChatViewModel.kt`):
//!
//! - **quem pede:** o clique num nível da citação (7.4, 7.7), o "Ver na conversa" da pasta aberta
//!   (3.22) e o `?mensagem=` do `conversa://` (5.8, a 3.13);
//! - **a que já está na lista** vai ao meio dela na hora; a que não está, o ViewModel traz ao
//!   banco ([`ChatViewModel::ir_para_mensagem`]: o contexto 30/30, senão 120/120, e as páginas
//!   até ela, sem buraco) e avisa ([`EventoDoChat::IrPara`](super::EventoDoChat::IrPara)); a tela
//!   vai quando a lista com ela chegar e a abertura já tiver posto a lista no lugar. A que não
//!   está no contexto mostra o erro do web na faixa do chat;
//! - **o destaque:** a linha inteira (o `pnlMensagem`, da largura da lista, como a faixa do web)
//!   no estilo `Panel.mensagem_destacada` do tema (o `texto_titulo/15`, o `bg-surface-800/15` do
//!   web: escuro no tema claro) por 1,5 s, mais clara (`Panel.mensagem_destacada_sumindo`, o
//!   `texto_titulo/7`) por 0,35 s, e volta ao `Panel.mensagem_do_chat` (o web some aos poucos em
//!   0,7 s). Quem conta é o `tmrDestaque` do form; outro salto troca a destacada; a linha refeita
//!   no meio do destaque (o `on_bind`) fica com o estilo da vez;
//! - **a citação:** a resposta é sempre desta conversa; a encaminhada vai só se a conversa dela
//!   está na lista da conta (W `navegavel`), e a de outra conversa abre aquela, na mensagem (W
//!   `open-message`). O nível que não vai fica com o cursor normal;
//! - **o id ≤ 0** (a marca do id local) nunca salta, venha de onde vier.

use aylis::controls::{ScrollAlign, VirtualList};
use aylis::prelude::*;
use conversa_dados::Nucleo;
use conversa_modelo::chat::niveis_da_citacao;
use conversa_modelo::mensagem::{Mensagem, TipoReferencia};

use super::ChatViewModel;
use super::citacao;
use super::ligacao;
use crate::generated::{FrmChat, FrmChatComponents, Panel, PanelStyle};
use crate::telas;

/// O estilo da linha destacada (`Panel.mensagem_destacada` do tema: o `texto_titulo/15`, o
/// `bg-surface-800/15` do web).
const DESTACADA: PanelStyle = PanelStyle::MensagemDestacada;
/// O estilo da linha no fim do destaque, antes de sumir (`Panel.mensagem_destacada_sumindo`: o
/// `texto_titulo/7`).
const SUMINDO: PanelStyle = PanelStyle::MensagemDestacadaSumindo;
/// O estilo da linha sem destaque (`Panel.mensagem_do_chat`, o do form: sem fundo).
const SEM_DESTAQUE: PanelStyle = PanelStyle::MensagemDoChat;
/// Quanto tempo o destaque fica (W 1 500 ms; K `DESTAQUE_MS`), em milissegundos.
pub const DESTAQUE_MS: f64 = 1500.0;
/// Quanto tempo ele fica mais claro antes de sumir, em milissegundos.
pub const SUMINDO_MS: f64 = 350.0;

/// O salto no chat aberto (no `Data` do form).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Salto {
    /// A mensagem que espera a lista (ou a abertura) para ir ao meio dela.
    pendente: Option<i64>,
    /// A destacada agora, e se já está sumindo.
    destacada: Option<(i64, bool)>,
}

/// Ir para a mensagem `mensagem_id` no chat aberto. Devolve se o pedido foi (há chat aberto, e o
/// id é do servidor).
pub fn ir_para_a_mensagem(ui: &mut Ui, mensagem_id: i64) -> bool {
    if mensagem_id <= 0 {
        tracing::debug!("o salto para a mensagem com o id local não vai");
        return false;
    }
    let Some((c, _)) = ligacao::aberto(ui) else {
        return false;
    };
    ir_no_chat(ui, &c, mensagem_id);
    true
}

/// O [`ir_para_a_mensagem`] no chat `form`, onde quer que ele esteja (na principal ou numa janela
/// separada, 9.6). Devolve se o pedido foi.
pub fn ir_para_a_mensagem_no_chat(ui: &mut Ui, form: ComponentId, mensagem_id: i64) -> bool {
    if mensagem_id <= 0 {
        return false;
    }
    let Some((c, _)) = ligacao::chat_de(ui, form) else {
        return false;
    };
    ir_no_chat(ui, &c, mensagem_id);
    true
}

fn ir_no_chat(ui: &mut Ui, c: &FrmChatComponents, mensagem_id: i64) {
    let na_lista = ui
        .form_instance::<FrmChat>(c.form.id)
        .is_some_and(|frm| frm.data.mensagens.iter().any(|m| m.id == mensagem_id));
    if na_lista {
        guardar(ui, c, mensagem_id);
        tentar(ui, c);
    } else {
        ligacao::com_o_vm(ui, c.form.id, move |vm: &ChatViewModel| {
            vm.ir_para_mensagem(mensagem_id)
        });
    }
}

/// Abre a conversa `conversa_id` da lista da conta (o caminho do clique na linha) e vai à
/// mensagem `mensagem_id` dela. Devolve se a conversa abriu.
pub fn abrir_na_mensagem(
    ui: &mut Ui,
    nucleo: &Nucleo,
    conversa_id: i64,
    mensagem_id: i64,
) -> Result<bool, aylis::Error> {
    let abriu = telas::principal::ligacao::abrir_a_conversa_da_conta(ui, nucleo, conversa_id)?;
    if abriu {
        ir_para_a_mensagem(ui, mensagem_id);
    }
    Ok(abriu)
}

/// O ViewModel trouxe a mensagem ao banco ([`EventoDoChat::IrPara`](super::EventoDoChat::IrPara)):
/// a tela vai até ela agora, ou quando a lista com ela chegar.
pub(crate) fn chegou(ui: &mut Ui, form: ComponentId, mensagem_id: i64) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    guardar(ui, &c, mensagem_id);
    tentar(ui, &c);
}

/// A lista do chat chegou à tela (depois da abertura): a mensagem que esperava vai ao meio.
pub(crate) fn depois_da_lista(ui: &mut Ui, c: &FrmChatComponents) {
    tentar(ui, c);
}

/// A mensagem `mensagem_id` passa a esperar a lista.
fn guardar(ui: &mut Ui, c: &FrmChatComponents, mensagem_id: i64) {
    if let Some(frm) = ui.form_instance_mut::<FrmChat>(c.form.id) {
        frm.data.salto.pendente = Some(mensagem_id);
    }
}

/// A que espera, se já está na lista e a abertura já pôs a lista no lugar: no meio dela, e
/// destacada.
fn tentar(ui: &mut Ui, c: &FrmChatComponents) {
    let Some(frm) = ui.form_instance::<FrmChat>(c.form.id) else {
        return;
    };
    let Some(mensagem_id) = frm.data.salto.pendente.filter(|_| frm.data.posicionou) else {
        return;
    };
    let Some(indice) = frm.data.mensagens.iter().position(|m| m.id == mensagem_id) else {
        return;
    };
    let anterior = frm.data.salto.destacada.map(|(id, _)| id);
    let anterior = anterior.and_then(|id| frm.data.mensagens.iter().position(|m| m.id == id));
    if let Some(frm) = ui.form_instance_mut::<FrmChat>(c.form.id) {
        frm.data.salto = Salto {
            pendente: None,
            destacada: Some((mensagem_id, false)),
        };
    }
    let lista = c.lstMensagens.id;
    if let Some(anterior) = anterior {
        pintar(ui, c, anterior, SEM_DESTAQUE);
    }
    VirtualList::scroll_to_item(ui, lista, indice, ScrollAlign::Center, 0.0);
    pintar(ui, c, indice, DESTACADA);
    c.tmrDestaque.set_interval(ui, DESTAQUE_MS);
    if let Err(erro) = c.tmrDestaque.restart(ui) {
        tracing::warn!("o temporizador do destaque não armou: {erro}");
    }
    ligacao::agendar_a_olhada(ui, c.form.id);
}

/// O estilo da linha do item `indice` (o fundo dela), se ela está à vista (a que não está recebe
/// o dela no `on_bind`).
fn pintar(ui: &mut Ui, c: &FrmChatComponents, indice: usize, estilo: PanelStyle) {
    if let Some(linha) = VirtualList::part(ui, c.lstMensagens.id, indice, c.pnlMensagem.id) {
        let linha = Panel { id: linha };
        if linha.style(ui) != estilo {
            linha.set_style(ui, estilo);
        }
    }
}

/// O form do chat acaba de ser criado: o `tmrDestaque` apaga o destaque aos poucos.
pub(crate) fn ligar(ui: &mut Ui, c: &FrmChatComponents) {
    let form = c.form.id;
    ui.on(c.tmrDestaque.id, "on_timer", move |ui, _, _| passou(ui, form));
}

/// O disparo do `tmrDestaque`: a destacada fica mais clara e, no seguinte, volta ao normal.
fn passou(ui: &mut Ui, form: ComponentId) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let Some(frm) = ui.form_instance_mut::<FrmChat>(form) else {
        return;
    };
    let Some((mensagem_id, sumindo)) = frm.data.salto.destacada else {
        return;
    };
    frm.data.salto.destacada = (!sumindo).then_some((mensagem_id, true));
    let indice = frm.data.mensagens.iter().position(|m| m.id == mensagem_id);
    if let Some(indice) = indice {
        pintar(ui, &c, indice, if sumindo { SEM_DESTAQUE } else { SUMINDO });
    }
    if !sumindo {
        c.tmrDestaque.set_interval(ui, SUMINDO_MS);
        if let Err(erro) = c.tmrDestaque.restart(ui) {
            tracing::warn!("o temporizador do destaque não armou: {erro}");
        }
    }
}

/// O fundo da linha do item `indice` no `on_bind` (a linha reaproveitada pode ter sido a
/// destacada), e o cursor dos níveis da citação dela: a mão só nos que vão (os navegáveis).
pub(crate) fn preencher(ui: &mut Ui, c: &FrmChatComponents, indice: usize, frm: &FrmChat) {
    let Some(mensagem) = frm.data.mensagens.get(indice) else {
        return;
    };
    let estilo = match frm.data.salto.destacada {
        Some((id, false)) if id == mensagem.id => DESTACADA,
        Some((id, true)) if id == mensagem.id => SUMINDO,
        _ => SEM_DESTAQUE,
    };
    pintar(ui, c, indice, estilo);
    let lista = c.lstMensagens.id;
    let niveis = niveis_da_citacao(mensagem);
    // A lista da conta só importa para a encaminhada (a resposta sempre vai).
    let conversas = if niveis.iter().any(|n| n.tipo == TipoReferencia::Encaminhamento) {
        conversas_da_conta(ui)
    } else {
        Vec::new()
    };
    for minha in [false, true] {
        for (nivel, [painel, ..]) in citacao::modelos_dos_niveis(c, minha).into_iter().enumerate() {
            let Some(copia) = VirtualList::part(ui, lista, indice, painel) else {
                continue;
            };
            let vai = niveis
                .get(nivel)
                .is_some_and(|n| navegavel(n.tipo, n.conversa_id, frm_conversa(frm), &conversas));
            Panel { id: copia }.set_cursor(
                ui,
                if vai {
                    CursorShape::Pointer
                } else {
                    CursorShape::Default
                },
            );
        }
    }
}

/// O clique no painel `painel` de um nível da citação (7.8): a citada daquele nível, nesta
/// conversa ou na dela. Depois do clique (o form está no handler).
pub(crate) fn clicou_na_citacao(ui: &mut Ui, frm: &FrmChat, painel: ComponentId) {
    let Some(c) = FrmChat::components_of(ui, frm.form.id) else {
        return;
    };
    let lista = c.lstMensagens.id;
    let Some(indice) = VirtualList::index_of(ui, lista, painel) else {
        return;
    };
    let Some(mensagem) = frm.data.mensagens.get(indice) else {
        return;
    };
    let Some(nivel) = nivel_do_painel(ui, &c, indice, painel) else {
        return;
    };
    let Some((mensagem_id, conversa_id)) = alvo_do_nivel(mensagem, nivel, frm_conversa(frm), &conversas_da_conta(ui))
    else {
        return;
    };
    let aqui = frm_conversa(frm);
    let form = frm.form.id;
    ui.poster().post(move |ui| {
        if Some(conversa_id) == aqui {
            // No chat do clique, que pode ser o de uma janela separada (9.6).
            ir_para_a_mensagem_no_chat(ui, form, mensagem_id);
            return;
        }
        let Some(nucleo) = telas::nucleo(ui) else {
            return;
        };
        match abrir_na_mensagem(ui, &nucleo, conversa_id, mensagem_id) {
            Ok(true) => {}
            Ok(false) => tracing::debug!(conversa_id, "a conversa da citada não está na lista"),
            Err(erro) => tracing::warn!(conversa_id, "a conversa da citada não abriu: {erro}"),
        }
    });
}

/// A mensagem e a conversa aonde o nível `nivel` (0 é o de cima) da citação da `mensagem` leva, se
/// ele vai: a resposta, nesta conversa (`aqui`); a encaminhada, na dela, se está entre as
/// `conversas` da conta. O id ≤ 0 não vai.
pub fn alvo_do_nivel(mensagem: &Mensagem, nivel: usize, aqui: Option<i64>, conversas: &[i64]) -> Option<(i64, i64)> {
    let n = niveis_da_citacao(mensagem).into_iter().nth(nivel)?;
    if n.id <= 0 || !navegavel(n.tipo, n.conversa_id, aqui, conversas) {
        return None;
    }
    let conversa_id = match n.tipo {
        TipoReferencia::Resposta => aqui?,
        TipoReferencia::Encaminhamento if n.conversa_id > 0 => n.conversa_id,
        TipoReferencia::Encaminhamento => aqui?,
    };
    Some((n.id, conversa_id))
}

/// O nível vai (W `navegavel`): a resposta sempre; a encaminhada, se a conversa dela é esta ou
/// está na lista da conta.
fn navegavel(tipo: TipoReferencia, conversa_id: i64, aqui: Option<i64>, conversas: &[i64]) -> bool {
    match tipo {
        TipoReferencia::Resposta => true,
        TipoReferencia::Encaminhamento => {
            conversa_id <= 0 || Some(conversa_id) == aqui || conversas.contains(&conversa_id)
        }
    }
}

/// A conversa do chat do form.
fn frm_conversa(frm: &FrmChat) -> Option<i64> {
    frm.data.tela.as_ref().map(|t| t.vm.conversa_id())
}

/// Os ids das conversas da lista da conta (as arquivadas também).
fn conversas_da_conta(ui: &Ui) -> Vec<i64> {
    telas::nucleo(ui)
        .map(|n| n.conversas().atuais().iter().map(|c| c.id).collect())
        .unwrap_or_default()
}

/// O nível (0 é o de cima) do painel `painel` da citação na linha do item `indice`.
fn nivel_do_painel(ui: &Ui, c: &FrmChatComponents, indice: usize, painel: ComponentId) -> Option<usize> {
    let lista = c.lstMensagens.id;
    [false, true].into_iter().find_map(|minha| {
        citacao::modelos_dos_niveis(c, minha)
            .into_iter()
            .position(|[modelo, ..]| VirtualList::part(ui, lista, indice, modelo) == Some(painel))
    })
}
