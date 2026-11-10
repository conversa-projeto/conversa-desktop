//! O tempo real no núcleo (TODO 1.14; o resto do aceite da 1.13): o `RealtimeClient` do `Nucleo`
//! sobre o socket falso do `conversa-testes`.
//!
//! - trocar o servidor no `ServidorRepositorio` fecha o socket do anterior e conecta no novo, sem
//!   reiniciar, e nunca há dois abertos;
//! - o 401 de uma rota autenticada fecha o socket **antes** de o erro voltar a quem chamou (doc
//!   08 §2.2, item 3: o socket aberto segura o push dos outros aparelhos).

use std::sync::Arc;
use std::time::Duration;

use conversa_dados::{ConfigDoNucleo, Nucleo, TrocaDeServidor};
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, EstadoConexao};
use conversa_rede::{ErroApi, RealtimeClient, ServerConfig, Token};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso};

const LOGIN: &str = r#"{"tipo":1,"token":"tok-da-sessao"}"#;

fn config(texto: &str) -> ServerConfig {
    ServerConfig::a_partir_de(texto).expect("endereço válido")
}

fn nucleo(socket: &Arc<SocketFalso>) -> Nucleo {
    Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            abrir_socket: Some(Arc::clone(socket) as Arc<dyn AbrirSocket>),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo")
}

async fn esperar(cliente: &RealtimeClient, esperado: EstadoConexao) {
    let mut estado = cliente.assinar_estado();
    tokio::time::timeout(Duration::from_secs(5), estado.wait_for(|e| *e == esperado))
        .await
        .unwrap_or_else(|_| panic!("o estado não chegou a {esperado:?}"))
        .expect("o cliente existe");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn trocar_o_servidor_fecha_o_socket_do_anterior_e_conecta_no_novo() {
    let socket = SocketFalso::novo();
    let nucleo = nucleo(&socket);
    nucleo.servidor().salvar(config("um.teste")).expect("salva");
    nucleo.tempo_real().conectar(Token::new("tok-da-sessao"));
    let mut primeira = socket.proxima().await;
    assert_eq!(primeira.url.as_str(), "wss://um.teste/ws/");
    assert_eq!(primeira.texto().await, LOGIN);
    esperar(nucleo.tempo_real(), EstadoConexao::Conectado).await;

    // O assistente (ou a aba "Servidor", FC-804) salva outro.
    assert_eq!(
        nucleo.servidor().salvar(config("https://outro.teste:8443")).ok(),
        Some(TrocaDeServidor::Outro {
            anterior: config("um.teste")
        })
    );
    assert_eq!(primeira.fim().await, Some(1000), "o do anterior fechou normalmente");
    let mut segunda = socket.proxima().await;
    assert_eq!(segunda.url.as_str(), "wss://outro.teste:8443/ws/");
    assert_eq!(segunda.texto().await, LOGIN);
    esperar(nucleo.tempo_real(), EstadoConexao::Conectado).await;

    // O mesmo servidor, escrito de outro jeito, não reabre nada.
    nucleo
        .servidor()
        .salvar(config("https://outro.teste:8443/api"))
        .expect("salva");
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(socket.pedidas(), 2);
    assert_eq!(socket.maximo_de_abertas(), 1, "nunca dois sockets abertos");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_401_do_rest_fecha_o_socket_antes_de_o_erro_voltar() {
    let http = ServidorHttpFalso::subir().await;
    let socket = SocketFalso::novo();
    let nucleo = nucleo(&socket);
    nucleo.servidor().salvar(config(&http.url("/"))).expect("salva");
    nucleo.definir_token(Some(Token::new("tok-da-sessao")));
    nucleo.tempo_real().conectar(Token::new("tok-da-sessao"));
    let mut conexao = socket.proxima().await;
    assert_eq!(conexao.texto().await, LOGIN);
    esperar(nucleo.tempo_real(), EstadoConexao::Conectado).await;

    http.responder(RespostaFalsa::json(401, r#"{"error":"Token inválido ou expirado"}"#));
    let erro = nucleo.api().minhas_permissoes().await;
    assert!(matches!(erro, Err(ErroApi::SessaoExpirada { .. })), "{erro:?}");
    assert_eq!(
        nucleo.tempo_real().estado(),
        EstadoConexao::Desconectado,
        "o socket já estava fechado quando o erro voltou"
    );
    assert_eq!(conexao.fim().await, Some(1000));
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(socket.pedidas(), 1, "não reconecta com o token vencido");
}
