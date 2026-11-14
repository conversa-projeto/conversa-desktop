//! Teste da 3.20 (`TODO.md`, FC-313, MSG-14; W `BolhaEmoji.vue` e o `MensagemStatus` com a
//! variante `emoji`, K `BolhaEmoji` do `Bolhas.kt`): a mensagem só de emojis no chat, sem janela de
//! verdade, com o banco em memória e o servidor e o socket falsos (nada sai da máquina).
//!
//! - a só de emojis fica sem o fundo da bolha, com o texto grande (na fonte de emoji do Windows) e
//!   a hora embaixo, numa pílula da cor da bolha do lado, no lado de quem mandou;
//! - a minha leva a coluna do status, como as outras;
//! - o emoji com texto fica na bolha de sempre.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::pages::{Op, RecordingCanvas};
use aylis::core::{Color, ComponentId, RectF, TextStyle, Ui};
use conversa::generated::{FrmChatComponents, Icon, Label, Panel};
use conversa::telas::chat::ligacao as chat;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-dos-emojis";
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// A Ana, a conta da sessão.
const EU: i64 = 7;

/// As mensagens da direta, da mais antiga à mais nova.
const DO_BRUNO: &str = "😀👍";
const MINHA: &str = "❤️";
const COM_TEXTO: &str = "Oi 😀";
const BANDEIRA: &str = "🇧🇷🎉🎉";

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

fn mensagem(id: i64, remetente: (i64, &str), segundo: u32, texto: &str) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "remetente_id": remetente.0,
        "remetente": remetente.1,
        "conversa_id": DIRETA,
        "inserida": format!("2026-11-13T14:00:{segundo:02}.000Z"),
        "recebida": true,
        "visualizada": true,
        "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": texto}],
    })
}

/// O servidor falso: a lista da *fixture*, os contatos e a direta com as quatro mensagens.
async fn servidor() -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    let contatos = r#"[
        {"id":7,"nome":"Ana Souza","login":"ana.souza"},
        {"id":8,"nome":"Bruno Lima","login":"bruno"}
    ]"#;
    let bruno = (8, "Bruno");
    let ana = (EU, "Ana");
    let mensagens = serde_json::Value::Array(vec![
        mensagem(1, bruno, 1, DO_BRUNO),
        mensagem(2, ana, 2, MINHA),
        mensagem(3, bruno, 3, COM_TEXTO),
        mensagem(4, ana, 4, BANDEIRA),
    ])
    .to_string();
    http.despachar(move |r| match (r.metodo.as_str(), r.caminho()) {
        ("GET", "/api/mensagens") if r.parametro("conversa").as_deref() == Some("42") => {
            Some(RespostaFalsa::json(200, &mensagens))
        }
        ("GET", "/api/mensagens") => Some(RespostaFalsa::json(200, "[]")),
        ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
        ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
        ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
        _ => sincronizacao_vazia(r),
    });
    http
}

/// O núcleo com o banco em memória, o servidor e o socket falsos e a sessão da Ana (7).
fn nucleo_na_conta(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    servidor: &ServidorHttpFalso,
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
    let config = ServerConfig::a_partir_de(&servidor.url("/")).expect("endereço");
    nucleo.servidor().salvar(config).expect("servidor");
    servidor.responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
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

/// O chat da direta aberto, com as quatro mensagens na lista.
fn abrir_o_chat(ui: &mut Ui, nucleo: &Nucleo) -> FrmChatComponents {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(esperar(ui, |ui| c.lstMensagens.item_count(ui) == 4), "as mensagens");
    c
}

fn parte(ui: &Ui, c: &FrmChatComponents, indice: usize, modelo: ComponentId) -> ComponentId {
    VirtualList::part(ui, c.lstMensagens.id, indice, modelo).expect("a linha está à vista")
}

fn a_mostra(ui: &Ui, c: &FrmChatComponents, indice: usize, modelo: ComponentId) -> bool {
    Panel {
        id: parte(ui, c, indice, modelo),
    }
    .visible(ui)
}

fn lugar(ui: &Ui, id: ComponentId) -> RectF {
    ui.absolute_rect(id).expect("o controle tem lugar")
}

fn texto(ui: &Ui, c: &FrmChatComponents, indice: usize, modelo: ComponentId) -> String {
    Label {
        id: parte(ui, c, indice, modelo),
    }
    .text(ui)
}

/// As peças da bolha de emojis de um lado, na linha do item `indice`: a bolha, o texto, a pílula
/// e a hora.
fn emoji(ui: &Ui, c: &FrmChatComponents, indice: usize, minha: bool) -> [ComponentId; 4] {
    let modelos = if minha {
        [
            c.pnlEmojiPropria.id,
            c.lblEmojiPropria.id,
            c.pnlHoraEmojiPropria.id,
            c.lblHoraEmojiPropria.id,
        ]
    } else {
        [
            c.pnlEmojiOutro.id,
            c.lblEmojiOutro.id,
            c.pnlHoraEmojiOutro.id,
            c.lblHoraEmojiOutro.id,
        ]
    };
    modelos.map(|m| parte(ui, c, indice, m))
}

/// Os fundos pintados no lugar exato de `alvo` (a cor de cada um), na janela inteira.
fn fundos(ui: &mut Ui, alvo: RectF) -> Vec<Color> {
    let mut canvas = RecordingCanvas::new(None);
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.paint(principal, &mut canvas);
    let perto = |a: f32, b: f32| (a - b).abs() < 0.5;
    canvas
        .ops
        .iter()
        .filter_map(|op| match op {
            Op::FillRect { rect, color, .. }
                if !color.is_transparent()
                    && perto(rect.x, alvo.x)
                    && perto(rect.y, alvo.y)
                    && perto(rect.width, alvo.width)
                    && perto(rect.height, alvo.height) =>
            {
                Some(*color)
            }
            _ => None,
        })
        .collect()
}

/// A família e o tamanho da fonte com que `texto` foi desenhado na janela, se foi.
fn fonte_desenhada(ui: &mut Ui, texto: &str) -> Option<(String, f32)> {
    let mut canvas = RecordingCanvas::new(None);
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.paint(principal, &mut canvas);
    canvas.ops.iter().find_map(|op| match op {
        Op::Text { text, style, .. } if text == texto => Some((style.font.family.clone(), style.font.size)),
        _ => None,
    })
}

/// A hora `hh:mm`.
fn eh_hora(texto: &str) -> bool {
    let b = texto.as_bytes();
    b.len() == 5 && b[2] == b':' && [0, 1, 3, 4].iter().all(|&i| b[i].is_ascii_digit())
}

#[test]
fn a_mensagem_so_de_emojis_fica_grande_sem_fundo_e_com_a_hora_na_pilula() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &nucleo);
    let linha = lugar(ui, c.lstMensagens.id);

    // A do Bruno: só a bolha de emojis à mostra, do lado esquerdo.
    assert!(a_mostra(ui, &c, 0, c.pnlEmojiOutro.id), "a bolha de emojis");
    assert!(!a_mostra(ui, &c, 0, c.pnlBolhaOutro.id), "sem a bolha de texto");
    let [bolha, rotulo, pilula, hora] = emoji(ui, &c, 0, false);
    assert_eq!(texto(ui, &c, 0, c.lblEmojiOutro.id), DO_BRUNO);
    let hora_do_bruno = texto(ui, &c, 0, c.lblHoraEmojiOutro.id);
    assert!(eh_hora(&hora_do_bruno), "a hora: {hora_do_bruno:?}");
    let (b, r, p) = (lugar(ui, bolha), lugar(ui, rotulo), lugar(ui, pilula));
    assert!(b.x < linha.x + linha.width / 2.0, "do lado do outro");
    // O texto grande, numa linha só (a bolha na largura dele): a linha do `leading-tight` do web
    // em 36, 1,25 vez o tamanho.
    assert!((r.height - 45.0).abs() <= 1.5, "uma linha de 45: {}", r.height);
    // A hora embaixo do texto, na pílula, do lado de quem mandou; a pílula do tamanho da hora.
    assert!(p.y >= r.y + r.height, "a pílula embaixo");
    assert!((p.x - b.x).abs() < 0.5, "a pílula à esquerda");
    // A pílula justa na hora: o texto medido mais o recuo dos lados (8 + 8), com a folga do
    // arredondamento.
    let medida = ui
        .measure_text(
            &hora_do_bruno,
            &TextStyle {
                font: ui.font_of(hora),
                ..TextStyle::default()
            },
        )
        .width;
    assert!(
        p.width >= medida + 16.0 && p.width <= medida + 16.0 + 3.0,
        "a pílula na largura da hora: {} para {medida}",
        p.width
    );
    // A bolha na largura do conteúdo, e não na da linha.
    assert!(b.width < linha.width / 2.0, "a bolha estreita: {}", b.width);
    assert!(b.width + 0.5 >= p.width, "a pílula dentro da bolha");
    // Sem o fundo da bolha; a pílula com o dela.
    assert!(fundos(ui, b).is_empty(), "a bolha sem fundo");
    assert_eq!(fundos(ui, p).len(), 1, "a pílula com fundo");
    // Desenhado grande e na fonte de emoji do Windows: com a fonte do tema, a troca de fonte do
    // DirectWrite não olha o FE0F, e o ❤️ sai preto (IR-45).
    let de_emoji = Some(("Segoe UI Emoji".to_owned(), 36.0));
    assert_eq!(fonte_desenhada(ui, DO_BRUNO), de_emoji, "o texto da bolha");
    assert_eq!(fonte_desenhada(ui, MINHA), de_emoji, "o coração com o FE0F");

    // A minha: do lado direito, com a coluna do status, e a pílula à direita.
    assert!(a_mostra(ui, &c, 1, c.pnlEmojiPropria.id), "a minha de emojis");
    assert!(!a_mostra(ui, &c, 1, c.pnlBolhaPropria.id), "sem a minha de texto");
    assert_eq!(texto(ui, &c, 1, c.lblEmojiPropria.id), MINHA);
    let [bolha, _, pilula, hora] = emoji(ui, &c, 1, true);
    let (b, p) = (lugar(ui, bolha), lugar(ui, pilula));
    assert!(b.x > linha.x + linha.width / 2.0, "do lado meu");
    assert!((p.x + p.width - (b.x + b.width)).abs() < 0.5, "a pílula à direita");
    // Um emoji só: a bolha ainda leva a pílula inteira.
    assert!(
        b.width + 0.5 >= p.width,
        "a pílula dentro da bolha: {} e {}",
        b.width,
        p.width
    );
    assert!(eh_hora(&Label { id: hora }.text(ui)));
    let status = [c.icoEnviada.id, c.icoEntregue.id, c.icoLida.id]
        .into_iter()
        .map(|m| parte(ui, &c, 1, m))
        .find(|&id| Icon { id }.visible(ui))
        .expect("o ícone do status da minha");
    assert!(lugar(ui, status).x >= b.x + b.width, "o status à direita da bolha");

    // O emoji com texto fica na bolha de sempre.
    assert!(a_mostra(ui, &c, 2, c.pnlBolhaOutro.id), "a bolha de texto");
    assert!(!a_mostra(ui, &c, 2, c.pnlEmojiOutro.id), "sem a de emojis");

    // A bandeira e o mesmo emoji repetido contam como emojis.
    assert!(a_mostra(ui, &c, 3, c.pnlEmojiPropria.id), "a bandeira");
    assert_eq!(texto(ui, &c, 3, c.lblEmojiPropria.id), BANDEIRA);
}

/// A pasta das fotos: `CONVERSA_FOTOS` ou `target/fotos` na raiz do *workspace*.
fn pasta_das_fotos() -> std::path::PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// A foto do chat com as bolhas de emojis, desenhada pelo renderizador da janela, fora da tela,
/// com os servidores falsos (para a comparação visual, 👤). Não roda com os outros testes:
/// `cargo test -p conversa --test emojis_no_chat fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_dos_emojis() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    let c = abrir_o_chat(&mut h.ui, &nucleo);
    assert!(a_mostra(&h.ui, &c, 0, c.pnlEmojiOutro.id), "a bolha de emojis");
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    for _ in 0..20 {
        h.ui.process_posted();
        h.settle();
        std::thread::sleep(Duration::from_millis(5));
    }
    let _ = h.render_png();
    h.advance(1.0);
    let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
    std::fs::write(fotos.join("chat-emojis.png"), png).expect("a foto gravada");
}
