//! As menções (TODO 7.11, FC-508, ENV-05, MSG-12; W `MessageInput.vue` com o `MencaoDropdown.vue`
//! e o `MencaoLink.vue`; K `Mencoes.kt`):
//!
//! - **no campo:** o `@` no começo de uma palavra abre a lista de até 6 contatos (os outros da
//!   conta, pelo nome ou pelo login: [`sugestoes_de_mencao`]), ancorada no cursor (o
//!   `suggest_triggers` do `Memo`, IR-06); ↑/↓ escolhem, Enter, Tab ou o clique aceitam, Esc
//!   fecha. A escolhida entra como `@Nome ` e fica destacada (`highlight_words`, o estilo
//!   `Memo.highlight` do tema); a apagada do campo sai ([`mencoes_no_texto`]);
//! - **no envio:** cada `@Nome` escolhido vai como `@[Nome](id)` ([`texto_para_envio`]);
//! - **na bolha:** a `@Nome` já vem destacada (o `spans: mention` do `Markdown`, IR-03, com o
//!   `Markdown.mention` do tema e o `Markdown.bolha_propria.mention` na minha). Com o mouse em
//!   cima, o cartão do contato (a foto da direta ou a inicial, e o nome; W `MencaoLink.vue`), por
//!   cima das mensagens (`pnlCartaoMencao`, que não recebe o mouse); o clique abre a conversa
//!   direta com ele (a que existe ou uma nova, pelo caminho da "Nova conversa": W
//!   `iniciarConversaDireta`). Eu mesmo e quem não está nos contatos ficam sem cartão e sem
//!   clique, como no web.
//!
//! O `Markdown` não diz qual trecho está sob o mouse (IR-84): o cartão monta de novo o layout do
//! texto, com a paleta e as medidas da pintura, e acha o trecho no ponto ([`mencao_no_ponto`]).
//! O texto do campo e o das bolhas nunca vão ao registro.

use aylis::controls::Suggestion;
use aylis::core::{ComponentId, FontSpec, Image, PointF, RectF, Ui};
use aylis::markdown::{Layout, Markdown, Palette, parse};
use conversa_dados::LADO_DO_AVATAR;
use conversa_modelo::conversa::{Contato, TipoConversa};
use conversa_modelo::mencoes::{
    MencaoInserida, mencoes_no_texto, palavras_destacadas, sugestoes_de_mencao, termo_do_pedido, texto_para_envio,
};

use super::ligacao;
use super::midia::OrigemDoAnexo;
use super::miniaturas;
use crate::componentes::avatar;
use crate::generated::{FrmChat, FrmChatComponents, Label};
use crate::telas;
use crate::telas::dados_do_grupo::identificador_da_imagem;

/// O esquema do endereço da menção na bolha (`[@Nome](mention:42)`, o `markdown_da_bolha`).
const ESQUEMA: &str = "mention:";
/// O vão entre o cartão e a menção (W `mb-2`).
const VAO_DO_CARTAO: f32 = 8.0;
/// A folga do cartão até a borda das mensagens.
const BORDA_DO_CARTAO: f32 = 4.0;

/// As menções do campo do chat (no `Data` do form).
#[derive(Debug, Default, Clone)]
pub(crate) struct MencoesDoCampo {
    /// As escolhidas na lista que ainda estão no texto, na ordem.
    inseridas: Vec<MencaoInserida>,
    /// A última lista do `@` (os contatos, na ordem mostrada): o `on_suggestion_pick` diz o
    /// índice nela.
    sugeridas: Vec<MencaoInserida>,
}

impl MencoesDoCampo {
    /// As escolhidas que estão no campo agora.
    pub(crate) fn inseridas(&self) -> &[MencaoInserida] {
        &self.inseridas
    }
}

/// Os outros contatos da conta (sem a própria), por nome.
fn contatos(ui: &Ui) -> Vec<Contato> {
    telas::nucleo(ui)
        .and_then(|n| n.contatos().map(|c| c.outros()))
        .unwrap_or_default()
}

/// O pedido do `@` (o `on_suggest` do campo, com o trecho do `@` até o cursor): os contatos que
/// combinam vão para a lista do `Memo`; nenhum, a lista some.
pub(crate) fn pediu(ui: &mut Ui, frm: &mut FrmChat, pedido: &str) {
    let todos = contatos(ui);
    let achados = sugestoes_de_mencao(&todos, termo_do_pedido(pedido));
    frm.data.mencoes.sugeridas = achados.iter().map(|c| MencaoInserida::new(c.nome.clone(), c.id)).collect();
    let itens = achados
        .iter()
        .map(|c| Suggestion {
            label: c.nome.clone(),
            detail: String::new(),
            insert: String::new(),
            kind: "person".into(),
        })
        .collect();
    aylis::controls::Memo::suggest(ui, frm.memMensagem.id, itens);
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
}

/// O texto do campo mudou: a menção apagada sai, e o destaque acompanha.
pub(crate) fn campo_mudou(ui: &mut Ui, frm: &mut FrmChat, texto: &str) {
    let presentes = mencoes_no_texto(texto, &frm.data.mencoes.inseridas);
    if presentes != frm.data.mencoes.inseridas {
        frm.data.mencoes.inseridas = presentes;
    }
    destacar(ui, frm.memMensagem.id, &frm.data.mencoes.inseridas);
}

/// As menções `inseridas` ficam no campo (o texto já está nele): o rascunho que volta (7.18).
pub(crate) fn por_no_campo(ui: &mut Ui, frm: &mut FrmChat, inseridas: Vec<MencaoInserida>) {
    frm.data.mencoes.inseridas = inseridas;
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
    let atuais = ui.get::<aylis::controls::Memo>(memo).map(|m| m.highlight_words.clone());
    if atuais.as_deref() == Some(palavras.as_str()) {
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

/// A menção sob o ponto `ponto` (coordenadas do `Markdown` `md`): o endereço e o retângulo dela
/// (coordenadas da tela). O `Markdown` não diz (IR-84): o layout é montado de novo como a
/// pintura monta (a paleta do tema na variante dele, a fonte dele e as medidas do `Ui`).
pub fn mencao_no_ponto(ui: &Ui, md: ComponentId, ponto: PointF) -> Option<(String, RectF)> {
    let markdown = ui.get::<Markdown>(md)?;
    if markdown.spans.trim().is_empty() || markdown.text.is_empty() {
        return None;
    }
    let tema = ui.theme_of(md);
    let base = &markdown.base;
    let resolvida = ui.font_of(md);
    let propria = base.font().size;
    let escala = base.text_scale();
    let mut paleta = Palette::from_theme(tema, markdown.font_size);
    paleta.body = FontSpec {
        size: propria.unwrap_or(paleta.body.size) * escala,
        ..resolvida
    };
    paleta.apply_parts(tema, base.style(), &markdown.spans);
    let folga = base.padding();
    let largura = (base.bounds().width - folga.left - folga.right).max(0.0);
    let blocos = parse(&markdown.text);
    let layout = Layout::build(
        &blocos,
        largura,
        &paleta,
        &mut |texto, estilo| ui.measure_text(texto, estilo).width,
        &mut |_| None,
    );
    let rolagem = markdown.scroll_offset();
    let no_conteudo = PointF::new(ponto.x - folga.left, ponto.y - folga.top + rolagem);
    let endereco = layout.link_at(no_conteudo)?;
    if !endereco.starts_with(ESQUEMA) {
        return None;
    }
    let origem = ui.absolute_rect(md)?;
    // O retângulo de todos os pedaços dela (o nome que quebra a linha fica com o primeiro).
    let pedaco = layout.items.iter().find_map(|item| match item {
        aylis::markdown::Item::Text { rect, link: Some(l), .. } if l == endereco && rect.contains(no_conteudo) => {
            Some(*rect)
        }
        _ => None,
    })?;
    let na_tela = RectF::new(
        origem.x + folga.left + pedaco.x,
        origem.y + folga.top + pedaco.y - rolagem,
        pedaco.width,
        pedaco.height,
    );
    Some((endereco.to_owned(), na_tela))
}

/// O cartão à mostra agora: o chat e o contato.
#[derive(Default)]
struct CartaoDaMencao {
    aberto: Option<(ComponentId, i64)>,
    /// O avatar do cartão (criado pelo código: a IDE não conhece a classe), por chat.
    avatar: Option<(ComponentId, ComponentId)>,
}

/// O mouse andou sobre o texto `md` de uma bolha do chat `form`, no ponto `ponto` (coordenadas
/// dele): sobre uma menção de contato, o cartão dela; fora, o cartão some.
pub(crate) fn mouse_no_texto(ui: &mut Ui, form: ComponentId, md: ComponentId, ponto: PointF) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let sob_o_mouse = mencao_no_ponto(ui, md, ponto)
        .and_then(|(endereco, lugar)| contato_da_mencao(ui, &endereco).map(|contato| (contato, lugar)));
    let Some((contato, lugar)) = sob_o_mouse else {
        esconder_o_cartao(ui, &c);
        return;
    };
    mostrar_o_cartao(ui, &c, &contato, lugar);
}

/// O cartão de `contato` em cima da menção (`lugar`, coordenadas da tela), dentro das mensagens.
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
    let (largura, altura) = ui
        .control(c.pnlCartaoMencao.id)
        .map_or((0.0, 0.0), |cb| (cb.width(), cb.height()));
    let (x, y) = lugar_do_cartao(lugar, (largura, altura), area);
    c.pnlCartaoMencao.set_left(ui, f64::from(x - area.x));
    c.pnlCartaoMencao.set_top(ui, f64::from(y - area.y));
    if !c.pnlCartaoMencao.visible(ui) {
        c.pnlCartaoMencao.set_visible(ui, true);
    }
}

/// Onde o cartão de `tamanho` fica (coordenadas da tela): centrado em cima da menção `lugar`, ou
/// embaixo dela quando não cabe em cima, sem sair da `area` das mensagens.
pub fn lugar_do_cartao(lugar: RectF, tamanho: (f32, f32), area: RectF) -> (f32, f32) {
    let (largura, altura) = tamanho;
    let minimo = area.x + BORDA_DO_CARTAO;
    let maximo = (area.x + area.width - largura - BORDA_DO_CARTAO).max(minimo);
    let x = (lugar.x + lugar.width / 2.0 - largura / 2.0).clamp(minimo, maximo);
    let em_cima = lugar.y - VAO_DO_CARTAO - altura;
    let y = if em_cima >= area.y + BORDA_DO_CARTAO {
        em_cima
    } else {
        lugar.y + lugar.height + VAO_DO_CARTAO
    };
    (x, y)
}

/// O avatar do cartão: a foto da conversa direta com o contato, se há (os contatos não trazem
/// foto; W `avatarUrl` do `MencaoLink.vue`), ou a inicial.
fn preencher_o_avatar(ui: &mut Ui, c: &FrmChatComponents, contato: &Contato) {
    let Some(avatar_id) = avatar_do_cartao(ui, c) else {
        return;
    };
    if let Some(a) = ui.get_mut::<avatar::AvatarConversa>(avatar_id) {
        a.display_name = contato.nome.clone();
        a.emoji = String::new();
        a.set_foto(None);
    }
    let foto = telas::nucleo(ui).and_then(|n| {
        n.conversas()
            .atuais()
            .iter()
            .find(|conversa| conversa.tipo == TipoConversa::Direta && conversa.destinatario_id == Some(contato.id))
            .and_then(|conversa| conversa.avatar_url.as_ref())
            .and_then(identificador_da_imagem)
    });
    let Some(identificador) = foto else {
        return;
    };
    let (form, contato_id) = (c.form.id, contato.id);
    miniaturas::carregar(ui, OrigemDoAnexo::Servidor(identificador), LADO_DO_AVATAR, move |ui, pronta| {
        let ainda = ui.extension_ref::<CartaoDaMencao>().and_then(|e| e.aberto) == Some((form, contato_id));
        if let (true, Some(pronta)) = (ainda, pronta)
            && let Some(a) = ui.get_mut::<avatar::AvatarConversa>(avatar_id)
        {
            a.set_foto(Some(Image::encoded(pronta.bytes)));
            ui.invalidate();
        }
    });
}

/// O avatar do cartão do chat `c`, criado na primeira vez.
fn avatar_do_cartao(ui: &mut Ui, c: &FrmChatComponents) -> Option<ComponentId> {
    let form = c.form.id;
    if let Some((f, id)) = ui.extension_ref::<CartaoDaMencao>().and_then(|e| e.avatar)
        && f == form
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

/// O cartão à mostra no chat `c`: o contato.
pub fn cartao_aberto(ui: &Ui, c: &FrmChatComponents) -> Option<i64> {
    let (form, contato) = ui.extension_ref::<CartaoDaMencao>()?.aberto?;
    (form == c.form.id && c.pnlCartaoMencao.visible(ui)).then_some(contato)
}

/// O nome no cartão à mostra (para os testes).
pub fn nome_no_cartao(ui: &Ui, c: &FrmChatComponents) -> String {
    Label {
        id: c.lblNomeCartaoMencao.id,
    }
    .text(ui)
}

/// O chat `form` está aberto (para quem chega de fora).
#[allow(dead_code, reason = "para o rascunho (7.18)")]
fn aberto(ui: &Ui, form: ComponentId) -> bool {
    ligacao::aberto(ui).is_some_and(|(c, _)| c.form.id == form)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_cartao_fica_em_cima_da_mencao_e_embaixo_quando_nao_cabe() {
        let area = RectF::new(0.0, 100.0, 400.0, 500.0);
        let tamanho = (112.0, 90.0);
        // No meio: centrado e em cima, com o vão.
        let (x, y) = lugar_do_cartao(RectF::new(200.0, 300.0, 40.0, 18.0), tamanho, area);
        assert_eq!((x, y), (164.0, 202.0));
        // Perto da borda esquerda e da direita: dentro da área.
        assert_eq!(lugar_do_cartao(RectF::new(0.0, 300.0, 20.0, 18.0), tamanho, area).0, 4.0);
        assert_eq!(
            lugar_do_cartao(RectF::new(390.0, 300.0, 20.0, 18.0), tamanho, area).0,
            400.0 - 112.0 - 4.0
        );
        // Em cima não cabe: embaixo.
        assert_eq!(lugar_do_cartao(RectF::new(200.0, 150.0, 40.0, 18.0), tamanho, area).1, 176.0);
    }
}
