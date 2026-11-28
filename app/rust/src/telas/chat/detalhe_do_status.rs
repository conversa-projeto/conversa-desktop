//! O detalhe do status da minha mensagem (7.23, FC-513, MSG-09; W `DetalheStatusMensagem.vue` e o
//! `abrirStatus` do `MessageBubble.vue`; K `feature/chat` `StatusEAgendamento.kt`):
//!
//! - o mouse parado por [`ESPERA_DO_HOVER`] no ✓ da minha mensagem (a coluna do status,
//!   `lytStatusPropria`) abre o painel; o clique no ✓ abre ou fecha na hora (W `mouseenter` com o
//!   `setTimeout` de 300 ms e o `@click.stop`). Só na minha já salva (id > 0) e fora da de chamada,
//!   que não tem o ✓ (W `isOwn && mensagem.id > 0 && !ehChamada`);
//! - o mouse que sai do ✓ fecha, menos para dentro do painel (no web, o painel é filho do ✓); o
//!   clique fora e o Esc também (o `Popover`). Aberto pelo mouse parado, o foco volta para onde
//!   estava (o campo da mensagem): o `Popover` toma o foco ao abrir (pedido 4 ao Aylis); aberto pelo
//!   clique, o foco fica no painel, e o Esc fecha;
//! - ao abrir, "Carregando..." e o `GET /mensagem/status/detalhe` (a cada abertura, o de agora:
//!   W `onMounted`), fora da thread da tela; a recusa vira "Não foi possível carregar o status.";
//! - na direta, cada etapa com a hora, ou "Aguardando" ([`etapas_da_direta`]); no grupo, a "Oculta"
//!   em cima (a oculta) e as seções "Visualizada por (N)", "Recebida por (N)" e "Aguardando (N)",
//!   com quem e a hora ([`secoes_do_grupo`]); a hora é a do [`hora_do_status`], no fuso local.
//!
//! O mouse que entra e sai do ✓ chega pelo `EventInterceptor` do chat (os eventos do Aylis não sobem
//! aos pais: IR-72); o painel vai para o ✓ sob o mouse uma vez por volta da tela, como a dica de
//! quem reagiu ([`super::reacoes`]), e a espera é o `tmrDetalheStatus` (um disparo). O `Popover`
//! abre na raiz da janela e volta ao form ao fechar, como os menus da mensagem (IR-47, IR-73).

use aylis::controls::{Popover, VirtualList};
use aylis::core::{ComponentId, EventArgs, PointerButton, PointerEvent, PropValue, RectF, Ui};
use aylis::prelude::handles::ColorRef;
use conversa_modelo::detalhe_do_status::{
    EtapaEntrega, SecaoStatus, StatusDestinatario, etapas_da_direta, hora_do_status, secoes_do_grupo,
};
use conversa_modelo::mensagem::Mensagem;
use time::OffsetDateTime;

use super::{acoes, reacoes};
use crate::generated::{FrmChat, FrmChatComponents, Label};

/// O mouse parado no ✓ por este tempo abre o detalhe (W `setTimeout(…, 300)`); é o `interval` do
/// `tmrDetalheStatus` no form.
pub const ESPERA_DO_HOVER: f64 = 0.3;
/// A altura de uma linha do painel (o `item_height` do `lstDetalheStatus`).
const LINHA: f32 = 20.0;
/// O `padding` do painel, em cima e embaixo (W `p-2`).
const FOLGA: f32 = 16.0;
/// A altura máxima do painel: no grupo, a lista rola (W `max-h-64`).
pub const ALTURA_MAXIMA: f32 = 256.0;
/// O vão entre o ✓ e o painel (W `mb-1`).
const VAO: f32 = 4.0;
/// A distância mínima do painel até a borda das mensagens.
const MARGEM: f32 = 4.0;
/// O clique que fechou o painel pelo "clique fora" (no apertar) não o abre de novo no soltar.
const MESMO_CLIQUE: f64 = 0.5;

/// O que uma linha do painel mostra.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoDaLinha {
    /// Uma etapa da direta: o título à esquerda e a hora (ou "Aguardando") à direita.
    Etapa,
    /// A "Oculta" do grupo, em cima, com a hora.
    Oculta,
    /// O título de uma seção do grupo, com quantos ("Visualizada por (2)").
    Secao,
    /// Uma pessoa numa seção do grupo: o nome e a hora (sem hora no "Aguardando").
    Pessoa,
}

/// Uma linha do painel: o tipo, o texto da esquerda e a hora da direita (`None`: sem hora).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinhaDoDetalhe {
    pub tipo: TipoDaLinha,
    pub titulo: String,
    pub hora: Option<String>,
}

/// O título de uma etapa da direta (W `etapasDireta`).
pub fn titulo_da_etapa(etapa: EtapaEntrega) -> String {
    match etapa {
        EtapaEntrega::Enviada => aylis::tr("Enviada"),
        EtapaEntrega::Recebida => aylis::tr("Recebida"),
        EtapaEntrega::Visualizada => aylis::tr("Visualizada"),
        EtapaEntrega::Ouvida => aylis::tr("Ouvida"),
        EtapaEntrega::Oculta => aylis::tr("Oculta"),
    }
}

/// O título de uma seção do grupo, com quantos (W `{{ secao.titulo }} ({{ secao.itens.length }})`).
pub fn titulo_da_secao(secao: SecaoStatus, quantos: usize) -> String {
    match secao {
        SecaoStatus::VisualizadaPor => aylis::tr_with("Visualizada por ({0})", &[&quantos]),
        SecaoStatus::RecebidaPor => aylis::tr_with("Recebida por ({0})", &[&quantos]),
        SecaoStatus::Aguardando => aylis::tr_with("Aguardando ({0})", &[&quantos]),
    }
}

/// As linhas do painel de `mensagem` com os `destinatarios` do servidor: na direta, as etapas; no
/// grupo, a "Oculta" (se ela foi ocultada) e as seções, cada uma com o título e as pessoas. `hora`
/// escreve um horário no fuso da tela.
pub fn linhas_do_detalhe(
    mensagem: &Mensagem,
    destinatarios: &[StatusDestinatario],
    grupo: bool,
    hora: impl Fn(OffsetDateTime) -> String,
) -> Vec<LinhaDoDetalhe> {
    if !grupo {
        return etapas_da_direta(mensagem, destinatarios)
            .into_iter()
            .map(|(etapa, quando)| LinhaDoDetalhe {
                tipo: TipoDaLinha::Etapa,
                titulo: titulo_da_etapa(etapa),
                hora: quando.map(&hora),
            })
            .collect();
    }
    let mut linhas = Vec::new();
    if let Some(oculta) = mensagem.excluida_em {
        linhas.push(LinhaDoDetalhe {
            tipo: TipoDaLinha::Oculta,
            titulo: aylis::tr("Oculta"),
            hora: Some(hora(oculta)),
        });
    }
    for (secao, pessoas) in secoes_do_grupo(destinatarios) {
        linhas.push(LinhaDoDetalhe {
            tipo: TipoDaLinha::Secao,
            titulo: titulo_da_secao(secao, pessoas.len()),
            hora: None,
        });
        linhas.extend(pessoas.into_iter().map(|(nome, quando)| LinhaDoDetalhe {
            tipo: TipoDaLinha::Pessoa,
            titulo: nome,
            hora: quando.map(&hora),
        }));
    }
    linhas
}

/// A altura do painel com `linhas` linhas (o aviso conta como uma), até [`ALTURA_MAXIMA`].
pub fn altura_do_painel(linhas: usize) -> f32 {
    (FOLGA + linhas.max(1) as f32 * LINHA).min(ALTURA_MAXIMA)
}

/// Onde o painel de `largura` × `altura` fica para o ✓ `status`, dentro de `area` (as mensagens):
/// acima do ✓, com a borda direita na dele (W `bottom-full right-0 mb-1`); embaixo, se não couber.
pub fn lugar_do_painel(status: RectF, (largura, altura): (f32, f32), area: RectF) -> (f32, f32) {
    let acima = status.y - VAO - altura;
    let y = if acima >= area.y + MARGEM {
        acima
    } else {
        status.bottom() + VAO
    };
    let x = (status.right() - largura)
        .min(area.right() - largura - MARGEM)
        .max(area.x + MARGEM);
    (x, y)
}

/// O painel aberto agora.
#[derive(Debug, Clone, Copy)]
struct Aberto {
    form: ComponentId,
    mensagem_id: i64,
    /// A coluna do status da linha (o ✓) em que ele abriu.
    ancora: ComponentId,
    /// Abriu pelo clique (o foco fica no painel) ou pelo mouse parado (o foco volta).
    pelo_clique: bool,
    /// Quem tinha o foco antes de abrir.
    foco: Option<ComponentId>,
    /// O pedido ao servidor desta abertura (a resposta de uma abertura antiga não vale).
    pedido: u64,
}

/// O detalhe do status (no `Ui`: o `on_bind` da lista e os `ui.on` do painel leem daqui).
#[derive(Default)]
struct DetalheDoStatus {
    /// O ✓ sob o mouse, com o `tmrDetalheStatus` correndo: (o chat, a mensagem).
    armado: Option<(ComponentId, i64)>,
    aberto: Option<Aberto>,
    /// As linhas à mostra.
    linhas: Vec<LinhaDoDetalhe>,
    /// O acerto já está na fila da tela.
    agendado: bool,
    pedidos: u64,
    /// O painel fechou sozinho (o clique fora, o Esc): (o chat, a mensagem, quando).
    fechou: Option<(ComponentId, i64, f64)>,
    /// O clique fechou o painel com o mouse no ✓: ele não abre de novo pelo mouse parado até o
    /// mouse sair do ✓ (W o `mostrarStatus` falso até o próximo `mouseenter`).
    suprimido: Option<(ComponentId, i64)>,
}

/// Os ícones da coluna do status (o ✓ e os outros), no modelo da linha.
fn icones(c: &FrmChatComponents) -> [ComponentId; 5] {
    [
        c.icoEnviando.id,
        c.icoEnviada.id,
        c.icoEntregue.id,
        c.icoLida.id,
        c.icoFalhou.id,
    ]
}

/// O chat acaba de ser criado: o `tmrDetalheStatus`, o fechar do painel e as linhas dele. São
/// closures (`ui.on`): o `Popover` aberto vai para a raiz da janela (IR-73).
pub(crate) fn ligar(ui: &mut Ui, c: &FrmChatComponents) {
    let form = c.form.id;
    ui.on(c.tmrDetalheStatus.id, "on_timer", move |ui, _, _| passou(ui, form));
    ui.on(c.popDetalheStatus.id, "on_close", move |ui, _, _| fechou_sozinho(ui, form));
    ui.on(c.lstDetalheStatus.id, "on_bind", move |ui, _, args| {
        if let EventArgs::Value(PropValue::Int(indice)) = args
            && let Ok(indice) = usize::try_from(*indice)
            && let Some(c) = FrmChat::components_of(ui, form)
        {
            preencher_a_linha(ui, &c, indice);
        }
    });
}

/// O que o `EventInterceptor` do chat viu (7.2): o mouse que entrou ou saiu de uma peça (das
/// mensagens, do painel ou, com o painel aberto, de qualquer lugar) e o botão que soltou sobre o ✓.
pub(crate) fn viu(ui: &mut Ui, frm: &FrmChat, peca: ComponentId, evento: &str, args: &EventArgs) {
    if !matches!(evento, "on_pointer_enter" | "on_pointer_leave" | "on_pointer_up") {
        return;
    }
    let form = frm.form.id;
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    match (evento, args) {
        ("on_pointer_enter" | "on_pointer_leave", _) => {
            if acoes::na_lista(ui, form, peca) || no_painel(ui, &c, peca) || aberto_em(ui, form).is_some() {
                agendar(ui, form);
            }
        }
        ("on_pointer_up", EventArgs::Pointer(evento)) => clicou(ui, frm, &c, peca, evento),
        _ => {}
    }
}

/// O painel está aberto no chat `form`: a mensagem dele.
fn aberto_em(ui: &Ui, form: ComponentId) -> Option<Aberto> {
    ui.extension_ref::<DetalheDoStatus>()?
        .aberto
        .filter(|a| a.form == form)
}

/// O detalhe à mostra no chat `c`: a mensagem dele (os testes).
pub fn detalhe_aberto(ui: &Ui, c: &FrmChatComponents) -> Option<i64> {
    aberto_em(ui, c.form.id)
        .filter(|_| Popover::is_open(ui, c.popDetalheStatus.id))
        .map(|a| a.mensagem_id)
}

/// As linhas à mostra no painel: (o texto da esquerda, o da direita), como a tela escreve.
pub fn linhas_a_mostra(ui: &Ui, c: &FrmChatComponents) -> Vec<(String, String)> {
    let lista = c.lstDetalheStatus.id;
    let quantas = usize::try_from(c.lstDetalheStatus.item_count(ui)).unwrap_or(0);
    (0..quantas)
        .filter_map(|i| {
            let titulo = VirtualList::part(ui, lista, i, c.lblTituloDetalheStatus.id)?;
            let hora = VirtualList::part(ui, lista, i, c.lblHoraDetalheStatus.id)?;
            Some((Label { id: titulo }.text(ui), Label { id: hora }.text(ui)))
        })
        .collect()
}

/// `peca` é `area` ou fica dentro dela.
fn dentro(ui: &Ui, peca: ComponentId, area: ComponentId) -> bool {
    let mut atual = Some(peca);
    while let Some(id) = atual {
        if id == area {
            return true;
        }
        atual = ui.parent(id);
    }
    false
}

fn no_painel(ui: &Ui, c: &FrmChatComponents, peca: ComponentId) -> bool {
    dentro(ui, peca, c.popDetalheStatus.id)
}

/// A mensagem do ✓ em que está `peca` (a coluna do status de uma linha do chat `frm`, ou uma
/// bolinha de pasta dela) e a coluna: só na minha já salva e com o ✓ à mostra (a de chamada não
/// tem).
fn mensagem_do_status(
    ui: &Ui,
    c: &FrmChatComponents,
    frm: &FrmChat,
    peca: ComponentId,
) -> Option<(i64, ComponentId)> {
    let lista = c.lstMensagens.id;
    let indice = VirtualList::index_of(ui, lista, peca)?;
    let coluna = VirtualList::part(ui, lista, indice, c.lytStatusPropria.id)?;
    if !dentro(ui, peca, coluna) {
        return None;
    }
    let com_icone = icones(c)
        .into_iter()
        .filter_map(|modelo| VirtualList::part(ui, lista, indice, modelo))
        .any(|id| ui.control(id).is_some_and(|cb| cb.visible()));
    let mensagem = frm.data.mensagens.get(indice)?;
    (com_icone && mensagem.id > 0 && mensagem.remetente_id == frm.data.eu).then_some((mensagem.id, coluna))
}

/// A mensagem `mensagem_id` do chat `frm` e se a conversa é um grupo.
fn dados_da_mensagem(frm: &FrmChat, mensagem_id: i64) -> Option<(Mensagem, bool)> {
    let mensagem = frm.data.mensagens.iter().find(|m| m.id == mensagem_id)?.clone();
    let grupo = frm.data.tela.as_ref().is_some_and(|tela| tela.vm.grupo());
    Some((mensagem, grupo))
}

/// O ✓ sob o mouse no chat `form` agora.
fn sob_o_mouse(ui: &Ui, c: &FrmChatComponents, form: ComponentId) -> (Option<(i64, ComponentId)>, bool) {
    let Some(peca) = ui.hovered(ui.root_of(form)) else {
        return (None, false);
    };
    let status = ui
        .form_instance::<FrmChat>(form)
        .and_then(|frm| mensagem_do_status(ui, c, frm, peca));
    (status, no_painel(ui, c, peca))
}

/// O mouse entrou ou saiu de uma peça: o painel e a espera acompanham o ✓ sob o mouse, depois do
/// evento (uma vez por volta da tela).
fn agendar(ui: &mut Ui, form: ComponentId) {
    let estado = ui.extension::<DetalheDoStatus>();
    if std::mem::replace(&mut estado.agendado, true) {
        return;
    }
    ui.poster().post(move |ui| {
        ui.extension::<DetalheDoStatus>().agendado = false;
        if ui.contains(form) {
            acertar(ui, form);
        }
    });
}

/// Com o mouse fora do ✓ (e fora do painel), o painel aberto fecha e a espera para; sobre o ✓ de
/// uma mensagem, a espera começa (uma vez por mensagem).
fn acertar(ui: &mut Ui, form: ComponentId) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let (sob, no_painel) = sob_o_mouse(ui, &c, form);
    let sob_id = sob.map(|(id, _)| id);
    if let Some(aberto) = aberto_em(ui, form) {
        if sob_id == Some(aberto.mensagem_id) || no_painel {
            return;
        }
        fechar(ui, &c);
    }
    let estado = ui.extension::<DetalheDoStatus>();
    if estado.suprimido.is_some_and(|(f, id)| f == form && Some(id) != sob_id) {
        estado.suprimido = None;
    }
    let suprimido = estado.suprimido;
    match sob_id.filter(|&id| suprimido != Some((form, id))) {
        Some(id) if !acoes::algum_aberto(ui, &c) => {
            let estado = ui.extension::<DetalheDoStatus>();
            if estado.armado == Some((form, id)) {
                return;
            }
            estado.armado = Some((form, id));
            c.tmrDetalheStatus.set_interval(ui, ESPERA_DO_HOVER * 1000.0);
            if let Err(erro) = c.tmrDetalheStatus.restart(ui) {
                tracing::warn!("a espera do detalhe do status não armou: {erro}");
            }
        }
        _ => desarmar(ui, &c),
    }
}

/// A espera para (o mouse saiu do ✓, o painel abriu).
fn desarmar(ui: &mut Ui, c: &FrmChatComponents) {
    let estado = ui.extension::<DetalheDoStatus>();
    if estado.armado.is_some_and(|(f, _)| f == c.form.id) {
        estado.armado = None;
    }
    if c.tmrDetalheStatus.enabled(ui) {
        c.tmrDetalheStatus.set_enabled(ui, false);
    }
}

/// O disparo do `tmrDetalheStatus`: com o mouse ainda no mesmo ✓, o painel abre.
fn passou(ui: &mut Ui, form: ComponentId) {
    let estado = ui.extension::<DetalheDoStatus>();
    let Some((_, mensagem_id)) = estado.armado.take_if(|(f, _)| *f == form) else {
        return;
    };
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let (sob, _) = sob_o_mouse(ui, &c, form);
    let Some((_, ancora)) = sob.filter(|(id, _)| *id == mensagem_id) else {
        return;
    };
    if acoes::algum_aberto(ui, &c) {
        return;
    }
    let dados = ui
        .form_instance::<FrmChat>(form)
        .and_then(|frm| dados_da_mensagem(frm, mensagem_id));
    if let Some(dados) = dados {
        abrir(ui, &c, dados, ancora, false);
    }
}

/// O botão que soltou sobre `peca` (o `on_pointer_up` que o `EventInterceptor` viu): o clique
/// simples no ✓ abre o painel ou, aberto, fecha (W `@click.stop="mostrarStatus = !mostrarStatus"`).
fn clicou(ui: &mut Ui, frm: &FrmChat, c: &FrmChatComponents, peca: ComponentId, evento: &PointerEvent) {
    let m = evento.modifiers;
    if evento.button != PointerButton::Primary || m.ctrl || m.meta || m.shift || m.alt {
        return;
    }
    let Some((mensagem_id, ancora)) = mensagem_do_status(ui, c, frm, peca) else {
        return;
    };
    let form = c.form.id;
    let agora = ui.time();
    let estado = ui.extension::<DetalheDoStatus>();
    let estava_aberto = estado
        .aberto
        .is_some_and(|a| a.form == form && a.mensagem_id == mensagem_id);
    // O apertar fora do `Popover` já o fechou (o "clique fora"): o soltar não o abre de novo.
    let fechou_agora = estado
        .fechou
        .is_some_and(|(f, id, quando)| f == form && id == mensagem_id && agora - quando < MESMO_CLIQUE);
    if estava_aberto || fechou_agora {
        fechar(ui, c);
        let estado = ui.extension::<DetalheDoStatus>();
        estado.fechou = None;
        estado.suprimido = Some((form, mensagem_id));
        return;
    }
    if let Some(dados) = dados_da_mensagem(frm, mensagem_id) {
        abrir(ui, c, dados, ancora, true);
    }
}

/// Abre o painel da mensagem no ✓ `ancora`, com o "Carregando...", e pede o detalhe ao servidor.
fn abrir(ui: &mut Ui, c: &FrmChatComponents, (mensagem, grupo): (Mensagem, bool), ancora: ComponentId, pelo_clique: bool) {
    let form = c.form.id;
    desarmar(ui, c);
    // A dica de quem reagiu (7.3) não fica junto.
    reacoes::esconder_a_dica(ui, c);
    let foco = ui
        .focused(ui.root_of(form))
        .filter(|&f| !dentro(ui, f, c.popDetalheStatus.id));
    let estado = ui.extension::<DetalheDoStatus>();
    estado.pedidos += 1;
    let pedido = estado.pedidos;
    estado.aberto = Some(Aberto {
        form,
        mensagem_id: mensagem.id,
        ancora,
        pelo_clique,
        foco,
        pedido,
    });
    estado.linhas.clear();
    estado.fechou = None;
    estado.suprimido = None;
    mostrar_o_aviso(ui, c, Some(aylis::tr("Carregando...")));
    posicionar(ui, c);
    pedir(ui, form, mensagem, grupo, pedido);
}

/// O aviso no lugar das linhas ("Carregando...", o erro), ou as linhas.
fn mostrar_o_aviso(ui: &mut Ui, c: &FrmChatComponents, aviso: Option<String>) {
    let com_aviso = aviso.is_some();
    c.lblAvisoDetalheStatus.set_text(ui, aviso.unwrap_or_default());
    c.lblAvisoDetalheStatus.set_visible(ui, com_aviso);
    c.lstDetalheStatus.set_visible(ui, !com_aviso);
    if com_aviso {
        c.lstDetalheStatus.set_item_count(ui, 0);
    }
}

/// Põe o painel aberto do chat `c` no lugar, acima do ✓, com a altura das linhas. O `Popover` só
/// abre ao lado de um componente: ele abre preso à lista e vai para o lugar, e depois segue o
/// próprio primeiro filho (o `abrir_em` dos menus da mensagem: IR-47, IR-73).
fn posicionar(ui: &mut Ui, c: &FrmChatComponents) {
    let Some(aberto) = aberto_em(ui, c.form.id) else {
        return;
    };
    let linhas = ui.extension_ref::<DetalheDoStatus>().map_or(0, |e| e.linhas.len());
    let painel = c.popDetalheStatus.id;
    let largura = ui.control(painel).map_or(240.0, |cb| cb.width());
    let altura = altura_do_painel(linhas);
    let (Some(status), Some(area)) = (ui.absolute_rect(aberto.ancora), ui.absolute_rect(c.lstMensagens.id)) else {
        fechar(ui, c);
        return;
    };
    let (x, y) = lugar_do_painel(status, (largura, altura), area);
    if let Err(erro) = Popover::popup(ui, painel, c.lstMensagens.id) {
        tracing::warn!("o detalhe do status não abriu: {erro}");
        fechar(ui, c);
        return;
    }
    if let Some(cb) = ui.control_mut(painel) {
        cb.set_rect(x, y, largura, altura);
    }
    ui.update_layout();
    if let Some(&filho) = ui.children(painel).first() {
        ui.follow(painel, filho);
    }
    // O `Popover` toma o foco ao abrir; pelo mouse parado, ele volta ao campo (pedido 4 ao Aylis).
    if !aberto.pelo_clique
        && let Some(foco) = aberto.foco.filter(|&f| ui.contains(f))
    {
        ui.set_focus(foco);
    }
    ui.invalidate();
}

/// Pede o detalhe ao servidor, fora da thread da tela; a resposta volta pelo `post_to`.
fn pedir(ui: &mut Ui, form: ComponentId, mensagem: Mensagem, grupo: bool, pedido: u64) {
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        chegou(ui, form, pedido, &mensagem, grupo, Err(()));
        return;
    };
    let poster = ui.poster();
    let leitura = nucleo.clone();
    let mensagem_id = mensagem.id;
    nucleo.rt().spawn(async move {
        let resposta = match leitura.mensagens() {
            Some(mensagens) => mensagens.status_detalhe(mensagem_id).await.map_err(|erro| {
                tracing::warn!("o detalhe do status não veio: {erro}");
            }),
            None => Err(()),
        };
        poster.post_to(form, move |ui| chegou(ui, form, pedido, &mensagem, grupo, resposta));
    });
}

/// A resposta do `GET /mensagem/status/detalhe`: as linhas (ou o erro do web) no painel, se ele
/// ainda está aberto na mesma abertura.
fn chegou(
    ui: &mut Ui,
    form: ComponentId,
    pedido: u64,
    mensagem: &Mensagem,
    grupo: bool,
    resposta: Result<Vec<StatusDestinatario>, ()>,
) {
    if !aberto_em(ui, form).is_some_and(|a| a.pedido == pedido) {
        return;
    }
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    match resposta {
        Ok(destinatarios) => {
            let linhas = linhas_do_detalhe(mensagem, &destinatarios, grupo, hora_local);
            let quantas = i64::try_from(linhas.len()).unwrap_or(i64::MAX);
            ui.extension::<DetalheDoStatus>().linhas = linhas;
            mostrar_o_aviso(ui, &c, None);
            c.lstDetalheStatus.set_item_count(ui, quantas);
            VirtualList::refresh(ui, c.lstDetalheStatus.id);
        }
        Err(()) => {
            ui.extension::<DetalheDoStatus>().linhas.clear();
            mostrar_o_aviso(ui, &c, Some(aylis::tr("Não foi possível carregar o status.")));
        }
    }
    posicionar(ui, &c);
}

/// Um horário do detalhe no fuso local (hoje, só a hora; outro dia, o dia e o mês).
fn hora_local(em: OffsetDateTime) -> String {
    hora_do_status(em, OffsetDateTime::now_utc(), conversa_registro::fuso_local(em))
}

/// Preenche a linha `indice` do painel (o `on_bind` do `lstDetalheStatus`).
fn preencher_a_linha(ui: &mut Ui, c: &FrmChatComponents, indice: usize) {
    let lista = c.lstDetalheStatus.id;
    let (Some(titulo), Some(hora)) = (
        VirtualList::part(ui, lista, indice, c.lblTituloDetalheStatus.id),
        VirtualList::part(ui, lista, indice, c.lblHoraDetalheStatus.id),
    ) else {
        return;
    };
    let Some(linha) = ui
        .extension_ref::<DetalheDoStatus>()
        .and_then(|e| e.linhas.get(indice).cloned())
    else {
        return;
    };
    let (titulo, hora) = (Label { id: titulo }, Label { id: hora });
    // W: o título da etapa em `text-surface-500`; a "Oculta" em `text-danger-600` e negrito; o
    // título da seção em negrito; o nome em `text-surface-800`.
    let (cor_do_titulo, negrito) = match linha.tipo {
        TipoDaLinha::Etapa => ("texto_secundario", false),
        TipoDaLinha::Oculta => ("erro", true),
        TipoDaLinha::Secao => ("texto_secundario", true),
        TipoDaLinha::Pessoa => ("texto_primario", false),
    };
    titulo.set_text(ui, linha.titulo);
    titulo.set_text_color(ui, ColorRef::token(cor_do_titulo));
    titulo.set_bold(ui, negrito);
    // W: a hora da etapa em `text-surface-800` ("Aguardando" em `text-surface-400`); a da pessoa em
    // `text-surface-500`.
    let (texto_da_hora, cor_da_hora) = match (linha.tipo, linha.hora) {
        (TipoDaLinha::Etapa, None) => (aylis::tr("Aguardando"), "texto_terciario"),
        (TipoDaLinha::Pessoa, Some(h)) => (h, "texto_secundario"),
        (_, Some(h)) => (h, "texto_primario"),
        (_, None) => (String::new(), "texto_secundario"),
    };
    hora.set_text(ui, texto_da_hora);
    hora.set_text_color(ui, ColorRef::token(cor_da_hora));
}

/// O painel aberto fechou sozinho (o `on_close`: o clique fora, o Esc): ele volta ao form.
fn fechou_sozinho(ui: &mut Ui, form: ComponentId) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    if Popover::is_open(ui, c.popDetalheStatus.id) {
        return;
    }
    let Some(aberto) = aberto_em(ui, form) else {
        return;
    };
    let agora = ui.time();
    fechar(ui, &c);
    ui.extension::<DetalheDoStatus>().fechou = Some((form, aberto.mensagem_id, agora));
}

/// Fecha o detalhe do chat `c` (o mouse saiu, o clique no ✓, a roda, um menu da mensagem, o chat
/// que fecha): a espera para, e o painel volta escondido para dentro do form (na raiz da janela,
/// preso à lista, o próximo layout o mostraria de novo: IR-47). Aberto pelo clique, o foco volta
/// para onde estava.
pub(crate) fn fechar(ui: &mut Ui, c: &FrmChatComponents) {
    let form = c.form.id;
    desarmar(ui, c);
    let aberto = ui
        .extension::<DetalheDoStatus>()
        .aberto
        .take_if(|a| a.form == form);
    let painel = c.popDetalheStatus.id;
    if let Some(aberto) = aberto
        && aberto.pelo_clique
        && let Some(foco) = aberto.foco.filter(|&f| ui.contains(f))
        && ui.focused(ui.root_of(form)).is_none_or(|f| dentro(ui, f, painel))
    {
        ui.set_focus(foco);
    }
    if ui.parent(painel) != Some(form)
        && let Err(erro) = ui.set_parent(painel, Some(form))
    {
        tracing::warn!("o detalhe do status não voltou ao chat: {erro}");
    }
    if let Some(cb) = ui.control_mut(painel) {
        cb.set_visible(false);
    }
    ui.invalidate();
}

#[cfg(test)]
mod testes {
    use conversa_modelo::mensagem::{Conteudo, StatusTranscricao, TipoConteudo};
    use time::macros::datetime;

    use super::*;

    const AGORA: OffsetDateTime = datetime!(2026-11-27 15:00 UTC);

    fn mensagem(tipo: TipoConteudo, excluida_em: Option<OffsetDateTime>) -> Mensagem {
        Mensagem {
            id: 1,
            remetente_id: 7,
            remetente: "Ana".into(),
            conversa_id: 42,
            inserida: AGORA,
            visivel_em: None,
            excluida_em,
            referencia: None,
            recebida: false,
            visualizada: false,
            reproduzida: false,
            conteudos: vec![Conteudo {
                id: Some(1),
                ordem: 1,
                tipo,
                conteudo: "Oi".into(),
                nome: String::new(),
                extensao: String::new(),
                transcricao_status: StatusTranscricao::Nenhuma,
                transcricao: String::new(),
                chat_chamada_id: None,
                duracao: None,
                intensidade: None,
            }],
            reacoes: Vec::new(),
            enviando: false,
            falhou: false,
            postagem: None,
            confirmacao: None,
            postagem_id: None,
            pastas: Vec::new(),
        }
    }

    fn destinatario(nome: &str, recebida: Option<OffsetDateTime>, visualizada: Option<OffsetDateTime>) -> StatusDestinatario {
        StatusDestinatario {
            usuario_id: 2,
            nome: nome.into(),
            recebida,
            visualizada,
            reproduzida: None,
        }
    }

    fn linha(tipo: TipoDaLinha, titulo: &str, hora: Option<&str>) -> LinhaDoDetalhe {
        LinhaDoDetalhe {
            tipo,
            titulo: titulo.into(),
            hora: hora.map(Into::into),
        }
    }

    /// O horário como "HH:MM" do UTC (o fuso da tela não entra no teste).
    fn hora(em: OffsetDateTime) -> String {
        format!("{:02}:{:02}", em.hour(), em.minute())
    }

    #[test]
    fn na_direta_cada_etapa_tem_a_hora_ou_fica_sem() {
        let recebida = datetime!(2026-11-27 15:01 UTC);
        let linhas = linhas_do_detalhe(
            &mensagem(TipoConteudo::Texto, None),
            &[destinatario("Bruno", Some(recebida), None)],
            false,
            hora,
        );
        assert_eq!(
            linhas,
            [
                linha(TipoDaLinha::Etapa, "Enviada", Some("15:00")),
                linha(TipoDaLinha::Etapa, "Recebida", Some("15:01")),
                linha(TipoDaLinha::Etapa, "Visualizada", None),
            ]
        );
        // O áudio tem a "Ouvida"; a oculta, a "Oculta" no fim.
        let titulos: Vec<_> = linhas_do_detalhe(
            &mensagem(TipoConteudo::GravacaoAudio, Some(AGORA)),
            &[],
            false,
            hora,
        )
        .into_iter()
        .map(|l| l.titulo)
        .collect();
        assert_eq!(titulos, ["Enviada", "Recebida", "Visualizada", "Ouvida", "Oculta"]);
    }

    #[test]
    fn no_grupo_a_oculta_em_cima_e_as_secoes_com_quantos_e_quem() {
        let t = datetime!(2026-11-27 15:02 UTC);
        let linhas = linhas_do_detalhe(
            &mensagem(TipoConteudo::Texto, Some(datetime!(2026-11-27 15:05 UTC))),
            &[
                destinatario("Bruno", Some(t), Some(t)),
                destinatario("Carla", Some(t), None),
                destinatario("Davi", None, None),
                destinatario("Eva", None, None),
            ],
            true,
            hora,
        );
        assert_eq!(
            linhas,
            [
                linha(TipoDaLinha::Oculta, "Oculta", Some("15:05")),
                linha(TipoDaLinha::Secao, "Visualizada por (1)", None),
                linha(TipoDaLinha::Pessoa, "Bruno", Some("15:02")),
                linha(TipoDaLinha::Secao, "Recebida por (1)", None),
                linha(TipoDaLinha::Pessoa, "Carla", Some("15:02")),
                linha(TipoDaLinha::Secao, "Aguardando (2)", None),
                linha(TipoDaLinha::Pessoa, "Davi", None),
                linha(TipoDaLinha::Pessoa, "Eva", None),
            ]
        );
        // Ninguém: nenhuma seção (só a "Oculta" da oculta).
        assert!(linhas_do_detalhe(&mensagem(TipoConteudo::Texto, None), &[], true, hora).is_empty());
    }

    #[test]
    fn a_altura_acompanha_as_linhas_ate_o_maximo() {
        assert_eq!(altura_do_painel(0), 36.0);
        assert_eq!(altura_do_painel(3), 76.0);
        assert_eq!(altura_do_painel(40), ALTURA_MAXIMA);
    }

    #[test]
    fn o_painel_fica_acima_do_status_pela_direita_e_embaixo_sem_espaco() {
        let area = RectF::new(0.0, 0.0, 600.0, 400.0);
        let status = RectF::new(500.0, 200.0, 14.0, 14.0);
        assert_eq!(lugar_do_painel(status, (240.0, 76.0), area), (274.0, 120.0));
        // No alto das mensagens: embaixo do ✓.
        let no_alto = RectF::new(500.0, 20.0, 14.0, 14.0);
        assert_eq!(lugar_do_painel(no_alto, (240.0, 76.0), area).1, 38.0);
        // Perto da borda esquerda: não sai das mensagens.
        let na_esquerda = RectF::new(10.0, 200.0, 14.0, 14.0);
        assert_eq!(lugar_do_painel(na_esquerda, (240.0, 76.0), area).0, MARGEM);
    }
}
