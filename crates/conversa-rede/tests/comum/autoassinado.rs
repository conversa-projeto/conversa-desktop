//! Um servidor TLS em `127.0.0.1` com um certificado autoassinado gerado na hora (pelo `ring`),
//! que conta os *handshakes* que terminaram: o cliente que recusa o certificado não deixa terminar.
//! Usado pelos testes do TLS (1.7), do "Testar conexão" (1.13) e do certificado de rede local
//! (registro `2026-11-28-60`, que pede a resposta do Conversa: [`Resposta`]).

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;

/// O que o servidor faz depois do *handshake*.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resposta {
    /// Nada: fecha (os testes da recusa, em que o *handshake* nem termina).
    Nada,
    /// O Conversa sem o token: `401` com `{"error": …}` (o "Testar conexão" e o REST).
    Conversa401,
    /// O *upgrade* do WebSocket.
    WebSocket,
}

pub struct ServidorAutoassinado {
    pub porta: u16,
    /// O certificado folha (o DER), para conferir a impressão guardada.
    pub certificado: CertificateDer<'static>,
    concluidos: Arc<AtomicUsize>,
    tarefa: tokio::task::JoinHandle<()>,
}

impl ServidorAutoassinado {
    pub async fn subir() -> Self {
        Self::subir_com(Resposta::Nada).await
    }

    pub async fn subir_com(resposta: Resposta) -> Self {
        let rcgen::CertifiedKey { cert, signing_key } =
            rcgen::generate_simple_self_signed(vec!["localhost".to_string(), "127.0.0.1".to_string()])
                .expect("certificado autoassinado");
        let certificado = cert.der().clone();
        let chave = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(signing_key.serialize_der()));
        let config = rustls::ServerConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
            .with_safe_default_protocol_versions()
            .expect("versões do TLS")
            .with_no_client_auth()
            .with_single_cert(vec![certificado.clone()], chave)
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
                    let Ok(mut tls) = aceitador.accept(tcp).await else {
                        return;
                    };
                    contador.fetch_add(1, Ordering::SeqCst);
                    match resposta {
                        Resposta::Nada => {}
                        Resposta::Conversa401 => {
                            let mut pedido = [0u8; 4096];
                            let _ = tls.read(&mut pedido).await;
                            let corpo = r#"{"error":"Unauthorized"}"#;
                            let texto = format!(
                                "HTTP/1.1 401 Unauthorized\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{corpo}",
                                corpo.len()
                            );
                            let _ = tls.write_all(texto.as_bytes()).await;
                            let _ = tls.shutdown().await;
                        }
                        Resposta::WebSocket => {
                            if let Ok(mut ws) = tokio_tungstenite::accept_async(tls).await {
                                let _ = ws.close(None).await;
                            }
                        }
                    }
                });
            }
        });
        Self {
            porta,
            certificado,
            concluidos,
            tarefa,
        }
    }

    pub fn concluidos(&self) -> usize {
        self.concluidos.load(Ordering::SeqCst)
    }
}

impl Drop for ServidorAutoassinado {
    fn drop(&mut self) {
        self.tarefa.abort();
    }
}
