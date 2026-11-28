//! Teste da 7.14 (`TODO.md`, FC-510, MSG-15; W `MessageContent.vue`, `utils/codeBlocks.ts` e
//! `composables/useMarkdown.ts`, K `BlocoCodigo.kt`): o bloco de código na bolha, sem janela de
//! verdade, com o banco em memória e o servidor e o socket falsos (nada sai da máquina).
//!
//! - o bloco do web (` ```js `) vai cercado no `Markdown` da bolha, com a faixa da linguagem e do
//!   "Copiar" (o `code_header`, IR-86), e sai com o realce: a palavra reservada numa cor, o
//!   comentário noutra; o html também (IR-87);
//! - a mensagem só de código é o bloco (e o sem linguagem, "code");
//! - o ` ```md ` vai cercado, e a prévia formatada é do `Markdown` (o `code_previews`);
//! - o bloco longo fica recolhido em 240, e o "Expandir código"/"Recolher código" abre e fecha;
//! - o ` ```csv ` aparece como tabela (7.32, MSG-26), e o "Código" mostra os dados como vieram;
//! - o ` ```mermaid ` aparece desenhado (9.9, ANX-08, IR-10), e o que o Aylis não entende fica
//!   só como código.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::pages::{Op, RecordingCanvas};
use aylis::core::{Color, ComponentId, PointF, PointerEvent, PropValue, RectF, Ui};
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
    let bruno = (8, "Bruno");
    let ana = (EU, "Ana");
    servidor_com(vec![
        mensagem(1, bruno, 1, DO_BRUNO),
        mensagem(2, ana, 2, MINHA),
        mensagem(3, bruno, 3, MARKDOWN),
        mensagem(4, bruno, 4, SEM_LINGUAGEM),
    ])
    .await
}

/// O servidor falso com a direta com as `mensagens`.
async fn servidor_com(mensagens: Vec<serde_json::Value>) -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    let contatos = r#"[
        {"id":7,"nome":"Ana Souza","login":"ana.souza"},
        {"id":8,"nome":"Bruno Lima","login":"bruno"}
    ]"#;
    let mensagens = serde_json::Value::Array(mensagens).to_string();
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
    abrir_o_chat_com(ui, nucleo, 4)
}

/// O chat da direta aberto, com `quantas` mensagens na lista.
fn abrir_o_chat_com(ui: &mut Ui, nucleo: &Nucleo, quantas: usize) -> FrmChatComponents {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(
        esperar(ui, |ui| usize::try_from(c.lstMensagens.item_count(ui)) == Ok(quantas)),
        "as mensagens"
    );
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

    // O texto em volta, escapado (W1); o bloco cercado, e a faixa dele é do `Markdown` (IR-86).
    assert_eq!(
        markdown(ui, &c, 0, false),
        "Olha\\:\n\n```js\nconst a = 1; // um\n```\n\nfim"
    );
    let texto = parte(ui, &c, 0, c.mdTextoOutro.id);
    assert!(
        matches!(ui.get_prop(texto, "code_header"), Ok(PropValue::Bool(true))),
        "a faixa dos blocos ligada no form"
    );
    assert!(
        matches!(ui.get_prop(texto, "code_max_height"), Ok(PropValue::Float(h)) if h == 240.0),
        "o recolher em 240 (o max-h-60 do web)"
    );
    // A bolha cabe o bloco (a largura mínima dele, para a faixa de cima).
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
    // A faixa de cima: a linguagem e o "Copiar", desenhados.
    assert!(cor_desenhada(ui, |t| t == "js").is_some(), "a linguagem na faixa");
    assert!(cor_desenhada(ui, |t| t == "Copiar").is_some(), "o Copiar na faixa");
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
    assert_eq!(markdown(ui, &c, 1, true), "```sql\nselect 1\n```");
    // O sem linguagem: o bloco; a faixa diz "code".
    assert_eq!(markdown(ui, &c, 3, false), "```\nx < y\n```");
    // O md vai cercado, como foi escrito (o "Copiar" copia o original); a prévia formatada e sem
    // a menção de mentira é do `Markdown` (o `code_previews`; o teste dela é o da `ligacao`).
    assert_eq!(markdown(ui, &c, 2, false), MARKDOWN);
    let md = parte(ui, &c, 2, c.mdTextoOutro.id);
    assert!(
        matches!(ui.get_prop(md, "code_previews"), Ok(PropValue::String(l)) if l.contains("md") && l.contains("csv")),
        "as prévias ligadas no form"
    );
    for _ in 0..5 {
        ui.process_posted();
        ui.update_layout();
    }
    assert!(
        cor_desenhada(ui, |t| t == "code").is_some(),
        "o sem linguagem: \"code\" na faixa"
    );
    assert!(
        cor_desenhada(ui, |t| t == "Visualizar").is_some(),
        "o md com o Visualizar"
    );
    assert!(
        cor_desenhada(ui, |t| t.contains("# Título")).is_none(),
        "o md formatado, não cru"
    );
    assert!(
        cor_desenhada(ui, |t| t.contains("Título")).is_some(),
        "o título da prévia"
    );
}

/// Onde `texto` foi desenhado na janela (o primeiro trecho igual).
fn onde_desenhou(ui: &mut Ui, texto: &str) -> Option<RectF> {
    let mut canvas = RecordingCanvas::new(None);
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.paint(principal, &mut canvas);
    canvas.ops.iter().find_map(|op| match op {
        Op::Text { text, rect, .. } if text == texto => Some(*rect),
        _ => None,
    })
}

/// O clique do mouse no centro de `r`, na janela.
fn clicar_em(ui: &mut Ui, r: RectF) {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    let evento = PointerEvent {
        position: PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0),
        click_count: 1,
        ..Default::default()
    };
    ui.pointer_down(principal, evento);
    ui.pointer_up(principal, evento);
    for _ in 0..5 {
        ui.process_posted();
        ui.update_layout();
    }
}

fn altura(ui: &Ui, id: ComponentId) -> f32 {
    ui.control(id).map_or(0.0, |cb| cb.bounds().height)
}

/// O bloco de 40 linhas fica recolhido em 240, com o "Expandir código"; o clique abre (a linha
/// é medida de novo e o form guarda), e o "Recolher código" fecha (IR-86; W `MessageContent.vue`,
/// o `max-h-60` e o `alternarCodigo`).
#[test]
fn o_bloco_longo_fica_recolhido_e_o_clique_abre_e_fecha() {
    let rt = runtime();
    let codigo: String = (1..=40)
        .map(|i| format!("let x{i} = {i};"))
        .collect::<Vec<_>>()
        .join("\n");
    let servidor = rt.block_on(servidor_com(vec![mensagem(
        1,
        (8, "Bruno"),
        1,
        &format!("```rust\n{codigo}\n```"),
    )]));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat_com(ui, &nucleo, 1);
    for _ in 0..5 {
        ui.process_posted();
        ui.update_layout();
    }
    let texto = parte(ui, &c, 0, c.mdTextoOutro.id);
    let recolhida = altura(ui, texto);
    assert!(recolhida < 400.0, "recolhida: {recolhida}");
    assert!(
        cor_desenhada(ui, |t| t.contains("x40")).is_none(),
        "a última linha fica escondida"
    );
    let expandir = onde_desenhou(ui, "Expandir código").expect("o Expandir código desenhado");
    clicar_em(ui, expandir);
    assert!(
        esperar_o_desenho(ui, "Recolher código"),
        "o Recolher código depois do clique"
    );
    let texto = parte(ui, &c, 0, c.mdTextoOutro.id);
    assert!(
        matches!(ui.get_prop(texto, "code_open"), Ok(PropValue::String(l)) if l == "0"),
        "o bloco 0 aberto"
    );
    let aberta = altura(ui, texto);
    assert!(aberta > recolhida + 200.0, "aberta: {aberta}, recolhida: {recolhida}");
    // A linha reaproveitada (o preenchimento de novo) continua aberta: o form guardou.
    VirtualList::refresh(ui, c.lstMensagens.id);
    for _ in 0..5 {
        ui.process_posted();
        ui.update_layout();
    }
    let texto = parte(ui, &c, 0, c.mdTextoOutro.id);
    assert!(
        matches!(ui.get_prop(texto, "code_open"), Ok(PropValue::String(l)) if l == "0"),
        "o form devolve o aberto à linha"
    );
    let recolher = onde_desenhou(ui, "Recolher código").expect("o Recolher código desenhado");
    clicar_em(ui, recolher);
    assert!(esperar_o_desenho(ui, "Expandir código"), "recolhida de novo");
}

/// Espera `texto` aparecer desenhado na janela (com o prazo de sempre).
fn esperar_o_desenho(ui: &mut Ui, texto: &str) -> bool {
    let inicio = Instant::now();
    loop {
        ui.process_posted();
        ui.update_layout();
        if onde_desenhou(ui, texto).is_some() {
            return true;
        }
        if inicio.elapsed() > PRAZO {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// O ```` ```csv ```` aparece como tabela, com o "Visualizar"/"Código" e as colunas de números;
/// o "Código" mostra os dados como vieram (7.32, MSG-26; W `tabelaCsv.ts`). O html sai com o
/// realce (IR-87): a tag e o atributo em cores diferentes.
#[test]
fn a_tabela_csv_aparece_e_o_codigo_mostra_os_dados() {
    let rt = runtime();
    let bruno = (8, "Bruno");
    let servidor = rt.block_on(servidor_com(vec![
        mensagem(1, bruno, 1, "```csv\nnome;valor\nAna;10\nBia;2,5\n```"),
        mensagem(2, bruno, 2, "```html\n<a href=\"x\">oi</a>\n```"),
    ]));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat_com(ui, &nucleo, 2);
    for _ in 0..5 {
        ui.process_posted();
        ui.update_layout();
    }
    // A tabela: as células, sem o texto cru; a bolha na largura da faixa com o Visualizar.
    for celula in ["nome", "valor", "Ana", "10", "Bia", "2,5"] {
        assert!(onde_desenhou(ui, celula).is_some(), "a célula {celula}");
    }
    assert!(onde_desenhou(ui, "nome;valor").is_none(), "a tabela, não o código");
    let bolha = Panel {
        id: parte(ui, &c, 0, c.pnlBolhaOutro.id),
    };
    assert!(
        bolha.width(ui) >= 260.0,
        "a faixa com o Visualizar cabe: {}",
        bolha.width(ui)
    );
    // O "Código": os dados como vieram; o form guarda.
    let codigo = onde_desenhou(ui, "Código").expect("o Código desenhado");
    clicar_em(ui, codigo);
    assert!(esperar_o_desenho(ui, "nome;valor"), "o código depois do clique");
    let texto = parte(ui, &c, 0, c.mdTextoOutro.id);
    assert!(
        matches!(ui.get_prop(texto, "code_raw"), Ok(PropValue::String(l)) if l == "0"),
        "o bloco 0 no Código"
    );
    // O html com o realce (IR-87).
    let atributo = cor_desenhada(ui, |t| t == "href").expect("o atributo desenhado sozinho");
    let valor = cor_desenhada(ui, |t| t == "\"x\"").expect("o valor desenhado sozinho");
    assert_ne!(atributo, valor, "o realce do html");
}

/// Um fluxograma como o web manda (9.9, ANX-08; o desenho do Aylis, IR-10).
const FLUXOGRAMA: &str = "```mermaid\ngraph TD\n  A[Início] --> B{Tem login?}\n  B -->|Sim| C(Fim do fluxo)\n```";

/// Quantos caminhos (as ligações, as pontas e o losango do diagrama; os ícones também) foram
/// desenhados na janela.
fn caminhos_desenhados(ui: &mut Ui) -> usize {
    let mut canvas = RecordingCanvas::new(None);
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.paint(principal, &mut canvas);
    canvas
        .ops
        .iter()
        .filter(|op| matches!(op, Op::FillPath { .. } | Op::StrokePath { .. }))
        .count()
}

/// O ```` ```mermaid ```` aparece desenhado (9.9, ANX-08; W `useMermaid.ts` e o "Visualizar" do
/// `MessageContent.vue`): o form pede o `mermaid` no `code_previews` (IR-10); os nós saem como
/// texto do desenho, com as ligações, e a bolha cabe a faixa com o "Visualizar"/"Código". O
/// "Código" mostra o texto como veio (o form guarda). O diagrama que o Aylis não entende fica só
/// com o código, sem o "Visualizar", como o web faz com o inválido.
#[test]
fn o_bloco_mermaid_aparece_desenhado_e_o_codigo_mostra_o_texto() {
    let rt = runtime();
    let bruno = (8, "Bruno");
    let servidor = rt.block_on(servidor_com(vec![
        mensagem(1, bruno, 1, FLUXOGRAMA),
        mensagem(2, bruno, 2, "```mermaid\npie title Pets\n\"Cães\" : 3\n```"),
    ]));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat_com(ui, &nucleo, 2);
    for _ in 0..5 {
        ui.process_posted();
        ui.update_layout();
    }
    let texto = parte(ui, &c, 0, c.mdTextoOutro.id);
    assert!(
        matches!(ui.get_prop(texto, "code_previews"), Ok(PropValue::String(l)) if l.contains("mermaid")),
        "o form pede o desenho do mermaid"
    );
    // O desenho: os textos dos nós e o rótulo da ligação, sem o código cru.
    for no in ["Início", "Tem login?", "Sim", "Fim do fluxo"] {
        assert!(onde_desenhou(ui, no).is_some(), "o nó {no} desenhado");
    }
    assert!(onde_desenhou(ui, "graph TD").is_none(), "o desenho, não o código");
    let bolha = Panel {
        id: parte(ui, &c, 0, c.pnlBolhaOutro.id),
    };
    assert!(
        bolha.width(ui) >= 260.0,
        "a faixa com o Visualizar cabe: {}",
        bolha.width(ui)
    );
    // O que o Aylis não entende: o código, e só um "Visualizar" na tela (o do fluxograma).
    assert!(onde_desenhou(ui, "pie title Pets").is_some(), "o inválido como código");
    let mut canvas = RecordingCanvas::new(None);
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.paint(principal, &mut canvas);
    let visualizar = canvas
        .ops
        .iter()
        .filter(|op| matches!(op, Op::Text { text, .. } if text == "Visualizar"))
        .count();
    assert_eq!(visualizar, 1, "só o fluxograma tem a prévia");
    // O "Código": o texto como veio, e as ligações saem (pelo menos as duas, as duas pontas e o
    // losango).
    let com_o_desenho = caminhos_desenhados(ui);
    let codigo = onde_desenhou(ui, "Código").expect("o Código desenhado");
    clicar_em(ui, codigo);
    assert!(esperar_o_desenho(ui, "graph TD"), "o código depois do clique");
    let texto = parte(ui, &c, 0, c.mdTextoOutro.id);
    assert!(
        matches!(ui.get_prop(texto, "code_raw"), Ok(PropValue::String(l)) if l == "0"),
        "o bloco 0 no Código"
    );
    let sem_o_desenho = caminhos_desenhados(ui);
    assert!(
        com_o_desenho >= sem_o_desenho + 5,
        "o desenho tinha as ligações: {com_o_desenho} e {sem_o_desenho}"
    );
    assert!(onde_desenhou(ui, "Tem login?").is_none(), "sem o desenho no Código");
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

/// A foto do fluxograma e de um diagrama de sequência desenhados no chat (9.9, o teste "um
/// diagrama do web aparece desenhado"): `cargo test -p conversa --test codigo_no_chat
/// fotos_do_mermaid -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_do_mermaid_no_chat() {
    let rt = runtime();
    let bruno = (8, "Bruno");
    let servidor = rt.block_on(servidor_com(vec![
        mensagem(1, bruno, 1, FLUXOGRAMA),
        mensagem(
            2,
            (EU, "Ana"),
            2,
            "```mermaid\nsequenceDiagram\n  Ana->>Bruno: Tudo certo?\n  Bruno-->>Ana: Sim!\n  Note over Ana,Bruno: fim\n```",
        ),
    ]));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    let _c = abrir_o_chat_com(&mut h.ui, &nucleo, 2);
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
    std::fs::write(fotos.join("chat-mermaid.png"), png).expect("a foto gravada");
}
