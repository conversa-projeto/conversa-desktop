//! O servidor que demora (TODO 1.16, FC-114): aceita a conexão e não responde nada por um tempo,
//! nem o *handshake* do TLS. Com ele, o teste confere que a tela continua respondendo enquanto a
//! rede espera (critério 3 do doc 07 §8). Serve para `http://` e para `https://`: o cliente fica
//! esperando a resposta, ou o *handshake*, até o prazo dele.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use tokio::io::AsyncReadExt;
use tokio::net::TcpListener;

/// A demora do TODO: pelo menos o maior prazo do app (o teste do servidor, 10 s; a conexão do
/// HTTP, 15 s; a leitura, 30 s).
pub const DEMORA_DO_SERVIDOR_LENTO: Duration = Duration::from_secs(30);

/// O servidor. Para de aceitar quando é largado (as conexões abertas terminam a demora delas).
pub struct ServidorLento {
    porta: u16,
    conexoes: Arc<AtomicUsize>,
    tarefa: tokio::task::JoinHandle<()>,
}

impl ServidorLento {
    /// Sobe numa porta livre de `127.0.0.1`: cada conexão fica aberta, lida e sem resposta, por
    /// `demora`, e então fecha. Precisa de um runtime do tokio.
    pub async fn subir(demora: Duration) -> Self {
        let ouvinte = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("o servidor lento precisa de uma porta livre");
        let porta = ouvinte
            .local_addr()
            .map(|e| e.port())
            .expect("a porta do servidor lento");
        let conexoes = Arc::new(AtomicUsize::new(0));
        let tarefa = {
            let conexoes = Arc::clone(&conexoes);
            tokio::spawn(async move {
                while let Ok((mut conexao, _)) = ouvinte.accept().await {
                    conexoes.fetch_add(1, Ordering::SeqCst);
                    tokio::spawn(async move {
                        // Lê e descarta o que chegar (a requisição, o `ClientHello`), sem responder;
                        // o cliente que desiste fecha antes.
                        let mut lixo = [0u8; 1024];
                        let _ = tokio::time::timeout(demora, async {
                            while let Ok(lidos) = conexao.read(&mut lixo).await {
                                if lidos == 0 {
                                    break;
                                }
                            }
                        })
                        .await;
                    });
                }
            })
        };
        Self {
            porta,
            conexoes,
            tarefa,
        }
    }

    pub fn porta(&self) -> u16 {
        self.porta
    }

    /// Quantas conexões chegaram (para o teste saber que o pedido está mesmo esperando).
    pub fn conexoes(&self) -> usize {
        self.conexoes.load(Ordering::SeqCst)
    }
}

impl Drop for ServidorLento {
    fn drop(&mut self) {
        self.tarefa.abort();
    }
}

#[cfg(test)]
mod testes {
    use std::time::Instant;

    use tokio::io::AsyncWriteExt;
    use tokio::net::TcpStream;

    use super::*;

    #[tokio::test]
    async fn aceita_le_e_nao_responde_ate_a_demora() {
        let lento = ServidorLento::subir(Duration::from_millis(300)).await;
        let mut conexao = TcpStream::connect(("127.0.0.1", lento.porta())).await.expect("conecta");
        conexao
            .write_all(b"GET / HTTP/1.1\r\nHost: x\r\n\r\n")
            .await
            .expect("manda");
        let inicio = Instant::now();
        let mut resposta = Vec::new();
        let lidos = tokio::time::timeout(Duration::from_secs(5), conexao.read_to_end(&mut resposta))
            .await
            .expect("fecha depois da demora")
            .expect("lê");
        assert_eq!(lidos, 0, "nada de resposta");
        assert!(inicio.elapsed() >= Duration::from_millis(250), "{:?}", inicio.elapsed());
        assert_eq!(lento.conexoes(), 1);
    }
}
