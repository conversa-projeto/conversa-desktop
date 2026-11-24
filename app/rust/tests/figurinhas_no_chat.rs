//! Teste da 7.13 (`TODO.md`, FC-509, ENV-04; W `BolhaFigurinha.vue`, `FigurinhaLottie.vue` e a aba
//! "Figurinhas" do `EmojiPicker.vue`; K `Figurinhas.kt`): as figurinhas no chat, sem janela de
//! verdade, com o banco em memória e o servidor e o socket falsos (nada sai da máquina).
//!
//! - a figurinha sozinha (tipo 7) fica na bolha dela: o `Lottie` de 160 com a animação do pacote,
//!   sem fundo, e a hora embaixo, na pílula da cor da bolha do lado, no lado de quem mandou;
//! - a de um pacote antigo (que o web apagou) mostra o quadro "Figurinha", sem animação;
//! - o "+" › "Figurinha" abre o seletor com as 55 do Noto e o crédito da licença; escolher uma
//!   manda na hora o `PUT /mensagem` com o conteúdo tipo 7 `noto/<nome>`, e o seletor fecha;
//! - o Esc fecha o seletor sem mandar.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, EventArgs, Key, KeyEvent, RectF, Ui};
use conversa::generated::{FrmChatComponents, Label, Panel};
use conversa::telas::chat::figurinhas;
use conversa::telas::chat::ligacao as chat;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-das-figurinhas";
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// A Ana, a conta da sessão.
const EU: i64 = 7;

/// As figurinhas da direta, da mais antiga à mais nova.
const DO_BRUNO: &str = "noto/fogo";
const MINHA: &str = "noto/coracao";
/// De um pacote que o web apagou (`d202c06`).
const ANTIGA: &str = "basico/coracao";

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

fn figurinha(id: i64, remetente: (i64, &str), segundo: u32, nome: &str) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "remetente_id": remetente.0,
        "remetente": remetente.1,
        "conversa_id": DIRETA,
        "inserida": format!("2026-11-24T14:00:{segundo:02}.000Z"),
        "recebida": true,
        "visualizada": true,
        "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 7, "conteudo": nome}],
    })
}

/// O servidor falso: a lista da *fixture*, os contatos, a direta com as três figurinhas e o
/// `PUT /mensagem` aceito.
async fn servidor() -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    let contatos = r#"[
        {"id":7,"nome":"Ana Souza","login":"ana.souza"},
        {"id":8,"nome":"Bruno Lima","login":"bruno"}
    ]"#;
    let bruno = (8, "Bruno");
    let ana = (EU, "Ana");
    let mensagens = serde_json::Value::Array(vec![
        figurinha(1, bruno, 1, DO_BRUNO),
        figurinha(2, ana, 2, MINHA),
        figurinha(3, bruno, 3, ANTIGA),
    ])
    .to_string();
    http.despachar(move |r| match (r.metodo.as_str(), r.caminho()) {
        ("GET", "/api/mensagens") if r.parametro("conversa").as_deref() == Some("42") => {
            Some(RespostaFalsa::json(200, &mensagens))
        }
        ("GET", "/api/mensagens") => Some(RespostaFalsa::json(200, "[]")),
        ("PUT", "/api/mensagem") => Some(RespostaFalsa::json(
            200,
            r#"{"id":100,"usuario_id":7,"conversa_id":42,"inserida":"2026-11-24T14:01:00.000Z"}"#,
        )),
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

/// O chat da direta aberto, com as três figurinhas na lista.
fn abrir_o_chat(ui: &mut Ui, nucleo: &Nucleo) -> FrmChatComponents {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(esperar(ui, |ui| c.lstMensagens.item_count(ui) == 3), "as mensagens");
    c
}

fn parte(ui: &Ui, c: &FrmChatComponents, indice: usize, modelo: ComponentId) -> ComponentId {
    VirtualList::part(ui, c.lstMensagens.id, indice, modelo).expect("a linha está à vista")
}

fn a_mostra(ui: &Ui, c: &FrmChatComponents, indice: usize, modelo: ComponentId) -> bool {
    ui.control(parte(ui, c, indice, modelo)).is_some_and(|cb| cb.visible())
}

fn lugar(ui: &Ui, id: ComponentId) -> RectF {
    ui.absolute_rect(id).expect("o controle tem lugar")
}

/// O `source` e o `playing` do `Lottie` `id`.
fn lottie(ui: &Ui, id: ComponentId) -> (String, bool) {
    let l = ui.get::<aylis::vector::Lottie>(id).expect("um Lottie");
    (l.source.clone(), l.playing)
}

/// A hora `hh:mm`.
fn eh_hora(texto: &str) -> bool {
    let b = texto.as_bytes();
    b.len() == 5 && b[2] == b':' && [0, 1, 3, 4].iter().all(|&i| b[i].is_ascii_digit())
}

#[test]
fn a_figurinha_sozinha_anima_em_160_sem_fundo_com_a_hora_na_pilula() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &nucleo);
    let linha = lugar(ui, c.lstMensagens.id);
    let reduzidas = conversa_sistema::animacoes::animacoes_reduzidas();

    // A do Bruno: só a bolha da figurinha à mostra, do lado esquerdo, com a animação do pacote.
    assert!(a_mostra(ui, &c, 0, c.pnlFigurinhaOutro.id), "a bolha da figurinha");
    assert!(!a_mostra(ui, &c, 0, c.pnlBolhaOutro.id), "sem a bolha de texto");
    assert!(!a_mostra(ui, &c, 0, c.pnlEmojiOutro.id), "sem a de emojis");
    let animacao = parte(ui, &c, 0, c.lotFigurinhaOutro.id);
    assert_eq!(
        lottie(ui, animacao),
        ("assets/figurinhas/noto/fogo.json".to_owned(), !reduzidas)
    );
    assert!(!a_mostra(ui, &c, 0, c.pnlFalhaFigurinhaOutro.id), "sem o quadro");
    let (l, b) = (lugar(ui, animacao), lugar(ui, parte(ui, &c, 0, c.pnlFigurinhaOutro.id)));
    assert!(
        (l.width - 160.0).abs() < 0.5 && (l.height - 160.0).abs() < 0.5,
        "160 px: {l:?}"
    );
    assert!(b.x < linha.x + linha.width / 2.0, "do lado do outro");
    let hora = Label {
        id: parte(ui, &c, 0, c.lblHoraFigurinhaOutro.id),
    }
    .text(ui);
    assert!(eh_hora(&hora), "a hora: {hora:?}");
    let pilula = lugar(ui, parte(ui, &c, 0, c.pnlHoraFigurinhaOutro.id));
    assert!(pilula.y >= l.y + l.height, "a pílula embaixo da figurinha");

    // A minha: do lado direito.
    assert!(a_mostra(ui, &c, 1, c.pnlFigurinhaPropria.id), "a minha figurinha");
    let minha = parte(ui, &c, 1, c.lotFigurinhaPropria.id);
    assert_eq!(lottie(ui, minha).0, "assets/figurinhas/noto/coracao.json");
    assert!(lugar(ui, minha).x > linha.x + linha.width / 2.0, "do lado meu");

    // A de um pacote antigo: o quadro "Figurinha", sem animação nem arquivo.
    assert!(a_mostra(ui, &c, 2, c.pnlFigurinhaOutro.id), "a bolha da figurinha");
    assert!(a_mostra(ui, &c, 2, c.pnlFalhaFigurinhaOutro.id), "o quadro");
    assert!(!a_mostra(ui, &c, 2, c.lotFigurinhaOutro.id), "sem o Lottie");
    assert_eq!(lottie(ui, parte(ui, &c, 2, c.lotFigurinhaOutro.id)).0, "");
}

#[test]
fn o_seletor_tem_as_55_com_o_credito_e_a_escolhida_vai_na_hora_como_tipo_7() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &nucleo);

    // O "+" › "Figurinha" (com a permissão, que o servidor falso não tira).
    assert!(figurinhas::pode_mandar(ui));
    ui.fire(c.mniFigurinha.id, "on_click", &EventArgs::None);
    assert!(esperar(ui, |ui| figurinhas::aberto(ui).is_some()), "o seletor abre");
    let s = figurinhas::aberto(ui).expect("o seletor");
    assert_eq!(s.lstFigurinhas.item_count(ui), 55);
    assert_eq!(s.lblCredito.text(ui), "Animated Noto Emoji © Google, CC BY 4.0");

    // A primeira célula: o "Chorando de rir", com o nome na dica.
    let celula = VirtualList::item(ui, s.lstFigurinhas.id, 0).expect("a primeira à vista");
    let painel = ui.find_in(celula, "pnlFigurinha").expect("a célula");
    let animacao = ui.find_in(celula, "lotFigurinha").expect("o Lottie da célula");
    assert_eq!(lottie(ui, animacao).0, "assets/figurinhas/noto/chorando-de-rir.json");
    assert_eq!(Panel { id: painel }.hint(ui), "Chorando de rir");

    // Escolher: o seletor fecha, e o PUT /mensagem leva só o conteúdo tipo 7.
    ui.fire(painel, "on_click", &EventArgs::None);
    assert!(esperar(ui, |ui| figurinhas::aberto(ui).is_none()), "o seletor fecha");
    let inicio = Instant::now();
    let corpo = loop {
        ui.process_posted();
        if let Some(corpo) = servidor
            .recebidas_em("PUT", "/api/mensagem")
            .iter()
            .find_map(|r| serde_json::from_str::<serde_json::Value>(r.corpo_texto()?).ok())
        {
            break corpo;
        }
        assert!(inicio.elapsed() < PRAZO, "o PUT /mensagem");
        std::thread::sleep(Duration::from_millis(5));
    };
    assert_eq!(corpo["conversa_id"], DIRETA);
    assert_eq!(
        corpo["conteudos"],
        serde_json::json!([{"ordem": 1, "tipo": 7, "conteudo": "noto/chorando-de-rir"}])
    );
}

#[test]
fn o_esc_fecha_o_seletor_sem_mandar() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &nucleo);
    ui.fire(c.mniFigurinha.id, "on_click", &EventArgs::None);
    assert!(esperar(ui, |ui| figurinhas::aberto(ui).is_some()), "o seletor abre");
    let s = figurinhas::aberto(ui).expect("o seletor");
    let esc = KeyEvent {
        key: Key::Escape,
        ..KeyEvent::default()
    };
    ui.fire(s.form.id, "on_key_down", &EventArgs::Key(esc));
    assert!(esperar(ui, |ui| figurinhas::aberto(ui).is_none()), "o seletor fecha");
    for _ in 0..20 {
        ui.process_posted();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(servidor.recebidas_em("PUT", "/api/mensagem").is_empty(), "nada foi");
}

/// A pasta das fotos: `CONVERSA_FOTOS` ou `target/fotos` na raiz do *workspace*.
fn pasta_das_fotos() -> std::path::PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// As fotos do chat com as figurinhas e do seletor, desenhadas pelo renderizador da janela, fora
/// da tela, com os servidores falsos (a conferência de cada figurinha no `Lottie`, IR-14, 👤). Não
/// roda com os outros testes: `cargo test -p conversa --test figurinhas_no_chat fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_das_figurinhas() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    let c = abrir_o_chat(&mut h.ui, &nucleo);
    assert!(a_mostra(&h.ui, &c, 0, c.pnlFigurinhaOutro.id), "a bolha da figurinha");
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    let assentar = |h: &mut aylis::headless::Headless| {
        for _ in 0..20 {
            h.ui.process_posted();
            h.settle();
            std::thread::sleep(Duration::from_millis(5));
        }
        let _ = h.render_png();
        h.advance(1.0);
    };
    assentar(&mut h);
    let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
    std::fs::write(fotos.join("chat-figurinhas.png"), png).expect("a foto gravada");

    // O seletor aberto, com a grade e o crédito.
    h.ui.fire(c.mniFigurinha.id, "on_click", &EventArgs::None);
    assert!(
        esperar(&mut h.ui, |ui| figurinhas::aberto(ui).is_some()),
        "o seletor abre"
    );
    assentar(&mut h);
    let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
    std::fs::write(fotos.join("seletor-de-figurinhas.png"), png).expect("a foto gravada");
}
