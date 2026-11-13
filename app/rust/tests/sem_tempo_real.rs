//! Teste da 2.18 (`TODO.md`, FC-214, GER-02; W `App.vue`): a faixa "sem conexão em tempo real"
//! com a janela de verdade do app, sem janela do Windows, com o banco em memória, o servidor falso
//! e o socket falso do `conversa-testes` (nada sai da máquina).
//!
//! - conectado, sem a faixa;
//! - o socket cai (e o *backoff* do teste é de 60 s): a faixa aparece no alto, com o texto do web
//!   acentuado, depois do prazo (aqui, 300 ms; no app, 5 s);
//! - o "Tentar agora" abre o socket na hora, e a faixa some.
//!
//! O prazo, a busca de 8 s, a regra D14 e o fim da sessão estão nos testes do núcleo
//! (`crates/conversa-dados/tests/sem_tempo_real.rs`).

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::core::{ComponentId, Ui};
use conversa::generated::FrmPrincipal;
use conversa_banco::Banco;
use conversa_dados::{ConfigDaConexao, ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, ConfigTempoReal};
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{ConexaoFalsa, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
/// O *backoff*: o socket não volta sozinho durante o teste.
const BACKOFF: Duration = Duration::from_secs(60);
/// A faixa, encurtada (no app, 5 s).
const FAIXA_DEPOIS: Duration = Duration::from_millis(300);
const SENHA: &str = "senha-do-teste-da-faixa";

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
/// falsos, os tempos encurtados e a sessão aberta (a Ana, da *fixture* do login).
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
            tempo_real: ConfigTempoReal {
                espera: |_| BACKOFF,
                ..ConfigTempoReal::default()
            },
            abrir_socket: Some(Arc::clone(socket) as Arc<dyn AbrirSocket>),
            conexao: ConfigDaConexao {
                faixa_depois: FAIXA_DEPOIS,
                ..ConfigDaConexao::default()
            },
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

/// A próxima conexão do socket, com o login dela.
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
        if pronto(ui) {
            return true;
        }
        if inicio.elapsed() > PRAZO {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn abrir_principal(ui: &mut Ui) -> ComponentId {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    principal
}

fn com_faixa(ui: &Ui) -> bool {
    FrmPrincipal::components(ui).is_some_and(|c| c.pnlSemTempoReal.visible(ui))
}

#[test]
fn o_socket_fora_do_ar_mostra_a_faixa_e_tentar_agora_a_tira() {
    let rt = runtime();
    let http = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &http, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let _principal = abrir_principal(ui);
    let ws = conexao(&rt, &socket);

    // Conectado: sem a faixa.
    std::thread::sleep(FAIXA_DEPOIS * 2);
    ui.process_posted();
    assert!(!com_faixa(ui), "conectado, sem a faixa");

    // Caiu, e o backoff é longo: a faixa no alto, com o texto do web acentuado.
    let caiu = Instant::now();
    ws.cair();
    assert!(esperar(ui, com_faixa), "a faixa não apareceu");
    assert!(
        caiu.elapsed() >= FAIXA_DEPOIS,
        "a faixa veio cedo: {:?}",
        caiu.elapsed()
    );
    let c = FrmPrincipal::components(ui).expect("principal");
    assert_eq!(
        c.lblSemTempoReal.text(ui),
        "Conexão em tempo real indisponível — usando atualização periódica"
    );
    assert!(c.btnTentarAgora.visible(ui));

    // "Tentar agora": abre na hora, e a faixa some.
    assert!(ui.click(c.btnTentarAgora.id));
    let _volta = conexao(&rt, &socket);
    assert!(esperar(ui, |ui| !com_faixa(ui)), "a faixa não saiu");
    assert_eq!(socket.pedidas(), 2, "uma conexão pelo \"Tentar agora\"");
}
