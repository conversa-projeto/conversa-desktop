//! Teste da 3.12 (`TODO.md`, FC-316, MSG-22 mínimo; W `BolhaPostagem.vue`; K
//! `ChatViewModel.marcarLidas`): as respostas de postagem não prendem o contador. Abrir o grupo com
//! a postagem à mostra, com a pessoa olhando, marca as respostas como vistas
//! (`POST /postagem/visualizar`), e o contador da conversa zera. Sem janela de verdade, com o banco
//! em memória e o servidor e o socket falsos (nada sai da máquina).
//!
//! - sem o foco, nada vai; com o foco, a postagem vai uma vez e o contador zera, sem laço;
//! - a resposta nova (o WS 64) faz a postagem ir de novo, e o contador volta a zero;
//! - minimizada, a resposta nova fica; ao voltar, vai.

use std::collections::HashSet;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, EventArgs, Ui};
use conversa::generated::FrmChatComponents;
use conversa::telas::chat::ligacao as chat;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{ConexaoFalsa, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
/// O tempo em que nada deve sair (a tela já teve as voltas dela).
const QUIETO: Duration = Duration::from_millis(300);
const SENHA: &str = "senha-do-teste-da-postagem";
/// O grupo "Projeto", da *fixture* da lista.
const GRUPO: i64 = 44;
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;
/// A postagem do Bruno no grupo.
const POSTAGEM: i64 = 200;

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

/// As respostas da postagem no servidor falso e as que a Ana não leu.
#[derive(Default)]
struct Respostas {
    todas: Vec<i64>,
    nao_lidas: HashSet<i64>,
}

/// O servidor falso: a lista da *fixture* (com as não lidas do grupo contadas das respostas), os
/// contatos, as mensagens do grupo (a postagem do Bruno e uma mensagem vista) e o
/// `POST /postagem/visualizar`, que marca as respostas.
struct Servidor {
    http: ServidorHttpFalso,
    respostas: Arc<Mutex<Respostas>>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let respostas = Arc::new(Mutex::new(Respostas::default()));
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        http.despachar({
            let respostas = Arc::clone(&respostas);
            move |r| {
                let mut respostas = respostas.lock().unwrap_or_else(PoisonError::into_inner);
                match (r.metodo.as_str(), r.caminho()) {
                    ("POST", "/api/postagem/visualizar") => {
                        let corpo: serde_json::Value =
                            serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("o corpo é JSON");
                        assert_eq!(corpo["postagem_id"], POSTAGEM, "só a postagem vai");
                        let vistas = std::mem::take(&mut respostas.nao_lidas).len();
                        Some(RespostaFalsa::json(200, &format!(r#"{{"vistas":{vistas}}}"#)))
                    }
                    ("GET", "/api/mensagens") if r.parametro("conversa").as_deref() == Some("44") => {
                        let referencia = r.parametro("mensagemreferencia").and_then(|v| v.parse::<i64>().ok());
                        let lista = match referencia {
                            Some(POSTAGEM) => vec![postagem(&respostas)],
                            _ => vec![postagem(&respostas), mensagem(400, BRUNO)],
                        };
                        Some(RespostaFalsa::json(200, &serde_json::Value::from(lista).to_string()))
                    }
                    ("GET", "/api/conversas") => {
                        let mut lista: serde_json::Value =
                            serde_json::from_str(&fixtures::ler("conversas-casos.json")).expect("a fixture");
                        for c in lista.as_array_mut().into_iter().flatten() {
                            if c["id"] == GRUPO {
                                c["mensagens_sem_visualizar"] = respostas.nao_lidas.len().into();
                            }
                        }
                        Some(RespostaFalsa::json(200, &lista.to_string()))
                    }
                    ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                    ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                    _ => sincronizacao_vazia(r),
                }
            }
        });
        Self { http, respostas }
    }

    /// O Bruno respondeu à postagem (a resposta fica fora do fluxo do chat).
    fn respondeu(&self, id: i64) {
        let mut respostas = self.respostas.lock().unwrap_or_else(PoisonError::into_inner);
        respostas.todas.push(id);
        respostas.nao_lidas.insert(id);
    }

    /// As postagens que chegaram ao `POST /postagem/visualizar`.
    fn visualizadas(&self) -> usize {
        self.http.recebidas_em("POST", "/api/postagem/visualizar").len()
    }
}

/// A postagem do Bruno no formato do `GET /mensagens`, com o resumo dela (§10.15).
fn postagem(respostas: &Respostas) -> serde_json::Value {
    let ultimas: Vec<serde_json::Value> = respostas
        .todas
        .iter()
        .rev()
        .take(2)
        .rev()
        .map(|&id| {
            let mut resposta = mensagem(id, BRUNO);
            resposta["postagem_id"] = POSTAGEM.into();
            resposta
        })
        .collect();
    let mut postagem = mensagem(POSTAGEM, BRUNO);
    postagem["postagem"] = serde_json::json!({
        "titulo": "Aviso",
        "respostas": respostas.todas.len(),
        "nao_lidas": respostas.nao_lidas.len(),
        "ultimas": ultimas,
    });
    postagem
}

/// Uma mensagem de texto do grupo, vista, no formato do `GET /mensagens`.
fn mensagem(id: i64, remetente_id: i64) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "remetente_id": remetente_id,
        "remetente": "Bruno",
        "conversa_id": GRUPO,
        "inserida": format!("2026-11-13T14:{:02}:00.000Z", id % 60),
        "recebida": true,
        "visualizada": true,
        "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": format!("Mensagem {id}")}],
    })
}

/// O núcleo com o banco em memória, o servidor e o socket falsos e a sessão da Ana (7).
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
    while nao_lidas(&nucleo) != Some(2) {
        assert!(inicio.elapsed() < PRAZO, "o grupo na lista, com as duas respostas");
        std::thread::sleep(Duration::from_millis(5));
    }
    nucleo
}

/// A conexão do socket da sessão, depois do login dela.
fn conexao(rt: &tokio::runtime::Runtime, socket: &SocketFalso) -> ConexaoFalsa {
    rt.block_on(async {
        let mut conexao = tokio::time::timeout(PRAZO, socket.proxima())
            .await
            .expect("o socket abre");
        let login = conexao.texto().await;
        assert!(login.contains(r#""tipo":1"#), "o login do socket: {login}");
        conexao
    })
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

/// As voltas da tela por [`QUIETO`]: o que tinha de sair, saiu.
fn sossegar(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < QUIETO {
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// O app com a janela principal (sem o foco ainda) e o chat do grupo aberto, com a postagem e a
/// mensagem à mostra.
fn abrir_o_grupo(nucleo: &Nucleo) -> (aylis::Application, ComponentId, FrmChatComponents) {
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, nucleo, GRUPO).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    let lista = c.lstMensagens.id;
    assert!(
        esperar(ui, |ui| c.lstMensagens.item_count(ui) == 2
            && VirtualList::visible(ui, lista).contains(&0)
            && VirtualList::visible(ui, lista).contains(&1)),
        "a postagem e a mensagem à mostra"
    );
    (app, principal, c)
}

/// O aviso da plataforma à janela (`on_activate`, `on_minimize`, `on_restore`).
fn avisar(ui: &mut Ui, principal: ComponentId, evento: &str) {
    match evento {
        "on_minimize" => ui.set_form_minimized(principal, true),
        "on_restore" => ui.set_form_minimized(principal, false),
        _ => {}
    }
    ui.fire(principal, evento, &EventArgs::None);
    ui.process_posted();
}

fn nao_lidas(nucleo: &Nucleo) -> Option<i32> {
    nucleo
        .conversas()
        .atuais()
        .iter()
        .find(|c| c.id == GRUPO)
        .map(|c| c.nao_lidas)
}

/// O Bruno respondeu à postagem: o servidor manda o WS 64 (e o núcleo relê a postagem e a lista).
fn respondeu_pelo_socket(servidor: &Servidor, ws: &ConexaoFalsa, id: i64) {
    servidor.respondeu(id);
    ws.enviar(&format!(
        r#"{{"tipo":64,"conversa_id":{GRUPO},"postagem_id":{POSTAGEM},"usuario_id":{BRUNO}}}"#
    ));
}

#[test]
fn abrir_o_grupo_com_resposta_de_postagem_nao_lida_zera_o_contador() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    servidor.respondeu(201);
    servidor.respondeu(202);
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let ws = conexao(&rt, &socket);
    let (mut app, principal, _c) = abrir_o_grupo(&nucleo);
    let ui = &mut app.ui;

    // A janela sem o foco (atrás de outro app): as respostas ficam não lidas.
    sossegar(ui);
    assert_eq!(servidor.visualizadas(), 0, "sem o foco, nada vai");
    assert_eq!(nao_lidas(&nucleo), Some(2));

    // Com o foco: a postagem vai, uma vez, e o contador zera. A postagem relida (sem novas) não
    // pede de novo.
    avisar(ui, principal, "on_activate");
    assert!(esperar(ui, |_| servidor.visualizadas() == 1), "a postagem vai");
    assert!(
        esperar(ui, |_| nao_lidas(&nucleo) == Some(0)),
        "o contador zera: {:?}",
        nao_lidas(&nucleo)
    );
    sossegar(ui);
    assert_eq!(servidor.visualizadas(), 1, "uma vez só, sem laço");

    // Uma resposta nova (o WS 64), com a pessoa olhando: vai de novo, e o contador volta a zero.
    respondeu_pelo_socket(&servidor, &ws, 203);
    assert!(
        esperar(ui, |_| servidor.visualizadas() == 2),
        "a resposta nova vai: {}",
        servidor.visualizadas()
    );
    assert!(esperar(ui, |_| nao_lidas(&nucleo) == Some(0)), "e o contador zera");
    sossegar(ui);
    assert_eq!(servidor.visualizadas(), 2);
    assert_eq!(nao_lidas(&nucleo), Some(0));

    // Minimizada: a resposta nova fica, e o contador mostra. Ao voltar, vai.
    avisar(ui, principal, "on_minimize");
    respondeu_pelo_socket(&servidor, &ws, 204);
    assert!(
        esperar(ui, |_| nao_lidas(&nucleo) == Some(1)),
        "a resposta nova conta: {:?}",
        nao_lidas(&nucleo)
    );
    sossegar(ui);
    assert_eq!(servidor.visualizadas(), 2, "minimizada, nada vai");
    avisar(ui, principal, "on_restore");
    assert!(esperar(ui, |_| servidor.visualizadas() == 3), "restaurada, vai");
    assert!(esperar(ui, |_| nao_lidas(&nucleo) == Some(0)), "e o contador zera");
    sossegar(ui);
    assert_eq!(servidor.visualizadas(), 3);
}
