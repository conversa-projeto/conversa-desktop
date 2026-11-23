//! Teste da 7.11 (`TODO.md`, FC-508, ENV-05, MSG-12; W `MencaoDropdown.vue`, `MencaoLink.vue` e o
//! `mencoesTexto.ts`; K `Mencoes.kt` e o `SugestoesDeMencao` do `CampoMensagem.kt`): as menções,
//! sem janela de verdade, com o banco em memória e o servidor e o socket falsos (nada sai da
//! máquina; o texto do campo nunca vai ao registro):
//!
//! - o "@" no começo de uma palavra abre a lista de até 6 contatos (os outros da conta), e o
//!   digitado filtra pelo nome ou pelo login; o Esc fecha (só a lista, com a faixa do "Responder"
//!   aberta); o "@" no meio de uma palavra não abre;
//! - o Enter e o Tab escolhem: a escolhida fica no campo como `@Nome ` destacado e vai ao servidor
//!   como `@[Nome](id)`; a que deixou de estar inteira no campo vai como texto;
//! - na bolha, o mouse sobre a menção de um contato mostra o cartão dele; a minha não tem cartão,
//!   e o clique nela não faz nada; o clique na do contato abre a direta com ele.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::{Duration, Instant};

use aylis::controls::Popover;
use aylis::controls::VirtualList;
use aylis::core::pages::RecordingCanvas;
use aylis::core::{ComponentId, Key, KeyEvent, Modifiers, PointF, PointerButton, PointerEvent, RectF, Ui};
use conversa::generated::{FrmChatComponents, Markdown};
use conversa::telas::chat::ligacao as chat;
use conversa::telas::chat::mencoes;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};
use serde_json::{Value, json};

const PRAZO: Duration = Duration::from_secs(10);
const QUIETO: Duration = Duration::from_millis(300);
const SENHA: &str = "senha-do-teste-das-mencoes";
/// A direta com o Bruno e o grupo, da *fixture* da lista.
const DIRETA: i64 = 42;
const GRUPO: i64 = 44;
const EU: i64 = 7;
const BRUNO: i64 = 8;
/// O primeiro id que o servidor dá às minhas.
const PRIMEIRO_ID: i64 = 500;

/// Os contatos da conta: eu (a Ana) e mais sete, em ordem de nome.
const CONTATOS: &str = r#"[
    {"id":7,"nome":"Ana Souza","login":"ana.souza"},
    {"id":8,"nome":"Bruno Lima","login":"bruno"},
    {"id":9,"nome":"Carla Dias","login":"carla"},
    {"id":10,"nome":"Daniel Rocha","login":"daniel"},
    {"id":11,"nome":"Eduarda Melo","login":"duda"},
    {"id":12,"nome":"Fábio Nunes","login":"fabio"},
    {"id":13,"nome":"Gabriela Reis","login":"gabi"},
    {"id":14,"nome":"Heitor Prado","login":"heitor"}
]"#;
/// A mensagem da Carla no grupo, com a menção do Bruno e a minha (o texto cru do servidor).
const NO_GRUPO: &str = "Falem com @[Bruno Lima](8), não com @[Ana Souza](7).";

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

/// Uma mensagem de texto, no formato do `GET /mensagens`.
fn mensagem(id: i64, remetente_id: i64, nome: &str, conversa_id: i64, texto: &str) -> Value {
    json!({
        "id": id,
        "remetente_id": remetente_id,
        "remetente": nome,
        "conversa_id": conversa_id,
        "inserida": "2026-11-13T14:00:01.000Z",
        "recebida": true,
        "visualizada": true,
        "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": texto}],
    })
}

/// O servidor falso: a lista da *fixture*, os contatos, a direta com a do Bruno, o grupo com a
/// da Carla e o `PUT /mensagem` que aceita.
struct Servidor {
    http: ServidorHttpFalso,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let proximo = Arc::new(AtomicI64::new(PRIMEIRO_ID));
        http.despachar(move |r| match (r.metodo.as_str(), r.caminho()) {
            ("PUT", "/api/mensagem") => {
                let id = proximo.fetch_add(1, Ordering::SeqCst);
                Some(RespostaFalsa::json(
                    200,
                    &format!(
                        r#"{{"id":{id},"usuario_id":{EU},"conversa_id":{DIRETA},"inserida":"2026-11-13T14:00:01.000Z","alterada":null,"visivel_em":null,"excluida_em":null,"excluida_por":null,"mensagem_referencia":null}}"#
                    ),
                ))
            }
            ("GET", "/api/mensagens") => match r.parametro("conversa").as_deref() {
                Some("42") => Some(RespostaFalsa::json(
                    200,
                    &json!([mensagem(1, BRUNO, "Bruno Lima", DIRETA, "Oi, Ana!")]).to_string(),
                )),
                Some("44") => Some(RespostaFalsa::json(
                    200,
                    &json!([mensagem(2, 9, "Carla Dias", GRUPO, NO_GRUPO)]).to_string(),
                )),
                _ => sincronizacao_vazia(r),
            },
            ("POST", "/api/conversa/digitando") => Some(RespostaFalsa::json(200, "{}")),
            ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
            ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
            ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, CONTATOS)),
            _ => sincronizacao_vazia(r),
        });
        Self { http }
    }

    /// Os textos que chegaram pelo `PUT /mensagem`, na ordem.
    fn enviados(&self) -> Vec<String> {
        self.http
            .recebidas_em("PUT", "/api/mensagem")
            .iter()
            .map(|r| {
                let corpo: Value = serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("JSON");
                corpo["conteudos"][0]["conteudo"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned()
            })
            .collect()
    }
}

/// O núcleo com o banco em memória, o servidor e o socket falsos e a sessão da Ana (7), com a
/// lista das conversas e os contatos já carregados.
fn nucleo_na_conta(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    servidor: &Servidor,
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
    let config = ServerConfig::a_partir_de(&servidor.http.url("/")).expect("endereço");
    nucleo.servidor().salvar(config).expect("servidor");
    servidor
        .http
        .responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
    rt.block_on(nucleo.autenticacao().entrar("ana.souza", SENHA))
        .expect("login aceito");
    rt.block_on(async {
        let mut usuario = nucleo.usuario();
        usuario.wait_for(|u| *u == Some(EU)).await.expect("o usuário da sessão");
    });
    let inicio = Instant::now();
    while ![DIRETA, GRUPO]
        .iter()
        .all(|id| nucleo.conversas().atuais().iter().any(|c| c.id == *id))
        || nucleo.contatos().map(|c| c.outros().len()) != Some(7)
    {
        assert!(inicio.elapsed() < PRAZO, "as conversas e os contatos");
        std::thread::sleep(Duration::from_millis(5));
    }
    nucleo
}

/// O que o teste guarda (o servidor e o socket ficam vivos até o fim).
struct Cenario {
    _rt: tokio::runtime::Runtime,
    servidor: Servidor,
    _socket: Arc<SocketFalso>,
    _pasta: tempfile::TempDir,
    nucleo: Nucleo,
}

fn cenario() -> Cenario {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    Cenario {
        _rt: rt,
        servidor,
        _socket: socket,
        _pasta: pasta,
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

fn sossegar(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < QUIETO {
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn principal(ui: &Ui) -> ComponentId {
    ui.find_path("frmPrincipal").expect("form principal")
}

/// Abre o chat da conversa `conversa_id`, com a mensagem dela à mostra.
fn abrir(ui: &mut Ui, nucleo: &Nucleo, conversa_id: i64) -> FrmChatComponents {
    chat::abrir(ui, nucleo, conversa_id).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(
        esperar(ui, |ui| c.lstMensagens.item_count(ui) >= 1),
        "a mensagem da conversa"
    );
    sossegar(ui);
    c
}

/// A janela principal à mostra e o chat da conversa `conversa_id`.
fn abrir_a_janela(ui: &mut Ui, nucleo: &Nucleo, conversa_id: i64) -> FrmChatComponents {
    let janela = principal(ui);
    ui.show(janela).expect("abre");
    ui.process_posted();
    abrir(ui, nucleo, conversa_id)
}

fn tecla(ui: &mut Ui, form: ComponentId, key: Key) {
    ui.key_down(
        form,
        KeyEvent {
            key,
            modifiers: Modifiers::default(),
            ..KeyEvent::default()
        },
    );
    ui.process_posted();
}

/// Digita no campo (que fica com o foco).
fn digitar(ui: &mut Ui, form: ComponentId, c: &FrmChatComponents, texto: &str) {
    ui.set_focus(c.memMensagem.id);
    ui.text_input(form, texto);
    ui.process_posted();
}

/// Os nomes na lista do "@", na ordem (vazia: a lista não está à mostra).
fn sugeridas(ui: &Ui, c: &FrmChatComponents) -> Vec<String> {
    ui.get::<aylis::controls::Memo>(c.memMensagem.id)
        .filter(|m| m.suggestions_visible())
        .map(|m| m.visible_suggestions().iter().map(|s| s.label.clone()).collect())
        .unwrap_or_default()
}

/// As palavras destacadas do campo (as menções escolhidas).
fn destaque(ui: &Ui, c: &FrmChatComponents) -> String {
    ui.get::<aylis::controls::Memo>(c.memMensagem.id)
        .map(|m| m.highlight_words.clone())
        .unwrap_or_default()
}

fn mover(ui: &mut Ui, form: ComponentId, p: PointF) {
    ui.pointer_move(
        form,
        PointerEvent {
            position: p,
            ..Default::default()
        },
    );
    ui.process_posted();
}

/// O clique (descer e subir) em `p`, como a pessoa faria, na janela já pintada: o `Markdown` sabe
/// onde está cada trecho pelo layout da pintura (a pessoa só clica no que viu).
fn clicar_em(ui: &mut Ui, form: ComponentId, p: PointF) {
    clicar_com(ui, form, p, PointerButton::Primary);
}

fn clicar_com(ui: &mut Ui, form: ComponentId, p: PointF, button: PointerButton) {
    ui.paint(form, &mut RecordingCanvas::new(None));
    let evento = PointerEvent {
        position: p,
        button,
        click_count: 1,
        ..Default::default()
    };
    ui.pointer_down(form, evento);
    ui.pointer_up(form, evento);
    ui.process_posted();
}

fn lugar(ui: &Ui, id: ComponentId) -> RectF {
    ui.absolute_rect(id).expect("o controle tem lugar")
}

/// O texto da bolha (de outra pessoa ou minha) da linha `indice`, à mostra.
fn texto_da_bolha(ui: &Ui, c: &FrmChatComponents, indice: usize) -> Option<(ComponentId, String)> {
    let lista = c.lstMensagens.id;
    [c.mdTextoOutro.id, c.mdTextoPropria.id].into_iter().find_map(|modelo| {
        let md = VirtualList::part(ui, lista, indice, modelo)?;
        let visivel = ui.control(md).is_some_and(|cb| cb.visible())
            && ui
                .parent(md)
                .and_then(|bolha| ui.control(bolha))
                .is_some_and(|cb| cb.visible());
        visivel.then(|| (md, Markdown { id: md }.text(ui)))
    })
}

/// O que o mouse achou ao passar pelo texto `md`, linha por linha, da esquerda para a direita: o
/// primeiro ponto de cada menção (pelo endereço) e os contatos dos cartões que abriram.
struct Passada {
    mencoes: Vec<(String, PointF, Option<i64>)>,
    cartoes: Vec<i64>,
}

fn passar_o_mouse(ui: &mut Ui, form: ComponentId, c: &FrmChatComponents, md: ComponentId) -> Passada {
    let r = lugar(ui, md);
    let mut passada = Passada {
        mencoes: Vec::new(),
        cartoes: Vec::new(),
    };
    let mut y = r.y + 4.0;
    while y < r.y + r.height {
        let mut x = r.x + 1.0;
        while x < r.x + r.width {
            let p = PointF::new(x, y);
            mover(ui, form, p);
            let aberto = mencoes::cartao_aberto(ui, c);
            if let Some(id) = aberto {
                passada.cartoes.push(id);
            }
            let local = PointF::new(x - r.x, y - r.y);
            if let Some((endereco, _)) = mencoes::mencao_no_ponto(ui, md, local)
                && !passada.mencoes.iter().any(|(e, ..)| *e == endereco)
            {
                passada.mencoes.push((endereco, p, aberto));
            }
            x += 3.0;
        }
        y += 6.0;
    }
    passada
}

#[test]
fn o_arroba_abre_ate_seis_contatos_o_digitado_filtra_e_o_esc_fecha() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_a_janela(ui, &cenario.nucleo, DIRETA);
    let janela = principal(ui);

    digitar(ui, janela, &c, "Oi ");
    assert!(sugeridas(ui, &c).is_empty(), "sem o @, sem lista");
    digitar(ui, janela, &c, "@");
    assert!(
        esperar(ui, |ui| sugeridas(ui, &c).len() == 6),
        "até seis contatos: {:?}",
        sugeridas(ui, &c)
    );
    let seis = sugeridas(ui, &c);
    assert!(!seis.iter().any(|n| n == "Ana Souza"), "eu fico de fora: {seis:?}");
    assert_eq!(seis[0], "Bruno Lima", "na ordem dos contatos: {seis:?}");

    // O login também vale (a Eduarda é "duda").
    digitar(ui, janela, &c, "duda");
    assert!(
        esperar(ui, |ui| sugeridas(ui, &c) == ["Eduarda Melo"]),
        "pelo login: {:?}",
        sugeridas(ui, &c)
    );
    digitar(ui, janela, &c, "x");
    assert!(esperar(ui, |ui| sugeridas(ui, &c).is_empty()), "nenhum: a lista some");
    tecla(ui, janela, Key::Backspace);
    assert!(
        esperar(ui, |ui| sugeridas(ui, &c) == ["Eduarda Melo"]),
        "de volta: {:?}",
        sugeridas(ui, &c)
    );

    tecla(ui, janela, Key::Escape);
    sossegar(ui);
    assert!(sugeridas(ui, &c).is_empty(), "o Esc fecha a lista");
    assert_eq!(c.memMensagem.text(ui), "Oi @duda", "o texto fica como estava");
    assert_eq!(destaque(ui, &c), "", "nada escolhido, nada destacado");

    // O "@" no meio de uma palavra (um e-mail) não abre.
    digitar(ui, janela, &c, " ana");
    digitar(ui, janela, &c, "@");
    digitar(ui, janela, &c, "b");
    sossegar(ui);
    assert!(sugeridas(ui, &c).is_empty(), "o @ do e-mail não abre a lista");
    assert!(cenario.servidor.enviados().is_empty(), "nada foi enviado");
}

#[test]
fn enter_e_tab_escolhem_e_o_envio_leva_cada_mencao_com_o_id() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_a_janela(ui, &cenario.nucleo, DIRETA);
    let janela = principal(ui);

    digitar(ui, janela, &c, "Oi ");
    digitar(ui, janela, &c, "@");
    digitar(ui, janela, &c, "car");
    assert!(esperar(ui, |ui| sugeridas(ui, &c) == ["Carla Dias"]), "a Carla");
    tecla(ui, janela, Key::Enter);
    assert!(
        esperar(ui, |ui| c.memMensagem.text(ui) == "Oi @Carla Dias "),
        "a escolhida no campo: {:?}",
        c.memMensagem.text(ui)
    );
    assert!(sugeridas(ui, &c).is_empty(), "a lista fecha");
    assert_eq!(destaque(ui, &c), "@Carla Dias", "a escolhida fica destacada");
    sossegar(ui);
    assert!(cenario.servidor.enviados().is_empty(), "o Enter escolheu, não enviou");

    digitar(ui, janela, &c, "e ");
    digitar(ui, janela, &c, "@");
    digitar(ui, janela, &c, "bru");
    assert!(esperar(ui, |ui| sugeridas(ui, &c) == ["Bruno Lima"]), "o Bruno");
    tecla(ui, janela, Key::Tab);
    assert!(
        esperar(ui, |ui| c.memMensagem.text(ui) == "Oi @Carla Dias e @Bruno Lima "),
        "o Tab também escolhe: {:?}",
        c.memMensagem.text(ui)
    );
    let palavras = destaque(ui, &c);
    assert!(
        palavras.split(';').any(|p| p == "@Carla Dias") && palavras.split(';').any(|p| p == "@Bruno Lima"),
        "as duas destacadas: {palavras:?}"
    );

    digitar(ui, janela, &c, "tudo bem?");
    tecla(ui, janela, Key::Enter);
    assert!(
        esperar(ui, |_| cenario.servidor.enviados().len() == 1),
        "a mensagem foi"
    );
    assert_eq!(
        cenario.servidor.enviados(),
        ["Oi @[Carla Dias](9) e @[Bruno Lima](8) tudo bem?"],
        "cada menção com o id, como o web"
    );
    assert!(
        esperar(ui, |ui| c.memMensagem.text(ui).is_empty()
            && destaque(ui, &c).is_empty()),
        "o campo e o destaque esvaziam"
    );
    // A minha aparece com as menções como trecho da bolha.
    assert!(
        esperar(ui, |ui| {
            VirtualList::visible(ui, c.lstMensagens.id)
                .into_iter()
                .filter_map(|i| texto_da_bolha(ui, &c, i))
                .any(|(_, texto)| texto.contains("(mention:9)") && texto.contains("(mention:8)"))
        }),
        "a minha com as menções"
    );
}

/// Com a faixa do "Responder" (7.4), o Esc com a lista do "@" aberta fecha só a lista; o seguinte
/// tira a faixa, como antes.
#[test]
fn o_esc_da_lista_nao_cancela_a_resposta() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_a_janela(ui, &cenario.nucleo, DIRETA);
    let janela = principal(ui);
    let (md, _) = texto_da_bolha(ui, &c, 0).expect("a bolha do Bruno");
    let bolha = lugar(ui, md);
    clicar_com(
        ui,
        janela,
        PointF::new(bolha.x + bolha.width / 2.0, bolha.y + bolha.height / 2.0),
        PointerButton::Secondary,
    );
    assert!(
        esperar(ui, |ui| Popover::is_open(ui, c.popAcoesMensagem.id)),
        "o menu da mensagem abre"
    );
    assert!(ui.click(c.btnResponderMensagem.id), "o clique no Responder");
    assert!(
        esperar(ui, |ui| c.pnlRespondendoMensagem.visible(ui)),
        "a faixa da citação"
    );

    digitar(ui, janela, &c, "@");
    assert!(esperar(ui, |ui| !sugeridas(ui, &c).is_empty()), "a lista abre");
    tecla(ui, janela, Key::Escape);
    sossegar(ui);
    assert!(sugeridas(ui, &c).is_empty(), "o Esc fecha a lista");
    assert!(c.pnlRespondendoMensagem.visible(ui), "e a faixa fica");
    tecla(ui, janela, Key::Escape);
    assert!(
        esperar(ui, |ui| !c.pnlRespondendoMensagem.visible(ui)),
        "o Esc seguinte tira a faixa"
    );
}

#[test]
fn a_mencao_que_deixa_de_estar_inteira_no_campo_vai_como_texto() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_a_janela(ui, &cenario.nucleo, DIRETA);
    let janela = principal(ui);

    digitar(ui, janela, &c, "@");
    digitar(ui, janela, &c, "carla");
    assert!(esperar(ui, |ui| sugeridas(ui, &c) == ["Carla Dias"]), "a Carla");
    tecla(ui, janela, Key::Enter);
    assert!(esperar(ui, |ui| destaque(ui, &c) == "@Carla Dias"), "escolhida");
    // Apaga o espaço e o "s": a menção deixa de estar inteira e sai do destaque.
    tecla(ui, janela, Key::Backspace);
    tecla(ui, janela, Key::Backspace);
    assert!(
        esperar(ui, |ui| c.memMensagem.text(ui) == "@Carla Dia"
            && destaque(ui, &c).is_empty()),
        "fora do destaque: {:?}",
        destaque(ui, &c)
    );
    // Escrita de novo à mão, é texto (como o web: a menção é a escolhida na lista).
    digitar(ui, janela, &c, "s!");
    sossegar(ui);
    assert_eq!(destaque(ui, &c), "", "à mão não vira menção");
    tecla(ui, janela, Key::Enter);
    assert!(
        esperar(ui, |_| cenario.servidor.enviados().len() == 1),
        "a mensagem foi"
    );
    assert_eq!(cenario.servidor.enviados(), ["@Carla Dias!"], "como texto");
}

#[test]
fn o_mouse_na_mencao_de_um_contato_mostra_o_cartao_e_o_clique_abre_a_direta() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_a_janela(ui, &cenario.nucleo, GRUPO);
    let janela = principal(ui);
    let (md, texto) = texto_da_bolha(ui, &c, 0).expect("a bolha da Carla");
    assert!(
        texto.contains("(mention:8)") && texto.contains("(mention:7)"),
        "as duas menções na bolha: {texto:?}"
    );

    let passada = passar_o_mouse(ui, janela, &c, md);
    let ponto = |endereco: &str| {
        passada
            .mencoes
            .iter()
            .find(|(e, ..)| e == endereco)
            .map(|(_, p, aberto)| (*p, *aberto))
    };
    let (no_bruno, cartao_do_bruno) = ponto("mention:8").expect("o mouse passou pela menção do Bruno");
    let (na_minha, cartao_da_minha) = ponto("mention:7").expect("o mouse passou pela minha menção");
    assert_eq!(cartao_do_bruno, Some(BRUNO), "o cartão do Bruno sobre a menção dele");
    assert_eq!(cartao_da_minha, None, "a minha não tem cartão");
    assert!(
        passada.cartoes.iter().all(|&id| id == BRUNO),
        "só o cartão do Bruno abriu: {:?}",
        passada.cartoes
    );

    // De volta à menção do Bruno: o cartão com o nome, dentro das mensagens e fora da menção.
    mover(ui, janela, no_bruno);
    assert_eq!(mencoes::cartao_aberto(ui, &c), Some(BRUNO));
    assert_eq!(mencoes::nome_no_cartao(ui, &c), "Bruno Lima");
    ui.update_layout();
    let cartao = lugar(ui, c.pnlCartaoMencao.id);
    let area = lugar(ui, c.lytDicaReacoes.id);
    assert!(
        cartao.x >= area.x && cartao.right() <= area.right() && cartao.y >= area.y && cartao.bottom() <= area.bottom(),
        "o cartão dentro das mensagens: {cartao:?} em {area:?}"
    );
    assert!(!cartao.contains(no_bruno), "o cartão não cobre a menção");

    // O mouse vai para o campo: o cartão some.
    let campo = lugar(ui, c.memMensagem.id);
    mover(ui, janela, PointF::new(campo.x + 20.0, campo.y + campo.height / 2.0));
    assert_eq!(mencoes::cartao_aberto(ui, &c), None, "fora do texto, sem cartão");
    assert!(!c.pnlCartaoMencao.visible(ui));

    // O clique na minha não faz nada; o na do Bruno abre a direta com ele.
    clicar_em(ui, janela, na_minha);
    sossegar(ui);
    assert_eq!(chat::aberto(ui).map(|(_, id)| id), Some(GRUPO), "a minha não abre nada");
    clicar_em(ui, janela, no_bruno);
    assert!(
        esperar(ui, |ui| chat::aberto(ui).map(|(_, id)| id) == Some(DIRETA)),
        "a direta com o Bruno abre"
    );
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    assert_eq!(mencoes::cartao_aberto(ui, &c), None, "o cartão não vai junto");
}

/// A pasta das fotos: `CONVERSA_FOTOS` ou `target/fotos` na raiz do *workspace*.
fn pasta_das_fotos() -> std::path::PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// As fotos das menções, desenhadas pelo renderizador da janela, fora da tela, com os servidores
/// falsos (para a comparação visual, 👤): a lista do "@", a escolhida destacada no campo, a minha
/// com as menções na bolha e o cartão sobre a menção do Bruno. Não roda com os outros testes:
/// `cargo test -p conversa --test mencoes fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_das_mencoes() {
    let cenario = cenario();
    let mut h = conversa::app_com(cenario.nucleo.clone())
        .expect("o app abre")
        .headless();
    let janela = principal(&h.ui);
    let c = abrir(&mut h.ui, &cenario.nucleo, DIRETA);
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    let foto = |h: &mut aylis::headless::Headless, nome: &str| {
        for _ in 0..20 {
            h.ui.process_posted();
            h.settle();
            std::thread::sleep(Duration::from_millis(5));
        }
        let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
        std::fs::write(fotos.join(nome), png).expect("a foto gravada");
    };
    digitar(&mut h.ui, janela, &c, "Oi ");
    digitar(&mut h.ui, janela, &c, "@");
    assert!(esperar(&mut h.ui, |ui| sugeridas(ui, &c).len() == 6));
    foto(&mut h, "mencoes-lista.png");
    digitar(&mut h.ui, janela, &c, "car");
    assert!(esperar(&mut h.ui, |ui| sugeridas(ui, &c) == ["Carla Dias"]));
    tecla(&mut h.ui, janela, Key::Enter);
    digitar(&mut h.ui, janela, &c, "e o ");
    digitar(&mut h.ui, janela, &c, "@");
    digitar(&mut h.ui, janela, &c, "bru");
    assert!(esperar(&mut h.ui, |ui| sugeridas(ui, &c) == ["Bruno Lima"]));
    tecla(&mut h.ui, janela, Key::Enter);
    digitar(&mut h.ui, janela, &c, "vêm amanhã?");
    foto(&mut h, "mencoes-no-campo.png");
    tecla(&mut h.ui, janela, Key::Enter);
    assert!(esperar(&mut h.ui, |_| cenario.servidor.enviados().len() == 1));
    foto(&mut h, "mencoes-na-bolha.png");

    let c = abrir(&mut h.ui, &cenario.nucleo, GRUPO);
    let (md, _) = texto_da_bolha(&h.ui, &c, 0).expect("a bolha da Carla");
    let passada = passar_o_mouse(&mut h.ui, janela, &c, md);
    let (no_bruno, _) = passada
        .mencoes
        .iter()
        .find(|(e, ..)| e == "mention:8")
        .map(|(_, p, aberto)| (*p, *aberto))
        .expect("a menção do Bruno");
    mover(&mut h.ui, janela, no_bruno);
    assert_eq!(mencoes::cartao_aberto(&h.ui, &c), Some(BRUNO));
    foto(&mut h, "mencoes-cartao.png");
}
