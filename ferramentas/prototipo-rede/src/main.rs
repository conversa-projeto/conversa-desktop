//! Protótipo P2 (TODO 0.6, FC-118): rede e tempo real do cliente desktop. Descartável.
//!
//! Contra o servidor de desenvolvimento (`https://localhost`, certificado do mkcert), prova:
//! 1. o login REST (`POST /api/login`) com `reqwest` + `rustls` + `rustls-platform-verifier`, sem
//!    desligar nenhuma validação;
//! 2. que a validação está ligada: um nome que não está no certificado é recusado;
//! 3. o WebSocket `wss://<host>/ws/` com `tokio-tungstenite` sobre o mesmo `rustls`, com o login
//!    `{"tipo":1,"token":…}` (o `tipo` como número) e o "login aceito" pelo primeiro WS 60 sobre o
//!    próprio usuário (doc 01 §6.2);
//! 4. os eventos (só o tipo e o tamanho), os *pings* de protocolo do servidor (inclusive os vazios,
//!    pegadinha 120) e um *ping* próprio a cada 20 s (doc 07 D11);
//! 5. a reconexão com *backoff* `min(30 s, 1 s × 2^n)` + *jitter* (doc 01 §6.7).
//!
//! Nunca escreve o token, a senha nem o conteúdo das mensagens. Uso: `LEIA.md`.

use std::fmt::Display;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use futures_util::{SinkExt, StreamExt};
use rustls::pki_types::ServerName;
use rustls_platform_verifier::ConfigVerifierExt;
use serde_json::{Value, json};
use tokio::net::TcpStream;
use tokio::sync::watch;
use tokio_rustls::TlsConnector;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;

/// Intervalo do *ping* próprio (doc 07 D11).
const INTERVALO_PING: Duration = Duration::from_secs(20);
/// Teto do *backoff* da reconexão (doc 01 §6.7).
const TETO_BACKOFF: Duration = Duration::from_secs(30);
/// Quanto esperar o WS 60 que confirma o login do socket.
const PRAZO_LOGIN_WS: Duration = Duration::from_secs(5);

type Ws = tokio_tungstenite::WebSocketStream<tokio_rustls::client::TlsStream<TcpStream>>;

struct Configuracao {
    /// `https://host` sem barra no fim (pegadinha 121: sem `:443`).
    servidor: String,
    host: String,
    nome_tls: ServerName<'static>,
    porta: u16,
    login: String,
    senha: String,
    dispositivo_id: Option<i64>,
    minutos: u64,
    /// `--sem-ping`: não manda *ping* próprio, para ver o que o servidor faz sozinho (pegadinha 120).
    sem_ping: bool,
}

struct Sessao {
    usuario_id: i64,
    token: String,
}

#[derive(Default)]
struct Estatisticas {
    conexoes: u32,
    logins_aceitos: u32,
    eventos: std::collections::BTreeMap<i64, u32>,
    pings_servidor: u32,
    pings_servidor_vazios: u32,
    pongs: u32,
    rtt_max_ms: u128,
}

enum Fim {
    Prazo,
    TokenRecusado(String),
    Fechou(String),
    Erro(String),
}

fn registrar(t0: Instant, texto: impl Display) {
    println!("[{:>8.1} s] {texto}", t0.elapsed().as_secs_f64());
}

/// O erro com as causas (o `reqwest` esconde o erro do TLS em `source()`).
fn descrever(erro: &(dyn std::error::Error + 'static)) -> String {
    let mut texto = erro.to_string();
    let mut causa = erro.source();
    while let Some(c) = causa {
        texto.push_str(" ← ");
        texto.push_str(&c.to_string());
        causa = c.source();
    }
    texto
}

fn ler_configuracao() -> Result<Configuracao, String> {
    let servidor = std::env::var("CONVERSA_SERVIDOR").unwrap_or_else(|_| "https://localhost".into());
    let servidor = servidor.trim_end_matches('/').to_string();
    let url = reqwest::Url::parse(&servidor).map_err(|e| format!("CONVERSA_SERVIDOR inválido: {e}"))?;
    if url.scheme() != "https" {
        return Err("CONVERSA_SERVIDOR precisa ser https://".into());
    }
    let (host, nome_tls) = match url.host() {
        Some(url::Host::Domain(d)) => (
            d.to_string(),
            ServerName::try_from(d.to_string()).map_err(|e| e.to_string())?,
        ),
        Some(url::Host::Ipv4(ip)) => (ip.to_string(), ServerName::IpAddress(std::net::IpAddr::V4(ip).into())),
        Some(url::Host::Ipv6(ip)) => (ip.to_string(), ServerName::IpAddress(std::net::IpAddr::V6(ip).into())),
        None => return Err("CONVERSA_SERVIDOR sem host".into()),
    };
    let porta = url.port_or_known_default().unwrap_or(443);
    let login = std::env::var("CONVERSA_LOGIN").map_err(|_| "falta CONVERSA_LOGIN")?;
    let senha = std::env::var("CONVERSA_SENHA").map_err(|_| "falta CONVERSA_SENHA")?;
    let dispositivo_id = match std::env::var("CONVERSA_DISPOSITIVO_ID") {
        Ok(v) => Some(v.parse::<i64>().map_err(|_| "CONVERSA_DISPOSITIVO_ID não é número")?),
        Err(_) => None,
    };
    let mut minutos = 8;
    let mut sem_ping = false;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--minutos" => {
                minutos = args
                    .next()
                    .and_then(|v| v.parse().ok())
                    .ok_or("--minutos precisa de um número")?;
            }
            "--sem-ping" => sem_ping = true,
            outro => return Err(format!("argumento desconhecido: {outro}")),
        }
    }
    Ok(Configuracao {
        servidor,
        host,
        nome_tls,
        porta,
        login,
        senha,
        dispositivo_id,
        minutos,
        sem_ping,
    })
}

/// `POST /api/login` (doc 01 §2.1). Erros do nginx vêm em HTML (pegadinha 122).
async fn entrar(http: &reqwest::Client, cfg: &Configuracao, t0: Instant) -> Result<Sessao, String> {
    let corpo = json!({ "login": cfg.login, "senha": cfg.senha, "dispositivo_id": cfg.dispositivo_id });
    let ini = Instant::now();
    let resposta = http
        .post(format!("{}/api/login", cfg.servidor))
        .json(&corpo)
        .send()
        .await
        .map_err(|e| format!("login: {}", descrever(&e)))?;
    let status = resposta.status();
    let tipo = resposta
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let texto = resposta.text().await.map_err(|e| format!("login: {}", descrever(&e)))?;
    let ms = ini.elapsed().as_millis();
    if !tipo.starts_with("application/json") {
        return Err(format!(
            "login: HTTP {status} em {ms} ms, {tipo:?} com {} bytes (não é JSON: nginx?)",
            texto.len()
        ));
    }
    let v: Value = serde_json::from_str(&texto).map_err(|e| format!("login: JSON inválido: {e}"))?;
    if !status.is_success() {
        return Err(format!("login: HTTP {status} em {ms} ms: {}", v["error"]));
    }
    let token = v["token"].as_str().ok_or("login: resposta sem token")?.to_string();
    let usuario_id = v["id"].as_i64().ok_or("login: resposta sem id")?;
    registrar(
        t0,
        format!(
            "login: HTTP {status} em {ms} ms; usuário {usuario_id}, dispositivo {}, token com {} caracteres",
            v["dispositivo"]["id"],
            token.len()
        ),
    );
    Ok(Sessao { usuario_id, token })
}

/// Controle positivo e negativo da validação do certificado.
async fn conferir_validacao(http: &reqwest::Client, cfg: &Configuracao, t0: Instant) {
    // Positivo: a rota pública responde 401 em JSON (doc servidor-de-dev §1).
    match http
        .get(format!("{}/api/usuario/permissoes", cfg.servidor))
        .send()
        .await
    {
        Ok(r) => registrar(
            t0,
            format!(
                "TLS ok em {}: GET /api/usuario/permissoes sem token → HTTP {}",
                cfg.servidor,
                r.status()
            ),
        ),
        Err(e) => registrar(t0, format!("TLS FALHOU em {}: {}", cfg.servidor, descrever(&e))),
    }
    // Negativo: nomes que chegam ao mesmo nginx mas não estão no certificado do mkcert.
    let mut nomes = vec!["https://[::1]".to_string()];
    if let Ok(maquina) = std::env::var("COMPUTERNAME") {
        nomes.push(format!("https://{}", maquina.to_lowercase()));
    }
    for base in nomes {
        match http.get(format!("{base}/api/usuario/permissoes")).send().await {
            Ok(r) => registrar(
                t0,
                format!(
                    "ATENÇÃO: {base} aceito (HTTP {}): o nome está no certificado?",
                    r.status()
                ),
            ),
            Err(e) => registrar(t0, format!("{base} recusado, como devia: {}", descrever(&e))),
        }
    }
}

async fn conectar_ws(cfg: &Configuracao, tls: &Arc<rustls::ClientConfig>, t0: Instant) -> Result<Ws, String> {
    let ini = Instant::now();
    let tcp = tokio::time::timeout(
        Duration::from_secs(10),
        TcpStream::connect((cfg.host.as_str(), cfg.porta)),
    )
    .await
    .map_err(|_| "TCP: 10 s sem conectar".to_string())?
    .map_err(|e| format!("TCP: {e}"))?;
    tcp.set_nodelay(true).map_err(|e| format!("TCP: {e}"))?;
    let tls_stream = TlsConnector::from(Arc::clone(tls))
        .connect(cfg.nome_tls.clone(), tcp)
        .await
        .map_err(|e| format!("TLS: {}", descrever(&e)))?;
    // A barra final é obrigatória: `/ws` recebe 301 (doc 01 §6.1).
    let host_url = if cfg.host.contains(':') {
        format!("[{}]", cfg.host)
    } else {
        cfg.host.clone()
    };
    let url = if cfg.porta == 443 {
        format!("wss://{host_url}/ws/")
    } else {
        format!("wss://{host_url}:{}/ws/", cfg.porta)
    };
    let pedido = url.as_str().into_client_request().map_err(|e| format!("pedido: {e}"))?;
    let (ws, resposta) = tokio_tungstenite::client_async_with_config(pedido, tls_stream, None)
        .await
        .map_err(|e| format!("handshake: {}", descrever(&e)))?;
    registrar(
        t0,
        format!(
            "WebSocket {url}: HTTP {} em {} ms",
            resposta.status().as_u16(),
            ini.elapsed().as_millis()
        ),
    );
    Ok(ws)
}

/// Uma conexão do começo ao fim. Devolve como terminou e se o login do socket foi aceito.
async fn sessao_ws(
    ws: Ws,
    sessao: &Sessao,
    sem_ping: bool,
    prazo: tokio::time::Instant,
    parar: &mut watch::Receiver<bool>,
    est: &mut Estatisticas,
    t0: Instant,
) -> (Fim, bool) {
    let (mut tx, mut rx) = ws.split();
    let login = json!({ "tipo": 1, "token": sessao.token }).to_string();
    if let Err(e) = tx.send(Message::Text(login.into())).await {
        return (Fim::Erro(format!("envio do tipo 1: {e}")), false);
    }
    let enviado = Instant::now();
    let mut aceito = false;
    let mut aviso_login = Box::pin(tokio::time::sleep(PRAZO_LOGIN_WS));
    let mut ping = tokio::time::interval_at(tokio::time::Instant::now() + INTERVALO_PING, INTERVALO_PING);
    let mut ping_enviado: Option<Instant> = None;
    let mut ultimo_quadro = Instant::now();

    loop {
        tokio::select! {
            _ = tokio::time::sleep_until(prazo) => {
                let _ = tx.send(Message::Close(None)).await;
                return (Fim::Prazo, aceito);
            }
            _ = parar.changed() => {
                let _ = tx.send(Message::Close(None)).await;
                return (Fim::Prazo, aceito);
            }
            _ = &mut aviso_login, if !aceito => {
                registrar(t0, format!("ATENÇÃO: {} s sem o WS 60 do próprio usuário", PRAZO_LOGIN_WS.as_secs()));
                aviso_login = Box::pin(tokio::time::sleep(Duration::from_secs(3600)));
            }
            _ = ping.tick(), if !sem_ping => {
                if let Err(e) = tx.send(Message::Ping(b"p2".to_vec().into())).await {
                    return (Fim::Erro(format!("envio do ping: {e}")), aceito);
                }
                ping_enviado = Some(Instant::now());
            }
            quadro = rx.next() => {
                let parado = ultimo_quadro.elapsed().as_secs();
                ultimo_quadro = Instant::now();
                match quadro {
                    None => return (Fim::Erro("o fluxo terminou sem quadro de fechamento".into()), aceito),
                    Some(Err(e)) => return (Fim::Erro(descrever(&e)), aceito),
                    Some(Ok(Message::Text(texto))) => {
                        let v: Value = serde_json::from_str(texto.as_str()).unwrap_or(Value::Null);
                        let tipo = v["tipo"].as_i64().unwrap_or(-1);
                        *est.eventos.entry(tipo).or_default() += 1;
                        if tipo == 0 {
                            // O servidor não fecha a conexão (doc 01 §6.2 item 4): fechamos nós.
                            let _ = tx.send(Message::Close(None)).await;
                            return (Fim::TokenRecusado(v["message"].as_str().unwrap_or("").to_string()), aceito);
                        }
                        let sobre_mim = tipo == 60 && v["usuario_id"].as_i64() == Some(sessao.usuario_id);
                        if sobre_mim && !aceito {
                            aceito = true;
                            est.logins_aceitos += 1;
                            registrar(t0, format!("login do socket aceito: WS 60 do próprio usuário {} ms depois do tipo 1", enviado.elapsed().as_millis()));
                            // Presença desta conexão, como o web manda ao conectar (doc 01 §6.5).
                            let presenca = json!({ "tipo": 63, "ativo": true, "conversa_id": null }).to_string();
                            if let Err(e) = tx.send(Message::Text(presenca.into())).await {
                                return (Fim::Erro(format!("envio do tipo 63: {e}")), aceito);
                            }
                        }
                        registrar(t0, format!("WS {tipo} ({} bytes){}", texto.len(), if sobre_mim { ", sobre o próprio usuário" } else { "" }));
                    }
                    Some(Ok(Message::Ping(dados))) => {
                        est.pings_servidor += 1;
                        if dados.is_empty() {
                            est.pings_servidor_vazios += 1;
                        }
                        registrar(t0, format!("ping do servidor ({} bytes), {parado} s depois do quadro anterior", dados.len()));
                        // O tungstenite já pôs o pong na fila; o flush o manda agora.
                        if let Err(e) = tx.flush().await {
                            return (Fim::Erro(format!("pong: {e}")), aceito);
                        }
                    }
                    Some(Ok(Message::Pong(_))) => {
                        est.pongs += 1;
                        if let Some(quando) = ping_enviado.take() {
                            est.rtt_max_ms = est.rtt_max_ms.max(quando.elapsed().as_millis());
                        }
                    }
                    Some(Ok(Message::Close(quadro))) => {
                        let motivo = quadro.map(|q| format!("{} {}", q.code, q.reason)).unwrap_or_else(|| "sem código".into());
                        return (Fim::Fechou(motivo), aceito);
                    }
                    Some(Ok(Message::Binary(dados))) => registrar(t0, format!("quadro binário ({} bytes)", dados.len())),
                    Some(Ok(Message::Frame(_))) => {}
                }
            }
        }
    }
}

/// `min(30 s, 1 s × 2^n)` com até 25 % de *jitter*.
fn backoff(tentativa: u32) -> Duration {
    let base = Duration::from_secs(1u64 << tentativa.min(5)).min(TETO_BACKOFF);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    base + base.mul_f64(f64::from(nanos % 1000) / 4000.0)
}

#[tokio::main]
async fn main() {
    let t0 = Instant::now();
    if let Err(e) = executar(t0).await {
        registrar(t0, format!("ERRO: {e}"));
        std::process::exit(1);
    }
}

async fn executar(t0: Instant) -> Result<(), String> {
    let cfg = ler_configuracao()?;
    // Um provedor de criptografia para o processo inteiro (reqwest e WebSocket).
    rustls::crypto::ring::default_provider()
        .install_default()
        .map_err(|_| "o provedor do rustls já estava instalado")?;
    let tls = Arc::new(rustls::ClientConfig::with_platform_verifier().map_err(|e| format!("verificador: {e}"))?);
    let http = reqwest::Client::builder()
        .user_agent(concat!("conversa-desktop/prototipo-rede ", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| format!("cliente HTTP: {}", descrever(&e)))?;

    registrar(
        t0,
        format!(
            "servidor {} (host {}, porta {}), {} min, {}",
            cfg.servidor,
            cfg.host,
            cfg.porta,
            cfg.minutos,
            if cfg.sem_ping {
                "sem ping próprio"
            } else {
                "ping próprio a cada 20 s"
            }
        ),
    );
    conferir_validacao(&http, &cfg, t0).await;
    let mut sessao = entrar(&http, &cfg, t0).await?;

    let (aviso_parar, mut parar) = watch::channel(false);
    tokio::spawn(async move {
        if tokio::signal::ctrl_c().await.is_ok() {
            let _ = aviso_parar.send(true);
        }
    });

    let prazo = tokio::time::Instant::now() + Duration::from_secs(cfg.minutos * 60);
    let mut est = Estatisticas::default();
    let mut tentativa = 0u32;
    let mut relogou = false;
    loop {
        match conectar_ws(&cfg, &tls, t0).await {
            Ok(ws) => {
                est.conexoes += 1;
                let (fim, aceito) = sessao_ws(ws, &sessao, cfg.sem_ping, prazo, &mut parar, &mut est, t0).await;
                if aceito {
                    tentativa = 0;
                }
                match fim {
                    Fim::Prazo => break,
                    Fim::TokenRecusado(motivo) => {
                        registrar(t0, format!("token recusado pelo socket (WS 0: {motivo:?})"));
                        // Um relogin só, nunca em laço (limite de 10 logins/min da rede inteira, doc 01 §2.1).
                        if relogou {
                            return Err("token recusado de novo depois do relogin".into());
                        }
                        relogou = true;
                        sessao = entrar(&http, &cfg, t0).await?;
                        continue;
                    }
                    Fim::Fechou(motivo) => registrar(t0, format!("o servidor fechou a conexão: {motivo}")),
                    Fim::Erro(e) => registrar(t0, format!("conexão caiu: {e}")),
                }
            }
            Err(e) => registrar(t0, format!("falha ao conectar: {e}")),
        }
        let espera = backoff(tentativa);
        tentativa = tentativa.saturating_add(1);
        registrar(t0, format!("reconexão {tentativa} em {:.1} s", espera.as_secs_f64()));
        tokio::select! {
            _ = tokio::time::sleep(espera) => {}
            _ = tokio::time::sleep_until(prazo) => break,
            _ = parar.changed() => break,
        }
    }

    registrar(
        t0,
        format!(
            "fim: {} conexões, {} logins aceitos, eventos {:?}, pings do servidor {} ({} vazios), pongs {} (RTT máx. {} ms)",
            est.conexoes,
            est.logins_aceitos,
            est.eventos,
            est.pings_servidor,
            est.pings_servidor_vazios,
            est.pongs,
            est.rtt_max_ms
        ),
    );
    Ok(())
}
