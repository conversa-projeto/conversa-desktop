//! O cliente do WebSocket do Conversa (TODO 1.14, FC-112, DSK-39; doc 07 D11 e §3.2; ≈ K
//! `core/network` `RealtimeClient.kt`).
//!
//! - **Um socket por instância** (D14): cada conexão tem um número de **geração**, e o que chega
//!   de uma geração antiga (mensagem, queda, abertura atrasada) é ignorado. A conexão nova só abre
//!   depois que a anterior fechou (ou foi cancelada, se ainda abria).
//! - Ao abrir, `{"tipo":1,"token":…}` com o `tipo` **número** (doc 01 §6.5). O servidor não
//!   confirma o login; o tipo 0 (token recusado) encerra a sessão para o app inteiro pelo
//!   [`AvisoDeSessao`] e não reconecta.
//! - *Ping* do protocolo a cada [`ConfigTempoReal::intervalo_do_ping`] (20 s); a conexão está
//!   morta com um erro na leitura ou com o *pong* que não voltou até o *ping* seguinte. Os *pings*
//!   do servidor (inclusive os de 0 byte, S46) têm *pong* do `tungstenite`.
//! - Reconecta sozinho, com [`espera_padrao`] (`min(30 s, 1 s × 2^n)` + até 20% de *jitter*),
//!   enquanto houver um token. Reconecta na hora quando o servidor muda (o `watch` do
//!   `ServidorRepositorio`, 1.13) e por [`RealtimeClient::reconectar_agora`] (desbloquear,
//!   retomar, a rede voltar: 1.18).
//! - O "Sair da conta" e o 401 de qualquer rota fecham o socket **antes de tudo**
//!   ([`AvisoDeSessao::antes_de_tudo`]).
//! - O estado num `watch` e os eventos num `broadcast` (vários assinantes). Quem assina e se
//!   atrasa perde os mais antigos (`Lagged`) e deve ressincronizar (1.15).
//! - Só manda os tipos 1, 57 e 63. No registro: a abertura, as quedas (o motivo, quanto tempo
//!   ficou no ar), as esperas e o [`EventoSocket::resumo`] de cada evento; nunca o token nem o
//!   conteúdo.
//!
//! Quem decide **quando** conectar (a sessão, a regra D14, a chamada ativa) é a camada de dados
//! (a `ConexaoTempoReal`, Etapa 2).

use std::fmt;
use std::future::Future;
use std::hash::BuildHasher;
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::{Duration, Instant};

use futures_util::{SinkExt, StreamExt};
use serde_json::{Map, Value, json};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::runtime::Handle;
use tokio::sync::{broadcast, mpsc, watch};
use tokio::task::JoinHandle;
use tokio::time::MissedTickBehavior;
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::protocol::CloseFrame;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;

use super::evento::{EventoSocket, acao_do_sinal, tipo};
use crate::http::Url;
use crate::servidor::ServerConfig;
use crate::sessao::AvisoDeSessao;
use crate::tls::{ErroDeConexao, PRAZO_DE_CONEXAO, Tls, descrever, destino_wss};
use crate::token::Token;

/// Quanto esperar o fecho de uma conexão (o *close* e a resposta) antes de largar o TCP.
pub const PRAZO_DO_FECHAMENTO: Duration = Duration::from_secs(2);

/// Quantos eventos esperam um assinante atrasado (como o `extraBufferCapacity` do Kotlin).
const EVENTOS_NA_FILA: usize = 256;

/// O estado do tempo real.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoConexao {
    /// Sem token, sem servidor ou desligado de propósito.
    Desconectado,
    Conectando,
    /// O socket abriu e o login foi mandado (o servidor não confirma: doc 01 §6.2).
    Conectado,
    /// Caiu; esperando para tentar de novo.
    Aguardando,
}

/// O fluxo de bytes sob o WebSocket (o TLS do app; nos testes, um fluxo na memória).
pub trait Fluxo: AsyncRead + AsyncWrite + Unpin + Send + 'static {}

impl<T> Fluxo for T where T: AsyncRead + AsyncWrite + Unpin + Send + 'static {}

/// A abertura de um [`Fluxo`], que o [`AbrirSocket`] devolve.
pub type AbrindoFluxo<'a> = Pin<Box<dyn Future<Output = Result<Box<dyn Fluxo>, ErroDeConexao>> + Send + 'a>>;

/// Quem abre a conexão até o servidor (o TCP e o TLS); o *upgrade* do WebSocket é do
/// [`RealtimeClient`]. No app, o [`Tls`] (só `wss://`, com o certificado validado); nos testes,
/// o socket falso do `conversa-testes`.
pub trait AbrirSocket: Send + Sync + 'static {
    fn abrir<'a>(&'a self, url: &'a Url) -> AbrindoFluxo<'a>;
}

impl AbrirSocket for Tls {
    fn abrir<'a>(&'a self, url: &'a Url) -> AbrindoFluxo<'a> {
        Box::pin(async move {
            let (host, porta) = destino_wss(url)?;
            let fluxo = self.conectar_sem_prazo(&host, porta).await?;
            Ok(Box::new(fluxo) as Box<dyn Fluxo>)
        })
    }
}

/// Os tempos do tempo real (o padrão é o do doc 07 §3.2).
#[derive(Clone)]
pub struct ConfigTempoReal {
    /// De quanto em quanto tempo mandar o *ping* do protocolo (o *pong* precisa voltar até o
    /// seguinte).
    pub intervalo_do_ping: Duration,
    /// O prazo para abrir: TCP, TLS e o *upgrade*.
    pub prazo_de_conexao: Duration,
    /// A espera antes da tentativa `n` (0, 1, 2…) depois de uma queda.
    pub espera: fn(u32) -> Duration,
}

impl Default for ConfigTempoReal {
    fn default() -> Self {
        Self {
            intervalo_do_ping: Duration::from_secs(20),
            prazo_de_conexao: PRAZO_DE_CONEXAO,
            espera: espera_padrao,
        }
    }
}

impl fmt::Debug for ConfigTempoReal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ConfigTempoReal")
            .field("intervalo_do_ping", &self.intervalo_do_ping)
            .field("prazo_de_conexao", &self.prazo_de_conexao)
            .finish_non_exhaustive()
    }
}

/// `min(30 s, 1 s × 2^tentativa)` com até 20% a mais, sorteado (como o web, doc 01 §6.7).
pub fn espera_padrao(tentativa: u32) -> Duration {
    espera_com(
        tentativa,
        std::collections::hash_map::RandomState::new().hash_one(tentativa),
    )
}

/// A [`espera_padrao`] com o sorteio dado.
pub fn espera_com(tentativa: u32, sorteio: u64) -> Duration {
    let base = 30_000u64.min(1_000u64 << tentativa.min(5));
    Duration::from_millis(base + sorteio % (base / 5 + 1))
}

/// O cliente do WebSocket. Clonar é barato (o mesmo socket); quando o último clone sai, o socket
/// fecha.
#[derive(Clone)]
pub struct RealtimeClient {
    alca: Arc<Alca>,
}

/// O dono do [`Interno`] para quem está de fora: as tarefas guardam o `Interno`, e não a alça,
/// para que soltar o último [`RealtimeClient`] desligue o socket.
struct Alca {
    interno: Arc<Interno>,
    vigia_do_servidor: JoinHandle<()>,
}

impl Drop for Alca {
    fn drop(&mut self) {
        self.vigia_do_servidor.abort();
        desconectar(&self.interno, "o cliente do tempo real foi solto");
    }
}

struct Interno {
    rt: Handle,
    abridor: Arc<dyn AbrirSocket>,
    servidor: watch::Receiver<Option<ServerConfig>>,
    sessao: AvisoDeSessao,
    config: ConfigTempoReal,
    estado: watch::Sender<EstadoConexao>,
    eventos: broadcast::Sender<EventoSocket>,
    controle: Mutex<Controle>,
}

#[derive(Default)]
struct Controle {
    geracao: u64,
    /// O token desejado: com ele, o cliente fica conectado (e reconecta).
    token: Option<Token>,
    /// Quedas seguidas (a espera cresce com elas).
    tentativas: u32,
    /// A tarefa da conexão da geração atual (abrindo, aberta ou que já caiu).
    tarefa: Option<JoinHandle<()>>,
    /// A fila de envio da conexão aberta. Soltá-la fecha a conexão.
    saida: Option<mpsc::UnboundedSender<Message>>,
    /// A espera para a próxima tentativa.
    reconexao: Option<JoinHandle<()>>,
    /// O endereço da última abertura: o servidor que "muda" para o mesmo não reabre nada.
    url: Option<Url>,
}

impl Interno {
    fn trava(&self) -> MutexGuard<'_, Controle> {
        self.controle.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn definir_estado(&self, novo: EstadoConexao) {
        self.estado.send_if_modified(|atual| {
            let mudou = *atual != novo;
            *atual = novo;
            mudou
        });
    }

    fn atual(&self, geracao: u64) -> bool {
        self.trava().geracao == geracao
    }
}

impl RealtimeClient {
    /// O cliente, desligado. `servidor` é o servidor de agora e cada troca (o
    /// `ServidorRepositorio::assinar` da 1.13); `sessao` recebe o tipo 0 e fecha o socket antes de
    /// tudo no 401.
    pub fn novo(
        rt: Handle,
        abridor: Arc<dyn AbrirSocket>,
        servidor: watch::Receiver<Option<ServerConfig>>,
        sessao: AvisoDeSessao,
        config: ConfigTempoReal,
    ) -> Self {
        let (estado, _) = watch::channel(EstadoConexao::Desconectado);
        let (eventos, _) = broadcast::channel(EVENTOS_NA_FILA);
        let mut vigia = servidor.clone();
        vigia.borrow_and_update();
        let interno = Arc::new(Interno {
            rt: rt.clone(),
            abridor,
            servidor,
            sessao: sessao.clone(),
            config,
            estado,
            eventos,
            controle: Mutex::new(Controle::default()),
        });
        let fraco = Arc::downgrade(&interno);
        sessao.antes_de_tudo(move || {
            if let Some(interno) = fraco.upgrade() {
                desconectar(&interno, "a sessão expirou");
            }
        });
        let vigia_do_servidor = rt.spawn(vigiar_o_servidor(vigia, Arc::downgrade(&interno)));
        Self {
            alca: Arc::new(Alca {
                interno,
                vigia_do_servidor,
            }),
        }
    }

    fn interno(&self) -> &Arc<Interno> {
        &self.alca.interno
    }

    /// O estado de agora.
    pub fn estado(&self) -> EstadoConexao {
        *self.interno().estado.borrow()
    }

    /// O estado e cada mudança.
    pub fn assinar_estado(&self) -> watch::Receiver<EstadoConexao> {
        self.interno().estado.subscribe()
    }

    /// Os eventos que chegarem daqui em diante.
    pub fn assinar(&self) -> broadcast::Receiver<EventoSocket> {
        self.interno().eventos.subscribe()
    }

    /// O número da conexão aberta agora (`None` sem ela). Cada conexão tem o seu: quem guarda o
    /// número sabe depois se o socket ainda é o mesmo (a minha presença só vai depois do login
    /// **desta** conexão, 2.16).
    pub fn conexao(&self) -> Option<u64> {
        let c = self.interno().trava();
        c.saida.as_ref().map(|_| c.geracao)
    }

    /// Liga, ou troca o token (reabre o socket: o servidor não aceita outro login na mesma
    /// conexão, doc 01 §6.2). Com o mesmo token, abrindo ou aberto, não faz nada.
    pub fn conectar(&self, token: Token) {
        let interno = self.interno();
        let mut c = interno.trava();
        let ligado = matches!(self.estado(), EstadoConexao::Conectando | EstadoConexao::Conectado);
        if c.token.as_ref() == Some(&token) && ligado {
            return;
        }
        if c.token.is_none() {
            tracing::info!("ligar o tempo real");
        } else {
            tracing::info!("ligar o tempo real com outra sessão");
        }
        c.token = Some(token);
        c.tentativas = 0;
        abrir_travado(interno, &mut c);
    }

    /// Desliga e não tenta de novo.
    pub fn desconectar(&self) {
        desconectar(self.interno(), "desligado");
    }

    /// Reabre agora, sem esperar (a rede voltou, a sessão foi desbloqueada, o computador voltou
    /// da suspensão). Sem token, não faz nada.
    pub fn reconectar_agora(&self) {
        let interno = self.interno();
        let mut c = interno.trava();
        if c.token.is_none() {
            return;
        }
        tracing::info!(estado = ?self.estado(), "reconectar agora");
        c.tentativas = 0;
        abrir_travado(interno, &mut c);
    }

    /// A minha presença (tipo 63, PRE-02): `ativo` com o app em uso, e a conversa aberta. `false`
    /// se o socket não está aberto.
    pub fn enviar_presenca(&self, ativo: bool, conversa_id: Option<i64>) -> bool {
        let mensagem = json!({ "tipo": tipo::PRESENCA, "ativo": ativo, "conversa_id": conversa_id });
        let resumo = match conversa_id {
            Some(conversa) => format!("presença ativo={ativo} conversa={conversa}"),
            None => format!("presença ativo={ativo} conversa=-"),
        };
        self.enviar(mensagem, &resumo)
    }

    /// Um sinal da chamada (tipo 57). `false` se o socket não está aberto.
    pub fn enviar_sinal(&self, chamada_id: i64, dados: Map<String, Value>) -> bool {
        let resumo = format!("sinal {} na chamada {chamada_id}", acao_do_sinal(&dados));
        let mensagem = json!({ "tipo": tipo::SINAL_CHAMADA, "chamada_id": chamada_id, "dados": dados });
        self.enviar(mensagem, &resumo)
    }

    fn enviar(&self, mensagem: Value, resumo: &str) -> bool {
        let enviou = match &self.interno().trava().saida {
            Some(saida) => saida.send(Message::text(mensagem.to_string())).is_ok(),
            None => false,
        };
        if enviou {
            tracing::debug!("enviado: {resumo}");
        } else {
            tracing::warn!("não enviado (o socket não está aberto): {resumo}");
        }
        enviou
    }
}

impl fmt::Debug for RealtimeClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RealtimeClient")
            .field("estado", &self.estado())
            .finish_non_exhaustive()
    }
}

fn desconectar(interno: &Arc<Interno>, motivo: &str) {
    let mut c = interno.trava();
    if c.token.is_some() {
        tracing::info!(estado = ?*interno.estado.borrow(), "desligar o tempo real: {motivo}");
    }
    c.token = None;
    if let Some(reconexao) = c.reconexao.take() {
        reconexao.abort();
    }
    c.geracao += 1;
    // A tarefa fecha a conexão sozinha quando a fila de envio some.
    drop(substituir_conexao(&mut c));
    interno.definir_estado(EstadoConexao::Desconectado);
}

/// Solta a conexão da geração atual e devolve a tarefa dela, para a próxima esperar o fecho. A
/// aberta fecha (a fila de envio some); a que ainda abria é cancelada.
fn substituir_conexao(c: &mut Controle) -> Option<JoinHandle<()>> {
    let tarefa = c.tarefa.take();
    if c.saida.take().is_none()
        && let Some(tarefa) = &tarefa
    {
        tarefa.abort();
    }
    tarefa
}

fn abrir_travado(interno: &Arc<Interno>, c: &mut Controle) {
    if let Some(reconexao) = c.reconexao.take() {
        reconexao.abort();
    }
    c.geracao += 1;
    let anterior = substituir_conexao(c);
    let url = url_do_servidor(interno);
    c.url = url.clone();
    let (Some(url), Some(token)) = (url, c.token.clone()) else {
        if c.token.is_some() {
            tracing::warn!("sem servidor configurado: o tempo real fica desligado");
        }
        interno.definir_estado(EstadoConexao::Desconectado);
        return;
    };
    interno.definir_estado(EstadoConexao::Conectando);
    let geracao = c.geracao;
    tracing::info!(%url, conexao = geracao, tentativa = c.tentativas + 1, "abrindo o socket");
    c.tarefa = Some(
        interno
            .rt
            .spawn(conexao(Arc::clone(interno), geracao, url, token, anterior)),
    );
}

fn agendar_reconexao_travado(interno: &Arc<Interno>, c: &mut Controle) {
    if c.token.is_none() {
        interno.definir_estado(EstadoConexao::Desconectado);
        return;
    }
    interno.definir_estado(EstadoConexao::Aguardando);
    let espera = (interno.config.espera)(c.tentativas);
    c.tentativas = c.tentativas.saturating_add(1);
    tracing::info!(
        espera_ms = espera.as_millis() as u64,
        falhas_seguidas = c.tentativas,
        "nova tentativa do socket"
    );
    let geracao = c.geracao;
    let fraco = Arc::downgrade(interno);
    if let Some(anterior) = c.reconexao.take() {
        anterior.abort();
    }
    c.reconexao = Some(interno.rt.spawn(async move {
        tokio::time::sleep(espera).await;
        let Some(interno) = fraco.upgrade() else {
            return;
        };
        let mut c = interno.trava();
        if c.geracao == geracao && c.token.is_some() {
            // Esta tarefa é a `reconexao`: solta a alça sem cancelar a si mesma.
            c.reconexao.take();
            abrir_travado(&interno, &mut c);
        }
    }));
}

fn url_do_servidor(interno: &Interno) -> Option<Url> {
    interno.servidor.borrow().as_ref().map(|servidor| servidor.ws().clone())
}

/// O servidor mudou (1.13): com um token, reconecta no novo na hora.
async fn vigiar_o_servidor(mut servidor: watch::Receiver<Option<ServerConfig>>, interno: Weak<Interno>) {
    while servidor.changed().await.is_ok() {
        let Some(interno) = interno.upgrade() else {
            return;
        };
        let mut c = interno.trava();
        // A troca que chega depois de o `conectar` já ter aberto no novo não reabre.
        if c.token.is_some() && c.url != url_do_servidor(&interno) {
            tracing::info!("o servidor mudou: o socket reconecta no novo");
            c.tentativas = 0;
            abrir_travado(&interno, &mut c);
        }
    }
}

type Socket = WebSocketStream<Box<dyn Fluxo>>;

/// Como uma conexão acabou.
enum Fim {
    /// Caiu (ou morreu): reconectar, se ainda for a atual.
    Queda(String),
    /// Foi substituída, desligada ou o login foi recusado: fechar sem reconectar, com o motivo.
    Fechar(&'static str),
}

/// Uma conexão, da abertura ao fim.
async fn conexao(interno: Arc<Interno>, geracao: u64, url: Url, token: Token, anterior: Option<JoinHandle<()>>) {
    if let Some(anterior) = anterior {
        esperar_a_anterior(anterior).await;
    }
    let inicio = Instant::now();
    let aberto = tokio::time::timeout(interno.config.prazo_de_conexao, abrir(&*interno.abridor, &url)).await;
    let mut ws = match aberto {
        Ok(Ok(ws)) => ws,
        Ok(Err(motivo)) => return falhou(&interno, geracao, inicio, &motivo),
        Err(_) => {
            let motivo = format!("{} s sem abrir", interno.config.prazo_de_conexao.as_secs());
            return falhou(&interno, geracao, inicio, &motivo);
        }
    };

    let (saida, mut fila) = mpsc::unbounded_channel();
    let ainda_e_a_atual = {
        let mut c = interno.trava();
        let atual = c.geracao == geracao;
        if atual {
            c.saida = Some(saida);
            c.tentativas = 0;
            interno.definir_estado(EstadoConexao::Conectado);
        }
        atual
    };
    if !ainda_e_a_atual {
        tracing::debug!(conexao = geracao, "a conexão abriu depois de substituída: fechando");
        return fechar(&mut ws, "obsoleta").await;
    }
    let conectado_em = Instant::now();
    tracing::info!(
        conexao = geracao,
        em_ms = (conectado_em - inicio).as_millis() as u64,
        "socket aberto; login do socket enviado"
    );
    // O login vai antes de tudo o que estiver na fila (a fila só é lida no laço).
    let login = json!({ "tipo": tipo::LOGIN, "token": token.valor() }).to_string();
    let fim = match ws.send(Message::text(login)).await {
        Ok(()) => laco(&interno, geracao, &token, &mut ws, &mut fila).await,
        Err(erro) => Fim::Queda(format!("o login não foi: {}", descrever(&erro))),
    };
    match fim {
        Fim::Fechar(motivo) => fechar(&mut ws, motivo).await,
        Fim::Queda(motivo) => {
            let mut c = interno.trava();
            if c.geracao != geracao {
                tracing::debug!(conexao = geracao, "a conexão antiga caiu: {motivo}");
                return;
            }
            tracing::warn!(
                conexao = geracao,
                conectado_por_s = conectado_em.elapsed().as_secs(),
                "o socket caiu: {motivo}"
            );
            c.saida = None;
            agendar_reconexao_travado(&interno, &mut c);
        }
    }
}

/// Lê, manda os *pings* e o que estiver na fila, até a conexão acabar.
async fn laco(
    interno: &Arc<Interno>,
    geracao: u64,
    token: &Token,
    ws: &mut Socket,
    fila: &mut mpsc::UnboundedReceiver<Message>,
) -> Fim {
    let intervalo = interno.config.intervalo_do_ping;
    let mut ping = tokio::time::interval_at(tokio::time::Instant::now() + intervalo, intervalo);
    ping.set_missed_tick_behavior(MissedTickBehavior::Delay);
    let mut esperando_pong = false;
    loop {
        tokio::select! {
            lido = ws.next() => match lido {
                Some(Ok(Message::Text(texto))) => {
                    let evento = EventoSocket::ler(texto.as_str());
                    if !interno.atual(geracao) {
                        return Fim::Fechar("substituída");
                    }
                    if matches!(evento, EventoSocket::ErroLogin { .. } | EventoSocket::ErroLeitura { .. }) {
                        tracing::warn!(conexao = geracao, "recebido: {}", evento.resumo());
                    } else {
                        tracing::debug!(conexao = geracao, "recebido: {}", evento.resumo());
                    }
                    if let EventoSocket::ErroLogin { mensagem } = &evento {
                        return login_recusado(interno, geracao, token, mensagem.clone(), evento);
                    }
                    // Sem assinante, ninguém precisa saber.
                    let _ = interno.eventos.send(evento);
                }
                // O `tungstenite` já pôs o *pong* na fila; o `flush` o manda agora.
                Some(Ok(Message::Ping(_))) => {
                    if let Err(erro) = ws.flush().await {
                        return Fim::Queda(format!("o pong não foi: {}", descrever(&erro)));
                    }
                }
                Some(Ok(Message::Pong(_))) => esperando_pong = false,
                Some(Ok(Message::Close(quadro))) => {
                    terminar(ws).await;
                    return Fim::Queda(match quadro {
                        Some(quadro) => format!("o servidor fechou: código {} {}", u16::from(quadro.code), quadro.reason),
                        None => "o servidor fechou, sem código".into(),
                    });
                }
                Some(Ok(_)) => tracing::debug!(conexao = geracao, "quadro binário ignorado"),
                Some(Err(erro)) => return Fim::Queda(format!("erro na leitura: {}", descrever(&erro))),
                None => return Fim::Queda("o servidor encerrou a conexão".into()),
            },
            _ = ping.tick() => {
                if esperando_pong {
                    return Fim::Queda(format!("o pong não voltou em {} ms", intervalo.as_millis()));
                }
                if let Err(erro) = ws.send(Message::Ping(Default::default())).await {
                    return Fim::Queda(format!("o ping não foi: {}", descrever(&erro)));
                }
                esperando_pong = true;
            }
            mensagem = fila.recv() => match mensagem {
                Some(mensagem) => {
                    if let Err(erro) = ws.send(mensagem).await {
                        return Fim::Queda(format!("o envio falhou: {}", descrever(&erro)));
                    }
                }
                // A fila sumiu: a conexão foi substituída ou desligada.
                None => return Fim::Fechar("desconectado"),
            },
        }
    }
}

/// O tipo 0: o servidor recusou o token. Não adianta reconectar com ele: desliga, avisa quem
/// assina o tempo real e encerra a sessão do app.
fn login_recusado(interno: &Arc<Interno>, geracao: u64, token: &Token, mensagem: String, evento: EventoSocket) -> Fim {
    {
        let mut c = interno.trava();
        if c.geracao != geracao {
            return Fim::Fechar("substituída");
        }
        c.token = None;
        c.geracao += 1;
        c.saida = None;
        c.tarefa = None;
        interno.definir_estado(EstadoConexao::Desconectado);
    }
    let _ = interno.eventos.send(evento);
    // Fora da trava: o aviso roda as ações "antes de tudo", e uma delas é o `desconectar` daqui.
    interno.sessao.avisar(token, Some(mensagem).filter(|m| !m.is_empty()));
    Fim::Fechar("login recusado")
}

/// Espera a conexão anterior fechar (o *close* e a resposta); se demorar, cancela.
async fn esperar_a_anterior(mut anterior: JoinHandle<()>) {
    if tokio::time::timeout(PRAZO_DO_FECHAMENTO * 2, &mut anterior)
        .await
        .is_err()
    {
        anterior.abort();
    }
}

async fn abrir(abridor: &dyn AbrirSocket, url: &Url) -> Result<Socket, String> {
    let fluxo = abridor.abrir(url).await.map_err(|erro| erro.to_string())?;
    let pedido = url
        .as_str()
        .into_client_request()
        .map_err(|erro| format!("{url}: {}", descrever(&erro)))?;
    let (ws, _resposta) = tokio_tungstenite::client_async_with_config(pedido, fluxo, None)
        .await
        .map_err(|erro| format!("WebSocket: {}", descrever(&erro)))?;
    Ok(ws)
}

fn falhou(interno: &Arc<Interno>, geracao: u64, inicio: Instant, motivo: &str) {
    let mut c = interno.trava();
    if c.geracao != geracao {
        tracing::debug!(conexao = geracao, "a conexão antiga não abriu: {motivo}");
        return;
    }
    tracing::warn!(
        conexao = geracao,
        depois_de_ms = inicio.elapsed().as_millis() as u64,
        "o socket não abriu: {motivo}"
    );
    agendar_reconexao_travado(interno, &mut c);
}

/// Fecha com o código normal (1000) e espera a resposta, até o [`PRAZO_DO_FECHAMENTO`].
async fn fechar(ws: &mut Socket, motivo: &'static str) {
    let quadro = CloseFrame {
        code: CloseCode::Normal,
        reason: motivo.into(),
    };
    let _ = tokio::time::timeout(PRAZO_DO_FECHAMENTO, async {
        if ws.close(Some(quadro)).await.is_ok() {
            while let Some(Ok(_)) = ws.next().await {}
        }
    })
    .await;
}

/// Depois do *close* do servidor: manda a resposta e lê até o fim.
async fn terminar(ws: &mut Socket) {
    let _ = tokio::time::timeout(PRAZO_DO_FECHAMENTO, async {
        while let Some(Ok(_)) = ws.next().await {}
    })
    .await;
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_espera_cresce_ate_30_s_com_ate_20_por_cento_a_mais() {
        assert_eq!(espera_com(0, 0), Duration::from_secs(1));
        assert_eq!(espera_com(0, 200), Duration::from_millis(1_200));
        assert_eq!(
            espera_com(0, 201),
            Duration::from_millis(1_000),
            "o sorteio volta ao começo"
        );
        assert_eq!(espera_com(3, 0), Duration::from_secs(8));
        assert_eq!(espera_com(3, 1_600), Duration::from_millis(9_600));
        assert_eq!(espera_com(4, 0), Duration::from_secs(16));
        assert_eq!(espera_com(5, 0), Duration::from_secs(30), "32 s passa do teto");
        assert_eq!(espera_com(20, 6_000), Duration::from_secs(36));
        assert_eq!(espera_com(u32::MAX, 0), Duration::from_secs(30));
        for tentativa in [0, 3, 20] {
            let espera = espera_padrao(tentativa);
            let base = espera_com(tentativa, 0);
            assert!(espera >= base && espera <= base + base / 5, "{tentativa}: {espera:?}");
        }
    }
}
