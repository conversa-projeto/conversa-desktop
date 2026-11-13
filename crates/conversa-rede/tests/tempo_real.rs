//! O `RealtimeClient` (TODO 1.14, FC-112) contra o socket falso do `conversa-testes`: um
//! WebSocket de verdade, na memória, com o relógio parado do tokio (as esperas de 20 s e de
//! *backoff* passam na hora, e na ordem certa).
//!
//! - os casos do `RealtimeClientTest.kt`: login e eventos, reconexão quando o servidor fecha,
//!   login recusado, o mesmo token, desconectar;
//! - os do desktop: a geração antiga, o *ping*, o *pong* que não volta, o *ping* vazio do
//!   servidor, o *backoff*, o 401 antes de tudo, a troca de token e de servidor, o envio dos tipos
//!   57 e 63 (o registro sem o token nem o conteúdo está no `registro.rs`).

mod comum;

use std::time::Duration;

use comum::autoassinado::ServidorAutoassinado;
use comum::tempo_real::*;
use conversa_rede::http::Url;
use conversa_rede::tempo_real::{AbrirSocket, ConfigTempoReal, EstadoConexao, EventoSocket, espera_com};
use conversa_rede::tls::{ErroDeConexao, MotivoDoCertificado, Tls};
use conversa_rede::{SessaoExpirada, Token};
use serde_json::{Value, json};
use tokio::time::Instant;

#[tokio::test(start_paused = true)]
async fn conecta_em_wss_manda_o_login_e_repassa_os_eventos() {
    let m = montar(rapido());
    let mut eventos = m.cliente.assinar();
    m.cliente.conectar(Token::new("tok"));
    let mut conexao = m.socket.proxima().await;
    assert_eq!(conexao.url.as_str(), "wss://conversa.teste/ws/");
    // O `tipo` como número (doc 01 §6.5): `{"tipo":"1"}` seria ignorado pelo servidor.
    assert_eq!(conexao.texto().await, login("tok"));
    esperar(&m.cliente, EstadoConexao::Conectado).await;

    conexao.enviar(r#"{"tipo":61}"#);
    assert_eq!(proximo(&mut eventos).await, EventoSocket::NovaAtividade);
    // Vários assinantes recebem o mesmo evento.
    let mut outro = m.cliente.assinar();
    conexao.enviar(r#"{"tipo":66}"#);
    assert_eq!(proximo(&mut eventos).await, EventoSocket::ContatosAtualizados);
    assert_eq!(proximo(&mut outro).await, EventoSocket::ContatosAtualizados);
}

#[tokio::test(start_paused = true)]
async fn reconecta_sozinho_quando_o_servidor_fecha_ou_a_conexao_cai() {
    let m = montar(rapido());
    m.cliente.conectar(Token::new("tok"));
    assert_eq!(m.cliente.conexao(), None, "abrindo, ainda sem conexão");
    let mut primeira = m.socket.proxima().await;
    primeira.texto().await;
    esperar(&m.cliente, EstadoConexao::Conectado).await;
    let numero_da_primeira = m.cliente.conexao().expect("a primeira aberta");

    // O `docker restart api`: o servidor fecha com 1001.
    primeira.fechar(1001, "reinício");
    assert_eq!(primeira.fim().await, Some(1001), "o cliente respondeu ao close");
    esperar(&m.cliente, EstadoConexao::Aguardando).await;
    assert_eq!(m.cliente.conexao(), None, "caiu: nenhuma aberta");
    let mut segunda = m.socket.proxima().await;
    assert_eq!(segunda.texto().await, login("tok"), "o login vai de novo");
    esperar(&m.cliente, EstadoConexao::Conectado).await;
    let numero_da_segunda = m.cliente.conexao().expect("a segunda aberta");
    assert_ne!(numero_da_segunda, numero_da_primeira, "cada conexão tem o seu número");

    // O TCP que some, sem close.
    segunda.cair();
    let mut terceira = m.socket.proxima().await;
    terceira.texto().await;
    esperar(&m.cliente, EstadoConexao::Conectado).await;
    let numero_da_terceira = m.cliente.conexao().expect("a terceira aberta");
    assert!(![numero_da_primeira, numero_da_segunda].contains(&numero_da_terceira));
    assert_eq!(m.socket.pedidas(), 3);
    assert_eq!(m.socket.maximo_de_abertas(), 1, "nunca dois sockets abertos");
}

#[tokio::test(start_paused = true)]
async fn o_tipo_0_encerra_a_sessao_e_nao_fica_reconectando() {
    let m = montar(rapido());
    let mut avisos = m.sessao.assinar();
    let mut eventos = m.cliente.assinar();
    m.cliente.conectar(Token::new("velho"));
    let mut conexao = m.socket.proxima().await;
    conexao.texto().await;
    esperar(&m.cliente, EstadoConexao::Conectado).await;

    conexao.enviar(r#"{"tipo":0,"message":"Token inválido ou expirado"}"#);
    assert_eq!(
        proximo(&mut eventos).await,
        EventoSocket::ErroLogin {
            mensagem: "Token inválido ou expirado".into()
        }
    );
    esperar(&m.cliente, EstadoConexao::Desconectado).await;
    assert_eq!(
        conexao.fim().await,
        Some(1000),
        "o cliente fecha: o servidor não fecha sozinho"
    );
    assert_eq!(
        tokio::time::timeout(PRAZO, avisos.recv())
            .await
            .ok()
            .and_then(Result::ok),
        Some(SessaoExpirada {
            detalhe: Some("Token inválido ou expirado".into())
        }),
        "a sessão expira para o app inteiro"
    );
    tokio::time::sleep(Duration::from_secs(60)).await;
    assert_eq!(m.socket.pedidas(), 1, "com o token recusado, não tenta de novo");
}

#[tokio::test(start_paused = true)]
async fn conectar_de_novo_com_o_mesmo_token_nao_abre_outro_socket() {
    let m = montar(rapido());
    m.cliente.conectar(Token::new("tok"));
    m.cliente.conectar(Token::new("tok"));
    let mut conexao = m.socket.proxima().await;
    conexao.texto().await;
    esperar(&m.cliente, EstadoConexao::Conectado).await;
    m.cliente.conectar(Token::new("tok"));
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(m.socket.pedidas(), 1);
}

#[tokio::test(start_paused = true)]
async fn outro_token_reabre_o_socket() {
    let m = montar(rapido());
    m.cliente.conectar(Token::new("a"));
    let mut primeira = m.socket.proxima().await;
    primeira.texto().await;
    esperar(&m.cliente, EstadoConexao::Conectado).await;

    // O servidor ignora um segundo login na mesma conexão (doc 01 §6.2): só reabrindo.
    m.cliente.conectar(Token::new("b"));
    assert_eq!(primeira.fim().await, Some(1000));
    let mut segunda = m.socket.proxima().await;
    assert_eq!(segunda.texto().await, login("b"));
    assert_eq!(m.socket.maximo_de_abertas(), 1);
}

#[tokio::test(start_paused = true)]
async fn desconectar_fecha_e_para_de_tentar() {
    let m = montar(rapido());
    m.cliente.conectar(Token::new("tok"));
    let mut conexao = m.socket.proxima().await;
    conexao.texto().await;
    esperar(&m.cliente, EstadoConexao::Conectado).await;

    assert!(m.cliente.conexao().is_some());
    m.cliente.desconectar();
    assert_eq!(m.cliente.estado(), EstadoConexao::Desconectado, "na hora");
    assert_eq!(m.cliente.conexao(), None, "na hora também");
    assert!(!m.cliente.enviar_sinal(10, serde_json::Map::new()));
    assert_eq!(conexao.fim().await, Some(1000));
    tokio::time::sleep(Duration::from_secs(60)).await;
    assert_eq!(m.socket.pedidas(), 1);
    // Sem token, reconectar não faz nada.
    m.cliente.reconectar_agora();
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(m.socket.pedidas(), 1);
}

#[tokio::test(start_paused = true)]
async fn soltar_o_cliente_fecha_o_socket() {
    let m = montar(rapido());
    m.cliente.conectar(Token::new("tok"));
    let mut conexao = m.socket.proxima().await;
    conexao.texto().await;
    esperar(&m.cliente, EstadoConexao::Conectado).await;
    let clone = m.cliente.clone();
    drop(m.cliente);
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(m.socket.abertas(), 1, "um clone ainda segura o socket");
    drop(clone);
    assert_eq!(conexao.fim().await, Some(1000));
}

#[tokio::test(start_paused = true)]
async fn a_abertura_atrasada_e_as_mensagens_de_uma_geracao_antiga_sao_ignoradas() {
    let m = montar(rapido());
    let mut eventos = m.cliente.assinar();
    m.socket.segurar_as_aberturas(true);
    m.cliente.conectar(Token::new("tok"));
    let mut primeira = m.socket.proxima().await;
    assert_eq!(m.cliente.estado(), EstadoConexao::Conectando);

    // Reabrir no meio da abertura: a primeira é cancelada, e a segunda vale.
    m.cliente.reconectar_agora();
    let mut segunda = m.socket.proxima().await;
    m.socket.segurar_as_aberturas(false);
    segunda.liberar();
    assert_eq!(segunda.texto().await, login("tok"));
    esperar(&m.cliente, EstadoConexao::Conectado).await;
    primeira.liberar();
    assert_eq!(primeira.fim().await, None, "a primeira nunca virou WebSocket");

    // O que a conexão antiga manda depois da troca não chega a ninguém.
    m.cliente.reconectar_agora();
    segunda.enviar(r#"{"tipo":4,"conversa_id":1,"usuario_id":2}"#);
    let mut terceira = m.socket.proxima().await;
    terceira.texto().await;
    esperar(&m.cliente, EstadoConexao::Conectado).await;
    terceira.enviar(r#"{"tipo":61}"#);
    assert_eq!(proximo(&mut eventos).await, EventoSocket::NovaAtividade);
    assert_eq!(segunda.fim().await, Some(1000));
    assert_eq!(
        m.socket.maximo_de_abertas(),
        1,
        "a nova só abre depois que a antiga fechou"
    );
}

#[tokio::test(start_paused = true)]
async fn manda_ping_a_cada_20_s_e_o_pong_que_nao_volta_derruba_a_conexao() {
    let m = montar(rapido());
    m.cliente.conectar(Token::new("tok"));
    let mut primeira = m.socket.proxima().await;
    primeira.texto().await;
    esperar(&m.cliente, EstadoConexao::Conectado).await;

    // Com o *pong* voltando, a conexão fica (o servidor de agora não manda nada por minutos).
    tokio::time::sleep(Duration::from_secs(61)).await;
    assert_eq!(primeira.pings(), 3);
    assert_eq!(m.cliente.estado(), EstadoConexao::Conectado);

    // A conexão morta que não fecha: o *ping* sai e o *pong* não volta até o seguinte.
    primeira.silenciar();
    let silencio = Instant::now();
    esperar_por(&m.cliente, EstadoConexao::Aguardando, Duration::from_secs(60)).await;
    let morta_em = silencio.elapsed();
    assert!(
        morta_em > Duration::from_secs(20) && morta_em <= Duration::from_secs(40),
        "{morta_em:?}"
    );
    let mut segunda = m.socket.proxima().await;
    segunda.texto().await;
    esperar(&m.cliente, EstadoConexao::Conectado).await;
}

#[tokio::test(start_paused = true)]
async fn responde_ao_ping_vazio_do_servidor() {
    let m = montar(rapido());
    m.cliente.conectar(Token::new("tok"));
    let mut conexao = m.socket.proxima().await;
    conexao.texto().await;
    esperar(&m.cliente, EstadoConexao::Conectado).await;
    // Os *pings* de 0 byte do Bun (S46, pegadinha 120).
    conexao.ping();
    conexao.ping();
    let inicio = Instant::now();
    while conexao.pongs() < 2 {
        assert!(inicio.elapsed() < PRAZO, "o pong não veio");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(m.cliente.estado(), EstadoConexao::Conectado);
}

#[tokio::test(start_paused = true)]
async fn a_espera_entre_as_tentativas_cresce_e_volta_ao_comeco_depois_de_conectar() {
    let m = montar(ConfigTempoReal::default());
    m.socket.recusar_as_proximas(3);
    let inicio = Instant::now();
    m.cliente.conectar(Token::new("tok"));

    // Quando cada tentativa saiu, no relógio do tokio (de 5 em 5 ms).
    let mut tentativas = Vec::new();
    while tentativas.len() < 4 {
        if m.socket.pedidas() > tentativas.len() {
            tentativas.push(inicio.elapsed());
            if tentativas.len() < 4 {
                tokio::time::sleep(Duration::from_millis(5)).await;
                assert_eq!(m.cliente.estado(), EstadoConexao::Aguardando);
            }
        }
        assert!(inicio.elapsed() < Duration::from_secs(20), "{tentativas:?}");
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    for (n, par) in tentativas.windows(2).enumerate() {
        let espera = par[1] - par[0];
        let minimo = espera_com(n as u32, 0);
        let maximo = minimo + minimo / 5 + Duration::from_millis(10);
        assert!(
            espera >= minimo && espera <= maximo,
            "espera {n}: {espera:?} ({tentativas:?})"
        );
    }

    // A quarta abriu: as quedas seguidas zeram, e a próxima espera volta a ~1 s.
    let mut conexao = m.socket.proxima().await;
    conexao.texto().await;
    esperar(&m.cliente, EstadoConexao::Conectado).await;
    conexao.fechar(1001, "reinício");
    esperar(&m.cliente, EstadoConexao::Aguardando).await;
    let caiu = Instant::now();
    let mut seguinte = m.socket.proxima().await;
    let espera = caiu.elapsed();
    assert!(
        espera >= Duration::from_secs(1) && espera <= Duration::from_millis(1_210),
        "{espera:?}"
    );
    seguinte.texto().await;
}

#[tokio::test(start_paused = true)]
async fn o_401_de_qualquer_rota_fecha_o_socket_antes_de_tudo() {
    let m = montar(rapido());
    m.cliente.conectar(Token::new("tok"));
    let mut conexao = m.socket.proxima().await;
    conexao.texto().await;
    esperar(&m.cliente, EstadoConexao::Conectado).await;

    // Como o cliente HTTP faz no 401 de uma rota autenticada (1.9).
    m.sessao.avisar(&Token::new("tok"), None);
    assert_eq!(
        m.cliente.estado(),
        EstadoConexao::Desconectado,
        "antes de o aviso chegar ao resto do app"
    );
    assert_eq!(conexao.fim().await, Some(1000));
    tokio::time::sleep(Duration::from_secs(60)).await;
    assert_eq!(m.socket.pedidas(), 1);
}

#[tokio::test(start_paused = true)]
async fn sem_servidor_espera_e_trocar_o_servidor_reconecta_no_novo() {
    let m = montar(rapido());
    m.servidor.send_replace(None);
    m.cliente.conectar(Token::new("tok"));
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(m.cliente.estado(), EstadoConexao::Desconectado);
    assert_eq!(m.socket.pedidas(), 0);

    // O servidor chegou (o assistente da 1.13): conecta com o token que já estava pedido.
    m.servidor.send_replace(Some(config("um.teste")));
    let mut primeira = m.socket.proxima().await;
    assert_eq!(primeira.url.as_str(), "wss://um.teste/ws/");
    primeira.texto().await;
    esperar(&m.cliente, EstadoConexao::Conectado).await;

    // Outro servidor: fecha o do anterior e abre no novo, sem esperar o *backoff*.
    m.servidor
        .send_replace(Some(config("https://outro.teste:8443/conversa")));
    assert_eq!(primeira.fim().await, Some(1000));
    let mut segunda = m.socket.proxima().await;
    assert_eq!(segunda.url.as_str(), "wss://outro.teste:8443/conversa/ws/");
    assert_eq!(segunda.texto().await, login("tok"));
    esperar(&m.cliente, EstadoConexao::Conectado).await;
    assert_eq!(m.socket.maximo_de_abertas(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_troca_para_o_mesmo_servidor_nao_reabre_o_socket() {
    let m = montar(rapido());
    m.servidor.send_replace(None);
    tokio::time::sleep(Duration::from_millis(10)).await;
    // O assistente salva o servidor e a sessão conecta antes de o vigia ver a troca (no
    // `Nucleo`, com as threads do tokio, a conexão chegava a abrir e era trocada por outra).
    m.servidor.send_replace(Some(config("um.teste")));
    m.cliente.conectar(Token::new("tok"));
    let mut conexao = m.socket.proxima().await;
    assert_eq!(conexao.texto().await, login("tok"));
    esperar(&m.cliente, EstadoConexao::Conectado).await;

    // Já conectado, o vigia vê o mesmo endereço outra vez (escrito de outro jeito): nada muda.
    m.servidor.send_replace(Some(config("https://um.teste/")));
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(m.socket.pedidas(), 1, "a troca para o mesmo servidor não reabre");
    assert_eq!(m.cliente.estado(), EstadoConexao::Conectado);
    assert!(m.socket.ja_chegou().await.is_none());
}

#[tokio::test(start_paused = true)]
async fn manda_a_presenca_e_o_sinal_com_os_numeros_do_contrato() {
    let m = montar(rapido());
    assert!(!m.cliente.enviar_presenca(true, None), "sem socket, não vai");
    m.cliente.conectar(Token::new("tok"));
    let mut conexao = m.socket.proxima().await;
    // O que for pedido logo ao conectar vai depois do login.
    esperar(&m.cliente, EstadoConexao::Conectado).await;
    assert!(m.cliente.enviar_presenca(true, Some(42)));
    assert!(m.cliente.enviar_presenca(false, None));
    let mut dados = serde_json::Map::new();
    dados.insert("acao".into(), json!("tela"));
    dados.insert("ativo".into(), json!(true));
    assert!(m.cliente.enviar_sinal(10, dados));

    assert_eq!(conexao.texto().await, login("tok"));
    let json = |texto: String| serde_json::from_str::<Value>(&texto).expect("json");
    assert_eq!(
        json(conexao.texto().await),
        json!({ "tipo": 63, "ativo": true, "conversa_id": 42 })
    );
    assert_eq!(
        json(conexao.texto().await),
        json!({ "tipo": 63, "ativo": false, "conversa_id": null })
    );
    let sinal = json(conexao.texto().await);
    assert_eq!(
        sinal,
        json!({ "tipo": 57, "chamada_id": 10, "dados": { "acao": "tela", "ativo": true } })
    );
    assert!(sinal["tipo"].is_i64() && sinal["chamada_id"].is_i64());
}

#[tokio::test]
async fn o_abridor_do_app_so_abre_wss_e_valida_o_certificado() {
    let tls = Tls::do_sistema().expect("o TLS do sistema");
    let sem_tls = Url::parse("ws://127.0.0.1:9/ws/").expect("url");
    assert!(
        matches!(
            tls.abrir(&sem_tls).await.err(),
            Some(ErroDeConexao::EnderecoInvalido(_))
        ),
        "o tempo real nunca vai sem TLS"
    );

    let servidor = ServidorAutoassinado::subir().await;
    let url = Url::parse(&format!("wss://localhost:{}/ws/", servidor.porta)).expect("url");
    match tls.abrir(&url).await.err() {
        Some(ErroDeConexao::Certificado(recusa)) => {
            assert_eq!(recusa.motivo, MotivoDoCertificado::AutoridadeDesconhecida)
        }
        outro => panic!("o certificado autoassinado passou: {outro:?}"),
    }
    assert_eq!(servidor.concluidos(), 0);
}
