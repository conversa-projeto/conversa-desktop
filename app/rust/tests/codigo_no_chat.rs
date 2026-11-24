//! Teste da 7.14 (`TODO.md`, FC-510, MSG-15; W `MessageContent.vue`, `utils/codeBlocks.ts` e
//! `composables/useMarkdown.ts`, K `BlocoCodigo.kt`): o bloco de código na bolha, sem janela de
//! verdade, com o banco em memória e o servidor e o socket falsos (nada sai da máquina).
//!
//! - o bloco do web (` ```js `) vai cercado no `Markdown` da bolha, com a linguagem numa linha
//!   acima (o cabeçalho do web, IR-86), e sai com o realce: a palavra reservada numa cor, o
//!   comentário noutra;
//! - a mensagem só de código é o bloco (e o sem linguagem, "code");
//! - o ` ```md ` vai formatado, sem menção de mentira.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::pages::{Op, RecordingCanvas};
use aylis::core::{Color, ComponentId, Ui};
use conversa::generated::{FrmChatComponents, Markdown, Panel};
use conversa::telas::chat::ligacao as chat;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-do-codigo";
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// A Ana, a conta da sessão.
const EU: i64 = 7;

/// As mensagens da direta, da mais antiga à mais nova (o bloco como o web manda).
const DO_BRUNO: &str = "Olha:\n```js\nconst a = 1; // um\n```\nfim";
const MINHA: &str = "```sql\nselect 1\n```";
const MARKDOWN: &str = "```md\n# Título\n- [Ana](mention:7) e **negrito**\n```";
const SEM_LINGUAGEM: &str = "```\nx < y\n```";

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
        "inserida": format!("2026-11-24T14:00:{segundo:02}.000Z"),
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
        mensagem(3, bruno, 3, MARKDOWN),
        mensagem(4, bruno, 4, SEM_LINGUAGEM),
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

/// O Markdown do texto da bolha do item `indice`.
fn markdown(ui: &Ui, c: &FrmChatComponents, indice: usize, minha: bool) -> String {
    let modelo = if minha { c.mdTextoPropria.id } else { c.mdTextoOutro.id };
    Markdown {
        id: parte(ui, c, indice, modelo),
    }
    .text(ui)
}

/// A cor com que `texto` foi desenhado na janela, se foi (o primeiro trecho igual).
fn cor_desenhada(ui: &mut Ui, texto: impl Fn(&str) -> bool) -> Option<Color> {
    let mut canvas = RecordingCanvas::new(None);
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.paint(principal, &mut canvas);
    canvas.ops.iter().find_map(|op| match op {
        Op::Text { text, style, .. } if texto(text) => Some(style.color),
        _ => None,
    })
}

#[test]
fn o_bloco_do_web_vai_cercado_com_a_linguagem_acima_e_sai_com_o_realce() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &nucleo);

    // O texto em volta, escapado (W1); o bloco cercado, com a linguagem em itálico acima.
    assert_eq!(
        markdown(ui, &c, 0, false),
        "Olha\\:\n\n*js*\n\n```js\nconst a = 1; // um\n```\n\nfim"
    );
    // A bolha cabe o bloco (a largura mínima dele, para o "Copiar" do canto).
    let bolha = Panel {
        id: parte(ui, &c, 0, c.pnlBolhaOutro.id),
    };
    assert!(bolha.visible(ui), "a bolha de texto");
    assert!(bolha.width(ui) >= 180.0, "a largura da bolha: {}", bolha.width(ui));
    // O realce do Aylis: a palavra reservada e o comentário em cores diferentes.
    for _ in 0..5 {
        ui.process_posted();
        ui.update_layout();
    }
    let palavra = cor_desenhada(ui, |t| t == "const").expect("o \"const\" desenhado sozinho");
    let comentario = cor_desenhada(ui, |t| t.starts_with("// um")).expect("o comentário desenhado");
    assert_ne!(palavra, comentario, "o realce");
}

#[test]
fn a_mensagem_so_de_codigo_e_o_bloco_e_o_md_vai_formatado() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &nucleo);

    // A minha, só de código: o bloco, na bolha do meu lado.
    assert_eq!(markdown(ui, &c, 1, true), "*sql*\n\n```sql\nselect 1\n```");
    // O sem linguagem: "code".
    assert_eq!(markdown(ui, &c, 3, false), "*code*\n\n```\nx < y\n```");
    // O md vai como Markdown (o título e o negrito valem), sem a menção de mentira.
    let md = markdown(ui, &c, 2, false);
    assert!(md.starts_with("*md*\n\n# Título\n"), "{md:?}");
    assert!(md.contains("**negrito**"), "{md:?}");
    assert!(md.contains("(mention%3A7)"), "{md:?}");
    assert!(!md.contains("mention:"), "{md:?}");
}

fn pasta_das_fotos() -> std::path::PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// A foto do chat com os blocos de código, desenhada pelo renderizador da janela, fora da tela,
/// com os servidores falsos. Não roda com os outros testes:
/// `cargo test -p conversa --test codigo_no_chat fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_do_codigo_no_chat() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    let _c = abrir_o_chat(&mut h.ui, &nucleo);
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
    std::fs::write(fotos.join("chat-codigo.png"), png).expect("a foto gravada");
}
