//! Selecionar mensagens e pôr na pasta (TODO 7.27, FC-527, ENV-29; W
//! `composables/useSelecaoMensagens.ts`, a barra do `MessageList.vue` e o `selecionar`,
//! `alternarSelecao`, `limparSelecao` e `porMensagens` do `stores/pastas.ts`; W `d244fc8`, o
//! `repassarCliqueDireito` do `utils/pastas.ts`; K `PastasViewModel.selecionar` e a
//! `BarraDeSelecao` do `Pastas.kt`). Só na conversa direta, a das pastas (3.21).
//!
//! - **Selecionar:** o item "Selecionar" do menu da mensagem (o Kotlin; [`super::acoes`]), na que
//!   ainda não está selecionada, e o Ctrl + clique na linha, que soma ou tira (o web). Só entram as
//!   que já têm o id do servidor (id > 0), como no web e no Kotlin.
//! - **O retângulo** (W `useSelecaoMensagens`): arrastar no vazio ao lado das bolhas (a linha fora
//!   da bolha, ou o fundo da lista) desenha o retângulo e seleciona as que ele cruza; com o Ctrl,
//!   soma às de antes; o clique no vazio sem arrastar limpa. Não começa na bolha, nos botões nem na
//!   linha já selecionada (dali ela é arrastada até a pasta). A conta das linhas fica em
//!   [`retangulo`]; os eventos do ponteiro chegam pelo interceptor do chat (o `itcMensagens`).
//! - **Arrastar até a pasta** (W `iniciarArrasteMensagens`, o `aoSoltar` do `PainelPastas.vue`): as
//!   linhas selecionadas e a barra são `draggable`; o arraste leva os ids com o prefixo próprio
//!   [`ARRASTE_DE_MENSAGENS`] e o rótulo "N mensagens", e a pasta do painel que recebe põe as
//!   mensagens nela pelo mesmo `PUT /pasta/mensagens` do "Pôr na pasta" ([`por_as_arrastadas`]).
//!   A primeira seleção abre o painel das pastas, como o web (o `watch` do `App.vue`).
//! - **A linha selecionada** fica com o fundo da cor principal (`Panel.mensagem_selecionada_no_chat`
//!   do tema, o `bg-primary-500/25 ring-1` do web), por cima do estilo do destaque do "Ir para a
//!   mensagem" ([`super::salto`], que pinta antes).
//! - **A barra** "N selecionadas" com "Pôr na pasta" e o "×" (o `frmSelecaoNoChat`,
//!   `forms/chat/selecao.json`), no alto das mensagens, no meio, por cima da lista: criada dentro
//!   do `lytMensagens` do chat na primeira seleção, ela sai com o chat (outra conversa, o fim da
//!   sessão). O resto da área dela deixa o mouse passar para a lista (`hit_test` desligado).
//! - **"Pôr na pasta"** abre a lista das pastas da conversa (o `Popover` da barra, com o ícone na cor
//!   de cada uma); sem pastas, o texto do web. A escolhida recebe as selecionadas pelo `PUT
//!   /pasta/mensagens`, de 500 em 500 (o [`PastasRepositorio::por`]); deu certo, a seleção acaba;
//!   a recusa vira o aviso do web, "Não foi possível pôr na pasta", com o texto do servidor, e a
//!   seleção fica.
//! - **O clique direito na seleção** (W `d244fc8`): na linha selecionada, fora da bolha (ou numa
//!   bolha sem menu, como a chamada e a oculta), abre o menu da selecionada com menu mais perto,
//!   como se o clique fosse na bolha dela ([`linha_com_menu_mais_perto`]).
//! - **O fim da seleção:** o "×", o Esc no campo (W `aoTeclarSelecao`) e na barra, a pasta aberta
//!   (W `abrirPasta`) e a outra conversa.
//!
//! A seleção fica no `Ui` (como o menu da mensagem): os handlers do chat, os da barra e as
//! closures do `Popover` a acham sem depender de o form estar livre. Vale para o form do chat que a
//! criou; o de outro chat começa vazio.
//!
//! [`PastasRepositorio::por`]: conversa_dados::PastasRepositorio::por

pub(crate) mod retangulo;

use aylis::controls::{Popover, VirtualList};
use aylis::prelude::handles::ColorRef;
use aylis::prelude::*;
use conversa_modelo::mensagem::Mensagem;
use conversa_modelo::pasta::{Pasta, rgb_da_cor};

use super::ligacao;
use crate::componentes::dialogos;
use crate::generated::{
    FrmChat, FrmChatComponents, FrmSelecaoNoChat, FrmSelecaoNoChatComponents, Icon, Label, Panel, PanelStyle,
};
use crate::telas::login::nome_do_servidor;
use crate::telas::pasta_aberta::texto_das_selecionadas;
use retangulo::Retangulo;

/// O começo dos dados do arraste das mensagens selecionadas, seguido dos ids separados por vírgula
/// (W `TIPO_ARRASTE_MENSAGENS`: o tipo próprio, que ninguém confunde com outro arraste).
pub const ARRASTE_DE_MENSAGENS: &str = "conversa-mensagens:";

/// Os dados do arraste das mensagens `ids`.
pub fn dados_do_arraste(ids: &[i64]) -> String {
    let lista: Vec<String> = ids.iter().map(i64::to_string).collect();
    format!("{ARRASTE_DE_MENSAGENS}{}", lista.join(","))
}

/// O arraste é o das mensagens do chat (W `ehArrasteDeMensagens`)?
pub fn e_arraste_de_mensagens(dados: &str) -> bool {
    dados.starts_with(ARRASTE_DE_MENSAGENS)
}

/// As mensagens do arraste: só os ids do servidor (> 0); outro arraste, nenhuma (W
/// `mensagensDoArraste`).
pub fn mensagens_do_arraste(dados: &str) -> Vec<i64> {
    let Some(lista) = dados.strip_prefix(ARRASTE_DE_MENSAGENS) else {
        return Vec::new();
    };
    let mut ids: Vec<i64> = Vec::new();
    for id in lista.split(',').filter_map(|t| t.trim().parse::<i64>().ok()) {
        if id > 0 && !ids.contains(&id) {
            ids.push(id);
        }
    }
    ids
}

/// O que acompanha o mouse no arraste: só quantas vão (W, a etiqueta do `iniciarArrasteMensagens`).
pub fn rotulo_do_arraste(quantas: usize) -> String {
    if quantas == 1 {
        aylis::tr("1 mensagem")
    } else {
        aylis::tr_with("{0} mensagens", &[&quantas])
    }
}

/// O estilo da linha selecionada (`Panel.mensagem_selecionada_no_chat` do tema).
pub const SELECIONADA: PanelStyle = PanelStyle::MensagemSelecionadaNoChat;
/// A altura de uma linha da lista das pastas (o `item_height` do `lstPastasDaSelecao`).
const LINHA_DO_MENU: f32 = 32.0;
/// As linhas à mostra na lista das pastas; com mais pastas, ela rola.
const LINHAS_DO_MENU: usize = 8;
/// A altura do texto da lista sem pastas (o `lblSemPastasDaSelecao`).
const ALTURA_DO_VAZIO: f32 = 64.0;

/// As mensagens selecionadas de um chat, na ordem em que foram escolhidas (W `selecionadas`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Selecao {
    ids: Vec<i64>,
}

impl Selecao {
    pub fn ids(&self) -> &[i64] {
        &self.ids
    }

    pub fn quantas(&self) -> usize {
        self.ids.len()
    }

    pub fn contem(&self, mensagem_id: i64) -> bool {
        self.ids.contains(&mensagem_id)
    }

    /// O "Selecionar" do menu (K `selecionar`): a mensagem entra, sem repetir. Só a que já tem o
    /// id do servidor. Devolve se mudou.
    pub fn selecionar(&mut self, mensagem_id: i64) -> bool {
        if mensagem_id <= 0 || self.contem(mensagem_id) {
            return false;
        }
        self.ids.push(mensagem_id);
        true
    }

    /// O Ctrl + clique (W `alternarSelecao`): entra, ou sai. A de id local não entra. Devolve se
    /// mudou.
    pub fn alternar(&mut self, mensagem_id: i64) -> bool {
        if mensagem_id <= 0 {
            return false;
        }
        match self.ids.iter().position(|&id| id == mensagem_id) {
            Some(posicao) => {
                self.ids.remove(posicao);
            }
            None => self.ids.push(mensagem_id),
        }
        true
    }

    /// O retângulo (W `selecionar(ids)`): a seleção passa a ser `ids`, na ordem, sem repetir e só
    /// as do servidor. Devolve se mudou.
    pub fn definir(&mut self, ids: &[i64]) -> bool {
        let mut novas: Vec<i64> = Vec::with_capacity(ids.len());
        for &id in ids {
            if id > 0 && !novas.contains(&id) {
                novas.push(id);
            }
        }
        if novas == self.ids {
            return false;
        }
        self.ids = novas;
        true
    }

    /// O "×", o Esc, o "Pôr na pasta" que deu certo (W `limparSelecao`). Devolve se havia alguma.
    pub fn limpar(&mut self) -> bool {
        let havia = !self.ids.is_empty();
        self.ids.clear();
        havia
    }
}

/// O clique direito na linha `indice` de `mensagens` (W `repassarCliqueDireito`, `d244fc8`): na
/// linha selecionada, a selecionada com menu (`tem_menu`) mais perto dela, ela mesma se tiver; no
/// empate, a de cima. A linha que não está selecionada não repassa (`None`), nem a seleção sem
/// nenhuma com menu.
pub fn linha_com_menu_mais_perto(
    mensagens: &[Mensagem],
    indice: usize,
    selecionadas: &[i64],
    tem_menu: impl Fn(&Mensagem) -> bool,
) -> Option<usize> {
    let clicada = mensagens.get(indice)?;
    if !selecionadas.contains(&clicada.id) {
        return None;
    }
    mensagens
        .iter()
        .enumerate()
        .filter(|(_, m)| selecionadas.contains(&m.id) && tem_menu(m))
        .min_by_key(|(i, _)| i.abs_diff(indice))
        .map(|(i, _)| i)
}

/// A seleção do chat aberto, no `Ui` (veja o começo do módulo).
#[derive(Default)]
struct SelecaoNoChat {
    /// O form do chat dono da seleção e da barra.
    chat: Option<ComponentId>,
    selecao: Selecao,
    /// A barra, criada dentro do chat na primeira seleção.
    barra: Option<FrmSelecaoNoChatComponents>,
    /// As pastas da lista "Pôr na pasta" aberta, na ordem (o `on_bind` dela lê daqui).
    pastas: Vec<Pasta>,
    /// O retângulo do botão apertado no vazio, até soltar.
    retangulo: Option<Retangulo>,
}

/// A seleção do chat `form`: a de outro chat (ou de um que já saiu) começa de novo, vazia.
fn do_chat(ui: &mut Ui, form: ComponentId) -> &mut SelecaoNoChat {
    let barra_viva = ui
        .extension_ref::<SelecaoNoChat>()
        .and_then(|s| s.barra)
        .is_some_and(|b| ui.contains(b.form.id));
    let estado = ui.extension::<SelecaoNoChat>();
    if estado.chat != Some(form) {
        *estado = SelecaoNoChat {
            chat: Some(form),
            ..SelecaoNoChat::default()
        };
    } else if !barra_viva {
        estado.barra = None;
    }
    estado
}

/// As selecionadas do chat `form`, na ordem em que foram escolhidas.
pub fn selecionadas(ui: &Ui, form: ComponentId) -> Vec<i64> {
    ui.extension_ref::<SelecaoNoChat>()
        .filter(|s| s.chat == Some(form) && ui.contains(form))
        .map(|s| s.selecao.ids().to_vec())
        .unwrap_or_default()
}

/// A barra do chat `form`, se já foi criada (e ainda está nele).
pub fn barra(ui: &Ui, form: ComponentId) -> Option<FrmSelecaoNoChatComponents> {
    ui.extension_ref::<SelecaoNoChat>()
        .filter(|s| s.chat == Some(form))
        .and_then(|s| s.barra)
        .filter(|b| ui.contains(b.form.id))
}

/// O chat `form` é o aberto, e a conversa dele é uma direta (a das pastas).
fn na_direta(ui: &Ui, form: ComponentId) -> bool {
    let Some((c, conversa_id)) = ligacao::aberto(ui) else {
        return false;
    };
    c.form.id == form && crate::telas::nucleo(ui).is_some_and(|n| crate::telas::pastas::e_direta(&n, conversa_id))
}

/// O menu da mensagem `mensagem_id` do chat `form` mostra o "Selecionar": na direta, na que já tem
/// o id do servidor e ainda não está selecionada.
pub fn pode_selecionar(ui: &Ui, form: ComponentId, mensagem_id: i64) -> bool {
    mensagem_id > 0 && na_direta(ui, form) && !selecionadas(ui, form).contains(&mensagem_id)
}

/// "Selecionar" do menu: a mensagem entra na seleção do chat `form`.
pub fn selecionar(ui: &mut Ui, form: ComponentId, mensagem_id: i64) {
    if !na_direta(ui, form) {
        return;
    }
    if do_chat(ui, form).selecao.selecionar(mensagem_id) {
        mudou(ui, form);
    }
}

/// O Ctrl + clique: a mensagem entra na seleção do chat `form`, ou sai.
pub fn alternar(ui: &mut Ui, form: ComponentId, mensagem_id: i64) {
    if !na_direta(ui, form) {
        return;
    }
    if do_chat(ui, form).selecao.alternar(mensagem_id) {
        mudou(ui, form);
    }
}

/// O "×", o Esc, a pasta aberta: a seleção do chat `form` acaba. Devolve se havia alguma (o Esc
/// fica com quem limpou).
pub fn limpar(ui: &mut Ui, form: ComponentId) -> bool {
    if selecionadas(ui, form).is_empty() {
        return false;
    }
    do_chat(ui, form).selecao.limpar();
    mudou(ui, form);
    true
}

/// A seleção mudou: a barra e as linhas acompanham, depois do evento (quem chama pode estar num
/// handler do chat, e o `on_bind` das linhas é dele).
fn mudou(ui: &mut Ui, form: ComponentId) {
    ui.poster().post(move |ui| mostrar(ui, form));
}

/// A barra com a contagem (criada na primeira seleção; escondida sem nenhuma) e as linhas à vista
/// de novo, com o fundo das selecionadas.
fn mostrar(ui: &mut Ui, form: ComponentId) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let quantas = selecionadas(ui, form).len();
    let barra = match barra(ui, form) {
        Some(b) => Some(b),
        None if quantas > 0 => match criar_a_barra(ui, &c) {
            Ok(b) => Some(b),
            Err(erro) => {
                tracing::warn!("a barra da seleção não abriu: {erro}");
                None
            }
        },
        None => None,
    };
    if let Some(b) = barra {
        b.lblSelecionadasNoChat.set_text(ui, texto_das_selecionadas(quantas));
        if quantas == 0 {
            fechar_o_menu(ui, b);
        }
        let estava = b.form.visible(ui);
        b.form.set_visible(ui, quantas > 0);
        // A primeira seleção abre o painel das pastas, para onde arrastar (W, o `watch` do
        // `App.vue`); fechado depois, ele fica fechado até a próxima seleção começar.
        if !estava && quantas > 0 {
            abrir_o_painel_das_pastas(ui);
        }
        // Escondida com o foco nela (o "×", o "Pôr na pasta"), o foco volta ao campo.
        if estava && quantas == 0 && ui.focused(ui.root_of(form)).is_none() {
            ligacao::focar_o_campo(ui);
        }
    }
    if ui.contains(c.lstMensagens.id) {
        VirtualList::refresh(ui, c.lstMensagens.id);
    }
    ui.invalidate();
}

/// O painel das pastas da direta aberta, se ainda não está aberto.
fn abrir_o_painel_das_pastas(ui: &mut Ui) {
    if crate::telas::pastas::ligacao::aberto(ui).is_some() {
        return;
    }
    let (Some(nucleo), Some((_, conversa_id))) = (crate::telas::nucleo(ui), ligacao::aberto(ui)) else {
        return;
    };
    if let Err(erro) = crate::telas::pastas::ligacao::abrir(ui, &nucleo, conversa_id) {
        tracing::warn!("o painel das pastas não abriu com a seleção: {erro}");
    }
}

/// Cria a barra no alto das mensagens do chat `c`, escondida, e liga a lista das pastas.
fn criar_a_barra(ui: &mut Ui, c: &FrmChatComponents) -> Result<FrmSelecaoNoChatComponents, aylis::Error> {
    let b = FrmSelecaoNoChat::create_in(ui, c.lytMensagens.id)?;
    b.form.set_align(ui, Align::Contents);
    // Só a pílula recebe o mouse: o resto da área deixa o clique e a roda chegarem à lista.
    if let Some(cb) = ui.control_mut(b.form.id) {
        cb.set_hit_test(false);
    }
    b.form.set_visible(ui, false);
    guardar_o_menu(ui, b);
    ligar(ui, b);
    do_chat(ui, c.form.id).barra = Some(b);
    Ok(b)
}

/// A lista das pastas e o fechar dela. São closures (`ui.on`): o `Popover` aberto vai para a raiz
/// da janela, e dali o handler do form não acha a barra (IR-73).
fn ligar(ui: &mut Ui, b: FrmSelecaoNoChatComponents) {
    ui.on(b.lstPastasDaSelecao.id, "on_bind", move |ui, _, args| {
        if let EventArgs::Value(PropValue::Int(indice)) = args
            && let Ok(indice) = usize::try_from(*indice)
        {
            preencher_a_pasta(ui, b, indice);
        }
    });
    ui.on(b.popPastasDaSelecao.id, "on_close", move |ui, _, _| {
        guardar_o_menu(ui, b)
    });
    // A pílula arrasta as selecionadas até uma pasta (W, o `draggable` da barra; `draggable` no
    // form). O chat dela é o pai do form da barra.
    let pilula = b.pnlSelecaoNoChat.id;
    ui.on(pilula, "on_drag_start", move |ui, _, _| {
        if let Some(chat) = chat_da_barra(ui, b) {
            comecar_o_arraste(ui, chat);
        }
    });
    ui.on(pilula, "on_drag_end", move |ui, _, _| terminar_o_arraste(ui));
}

/// O form do chat em que a barra `b` foi criada.
fn chat_da_barra(ui: &Ui, b: FrmSelecaoNoChatComponents) -> Option<ComponentId> {
    ui.extension_ref::<SelecaoNoChat>()
        .filter(|s| s.barra.is_some_and(|barra| barra.form.id == b.form.id))
        .and_then(|s| s.chat)
}

// --- Arrastar até a pasta ---

/// O `on_drag_start` de uma selecionada ou da barra do chat `form`: o arraste leva as
/// selecionadas, e o painel das pastas mostra onde soltar (W `aoArrastarSelecao`).
fn comecar_o_arraste(ui: &mut Ui, form: ComponentId) {
    let ids = selecionadas(ui, form);
    if ids.is_empty() || !na_direta(ui, form) {
        return;
    }
    if let Some(b) = barra(ui, form) {
        fechar_o_menu(ui, b);
    }
    ui.begin_drag(dados_do_arraste(&ids), rotulo_do_arraste(ids.len()));
    crate::telas::pastas::ligacao::mostrar_o_arraste(ui, true);
}

/// O arraste acabou (solto numa pasta, fora dela ou com o Esc): o painel volta ao normal.
fn terminar_o_arraste(ui: &mut Ui) {
    crate::telas::pastas::ligacao::mostrar_o_arraste(ui, false);
}

/// As mensagens `ids` soltas na pasta `pasta_id` do painel (W, o `aoSoltar` do `PainelPastas`):
/// vão para ela, como no "Pôr na pasta"; deu certo, a seleção do chat acaba. A pasta tem de ser da
/// direta aberta.
pub(crate) fn por_as_arrastadas(ui: &mut Ui, pasta_id: i64, ids: Vec<i64>) {
    let Some((c, conversa_id)) = ligacao::aberto(ui) else {
        return;
    };
    let nucleo = crate::telas::nucleo(ui);
    let pasta = nucleo
        .as_ref()
        .and_then(|n| n.pastas())
        .and_then(|p| p.da_conversa(conversa_id))
        .and_then(|lista| lista.into_iter().find(|p| p.id == pasta_id));
    if let Some(pasta) = pasta {
        por(ui, c.form.id, pasta, ids);
    }
}

/// A linha `indice` do chat `c` foi preenchida (o `on_bind`, depois do destaque do salto): a
/// selecionada fica com o fundo da seleção e arrasta as selecionadas até a pasta (menos no meio de
/// um retângulo: o botão apertado nela seria o começo de um arraste). A linha passa a outra
/// mensagem: o `draggable` troca a cada preenchimento.
pub(crate) fn preencher(ui: &mut Ui, c: &FrmChatComponents, indice: usize, frm: &FrmChat) {
    let Some(mensagem) = frm.data.mensagens.get(indice) else {
        return;
    };
    let form = c.form.id;
    let (selecionada, no_retangulo) = ui
        .extension_ref::<SelecaoNoChat>()
        .filter(|s| s.chat == Some(form))
        .map_or((false, false), |s| {
            (s.selecao.contem(mensagem.id), s.retangulo.is_some())
        });
    let Some(linha) = VirtualList::part(ui, c.lstMensagens.id, indice, c.pnlMensagem.id) else {
        return;
    };
    let linha = Panel { id: linha };
    let arrasta = selecionada && !no_retangulo;
    if linha.draggable(ui) != arrasta {
        linha.set_draggable(ui, arrasta);
    }
    if arrasta {
        ui.on(linha.id, "on_drag_start", move |ui, _, _| comecar_o_arraste(ui, form));
        ui.on(linha.id, "on_drag_end", move |ui, _, _| terminar_o_arraste(ui));
    }
    if selecionada && linha.style(ui) != SELECIONADA {
        linha.set_style(ui, SELECIONADA);
    }
}

// --- O retângulo ---

/// O botão apertado sobre `peca` da lista (o interceptor do chat): no vazio ao lado das bolhas,
/// começa o retângulo (W `aoPressionar`). Só o botão principal do mouse, sem o Alt e o Shift.
pub(crate) fn apertou_o_botao(ui: &mut Ui, frm: &FrmChat, peca: ComponentId, evento: &PointerEvent) {
    let form = frm.form.id;
    // Um retângulo que ficou para trás (o soltar não chegou) acaba aqui.
    if ui.extension::<SelecaoNoChat>().retangulo.take().is_some() {
        mudou(ui, form);
        if let Some(c) = FrmChat::components_of(ui, form) {
            retangulo::mostrar(ui, c.pnlRetanguloSelecao, None);
        }
    }
    let m = evento.modifiers;
    if evento.button != PointerButton::Primary || m.alt || m.shift || evento.kind == PointerKind::Touch {
        return;
    }
    if !na_direta(ui, form) {
        return;
    }
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let lista = c.lstMensagens.id;
    if !no_vazio(ui, frm, lista, peca) {
        return;
    }
    let Some(ponto) = retangulo::ponto_no_form(ui, peca, evento.position) else {
        return;
    };
    let somar = m.ctrl || m.meta;
    let base = selecionadas(ui, form);
    if let Some(novo) = Retangulo::comecar(ui, lista, ponto, base, somar) {
        do_chat(ui, form).retangulo = Some(novo);
    }
}

/// `peca` é o vazio da lista `lista` do chat `frm`: o fundo da lista ou a própria linha (fora da
/// bolha e dos botões, que recebem o mouse), numa linha que não está selecionada (W
/// `ALVOS_SEM_SELECAO`).
fn no_vazio(ui: &Ui, frm: &FrmChat, lista: ComponentId, peca: ComponentId) -> bool {
    if peca == lista {
        return true;
    }
    let Some(indice) = VirtualList::index_of(ui, lista, peca) else {
        return false;
    };
    if VirtualList::item(ui, lista, indice) != Some(peca) {
        return false;
    }
    let selecionadas = selecionadas(ui, frm.form.id);
    frm.data
        .mensagens
        .get(indice)
        .is_none_or(|m| !selecionadas.contains(&m.id))
}

/// O mouse andou com o botão apertado (o `on_pointer_move` de `peca`, que tem o mouse preso): o
/// retângulo cresce, e a seleção passa a ser a de antes (com o Ctrl) e as que ele cruza (W
/// `aoMover`, `atualizar`).
pub(crate) fn moveu_o_mouse(ui: &mut Ui, frm: &FrmChat, peca: ComponentId, evento: &PointerEvent) {
    let form = frm.form.id;
    let Some(mut atual) = ui
        .extension_ref::<SelecaoNoChat>()
        .filter(|s| s.chat == Some(form))
        .and_then(|s| s.retangulo.clone())
    else {
        return;
    };
    let Some(ponto) = retangulo::ponto_no_form(ui, peca, evento.position) else {
        return;
    };
    let valendo = atual.mover(ui, ponto);
    let ids: Vec<i64> = frm.data.mensagens.iter().map(|m| m.id).collect();
    let novas = valendo.then(|| atual.selecionadas(ui, &ids));
    let caixa = atual.caixa(ui);
    do_chat(ui, form).retangulo = Some(atual);
    let Some(novas) = novas else {
        return;
    };
    if do_chat(ui, form).selecao.definir(&novas) {
        mudou(ui, form);
    }
    if let Some(c) = FrmChat::components_of(ui, form) {
        retangulo::mostrar(ui, c.pnlRetanguloSelecao, caixa);
    }
}

/// Soltou o botão principal com um retângulo: ele some; o clique no vazio sem arrastar (e sem o
/// Ctrl) limpa a seleção (W `aoSoltar`). Devolve se houve arraste (o soltar não é um clique).
fn soltou_o_retangulo(ui: &mut Ui, form: ComponentId) -> bool {
    let Some(atual) = ui
        .extension_ref::<SelecaoNoChat>()
        .filter(|s| s.chat == Some(form))
        .and_then(|s| s.retangulo.clone())
    else {
        return false;
    };
    do_chat(ui, form).retangulo = None;
    if let Some(c) = FrmChat::components_of(ui, form) {
        retangulo::mostrar(ui, c.pnlRetanguloSelecao, None);
    }
    if atual.limpa_ao_soltar() {
        limpar(ui, form);
    } else {
        // As selecionadas voltam a arrastar até a pasta.
        mudou(ui, form);
    }
    atual.arrastou()
}

/// O botão do mouse que soltou sobre `peca` da lista (o interceptor do chat): o fim do retângulo;
/// sem arraste, o Ctrl + clique na linha soma ou tira a mensagem dela (W `aoClicar`). Os botões da
/// linha seguem normais.
pub(crate) fn soltou_o_botao(ui: &mut Ui, frm: &FrmChat, peca: ComponentId, evento: &PointerEvent) {
    if evento.button == PointerButton::Primary && soltou_o_retangulo(ui, frm.form.id) {
        return;
    }
    let m = evento.modifiers;
    if evento.button != PointerButton::Primary || !(m.ctrl || m.meta) || m.alt {
        return;
    }
    let form = frm.form.id;
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let Some(indice) = VirtualList::index_of(ui, c.lstMensagens.id, peca) else {
        return;
    };
    if ui.get::<aylis::controls::Button>(peca).is_some() {
        return;
    }
    if let Some(id) = frm.data.mensagens.get(indice).map(|m| m.id) {
        alternar(ui, form, id);
    }
}

// --- "Pôr na pasta" ---

/// "Pôr na pasta" da barra `barra`: a lista das pastas da conversa abre embaixo do botão; aberta,
/// fecha.
pub(crate) fn alternar_o_menu_das_pastas(ui: &mut Ui, barra: ComponentId) {
    let Some(b) = FrmSelecaoNoChat::components_of(ui, barra) else {
        return;
    };
    if Popover::is_open(ui, b.popPastasDaSelecao.id) {
        fechar_o_menu(ui, b);
        return;
    }
    let Some((_, conversa_id)) = ligacao::aberto(ui) else {
        return;
    };
    let nucleo = crate::telas::nucleo(ui);
    // As pastas que o chat da direta leu ao abrir (as marcas, 3.22), em ordem.
    let pastas = nucleo
        .as_ref()
        .and_then(|n| n.pastas())
        .and_then(|p| p.da_conversa(conversa_id))
        .unwrap_or_default();
    let vazia = pastas.is_empty();
    let linhas = pastas.len().min(LINHAS_DO_MENU);
    let total = i64::try_from(pastas.len()).unwrap_or(i64::MAX);
    ui.extension::<SelecaoNoChat>().pastas = pastas;
    b.lblSemPastasDaSelecao.set_visible(ui, vazia);
    b.lstPastasDaSelecao.set_visible(ui, !vazia);
    b.lstPastasDaSelecao.set_item_count(ui, total);
    let folga = ui
        .control(b.popPastasDaSelecao.id)
        .map_or(0.0, |cb| cb.padding().vertical());
    let conteudo = if vazia {
        ALTURA_DO_VAZIO
    } else {
        linhas as f32 * LINHA_DO_MENU
    };
    b.popPastasDaSelecao.set_height(ui, f64::from(conteudo + folga));
    if let Err(erro) = Popover::popup(ui, b.popPastasDaSelecao.id, b.btnPorNaPasta.id) {
        tracing::warn!("a lista das pastas não abriu: {erro}");
        return;
    }
    VirtualList::refresh(ui, b.lstPastasDaSelecao.id);
    ui.invalidate();
}

/// Preenche a linha `indice` da lista das pastas (o `on_bind` dela, ligado em [`ligar`]): o ícone
/// na cor da pasta (a que não for `#rrggbb` vale a principal do tema, doc 01 §10.17) e o nome, que
/// corta com reticências (a dica tem ele inteiro). O clique põe as selecionadas nela.
fn preencher_a_pasta(ui: &mut Ui, b: FrmSelecaoNoChatComponents, indice: usize) {
    let Some(pasta) = ui
        .extension_ref::<SelecaoNoChat>()
        .and_then(|s| s.pastas.get(indice).cloned())
    else {
        return;
    };
    let lista = b.lstPastasDaSelecao.id;
    let (Some(linha), Some(icone), Some(nome)) = (
        VirtualList::item(ui, lista, indice),
        VirtualList::part(ui, lista, indice, b.icnPastaDaSelecao.id),
        VirtualList::part(ui, lista, indice, b.lblPastaDaSelecao.id),
    ) else {
        return;
    };
    let cor = if rgb_da_cor(&pasta.cor).is_some() {
        pasta.cor.clone()
    } else {
        "primaria".to_owned()
    };
    Icon { id: icone }.set_color(ui, ColorRef::token(&cor));
    Label { id: nome }.set_text(ui, pasta.nome.as_str());
    let linha = Panel { id: linha };
    linha.set_hint(ui, pasta.nome.clone());
    let (barra, pasta_id) = (b.form.id, pasta.id);
    // A linha passa a outra pasta: o clique troca a cada preenchimento.
    ui.on(linha.id, "on_click", move |ui, _, _| escolheu(ui, barra, pasta_id));
}

/// A pasta `pasta_id` escolhida na lista da barra `barra`: a lista fecha, e as selecionadas vão
/// para ela (W `porNaPasta`).
fn escolheu(ui: &mut Ui, barra: ComponentId, pasta_id: i64) {
    let Some(b) = FrmSelecaoNoChat::components_of(ui, barra) else {
        return;
    };
    fechar_o_menu(ui, b);
    let Some((c, conversa_id)) = ligacao::aberto(ui) else {
        return;
    };
    let form = c.form.id;
    if self::barra(ui, form).map(|b| b.form.id) != Some(barra) {
        return;
    }
    let ids = selecionadas(ui, form);
    let pasta = ui
        .extension_ref::<SelecaoNoChat>()
        .and_then(|s| s.pastas.iter().find(|p| p.id == pasta_id).cloned());
    let Some(pasta) = pasta.filter(|p| p.conversa_id == conversa_id) else {
        return;
    };
    por(ui, form, pasta, ids);
}

/// As mensagens `ids` do chat `form` vão para a `pasta` (o `PUT /pasta/mensagens`, de 500 em 500,
/// fora da tela); a volta é o [`depois_de_por`].
fn por(ui: &mut Ui, form: ComponentId, pasta: Pasta, ids: Vec<i64>) {
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    if ids.is_empty() {
        return;
    }
    let poster = ui.poster();
    let leitura = nucleo.clone();
    nucleo.rt().spawn(async move {
        let Some(pastas) = leitura.pastas() else {
            return;
        };
        let erro = pastas
            .por(&pasta, &ids)
            .await
            .err()
            .map(|erro| crate::mensagens::erro_api(&erro, &nome_do_servidor(&leitura)));
        poster.post_to(form, move |ui| depois_de_por(ui, form, erro));
    });
}

/// A volta do `PUT /pasta/mensagens`: deu certo, a seleção acaba (as marcas entram nas bolhas pelo
/// repositório); a recusa vira o aviso do web, e a seleção fica.
fn depois_de_por(ui: &mut Ui, form: ComponentId, erro: Option<String>) {
    match erro {
        None => {
            limpar(ui, form);
        }
        Some(texto) => {
            if let Err(erro) = dialogos::avisar(ui, aylis::tr("Não foi possível pôr na pasta"), texto, |_| {}) {
                tracing::warn!("o aviso do pôr na pasta não abriu: {erro}");
            }
        }
    }
}

/// Fecha a lista das pastas (se aberta) e a guarda na barra.
fn fechar_o_menu(ui: &mut Ui, b: FrmSelecaoNoChatComponents) {
    if Popover::is_open(ui, b.popPastasDaSelecao.id) {
        Popover::close(ui, b.popPastasDaSelecao.id);
    }
    guardar_o_menu(ui, b);
}

/// A lista fechada volta para dentro da barra, escondida: na raiz da janela, ela continuaria presa
/// ao botão que a abriu, e o próximo layout a mostraria de novo (IR-47, como o menu das pastas).
fn guardar_o_menu(ui: &mut Ui, b: FrmSelecaoNoChatComponents) {
    let menu = b.popPastasDaSelecao;
    if ui.parent(menu.id) != Some(b.form.id)
        && let Err(erro) = ui.set_parent(menu.id, Some(b.form.id))
    {
        tracing::warn!("a lista das pastas não voltou à barra: {erro}");
    }
    menu.set_visible(ui, false);
}

#[cfg(test)]
mod testes {
    use super::*;

    fn mensagem(id: i64) -> Mensagem {
        Mensagem {
            id,
            remetente_id: 8,
            remetente: "Bruno".into(),
            conversa_id: 42,
            inserida: time::macros::datetime!(2026-11-24 12:00 UTC),
            visivel_em: None,
            excluida_em: None,
            referencia: None,
            recebida: true,
            visualizada: true,
            reproduzida: false,
            conteudos: Vec::new(),
            reacoes: Vec::new(),
            enviando: false,
            falhou: false,
            postagem: None,
            confirmacao: None,
            postagem_id: None,
            pastas: Vec::new(),
        }
    }

    #[test]
    fn selecionar_so_as_do_servidor_sem_repetir_na_ordem_da_escolha() {
        let mut selecao = Selecao::default();
        assert!(selecao.selecionar(102));
        assert!(selecao.selecionar(100));
        assert!(!selecao.selecionar(102), "a mesma não repete");
        assert!(!selecao.selecionar(-3), "a de id local não entra");
        assert!(!selecao.selecionar(0));
        assert_eq!(selecao.ids(), [102, 100]);
        assert_eq!(selecao.quantas(), 2);
        assert!(selecao.contem(100));
        assert!(!selecao.contem(101));
    }

    #[test]
    fn o_ctrl_clique_soma_e_tira_e_o_limpar_diz_se_havia() {
        let mut selecao = Selecao::default();
        assert!(selecao.alternar(100));
        assert!(selecao.alternar(101));
        assert!(selecao.alternar(100), "tira a que estava");
        assert_eq!(selecao.ids(), [101]);
        assert!(!selecao.alternar(-1), "a de id local não entra");
        assert_eq!(selecao.ids(), [101]);
        assert!(selecao.limpar());
        assert!(!selecao.limpar(), "vazia, nada a limpar");
        assert!(selecao.ids().is_empty());
    }

    #[test]
    fn o_retangulo_define_a_selecao_sem_repetir_e_so_as_do_servidor() {
        let mut selecao = Selecao::default();
        assert!(selecao.definir(&[101, -2, 100, 101]));
        assert_eq!(selecao.ids(), [101, 100]);
        assert!(!selecao.definir(&[101, 100]), "a mesma, nada muda");
        assert!(selecao.definir(&[]));
        assert!(selecao.ids().is_empty());
    }

    #[test]
    fn o_arraste_leva_os_ids_com_o_tipo_proprio_e_so_aceita_ids_validos() {
        let dados = dados_do_arraste(&[100, 102]);
        assert_eq!(dados, "conversa-mensagens:100,102");
        assert!(e_arraste_de_mensagens(&dados));
        assert_eq!(mensagens_do_arraste(&dados), [100, 102]);
        // O caso do web (`mensagensDoArraste`): só os inteiros positivos.
        assert_eq!(mensagens_do_arraste("conversa-mensagens:3,x,-1,8,3"), [3, 8]);
        // Outro arraste (a fixada da lista, um arquivo): nada.
        assert!(!e_arraste_de_mensagens("fixada:42"));
        assert!(mensagens_do_arraste("fixada:42").is_empty());
        assert_eq!(rotulo_do_arraste(1), "1 mensagem");
        assert_eq!(rotulo_do_arraste(3), "3 mensagens");
    }

    #[test]
    fn o_clique_direito_na_selecao_vai_a_selecionada_com_menu_mais_perto() {
        // 10, 11 (chamada: sem menu), 12, 13, 14; selecionadas 11, 13 e 14.
        let lista: Vec<Mensagem> = (10..=14).map(mensagem).collect();
        let selecionadas = [11, 13, 14];
        let tem_menu = |m: &Mensagem| m.id != 11;
        // Na selecionada com menu: ela mesma.
        assert_eq!(linha_com_menu_mais_perto(&lista, 3, &selecionadas, tem_menu), Some(3));
        // Na selecionada sem menu: a de menu mais perto (a 13, a duas linhas).
        assert_eq!(linha_com_menu_mais_perto(&lista, 1, &selecionadas, tem_menu), Some(3));
        // A linha que não está selecionada não repassa.
        assert_eq!(linha_com_menu_mais_perto(&lista, 2, &selecionadas, tem_menu), None);
        // No empate, a de cima: 11 e 13 selecionadas com menu, o clique na 12 não conta (não
        // selecionada); com a 12 selecionada sem menu, as duas estão a uma linha.
        let todas_com_menu = |m: &Mensagem| m.id != 12;
        assert_eq!(
            linha_com_menu_mais_perto(&lista, 2, &[11, 12, 13], todas_com_menu),
            Some(1)
        );
        // Sem nenhuma com menu, nada.
        assert_eq!(linha_com_menu_mais_perto(&lista, 1, &[11], tem_menu), None);
        // Fora da lista, nada.
        assert_eq!(linha_com_menu_mais_perto(&lista, 9, &selecionadas, tem_menu), None);
    }
}
