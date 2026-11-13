//! O *fake* do socket (TODO 1.4 e 1.14; ≈ o `MockWebServer` com `webSocketUpgrade` do
//! `RealtimeClientTest.kt`): um [`AbrirSocket`] que, em vez do TCP e do TLS, abre um fluxo na
//! memória, com um servidor WebSocket de verdade (o `tungstenite`) do outro lado.
//!
//! Cada abertura vira uma [`ConexaoFalsa`], que o teste pega com [`SocketFalso::proxima`]: o que
//! o cliente mandou, e o que o servidor manda, fecha, deixa cair ou deixa de responder. O
//! servidor responde aos *pings* sozinho, como o de verdade, até ser [silenciado](ConexaoFalsa::silenciar).
//!
//! Sem rede nenhuma: serve com o relógio parado do tokio (`#[tokio::test(start_paused = true)]`).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use conversa_rede::http::Url;
use conversa_rede::tempo_real::{AbrindoFluxo, AbrirSocket, Fluxo};
use conversa_rede::tls::ErroDeConexao;
use futures_util::{SinkExt, StreamExt};
use tokio::io::DuplexStream;
use tokio::sync::{Mutex, Notify, mpsc};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::protocol::CloseFrame;

/// Quanto os auxiliares esperam antes de reprovar o teste (no relógio do tokio).
pub const PRAZO_DO_SOCKET_FALSO: Duration = Duration::from_secs(5);

/// O servidor WebSocket falso. Compartilhado: o cliente abre por ele, o teste olha por ele.
#[derive(Debug)]
pub struct SocketFalso {
    novas: mpsc::UnboundedSender<ConexaoFalsa>,
    chegadas: Mutex<mpsc::UnboundedReceiver<ConexaoFalsa>>,
    contagem: Arc<Contagem>,
    recusar: AtomicUsize,
    segurar: AtomicBool,
}

#[derive(Debug, Default)]
struct Contagem {
    pedidas: AtomicUsize,
    abertas: AtomicUsize,
    maximo_de_abertas: AtomicUsize,
}

impl SocketFalso {
    pub fn novo() -> Arc<Self> {
        let (novas, chegadas) = mpsc::unbounded_channel();
        Arc::new(Self {
            novas,
            chegadas: Mutex::new(chegadas),
            contagem: Arc::default(),
            recusar: AtomicUsize::new(0),
            segurar: AtomicBool::new(false),
        })
    }

    /// As próximas `quantas` aberturas falham (como uma porta fechada).
    pub fn recusar_as_proximas(&self, quantas: usize) {
        self.recusar.store(quantas, Ordering::SeqCst);
    }

    /// Com `true`, o servidor das próximas aberturas só aceita o WebSocket quando o teste
    /// [liberar](ConexaoFalsa::liberar): a abertura fica no meio.
    pub fn segurar_as_aberturas(&self, segurar: bool) {
        self.segurar.store(segurar, Ordering::SeqCst);
    }

    /// Quantas vezes o cliente tentou abrir (as recusadas também).
    pub fn pedidas(&self) -> usize {
        self.contagem.pedidas.load(Ordering::SeqCst)
    }

    /// Quantos WebSockets estão abertos agora (aceitos e ainda não fechados).
    pub fn abertas(&self) -> usize {
        self.contagem.abertas.load(Ordering::SeqCst)
    }

    /// O máximo de WebSockets abertos ao mesmo tempo, desde o começo.
    pub fn maximo_de_abertas(&self) -> usize {
        self.contagem.maximo_de_abertas.load(Ordering::SeqCst)
    }

    /// A próxima conexão que o cliente abriu (as recusadas não contam).
    ///
    /// # Panics
    /// Se nenhuma chegar no [`PRAZO_DO_SOCKET_FALSO`].
    pub async fn proxima(&self) -> ConexaoFalsa {
        let mut chegadas = self.chegadas.lock().await;
        match tokio::time::timeout(PRAZO_DO_SOCKET_FALSO, chegadas.recv()).await {
            Ok(Some(conexao)) => conexao,
            _ => panic!("o cliente não abriu outra conexão"),
        }
    }

    /// A próxima conexão, se já chegou alguma.
    pub async fn ja_chegou(&self) -> Option<ConexaoFalsa> {
        self.chegadas.lock().await.try_recv().ok()
    }

    /// Gasta uma das recusas pedidas, se houver.
    fn tirar_uma_recusa(&self) -> bool {
        let mut restantes = self.recusar.load(Ordering::SeqCst);
        while restantes > 0 {
            match self
                .recusar
                .compare_exchange(restantes, restantes - 1, Ordering::SeqCst, Ordering::SeqCst)
            {
                Ok(_) => return true,
                Err(agora) => restantes = agora,
            }
        }
        false
    }
}

impl AbrirSocket for SocketFalso {
    fn abrir<'a>(&'a self, url: &'a Url) -> AbrindoFluxo<'a> {
        Box::pin(async move {
            self.contagem.pedidas.fetch_add(1, Ordering::SeqCst);
            if self.tirar_uma_recusa() {
                return Err(ErroDeConexao::Falha("recusada pelo socket falso".into()));
            }
            let (cliente, servidor) = tokio::io::duplex(64 * 1024);
            let (comandos, fila_de_comandos) = mpsc::unbounded_channel();
            let (avisos, recebidos) = mpsc::unbounded_channel();
            let liberar = Arc::new(Notify::new());
            let pings = Arc::new(AtomicUsize::new(0));
            let pongs = Arc::new(AtomicUsize::new(0));
            tokio::spawn(lado_do_servidor(LadoDoServidor {
                fluxo: servidor,
                comandos: fila_de_comandos,
                avisos,
                liberar: self.segurar.load(Ordering::SeqCst).then(|| Arc::clone(&liberar)),
                pings: Arc::clone(&pings),
                pongs: Arc::clone(&pongs),
                contagem: Arc::clone(&self.contagem),
            }));
            // Sem o teste ouvindo, a conexão segue do mesmo jeito.
            let _ = self.novas.send(ConexaoFalsa {
                url: url.clone(),
                comandos,
                recebidos,
                liberar,
                pings,
                pongs,
            });
            Ok(Box::new(cliente) as Box<dyn Fluxo>)
        })
    }
}

/// Uma conexão do cliente com o [`SocketFalso`], pelo lado do servidor.
#[derive(Debug)]
pub struct ConexaoFalsa {
    /// O endereço que o cliente abriu.
    pub url: Url,
    comandos: mpsc::UnboundedSender<Comando>,
    recebidos: mpsc::UnboundedReceiver<Recebido>,
    liberar: Arc<Notify>,
    pings: Arc<AtomicUsize>,
    pongs: Arc<AtomicUsize>,
}

#[derive(Debug)]
enum Comando {
    Enviar(String),
    Ping,
    Fechar(u16, String),
    Cair,
    Silenciar,
}

#[derive(Debug)]
enum Recebido {
    Texto(String),
    /// O WebSocket acabou: com o código do *close* do cliente, ou `None` se caiu sem ele.
    Fim(Option<u16>),
}

impl ConexaoFalsa {
    /// Aceita o WebSocket que estava [segurado](SocketFalso::segurar_as_aberturas).
    pub fn liberar(&self) {
        self.liberar.notify_one();
    }

    /// O próximo texto que o cliente mandou.
    ///
    /// # Panics
    /// Se a conexão acabar, ou nada chegar no [`PRAZO_DO_SOCKET_FALSO`].
    pub async fn texto(&mut self) -> String {
        match tokio::time::timeout(PRAZO_DO_SOCKET_FALSO, self.recebidos.recv()).await {
            Ok(Some(Recebido::Texto(texto))) => texto,
            Ok(Some(Recebido::Fim(codigo))) => panic!("a conexão acabou (código {codigo:?}) antes do texto"),
            Ok(None) => panic!("a conexão acabou antes do texto"),
            Err(_) => panic!("o cliente não mandou nada"),
        }
    }

    /// Os textos que o cliente já mandou e ninguém leu, sem esperar (para conferir que nada mais
    /// foi).
    ///
    /// # Panics
    /// Se a conexão tiver acabado no meio.
    pub fn ja_chegados(&mut self) -> Vec<String> {
        let mut textos = Vec::new();
        while let Ok(recebido) = self.recebidos.try_recv() {
            match recebido {
                Recebido::Texto(texto) => textos.push(texto),
                Recebido::Fim(codigo) => panic!("a conexão acabou (código {codigo:?}) com {textos:?}"),
            }
        }
        textos
    }

    /// Espera o WebSocket acabar e devolve o código do *close* do cliente (`None`: caiu sem ele).
    /// Os textos que chegarem antes são descartados.
    ///
    /// # Panics
    /// Se não acabar no [`PRAZO_DO_SOCKET_FALSO`].
    pub async fn fim(&mut self) -> Option<u16> {
        let fim = tokio::time::timeout(PRAZO_DO_SOCKET_FALSO, async {
            loop {
                match self.recebidos.recv().await {
                    Some(Recebido::Texto(_)) => continue,
                    Some(Recebido::Fim(codigo)) => return codigo,
                    None => return None,
                }
            }
        })
        .await;
        fim.unwrap_or_else(|_| panic!("a conexão não acabou"))
    }

    /// O servidor manda `texto` ao cliente.
    pub fn enviar(&self, texto: &str) {
        let _ = self.comandos.send(Comando::Enviar(texto.to_string()));
    }

    /// O servidor manda um *ping* vazio, como o Bun (S46).
    pub fn ping(&self) {
        let _ = self.comandos.send(Comando::Ping);
    }

    /// O servidor fecha com `codigo` (o 1001 de um `docker restart api`, por exemplo).
    pub fn fechar(&self, codigo: u16, motivo: &str) {
        let _ = self.comandos.send(Comando::Fechar(codigo, motivo.to_string()));
    }

    /// A conexão cai, sem *close* (o TCP que some).
    pub fn cair(&self) {
        let _ = self.comandos.send(Comando::Cair);
    }

    /// O servidor para de ler: não responde mais aos *pings* (a conexão morta que não fecha).
    pub fn silenciar(&self) {
        let _ = self.comandos.send(Comando::Silenciar);
    }

    /// Quantos *pings* o cliente mandou (que o servidor leu).
    pub fn pings(&self) -> usize {
        self.pings.load(Ordering::SeqCst)
    }

    /// Quantos *pongs* o cliente mandou (as respostas aos [`ping`](Self::ping)s do servidor).
    pub fn pongs(&self) -> usize {
        self.pongs.load(Ordering::SeqCst)
    }
}

struct LadoDoServidor {
    fluxo: DuplexStream,
    comandos: mpsc::UnboundedReceiver<Comando>,
    avisos: mpsc::UnboundedSender<Recebido>,
    liberar: Option<Arc<Notify>>,
    pings: Arc<AtomicUsize>,
    pongs: Arc<AtomicUsize>,
    contagem: Arc<Contagem>,
}

async fn lado_do_servidor(mut lado: LadoDoServidor) {
    if let Some(liberar) = lado.liberar.take() {
        liberar.notified().await;
    }
    let Ok(mut ws) = tokio_tungstenite::accept_async(lado.fluxo).await else {
        let _ = lado.avisos.send(Recebido::Fim(None));
        return;
    };
    let abertas = lado.contagem.abertas.fetch_add(1, Ordering::SeqCst) + 1;
    lado.contagem.maximo_de_abertas.fetch_max(abertas, Ordering::SeqCst);
    let mut lendo = true;
    let fim = loop {
        tokio::select! {
            lido = ws.next(), if lendo => match lido {
                Some(Ok(Message::Text(texto))) => {
                    let _ = lado.avisos.send(Recebido::Texto(texto.to_string()));
                }
                Some(Ok(Message::Ping(_))) => {
                    lado.pings.fetch_add(1, Ordering::SeqCst);
                    // O `tungstenite` já pôs o *pong* na fila.
                    let _ = ws.flush().await;
                }
                Some(Ok(Message::Pong(_))) => {
                    lado.pongs.fetch_add(1, Ordering::SeqCst);
                }
                Some(Ok(Message::Close(quadro))) => {
                    // A resposta ao *close* sai no `flush`.
                    let _ = ws.flush().await;
                    break quadro.map(|q| u16::from(q.code));
                }
                Some(Ok(_)) => {}
                Some(Err(_)) | None => break None,
            },
            comando = lado.comandos.recv() => match comando {
                Some(Comando::Enviar(texto)) => {
                    if ws.send(Message::text(texto)).await.is_err() {
                        break None;
                    }
                }
                Some(Comando::Ping) => {
                    let _ = ws.send(Message::Ping(Default::default())).await;
                }
                Some(Comando::Fechar(codigo, motivo)) => {
                    let quadro = CloseFrame { code: codigo.into(), reason: motivo.into() };
                    // Segue lendo: a resposta do cliente é o fim.
                    let _ = ws.close(Some(quadro)).await;
                    lendo = true;
                }
                Some(Comando::Silenciar) => lendo = false,
                // Sem o teste, ou o TCP que cai: larga tudo sem *close*.
                Some(Comando::Cair) | None => break None,
            },
        }
    };
    lado.contagem.abertas.fetch_sub(1, Ordering::SeqCst);
    let _ = lado.avisos.send(Recebido::Fim(fim));
}
