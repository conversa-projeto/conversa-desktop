//! As menções (TODO 7.11, FC-508, ENV-05, MSG-12; W `MessageInput.vue` com o `MencaoDropdown.vue`
//! e o `MencaoLink.vue`; K `Mencoes.kt` e o `SugestoesDeMencao` do `CampoMensagem.kt`):
//!
//! - **no campo:** o `@` no começo de uma palavra abre a lista de até 6 contatos (os outros da
//!   conta, pelo nome ou pelo login: [`sugestoes_de_mencao`]), ancorada no cursor (o
//!   `suggest_triggers` do `Memo`, IR-06); ↑/↓ escolhem, Enter, Tab ou o clique aceitam, Esc
//!   fecha. A escolhida entra como `@Nome ` e fica destacada (`highlight_words`, o estilo
//!   `Memo.highlight` do tema); a que deixa de estar inteira no texto sai ([`mencoes_no_texto`]).
//!   O texto colado com `@[Nome](id)` entra como `@Nome`, já escolhido ([`colou`]);
//! - **no envio:** cada `@Nome` escolhido vai como `@[Nome](id)` ([`texto_para_envio`]);
//! - **na bolha:** a `@Nome` já vem destacada (o `spans: mention` do `Markdown`, IR-03, com o
//!   `Markdown.mention` do tema e o `Markdown.bolha_propria.mention` na minha). Com o mouse em
//!   cima, o cartão do contato (a foto ou a inicial, e o nome; W `MencaoLink.vue`), por cima das
//!   mensagens (`pnlCartaoMencao`, que não recebe o mouse); o clique abre a conversa direta com
//!   ele (a que existe ou uma nova, pelo caminho da "Nova conversa": W `iniciarConversaDireta`).
//!   Eu mesmo e quem não está nos contatos ficam sem cartão e sem clique (W `v-if="contato"`).
//!
//! O `Markdown` não diz qual trecho está sob o mouse (IR-84): o cartão monta de novo o layout do
//! texto, com a paleta e as medidas da pintura, e acha o trecho no ponto ([`mencao_no_ponto`]).
//! O texto do campo e o das bolhas nunca vão ao registro.

use aylis::controls::{Memo, Suggestion};
use aylis::core::{ComponentId, FontSpec, Image, PointF, RectF, TextStyle, Ui};
use aylis::markdown::{Item, Layout, Markdown, Palette, parse};
use conversa_dados::LADO_DO_AVATAR;
use conversa_modelo::conversa::{Contato, TipoConversa};
use conversa_modelo::mencoes::{
    MencaoInserida, extrair_mencoes_cruas, mencoes_no_texto, palavras_destacadas, sugestoes_de_mencao, termo_do_pedido,
    texto_para_envio,
};

use super::midia::OrigemDoAnexo;
use super::{acoes, miniaturas, reacoes};
use crate::componentes::avatar;
use crate::generated::{FrmChat, FrmChatComponents};
use crate::telas;
use crate::telas::dados_do_grupo::identificador_da_imagem;

/// O esquema do endereço da menção na bolha (`[@Nome](mention:42)`, o `markdown_da_bolha`).
const ESQUEMA: &str = "mention:";

/// As menções do campo do chat (no `Data` do form).
#[derive(Debug, Default, Clone)]
pub(crate) struct MencoesDoCampo {
    /// As escolhidas na lista que ainda estão no texto, na ordem.
    inseridas: Vec<MencaoInserida>,
    /// A última lista do `@` (os contatos, na ordem mostrada): o `on_suggestion_pick` diz o
    /// índice nela.
    sugeridas: Vec<MencaoInserida>,
}

/// Os outros contatos da conta (sem a própria), por nome.
fn contatos(ui: &Ui) -> Vec<Contato> {
    telas::nucleo(ui)
        .and_then(|n| n.contatos().map(|c| c.outros()))
        .unwrap_or_default()
}

/// A lista do `@` do campo `memo` está à mostra.
pub(crate) fn lista_aberta(ui: &Ui, memo: ComponentId) -> bool {
    ui.get::<Memo>(memo).is_some_and(Memo::suggestions_visible)
}

/// O pedido do `@` (o `on_suggest` do campo, com o trecho do `@` até o cursor): os contatos que
/// combinam vão para a lista do `Memo`; nenhum, a lista some.
pub(crate) fn pediu(ui: &mut Ui, frm: &mut FrmChat, pedido: &str) {
    let todos = contatos(ui);
    let achados = sugestoes_de_mencao(&todos, termo_do_pedido(pedido));
    frm.data.mencoes.sugeridas = achados
        .iter()
        .map(|c| MencaoInserida::new(c.nome.clone(), c.id))
        .collect();
    let itens = achados
        .iter()
        .map(|c| Suggestion {
            label: c.nome.clone(),
            kind: "person".into(),
            ..Suggestion::default()
        })
        .collect();
    Memo::suggest(ui, frm.memMensagem.id, itens);
}

/// A escolhida da lista (o `on_suggestion_pick`, com o índice na última lista): o `Memo` já pôs o
/// `@Nome ` no texto; a menção fica guardada e destacada.
pub(crate) fn escolheu(ui: &mut Ui, frm: &mut FrmChat, indice: i64) {
    let escolhida = usize::try_from(indice)
        .ok()
        .and_then(|i| frm.data.mencoes.sugeridas.get(i))
        .cloned();
    let Some(escolhida) = escolhida else {
        return;
    };
    if !frm.data.mencoes.inseridas.contains(&escolhida) {
        frm.data.mencoes.inseridas.push(escolhida);
    }
    destacar(ui, frm.memMensagem.id, &frm.data.mencoes.inseridas);
    super::rascunho::acompanhar(ui, frm);
}

/// O texto do campo mudou: a menção que deixou de estar inteira sai, e o destaque acompanha.
pub(crate) fn campo_mudou(ui: &mut Ui, frm: &mut FrmChat, texto: &str) {
    let presentes = mencoes_no_texto(texto, &frm.data.mencoes.inseridas);
    if presentes != frm.data.mencoes.inseridas {
        frm.data.mencoes.inseridas = presentes;
    }
    destacar(ui, frm.memMensagem.id, &frm.data.mencoes.inseridas);
}

/// O texto colado (sem cara de código): o `@[Nome](id)` vira `@Nome` (W e K
/// `extrairMencoesCruas`). Devolve o texto que entra no campo e guarda as menções dele, para o
/// [`colou`] depois de o texto entrar.
pub(crate) fn texto_colado(texto: &str) -> (String, Vec<MencaoInserida>) {
    extrair_mencoes_cruas(texto)
}

/// O texto colado entrou no campo do chat `form`: as `mencoes` dele ficam escolhidas, e o
/// rascunho acompanha (7.18).
pub(crate) fn colou(ui: &mut Ui, form: ComponentId, mencoes: Vec<MencaoInserida>) {
    if mencoes.is_empty() {
        return;
    }
    ui.with_form::<FrmChat>(form, move |frm, ui| {
        juntar(ui, frm, mencoes);
        super::rascunho::acompanhar(ui, frm);
    });
}

/// O texto com `mencoes` já está no campo (o colado, o rascunho que voltou): elas se juntam às
/// escolhidas (só as que estão inteiras no texto) e ficam destacadas.
pub(crate) fn juntar(ui: &mut Ui, frm: &mut FrmChat, mencoes: Vec<MencaoInserida>) {
    let texto = frm.memMensagem.text(ui);
    let mut todas = frm.data.mencoes.inseridas.clone();
    todas.extend(mencoes);
    frm.data.mencoes.inseridas = mencoes_no_texto(&texto, &todas);
    destacar(ui, frm.memMensagem.id, &frm.data.mencoes.inseridas);
}

/// O texto que vai ao servidor (o envio, o rascunho): cada `@Nome` escolhido como `@[Nome](id)`.
pub(crate) fn para_o_servidor(frm: &FrmChat, texto: &str) -> String {
    texto_para_envio(texto, &frm.data.mencoes.inseridas)
}

/// O campo enviado: as menções dele saem.
pub(crate) fn esvaziar(ui: &mut Ui, frm: &mut FrmChat) {
    frm.data.mencoes = MencoesDoCampo::default();
    destacar(ui, frm.memMensagem.id, &[]);
}

/// As palavras destacadas do campo `memo`, se mudaram.
fn destacar(ui: &mut Ui, memo: ComponentId, inseridas: &[MencaoInserida]) {
    let palavras = palavras_destacadas(inseridas);
    let iguais = ui.get::<Memo>(memo).is_some_and(|m| m.highlight_words == palavras);
    if iguais {
        return;
    }
    if let Err(erro) = ui.set_prop(memo, "highlight_words", palavras) {
        tracing::warn!("o destaque das menções do campo não foi: {erro}");
    }
}

/// O contato da menção `endereco` (`mention:42`) que tem cartão e clique: um dos outros da conta.
fn contato_da_mencao(ui: &Ui, endereco: &str) -> Option<Contato> {
    let id: i64 = endereco.strip_prefix(ESQUEMA)?.parse().ok()?;
    if id <= 0 {
        return None;
    }
    contatos(ui).into_iter().find(|c| c.id == id)
}

/// O clique numa menção da bolha (o `on_span_click`): a conversa direta com a pessoa abre (a que
/// existe ou uma nova). Eu mesmo e quem não está nos contatos, nada.
pub(crate) fn clicou(ui: &mut Ui, form: ComponentId, endereco: &str) {
    let Some(contato) = contato_da_mencao(ui, endereco) else {
        tracing::debug!("a menção clicada não é de um contato");
        return;
    };
    esconder_o_cartao_de(ui, form);
    let contato_id = contato.id;
    ui.poster().post(move |ui| {
        if !telas::conversas::ligacao::abrir_a_direta(ui, contato_id) {
            tracing::debug!("sem a lista de conversas, a direta da menção não abre");
        }
    });
}

/// A menção sob o ponto `ponto` (coordenadas do `Markdown` `md`): o endereço dela (`mention:42`) e
/// o retângulo do pedaço sob o ponto (coordenadas da tela). O `Markdown` não diz (IR-84): o
/// layout é montado de novo como a pintura monta (a paleta do tema na variante dele, a fonte dele
/// e as medidas do `Ui`).
pub fn mencao_no_ponto(ui: &Ui, md: ComponentId, ponto: PointF) -> Option<(String, RectF)> {
    let markdown = ui.get::<Markdown>(md)?;
    if markdown.text.is_empty() || !markdown.spans.contains("mention") {
        return None;
    }
    let tema = ui.theme_of(md);
    let base = &markdown.base;
    // Como a pintura: a fonte resolvida do controle, no tamanho dele, na escala de texto da vista.
    let resolvida = ui.font_of(md);
    let propria = base.font().size;
    let escala = base.text_scale();
    let mut paleta = Palette::from_theme(tema, markdown.font_size);
    paleta.body = FontSpec {
        size: propria.unwrap_or(paleta.body.size) * escala,
        ..resolvida
    };
    paleta.spans = aylis::markdown::span_schemes(&markdown.spans);
    paleta.apply_parts(tema, base.style());
    let folga = base.padding();
    let largura = (base.bounds().width - folga.left - folga.right).max(0.0);
    if largura <= 0.0 {
        return None;
    }
    let blocos = parse(&markdown.text);
    let mut medir = |texto: &str, estilo: &TextStyle| ui.measure_text(texto, estilo).width;
    let mut imagens = |_: &str| None;
    let layout = Layout::build(&blocos, largura, &paleta, &mut medir, &mut imagens);
    let rolagem = markdown.scroll_offset();
    let no_conteudo = PointF::new(ponto.x - folga.left, ponto.y - folga.top + rolagem);
    let pedaco = layout.items.iter().find_map(|item| match item {
        Item::Text {
            rect, link: Some(l), ..
        } if l.starts_with(ESQUEMA) && rect.contains(no_conteudo) => Some((l.clone(), *rect)),
        _ => None,
    })?;
    let (endereco, lugar) = pedaco;
    let origem = ui.absolute_rect(md)?;
    let na_tela = RectF::new(
        origem.x + folga.left + lugar.x,
        origem.y + folga.top + lugar.y - rolagem,
        lugar.width,
        lugar.height,
    );
    Some((endereco, na_tela))
}

/// O cartão à mostra agora (o chat e o contato) e o avatar dele, por chat.
#[derive(Default)]
struct CartaoDaMencao {
    aberto: Option<(ComponentId, i64)>,
    /// O avatar do cartão (criado pelo código: a IDE não conhece a classe), com o chat dele.
    avatar: Option<(ComponentId, ComponentId)>,
}

/// O mouse andou sobre o texto `md` de uma bolha do chat `form`, no ponto `ponto` (coordenadas
/// dele): sobre a menção de um contato, o cartão dela; fora, o cartão some. Com um menu da
/// mensagem aberto, nada de cartão (como a dica de quem reagiu).
pub(crate) fn mouse_no_texto(ui: &mut Ui, form: ComponentId, md: ComponentId, ponto: PointF) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let sob_o_mouse = mencao_no_ponto(ui, md, ponto)
        .filter(|_| !acoes::algum_aberto(ui, &c))
        .and_then(|(endereco, lugar)| contato_da_mencao(ui, &endereco).map(|contato| (contato, lugar)));
    match sob_o_mouse {
        Some((contato, lugar)) => mostrar_o_cartao(ui, &c, &contato, lugar),
        None => esconder_o_cartao(ui, &c),
    }
}

/// O cartão de `contato` em cima da menção (`lugar`, coordenadas da tela), dentro das mensagens
/// (o mesmo lugar da dica de quem reagiu: em cima, ou embaixo quando não cabe).
fn mostrar_o_cartao(ui: &mut Ui, c: &FrmChatComponents, contato: &Contato, lugar: RectF) {
    let form = c.form.id;
    let estado = ui.extension::<CartaoDaMencao>();
    let mesmo = estado.aberto == Some((form, contato.id));
    estado.aberto = Some((form, contato.id));
    if !mesmo {
        c.lblNomeCartaoMencao.set_text(ui, contato.nome.as_str());
        preencher_o_avatar(ui, c, contato);
    }
    let Some(area) = ui.absolute_rect(c.lytDicaReacoes.id) else {
        return;
    };
    let tamanho = ui
        .control(c.pnlCartaoMencao.id)
        .map_or((0.0, 0.0), |cb| (cb.width(), cb.height()));
    let (x, y) = reacoes::lugar_da_dica(lugar, tamanho, area);
    c.pnlCartaoMencao.set_left(ui, f64::from(x - area.x));
    c.pnlCartaoMencao.set_top(ui, f64::from(y - area.y));
    if !c.pnlCartaoMencao.visible(ui) {
        c.pnlCartaoMencao.set_visible(ui, true);
    }
}

/// O avatar do cartão: a foto do contato ou a da conversa direta com ele (W `avatarUrl` do
/// `MencaoLink.vue`), ou a inicial enquanto ela não chega (e quando não há).
fn preencher_o_avatar(ui: &mut Ui, c: &FrmChatComponents, contato: &Contato) {
    let Some(avatar_id) = avatar_do_cartao(ui, c) else {
        return;
    };
    if let Some(a) = ui.get_mut::<avatar::AvatarConversa>(avatar_id) {
        a.display_name = contato.nome.clone();
        a.emoji = String::new();
        a.set_foto(None);
    }
    let da_direta = || {
        telas::nucleo(ui).and_then(|n| {
            n.conversas()
                .atuais()
                .into_iter()
                .find(|conversa| conversa.tipo == TipoConversa::Direta && conversa.destinatario_id == Some(contato.id))
                .and_then(|conversa| conversa.avatar_url)
        })
    };
    let foto = contato
        .avatar_url
        .clone()
        .or_else(da_direta)
        .as_ref()
        .and_then(identificador_da_imagem);
    let Some(identificador) = foto else {
        return;
    };
    let (form, contato_id) = (c.form.id, contato.id);
    miniaturas::carregar(
        ui,
        OrigemDoAnexo::Servidor(identificador),
        LADO_DO_AVATAR,
        move |ui, pronta| {
            let ainda = ui.extension_ref::<CartaoDaMencao>().and_then(|e| e.aberto) == Some((form, contato_id));
            if let (true, Some(pronta)) = (ainda, pronta)
                && let Some(a) = ui.get_mut::<avatar::AvatarConversa>(avatar_id)
            {
                a.set_foto(Some(Image::encoded(pronta.bytes)));
                ui.invalidate();
            }
        },
    );
}

/// O avatar do cartão do chat `c`, criado na primeira vez (a IDE não conhece a classe do app).
fn avatar_do_cartao(ui: &mut Ui, c: &FrmChatComponents) -> Option<ComponentId> {
    let form = c.form.id;
    if let Some((dono, id)) = ui.extension_ref::<CartaoDaMencao>().and_then(|e| e.avatar)
        && dono == form
        && ui.contains(id)
    {
        return Some(id);
    }
    let id = match ui.create(avatar::CLASSE, Some(c.lytAvatarCartaoMencao.id)) {
        Ok(id) => id,
        Err(erro) => {
            tracing::warn!("o avatar do cartão da menção não foi criado: {erro}");
            return None;
        }
    };
    if let Some(base) = ui.control_mut(id) {
        base.set_align(aylis::core::Align::Client);
        base.set_hit_test(false);
    }
    ui.extension::<CartaoDaMencao>().avatar = Some((form, id));
    Some(id)
}

/// Tira o cartão do chat `c` (o mouse saiu da menção ou do texto, a roda, um menu, o clique).
pub(crate) fn esconder_o_cartao(ui: &mut Ui, c: &FrmChatComponents) {
    let estado = ui.extension::<CartaoDaMencao>();
    if estado.aberto.is_some_and(|(form, _)| form == c.form.id) {
        estado.aberto = None;
    }
    if c.pnlCartaoMencao.visible(ui) {
        c.pnlCartaoMencao.set_visible(ui, false);
    }
}

/// O mesmo, pelo form do chat.
pub(crate) fn esconder_o_cartao_de(ui: &mut Ui, form: ComponentId) {
    if let Some(c) = FrmChat::components_of(ui, form) {
        esconder_o_cartao(ui, &c);
    }
}

/// O cartão à mostra no chat `c`: o contato dele.
pub fn cartao_aberto(ui: &Ui, c: &FrmChatComponents) -> Option<i64> {
    let (form, contato) = ui.extension_ref::<CartaoDaMencao>()?.aberto?;
    (form == c.form.id && c.pnlCartaoMencao.visible(ui)).then_some(contato)
}

/// O nome no cartão do chat `c`.
pub fn nome_no_cartao(ui: &Ui, c: &FrmChatComponents) -> String {
    c.lblNomeCartaoMencao.text(ui)
}
