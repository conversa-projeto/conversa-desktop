//! Teste da 7.2 (`TODO.md`, FC-500, ENV-20, GER-05; W `MensagemAcoes.vue` e `MessageBubble.vue`;
//! K `AcoesMensagem.kt`): o menu de ações da mensagem pelo mouse e pelo teclado, sem janela de
//! verdade, com o banco em memória e o servidor e o socket falsos (nada sai da máquina). O mouse e
//! o teclado são os do Aylis (`pointer_move`, `pointer_down`, `pointer_up`, `wheel`, `key_down`).
//!
//! - o clique direito na bolha abre o menu com os itens de cada mensagem: na de outra pessoa, os
//!   emojis e o "Responder"; na minha, também o "Ocultar", com os emojis em que eu reagi marcados;
//!   a chamada e a oculta não têm menu, e o clique fora da bolha não abre;
//! - o Ctrl + clique direito abre só a barra das reações, centrada no clique; o "Mais emojis" dela
//!   abre a lista de emojis;
//! - o botão de ações aparece com o mouse sobre a mensagem (à direita da bolha da outra pessoa e à
//!   esquerda da minha) e abre e fecha o menu; a roda fecha;
//! - o Shift+F10 no texto da mensagem abre o menu, e o Esc fecha e devolve o foco;
//! - o menu do campo tira o menu da mensagem, e o clique direito na bolha tira o do campo e o do
//!   "+" (um menu por vez).

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::controls::{Popover, VirtualList};
use aylis::core::{ComponentId, Key, KeyEvent, Modifiers, PointF, PointerButton, PointerEvent, RectF, Ui, WheelEvent};
use conversa::generated::FrmChatComponents;
use conversa::telas::chat::ligacao as chat;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
/// O tempo em que nada deve acontecer (a tela já teve as voltas dela).
const QUIETO: Duration = Duration::from_millis(300);
const SENHA: &str = "senha-do-teste-das-acoes";
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;

/// As linhas do chat, na ordem.
const DO_BRUNO: usize = 0;
const MINHA: usize = 1;
const CHAMADA: usize = 2;
const OCULTA: usize = 3;

/// Cifrador de mentira: inverte bits (o arquivo não fica em texto puro).
struct CifradorFalso;

impl Cifrador for CifradorFalso {
    fn cifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        Ok(dados.iter().map(|b| b ^ 0x5A).collect())
    }

    fn decifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        self.cifrar(dados)
    }
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime")
}

/// O servidor falso: a lista da *fixture*, os contatos e as mensagens da direta (uma do Bruno, uma
/// minha com a minha reação, uma chamada e uma minha oculta).
async fn servidor() -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    let contatos = r#"[
        {"id":7,"nome":"Ana Souza","login":"ana.souza"},
        {"id":8,"nome":"Bruno Lima","login":"bruno"}
    ]"#;
    http.despachar(move |r| match (r.metodo.as_str(), r.caminho()) {
        ("GET", "/api/mensagens") if r.parametro("conversa").as_deref() == Some("42") => {
            Some(RespostaFalsa::json(200, &mensagens().to_string()))
        }
        ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
        ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
        ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
        ("POST", "/api/conversa/gravando") => Some(RespostaFalsa::json(200, "{}")),
        _ => sincronizacao_vazia(r),
    });
    http
}

/// Uma mensagem vista, no formato do `GET /mensagens`.
fn mensagem(id: i64, remetente_id: i64, tipo: i32, conteudo: &str) -> serde_json::Value {
    let remetente = if remetente_id == EU { "Ana Souza" } else { "Bruno Lima" };
    serde_json::json!({
        "id": id,
        "remetente_id": remetente_id,
        "remetente": remetente,
        "conversa_id": DIRETA,
        "inserida": format!("2026-11-15T13:{:02}:00.000Z", id % 60),
        "recebida": true,
        "visualizada": true,
        "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": tipo, "conteudo": conteudo}],
    })
}

fn mensagens() -> serde_json::Value {
    let mut minha = mensagem(301, EU, 1, "Vou sim. Levo os números do trimestre.");
    minha["reacoes"] = serde_json::json!([{
        "emoji": "😂",
        "quantidade": 1,
        "reagiu": true,
        "usuarios": [{"usuario_id": EU, "nome": "Ana Souza", "reagido_em": "2026-11-15T13:02:00.000Z"}],
    }]);
    let mut oculta = mensagem(303, EU, 1, "Mensagem que eu ocultei");
    oculta["excluida_em"] = "2026-11-15T13:04:00.000Z".into();
    serde_json::json!([
        mensagem(300, BRUNO, 1, "Oi, Ana! Você vem amanhã para a reunião das nove?"),
        minha,
        mensagem(302, BRUNO, 6, r#"{"chamada_id":5,"tipo":1,"status":4}"#),
        oculta,
    ])
}

/// O núcleo com o banco em memória, o servidor e o socket falsos e a sessão da Ana (7).
fn nucleo_na_conta(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    http: &ServidorHttpFalso,
    socket: &Arc<SocketFalso>,
) -> Nucleo {
    let nucleo = Nucleo::montar(
        rt.handle().clone(),
        ConfigDoNucleo {
            preferencias: Some(Arc::new(
                PreferenciasStore::abrir(pasta.join("preferencias.json")).expect("preferências"),
            )),
            sessao: Some(Arc::new(SessaoStore::novo(pasta.join("sessao.dat"), CifradorFalso))),
            banco: Some(Arc::new(Banco::em_memoria().expect("banco"))),
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            abrir_socket: Some(Arc::clone(socket) as Arc<dyn AbrirSocket>),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    let config = ServerConfig::a_partir_de(&http.url("/")).expect("endereço");
    nucleo.servidor().salvar(config).expect("servidor");
    http.responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
    rt.block_on(nucleo.autenticacao().entrar("ana.souza", SENHA))
        .expect("login aceito");
    rt.block_on(async {
        let mut usuario = nucleo.usuario();
        usuario.wait_for(|u| *u == Some(EU)).await.expect("o usuário da sessão");
    });
    let inicio = Instant::now();
    while !nucleo.conversas().atuais().iter().any(|c| c.id == DIRETA) {
        assert!(inicio.elapsed() < PRAZO, "a direta na lista");
        std::thread::sleep(Duration::from_millis(5));
    }
    nucleo
}

/// O que o teste guarda (o servidor e o socket ficam vivos até o fim).
struct Cenario {
    _rt: tokio::runtime::Runtime,
    _http: ServidorHttpFalso,
    _socket: Arc<SocketFalso>,
    pasta: tempfile::TempDir,
    nucleo: Nucleo,
}

fn cenario() -> Cenario {
    let rt = runtime();
    let http = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &http, &socket);
    Cenario {
        _rt: rt,
        _http: http,
        _socket: socket,
        pasta,
        nucleo,
    }
}

fn esperar(ui: &mut Ui, pronto: impl Fn(&Ui) -> bool) -> bool {
    let inicio = Instant::now();
    loop {
        ui.process_posted();
        ui.update_layout();
        if pronto(ui) {
            return true;
        }
        if inicio.elapsed() > PRAZO {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// As voltas da tela por [`QUIETO`]: o que tinha de acontecer, aconteceu.
fn sossegar(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < QUIETO {
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A janela principal e o chat da direta abertos, com as quatro mensagens à mostra.
fn abrir_o_chat(ui: &mut Ui, nucleo: &Nucleo) -> (ComponentId, FrmChatComponents) {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    let lista = c.lstMensagens.id;
    assert!(
        esperar(ui, |ui| c.lstMensagens.item_count(ui) == 4
            && (0..4).all(|i| VirtualList::visible(ui, lista).contains(&i))),
        "as quatro mensagens à mostra"
    );
    sossegar(ui);
    (principal, c)
}

/// A bolha à mostra na linha `indice`.
fn bolha(ui: &Ui, c: &FrmChatComponents, indice: usize) -> ComponentId {
    [
        c.pnlBolhaOutro.id,
        c.pnlBolhaPropria.id,
        c.pnlChamadaOutro.id,
        c.pnlChamadaPropria.id,
        c.pnlOcultaOutro.id,
        c.pnlOcultaPropria.id,
    ]
    .into_iter()
    .filter_map(|modelo| VirtualList::part(ui, c.lstMensagens.id, indice, modelo))
    .find(|&id| ui.control(id).is_some_and(|cb| cb.visible()))
    .unwrap_or_else(|| panic!("a linha {indice} tem bolha"))
}

/// A cópia de `modelo` na linha `indice`.
fn na_linha(ui: &Ui, c: &FrmChatComponents, indice: usize, modelo: ComponentId) -> ComponentId {
    VirtualList::part(ui, c.lstMensagens.id, indice, modelo).unwrap_or_else(|| panic!("a peça na linha {indice}"))
}

fn lugar(ui: &Ui, id: ComponentId) -> RectF {
    ui.absolute_rect(id).expect("o componente tem lugar")
}

fn meio(ui: &Ui, id: ComponentId) -> PointF {
    let r = lugar(ui, id);
    PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0)
}

fn mouse(posicao: PointF, botao: PointerButton, modifiers: Modifiers) -> PointerEvent {
    PointerEvent {
        position: posicao,
        button: botao,
        click_count: 1,
        modifiers,
        ..PointerEvent::default()
    }
}

fn ctrl() -> Modifiers {
    Modifiers {
        ctrl: true,
        ..Modifiers::default()
    }
}

fn shift() -> Modifiers {
    Modifiers {
        shift: true,
        ..Modifiers::default()
    }
}

/// O mouse passa para `posicao`, sem botão apertado; o botão de ações vai junto, depois do evento.
fn passar(ui: &mut Ui, form: ComponentId, posicao: PointF) {
    ui.pointer_move(form, mouse(posicao, PointerButton::Primary, Modifiers::default()));
    ui.process_posted();
    ui.update_layout();
}

fn clicar_com(ui: &mut Ui, form: ComponentId, posicao: PointF, botao: PointerButton, modifiers: Modifiers) {
    passar(ui, form, posicao);
    ui.pointer_down(form, mouse(posicao, botao, modifiers));
    ui.pointer_up(form, mouse(posicao, botao, modifiers));
    ui.process_posted();
    ui.update_layout();
}

fn clicar(ui: &mut Ui, form: ComponentId, posicao: PointF) {
    clicar_com(ui, form, posicao, PointerButton::Primary, Modifiers::default());
}

fn clique_direito(ui: &mut Ui, form: ComponentId, posicao: PointF) {
    clicar_com(ui, form, posicao, PointerButton::Secondary, Modifiers::default());
}

fn tecla_com(ui: &mut Ui, form: ComponentId, key: Key, modifiers: Modifiers) {
    ui.key_down(
        form,
        KeyEvent {
            key,
            modifiers,
            ..KeyEvent::default()
        },
    );
    ui.process_posted();
    ui.update_layout();
}

fn tecla(ui: &mut Ui, form: ComponentId, key: Key) {
    tecla_com(ui, form, key, Modifiers::default());
}

/// A roda do mouse em `posicao`.
fn rolar(ui: &mut Ui, form: ComponentId, posicao: PointF) {
    ui.wheel(
        form,
        WheelEvent {
            position: posicao,
            delta: PointF::new(0.0, 100.0),
            lines: true,
            ..WheelEvent::default()
        },
    );
    ui.process_posted();
    ui.update_layout();
}

/// Os menus da mensagem: `m` o completo, `b` a barra das reações, `e` a lista de emojis, `-`
/// fechado.
fn menus(ui: &Ui, c: &FrmChatComponents) -> String {
    [
        (c.popAcoesMensagem.id, 'm'),
        (c.popReacoesRapidas.id, 'b'),
        (c.popMaisEmojis.id, 'e'),
    ]
    .into_iter()
    .map(|(id, letra)| if Popover::is_open(ui, id) { letra } else { '-' })
    .collect()
}

/// Os itens à mostra no menu completo.
fn itens(ui: &Ui, c: &FrmChatComponents) -> Vec<&'static str> {
    let mut itens = Vec::new();
    if c.lytEmojisDoMenu.visible(ui) {
        itens.push("emojis");
    }
    if c.btnResponderMensagem.visible(ui) {
        itens.push("Responder");
    }
    if c.btnEncaminharMensagem.visible(ui) {
        itens.push("Encaminhar");
    }
    if c.btnCopiarMensagem.visible(ui) {
        itens.push("Copiar");
    }
    if c.btnOcultarMensagem.visible(ui) {
        itens.push("Ocultar");
    }
    itens
}

/// Os emojis marcados (`x`) do menu completo ou da barra, na ordem dos rápidos.
fn marcados(ui: &Ui, botoes: [conversa::generated::Button; 7]) -> String {
    botoes
        .into_iter()
        .map(|b| if b.checked(ui) { 'x' } else { '.' })
        .collect()
}

fn emojis_do_menu(c: &FrmChatComponents) -> [conversa::generated::Button; 7] {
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

fn emojis_da_barra(c: &FrmChatComponents) -> [conversa::generated::Button; 7] {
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

/// O botão de ações de cada linha: `a` à mostra, `-` escondido.
fn botoes(ui: &Ui, c: &FrmChatComponents) -> String {
    (0..4)
        .map(|i| {
            let botao = na_linha(ui, c, i, c.btnAcoesMensagem.id);
            if ui.control(botao).is_some_and(|cb| cb.visible()) {
                'a'
            } else {
                '-'
            }
        })
        .collect()
}

/// Algum menu de sistema (o do campo, o do "+") está aberto: a camada dele no form da janela.
fn menu_de_sistema(ui: &Ui, form: ComponentId) -> bool {
    ui.children(form)
        .iter()
        .any(|&filho| ui.class_name(filho) == Some("MenuOverlay"))
}

/// Um ponto de `alvo` fora do menu de ações aberto: o meio, se o menu não o cobre; senão, um dos
/// lados. Com o "Copiar" da 7.10, o menu cobre o meio do campo; e o da minha, no limite do pé da
/// janela, abre para cima e cobre o meio da bolha do Bruno quando a lista desce uns pixels (o que
/// chega do núcleo depois da abertura, às vezes, com a máquina ocupada). O clique ali cairia nele.
fn fora_do_menu(ui: &Ui, c: &FrmChatComponents, alvo: ComponentId) -> PointF {
    let (lugar_do_alvo, menu) = (lugar(ui, alvo), lugar(ui, c.popAcoesMensagem.id));
    [(0.5_f32, 0.5_f32), (0.1, 0.5), (0.9, 0.5), (0.5, 0.15), (0.5, 0.85)]
        .into_iter()
        .map(|(x, y)| {
            PointF::new(
                lugar_do_alvo.x + lugar_do_alvo.width * x,
                lugar_do_alvo.y + lugar_do_alvo.height * y,
            )
        })
        .find(|&p| !menu.contains(p))
        .unwrap_or_else(|| panic!("um ponto de {lugar_do_alvo:?} fora do menu {menu:?}"))
}

/// Um lugar da linha `indice` fora da bolha: o meio do espaço vazio ao lado dela.
fn ao_lado_da_bolha(ui: &Ui, c: &FrmChatComponents, indice: usize) -> PointF {
    let b = lugar(ui, bolha(ui, c, indice));
    let lista = lugar(ui, c.lstMensagens.id);
    PointF::new(lista.right() - 60.0, b.y + b.height / 2.0)
}

#[test]
fn o_clique_direito_na_bolha_abre_o_menu_com_os_itens_de_cada_mensagem() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario.nucleo);
    assert_eq!(menus(ui, &c), "---");

    // Na do Bruno: os emojis e o "Responder", sem o "Ocultar" (nem a linha dele), junto do botão
    // de ações, que fica à mostra enquanto o menu está aberto.
    clique_direito(ui, principal, meio(ui, bolha(ui, &c, DO_BRUNO)));
    assert_eq!(menus(ui, &c), "m--", "o clique direito abre o menu");
    assert_eq!(itens(ui, &c), ["emojis", "Responder", "Encaminhar", "Copiar"]);
    assert!(c.pnlDivisorEmojisDoMenu.visible(ui));
    assert!(!c.pnlDivisorOcultar.visible(ui));
    assert_eq!(marcados(ui, emojis_do_menu(&c)), ".......");
    let botao = lugar(ui, na_linha(ui, &c, DO_BRUNO, c.btnAcoesMensagem.id));
    let menu = lugar(ui, c.popAcoesMensagem.id);
    assert!(
        (menu.x - botao.x).abs() < 0.5,
        "pela esquerda do botão: {menu:?} {botao:?}"
    );
    assert!(
        (menu.y - (botao.bottom() + 4.0)).abs() < 0.5,
        "embaixo do botão: {menu:?} {botao:?}"
    );
    tecla(ui, principal, Key::Escape);
    assert_eq!(menus(ui, &c), "---", "o Esc fecha");

    // Na minha: o "Ocultar" também, separado, e o 😂 em que eu reagi marcado. O menu abre pela
    // direita do botão.
    clique_direito(ui, principal, meio(ui, bolha(ui, &c, MINHA)));
    assert_eq!(menus(ui, &c), "m--");
    assert_eq!(
        itens(ui, &c),
        ["emojis", "Responder", "Encaminhar", "Copiar", "Ocultar"]
    );
    assert!(c.pnlDivisorOcultar.visible(ui));
    assert_eq!(marcados(ui, emojis_do_menu(&c)), "..x....");
    let botao = lugar(ui, na_linha(ui, &c, MINHA, c.btnAcoesMensagem.id));
    let menu = lugar(ui, c.popAcoesMensagem.id);
    assert!(
        (menu.right() - botao.right()).abs() < 0.5,
        "pela direita do botão: {menu:?} {botao:?}"
    );
    // A altura acompanha os itens: com o "Ocultar", mais alto.
    let com_ocultar = menu.height;

    // O clique direito em outra bolha (fora do menu) troca o menu (um por vez).
    sossegar(ui);
    let na_do_bruno = fora_do_menu(ui, &c, bolha(ui, &c, DO_BRUNO));
    clique_direito(ui, principal, na_do_bruno);
    assert_eq!(menus(ui, &c), "m--");
    assert_eq!(itens(ui, &c), ["emojis", "Responder", "Encaminhar", "Copiar"]);
    assert!(lugar(ui, c.popAcoesMensagem.id).height < com_ocultar);

    // O clique fora fecha.
    clicar(ui, principal, meio(ui, c.lblTitulo.id));
    assert_eq!(menus(ui, &c), "---", "o clique fora fecha");

    // A chamada e a oculta não têm menu; fora da bolha, também não.
    for indice in [CHAMADA, OCULTA] {
        clique_direito(ui, principal, meio(ui, bolha(ui, &c, indice)));
        sossegar(ui);
        assert_eq!(menus(ui, &c), "---", "sem menu na linha {indice}");
    }
    clique_direito(ui, principal, ao_lado_da_bolha(ui, &c, DO_BRUNO));
    sossegar(ui);
    assert_eq!(menus(ui, &c), "---", "fora da bolha não abre");
}

#[test]
fn ctrl_e_clique_direito_abre_so_a_barra_das_reacoes_centrada_no_clique() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario.nucleo);

    let ponto = meio(ui, bolha(ui, &c, MINHA));
    clicar_com(ui, principal, ponto, PointerButton::Secondary, ctrl());
    assert_eq!(menus(ui, &c), "-b-", "só a barra");
    assert_eq!(marcados(ui, emojis_da_barra(&c)), "..x....", "o 😂 marcado");
    let barra = lugar(ui, c.popReacoesRapidas.id);
    assert!(
        (barra.x + barra.width / 2.0 - ponto.x).abs() < 0.5,
        "centrada no clique: {barra:?} {ponto:?}"
    );
    assert!(
        barra.bottom() <= ponto.y - 8.0 + 0.5 || barra.y >= ponto.y + 8.0 - 0.5,
        "acima ou embaixo do clique, sem cobri-lo: {barra:?} {ponto:?}"
    );

    // O "Mais emojis" da barra abre a lista de emojis no lugar dela, com o foco nela.
    assert!(ui.click(c.btnMaisEmojisRapidos.id), "o clique chegou");
    ui.process_posted();
    ui.update_layout();
    assert_eq!(menus(ui, &c), "--e");
    assert_eq!(ui.focused(principal), Some(c.pkrReacao.id));
    sossegar(ui);
    let lista = lugar(ui, c.popMaisEmojis.id);
    assert!(
        lista.bottom() <= barra.y + 0.5 || lista.y >= barra.bottom() - 0.5,
        "acima ou embaixo da barra: {lista:?} {barra:?}"
    );
    assert!(
        (lista.x - barra.x).abs() < 0.5,
        "pela esquerda da barra: {lista:?} {barra:?}"
    );
    tecla(ui, principal, Key::Escape);
    assert_eq!(menus(ui, &c), "---", "o Esc fecha a lista");

    // Na do Bruno, nada marcado; o Ctrl na chamada não abre.
    clicar_com(
        ui,
        principal,
        meio(ui, bolha(ui, &c, DO_BRUNO)),
        PointerButton::Secondary,
        ctrl(),
    );
    assert_eq!(menus(ui, &c), "-b-");
    assert_eq!(marcados(ui, emojis_da_barra(&c)), ".......");
    tecla(ui, principal, Key::Escape);
    clicar_com(
        ui,
        principal,
        meio(ui, bolha(ui, &c, CHAMADA)),
        PointerButton::Secondary,
        ctrl(),
    );
    sossegar(ui);
    assert_eq!(menus(ui, &c), "---");
}

#[test]
fn o_botao_de_acoes_aparece_com_o_mouse_e_abre_e_fecha_o_menu() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario.nucleo);
    assert_eq!(botoes(ui, &c), "----");

    // Na do Bruno, à direita da bolha; na minha, à esquerda; na chamada e na oculta, nenhum.
    passar(ui, principal, meio(ui, bolha(ui, &c, DO_BRUNO)));
    assert_eq!(botoes(ui, &c), "a---");
    let b = lugar(ui, bolha(ui, &c, DO_BRUNO));
    let botao = lugar(ui, na_linha(ui, &c, DO_BRUNO, c.btnAcoesMensagem.id));
    assert!((botao.x - (b.right() + 2.0)).abs() < 0.5, "à direita: {botao:?} {b:?}");
    assert!((botao.y - (b.y + 3.0)).abs() < 0.5, "no alto da bolha: {botao:?} {b:?}");
    passar(ui, principal, meio(ui, bolha(ui, &c, MINHA)));
    assert_eq!(botoes(ui, &c), "-a--");
    let b = lugar(ui, bolha(ui, &c, MINHA));
    let botao_da_minha = na_linha(ui, &c, MINHA, c.btnAcoesMensagem.id);
    let botao = lugar(ui, botao_da_minha);
    assert!((botao.right() - (b.x - 2.0)).abs() < 0.5, "à esquerda: {botao:?} {b:?}");
    for indice in [CHAMADA, OCULTA] {
        passar(ui, principal, meio(ui, bolha(ui, &c, indice)));
        assert_eq!(botoes(ui, &c), "----", "sem botão na linha {indice}");
    }
    passar(ui, principal, meio(ui, c.lblTitulo.id));
    assert_eq!(botoes(ui, &c), "----", "fora da lista, nenhum");

    // Com o mouse no botão, ele fica; o clique abre o menu da linha dele.
    passar(ui, principal, meio(ui, bolha(ui, &c, MINHA)));
    let no_botao = meio(ui, botao_da_minha);
    passar(ui, principal, no_botao);
    assert_eq!(ui.hovered(principal), Some(botao_da_minha), "o mouse está no botão");
    assert_eq!(botoes(ui, &c), "-a--");
    clicar(ui, principal, no_botao);
    assert_eq!(menus(ui, &c), "m--", "o botão abre o menu");
    assert_eq!(
        itens(ui, &c),
        ["emojis", "Responder", "Encaminhar", "Copiar", "Ocultar"]
    );
    // Com o menu aberto, o botão fica, mesmo com o mouse em outra linha.
    passar(ui, principal, meio(ui, bolha(ui, &c, CHAMADA)));
    assert_eq!(botoes(ui, &c), "-a--");

    // O botão de novo fecha (alterna), e mais tarde abre outra vez.
    clicar(ui, principal, no_botao);
    assert_eq!(menus(ui, &c), "---", "o botão de novo fecha");
    ui.advance(1.0);
    clicar(ui, principal, no_botao);
    assert_eq!(menus(ui, &c), "m--", "e abre de novo");

    // A roda sobre a lista (fora do menu) fecha.
    let na_do_bruno = fora_do_menu(ui, &c, bolha(ui, &c, DO_BRUNO));
    rolar(ui, principal, na_do_bruno);
    assert_eq!(menus(ui, &c), "---", "a roda fecha");

    // O "Mais emojis" do menu abre a lista de emojis, e o menu sai.
    ui.advance(1.0);
    passar(ui, principal, meio(ui, bolha(ui, &c, MINHA)));
    clicar(ui, principal, meio(ui, na_linha(ui, &c, MINHA, c.btnAcoesMensagem.id)));
    assert_eq!(menus(ui, &c), "m--");
    assert!(ui.click(c.btnMaisEmojisMenu.id), "o clique chegou");
    ui.process_posted();
    ui.update_layout();
    assert_eq!(menus(ui, &c), "--e", "a lista no lugar do menu");
    tecla(ui, principal, Key::Escape);
    assert_eq!(menus(ui, &c), "---");
}

#[test]
fn shift_f10_no_texto_da_mensagem_abre_o_menu_e_o_esc_devolve_o_foco() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario.nucleo);

    let texto = na_linha(ui, &c, DO_BRUNO, c.mdTextoOutro.id);
    ui.set_focus(texto);
    assert_eq!(ui.focused(principal), Some(texto), "o texto recebe o foco");
    tecla(ui, principal, Key::F(10));
    sossegar(ui);
    assert_eq!(menus(ui, &c), "---", "o F10 sozinho não abre");
    tecla_com(ui, principal, Key::F(10), shift());
    assert_eq!(menus(ui, &c), "m--", "o Shift+F10 abre");
    assert_eq!(itens(ui, &c), ["emojis", "Responder", "Encaminhar", "Copiar"]);
    tecla(ui, principal, Key::Escape);
    assert_eq!(menus(ui, &c), "---", "o Esc fecha");
    assert_eq!(ui.focused(principal), Some(texto), "o foco volta ao texto");

    // No texto da minha, o menu dela (com o "Ocultar").
    let minha = na_linha(ui, &c, MINHA, c.mdTextoPropria.id);
    ui.set_focus(minha);
    tecla_com(ui, principal, Key::F(10), shift());
    assert_eq!(menus(ui, &c), "m--");
    assert_eq!(
        itens(ui, &c),
        ["emojis", "Responder", "Encaminhar", "Copiar", "Ocultar"]
    );
}

#[test]
fn o_menu_do_campo_e_o_do_mais_e_o_da_mensagem_nao_ficam_juntos() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario.nucleo);

    // O clique direito no campo abre só o menu do campo.
    clique_direito(ui, principal, meio(ui, c.memMensagem.id));
    sossegar(ui);
    assert_eq!(menus(ui, &c), "---", "o campo não abre o menu da mensagem");
    assert!(menu_de_sistema(ui, principal), "o menu do campo");
    tecla(ui, principal, Key::Escape);
    assert!(!menu_de_sistema(ui, principal));

    // Com o menu da mensagem aberto, o do campo o tira (o clique no campo, fora do menu).
    clique_direito(ui, principal, meio(ui, bolha(ui, &c, MINHA)));
    assert_eq!(menus(ui, &c), "m--");
    let no_campo = fora_do_menu(ui, &c, c.memMensagem.id);
    clique_direito(ui, principal, no_campo);
    sossegar(ui);
    assert_eq!(menus(ui, &c), "---", "o menu do campo tira o da mensagem");
    tecla(ui, principal, Key::Escape);

    // O clique no "+" é um clique fora (como o do título, no primeiro teste). Com o menu do "+"
    // aberto (o mesmo `PopupMenu` do campo; aberto aqui direto, sem a câmera, porque sem ela o "+"
    // abre o diálogo de arquivos), o clique direito na bolha o fecha, e os dois nunca ficam juntos.
    let canto = lugar(ui, c.btnAnexar.id);
    aylis::controls::PopupMenu::popup(ui, c.pmnMais.id, PointF::new(canto.x, canto.y));
    ui.process_posted();
    ui.update_layout();
    assert!(menu_de_sistema(ui, principal), "o menu do \"+\"");
    clique_direito(ui, principal, meio(ui, bolha(ui, &c, DO_BRUNO)));
    sossegar(ui);
    assert!(!menu_de_sistema(ui, principal), "o menu do \"+\" fecha");
    assert!(
        !(menu_de_sistema(ui, principal) && menus(ui, &c) != "---"),
        "um menu por vez"
    );
}

/// A pasta das fotos: `CONVERSA_FOTOS` ou `target/fotos` na raiz do *workspace*.
fn pasta_das_fotos() -> std::path::PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// Algum `Popover` à mostra na janela de `form` (os menus abertos vão para a raiz dela: IR-73).
fn popover_a_mostra(ui: &Ui, form: ComponentId) -> bool {
    let raiz = ui.root_of(form);
    ui.children(raiz)
        .iter()
        .any(|&filho| ui.class_name(filho) == Some("Popover") && ui.control(filho).is_some_and(|cb| cb.visible()))
}

/// O clique direito e o Ctrl + clique direito em `ponto` não abrem nenhum menu da mensagem (o menu
/// de sistema que abrir, como o da conversa na lista, fecha pelo Esc).
fn sem_menu_da_mensagem(ui: &mut Ui, principal: ComponentId, c: &FrmChatComponents, ponto: PointF, onde: &str) {
    for modifiers in [Modifiers::default(), ctrl()] {
        clicar_com(ui, principal, ponto, PointerButton::Secondary, modifiers);
        sossegar(ui);
        assert_eq!(menus(ui, c), "---", "{onde}: nenhum menu da mensagem");
        assert!(
            !popover_a_mostra(ui, principal),
            "{onde}: nenhum menu na raiz da janela"
        );
        if menu_de_sistema(ui, principal) {
            tecla(ui, principal, Key::Escape);
        }
    }
}

/// A junção da rodada 5 (o `itcMensagens` de escopo `application`, IR-72): o interceptor vê o app
/// inteiro, mas só a lista do chat abre o menu da mensagem. O clique direito na lista das conversas,
/// na barra da gravação (rodada 3), no visualizador por cima da bolha e o menu da bandeja (rodada
/// 4) não abrem nada; com o chat fechado, também não.
#[test]
fn o_clique_fora_da_lista_do_chat_nao_abre_o_menu_nem_a_barra_das_reacoes() {
    use conversa::telas::chat::barra_de_gravacao::{barra, barra_a_mostra};
    use conversa::telas::chat::gravacao::{ConfigDaGravacao, usar_na_gravacao};
    use conversa::telas::chat::midia::ImagemDaConversa;
    use conversa_midia::MicrofoneFalso;

    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let microfone = MicrofoneFalso::novo();
    microfone.com_trechos_de(3.0);
    usar_na_gravacao(
        ui,
        ConfigDaGravacao {
            microfone: Arc::new(microfone.clone()),
            pasta: cenario.pasta.path().join("gravacoes"),
            intervalo_do_aviso: Duration::from_secs(3600),
        },
    );
    let (principal, c) = abrir_o_chat(ui, &cenario.nucleo);
    let do_bruno = meio(ui, bolha(ui, &c, DO_BRUNO));

    // A lista das conversas (o clique direito dela é o menu da conversa).
    let principal_c = conversa::generated::FrmPrincipal::components(ui).expect("principal");
    let lista = ui
        .children(principal_c.pnlLista.id)
        .iter()
        .find_map(|&form| conversa::generated::FrmConversas::components_of(ui, form))
        .expect("a lista das conversas");
    let linha = VirtualList::visible(ui, lista.lstConversas.id)
        .into_iter()
        .find_map(|i| VirtualList::item(ui, lista.lstConversas.id, i))
        .expect("uma linha na lista");
    sem_menu_da_mensagem(ui, principal, &c, meio(ui, linha), "na lista das conversas");

    // O visualizador, por cima da bolha do Bruno.
    conversa::telas::visualizador::ligacao::abrir(
        ui,
        vec![ImagemDaConversa {
            mensagem_id: 300,
            ordem: 1,
            origem: None,
            nome: "foto.png".into(),
            legenda: String::new(),
        }],
        0,
    )
    .expect("o visualizador abre");
    sossegar(ui);
    sem_menu_da_mensagem(ui, principal, &c, do_bruno, "no visualizador, por cima da bolha");
    conversa::telas::visualizador::ligacao::fechar(ui);
    sossegar(ui);

    // A barra da gravação (o clique curto a trava).
    let gravar = meio(ui, c.btnGravar.id);
    ui.pointer_down(principal, mouse(gravar, PointerButton::Primary, Modifiers::default()));
    ui.process_posted();
    ui.advance(0.1);
    ui.pointer_up(principal, mouse(gravar, PointerButton::Primary, Modifiers::default()));
    assert!(esperar(ui, barra_a_mostra), "a barra da gravação");
    let g = barra(ui).expect("a barra");
    sem_menu_da_mensagem(
        ui,
        principal,
        &c,
        meio(ui, g.lblTempoGravacao.id),
        "na barra da gravação",
    );
    assert!(ui.click(g.btnDescartarGravacao.id), "descarta");
    sossegar(ui);

    // O menu da bandeja (o do Windows, que chega pelo `on_menu` do ícone).
    let bandeja = ui.find_path("frmPrincipal.trayIcone").expect("bandeja");
    ui.fire(
        bandeja,
        "on_menu",
        &aylis::core::EventArgs::Text(conversa::telas::principal::ligacao::MENU_ABRIR.into()),
    );
    sossegar(ui);
    assert_eq!(menus(ui, &c), "---", "o menu da bandeja não abre o da mensagem");

    // A bolha continua abrindo o menu (o interceptor segue ligado)...
    clique_direito(ui, principal, do_bruno);
    assert_eq!(menus(ui, &c), "m--");
    tecla(ui, principal, Key::Escape);
    // ... e, com o chat fechado, o lugar dela não abre nada.
    chat::fechar(ui);
    sossegar(ui);
    for modifiers in [Modifiers::default(), ctrl()] {
        clicar_com(ui, principal, do_bruno, PointerButton::Secondary, modifiers);
        sossegar(ui);
        assert!(!popover_a_mostra(ui, principal), "com o chat fechado, nenhum menu");
    }
}

/// A junção da rodada 5 (os menus da mensagem da 7.2 e 7.3, a janela escondida da Q.5 e o fim da
/// sessão do 2.4): aberto na raiz da janela (IR-73), o menu não sai sozinho com o chat. A janela na
/// bandeja e a minimizada fecham o menu e a barra das reações (e eles não voltam com a janela); o
/// "Sair da conta" fecha o chat com o menu aberto, e o menu sai junto, sem ficar na tela do login.
#[test]
fn os_menus_da_mensagem_fecham_com_a_bandeja_o_minimizar_e_o_sair_da_conta() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario.nucleo);

    // O X: a janela vai para a bandeja com o menu aberto.
    clique_direito(ui, principal, meio(ui, bolha(ui, &c, MINHA)));
    assert_eq!(menus(ui, &c), "m--");
    conversa::telas::principal::ligacao::esconder_na_bandeja(ui, principal, &cenario.nucleo);
    ui.process_posted();
    ui.update_layout();
    assert_eq!(menus(ui, &c), "---", "na bandeja, o menu fecha");
    assert!(!popover_a_mostra(ui, principal));
    conversa::telas::principal::ligacao::trazer_para_frente(ui, principal);
    sossegar(ui);
    assert_eq!(menus(ui, &c), "---", "e não volta com a janela");
    assert!(!popover_a_mostra(ui, principal));

    // Minimizada, a barra das reações e a lista de emojis também fecham.
    clicar_com(
        ui,
        principal,
        meio(ui, bolha(ui, &c, DO_BRUNO)),
        PointerButton::Secondary,
        ctrl(),
    );
    assert_eq!(menus(ui, &c), "-b-");
    ui.fire(principal, "on_minimize", &aylis::core::EventArgs::None);
    ui.process_posted();
    ui.update_layout();
    assert_eq!(menus(ui, &c), "---", "minimizada, a barra fecha");
    ui.fire(principal, "on_restore", &aylis::core::EventArgs::None);
    sossegar(ui);
    clique_direito(ui, principal, meio(ui, bolha(ui, &c, DO_BRUNO)));
    assert!(ui.click(c.btnMaisEmojisMenu.id), "o clique chegou");
    sossegar(ui);
    assert_eq!(menus(ui, &c), "--e");
    ui.fire(principal, "on_minimize", &aylis::core::EventArgs::None);
    ui.process_posted();
    ui.update_layout();
    assert_eq!(menus(ui, &c), "---", "minimizada, a lista de emojis fecha");
    ui.fire(principal, "on_restore", &aylis::core::EventArgs::None);
    sossegar(ui);

    // Depois da volta, o menu abre de novo; e o "Sair da conta" com ele aberto.
    clique_direito(ui, principal, meio(ui, bolha(ui, &c, DO_BRUNO)));
    assert_eq!(menus(ui, &c), "m--", "depois da volta, o menu abre de novo");
    let menu = c.popAcoesMensagem.id;
    cenario._rt.block_on(cenario.nucleo.sair_da_conta());
    assert!(esperar(ui, |ui| chat::aberto(ui).is_none()), "o chat fecha");
    sossegar(ui);
    assert!(!ui.contains(menu), "o menu sai com o chat");
    assert!(!popover_a_mostra(ui, principal), "nenhum menu na tela do login");
}

/// A junção da rodada 6 (os menus da mensagem da 7.2 com o Ctrl+, das Configurações da 8.2): a troca
/// de seção pelo teclado fecha o menu e a barra das reações abertos (na raiz da janela, IR-73, eles
/// ficariam por cima das Configurações), e eles não voltam com o Chat. Com o foco no campo, o
/// Ctrl+, também troca, sem mexer no rascunho, e a bolha continua abrindo o menu.
#[test]
fn o_ctrl_virgula_fecha_os_menus_da_mensagem_e_nao_mexe_no_campo() {
    use conversa::generated::FrmPrincipal;
    use conversa::telas::principal::Secao;
    use conversa::telas::principal::ligacao::secao_atual;

    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario.nucleo);
    let p = FrmPrincipal::components(ui).expect("principal");
    let voltar_ao_chat = |ui: &mut Ui| {
        assert!(ui.click(p.btnChat.id), "o clique no Chat");
        sossegar(ui);
        assert_eq!(secao_atual(ui), Secao::Chat);
    };

    // O menu completo (o clique direito) e a barra das reações (o Ctrl + clique direito).
    for (modifiers, aberto) in [(Modifiers::default(), "m--"), (ctrl(), "-b-")] {
        let na_minha = meio(ui, bolha(ui, &c, MINHA));
        clicar_com(ui, principal, na_minha, PointerButton::Secondary, modifiers);
        assert_eq!(menus(ui, &c), aberto);
        tecla_com(ui, principal, Key::Char(','), ctrl());
        sossegar(ui);
        assert_eq!(secao_atual(ui), Secao::Configuracoes, "o Ctrl+, com o {aberto} aberto");
        assert_eq!(menus(ui, &c), "---", "o {aberto} fecha");
        assert!(!popover_a_mostra(ui, principal), "nada por cima das Configurações");
        voltar_ao_chat(ui);
        assert_eq!(menus(ui, &c), "---", "o {aberto} não volta com o Chat");
        assert!(!popover_a_mostra(ui, principal));
    }

    // O foco no campo, com um rascunho.
    c.memMensagem.set_text(ui, "rascunho");
    ui.set_focus(c.memMensagem.id);
    sossegar(ui);
    tecla_com(ui, principal, Key::Char(','), ctrl());
    sossegar(ui);
    assert_eq!(secao_atual(ui), Secao::Configuracoes, "o Ctrl+, com o foco no campo");
    assert_eq!(c.memMensagem.text(ui), "rascunho", "o campo fica como estava");
    voltar_ao_chat(ui);
    assert_eq!(c.memMensagem.text(ui), "rascunho");
    clique_direito(ui, principal, meio(ui, bolha(ui, &c, DO_BRUNO)));
    assert_eq!(menus(ui, &c), "m--", "a bolha continua abrindo o menu");
    tecla(ui, principal, Key::Escape);
    assert_eq!(menus(ui, &c), "---");
}

/// As fotos do menu de ações (o chat antes, o botão de ações, o menu na de outra pessoa e na minha,
/// a barra do Ctrl + clique direito, a lista de emojis e o menu com a barra da gravação),
/// desenhadas pelo renderizador da janela, fora da tela, com os servidores e o microfone falsos.
/// Não roda com os outros testes: `cargo test -p conversa --test acoes_da_mensagem fotos --
/// --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_do_menu_de_acoes() {
    use conversa::telas::chat::barra_de_gravacao::barra_a_mostra;
    use conversa::telas::chat::gravacao::{ConfigDaGravacao, usar_na_gravacao};
    use conversa_midia::MicrofoneFalso;

    let cenario = cenario();
    let mut h = conversa::app_com(cenario.nucleo.clone())
        .expect("o app abre")
        .headless();
    let microfone = MicrofoneFalso::novo();
    microfone.com_trechos_de(3.0);
    usar_na_gravacao(
        &mut h.ui,
        ConfigDaGravacao {
            microfone: Arc::new(microfone.clone()),
            pasta: cenario.pasta.path().join("gravacoes"),
            intervalo_do_aviso: Duration::from_secs(3600),
        },
    );
    let (principal, c) = abrir_o_chat(&mut h.ui, &cenario.nucleo);
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    let foto = |h: &mut aylis::headless::Headless, nome: &str| {
        for _ in 0..20 {
            h.ui.process_posted();
            h.settle();
            std::thread::sleep(Duration::from_millis(5));
        }
        // As transições do tema (o marcado, o hover) começam na primeira pintura e terminam.
        let _ = h.render_png();
        h.advance(1.0);
        let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
        std::fs::write(fotos.join(nome), png).expect("a foto gravada");
    };
    let fora = meio(&h.ui, c.lblTitulo.id);
    passar(&mut h.ui, principal, fora);
    foto(&mut h, "acoes-antes.png");
    let do_bruno = meio(&h.ui, bolha(&h.ui, &c, DO_BRUNO));
    passar(&mut h.ui, principal, do_bruno);
    foto(&mut h, "acoes-botao.png");
    clique_direito(&mut h.ui, principal, do_bruno);
    foto(&mut h, "acoes-menu-outra.png");
    tecla(&mut h.ui, principal, Key::Escape);
    let minha = meio(&h.ui, bolha(&h.ui, &c, MINHA));
    clique_direito(&mut h.ui, principal, minha);
    let ocultar = meio(&h.ui, c.btnOcultarMensagem.id);
    passar(&mut h.ui, principal, ocultar);
    foto(&mut h, "acoes-menu-minha.png");
    tecla(&mut h.ui, principal, Key::Escape);
    clicar_com(&mut h.ui, principal, minha, PointerButton::Secondary, ctrl());
    foto(&mut h, "acoes-barra.png");
    h.ui.click(c.btnMaisEmojisRapidos.id);
    foto(&mut h, "acoes-mais-emojis.png");
    tecla(&mut h.ui, principal, Key::Escape);

    // A barra da gravação (o clique curto a trava) com o menu da última mensagem aberto.
    let gravar = meio(&h.ui, c.btnGravar.id);
    h.ui.pointer_down(principal, mouse(gravar, PointerButton::Primary, Modifiers::default()));
    h.ui.process_posted();
    h.ui.advance(0.1);
    h.ui.pointer_up(principal, mouse(gravar, PointerButton::Primary, Modifiers::default()));
    assert!(esperar(&mut h.ui, barra_a_mostra), "a barra da gravação");
    for _ in 0..10 {
        h.advance(0.1);
    }
    h.ui.advance(1.0);
    let minha = meio(&h.ui, bolha(&h.ui, &c, MINHA));
    clique_direito(&mut h.ui, principal, minha);
    foto(&mut h, "acoes-com-a-gravacao.png");
}
