//! O menu de ações da mensagem (7.2, FC-500, ENV-20, GER-05; W `components/MensagemAcoes.vue` e
//! `MessageBubble.vue`; K `feature/chat` `AcoesMensagem.kt`; doc 03 §7.4).
//!
//! - **Clique direito** na bolha: o menu completo, junto do botão de ações (W `abrirViaContextMenu`):
//!   os emojis rápidos e o "Mais emojis", "Responder", "Encaminhar" (7.9; menos na votação, como o
//!   Kotlin), "Copiar" (7.10; na mensagem com texto ou imagem, como o Kotlin: o que vai depende de
//!   onde foi o clique, [`super::copiar`]) e, na minha, "Ocultar";
//! - **Ctrl + clique direito**: só a barra das reações, centrada no ponto, acima dele (embaixo, se
//!   não couber; W `abrirReacoesRapidas`);
//! - o **botão de ações** (a seta) aparece com o mouse sobre a mensagem: à direita da bolha das
//!   outras pessoas e à esquerda das minhas; na postagem, no canto de dentro do cartão. O clique
//!   abre o menu e, com ele aberto, fecha;
//! - pelo **teclado**, o Shift+F10 com o foco no texto ou na imagem da mensagem. A tecla de menu não
//!   chega ao app (IR-36);
//! - fecha com o clique fora e o Esc (o `Popover`) e com a roda sobre a lista; a barra de rolagem é
//!   um clique fora, e as teclas de rolar vão ao menu aberto;
//! - sem menu (nem botão) na chamada, na oculta e na que ainda não tem o id do servidor
//!   ([`abre_o_menu`]); o menu do sistema fica só no campo de texto (o `pmnCampo`);
//! - "Responder no privado" (7.22; W `MensagemAcoes.vue`, K `AcoesMensagem.kt`), depois do
//!   "Responder": só no grupo, na mensagem de outra pessoa, com as permissões `responder` e
//!   `encaminhar` ([`responde_no_privado`]); a lógica fica em [`super::privado`];
//! - "Pedir confirmação de leitura" (7.26, FC-525) depois do "Copiar", na minha que ainda pode
//!   pedir ([`pode_pedir_confirmacao`]), com a permissão `confirmacao` e fora da direta com bot. Com o texto da bolha
//!   selecionado, o clique direito é do próprio texto (o "Copiar" do
//!   `Markdown`, que copia a seleção); pelo botão de ações e pelo Shift+F10, o "Copiar" do menu
//!   copia a seleção.
//!
//! Os menus são `Popover` do form (`popAcoesMensagem`, `popReacoesRapidas` e `popMaisEmojis`, com o
//! `EmojiPicker` que o app já usa: o contorno da IR-13; o seletor como o do web é a 7.28). A lista do
//! "+N" das reações (7.3, `popMaisReacoes`; [`abrir_mais_reacoes`]) é um deles também. O
//! clique direito e o mouse que entra e sai das peças da lista chegam pelo `EventInterceptor`
//! `itcMensagens`: os eventos do Aylis não sobem aos pais, e a bolha tem peças por cima (o texto,
//! as imagens, os áudios). Ele é do app inteiro e olha só as peças da lista ([`na_lista`]): o de
//! escopo `form` não vê as linhas da `VirtualList`, cada uma um escopo de nomes (IR-72). O
//! `Popover` só abre ao lado de um componente (IR-73): ele abre preso à lista e vai para o ponto
//! certo logo depois. Aberto, ele fica na raiz da janela, onde os handlers do form não acham o
//! chat: os eventos dos componentes dele são ligados no código ([`ligar`]).

use aylis::controls::{Popover, VirtualList};
use aylis::core::{ComponentId, EventArgs, Key, KeyEvent, PointF, PointerButton, PointerEvent, PropValue, RectF, Ui};
use conversa_modelo::chat::{TipoExibicao, classificar_mensagem};
use conversa_modelo::confirmacao::pode_pedir_confirmacao;
use conversa_modelo::mensagem::{Mensagem, Reacao, TipoConteudo};
use conversa_modelo::reacoes::{REACOES_RAPIDAS, dividir_reacoes};
use time::OffsetDateTime;

use crate::componentes::dialogos::{self, Confirmacao};
use crate::componentes::seletor_de_emojis;
use crate::generated::{Button, ButtonStyle, FrmChat, FrmChatComponents, Label};
use crate::telas::chat::copiar::{self, AlvoDaCopia, CopiaDoMenu};
use crate::telas::chat::{encaminhar, ligacao, mencoes, privado, reacoes, selecao};

/// A distância mínima do menu até a borda da janela (W `MARGEM`).
const MARGEM: f32 = 8.0;
/// O lado do botão de ações (W `h-6 w-6`).
const LADO_DO_BOTAO: f32 = 24.0;
/// O vão entre a bolha e o botão de ações (W `pl-0.5`/`pr-0.5`).
const VAO_DO_BOTAO: f32 = 2.0;
/// O botão desce da borda de cima da bolha (W `mt-[3px]`).
const DESCIDA_DO_BOTAO: f32 = 3.0;
/// Na postagem, o botão fica dentro do cartão, a esta distância da borda direita (W `right-1.5`).
const RECUO_NA_POSTAGEM: f32 = 6.0;
/// O vão entre o botão de ações e o menu (W `bottom + 4`).
const VAO_DO_MENU: f32 = 4.0;
/// O clique no botão de ações logo depois de o clique fora fechar o menu dele não o abre de novo:
/// o botão alterna (W `toggleMenu`). Em segundos.
const JANELA_DO_ALTERNAR: f64 = 0.4;
/// O vão entre o "+N" das reações e a lista dele (W `pb-1.5`).
const VAO_DO_MAIS: f32 = 6.0;
/// A altura de uma linha da lista do "+N" (o `item_height` do `lstMaisReacoes`).
const LINHA_DO_MAIS: f32 = 28.0;
/// As linhas à mostra na lista do "+N"; com mais reações, ela rola.
const LINHAS_DO_MAIS: usize = 8;
/// A largura do menu completo (a do `popAcoesMensagem` no form).
const LARGURA_DO_MENU: f64 = 168.0;
/// A largura do menu completo com o "Pedir confirmação de leitura" (7.26), que é mais comprido.
const LARGURA_COM_O_PEDIR: f64 = 232.0;

/// As permissões que decidem os itens (W `auth.pode`; doc 01 §13.1). Antes de o servidor dizer,
/// tudo pode (como as outras permissões do chat).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PermissoesDasAcoes {
    /// Os emojis (`reagir`).
    pub reagir: bool,
    /// O "Responder" (`responder`).
    pub responder: bool,
    /// O "Ocultar" das próprias (`ocultar`).
    pub ocultar: bool,
    /// O "Encaminhar" (`encaminhar`; 7.9).
    pub encaminhar: bool,
    /// O "Pedir confirmação de leitura" (`confirmacao`; 7.26), fora da direta com bot (CON-16).
    pub pedir_confirmacao: bool,
}

impl Default for PermissoesDasAcoes {
    fn default() -> Self {
        Self {
            reagir: true,
            responder: true,
            ocultar: true,
            encaminhar: true,
            pedir_confirmacao: true,
        }
    }
}

/// O que o menu da mensagem mostra (W `MensagemAcoes.vue`; K `AcoesMensagem.kt`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ItensDoMenu {
    /// Os emojis rápidos e o "Mais emojis".
    pub reagir: bool,
    pub responder: bool,
    /// "Responder no privado" (7.22): só no grupo, na de outra pessoa ([`responde_no_privado`]).
    pub responder_no_privado: bool,
    /// Só na minha, que ainda não está oculta.
    pub ocultar: bool,
    /// Menos na votação ([`encaminha`]).
    pub encaminhar: bool,
    /// Na mensagem com texto ou imagem ([`copiar::copia`]); sem permissão, como no web.
    pub copiar: bool,
    /// "Pedir confirmação de leitura" (7.26): na minha que ainda pode pedir
    /// ([`pode_pedir_confirmacao`]).
    pub pedir_confirmacao: bool,
}

impl ItensDoMenu {
    /// O menu tem o que mostrar.
    pub fn algum(self) -> bool {
        self.reagir || self.responder || self.encaminhar || self.copiar || self.pedir_confirmacao || self.ocultar
    }

    /// Os divisores à mostra: o de baixo dos emojis (com algum item embaixo deles) e o de cima do
    /// "Ocultar" (W `border-t`), menos quando ele é o único item.
    pub fn divisores(self) -> (bool, bool) {
        let itens =
            self.responder || self.responder_no_privado || self.encaminhar || self.copiar || self.pedir_confirmacao;
        (
            self.reagir && (itens || self.ocultar),
            self.ocultar && (self.reagir || itens),
        )
    }
}

/// O "Responder no privado" da `mensagem` para a conta `eu` (7.22, FC-512, ENV-07; W
/// `MensagemAcoes.vue`, `isGroup && !isOwn && pode(Responder) && pode(Encaminhar)`; K
/// `AcoesMensagem.kt`): só no `grupo`, na de outra pessoa (com o id dela) que abre o menu
/// ([`abre_o_menu`]) e com as permissões `responder` e `encaminhar` (a resposta vai encaminhada).
/// A votação também, como no web e no Kotlin: vai só o comentário.
pub fn responde_no_privado(mensagem: &Mensagem, eu: i64, grupo: bool, permissoes: PermissoesDasAcoes) -> bool {
    grupo
        && mensagem.remetente_id != eu
        && mensagem.remetente_id > 0
        && abre_o_menu(mensagem)
        && permissoes.responder
        && permissoes.encaminhar
}

/// Os itens do menu de `mensagem` no chat da conversa (`grupo` ou não) para a conta `eu`: os de
/// [`itens_do_menu`] e o "Responder no privado" ([`responde_no_privado`]).
pub fn itens_na_conversa(
    mensagem: &Mensagem,
    eu: i64,
    grupo: bool,
    permissoes: PermissoesDasAcoes,
) -> Option<ItensDoMenu> {
    itens_do_menu(mensagem, eu, permissoes).map(|itens| ItensDoMenu {
        responder_no_privado: responde_no_privado(mensagem, eu, grupo, permissoes),
        ..itens
    })
}

/// A mensagem se encaminha: a votação não (K `AcoesMensagem.kt`, FC-518: o servidor recusa).
pub fn encaminha(mensagem: &Mensagem) -> bool {
    !mensagem.conteudos.iter().any(|c| c.tipo == TipoConteudo::Enquete)
}

/// O menu abre na mensagem (W `MessageBubble.vue`, `mensagem.id > 0 && !ehChamada && !ehExcluida`;
/// K `podeAbrirMenu`): a que já tem o id do servidor e não é chamada nem oculta.
pub fn abre_o_menu(mensagem: &Mensagem) -> bool {
    mensagem.id > 0 && !mensagem.oculta() && classificar_mensagem(mensagem) != TipoExibicao::Chamada
}

/// Os itens do menu de `mensagem` para a conta `eu` (W `MensagemAcoes.vue`): `None` é sem menu, e
/// sem o botão de ações. O "Ocultar" só na minha, com a permissão (W `isOwn && podeExcluir &&
/// auth.pode(Ocultar)`); o "Encaminhar", com a permissão e fora da votação; o "Copiar", com texto
/// ou imagem. O "Pedir confirmação de leitura" conta o prazo de 24 h até agora
/// ([`itens_do_menu_em`]).
pub fn itens_do_menu(mensagem: &Mensagem, eu: i64, permissoes: PermissoesDasAcoes) -> Option<ItensDoMenu> {
    itens_do_menu_em(mensagem, eu, permissoes, OffsetDateTime::now_utc())
}

/// O [`itens_do_menu`] em `agora` (o prazo do "Pedir confirmação de leitura", W
/// `podePedirConfirmacao`, com a permissão `confirmacao`).
pub fn itens_do_menu_em(
    mensagem: &Mensagem,
    eu: i64,
    permissoes: PermissoesDasAcoes,
    agora: OffsetDateTime,
) -> Option<ItensDoMenu> {
    if !abre_o_menu(mensagem) {
        return None;
    }
    let itens = ItensDoMenu {
        reagir: permissoes.reagir,
        responder: permissoes.responder,
        responder_no_privado: false,
        ocultar: mensagem.remetente_id == eu && permissoes.ocultar,
        encaminhar: permissoes.encaminhar && encaminha(mensagem),
        copiar: copiar::copia(mensagem),
        pedir_confirmacao: permissoes.pedir_confirmacao && pode_pedir_confirmacao(mensagem, eu, agora),
    };
    itens.algum().then_some(itens)
}

/// Os emojis rápidos com que eu já reagi à mensagem, na ordem de [`REACOES_RAPIDAS`]: ficam
/// destacados (W `jaReagi`).
pub fn ja_reagi(mensagem: &Mensagem) -> [bool; 7] {
    REACOES_RAPIDAS.map(|emoji| mensagem.reacoes.iter().any(|r| r.emoji == emoji && r.reagiu))
}

/// Onde o menu de `largura` × `altura` abre, junto do botão de ações `botao`, numa janela de
/// `janela` (W `calcularPosicao`): embaixo do botão se couber, senão em cima, senão no meio da
/// altura; pela esquerda do botão na de outra pessoa e pela direita na minha (e na postagem), sem
/// sair da janela.
pub fn lugar_do_menu(botao: RectF, (largura, altura): (f32, f32), janela: RectF, pela_direita: bool) -> PointF {
    let y = if botao.bottom() + altura + MARGEM <= janela.bottom() {
        botao.bottom() + VAO_DO_MENU
    } else if botao.y - altura - MARGEM >= janela.y {
        botao.y - altura - VAO_DO_MENU
    } else {
        (janela.y + (janela.height - altura) / 2.0).max(janela.y + MARGEM)
    };
    let x = if pela_direita { botao.right() - largura } else { botao.x };
    PointF::new(dentro_da_largura(x, largura, janela), y)
}

/// Onde a barra das reações de `largura` × `altura` abre, para o clique em `ponto` (W
/// `abrirReacoesRapidas`): centrada nele e logo acima; embaixo, se não couber.
pub fn lugar_da_barra(ponto: PointF, (largura, altura): (f32, f32), janela: RectF) -> PointF {
    let acima = ponto.y - altura - MARGEM;
    let y = if acima >= janela.y + MARGEM {
        acima
    } else {
        (ponto.y + MARGEM).min(janela.bottom() - altura - MARGEM)
    };
    PointF::new(dentro_da_largura(ponto.x - largura / 2.0, largura, janela), y)
}

/// Onde a lista "Mais emojis" abre, saindo da barra das reações `barra` (W
/// `abrirPickerDasReacoes`): acima dela se couber, senão embaixo, pela esquerda da barra.
pub fn lugar_da_lista_perto_da_barra(barra: RectF, (largura, altura): (f32, f32), janela: RectF) -> PointF {
    let acima = barra.y - altura - VAO_DO_MENU;
    let y = if acima >= janela.y + MARGEM {
        acima
    } else {
        (barra.bottom() + VAO_DO_MENU).min(janela.bottom() - altura - MARGEM)
    };
    PointF::new(dentro_da_largura(barra.x, largura, janela), y.max(janela.y + MARGEM))
}

/// Onde a lista do "+N" de `largura` × `altura` abre, saindo do botão `botao` (W `bottom-full
/// pb-1.5`, com `right-0` na minha e `left-0` na dos outros): acima dele; embaixo, se não couber.
pub fn lugar_do_mais(botao: RectF, (largura, altura): (f32, f32), janela: RectF, pela_direita: bool) -> PointF {
    let acima = botao.y - VAO_DO_MAIS - altura;
    let y = if acima >= janela.y + MARGEM {
        acima
    } else {
        (botao.bottom() + VAO_DO_MAIS).min(janela.bottom() - altura - MARGEM)
    };
    let x = if pela_direita { botao.right() - largura } else { botao.x };
    PointF::new(dentro_da_largura(x, largura, janela), y.max(janela.y + MARGEM))
}

/// `x` sem que a largura saia da janela (W `Math.min(Math.max(MARGEM, x), innerWidth - largura -
/// MARGEM)`).
fn dentro_da_largura(x: f32, largura: f32, janela: RectF) -> f32 {
    x.min(janela.right() - largura - MARGEM).max(janela.x + MARGEM)
}

/// A mensagem de um menu aberto: o que as ações usam (pelo id: o índice muda com a lista).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AlvoDoMenu {
    /// O form do chat.
    pub form: ComponentId,
    pub mensagem_id: i64,
    pub propria: bool,
    /// O `visivel_em` da mensagem: a agendada que ainda não saiu muda a confirmação do "Ocultar".
    pub visivel_em: Option<OffsetDateTime>,
    /// A postagem: a bolha da largura do chat, com o botão no canto de dentro (W `dentro`).
    pub postagem: bool,
    pub itens: ItensDoMenu,
    pub ja_reagi: [bool; 7],
    /// O que tinha o foco antes de o menu abrir: volta para ele quando o menu fecha sem ação.
    pub foco: Option<ComponentId>,
    /// Onde a lista "Mais emojis" se apoia: o botão de ações (no menu) ou a barra das reações.
    pub apoio: RectF,
    /// O apoio é a barra das reações (do Ctrl + clique direito).
    pub da_barra: bool,
}

/// O menu de mensagem aberto no app (um chat por vez), no `Ui`: os handlers do form e os das peças
/// das linhas o acham sem depender do form estar livre.
#[derive(Default)]
struct MenuDaMensagem {
    aberto: Option<AlvoDoMenu>,
    /// O menu que acabou de fechar sem ação (o id da mensagem e a hora do `Ui`): o clique no botão de
    /// ações dele, logo depois, não o abre de novo.
    fechou: Option<(i64, f64)>,
    /// O acerto do botão de ações já está na fila da tela.
    botao_agendado: bool,
    /// As reações da lista do "+N" aberta (7.3): o `on_bind` dela lê daqui.
    extras: Vec<Reacao>,
    /// Onde foi o clique que abriu o menu e o texto que estava selecionado (o "Copiar", 7.10).
    copia: CopiaDoMenu,
    /// O botão de ações sob o mouse e o texto selecionado na linha dele quando o mouse entrou: o
    /// clique no botão tira o foco do texto antes do `on_click`, e a seleção some com ele.
    selecao_no_botao: Option<(ComponentId, String)>,
}

/// A ação escolhida no menu (ou na barra, ou na lista "Mais emojis").
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AcaoDoMenu {
    Reagir(String),
    Responder,
    /// "Responder no privado" (7.22).
    ResponderNoPrivado,
    Ocultar,
    Encaminhar,
    /// "Selecionar" (7.27): a mensagem entra na seleção para pôr na pasta.
    Selecionar,
    Copiar,
    /// "Pedir confirmação de leitura" (7.26).
    PedirConfirmacao,
}

/// O form do chat acaba de ser criado: os botões dos menus da mensagem, a lista de emojis e o
/// fechar dos menus. São closures (`ui.on`), e não handlers do form: o `Popover` aberto vai para a
/// raiz da janela, e dali o handler do form não acha a instância do chat (IR-73).
pub(crate) fn ligar(ui: &mut Ui, c: &FrmChatComponents) {
    let form = c.form.id;
    for botao in emojis_do_menu(c).into_iter().chain(emojis_da_barra(c)) {
        ui.on(botao.id, "on_click", move |ui, _, _| {
            let emoji = botao.text(ui);
            escolher(ui, form, AcaoDoMenu::Reagir(emoji));
        });
    }
    for botao in [c.btnMaisEmojisMenu.id, c.btnMaisEmojisRapidos.id] {
        ui.on(botao, "on_click", move |ui, _, _| abrir_mais_emojis(ui, form));
    }
    // A escolha entra nos "Recentes" de todos os seletores; a bandeira não vale (7.28, IR-13).
    let seletor = c.pkrReacao;
    ui.on(c.pkrReacao.id, "on_select", move |ui, _, args| {
        if let EventArgs::Text(emoji) = args
            && seletor_de_emojis::usou(ui, seletor, emoji)
        {
            escolher(ui, form, AcaoDoMenu::Reagir(emoji.clone()));
        }
    });
    // O Esc na lista fecha a lista (W `@keydown.esc`); o `EmojiPicker` sozinho só limparia a busca.
    let lista = c.popMaisEmojis.id;
    ui.on(c.pkrReacao.id, "on_key_down", move |ui, _, args| {
        if let EventArgs::Key(tecla) = args
            && tecla.key == Key::Escape
        {
            ui.reply("handled", true);
            Popover::close(ui, lista);
        }
    });
    ui.on(c.btnResponderMensagem.id, "on_click", move |ui, _, _| {
        escolher(ui, form, AcaoDoMenu::Responder);
    });
    ui.on(c.btnResponderNoPrivado.id, "on_click", move |ui, _, _| {
        escolher(ui, form, AcaoDoMenu::ResponderNoPrivado);
    });
    ui.on(c.btnOcultarMensagem.id, "on_click", move |ui, _, _| {
        escolher(ui, form, AcaoDoMenu::Ocultar);
    });
    ui.on(c.btnEncaminharMensagem.id, "on_click", move |ui, _, _| {
        escolher(ui, form, AcaoDoMenu::Encaminhar);
    });
    ui.on(c.btnCopiarMensagem.id, "on_click", move |ui, _, _| {
        escolher(ui, form, AcaoDoMenu::Copiar);
    });
    ui.on(c.btnPedirConfirmacao.id, "on_click", move |ui, _, _| {
        escolher(ui, form, AcaoDoMenu::PedirConfirmacao);
    });
    ui.on(c.btnSelecionarMensagem.id, "on_click", move |ui, _, _| {
        escolher(ui, form, AcaoDoMenu::Selecionar);
    });
    for menu in menus(c) {
        ui.on(menu, "on_close", move |ui, _, _| fechou(ui, form));
    }
    ui.on(c.lstMaisReacoes.id, "on_bind", move |ui, _, args| {
        if let EventArgs::Value(PropValue::Int(indice)) = args
            && let Ok(indice) = usize::try_from(*indice)
        {
            preencher_mais_reacao(ui, form, indice);
        }
    });
}

/// O alvo do menu da linha `indice` do chat `frm` (`None`: a linha não tem menu).
pub(crate) fn alvo_da_linha(frm: &FrmChat, indice: usize) -> Option<AlvoDoMenu> {
    let mensagem = frm.data.mensagens.get(indice)?;
    let grupo = frm.data.tela.as_ref().is_some_and(|tela| tela.vm.grupo());
    let itens = itens_na_conversa(mensagem, frm.data.eu, grupo, permissoes_do_chat(frm))?;
    Some(alvo_da_mensagem(frm, mensagem, itens))
}

/// As permissões das ações no chat `frm` (tudo, antes de o servidor dizer).
fn permissoes_do_chat(frm: &FrmChat) -> PermissoesDasAcoes {
    frm.data
        .tela
        .as_ref()
        .map(|tela| tela.vm.estado().borrow().acoes)
        .unwrap_or_default()
}

/// O alvo de um menu de `mensagem` do chat `frm` com `itens`.
fn alvo_da_mensagem(frm: &FrmChat, mensagem: &Mensagem, itens: ItensDoMenu) -> AlvoDoMenu {
    AlvoDoMenu {
        form: frm.form.id,
        mensagem_id: mensagem.id,
        propria: mensagem.remetente_id == frm.data.eu,
        visivel_em: mensagem.visivel_em,
        postagem: classificar_mensagem(mensagem) == TipoExibicao::Postagem,
        itens,
        ja_reagi: ja_reagi(mensagem),
        foco: None,
        apoio: RectF::default(),
        da_barra: false,
    }
}

/// A bolha à mostra na linha `indice` (a do tipo e do lado da mensagem, ou o cartão da postagem).
fn bolha_da_linha(ui: &Ui, c: &FrmChatComponents, indice: usize) -> Option<ComponentId> {
    let lista = c.lstMensagens.id;
    ligacao::bolhas_da_linha(c)
        .into_iter()
        .chain([c.pnlPostagem.id])
        .filter_map(|modelo| VirtualList::part(ui, lista, indice, modelo))
        .find(|&id| ui.control(id).is_some_and(|cb| cb.visible()))
}

/// O lugar do botão de ações da linha `indice`, na janela (W `MensagemAcoes.vue`).
fn lugar_do_botao(ui: &Ui, c: &FrmChatComponents, indice: usize, alvo: &AlvoDoMenu) -> Option<RectF> {
    let bolha = ui.absolute_rect(bolha_da_linha(ui, c, indice)?)?;
    let x = if alvo.postagem {
        bolha.right() - RECUO_NA_POSTAGEM - LADO_DO_BOTAO
    } else if alvo.propria {
        bolha.x - VAO_DO_BOTAO - LADO_DO_BOTAO
    } else {
        bolha.right() + VAO_DO_BOTAO
    };
    Some(RectF::new(x, bolha.y + DESCIDA_DO_BOTAO, LADO_DO_BOTAO, LADO_DO_BOTAO))
}

/// A janela do form do chat, nas coordenadas em que os menus abrem.
fn janela(ui: &Ui, form: ComponentId) -> RectF {
    ui.absolute_rect(ui.root_of(form)).unwrap_or_default()
}

/// Os menus da mensagem no form (o completo, a barra, a lista de emojis e a do "+N").
fn menus(c: &FrmChatComponents) -> [ComponentId; 4] {
    [
        c.popAcoesMensagem.id,
        c.popReacoesRapidas.id,
        c.popMaisEmojis.id,
        c.popMaisReacoes.id,
    ]
}

/// Algum menu da mensagem está aberto no chat `c`.
pub(crate) fn algum_aberto(ui: &Ui, c: &FrmChatComponents) -> bool {
    menus(c).into_iter().any(|id| Popover::is_open(ui, id))
}

/// O menu aberto agora (o alvo dele), se é deste chat.
pub(crate) fn aberto(ui: &Ui, form: ComponentId) -> Option<AlvoDoMenu> {
    ui.extension_ref::<MenuDaMensagem>()
        .and_then(|m| m.aberto)
        .filter(|alvo| alvo.form == form)
}

/// Abre `menu` preso à lista e o leva a `lugar` (o `Popover` só abre ao lado de um componente:
/// IR-73). Depois do layout (os filhos no lugar), ele passa a seguir o próprio primeiro filho:
/// fica parado no lugar e, escondido pelo clique fora ou pelo Esc, não volta no layout que vem
/// antes do `on_close` (o `follow` põe no menu o `visible` do alvo, e o filho só aparece com o
/// menu aberto; IR-47).
fn abrir_em(ui: &mut Ui, c: &FrmChatComponents, menu: ComponentId, lugar: PointF) {
    // A dica de quem reagiu (7.3) não fica junto de um menu.
    reacoes::esconder_a_dica(ui, c);
    mencoes::esconder_o_cartao(ui, c);
    // Nem o detalhe do status (7.23).
    super::detalhe_do_status::fechar(ui, c);
    if let Err(erro) = Popover::popup(ui, menu, c.lstMensagens.id) {
        tracing::warn!("o menu da mensagem não abriu: {erro}");
        return;
    }
    if let Some(cb) = ui.control_mut(menu) {
        let (largura, altura) = (cb.width(), cb.height());
        cb.set_rect(lugar.x, lugar.y, largura, altura);
    }
    ui.update_layout();
    if let Some(&filho) = ui.children(menu).first() {
        ui.follow(menu, filho);
    }
    ui.invalidate();
}

/// O tamanho de `menu`.
fn tamanho(ui: &Ui, menu: ComponentId) -> (f32, f32) {
    ui.control(menu).map_or((0.0, 0.0), |cb| (cb.width(), cb.height()))
}

/// Mostra no menu completo só os itens de `alvo` e acerta a altura dele.
fn preparar_o_menu(ui: &mut Ui, c: &FrmChatComponents, alvo: &AlvoDoMenu) {
    let ItensDoMenu {
        reagir,
        responder,
        responder_no_privado,
        ocultar,
        encaminhar,
        copiar,
        pedir_confirmacao,
    } = alvo.itens;
    let (embaixo_dos_emojis, acima_do_ocultar) = alvo.itens.divisores();
    c.lytEmojisDoMenu.set_visible(ui, reagir);
    c.pnlDivisorEmojisDoMenu.set_visible(ui, embaixo_dos_emojis);
    c.btnResponderMensagem.set_visible(ui, responder);
    c.btnResponderNoPrivado.set_visible(ui, responder_no_privado);
    c.btnEncaminharMensagem.set_visible(ui, encaminhar);
    c.btnCopiarMensagem.set_visible(ui, copiar);
    c.btnPedirConfirmacao.set_visible(ui, pedir_confirmacao);
    // O "Pedir confirmação de leitura" não cabe na largura do form: o menu cresce com ele (W o
    // `whitespace-nowrap` do item, num menu `min-w-[140px]` sem largura fixa).
    let largura = if pedir_confirmacao {
        LARGURA_COM_O_PEDIR
    } else {
        LARGURA_DO_MENU
    };
    c.popAcoesMensagem.set_width(ui, largura);
    // "Selecionar" (7.27): na direta, na que ainda não está selecionada.
    let selecionar = selecao::pode_selecionar(ui, alvo.form, alvo.mensagem_id);
    c.btnSelecionarMensagem.set_visible(ui, selecionar);
    c.pnlDivisorOcultar.set_visible(ui, acima_do_ocultar);
    c.btnOcultarMensagem.set_visible(ui, ocultar);
    let pecas = [
        c.lytEmojisDoMenu.id,
        c.pnlDivisorEmojisDoMenu.id,
        c.btnResponderMensagem.id,
        c.btnResponderNoPrivado.id,
        c.btnEncaminharMensagem.id,
        c.btnCopiarMensagem.id,
        c.btnPedirConfirmacao.id,
        c.btnSelecionarMensagem.id,
        c.pnlDivisorOcultar.id,
        c.btnOcultarMensagem.id,
    ];
    let conteudo: f32 = pecas
        .into_iter()
        .filter_map(|id| ui.control(id))
        .filter(|cb| cb.visible())
        .map(|cb| cb.height() + cb.margins().vertical())
        .sum();
    let folga = ui
        .control(c.popAcoesMensagem.id)
        .map_or(0.0, |cb| cb.padding().vertical());
    c.popAcoesMensagem.set_height(ui, f64::from(conteudo + folga));
}

/// Marca os emojis em que eu já reagi (W `jaReagi`). O botão é `checkable` no form: sem isso o
/// tema não pinta o `checked`.
fn marcar(ui: &mut Ui, botoes: [Button; 7], alvo: &AlvoDoMenu) {
    for (botao, marcado) in botoes.into_iter().zip(alvo.ja_reagi) {
        botao.set_checked(ui, marcado);
    }
}

/// Os botões dos emojis rápidos do menu completo, na ordem de [`REACOES_RAPIDAS`].
fn emojis_do_menu(c: &FrmChatComponents) -> [Button; 7] {
    [
        c.btnEmojiMenu0,
        c.btnEmojiMenu1,
        c.btnEmojiMenu2,
        c.btnEmojiMenu3,
        c.btnEmojiMenu4,
        c.btnEmojiMenu5,
        c.btnEmojiMenu6,
    ]
}

/// Os botões dos emojis da barra das reações, na ordem de [`REACOES_RAPIDAS`].
fn emojis_da_barra(c: &FrmChatComponents) -> [Button; 7] {
    [
        c.btnReacaoRapida0,
        c.btnReacaoRapida1,
        c.btnReacaoRapida2,
        c.btnReacaoRapida3,
        c.btnReacaoRapida4,
        c.btnReacaoRapida5,
        c.btnReacaoRapida6,
    ]
}

/// Abre o menu completo da linha `indice`, junto de `botao` (o botão de ações dela, na janela), com
/// o que o "Copiar" dele leva em conta (`copia`). Fecha antes o que estiver aberto (um menu por
/// vez).
fn abrir_o_menu_junto_de(ui: &mut Ui, c: &FrmChatComponents, mut alvo: AlvoDoMenu, botao: RectF, copia: CopiaDoMenu) {
    fechar_os_menus(ui, c);
    alvo.foco = ui.focused(ui.root_of(c.form.id));
    alvo.apoio = botao;
    alvo.da_barra = false;
    preparar_o_menu(ui, c, &alvo);
    let menu = c.popAcoesMensagem.id;
    let lugar = lugar_do_menu(
        botao,
        tamanho(ui, menu),
        janela(ui, c.form.id),
        alvo.propria || alvo.postagem,
    );
    abrir_em(ui, c, menu, lugar);
    marcar(ui, emojis_do_menu(c), &alvo);
    let estado = ui.extension::<MenuDaMensagem>();
    estado.aberto = Some(alvo);
    estado.fechou = None;
    estado.copia = copia;
    agendar_o_botao(ui, c.form.id);
}

/// Abre o menu completo da linha `indice` do chat `form`, junto do botão de ações dela (o clique
/// direito, com o `alvo` dele, e o teclado). Depois do handler: o form fica livre. O texto
/// selecionado na linha vai junto (o "Copiar" copia só ele).
pub(crate) fn abrir_o_menu(ui: &mut Ui, form: ComponentId, indice: usize, alvo_da_copia: AlvoDaCopia) {
    ui.poster().post(move |ui| {
        let (Some(c), Some(alvo)) = (
            FrmChat::components_of(ui, form),
            ui.form_instance::<FrmChat>(form)
                .and_then(|frm| alvo_da_linha(frm, indice)),
        ) else {
            return;
        };
        let copia = CopiaDoMenu {
            alvo: alvo_da_copia,
            selecao: copiar::selecao_na_linha(ui, &c, indice),
        };
        if let Some(botao) = lugar_do_botao(ui, &c, indice, &alvo) {
            abrir_o_menu_junto_de(ui, &c, alvo, botao, copia);
        }
    });
}

/// Abre a barra das reações da linha `indice` do chat `form`, centrada em `ponto` (na janela).
pub(crate) fn abrir_a_barra(ui: &mut Ui, form: ComponentId, indice: usize, ponto: PointF) {
    ui.poster().post(move |ui| {
        let (Some(c), Some(mut alvo)) = (
            FrmChat::components_of(ui, form),
            ui.form_instance::<FrmChat>(form)
                .and_then(|frm| alvo_da_linha(frm, indice)),
        ) else {
            return;
        };
        if !alvo.itens.reagir {
            return;
        }
        fechar_os_menus(ui, &c);
        alvo.foco = ui.focused(ui.root_of(form));
        let barra = c.popReacoesRapidas.id;
        let (largura, altura) = tamanho(ui, barra);
        let lugar = lugar_da_barra(ponto, (largura, altura), janela(ui, form));
        abrir_em(ui, &c, barra, lugar);
        marcar(ui, emojis_da_barra(&c), &alvo);
        alvo.apoio = RectF::new(lugar.x, lugar.y, largura, altura);
        alvo.da_barra = true;
        let estado = ui.extension::<MenuDaMensagem>();
        estado.aberto = Some(alvo);
        estado.fechou = None;
        estado.copia = CopiaDoMenu::default();
    });
}

/// O clique no botão de ações `botao` (a cópia da linha): abre o menu dela junto dele; com o menu
/// dela aberto (ou que o clique fora acabou de fechar), fecha (W `toggleMenu`).
pub(crate) fn clicou_no_botao(ui: &mut Ui, frm: &FrmChat, botao: ComponentId) {
    let Some(c) = FrmChat::components_of(ui, frm.form.id) else {
        return;
    };
    let Some(alvo) = VirtualList::index_of(ui, c.lstMensagens.id, botao).and_then(|i| alvo_da_linha(frm, i)) else {
        return;
    };
    let agora = ui.time();
    let estado = ui.extension::<MenuDaMensagem>();
    let acabou_de_fechar = estado
        .fechou
        .take()
        .is_some_and(|(id, quando)| id == alvo.mensagem_id && agora - quando < JANELA_DO_ALTERNAR);
    let ja_aberto = estado
        .aberto
        .is_some_and(|a| a.mensagem_id == alvo.mensagem_id && !a.da_barra);
    if acabou_de_fechar {
        return;
    }
    if ja_aberto && Popover::is_open(ui, c.popAcoesMensagem.id) {
        fechar_sem_acao(ui, &c);
        return;
    }
    let Some(lugar) = ui.absolute_rect(botao) else {
        return;
    };
    // O clique fora do texto e das imagens: o "Copiar" leva a seleção (a de quando o mouse entrou
    // no botão: o clique já tirou o foco do texto), a primeira imagem ou os textos.
    let guardada = ui
        .extension::<MenuDaMensagem>()
        .selecao_no_botao
        .take()
        .filter(|(id, _)| *id == botao)
        .map(|(_, selecao)| selecao);
    let copia = CopiaDoMenu {
        alvo: AlvoDaCopia::Nada,
        selecao: guardada.or_else(|| {
            VirtualList::index_of(ui, c.lstMensagens.id, botao).and_then(|i| copiar::selecao_na_linha(ui, &c, i))
        }),
    };
    let form = frm.form.id;
    ui.poster().post(move |ui| {
        if let Some(c) = FrmChat::components_of(ui, form) {
            abrir_o_menu_junto_de(ui, &c, alvo, lugar, copia);
        }
    });
}

/// O mouse entrou em `peca` do chat `form` (o interceptor): no botão de ações de uma linha, guarda
/// o texto selecionado nela, que o clique no botão apagaria antes do `on_click` (o foco sai do
/// texto no aperto do botão).
pub(crate) fn entrou_no_botao(ui: &mut Ui, form: ComponentId, peca: ComponentId) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let lista = c.lstMensagens.id;
    let Some(indice) = VirtualList::index_of(ui, lista, peca) else {
        return;
    };
    if VirtualList::part(ui, lista, indice, c.btnAcoesMensagem.id) != Some(peca) {
        return;
    }
    let selecao = copiar::selecao_na_linha(ui, &c, indice);
    ui.extension::<MenuDaMensagem>().selecao_no_botao = selecao.map(|s| (peca, s));
}

/// `peca` é a lista de mensagens do chat `form` ou uma peça de uma linha dela (o
/// `EventInterceptor` vê o app inteiro: IR-72).
pub(crate) fn na_lista(ui: &Ui, form: ComponentId, peca: ComponentId) -> bool {
    FrmChat::components_of(ui, form).is_some_and(|c| {
        let lista = c.lstMensagens.id;
        peca == lista || VirtualList::index_of(ui, lista, peca).is_some()
    })
}

/// O botão do mouse que soltou sobre `peca` (o `on_pointer_up` que o `EventInterceptor` viu): o
/// direito sobre a bolha de uma mensagem abre o menu dela; com o Ctrl, a barra das reações.
pub(crate) fn soltou_o_botao(ui: &mut Ui, frm: &FrmChat, peca: ComponentId, evento: &PointerEvent) {
    if evento.button != PointerButton::Secondary {
        return;
    }
    let form = frm.form.id;
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let Some(indice) = VirtualList::index_of(ui, c.lstMensagens.id, peca) else {
        return;
    };
    // Com o texto selecionado, o menu é o do texto (o "Copiar" do `Markdown`, da seleção).
    if ui
        .get::<aylis::prelude::Markdown>(peca)
        .is_some_and(|texto| !texto.selected_text().is_empty())
    {
        return;
    }
    let Some(origem) = ui.absolute_rect(peca) else {
        return;
    };
    let ponto = PointF::new(origem.x + evento.position.x, origem.y + evento.position.y);
    // Só na bolha (W `@contextmenu` nela): o dia, o nome e o espaço ao lado não abrem.
    let na_bolha = bolha_da_linha(ui, &c, indice)
        .and_then(|bolha| ui.absolute_rect(bolha))
        .is_some_and(|r| r.contains(ponto));
    let (indice, repassado) = if na_bolha && alvo_da_linha(frm, indice).is_some() {
        (indice, false)
    } else {
        // Na linha selecionada (7.27, W `repassarCliqueDireito`): fora da bolha, ou na bolha sem
        // menu, abre o menu da selecionada com menu mais perto, como se o clique fosse nela.
        let selecionadas = selecao::selecionadas(ui, form);
        let permissoes = permissoes_do_chat(frm);
        let eu = frm.data.eu;
        let Some(outra) = selecao::linha_com_menu_mais_perto(&frm.data.mensagens, indice, &selecionadas, |m| {
            itens_do_menu(m, eu, permissoes).is_some()
        }) else {
            return;
        };
        (outra, true)
    };
    if evento.modifiers.ctrl {
        abrir_a_barra(ui, form, indice, ponto);
    } else {
        // O "Copiar" do menu repassado não olha o ponto do clique (ele é de outra linha).
        let alvo = if repassado {
            AlvoDaCopia::Nada
        } else {
            copiar::alvo_da_peca(ui, &c, indice, peca)
        };
        abrir_o_menu(ui, form, indice, alvo);
    }
}

/// A tecla em `peca` (o texto ou a imagem de uma linha): o Shift+F10 abre o menu da mensagem
/// dela (a tecla de menu não chega: IR-36), com o "Copiar" do texto ou da imagem do foco. Devolve
/// se tratou.
pub(crate) fn tecla_do_menu(ui: &mut Ui, form: ComponentId, peca: ComponentId, tecla: &KeyEvent) -> bool {
    let menu = tecla.key == Key::F(10) && tecla.modifiers.shift && !tecla.modifiers.ctrl && !tecla.modifiers.alt;
    if !menu {
        return false;
    }
    let Some(c) = FrmChat::components_of(ui, form) else {
        return false;
    };
    let Some(indice) = VirtualList::index_of(ui, c.lstMensagens.id, peca) else {
        return false;
    };
    ui.reply("handled", true);
    let alvo = copiar::alvo_da_peca(ui, &c, indice, peca);
    abrir_o_menu(ui, form, indice, alvo);
    true
}

/// O Shift+F10 em `peca` (uma cópia da linha) abre o menu da mensagem dela (troca a cada
/// preenchimento, com o resto dos handlers da linha).
pub(crate) fn ligar_o_teclado(ui: &mut Ui, form: ComponentId, peca: ComponentId) {
    ui.on(peca, "on_key_down", move |ui, _, args| {
        if let EventArgs::Key(tecla) = args {
            tecla_do_menu(ui, form, peca, tecla);
        }
    });
}

/// A linha `indice` foi preenchida (o `on_bind`): o botão de ações dela sai, e volta depois, na
/// linha sob o mouse (a linha pode ter passado a outra mensagem).
pub(crate) fn preencher(ui: &mut Ui, c: &FrmChatComponents, indice: usize) {
    if let Some(botao) = VirtualList::part(ui, c.lstMensagens.id, indice, c.btnAcoesMensagem.id) {
        Button { id: botao }.set_visible(ui, false);
    }
    agendar_o_botao(ui, c.form.id);
}

/// O mouse entrou ou saiu de uma peça do chat `form`: o botão de ações vai para a linha sob ele,
/// depois do evento (uma vez por volta da tela).
pub(crate) fn agendar_o_botao(ui: &mut Ui, form: ComponentId) {
    let estado = ui.extension::<MenuDaMensagem>();
    if std::mem::replace(&mut estado.botao_agendado, true) {
        return;
    }
    ui.poster().post(move |ui| {
        ui.extension::<MenuDaMensagem>().botao_agendado = false;
        if ui.contains(form) {
            acertar_o_botao(ui, form);
        }
    });
}

/// Põe o botão de ações na linha sob o mouse e na do menu aberto, ao lado da bolha, e o tira das
/// outras linhas à vista.
fn acertar_o_botao(ui: &mut Ui, form: ComponentId) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let lista = c.lstMensagens.id;
    let sob_o_mouse = ui
        .hovered(ui.root_of(form))
        .and_then(|h| VirtualList::index_of(ui, lista, h));
    let do_menu = aberto(ui, form).map(|alvo| alvo.mensagem_id);
    let Some(linhas) = ui.form_instance::<FrmChat>(form).map(|frm| {
        VirtualList::visible(ui, lista)
            .into_iter()
            .map(|i| (i, alvo_da_linha(frm, i)))
            .collect::<Vec<_>>()
    }) else {
        return;
    };
    for (indice, alvo) in linhas {
        let Some(botao) = VirtualList::part(ui, lista, indice, c.btnAcoesMensagem.id).map(|id| Button { id }) else {
            continue;
        };
        let lugar = alvo
            .filter(|a| sob_o_mouse == Some(indice) || do_menu == Some(a.mensagem_id))
            .and_then(|a| lugar_do_botao(ui, &c, indice, &a));
        let linha = VirtualList::item(ui, lista, indice).and_then(|l| ui.absolute_rect(l));
        match (lugar, linha) {
            (Some(lugar), Some(linha)) => {
                botao.set_left(ui, f64::from(lugar.x - linha.x));
                botao.set_top(ui, f64::from(lugar.y - linha.y));
                botao.set_visible(ui, true);
            }
            _ => botao.set_visible(ui, false),
        }
    }
}

/// O menu de `menu` fechado volta para dentro do form, escondido: na raiz da janela, ele continua
/// preso à lista, e o próximo layout o mostraria de novo (IR-47).
fn guardar(ui: &mut Ui, c: &FrmChatComponents, menu: ComponentId) {
    if ui.parent(menu) != Some(c.form.id)
        && let Err(erro) = ui.set_parent(menu, Some(c.form.id))
    {
        tracing::warn!("o menu da mensagem não voltou ao chat: {erro}");
    }
    if let Some(cb) = ui.control_mut(menu) {
        cb.set_visible(false);
    }
}

/// Fecha os menus da mensagem do chat `c` (o que estiver aberto). Sem o `Popover::close`: o
/// `on_close` dele ficaria na fila e rodaria no meio do próximo `popup` (o `set_parent` anda a
/// fila), e o [`fechou`] guardaria o menu que está abrindo. Quem fecha por aqui termina o menu.
pub(crate) fn fechar_os_menus(ui: &mut Ui, c: &FrmChatComponents) {
    for menu in menus(c) {
        guardar(ui, c, menu);
    }
}

/// Fecha tudo o que é da mensagem no chat `c`, sem ação nem foco: os menus, a lista do "+N" e a
/// dica de quem reagiu. É o chat que fecha (o fim da sessão, outra conversa) e a janela que vai para
/// a bandeja ou minimiza: aberto na raiz da janela (IR-73), o menu não sai com o form.
pub(crate) fn fechar_tudo(ui: &mut Ui, c: &FrmChatComponents) {
    fechar_os_menus(ui, c);
    reacoes::esconder_a_dica(ui, c);
    mencoes::esconder_o_cartao(ui, c);
    // O detalhe do status (7.23) também abre na raiz da janela.
    super::detalhe_do_status::fechar(ui, c);
    let estado = ui.extension::<MenuDaMensagem>();
    if estado.aberto.as_ref().is_some_and(|alvo| alvo.form == c.form.id) {
        estado.aberto = None;
        estado.extras.clear();
    }
}

/// Fecha sem ação (o botão de ações que alterna, a roda): o foco volta para onde estava.
pub(crate) fn fechar_sem_acao(ui: &mut Ui, c: &FrmChatComponents) {
    fechar_os_menus(ui, c);
    fechou(ui, c.form.id);
}

/// Um menu fechou sozinho (o `on_close`: o clique fora, o Esc). Ele volta ao form; sem nenhum
/// aberto, o menu acabou: sem ação, o foco volta para onde estava.
pub(crate) fn fechou(ui: &mut Ui, form: ComponentId) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    for menu in menus(&c) {
        if !Popover::is_open(ui, menu) {
            guardar(ui, &c, menu);
        }
    }
    if algum_aberto(ui, &c) {
        return;
    }
    let agora = ui.time();
    let estado = ui.extension::<MenuDaMensagem>();
    let Some(alvo) = estado.aberto.take().filter(|a| a.form == c.form.id) else {
        return;
    };
    estado.fechou = Some((alvo.mensagem_id, agora));
    if let Some(foco) = alvo
        .foco
        .filter(|&f| ui.contains(f) && ui.control(f).is_some_and(|cb| cb.visible()))
    {
        ui.set_focus(foco);
    }
    agendar_o_botao(ui, c.form.id);
}

/// "Mais emojis" (do menu ou da barra): a lista abre no lugar dele (W `abrirPicker` e
/// `abrirPickerDasReacoes`), com o mesmo alvo.
pub(crate) fn abrir_mais_emojis(ui: &mut Ui, form: ComponentId) {
    let (Some(c), Some(alvo)) = (FrmChat::components_of(ui, form), aberto(ui, form)) else {
        return;
    };
    let c = &c;
    let lista = c.popMaisEmojis.id;
    let tamanho_da_lista = tamanho(ui, lista);
    let janela = janela(ui, c.form.id);
    let lugar = if alvo.da_barra {
        lugar_da_lista_perto_da_barra(alvo.apoio, tamanho_da_lista, janela)
    } else {
        lugar_do_menu(alvo.apoio, tamanho_da_lista, janela, alvo.propria || alvo.postagem)
    };
    // O menu sai e a lista abre no lugar dele, com o mesmo alvo (sem o `on_close`: veja
    // [`fechar_os_menus`]).
    for menu in [c.popAcoesMensagem.id, c.popReacoesRapidas.id] {
        guardar(ui, c, menu);
    }
    // A lista abre com os "Recentes" da conta (7.28).
    seletor_de_emojis::preparar(ui, c.pkrReacao);
    abrir_em(ui, c, lista, lugar);
    ui.set_focus(c.pkrReacao.id);
}

/// O clique no "+N" `botao` das reações da mensagem `mensagem_id` (a cópia da linha; 7.3, W o
/// `group/extras`): abre a lista com o resto das reações; com ela aberta (ou que o clique fora
/// acabou de fechar), fecha. O web a abre com o mouse em cima; aqui, ela tem botões e fica até o
/// clique fora, como os outros menus.
pub(crate) fn abrir_mais_reacoes(ui: &mut Ui, form: ComponentId, mensagem_id: i64, botao: ComponentId) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let agora = ui.time();
    let estado = ui.extension::<MenuDaMensagem>();
    let acabou_de_fechar = estado
        .fechou
        .take()
        .is_some_and(|(id, quando)| id == mensagem_id && agora - quando < JANELA_DO_ALTERNAR);
    if acabou_de_fechar {
        return;
    }
    if Popover::is_open(ui, c.popMaisReacoes.id) && aberto(ui, form).is_some_and(|a| a.mensagem_id == mensagem_id) {
        fechar_sem_acao(ui, &c);
        return;
    }
    let Some(lugar) = ui.absolute_rect(botao) else {
        return;
    };
    let lista = c.lstMensagens.id;
    let Some((alvo, extras)) = ui.form_instance::<FrmChat>(form).and_then(|frm| {
        let mensagem = frm.data.mensagens.get(VirtualList::index_of(ui, lista, botao)?)?;
        // Sem as permissões, a lista abre só para ver: o clique não reage ([`escolher`]).
        let itens = itens_do_menu(mensagem, frm.data.eu, permissoes_do_chat(frm)).unwrap_or_default();
        let extras = dividir_reacoes(&mensagem.reacoes).1.to_vec();
        (mensagem.id == mensagem_id && abre_o_menu(mensagem) && !extras.is_empty())
            .then(|| (alvo_da_mensagem(frm, mensagem, itens), extras))
    }) else {
        return;
    };
    ui.poster().post(move |ui| {
        if let Some(c) = FrmChat::components_of(ui, form) {
            abrir_a_lista_das_reacoes(ui, &c, alvo, extras, lugar);
        }
    });
}

/// Abre a lista do "+N" com `extras`, saindo do botão `botao` (na janela). Fecha antes o que
/// estiver aberto.
fn abrir_a_lista_das_reacoes(
    ui: &mut Ui,
    c: &FrmChatComponents,
    mut alvo: AlvoDoMenu,
    extras: Vec<Reacao>,
    botao: RectF,
) {
    fechar_os_menus(ui, c);
    alvo.foco = ui.focused(ui.root_of(c.form.id));
    alvo.apoio = botao;
    alvo.da_barra = false;
    let menu = c.popMaisReacoes.id;
    let folga = ui.control(menu).map_or(0.0, |cb| cb.padding().vertical());
    let linhas = extras.len().min(LINHAS_DO_MAIS);
    c.popMaisReacoes
        .set_height(ui, f64::from(linhas as f32 * LINHA_DO_MAIS + folga));
    c.lstMaisReacoes
        .set_item_count(ui, i64::try_from(extras.len()).unwrap_or(i64::MAX));
    ui.extension::<MenuDaMensagem>().extras = extras;
    let lugar = lugar_do_mais(
        botao,
        tamanho(ui, menu),
        janela(ui, c.form.id),
        alvo.propria || alvo.postagem,
    );
    abrir_em(ui, c, menu, lugar);
    VirtualList::refresh(ui, c.lstMaisReacoes.id);
    let estado = ui.extension::<MenuDaMensagem>();
    estado.aberto = Some(alvo);
    estado.fechou = None;
    estado.copia = CopiaDoMenu::default();
}

/// Preenche a linha `indice` da lista do "+N" (o `on_bind` dela, ligado em [`ligar`]): o emoji, a
/// quantidade e os nomes de quem reagiu (W `max-w-[12rem] truncate`), destacada se eu reagi.
fn preencher_mais_reacao(ui: &mut Ui, form: ComponentId, indice: usize) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let Some(reacao) = ui
        .extension_ref::<MenuDaMensagem>()
        .and_then(|m| m.extras.get(indice).cloned())
    else {
        return;
    };
    let lista = c.lstMaisReacoes.id;
    let (Some(botao), Some(nomes)) = (
        VirtualList::part(ui, lista, indice, c.btnMaisReacao.id),
        VirtualList::part(ui, lista, indice, c.lblNomesMaisReacao.id),
    ) else {
        return;
    };
    let botao = Button { id: botao };
    let quem = reacoes::nomes_de_quem_reagiu(&reacao);
    botao.set_text(ui, reacoes::texto_do_chip(&reacao));
    botao.set_style(
        ui,
        if reacao.reagiu {
            ButtonStyle::ItemReacaoReagiu
        } else {
            ButtonStyle::ItemReacao
        },
    );
    botao.set_hint(ui, quem.clone());
    Label { id: nomes }.set_text(ui, quem);
    let emoji = reacao.emoji;
    ui.on(botao.id, "on_click", move |ui, _, _| {
        escolher(ui, form, AcaoDoMenu::Reagir(emoji.clone()));
    });
}

/// A ação escolhida no menu aberto do chat `c`: o menu fecha (sem devolver o foco: a ação decide
/// onde ele fica) e a ação vai para a mensagem dele.
pub(crate) fn escolher(ui: &mut Ui, form: ComponentId, acao: AcaoDoMenu) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let estado = ui.extension::<MenuDaMensagem>();
    let alvo = estado.aberto.take();
    let copia = std::mem::take(&mut estado.copia);
    fechar_os_menus(ui, &c);
    let Some(alvo) = alvo.filter(|a| a.form == c.form.id) else {
        return;
    };
    let id = alvo.mensagem_id;
    match acao {
        AcaoDoMenu::Reagir(emoji) => ligacao::com_o_vm(ui, form, move |vm| vm.reagir(id, emoji)),
        // A faixa da citação aparece acima do campo, e o foco vai para ele (W `focarCampo`, no
        // `watch` da `mensagemRespondendo`).
        AcaoDoMenu::Responder => {
            ligacao::com_o_vm(ui, form, move |vm| vm.responder(id));
            ui.set_focus(c.memMensagem.id);
        }
        // A direta com quem mandou é achada (ou criada) fora da tela, e o chat passa para ela
        // com a mensagem pendente ([`privado`]).
        AcaoDoMenu::ResponderNoPrivado => privado::escolhido(ui, form, id),
        // Só depois da confirmação do web; com qualquer resposta, o foco volta para onde estava
        // antes do menu (o diálogo é outra janela).
        AcaoDoMenu::Ocultar => {
            let agendada = agendada_futura(alvo.visivel_em, OffsetDateTime::now_utc());
            let foco = alvo.foco;
            let aberto = dialogos::confirmar(ui, confirmacao_do_ocultar(agendada), move |ui, sim| {
                if sim {
                    ligacao::com_o_vm(ui, form, move |vm| vm.ocultar(id));
                }
                if let Some(foco) = foco.filter(|&f| ui.contains(f) && ui.control(f).is_some_and(|cb| cb.visible())) {
                    ui.set_focus(foco);
                }
            });
            if let Err(erro) = aberto {
                tracing::warn!("a confirmação do ocultar não abriu: {erro}");
            }
        }
        // A janela "Encaminhar mensagem" por cima; fechada sem escolher, o foco volta para onde
        // estava antes do menu.
        AcaoDoMenu::Encaminhar => {
            let mensagem = ui
                .form_instance::<FrmChat>(form)
                .and_then(|frm| frm.data.mensagens.iter().find(|m| m.id == id).cloned());
            let (Some(mensagem), Some(nucleo)) = (mensagem, crate::telas::nucleo(ui)) else {
                return;
            };
            if let Err(erro) = encaminhar::abrir(ui, form, &nucleo, &mensagem, alvo.foco) {
                tracing::warn!("a janela de encaminhar não abriu: {erro}");
            }
        }
        // A mensagem entra na seleção, e a barra "N selecionadas" aparece (7.27); o foco volta
        // para onde estava antes do menu.
        AcaoDoMenu::Selecionar => {
            selecao::selecionar(ui, form, id);
            if let Some(foco) = alvo
                .foco
                .filter(|&f| ui.contains(f) && ui.control(f).is_some_and(|cb| cb.visible()))
            {
                ui.set_focus(foco);
            }
        }
        // O que vai depende de onde foi o clique ([`copiar::o_que_copiar`]); o foco volta para
        // onde estava antes do menu (no texto, a seleção some com o foco que o menu tirou).
        AcaoDoMenu::Copiar => {
            let o_que = ui
                .form_instance::<FrmChat>(form)
                .and_then(|frm| frm.data.mensagens.iter().find(|m| m.id == id))
                .and_then(|mensagem| copiar::o_que_copiar(mensagem, &copia));
            if let Some(o_que) = o_que {
                copiar::copiar(ui, o_que);
            }
            if let Some(foco) = alvo
                .foco
                .filter(|&f| ui.contains(f) && ui.control(f).is_some_and(|cb| cb.visible()))
            {
                ui.set_focus(foco);
            }
        }
        // Na direta, a outra pessoa; no grupo, o "Quem precisa confirmar" antes (7.26), com todos
        // marcados (sem os bots). O chip aparece com a mensagem relida.
        AcaoDoMenu::PedirConfirmacao => {
            super::confirmacao::pedir_depois_do_envio(ui, form, id);
            if let Some(foco) = alvo
                .foco
                .filter(|&f| ui.contains(f) && ui.control(f).is_some_and(|cb| cb.visible()))
            {
                ui.set_focus(foco);
            }
        }
    }
}

/// A agendada que ainda não saiu em `agora`, pelo `visivel_em` dela (K `agendadaFutura`; W
/// `excluirMensagem`): ocultá-la cancela o envio, e o servidor a apaga de vez. Na hora exata, já
/// saiu.
pub fn agendada_futura(visivel_em: Option<OffsetDateTime>, agora: OffsetDateTime) -> bool {
    visivel_em.is_some_and(|visivel| visivel > agora)
}

/// A confirmação do "Ocultar" (7.5; os textos exatos do W `MessageList.excluirMensagem`; K
/// `ConfirmarOcultar`). A agendada que ainda não saiu vira "Cancelar mensagem agendada", com o
/// "Cancelar envio" e o "Voltar". As duas são de perigo, como no web: o botão de confirmar vermelho
/// e o foco no de cancelar, para um Enter sem pensar não ocultar.
pub fn confirmacao_do_ocultar(agendada: bool) -> Confirmacao {
    if agendada {
        Confirmacao::new(
            aylis::tr("Cancelar mensagem agendada"),
            aylis::tr("Ela não será enviada."),
        )
        .confirmar_com(aylis::tr("Cancelar envio"))
        .cancelar_com(aylis::tr("Voltar"))
        .perigosa()
    } else {
        Confirmacao::new(
            aylis::tr("Ocultar mensagem"),
            aylis::tr("Ela continua na conversa, marcada como oculta."),
        )
        .confirmar_com(aylis::tr("Ocultar"))
        .perigosa()
    }
}

#[cfg(test)]
mod testes {
    use conversa_modelo::mensagem::{Conteudo, Postagem, Reacao, StatusTranscricao, TipoConteudo};
    use time::macros::datetime;

    use super::*;

    const EU: i64 = 7;
    const BRUNO: i64 = 8;

    fn texto(id: i64, remetente_id: i64) -> Mensagem {
        Mensagem {
            id,
            remetente_id,
            remetente: "Bruno".into(),
            conversa_id: 42,
            inserida: datetime!(2026-11-15 10:00 UTC),
            visivel_em: None,
            excluida_em: None,
            referencia: None,
            recebida: true,
            visualizada: true,
            reproduzida: false,
            conteudos: vec![Conteudo {
                id: None,
                ordem: 1,
                tipo: TipoConteudo::Texto,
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

    fn todas() -> PermissoesDasAcoes {
        PermissoesDasAcoes::default()
    }

    #[test]
    fn a_minha_tem_reacoes_responder_encaminhar_copiar_e_ocultar() {
        let itens = itens_do_menu(&texto(10, EU), EU, todas());
        assert_eq!(
            itens,
            Some(ItensDoMenu {
                reagir: true,
                responder: true,
                responder_no_privado: false,
                ocultar: true,
                encaminhar: true,
                copiar: true,
                // De 2026-11-15: o prazo de pedir a confirmação (24 h) já passou.
                pedir_confirmacao: false,
            })
        );
    }

    #[test]
    fn o_copiar_fica_na_mensagem_com_texto_ou_imagem_sem_permissao() {
        let mut arquivo = texto(10, BRUNO);
        arquivo.conteudos[0].tipo = TipoConteudo::Arquivo;
        arquivo.conteudos[0].conteudo = "a".repeat(64);
        assert!(
            !itens_do_menu(&arquivo, EU, todas()).expect("o menu").copiar,
            "o arquivo"
        );
        let mut imagem = arquivo.clone();
        imagem.conteudos[0].tipo = TipoConteudo::Imagem;
        assert!(itens_do_menu(&imagem, EU, todas()).expect("o menu").copiar, "a imagem");
        // O "Copiar" não tem permissão (como no web): sozinho, ainda segura o menu.
        let nada = PermissoesDasAcoes {
            reagir: false,
            responder: false,
            ocultar: false,
            encaminhar: false,
            pedir_confirmacao: false,
        };
        assert_eq!(
            itens_do_menu(&texto(10, BRUNO), EU, nada),
            Some(ItensDoMenu {
                copiar: true,
                ..ItensDoMenu::default()
            })
        );
        assert_eq!(itens_do_menu(&arquivo, EU, nada), None);
    }

    #[test]
    fn a_de_outra_pessoa_nao_tem_ocultar() {
        let itens = itens_do_menu(&texto(10, BRUNO), EU, todas()).expect("o menu");
        assert!(itens.reagir && itens.responder && itens.encaminhar);
        assert!(!itens.ocultar);
    }

    #[test]
    fn o_responder_no_privado_fica_so_no_grupo_na_de_outra_pessoa_com_responder_e_encaminhar() {
        let do_bruno = texto(10, BRUNO);
        let no_grupo = itens_na_conversa(&do_bruno, EU, true, todas()).expect("o menu");
        assert!(no_grupo.responder_no_privado, "no grupo, na do Bruno");
        assert!(
            !itens_na_conversa(&do_bruno, EU, false, todas())
                .expect("o menu")
                .responder_no_privado,
            "na direta, não"
        );
        assert!(
            !itens_na_conversa(&texto(10, EU), EU, true, todas())
                .expect("o menu")
                .responder_no_privado,
            "na minha, não"
        );
        // Sem uma das duas permissões, o item sai (W `pode(Responder) && pode(Encaminhar)`).
        for permissoes in [
            PermissoesDasAcoes {
                responder: false,
                ..todas()
            },
            PermissoesDasAcoes {
                encaminhar: false,
                ..todas()
            },
        ] {
            assert!(!responde_no_privado(&do_bruno, EU, true, permissoes), "{permissoes:?}");
        }
        // Sem o id do servidor e na oculta não há menu.
        assert!(!responde_no_privado(&texto(-3, BRUNO), EU, true, todas()));
        // O `itens_do_menu` sozinho não sabe da conversa: nunca o põe.
        assert!(
            !itens_do_menu(&do_bruno, EU, todas())
                .expect("o menu")
                .responder_no_privado
        );
    }

    #[test]
    fn a_votacao_nao_se_encaminha_e_sem_a_permissao_o_encaminhar_sai() {
        let mut votacao = texto(10, BRUNO);
        votacao.conteudos[0].tipo = TipoConteudo::Enquete;
        let itens = itens_do_menu(&votacao, EU, todas()).expect("o menu");
        assert!(itens.responder && !itens.encaminhar, "a votação (FC-518)");

        let sem_encaminhar = PermissoesDasAcoes {
            encaminhar: false,
            ..todas()
        };
        let itens = itens_do_menu(&texto(10, BRUNO), EU, sem_encaminhar).expect("o menu");
        assert!(itens.responder && !itens.encaminhar);

        // Só o "Encaminhar" ainda segura o menu.
        let so_encaminhar = PermissoesDasAcoes {
            reagir: false,
            responder: false,
            ocultar: false,
            encaminhar: true,
            pedir_confirmacao: false,
        };
        let itens = itens_do_menu(&texto(10, BRUNO), EU, so_encaminhar).expect("o menu");
        assert!(itens.encaminhar && !itens.reagir && !itens.responder);
        assert_eq!(itens_do_menu(&votacao, EU, so_encaminhar), None);
    }

    #[test]
    fn sem_menu_na_chamada_na_oculta_e_na_sem_id_do_servidor() {
        let mut chamada = texto(10, BRUNO);
        chamada.conteudos[0].tipo = TipoConteudo::Chamada;
        chamada.conteudos[0].conteudo = r#"{"chamada_id":5,"tipo":1,"status":4}"#.into();
        assert_eq!(classificar_mensagem(&chamada), TipoExibicao::Chamada);
        assert_eq!(itens_do_menu(&chamada, EU, todas()), None);

        let mut oculta = texto(11, EU);
        oculta.excluida_em = Some(datetime!(2026-11-15 10:05 UTC));
        assert_eq!(itens_do_menu(&oculta, EU, todas()), None);

        // A que ainda está na fila (o id local é negativo) e a sem id.
        assert_eq!(itens_do_menu(&texto(-3, EU), EU, todas()), None);
        assert_eq!(itens_do_menu(&texto(0, EU), EU, todas()), None);
    }

    #[test]
    fn a_postagem_e_a_imagem_tem_menu() {
        let mut postagem = texto(12, BRUNO);
        postagem.postagem = Some(Postagem {
            titulo: Some("Aviso".into()),
            respostas: 0,
            nao_lidas: 0,
            ultimas: Vec::new(),
        });
        assert_eq!(classificar_mensagem(&postagem), TipoExibicao::Postagem);
        assert!(itens_do_menu(&postagem, EU, todas()).is_some());

        let mut imagem = texto(13, BRUNO);
        imagem.conteudos[0].tipo = TipoConteudo::Imagem;
        imagem.conteudos[0].conteudo = "a".repeat(64);
        assert!(itens_do_menu(&imagem, EU, todas()).is_some());
    }

    #[test]
    fn as_permissoes_tiram_os_itens_e_sem_nenhum_nao_ha_menu() {
        let sem_reagir = PermissoesDasAcoes {
            reagir: false,
            ..todas()
        };
        let itens = itens_do_menu(&texto(10, EU), EU, sem_reagir).expect("o menu");
        assert!(!itens.reagir && itens.responder && itens.ocultar);

        let sem_ocultar = PermissoesDasAcoes {
            ocultar: false,
            ..todas()
        };
        assert!(!itens_do_menu(&texto(10, EU), EU, sem_ocultar).expect("o menu").ocultar);

        // Sem nenhuma, na mensagem sem texto nem imagem (sem o "Copiar"), não há menu.
        let mut arquivo = texto(10, EU);
        arquivo.conteudos[0].tipo = TipoConteudo::Arquivo;
        arquivo.conteudos[0].conteudo = "a".repeat(64);
        let nada = PermissoesDasAcoes {
            reagir: false,
            responder: false,
            ocultar: false,
            encaminhar: false,
            pedir_confirmacao: false,
        };
        assert_eq!(itens_do_menu(&arquivo, EU, nada), None);
        // Na de outra pessoa, sem reagir, responder nem encaminhar, o "Ocultar" (que não vale) não
        // segura o menu.
        let so_ocultar = PermissoesDasAcoes {
            reagir: false,
            responder: false,
            ocultar: true,
            encaminhar: false,
            pedir_confirmacao: false,
        };
        arquivo.remetente_id = BRUNO;
        assert_eq!(itens_do_menu(&arquivo, EU, so_ocultar), None);
    }

    #[test]
    fn os_divisores_separam_os_grupos_e_o_ocultar_sozinho_fica_sem() {
        let itens = |reagir, responder, ocultar| ItensDoMenu {
            reagir,
            responder,
            ocultar,
            ..ItensDoMenu::default()
        };
        assert_eq!(itens(true, true, true).divisores(), (true, true));
        assert_eq!(itens(true, true, false).divisores(), (true, false));
        assert_eq!(itens(true, false, true).divisores(), (true, true));
        assert_eq!(itens(false, true, true).divisores(), (false, true));
        assert_eq!(itens(true, false, false).divisores(), (false, false));
        assert_eq!(
            itens(false, false, true).divisores(),
            (false, false),
            "o Ocultar sozinho"
        );
        // O "Encaminhar" conta como o "Responder": entre os emojis e o "Ocultar".
        let so_encaminhar = |reagir, ocultar| ItensDoMenu {
            reagir,
            ocultar,
            encaminhar: true,
            ..ItensDoMenu::default()
        };
        assert_eq!(so_encaminhar(true, false).divisores(), (true, false));
        assert_eq!(so_encaminhar(false, true).divisores(), (false, true));
        assert_eq!(so_encaminhar(true, true).divisores(), (true, true));
        // O "Copiar" também.
        let so_copiar = |reagir, ocultar| ItensDoMenu {
            reagir,
            ocultar,
            copiar: true,
            ..ItensDoMenu::default()
        };
        assert_eq!(so_copiar(true, false).divisores(), (true, false));
        assert_eq!(so_copiar(false, true).divisores(), (false, true));
        // E o "Pedir confirmação de leitura" (7.26), que também segura o menu sozinho.
        let so_pedir = |reagir, ocultar| ItensDoMenu {
            reagir,
            ocultar,
            pedir_confirmacao: true,
            ..ItensDoMenu::default()
        };
        assert_eq!(so_pedir(true, false).divisores(), (true, false));
        assert_eq!(so_pedir(false, true).divisores(), (false, true));
        assert!(so_pedir(false, false).algum());
    }

    #[test]
    fn pedir_confirmacao_so_na_minha_dentro_das_24_h_e_com_a_permissao() {
        // A `texto` é de 2026-11-15 10:00.
        let logo_depois = datetime!(2026-11-15 11:00 UTC);
        let itens = |mensagem: &Mensagem, permissoes| {
            itens_do_menu_em(mensagem, EU, permissoes, logo_depois).map(|i| i.pedir_confirmacao)
        };
        assert_eq!(itens(&texto(10, EU), todas()), Some(true));
        assert_eq!(itens(&texto(10, BRUNO), todas()), Some(false), "de outra pessoa");
        let sem_permissao = PermissoesDasAcoes {
            pedir_confirmacao: false,
            ..todas()
        };
        assert_eq!(itens(&texto(10, EU), sem_permissao), Some(false), "sem a permissão");
        let mut ja_pede = texto(10, EU);
        ja_pede.confirmacao = Some(conversa_modelo::mensagem::ConfirmacaoLeitura {
            total: 1,
            confirmou: false,
            pode_confirmar: false,
            destinatarios: Vec::new(),
            usuarios: Vec::new(),
        });
        assert_eq!(itens(&ja_pede, todas()), Some(false), "já pede");
        assert_eq!(
            itens_do_menu_em(&texto(10, EU), EU, todas(), datetime!(2026-11-16 10:00 UTC)).map(|i| i.pedir_confirmacao),
            Some(false),
            "24 h depois"
        );
    }

    #[test]
    fn os_emojis_em_que_eu_reagi_ficam_marcados() {
        let mut m = texto(10, BRUNO);
        m.reacoes = vec![
            Reacao {
                emoji: "😂".into(),
                quantidade: 2,
                reagiu: true,
                usuarios: Vec::new(),
            },
            Reacao {
                emoji: "👍".into(),
                quantidade: 1,
                reagiu: false,
                usuarios: Vec::new(),
            },
        ];
        assert_eq!(ja_reagi(&m), [false, false, true, false, false, false, false]);
    }

    const JANELA: RectF = RectF {
        x: 0.0,
        y: 0.0,
        width: 800.0,
        height: 600.0,
    };

    #[test]
    fn o_menu_abre_embaixo_do_botao_e_em_cima_quando_nao_cabe() {
        let botao = RectF::new(300.0, 100.0, 24.0, 24.0);
        // Na de outra pessoa, pela esquerda do botão.
        assert_eq!(
            lugar_do_menu(botao, (168.0, 150.0), JANELA, false),
            PointF::new(300.0, 128.0)
        );
        // Na minha, pela direita.
        assert_eq!(
            lugar_do_menu(botao, (168.0, 150.0), JANELA, true),
            PointF::new(156.0, 128.0)
        );
        // Embaixo não cabe: em cima.
        let baixo = RectF::new(300.0, 500.0, 24.0, 24.0);
        assert_eq!(
            lugar_do_menu(baixo, (168.0, 150.0), JANELA, false),
            PointF::new(300.0, 346.0)
        );
        // Nem em cima: no meio da altura.
        let alto = lugar_do_menu(RectF::new(300.0, 300.0, 24.0, 24.0), (168.0, 500.0), JANELA, false);
        assert_eq!(alto, PointF::new(300.0, 50.0));
        // Sem sair pela direita nem pela esquerda.
        let direita = lugar_do_menu(RectF::new(760.0, 100.0, 24.0, 24.0), (168.0, 150.0), JANELA, false);
        assert_eq!(direita.x, 800.0 - 168.0 - MARGEM);
        let esquerda = lugar_do_menu(RectF::new(20.0, 100.0, 24.0, 24.0), (168.0, 150.0), JANELA, true);
        assert_eq!(esquerda.x, MARGEM);
    }

    #[test]
    fn a_barra_fica_centrada_no_clique_e_acima_dele() {
        let lugar = lugar_da_barra(PointF::new(400.0, 300.0), (312.0, 46.0), JANELA);
        assert_eq!(lugar, PointF::new(244.0, 246.0));
        // Sem espaço acima: embaixo.
        let no_alto = lugar_da_barra(PointF::new(400.0, 30.0), (312.0, 46.0), JANELA);
        assert_eq!(no_alto.y, 38.0);
        // Perto da borda: não sai da janela.
        let na_borda = lugar_da_barra(PointF::new(20.0, 300.0), (312.0, 46.0), JANELA);
        assert_eq!(na_borda.x, MARGEM);
    }

    #[test]
    fn a_lista_de_emojis_sai_da_barra_acima_ou_embaixo() {
        let barra = RectF::new(244.0, 400.0, 312.0, 46.0);
        assert_eq!(
            lugar_da_lista_perto_da_barra(barra, (320.0, 310.0), JANELA),
            PointF::new(244.0, 86.0)
        );
        let alta = RectF::new(244.0, 100.0, 312.0, 46.0);
        assert_eq!(lugar_da_lista_perto_da_barra(alta, (320.0, 310.0), JANELA).y, 150.0);
    }

    #[test]
    fn a_lista_do_mais_abre_acima_do_botao_pelo_lado_da_bolha() {
        let botao = RectF::new(300.0, 400.0, 30.0, 22.0);
        // Na de outra pessoa, pela esquerda do botão; na minha, pela direita.
        assert_eq!(
            lugar_do_mais(botao, (240.0, 64.0), JANELA, false),
            PointF::new(300.0, 330.0)
        );
        assert_eq!(
            lugar_do_mais(botao, (240.0, 64.0), JANELA, true),
            PointF::new(90.0, 330.0)
        );
        // Sem espaço acima: embaixo.
        let no_alto = RectF::new(300.0, 40.0, 30.0, 22.0);
        assert_eq!(lugar_do_mais(no_alto, (240.0, 64.0), JANELA, false).y, 68.0);
        // Perto da borda: não sai da janela.
        let na_borda = RectF::new(700.0, 400.0, 30.0, 22.0);
        assert_eq!(
            lugar_do_mais(na_borda, (240.0, 64.0), JANELA, false).x,
            800.0 - 240.0 - MARGEM
        );
    }

    #[test]
    fn a_agendada_futura_e_a_que_ainda_nao_saiu() {
        // K `AgendamentoTest`: a agendada sai na hora exata; a sem `visivel_em` nunca é agendada.
        let agora = datetime!(2026-11-15 14:00 UTC);
        assert!(agendada_futura(Some(agora + time::Duration::minutes(5)), agora));
        assert!(!agendada_futura(Some(agora), agora), "na hora exata, já saiu");
        assert!(!agendada_futura(Some(agora - time::Duration::minutes(1)), agora));
        assert!(!agendada_futura(None, agora));
    }

    #[test]
    fn a_confirmacao_do_ocultar_tem_os_textos_do_web_e_e_de_perigo() {
        let oculta = confirmacao_do_ocultar(false);
        assert_eq!(
            (oculta.titulo.as_str(), oculta.mensagem.as_str()),
            ("Ocultar mensagem", "Ela continua na conversa, marcada como oculta.")
        );
        assert_eq!(
            (oculta.confirmar.as_str(), oculta.cancelar.as_str()),
            ("Ocultar", "Cancelar")
        );
        assert!(oculta.perigo);
        let agendada = confirmacao_do_ocultar(true);
        assert_eq!(
            (agendada.titulo.as_str(), agendada.mensagem.as_str()),
            ("Cancelar mensagem agendada", "Ela não será enviada.")
        );
        assert_eq!(
            (agendada.confirmar.as_str(), agendada.cancelar.as_str()),
            ("Cancelar envio", "Voltar")
        );
        assert!(agendada.perigo);
    }
}
