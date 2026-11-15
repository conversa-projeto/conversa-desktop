//! Teste da 5.2 (`TODO.md`, FC-613, NOT-01; W `stores/chat.ts`, o `isChatAtivoEFocado`): o som
//! de mensagem segue o foco da janela. Sem janela de verdade e sem som (a `SaidaFalsa` do
//! `conversa-midia` só conta), com o banco em memória e o servidor e o socket falsos: o WS 2 traz o
//! lote, e o foco, a perda dele e a minimizada são os avisos que a plataforma daria.
//!
//! - com o chat da direta aberto e a janela sem o foco, a mensagem nova nela toca;
//! - com a janela focada, a mesma conversa não avisa nem toca; outra conversa toca;
//! - minimizada (mesmo sem o aviso de perder o foco), volta a tocar;
//! - a troca da conversa aberta, com a janela focada, muda qual não toca.

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::core::{ComponentId, EventArgs, Ui};
use conversa::telas::chat::ligacao as chat;
use conversa_banco::Banco;
use conversa_dados::{Aviso, ConfigDoNucleo, Nucleo};
use conversa_midia::{SaidaFalsa, Sons};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, EstadoConexao};
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{ConexaoFalsa, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};
use tokio::sync::broadcast;
use tokio::sync::broadcast::error::TryRecvError;

const PRAZO: Duration = Duration::from_secs(10);
/// O tempo em que nada deve sair (a tela e a sincronização já tiveram as voltas delas).
const QUIETO: Duration = Duration::from_millis(400);
const SENHA: &str = "senha-do-teste-dos-sons";
/// A direta com o Bruno e o grupo "Projeto", da *fixture* da lista (a 43 é a arquivada).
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

/// O servidor falso: a lista da *fixture*, os contatos, o `/mensagens/novas` do lote e as
/// mensagens de cada conversa (as que o teste põe); o resto da ressincronização, vazio.
struct Servidor {
    http: ServidorHttpFalso,
    /// O `/mensagens/novas` de agora.
    novas: Arc<Mutex<String>>,
    /// As mensagens de cada conversa, no formato do `GET /mensagens`.
    mensagens: Arc<Mutex<Vec<serde_json::Value>>>,
}

fn travar<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let novas = Arc::new(Mutex::new("[]".to_string()));
        let mensagens: Arc<Mutex<Vec<serde_json::Value>>> = Arc::new(Mutex::new(Vec::new()));
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        http.despachar({
            let novas = Arc::clone(&novas);
            let mensagens = Arc::clone(&mensagens);
            move |r| match (r.metodo.as_str(), r.caminho()) {
                ("GET", "/api/mensagens/novas") => Some(RespostaFalsa::json(200, &travar(&novas))),
                ("GET", "/api/mensagens") => {
                    let conversa: i64 = r.parametro("conversa").and_then(|c| c.parse().ok()).unwrap_or_default();
                    let lista: Vec<serde_json::Value> = travar(&mensagens)
                        .iter()
                        .filter(|m| m["conversa_id"] == conversa)
                        .cloned()
                        .collect();
                    Some(RespostaFalsa::json(200, &serde_json::Value::from(lista).to_string()))
                }
                ("POST", "/api/mensagem/visualizar") => Some(RespostaFalsa::json(200, r#"{"sucesso":true}"#)),
                ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                _ => sincronizacao_vazia(r),
            }
        });
        Self { http, novas, mensagens }
    }

    /// O Bruno mandou a `id` na `conversa`: ela é a nova do próximo `/mensagens/novas`.
    fn mensagem_nova(&self, conversa: i64, id: i64) {
        travar(&self.mensagens).push(serde_json::json!({
            "id": id,
            "remetente_id": BRUNO,
            "remetente": "Bruno",
            "conversa_id": conversa,
            "inserida": "2026-11-15T14:00:01.000Z",
            "recebida": true,
            "visualizada": false,
            "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": format!("Mensagem {id}")}],
        }));
        *travar(&self.novas) =
            format!(r#"[{{"conversa_id":{conversa},"mensagem_id":{id},"ate":"2026-11-15T14:00:01.000Z"}}]"#);
    }

    fn buscas_de(&self, conversa: i64) -> usize {
        self.http
            .recebidas()
            .iter()
            .filter(|r| r.caminho() == "/api/mensagens" && r.parametro("conversa") == Some(conversa.to_string()))
            .count()
    }
}

/// O núcleo com o banco em memória e a sessão da Ana (7), com o socket conectado e a lista.
fn nucleo_na_conta(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    servidor: &Servidor,
    socket: &Arc<SocketFalso>,
) -> (Nucleo, ConexaoFalsa) {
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
    let conexao = rt.block_on(async {
        let mut conexao = socket.proxima().await;
        let _login_do_socket = conexao.texto().await;
        let mut estado = nucleo.tempo_real().assinar_estado();
        tokio::time::timeout(PRAZO, estado.wait_for(|e| *e == EstadoConexao::Conectado))
            .await
            .expect("o socket conectou")
            .expect("o cliente existe");
        let mut usuario = nucleo.usuario();
        usuario.wait_for(|u| *u == Some(EU)).await.expect("o usuário da sessão");
        conexao
    });
    let inicio = Instant::now();
    while !nucleo.conversas().atuais().iter().any(|c| c.id == DIRETA) {
        assert!(inicio.elapsed() < PRAZO, "a direta na lista");
        std::thread::sleep(Duration::from_millis(5));
    }
    (nucleo, conexao)
}

fn esperar(ui: &mut Ui, descricao: &str, pronto: impl Fn(&Ui) -> bool) {
    let inicio = Instant::now();
    loop {
        ui.process_posted();
        ui.update_layout();
        if pronto(ui) {
            return;
        }
        assert!(inicio.elapsed() < PRAZO, "não aconteceu em 10 s: {descricao}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// As voltas da tela por [`QUIETO`].
fn sossegar(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < QUIETO {
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// O aviso da plataforma à janela (`on_activate`, `on_deactivate`, `on_minimize`, `on_restore`).
fn avisar(ui: &mut Ui, principal: ComponentId, evento: &str) {
    match evento {
        "on_minimize" => ui.set_form_minimized(principal, true),
        "on_restore" => ui.set_form_minimized(principal, false),
        _ => {}
    }
    ui.fire(principal, evento, &EventArgs::None);
    sossegar(ui);
}

/// O Bruno manda a `id` na `conversa`, o WS 2 chega, e a sincronização busca a conversa; a tela
/// tem as voltas dela.
fn chegou_pelo_ws2(ui: &mut Ui, servidor: &Servidor, conexao: &ConexaoFalsa, conversa: i64, id: i64) {
    servidor.mensagem_nova(conversa, id);
    let antes = servidor.buscas_de(conversa);
    conexao.enviar(r#"{"tipo":2,"titulo":"Bruno","mensagem":"oi"}"#);
    esperar(ui, "a busca da conversa", |_| servidor.buscas_de(conversa) > antes);
    sossegar(ui);
}

fn so_os_avisos(avisos: &mut broadcast::Receiver<Aviso>) -> Vec<Aviso> {
    let mut lidos = Vec::new();
    loop {
        match avisos.try_recv() {
            Ok(aviso @ Aviso::Mostrar(_)) => lidos.push(aviso),
            Ok(Aviso::Fechar(_)) => {}
            Err(TryRecvError::Empty | TryRecvError::Closed) => return lidos,
            Err(TryRecvError::Lagged(_)) => panic!("avisos perdidos"),
        }
    }
}

#[test]
fn a_conversa_aberta_com_a_janela_focada_nao_toca_e_a_sem_foco_toca() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let (nucleo, conexao) = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    // Os sons como o `main` liga, com a saída falsa.
    let saida = SaidaFalsa::default();
    let sons = Sons::novo(Arc::new(saida.clone()), None);
    let tarefa = sons.iniciar(rt.handle(), nucleo.avisos().assinar());
    let mut avisos = nucleo.avisos().assinar();

    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, &nucleo, DIRETA).expect("o chat abre");
    esperar(ui, "a direta aberta", |_| {
        nucleo.uso().situacao().atual().conversa_aberta == Some(DIRETA)
    });
    sossegar(ui);

    // A janela sem o foco (atrás de outro app), com a direta aberta: a nova nela avisa e toca.
    chegou_pelo_ws2(ui, &servidor, &conexao, DIRETA, 1);
    assert_eq!(so_os_avisos(&mut avisos), [Aviso::Mostrar(vec![DIRETA])]);
    esperar(ui, "o som", |_| saida.quantos() == 1);

    // Com o foco: a direta aberta não avisa nem toca; o grupo, sim.
    avisar(ui, principal, "on_activate");
    chegou_pelo_ws2(ui, &servidor, &conexao, DIRETA, 2);
    assert_eq!(so_os_avisos(&mut avisos), [], "a aberta com a janela focada");
    assert_eq!(saida.quantos(), 1, "sem som na conversa que a pessoa está vendo");
    chegou_pelo_ws2(ui, &servidor, &conexao, GRUPO, 3);
    assert_eq!(so_os_avisos(&mut avisos), [Aviso::Mostrar(vec![GRUPO])]);
    esperar(ui, "o som do grupo", |_| saida.quantos() == 2);

    // Sem o foco de novo: a direta volta a tocar.
    avisar(ui, principal, "on_deactivate");
    chegou_pelo_ws2(ui, &servidor, &conexao, DIRETA, 4);
    assert_eq!(so_os_avisos(&mut avisos), [Aviso::Mostrar(vec![DIRETA])]);
    esperar(ui, "o som sem o foco", |_| saida.quantos() == 3);

    // Com o foco e minimizada (o aviso de minimizar sem o de perder o foco): toca.
    avisar(ui, principal, "on_activate");
    avisar(ui, principal, "on_minimize");
    chegou_pelo_ws2(ui, &servidor, &conexao, DIRETA, 5);
    assert_eq!(so_os_avisos(&mut avisos), [Aviso::Mostrar(vec![DIRETA])]);
    esperar(ui, "o som minimizada", |_| saida.quantos() == 4);

    // De volta, com o foco, a pessoa abre o grupo: a troca da conversa aberta chega aos avisos
    // sem outro aviso da janela. O grupo não toca; a direta, que saiu da tela, toca.
    avisar(ui, principal, "on_restore");
    chat::abrir(ui, &nucleo, GRUPO).expect("o grupo abre");
    esperar(ui, "o grupo aberto", |_| {
        nucleo.uso().situacao().atual().conversa_aberta == Some(GRUPO)
    });
    sossegar(ui);
    chegou_pelo_ws2(ui, &servidor, &conexao, GRUPO, 6);
    assert_eq!(so_os_avisos(&mut avisos), [], "o grupo aberto com a janela focada");
    chegou_pelo_ws2(ui, &servidor, &conexao, DIRETA, 7);
    assert_eq!(so_os_avisos(&mut avisos), [Aviso::Mostrar(vec![DIRETA])]);
    esperar(ui, "o som da direta", |_| saida.quantos() == 5);
    tarefa.abort();
}
