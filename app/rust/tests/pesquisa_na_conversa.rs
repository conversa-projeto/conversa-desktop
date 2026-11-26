//! Teste da 8.6 (`TODO.md`, FC-524, PES-01, MSG-06; W o campo e os resultados do
//! `ChatHeader.vue`; K `PesquisaNaConversa.kt`): a pesquisa na conversa, sem janela de verdade, com
//! o banco em memória e o servidor e o socket falsos (nada sai da máquina):
//!
//! - o "Pesquisar na conversa" abre a barra embaixo do cabeçalho, com o foco no campo; o Enter
//!   pesquisa (o `GET /pesquisar` com a conversa) e os resultados aparecem com a contagem, a mais
//!   nova em cima, "Você" nas minhas, o selo "no chat da ligação" e o termo destacado;
//! - **um termo escrito no chat de uma ligação aparece na pesquisa da conversa e abre a conversa
//!   certa** (o chat da ligação, na mensagem, destacada);
//! - o resultado desta conversa vai à mensagem, destacada, e a pesquisa fica aberta;
//! - nada achado diz "Nenhuma mensagem com “termo”"; o Esc fecha, limpa e devolve o foco ao campo
//!   de mensagem.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, Key, KeyEvent, PointF, PointerEvent, RectF, Ui};
use conversa::generated::{Badge, FrmChatComponents, FrmPesquisaNaConversaComponents, Label, Markdown, Panel};
use conversa::telas::chat::ligacao as chat;
use conversa::telas::chat::pesquisa::{self, ALTURA_DA_BARRA, ALTURA_DA_CONTAGEM, ALTURA_DA_LINHA};
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{ConversaFalsa, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};
use serde_json::{Value, json};

const PRAZO: Duration = Duration::from_secs(10);
const QUIETO: Duration = Duration::from_millis(400);
const SENHA: &str = "senha-do-teste-da-pesquisa";
/// A direta com o Bruno (a conversa pesquisada) e o grupo "Projeto", que faz o papel do chat de
/// uma ligação feita nela (os dois da *fixture* da lista).
const DIRETA: i64 = 42;
const CHAT_DA_LIGACAO: i64 = 44;
/// As mensagens de cada uma (todas cabem nas recentes).
const NA_DIRETA: i64 = 80;
const NO_CHAT_DA_LIGACAO: i64 = 40;
/// A minha (a Ana, 7, nas pares) na direta e a do Bruno (8, nas ímpares) no chat da ligação, as
/// duas com "reunião".
const MINHA_NA_DIRETA: i64 = 70;
const DO_BRUNO_NA_LIGACAO: i64 = 31;
const TEXTO_NA_DIRETA: &str = "Amanhã tem REUNIÃO às 10, não esqueça";
const TEXTO_NA_LIGACAO: &str = "Combinamos na ligação: a reunião fica para sexta";

/// O estilo da linha destacada pelo salto (7.8).
const DESTACADA: conversa::generated::PanelStyle = conversa::generated::PanelStyle::MensagemDestacada;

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

/// A mensagem `n` da `conversa` com o `texto` no lugar do dela.
fn com_texto(conversa: &ConversaFalsa, n: i64, texto: &str) -> Value {
    let mut m = conversa.mensagem(n);
    m["conteudos"] = json!([{"id": 50_000 + n, "ordem": 1, "tipo": 1, "conteudo": texto}]);
    m
}

/// O servidor falso: a lista da *fixture*, os contatos, as mensagens das duas conversas e o
/// `GET /pesquisar`, que acha "reuni" na direta e no chat da ligação (como o servidor: as duas
/// juntas, da mais antiga à mais nova) e nada no resto.
struct Servidor {
    http: ServidorHttpFalso,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let direta = ConversaFalsa::new(DIRETA, NA_DIRETA);
        let ligacao = ConversaFalsa::new(CHAT_DA_LIGACAO, NO_CHAT_DA_LIGACAO);
        let achadas = Value::from(vec![
            com_texto(&ligacao, DO_BRUNO_NA_LIGACAO, TEXTO_NA_LIGACAO),
            com_texto(&direta, MINHA_NA_DIRETA, TEXTO_NA_DIRETA),
        ])
        .to_string();
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        http.despachar(move |r| {
            if let Some(resposta) = direta.responder(r).or_else(|| ligacao.responder(r)) {
                return Some(resposta);
            }
            match (r.metodo.as_str(), r.caminho()) {
                ("GET", "/api/pesquisar") => {
                    let texto = r.parametro("texto").unwrap_or_default().to_lowercase();
                    let lista = if texto.contains("reuni") {
                        achadas.as_str()
                    } else {
                        "[]"
                    };
                    Some(RespostaFalsa::json(200, lista))
                }
                ("POST", "/api/conversa/digitando" | "/api/conversa/gravando") => Some(RespostaFalsa::json(200, "{}")),
                ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                _ => sincronizacao_vazia(r),
            }
        });
        Self { http }
    }

    /// Os pedidos da pesquisa: (texto, conversa).
    fn pesquisas(&self) -> Vec<(String, String)> {
        self.http
            .recebidas_em("GET", "/api/pesquisar")
            .iter()
            .map(|r| {
                (
                    r.parametro("texto").unwrap_or_default(),
                    r.parametro("conversa").unwrap_or_default(),
                )
            })
            .collect()
    }
}

/// O núcleo com o banco em memória, o servidor e o socket falsos e a sessão da Ana (7), com a
/// lista das conversas já carregada.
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
        usuario.wait_for(|u| *u == Some(7)).await.expect("o usuário da sessão");
    });
    let inicio = Instant::now();
    while ![DIRETA, CHAT_DA_LIGACAO]
        .iter()
        .all(|id| nucleo.conversas().atuais().iter().any(|c| c.id == *id))
    {
        assert!(inicio.elapsed() < PRAZO, "as conversas na lista");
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

/// A janela principal e o chat da direta abertos, com as mensagens à mostra.
fn abrir_o_chat(ui: &mut Ui, nucleo: &Nucleo) -> FrmChatComponents {
    let janela = principal(ui);
    ui.show(janela).expect("abre");
    ui.process_posted();
    chat::abrir(ui, nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(
        esperar(ui, |ui| c.lstMensagens.item_count(ui) == NA_DIRETA),
        "as mensagens no chat"
    );
    sossegar(ui);
    c
}

/// A tecla `key` na janela principal (vai a quem tem o foco).
fn tecla(ui: &mut Ui, key: Key) {
    let janela = principal(ui);
    ui.key_down(
        janela,
        KeyEvent {
            key,
            ..KeyEvent::default()
        },
    );
    ui.process_posted();
}

fn lugar(ui: &Ui, id: ComponentId) -> RectF {
    ui.absolute_rect(id).expect("o componente tem lugar")
}

/// O clique do mouse no meio do componente `id` (pela janela, como a pessoa).
fn clicar(ui: &mut Ui, id: ComponentId) {
    let r = lugar(ui, id);
    let evento = PointerEvent {
        position: PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0),
        click_count: 1,
        ..Default::default()
    };
    let janela = principal(ui);
    ui.pointer_down(janela, evento);
    ui.pointer_up(janela, evento);
    ui.process_posted();
}

/// O "Pesquisar na conversa" do cabeçalho: a barra abre.
fn abrir_a_pesquisa(ui: &mut Ui, c: &FrmChatComponents) -> FrmPesquisaNaConversaComponents {
    assert!(ui.click(c.btnPesquisar.id), "o Pesquisar clica");
    assert!(esperar(ui, pesquisa::aberta), "a barra abre");
    pesquisa::barra(ui).expect("a barra da pesquisa")
}

/// Escreve `termo` no campo da pesquisa (que tem o foco) e aperta o Enter.
fn pesquisar(ui: &mut Ui, p: &FrmPesquisaNaConversaComponents, termo: &str) {
    p.edtPesquisaNaConversa.set_text(ui, termo);
    tecla(ui, Key::Enter);
}

/// A contagem em cima dos resultados, quando à mostra.
fn contagem(ui: &Ui, p: &FrmPesquisaNaConversaComponents) -> Option<String> {
    p.pnlResultadosPesquisa
        .visible(ui)
        .then(|| p.lblContagemPesquisa.text(ui))
}

/// O que a linha `indice` dos resultados mostra: o autor, o selo, o quando, o trecho e o termo
/// destacado nele.
#[derive(Debug, Clone, PartialEq, Eq)]
struct LinhaNaTela {
    autor: String,
    selo: bool,
    quando: String,
    trecho: String,
    destaque: String,
}

fn linha(ui: &Ui, p: &FrmPesquisaNaConversaComponents, indice: usize) -> Option<LinhaNaTela> {
    let lista = p.lstResultadosPesquisa.id;
    let parte = |modelo: ComponentId| VirtualList::part(ui, lista, indice, modelo);
    let trecho = Label {
        id: parte(p.lblTrechoResultado.id)?,
    };
    Some(LinhaNaTela {
        autor: Label {
            id: parte(p.lblAutorResultado.id)?,
        }
        .text(ui),
        selo: Badge {
            id: parte(p.bdgChatDaLigacao.id)?,
        }
        .visible(ui),
        quando: Label {
            id: parte(p.lblQuandoResultado.id)?,
        }
        .text(ui),
        trecho: trecho.text(ui),
        destaque: trecho.highlight(ui),
    })
}

/// O painel (o que recebe o clique) da linha `indice` dos resultados.
fn painel_da_linha(ui: &Ui, p: &FrmPesquisaNaConversaComponents, indice: usize) -> ComponentId {
    VirtualList::part(ui, p.lstResultadosPesquisa.id, indice, p.pnlResultadoPesquisa.id)
        .unwrap_or_else(|| panic!("a linha {indice} dos resultados à vista"))
}

/// O texto da bolha da linha `indice` do chat (a minha ou a do outro), sem as barras do escape.
fn texto_da_linha(ui: &Ui, c: &FrmChatComponents, indice: usize) -> Option<String> {
    let lista = c.lstMensagens.id;
    [c.mdTextoOutro.id, c.mdTextoPropria.id].into_iter().find_map(|modelo| {
        let md = VirtualList::part(ui, lista, indice, modelo)?;
        let visivel = ui.control(md).is_some_and(|cb| cb.visible())
            && ui
                .parent(md)
                .and_then(|bolha| ui.control(bolha))
                .is_some_and(|cb| cb.visible());
        visivel.then(|| Markdown { id: md }.text(ui).replace('\\', ""))
    })
}

/// A mensagem `n` da [`ConversaFalsa`] à vista no chat `c`, destacada pelo salto.
fn destacada(ui: &Ui, c: &FrmChatComponents, n: i64) -> bool {
    let texto = ConversaFalsa::texto(n);
    let lista = c.lstMensagens.id;
    VirtualList::visible(ui, lista).into_iter().any(|i| {
        texto_da_linha(ui, c, i).as_deref() == Some(texto.as_str())
            && VirtualList::part(ui, lista, i, c.pnlMensagem.id).is_some_and(|l| Panel { id: l }.style(ui) == DESTACADA)
    })
}

#[test]
fn pesquisar_mostra_a_contagem_os_autores_o_selo_e_o_termo_destacado() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &cenario.nucleo);
    assert!(!pesquisa::aberta(ui), "fechada ao abrir o chat");
    assert!(c.btnPesquisar.enabled(ui));

    let p = abrir_a_pesquisa(ui, &c);
    assert!(c.btnPesquisar.checked(ui), "o botão marca com a barra aberta");
    assert_eq!(
        ui.focused(principal(ui)),
        Some(p.edtPesquisaNaConversa.id),
        "o foco no campo"
    );
    assert_eq!(p.edtPesquisaNaConversa.placeholder(ui), "Pesquisar nesta conversa");
    assert_eq!(contagem(ui, &p), None, "nada antes de pesquisar");
    // A barra fica embaixo do cabeçalho e em cima da lista.
    assert!(lugar(ui, p.form.id).y >= lugar(ui, c.pnlCabecalho.id).y + lugar(ui, c.pnlCabecalho.id).height - 1.0);
    assert!(lugar(ui, p.form.id).y < lugar(ui, c.lstMensagens.id).y);

    pesquisar(ui, &p, "  reunião ");
    assert!(
        esperar(ui, |ui| contagem(ui, &p).as_deref()
            == Some("2 resultados para “reunião”")),
        "a contagem: {:?}",
        contagem(ui, &p)
    );
    assert_eq!(
        cenario.servidor.pesquisas(),
        [("reunião".to_string(), DIRETA.to_string())],
        "um pedido, com o termo limpo e a conversa aberta"
    );
    assert!(esperar(ui, |ui| linha(ui, &p, 1).is_some()), "as duas linhas à vista");
    // A mais nova em cima (o web inverte o que o servidor manda): a minha, na direta.
    let minha = linha(ui, &p, 0).expect("a primeira linha");
    assert_eq!(minha.autor, "Você");
    assert!(!minha.selo, "a desta conversa não tem o selo");
    assert_eq!(minha.trecho, TEXTO_NA_DIRETA);
    assert_eq!(minha.destaque, "reunião", "o termo destacado no trecho");
    assert!(!minha.quando.is_empty());
    let da_ligacao = linha(ui, &p, 1).expect("a segunda linha");
    assert_eq!(da_ligacao.autor, "Bruno");
    assert!(da_ligacao.selo, "a do chat da ligação tem o selo");
    assert_eq!(da_ligacao.trecho, TEXTO_NA_LIGACAO);
    // A barra cresce com a contagem e as duas linhas, e a lista do chat desce.
    let esperada = ALTURA_DA_BARRA + ALTURA_DA_CONTAGEM + 2.0 * ALTURA_DA_LINHA;
    assert!(
        (p.form.height(ui) - esperada).abs() < 0.5,
        "a altura: {}",
        p.form.height(ui)
    );
    assert!(lugar(ui, c.lstMensagens.id).y >= lugar(ui, p.form.id).y + p.form.height(ui) as f32 - 1.0);
    assert_eq!(
        chat::aberto(ui).map(|(_, id)| id),
        Some(DIRETA),
        "pesquisar não troca de conversa"
    );
}

#[test]
fn um_termo_do_chat_da_ligacao_aparece_na_pesquisa_e_abre_a_conversa_certa() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &cenario.nucleo);
    let p = abrir_a_pesquisa(ui, &c);
    pesquisar(ui, &p, "Reuniao");
    assert!(esperar(ui, |ui| linha(ui, &p, 1).is_some_and(|l| l.selo)));
    // O termo sem acento acha o lugar com acento (como o servidor) e destaca.
    assert_eq!(linha(ui, &p, 1).map(|l| l.destaque).as_deref(), Some("Reuniao"));

    clicar(ui, painel_da_linha(ui, &p, 1));
    assert!(
        esperar(ui, |ui| chat::aberto(ui).is_some_and(|(_, id)| id == CHAT_DA_LIGACAO)),
        "o chat da ligação abre"
    );
    let g = chat::aberto(ui).map(|(g, _)| g).expect("o chat da ligação");
    assert!(
        esperar(ui, |ui| destacada(ui, &g, DO_BRUNO_NA_LIGACAO)),
        "a mensagem do chat da ligação à vista, destacada"
    );
    // A pesquisa era do chat que saiu: a do chat novo começa fechada.
    assert!(!pesquisa::aberta(ui));
    assert!(!g.btnPesquisar.checked(ui));
}

#[test]
fn o_resultado_desta_conversa_vai_a_mensagem_e_a_pesquisa_fica() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &cenario.nucleo);
    let p = abrir_a_pesquisa(ui, &c);
    pesquisar(ui, &p, "reunião");
    assert!(esperar(ui, |ui| linha(ui, &p, 0).is_some()));

    clicar(ui, painel_da_linha(ui, &p, 0));
    assert!(
        esperar(ui, |ui| destacada(ui, &c, MINHA_NA_DIRETA)),
        "a 70 à vista, destacada"
    );
    assert_eq!(chat::aberto(ui).map(|(_, id)| id), Some(DIRETA), "a mesma conversa");
    assert!(pesquisa::aberta(ui), "a pesquisa fica aberta, como no web");
    assert_eq!(contagem(ui, &p).as_deref(), Some("2 resultados para “reunião”"));
}

#[test]
fn nada_achado_diz_nenhuma_e_o_esc_fecha_limpa_e_volta_ao_campo() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &cenario.nucleo);
    let p = abrir_a_pesquisa(ui, &c);

    // Em branco: nada vai ao servidor.
    pesquisar(ui, &p, "   ");
    sossegar(ui);
    assert!(
        cenario.servidor.pesquisas().is_empty(),
        "o termo em branco não pede nada"
    );
    assert_eq!(contagem(ui, &p), None);

    pesquisar(ui, &p, "xyz");
    assert!(
        esperar(ui, |ui| contagem(ui, &p).as_deref()
            == Some("Nenhuma mensagem com “xyz”")),
        "{:?}",
        contagem(ui, &p)
    );
    assert!(!p.lstResultadosPesquisa.visible(ui), "sem linhas");
    assert!((p.form.height(ui) - (ALTURA_DA_BARRA + ALTURA_DA_CONTAGEM)).abs() < 0.5);

    // O Esc fecha e limpa; o foco volta ao campo de mensagem.
    tecla(ui, Key::Escape);
    assert!(esperar(ui, |ui| !pesquisa::aberta(ui)), "a barra fecha");
    assert!(!c.btnPesquisar.checked(ui));
    assert_eq!(ui.focused(principal(ui)), Some(c.memMensagem.id));
    assert_eq!(p.edtPesquisaNaConversa.text(ui), "", "o campo limpa");
    assert_eq!(
        pesquisa::pesquisa(ui).and_then(|p| p.contagem()),
        None,
        "os resultados saem"
    );

    // De novo pelo botão: abre vazia; e o botão fecha também.
    let p = abrir_a_pesquisa(ui, &c);
    assert_eq!(contagem(ui, &p), None);
    assert!(ui.click(c.btnPesquisar.id));
    assert!(esperar(ui, |ui| !pesquisa::aberta(ui)), "o botão fecha");
    assert!(!c.btnPesquisar.checked(ui));
}

/// A pasta das fotos: `CONVERSA_FOTOS` ou `target/fotos` na raiz do *workspace*.
fn pasta_das_fotos() -> std::path::PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// As fotos da pesquisa na conversa, desenhadas pelo renderizador da janela, fora da tela, com os
/// servidores falsos (para a comparação visual com o web, 👤): a barra aberta, os resultados com o
/// selo e o termo destacado, nada achado e a mensagem destacada depois do clique. Não roda com os
/// outros testes: `cargo test -p conversa --test pesquisa_na_conversa fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_da_pesquisa_na_conversa() {
    let cenario = cenario();
    let mut h = conversa::app_com(cenario.nucleo.clone())
        .expect("o app abre")
        .headless();
    let c = abrir_o_chat(&mut h.ui, &cenario.nucleo);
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
    let p = abrir_a_pesquisa(&mut h.ui, &c);
    foto(&mut h, "pesquisa-aberta.png");
    pesquisar(&mut h.ui, &p, "reunião");
    assert!(esperar(&mut h.ui, |ui| linha(ui, &p, 1).is_some()));
    foto(&mut h, "pesquisa-resultados.png");
    let painel = painel_da_linha(&h.ui, &p, 0);
    clicar(&mut h.ui, painel);
    assert!(esperar(&mut h.ui, |ui| destacada(ui, &c, MINHA_NA_DIRETA)));
    foto(&mut h, "pesquisa-na-mensagem.png");
    h.ui.advance(2.0);
    pesquisar(&mut h.ui, &p, "xyz");
    assert!(esperar(&mut h.ui, |ui| contagem(ui, &p)
        .is_some_and(|t| t.starts_with("Nenhuma"))));
    foto(&mut h, "pesquisa-nenhuma.png");
}
