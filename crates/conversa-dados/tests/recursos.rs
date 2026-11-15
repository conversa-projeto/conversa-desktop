//! Teste da 4.12 (`TODO.md`, FC-419, GER-08; ≈ K `RecursosRepositorio`): os recursos do servidor
//! pelo núcleo, com o servidor e o socket falsos.
//!
//! - sem sessão, desconhecidos e nada pedido; o `GET /recursos` no começo de cada sessão, e o fim
//!   da sessão esquece (outra conta lê os dela);
//! - a primeira conexão do socket não lê de novo; cada reconexão lê (S10);
//! - sem resposta, fica o que já se sabia e tenta de novo depois da pausa, até conseguir; a sessão
//!   que muda larga a tentativa;
//! - com a leitura desligada (os testes que não são dela), nada é pedido.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use conversa_dados::{ConfigDoNucleo, ConfigDosRecursos, Nucleo};
use conversa_modelo::Segredo;
use conversa_modelo::sessao::Sessao;
use conversa_modelo::sistema::Recursos;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, ConfigTempoReal, EstadoConexao};
use conversa_testes::{ConexaoFalsa, RespostaFalsa, ServidorHttpFalso, SocketFalso, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(5);
/// Quanto esperar para ter certeza de que algo **não** foi pedido.
const NADA_ACONTECE: Duration = Duration::from_millis(300);
const ROTA: &str = "/api/recursos";
/// A pausa entre as tentativas, curta no teste (no app, 30 s).
const PAUSA: Duration = Duration::from_millis(100);
const SO_TRANSCRICAO: &str = r#"{"transcricao":true,"ia":false,"conhecimento":true}"#;
const COM_IA: &str = r#"{"transcricao":false,"ia":true,"conhecimento":false}"#;

/// O que o servidor responde no `GET /recursos`: o status e o corpo.
type Resposta = Arc<Mutex<(u16, &'static str)>>;

async fn servidor(resposta: &Resposta) -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    let resposta = Arc::clone(resposta);
    http.despachar(move |r| {
        if r.metodo == "GET" && r.caminho() == ROTA {
            let (status, corpo) = *resposta.lock().unwrap_or_else(PoisonError::into_inner);
            let corpo = if status == 200 {
                corpo
            } else {
                r#"{"error":"fora do ar"}"#
            };
            return Some(RespostaFalsa::json(status, corpo));
        }
        sincronizacao_vazia(r).or_else(|| Some(RespostaFalsa::json(500, r#"{"error":"fora do teste"}"#)))
    });
    http
}

fn nucleo(http: &ServidorHttpFalso, socket: &Arc<SocketFalso>, ler: bool) -> Nucleo {
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            tempo_real: ConfigTempoReal {
                espera: |_| Duration::from_millis(50),
                ..ConfigTempoReal::default()
            },
            abrir_socket: Some(Arc::clone(socket) as Arc<dyn AbrirSocket>),
            recursos: ConfigDosRecursos {
                ler,
                repetir_apos: PAUSA,
            },
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    nucleo
        .servidor()
        .salvar(ServerConfig::a_partir_de(&http.url("/")).expect("endereço"))
        .expect("salva");
    nucleo
}

fn sessao(usuario_id: i64) -> Sessao {
    Sessao {
        token: Segredo::new(format!("tok-da-sessao-{usuario_id}")),
        usuario_id,
        nome: "Ana Souza".into(),
        email: None,
        telefone: None,
        avatar_identificador: None,
        dispositivo_id: Some(12),
    }
}

fn pedidos(http: &ServidorHttpFalso) -> usize {
    http.recebidas_em("GET", ROTA).len()
}

fn responder(resposta: &Resposta, status: u16, corpo: &'static str) {
    *resposta.lock().unwrap_or_else(PoisonError::into_inner) = (status, corpo);
}

fn so_transcricao() -> Recursos {
    Recursos {
        transcricao: true,
        ia: false,
        conhecimento: true,
    }
}

fn com_ia() -> Recursos {
    Recursos {
        transcricao: false,
        ia: true,
        conhecimento: false,
    }
}

async fn esperar(nucleo: &Nucleo, o_que: &str, pronto: impl Fn(Option<Recursos>) -> bool) {
    let inicio = Instant::now();
    while !pronto(nucleo.recursos().recursos().atual()) {
        assert!(
            inicio.elapsed() < PRAZO,
            "não chegou: {o_que} ({:?})",
            nucleo.recursos().recursos().atual()
        );
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

/// A próxima conexão do socket, com o login dela, e o estado `Conectado`.
async fn conectou(nucleo: &Nucleo, socket: &SocketFalso) -> ConexaoFalsa {
    let mut conexao = tokio::time::timeout(PRAZO, socket.proxima())
        .await
        .expect("o socket abre");
    let login = conexao.texto().await;
    assert!(login.contains(r#""tipo":1"#), "o login do socket: {login}");
    let mut estado = nucleo.tempo_real().assinar_estado();
    tokio::time::timeout(PRAZO, estado.wait_for(|e| *e == EstadoConexao::Conectado))
        .await
        .expect("conectado")
        .expect("o cliente existe");
    conexao
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn os_recursos_chegam_a_cada_sessao_e_o_fim_da_sessao_esquece() {
    let resposta: Resposta = Arc::new(Mutex::new((200, SO_TRANSCRICAO)));
    let http = servidor(&resposta).await;
    let socket = SocketFalso::novo();
    let nucleo = nucleo(&http, &socket, true);

    // Sem sessão: desconhecidos, e nada é pedido.
    tokio::time::sleep(NADA_ACONTECE).await;
    assert_eq!(nucleo.recursos().recursos().atual(), None);
    assert!(!nucleo.recursos().ia_ligada());
    assert_eq!(pedidos(&http), 0);

    // A sessão lê uma vez; a primeira conexão do socket não lê de novo.
    nucleo.sessao().salvar(sessao(7)).await;
    esperar(&nucleo, "os recursos da sessão", |r| r == Some(so_transcricao())).await;
    assert!(!nucleo.recursos().ia_ligada(), "a IA desligada no servidor");
    let _conexao = conectou(&nucleo, &socket).await;
    tokio::time::sleep(NADA_ACONTECE).await;
    assert_eq!(pedidos(&http), 1, "a primeira conexão não lê de novo");
    let pedido = &http.recebidas_em("GET", ROTA)[0];
    assert_eq!(
        pedido.cabecalho("authorization"),
        Some("Bearer tok-da-sessao-7"),
        "com o token da sessão"
    );

    // O fim da sessão esquece; a conta seguinte lê os dela.
    nucleo.sair_da_conta().await;
    esperar(&nucleo, "o fim esquece", |r| r.is_none()).await;
    responder(&resposta, 200, COM_IA);
    nucleo.sessao().salvar(sessao(8)).await;
    esperar(&nucleo, "os recursos da outra conta", |r| r == Some(com_ia())).await;
    assert!(nucleo.recursos().ia_ligada());
    tokio::time::sleep(NADA_ACONTECE).await;
    assert_eq!(pedidos(&http), 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cada_reconexao_le_de_novo_e_sem_resposta_fica_o_que_se_sabia_ate_conseguir() {
    let resposta: Resposta = Arc::new(Mutex::new((200, SO_TRANSCRICAO)));
    let http = servidor(&resposta).await;
    let socket = SocketFalso::novo();
    let nucleo = nucleo(&http, &socket, true);
    nucleo.sessao().salvar(sessao(7)).await;
    esperar(&nucleo, "os recursos da sessão", |r| r == Some(so_transcricao())).await;
    let conexao = conectou(&nucleo, &socket).await;
    tokio::time::sleep(NADA_ACONTECE).await;
    assert_eq!(pedidos(&http), 1);

    // O administrador ligou a IA: a reconexão lê de novo (S10).
    responder(&resposta, 200, COM_IA);
    conexao.cair();
    let conexao = conectou(&nucleo, &socket).await;
    esperar(&nucleo, "a IA ligada depois da reconexão", |r| r == Some(com_ia())).await;
    assert_eq!(pedidos(&http), 2);

    // Fora do ar: fica o que já se sabia, e tenta de novo depois da pausa.
    responder(&resposta, 500, "");
    conexao.cair();
    let _conexao = conectou(&nucleo, &socket).await;
    let inicio = Instant::now();
    while pedidos(&http) < 5 {
        assert!(inicio.elapsed() < PRAZO, "as tentativas: {}", pedidos(&http));
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert!(
        inicio.elapsed() >= PAUSA,
        "com a pausa entre as tentativas: {:?}",
        inicio.elapsed()
    );
    assert_eq!(
        nucleo.recursos().recursos().atual(),
        Some(com_ia()),
        "fica o que se sabia"
    );
    responder(&resposta, 200, SO_TRANSCRICAO);
    esperar(&nucleo, "a tentativa que deu certo", |r| r == Some(so_transcricao())).await;
    let depois = pedidos(&http);
    tokio::time::sleep(NADA_ACONTECE).await;
    assert_eq!(pedidos(&http), depois, "conseguiu: para de tentar");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_sessao_que_muda_larga_a_tentativa_e_desligado_nada_e_pedido() {
    let resposta: Resposta = Arc::new(Mutex::new((500, "")));
    let http = servidor(&resposta).await;
    let socket = SocketFalso::novo();
    let nucleo = nucleo(&http, &socket, true);

    // A conta 7 não consegue; ela sai, e as tentativas param.
    nucleo.sessao().salvar(sessao(7)).await;
    let inicio = Instant::now();
    while pedidos(&http) < 2 {
        assert!(inicio.elapsed() < PRAZO, "as tentativas da conta 7");
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert_eq!(nucleo.recursos().recursos().atual(), None);
    nucleo.sair_da_conta().await;
    tokio::time::sleep(PAUSA * 2).await;
    let parado = pedidos(&http);
    tokio::time::sleep(NADA_ACONTECE).await;
    assert_eq!(pedidos(&http), parado, "sem sessão, nenhuma tentativa");

    // A conta 8 lê os dela, com o token dela.
    responder(&resposta, 200, COM_IA);
    nucleo.sessao().salvar(sessao(8)).await;
    esperar(&nucleo, "os recursos da conta 8", |r| r == Some(com_ia())).await;
    let ultimo = http.recebidas_em("GET", ROTA).pop().expect("o pedido");
    assert_eq!(ultimo.cabecalho("authorization"), Some("Bearer tok-da-sessao-8"));

    // Desligado: nada é pedido, nem com sessão.
    let http = servidor(&resposta).await;
    let socket = SocketFalso::novo();
    let desligado = nucleo_desligado(&http, &socket);
    desligado.sessao().salvar(sessao(9)).await;
    let _conexao = conectou(&desligado, &socket).await;
    tokio::time::sleep(NADA_ACONTECE).await;
    assert_eq!(pedidos(&http), 0);
    assert_eq!(desligado.recursos().recursos().atual(), None);
}

fn nucleo_desligado(http: &ServidorHttpFalso, socket: &Arc<SocketFalso>) -> Nucleo {
    nucleo(http, socket, false)
}
