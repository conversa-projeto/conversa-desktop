//! Um servidor TLS em `127.0.0.1` com um certificado autoassinado gerado na hora (pelo `ring`),
//! que conta os *handshakes* que terminaram: o cliente que recusa o certificado não deixa terminar.
//! Usado pelos testes do TLS (1.7) e do "Testar conexão" (1.13).

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use rustls::pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer};
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;

pub struct ServidorAutoassinado {
    pub porta: u16,
    concluidos: Arc<AtomicUsize>,
    tarefa: tokio::task::JoinHandle<()>,
}

impl ServidorAutoassinado {
    pub async fn subir() -> Self {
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

    pub fn concluidos(&self) -> usize {
        self.concluidos.load(Ordering::SeqCst)
    }
}

impl Drop for ServidorAutoassinado {
    fn drop(&mut self) {
        self.tarefa.abort();
    }
}
