//! Teste da 3.13 (`TODO.md`, FC-314, CON-12; W `App.vue` `abrirConversaPorId` e
//! `stores/chat.ts` `selecionarConversa`): abrir a conversa recarrega as mensagens. Sem janela de
//! verdade, com o banco em memória e o servidor e o socket falsos (nada sai da máquina). O socket
//! fica mudo: a mensagem nova chega ao servidor sem aviso, como a que chega com a conversa fechada
//! e o socket fora.
//!
//! - a conversa que recebeu mensagem enquanto estava fechada abre, pela lista, com ela já carregada;
//! - o clique na linha da conversa que já está aberta traz as recentes de novo, no mesmo chat;
//! - os cliques com as recentes ainda no caminho não pedem outra vez; depois da resposta (ou da
//!   falha, que não tira a lista), o clique pede de novo.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, PointF, PointerButton, PointerEvent, Ui};
use conversa::generated::{FrmChatComponents, FrmConversas, FrmConversasComponents, FrmPrincipal, Label};
use conversa::telas::chat::ligacao as chat;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
/// Quanto esperar para ter certeza de que algo **não** aconteceu.
const NADA_ACONTECE: Duration = Duration::from_millis(400);
/// A espera do `GET /mensagens` lento: o bastante para clicar de novo antes da resposta.
const LENTO: Duration = Duration::from_millis(300);
const SENHA: &str = "senha-do-teste-de-abrir-a-conversa";
/// A direta com o Bruno e o grupo "Projeto", da *fixture* da lista.
const DIRETA: i64 = 42;
const GRUPO: i64 = 44;
const EU: i64 = 7;
const BRUNO: i64 = 8;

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

/// O servidor falso: a lista da *fixture*, os contatos, as mensagens da direta (que crescem sem
/// aviso) e uma do grupo. O `GET /mensagens` da direta pode demorar ou falhar.
struct Servidor {
    http: ServidorHttpFalso,
    direta: Arc<Mutex<Vec<serde_json::Value>>>,
    lento: Arc<AtomicBool>,
    falhar: Arc<AtomicBool>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let direta = Arc::new(Mutex::new(vec![mensagem(DIRETA, 1, BRUNO), mensagem(DIRETA, 2, EU)]));
        let lento = Arc::new(AtomicBool::new(false));
        let falhar = Arc::new(AtomicBool::new(false));
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        http.despachar({
            let direta = Arc::clone(&direta);
            let lento = Arc::clone(&lento);
            let falhar = Arc::clone(&falhar);
            move |r| match (r.metodo.as_str(), r.caminho(), r.parametro("conversa").as_deref()) {
                ("GET", "/api/mensagens", Some("42")) if falhar.load(Ordering::SeqCst) => {
                    Some(RespostaFalsa::json(500, r#"{"error":"Erro interno"}"#))
                }
                ("GET", "/api/mensagens", Some("42")) => {
                    let lista = direta.lock().unwrap_or_else(PoisonError::into_inner).clone();
                    let resposta = RespostaFalsa::json(200, &serde_json::Value::from(lista).to_string());
                    Some(if lento.load(Ordering::SeqCst) {
                        resposta.com_atraso(LENTO)
                    } else {
                        resposta
                    })
                }
                ("GET", "/api/mensagens", Some("44")) => {
                    let lista = serde_json::json!([mensagem(GRUPO, 100, BRUNO)]);
                    Some(RespostaFalsa::json(200, &lista.to_string()))
                }
                ("GET", "/api/conversas", _) => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                ("GET", "/api/cadastro", _) => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                ("GET", "/api/usuario/contatos", _) => Some(RespostaFalsa::json(200, contatos)),
                _ => sincronizacao_vazia(r),
            }
        });
        Self {
            http,
            direta,
            lento,
            falhar,
        }
    }

    /// Chegou mais uma na direta, sem aviso (o socket fora, ou a conversa fechada).
    fn chegou(&self, id: i64) {
        self.direta
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(mensagem(DIRETA, id, BRUNO));
    }

    fn lento(&self, lento: bool) {
        self.lento.store(lento, Ordering::SeqCst);
    }

    fn falhar(&self, falhar: bool) {
        self.falhar.store(falhar, Ordering::SeqCst);
    }

    /// Quantas vezes as recentes da direta foram pedidas (a referência 0).
    fn recentes_da_direta(&self) -> usize {
        self.http
            .recebidas_em("GET", "/api/mensagens")
            .iter()
            .filter(|r| {
                r.parametro("conversa").as_deref() == Some("42")
                    && r.parametro("mensagemreferencia").as_deref() == Some("0")
            })
            .count()
    }
}

/// Uma mensagem de texto, vista, no formato do `GET /mensagens`.
fn mensagem(conversa_id: i64, id: i64, remetente_id: i64) -> serde_json::Value {
    let nome = if remetente_id == EU { "Ana" } else { "Bruno" };
    serde_json::json!({
        "id": id,
        "remetente_id": remetente_id,
        "remetente": nome,
        "conversa_id": conversa_id,
        "inserida": format!("2026-11-13T14:{:02}:00.000Z", id % 60),
        "recebida": true,
        "visualizada": true,
        "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": format!("Mensagem {id}")}],
    })
}

/// O núcleo com o banco em memória, o servidor e o socket falsos (mudo) e a sessão da Ana (7).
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

/// Deixa a tela andar um pouco, sem esperar nada (para conferir que algo **não** aconteceu).
fn deixar_andar(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < NADA_ACONTECE {
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A lista embutida no `pnlLista`.
fn lista(ui: &Ui) -> Option<FrmConversasComponents> {
    let principal = FrmPrincipal::components(ui)?;
    ui.children(principal.pnlLista.id)
        .iter()
        .find_map(|&form| FrmConversas::components_of(ui, form))
}

/// A linha da conversa de título `titulo`, à vista na lista.
fn linha_de(ui: &Ui, titulo: &str) -> Option<ComponentId> {
    let c = lista(ui)?;
    VirtualList::visible(ui, c.lstConversas.id).into_iter().find_map(|i| {
        let linha = VirtualList::item(ui, c.lstConversas.id, i)?;
        let rotulo = ui.find_in(linha, "lblTitulo")?;
        (Label { id: rotulo }.text(ui) == titulo).then(|| ui.find_in(linha, "pnlItem"))?
    })
}

fn mouse(posicao: PointF) -> PointerEvent {
    PointerEvent {
        position: posicao,
        button: PointerButton::Primary,
        ..PointerEvent::default()
    }
}

/// O clique (o botão esquerdo) no meio da linha da conversa `titulo`.
fn clique(ui: &mut Ui, principal: ComponentId, titulo: &str) {
    let item = linha_de(ui, titulo).expect("a linha está à vista");
    let r = ui.absolute_rect(item).expect("a linha tem lugar");
    let p = PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0);
    ui.pointer_down(principal, mouse(p));
    ui.pointer_up(principal, mouse(p));
}

/// O chat aberto, se for o da conversa `id`.
fn chat_de(ui: &Ui, id: i64) -> Option<FrmChatComponents> {
    chat::aberto(ui).filter(|(_, aberta)| *aberta == id).map(|(c, _)| c)
}

/// Quantas mensagens o chat da conversa `id` mostra (zero se ele não está aberto).
fn no_chat(ui: &Ui, id: i64) -> usize {
    chat_de(ui, id).map_or(0, |c| usize::try_from(c.lstMensagens.item_count(ui)).unwrap_or(0))
}

#[test]
fn abrir_pela_lista_traz_a_que_chegou_com_a_conversa_fechada_e_o_clique_na_aberta_recarrega() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    assert!(
        esperar(ui, |ui| linha_de(ui, "Bruno Lima").is_some()
            && linha_de(ui, "Projeto").is_some()),
        "a direta e o grupo na lista"
    );

    // A direta abre com as duas.
    clique(ui, principal, "Bruno Lima");
    assert!(esperar(ui, |ui| no_chat(ui, DIRETA) == 2), "a direta com as duas");
    assert_eq!(servidor.recentes_da_direta(), 1);

    // O grupo dá lugar a ela, e chega uma na direta, fechada, sem aviso.
    clique(ui, principal, "Projeto");
    assert!(esperar(ui, |ui| no_chat(ui, GRUPO) == 1), "o grupo aberto");
    servidor.chegou(3);
    deixar_andar(ui);
    assert_eq!(servidor.recentes_da_direta(), 1, "fechada, a direta não é pedida");

    // De volta pela lista: a direta abre com a nova já carregada.
    clique(ui, principal, "Bruno Lima");
    assert!(
        esperar(ui, |ui| no_chat(ui, DIRETA) == 3),
        "a nova já carregada: {}",
        no_chat(ui, DIRETA)
    );
    assert_eq!(servidor.recentes_da_direta(), 2);

    // Com a direta aberta, chega outra sem aviso: o clique na linha dela traz as recentes de novo,
    // no mesmo chat.
    let form = chat_de(ui, DIRETA).expect("o chat").form.id;
    servidor.chegou(4);
    deixar_andar(ui);
    assert_eq!(no_chat(ui, DIRETA), 3, "sem o aviso, a nova não aparece sozinha");
    clique(ui, principal, "Bruno Lima");
    assert!(
        esperar(ui, |ui| no_chat(ui, DIRETA) == 4),
        "o clique na aberta recarrega: {}",
        no_chat(ui, DIRETA)
    );
    assert_eq!(chat_de(ui, DIRETA).map(|c| c.form.id), Some(form), "o mesmo chat");
    assert_eq!(servidor.recentes_da_direta(), 3);

    // Dois cliques com as recentes no caminho (o servidor lento): um pedido só.
    servidor.lento(true);
    servidor.chegou(5);
    clique(ui, principal, "Bruno Lima");
    clique(ui, principal, "Bruno Lima");
    assert!(esperar(ui, |ui| no_chat(ui, DIRETA) == 5), "a 5 chega");
    deixar_andar(ui);
    assert_eq!(servidor.recentes_da_direta(), 4, "um pedido para os dois cliques");

    // Terminado aquele, o clique seguinte pede de novo, e falha (500): a lista fica como estava.
    servidor.lento(false);
    servidor.falhar(true);
    clique(ui, principal, "Bruno Lima");
    assert!(
        esperar(ui, |_| servidor.recentes_da_direta() == 5),
        "o clique seguinte pede: {}",
        servidor.recentes_da_direta()
    );
    deixar_andar(ui);
    assert_eq!(no_chat(ui, DIRETA), 5, "a falha não tira a lista");

    // Depois da falha, o clique pede de novo, e a que chegou aparece.
    servidor.falhar(false);
    servidor.chegou(6);
    clique(ui, principal, "Bruno Lima");
    assert!(
        esperar(ui, |ui| no_chat(ui, DIRETA) == 6),
        "depois da falha, recarrega: {}",
        no_chat(ui, DIRETA)
    );
    assert_eq!(servidor.recentes_da_direta(), 6);
}
