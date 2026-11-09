//! Teste da 1.7 (`TODO.md`, FC-106): o TLS do app recusa um servidor TLS local de certificado
//! autoassinado, no REST e no WebSocket, com o motivo que a tela transforma no guia do mkcert, e
//! nada chega ao servidor (o *handshake* não termina).
//!
//! Com o servidor de desenvolvimento no ar, `cargo test -p conversa-rede --test tls -- --ignored`
//! confere o outro lado: conecta pela CA do mkcert instalada no Windows, sem desligar nada, e
//! recusa um nome que chega ao mesmo nginx mas não está no certificado.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use conversa_rede::tls::{ErroDeConexao, MotivoDoCertificado, Tls, certificado_recusado};
use rustls::pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer};
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;

/// Um servidor TLS em `127.0.0.1` com um certificado autoassinado gerado na hora, que conta os
/// *handshakes* que terminaram (o cliente que recusa o certificado não deixa terminar).
struct ServidorAutoassinado {
    porta: u16,
    concluidos: Arc<AtomicUsize>,
    tarefa: tokio::task::JoinHandle<()>,
}

impl ServidorAutoassinado {
    async fn subir() -> Self {
        let rcgen::CertifiedKey { cert, signing_key } =
            rcgen::generate_simple_self_signed(vec!["localhost".to_string(), "127.0.0.1".to_string()])
                .expect("certificado autoassinado");
        let chave = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(signing_key.serialize_der()));
        let config = rustls::ServerConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
            .with_safe_default_protocol_versions()
            .expect("versões do TLS")
            .with_no_client_auth()
            .with_single_cert(vec![cert.der().clone()], chave)
            .expect("o certificado no servidor");
        let aceitador = TlsAcceptor::from(Arc::new(config));
        let ouvinte = TcpListener::bind("127.0.0.1:0").await.expect("porta livre");
        let porta = ouvinte.local_addr().expect("endereço").port();
        let concluidos = Arc::new(AtomicUsize::new(0));
        let contador = Arc::clone(&concluidos);
        let tarefa = tokio::spawn(async move {
            while let Ok((tcp, _)) = ouvinte.accept().await {
                let aceitador = aceitador.clone();
                let contador = Arc::clone(&contador);
                tokio::spawn(async move {
                    if aceitador.accept(tcp).await.is_ok() {
                        contador.fetch_add(1, Ordering::SeqCst);
                    }
                });
            }
        });
        Self {
            porta,
            concluidos,
            tarefa,
        }
    }

    fn concluidos(&self) -> usize {
        self.concluidos.load(Ordering::SeqCst)
    }
}

impl Drop for ServidorAutoassinado {
    fn drop(&mut self) {
        self.tarefa.abort();
    }
}

#[tokio::test]
async fn o_rest_recusa_o_certificado_autoassinado() {
    let servidor = ServidorAutoassinado::subir().await;
    let http = Tls::do_sistema()
        .expect("o TLS do sistema")
        .cliente_http()
        .build()
        .expect("o cliente HTTP");

    let url = format!("https://127.0.0.1:{}/api/usuario/permissoes", servidor.porta);
    let erro = match http.get(&url).send().await {
        Ok(resposta) => panic!("o certificado autoassinado passou: HTTP {}", resposta.status()),
        Err(erro) => erro,
    };
    let recusa =
        certificado_recusado(&erro).unwrap_or_else(|| panic!("sem o certificado recusado nas causas: {erro:?}"));
    assert_eq!(
        recusa.motivo,
        MotivoDoCertificado::AutoridadeDesconhecida,
        "{}",
        recusa.detalhe
    );
    assert_eq!(servidor.concluidos(), 0, "o handshake não pode terminar");
}

#[tokio::test]
async fn o_websocket_recusa_o_certificado_autoassinado() {
    let servidor = ServidorAutoassinado::subir().await;
    let tls = Tls::do_sistema().expect("o TLS do sistema");

    let url = format!("wss://127.0.0.1:{}/ws/", servidor.porta);
    match tls.abrir_websocket(&url).await {
        Ok(_) => panic!("o certificado autoassinado passou no WebSocket"),
        Err(ErroDeConexao::Certificado(recusa)) => {
            assert_eq!(
                recusa.motivo,
                MotivoDoCertificado::AutoridadeDesconhecida,
                "{}",
                recusa.detalhe
            );
        }
        Err(outro) => panic!("esperava o certificado recusado: {outro}"),
    }
    // O mesmo pelo nome: `localhost` está no certificado, e o que falta é a confiança.
    match tls.conectar("localhost", servidor.porta).await {
        Ok(_) => panic!("o certificado autoassinado passou pelo nome"),
        Err(ErroDeConexao::Certificado(recusa)) => {
            assert_eq!(recusa.motivo, MotivoDoCertificado::AutoridadeDesconhecida);
        }
        // `localhost` pode dar primeiro o `::1`, onde ninguém escuta: o teste é do IPv4.
        Err(ErroDeConexao::Falha(texto)) if texto.starts_with("TCP") => {}
        Err(outro) => panic!("esperava o certificado recusado: {outro}"),
    }
    assert_eq!(servidor.concluidos(), 0, "o handshake não pode terminar");
}

#[tokio::test]
async fn endereco_errado_nao_conecta() {
    let tls = Tls::do_sistema().expect("o TLS do sistema");
    for url in ["https://localhost/ws/", "ws://localhost/ws/", "nada"] {
        match tls.abrir_websocket(url).await {
            Err(ErroDeConexao::EnderecoInvalido(_)) => {}
            Err(outro) => panic!("{url}: esperava endereço inválido, veio {outro}"),
            Ok(_) => panic!("{url}: conectou"),
        }
    }
}

/// O servidor de desenvolvimento (`docs/desenvolvimento/servidor-de-dev.md` §2): o certificado do
/// mkcert, com a CA dele instalada no repositório do usuário. `CONVERSA_SERVIDOR` troca o
/// endereço (padrão `https://localhost`).
#[tokio::test]
#[ignore = "precisa do servidor de desenvolvimento no ar e da CA do mkcert instalada"]
async fn conecta_ao_servidor_de_desenvolvimento_pela_ca_do_mkcert() {
    let servidor = std::env::var("CONVERSA_SERVIDOR").unwrap_or_else(|_| "https://localhost".into());
    let servidor = servidor.trim_end_matches('/');
    let tls = Tls::do_sistema().expect("o TLS do sistema");
    let http = tls.cliente_http().build().expect("o cliente HTTP");

    // REST: rota protegida sem token → 401 (é o Conversa, pela CA do mkcert).
    let resposta = http
        .get(format!("{servidor}/api/usuario/permissoes"))
        .send()
        .await
        .unwrap_or_else(|e| panic!("o REST não passou pelo TLS: {e:?}"));
    assert_eq!(resposta.status().as_u16(), 401);

    // WebSocket: o *upgrade* passa pelo mesmo TLS (sem login; fecha em seguida).
    let ws = format!("{}/ws/", servidor.replacen("https://", "wss://", 1));
    let mut socket = tls
        .abrir_websocket(&ws)
        .await
        .unwrap_or_else(|e| panic!("o WebSocket não passou pelo TLS: {e}"));
    let _ = socket.close(None).await;

    // Um nome que chega ao mesmo nginx mas não está no certificado do mkcert: recusado.
    if servidor == "https://localhost" {
        let erro = match http.get("https://[::1]/api/usuario/permissoes").send().await {
            Ok(resposta) => panic!("o [::1] passou: HTTP {}", resposta.status()),
            Err(erro) => erro,
        };
        let recusa = certificado_recusado(&erro).unwrap_or_else(|| panic!("sem o certificado recusado: {erro:?}"));
        assert_eq!(recusa.motivo, MotivoDoCertificado::OutroEndereco, "{}", recusa.detalhe);
    }
}
