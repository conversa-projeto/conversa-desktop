//! Teste da 2.16 (`TODO.md`, FC-215, PRE-02, DSK-34): a minha presença pelo WS 63 com a janela de
//! verdade do app, sem janela do Windows, com o banco em memória, o servidor falso e o socket falso
//! do `conversa-testes` (nada sai da máquina).
//!
//! - depois do meu WS 60, o 63 vai ativo, sem conversa (a tela da conversa é da Etapa 3);
//! - minimizar (o `on_minimize` do `frmPrincipal`) manda inativo e sem conversa, e voltar (o
//!   `on_restore`) manda ativo de novo; minimizar outra vez sem voltar não manda nada.
//!
//! O tempo parado e o bloqueio da sessão estão nos testes do núcleo (`conversa-dados`), com a fonte
//! da entrada e os eventos do sistema falsos: aqui o app não liga os eventos do Windows (o teste
//! dependeria de alguém mexer no computador).

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::core::{ComponentId, EventArgs, Ui};
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{ConexaoFalsa, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};
use serde_json::{Value, json};

const PRAZO: Duration = Duration::from_secs(10);
/// Quanto esperar para ter certeza de que nada foi mandado.
const NADA_ACONTECE: Duration = Duration::from_millis(400);
const SENHA: &str = "senha-do-teste-da-minha-presenca";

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

/// O servidor falso: o cadastro aberto, a lista da *fixture* e o resto da ressincronização vazio.
async fn servidor() -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    let conversas = fixtures::ler("conversas-casos.json");
    http.despachar(move |r| match (r.metodo.as_str(), r.caminho()) {
        ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
        ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &conversas)),
        _ => sincronizacao_vazia(r),
    });
    http
}

/// O núcleo com o banco em memória, as preferências e o cofre na `pasta`, o servidor e o socket
/// falsos e a sessão aberta (a Ana, da *fixture* do login).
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

/// A próxima presença que o app mandou, como `(ativo, conversa_id)`, com a tela andando enquanto
/// espera.
fn presenca(ui: &mut Ui, ws: &mut ConexaoFalsa) -> (bool, Option<i64>) {
    let inicio = Instant::now();
    loop {
        ui.process_posted();
        let chegados = ws.ja_chegados();
        if let Some(texto) = chegados.first() {
            assert_eq!(chegados.len(), 1, "uma presença por vez: {chegados:?}");
            let valor: Value = serde_json::from_str(texto).expect("JSON");
            assert_eq!(valor["tipo"], json!(63), "não é a presença: {texto}");
            return (valor["ativo"].as_bool().expect("ativo"), valor["conversa_id"].as_i64());
        }
        assert!(inicio.elapsed() < PRAZO, "a presença não foi");
        // O socket falso roda nas threads do runtime: aqui só se espera.
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn nada_mais(ui: &mut Ui, ws: &mut ConexaoFalsa, quando: &str) {
    ui.process_posted();
    std::thread::sleep(NADA_ACONTECE);
    assert_eq!(ws.ja_chegados(), Vec::<String>::new(), "{quando}");
}

fn abrir_principal(ui: &mut Ui) -> ComponentId {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    principal
}

#[test]
fn minimizar_e_voltar_mandam_a_minha_presenca_depois_do_meu_60() {
    let rt = runtime();
    let http = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &http, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = abrir_principal(ui);
    let mut ws = conexao(&rt, &socket);

    // Antes do meu 60, o servidor pode não ter aceitado o login: nada vai.
    nada_mais(ui, &mut ws, "antes do meu 60");
    ws.enviar(r#"{"tipo":60,"usuario_id":7,"online":true,"estado":"ativo"}"#);
    assert_eq!(presenca(ui, &mut ws), (true, None), "à mostra, sem conversa aberta");

    // Minimizou: inativo e sem conversa; minimizar de novo não manda outra.
    ui.fire(principal, "on_minimize", &EventArgs::None);
    assert_eq!(presenca(ui, &mut ws), (false, None), "minimizada");
    ui.fire(principal, "on_minimize", &EventArgs::None);
    nada_mais(ui, &mut ws, "minimizada de novo");

    // Voltou: ativo de novo.
    ui.fire(principal, "on_restore", &EventArgs::None);
    assert_eq!(presenca(ui, &mut ws), (true, None), "restaurada");
}
