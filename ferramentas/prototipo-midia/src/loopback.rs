//! `loopback`: publica por WHIP um tom de 440 Hz e um vídeo sintético (barra vermelha andando sobre
//! um degradê cinza, 640×360 a 15 quadros/s) e assiste o mesmo caminho por WHEP, as duas pontas pelo
//! TURN do servidor, como numa chamada (doc 01 §9.5 e §9.9). Confere o que volta: quadros e resolução
//! do vídeo, e a frequência do áudio contada pelas subidas por zero. Com `--janela`, o vídeo recebido
//! aparece num `VideoPlayer` do Aylis (`janela.rs`).
//!
//! **Não é uma chamada:** nenhuma rota de chamada é usada, ninguém recebe toque nem aviso, e o caminho
//! `prototipo-p3-u-<usuário>` não começa por `call-`, então o MediaMTX não grava. Sem microfone e sem
//! câmera: a fábrica fica com o dispositivo de áudio sintético da LiveKit (nada sai no alto-falante) e
//! as fontes são geradas aqui.
//!
//! Nunca escreve o token, a senha, a credencial do TURN nem o SDP (que leva o `ice-pwd`).

use std::borrow::Cow;
use std::f64::consts::TAU;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use futures_util::StreamExt;
use aylis_media::{Frame, FrameSink};
use libwebrtc::audio_source::native::NativeAudioSource;
use libwebrtc::audio_stream::native::NativeAudioStream;
use libwebrtc::peer_connection::{IceCandidateError, TrackEvent};
use libwebrtc::peer_connection_factory::native::PeerConnectionFactoryExt;
use libwebrtc::prelude::*;
use libwebrtc::stats::RtcStats;
use libwebrtc::video_frame::VideoFormatType;
use libwebrtc::video_frame::native::VideoFrameBufferExt;
use libwebrtc::video_source::native::NativeVideoSource;
use libwebrtc::video_stream::native::NativeVideoStream;
use serde_json::{Value, json};

use crate::janela::{self, Tela};

const TAXA: u32 = 48_000;
const AMOSTRAS_10MS: usize = (TAXA / 100) as usize;
const TOM_HZ: f64 = 440.0;
const AMPLITUDE: f64 = 8_000.0;
/// Abaixo disto (RMS de um quadro de 10 ms) o quadro conta como silêncio e fica fora da frequência.
const RMS_MINIMO: f64 = 500.0;
const LARGURA: u32 = 640;
const ALTURA: u32 = 360;
const QUADROS_POR_SEGUNDO: u64 = 15;
/// O web e o Android esperam a coleta até 5 s (doc 01 §9.9, S41 do doc 08).
const PRAZO_COLETA: Duration = Duration::from_secs(5);
const PRAZO_CONEXAO: Duration = Duration::from_secs(15);
/// WHEP 404: a publicação ainda não está pronta no MediaMTX; tenta de novo.
const TENTATIVAS_WHEP: u32 = 20;

#[derive(Clone, Copy, PartialEq)]
enum CodecVideo {
    H264,
    Vp9,
}

impl CodecVideo {
    fn mime(self) -> &'static str {
        match self {
            CodecVideo::H264 => "video/H264",
            CodecVideo::Vp9 => "video/VP9",
        }
    }
}

struct Opcoes {
    servidor: String,
    login: String,
    senha: String,
    dispositivo_id: Option<i64>,
    video: CodecVideo,
    segundos: u64,
    /// `--coleta N`: quanto esperar a coleta de ICE (o web e o Android esperam 5 s).
    prazo_coleta: Duration,
    /// `--politica all`: diagnóstico; o padrão é a do servidor (`relay`).
    politica: Option<IceTransportsType>,
    /// `--turn-host H`: diagnóstico; troca o host das URLs do TURN (a credencial não depende dele).
    turn_host: Option<String>,
    /// `--janela`: o vídeo recebido num `VideoPlayer` do Aylis.
    janela: bool,
}

struct Ice {
    servidores: Vec<IceServer>,
    politica: IceTransportsType,
}

/// Uma sessão WHIP/WHEP aberta no MediaMTX: o endereço para o `DELETE`.
struct SessaoMediaMtx {
    resposta: String,
    recurso: Option<String>,
}

#[derive(Default)]
struct Recebido {
    quadros_video: u64,
    largura: u32,
    altura: u32,
    primeiro_quadro: Option<Instant>,
    amostras_audio: u64,
    amostras_com_som: u64,
    subidas: u64,
    soma_quadrados: f64,
    ultima_amostra: i16,
    primeiro_audio: Option<Instant>,
    /// `--janela`: quadros convertidos para BGRA e entregues ao `FrameSink`, e o tempo da conversão.
    quadros_na_tela: u64,
    conversao: Duration,
    /// Quadros que não vieram em I420 (a decodificação por hardware daria outro tipo).
    quadros_sem_i420: u64,
}

fn registrar(t0: Instant, texto: impl std::fmt::Display) {
    println!("[{:>6.2} s] {texto}", t0.elapsed().as_secs_f64());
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

fn ler_opcoes(args: Vec<String>) -> Result<Opcoes, String> {
    let servidor = std::env::var("CONVERSA_SERVIDOR").unwrap_or_else(|_| "https://localhost".into());
    let servidor = servidor.trim_end_matches('/').to_string();
    if !servidor.starts_with("https://") {
        return Err("CONVERSA_SERVIDOR precisa ser https://".into());
    }
    let login = std::env::var("CONVERSA_LOGIN").map_err(|_| "falta CONVERSA_LOGIN")?;
    let senha = std::env::var("CONVERSA_SENHA").map_err(|_| "falta CONVERSA_SENHA")?;
    let dispositivo_id = match std::env::var("CONVERSA_DISPOSITIVO_ID") {
        Ok(v) => Some(v.parse::<i64>().map_err(|_| "CONVERSA_DISPOSITIVO_ID não é número")?),
        Err(_) => None,
    };
    let mut video = CodecVideo::H264;
    let mut segundos = 10;
    let mut prazo_coleta = PRAZO_COLETA;
    let mut politica = None;
    let mut turn_host = None;
    let mut janela = false;
    let mut args = args.into_iter();
    while let Some(a) = args.next() {
        match a.as_str() {
            "--janela" => janela = true,
            "--turn-host" => turn_host = Some(args.next().ok_or("--turn-host precisa de um host")?),
            "--coleta" => {
                let s: u64 = args
                    .next()
                    .and_then(|v| v.parse().ok())
                    .ok_or("--coleta precisa de um número")?;
                prazo_coleta = Duration::from_secs(s);
            }
            "--politica" => {
                politica = match args.next().as_deref() {
                    Some("all") => Some(IceTransportsType::All),
                    Some("relay") => Some(IceTransportsType::Relay),
                    _ => return Err("--politica precisa de all ou relay".into()),
                }
            }
            "--video" => {
                video = match args.next().as_deref() {
                    Some("h264") => CodecVideo::H264,
                    Some("vp9") => CodecVideo::Vp9,
                    _ => return Err("--video precisa de h264 ou vp9".into()),
                }
            }
            "--segundos" => {
                segundos = args
                    .next()
                    .and_then(|v| v.parse().ok())
                    .ok_or("--segundos precisa de um número")?;
            }
            outro => return Err(format!("argumento desconhecido: {outro}")),
        }
    }
    Ok(Opcoes {
        servidor,
        login,
        senha,
        dispositivo_id,
        video,
        segundos,
        prazo_coleta,
        politica,
        turn_host,
        janela,
    })
}

/// `turn:host:3478?transport=udp` → `turn:<novo>:3478?transport=udp`.
fn trocar_host(url: &str, novo: &str) -> String {
    let Some((esquema, resto)) = url.split_once(':') else {
        return url.to_string();
    };
    match resto.split_once(':') {
        Some((_, porta_e_consulta)) => format!("{esquema}:{novo}:{porta_e_consulta}"),
        None => url.to_string(),
    }
}

pub fn executar(args: Vec<String>) -> Result<(), String> {
    let opcoes = ler_opcoes(args)?;
    rustls::crypto::ring::default_provider()
        .install_default()
        .map_err(|_| "o provedor do rustls já estava instalado")?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .map_err(|e| format!("runtime: {e}"))?;
    let t0 = Instant::now();
    if opcoes.janela {
        let titulo = format!("Protótipo P3: vídeo recebido pelo WHEP ({})", opcoes.video.mime());
        // Do tamanho do vídeo: em 100% de escala, um pixel do vídeo por pixel da tela.
        return janela::abrir(&titulo, LARGURA as f32, ALTURA as f32, move |tela| {
            rodar_no_runtime(runtime, &opcoes, t0, Some(tela))
        });
    }
    rodar_no_runtime(runtime, &opcoes, t0, None)
}

fn rodar_no_runtime(
    runtime: tokio::runtime::Runtime,
    op: &Opcoes,
    t0: Instant,
    tela: Option<Tela>,
) -> Result<(), String> {
    let resultado = runtime.block_on(rodar(op, t0, tela));
    if let Err(e) = &resultado {
        registrar(t0, format!("ERRO: {e}"));
    }
    // As tarefas que ainda leem as trilhas terminam com o runtime.
    runtime.shutdown_timeout(Duration::from_secs(2));
    resultado
}

async fn entrar(http: &reqwest::Client, op: &Opcoes, t0: Instant) -> Result<(i64, String), String> {
    let corpo = json!({ "login": op.login, "senha": op.senha, "dispositivo_id": op.dispositivo_id });
    let resposta = http
        .post(format!("{}/api/login", op.servidor))
        .json(&corpo)
        .send()
        .await
        .map_err(|e| format!("login: {}", descrever(&e)))?;
    let status = resposta.status();
    let texto = resposta.text().await.map_err(|e| format!("login: {}", descrever(&e)))?;
    let v: Value =
        serde_json::from_str(&texto).map_err(|_| format!("login: HTTP {status}, resposta que não é JSON (nginx?)"))?;
    if !status.is_success() {
        return Err(format!("login: HTTP {status}: {}", v["error"]));
    }
    let token = v["token"].as_str().ok_or("login: resposta sem token")?.to_string();
    let usuario_id = v["id"].as_i64().ok_or("login: resposta sem id")?;
    registrar(
        t0,
        format!(
            "login: HTTP {status}; usuário {usuario_id}, dispositivo {}",
            v["dispositivo"]["id"]
        ),
    );
    Ok((usuario_id, token))
}

/// `GET /api/ice` (doc 01 §9.5): `urls` é array desde o `383eaaa`; aceita a string antiga também.
async fn buscar_ice(http: &reqwest::Client, op: &Opcoes, token: &str, t0: Instant) -> Result<Ice, String> {
    let resposta = http
        .get(format!("{}/api/ice", op.servidor))
        .bearer_auth(token)
        .send()
        .await
        .map_err(|e| format!("ice: {}", descrever(&e)))?;
    let status = resposta.status();
    if !status.is_success() {
        return Err(format!("ice: HTTP {status}"));
    }
    let v: Value = resposta.json().await.map_err(|e| format!("ice: {}", descrever(&e)))?;
    let mut servidores = Vec::new();
    let mut enderecos = Vec::new();
    for s in v["iceServers"].as_array().into_iter().flatten() {
        let urls: Vec<String> = match &s["urls"] {
            Value::String(u) => vec![u.clone()],
            Value::Array(lista) => lista.iter().filter_map(|u| u.as_str().map(String::from)).collect(),
            _ => Vec::new(),
        };
        let urls: Vec<String> = match &op.turn_host {
            Some(h) => urls.iter().map(|u| trocar_host(u, h)).collect(),
            None => urls,
        };
        enderecos.extend(urls.iter().cloned());
        servidores.push(IceServer {
            urls,
            username: s["username"].as_str().unwrap_or("").to_string(),
            password: s["credential"].as_str().unwrap_or("").to_string(),
        });
    }
    let do_servidor = match v["iceTransportPolicy"].as_str() {
        Some("relay") => IceTransportsType::Relay,
        _ => IceTransportsType::All,
    };
    let politica = op.politica.unwrap_or(do_servidor);
    registrar(
        t0,
        format!(
            "ice: {} servidor(es), {enderecos:?}, política do servidor {:?}, usada {politica:?} (a credencial não é escrita)",
            servidores.len(),
            v["iceTransportPolicy"]
        ),
    );
    Ok(Ice { servidores, politica })
}

fn configuracao(ice: &Ice) -> RtcConfiguration {
    let mut config = RtcConfiguration::default();
    config.ice_servers = ice.servidores.clone();
    config.ice_transport_type = ice.politica;
    // O padrão da LiveKit é GatherContinually, com o qual a coleta nunca chega a Complete; sem trickle,
    // a oferta só sai depois da coleta.
    config.continual_gathering_policy = ContinualGatheringPolicy::GatherOnce;
    config
}

/// Como o web (`preferirCodecsGravaveis`): o codec pedido primeiro, depois o outro gravável (H264/VP9)
/// e o resto (VP8, AV1, rtx, red…) por último. O MediaMTX não grava VP8 (doc 01 §9.10).
fn preferir_codecs(
    transceptor: &RtpTransceiver,
    capacidades: RtpCapabilities,
    codec: CodecVideo,
) -> Result<(), String> {
    let outro = if codec == CodecVideo::H264 {
        CodecVideo::Vp9
    } else {
        CodecVideo::H264
    };
    let prioridade = |mime: &str| {
        if mime.eq_ignore_ascii_case(codec.mime()) {
            0
        } else if mime.eq_ignore_ascii_case(outro.mime()) {
            1
        } else {
            2
        }
    };
    let mut codecs = capacidades.codecs;
    codecs.sort_by_key(|c| prioridade(&c.mime_type));
    transceptor
        .set_codec_preferences(codecs)
        .map_err(|e| format!("set_codec_preferences: {e:?}"))
}

#[derive(Clone)]
struct Candidato {
    linha_m: i32,
    texto: String,
    quando: Instant,
}

type Candidatos = Arc<Mutex<Vec<Candidato>>>;

/// Liga os avisos de estado e de erro de candidato, e guarda os candidatos colhidos.
fn observar(pc: &PeerConnection, nome: &'static str, t0: Instant) -> Candidatos {
    let candidatos: Candidatos = Arc::new(Mutex::new(Vec::new()));
    let guardar = Arc::clone(&candidatos);
    pc.on_ice_candidate(Some(Box::new(move |c: IceCandidate| {
        if let Ok(mut lista) = guardar.lock() {
            lista.push(Candidato {
                linha_m: c.sdp_mline_index(),
                texto: c.candidate(),
                quando: Instant::now(),
            });
        }
    })));
    pc.on_ice_candidate_error(Some(Box::new(move |e: IceCandidateError| {
        registrar(
            t0,
            format!(
                "{nome}: erro de candidato {} ({}) em {}",
                e.error_code, e.error_text, e.url
            ),
        );
    })));
    pc.on_connection_state_change(Some(Box::new(move |estado: PeerConnectionState| {
        registrar(t0, format!("{nome}: conexão {estado:?}"));
    })));
    pc.on_ice_gathering_state_change(Some(Box::new(move |estado: IceGatheringState| {
        registrar(t0, format!("{nome}: coleta {estado:?}"));
    })));
    pc.on_ice_connection_state_change(Some(Box::new(move |estado: IceConnectionState| {
        registrar(t0, format!("{nome}: ICE {estado:?}"));
    })));
    candidatos
}

/// Espera a coleta (até `PRAZO_COLETA`) e põe os candidatos no SDP da oferta. A 0.4.0 só expõe o
/// `current_local_description`, que fica vazio até a resposta; a oferta do `create_offer` não tem
/// candidato nenhum; então o SDP que vai ao MediaMTX é montado aqui, sem trickle (doc 01 §9.9).
async fn oferta_com_candidatos(
    pc: &PeerConnection,
    candidatos: &Mutex<Vec<Candidato>>,
    prazo: Duration,
    nome: &str,
    t0: Instant,
) -> Result<String, String> {
    let opcoes = OfferOptions {
        ice_restart: false,
        offer_to_receive_audio: None,
        offer_to_receive_video: None,
    };
    let oferta = pc
        .create_offer(opcoes)
        .await
        .map_err(|e| format!("{nome}: create_offer: {e:?}"))?;
    let sdp = oferta.to_string();
    pc.set_local_description(oferta)
        .await
        .map_err(|e| format!("{nome}: set_local_description: {e:?}"))?;
    let inicio = Instant::now();
    while pc.ice_gathering_state() != IceGatheringState::Complete && inicio.elapsed() < prazo {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let completa = pc.ice_gathering_state() == IceGatheringState::Complete;
    let lista = candidatos.lock().map(|l| l.clone()).unwrap_or_default();
    let tipos: Vec<String> = lista
        .iter()
        .map(|c| {
            let ms = c.quando.saturating_duration_since(inicio).as_millis();
            format!("{} em {ms} ms", resumo_candidato(&c.texto))
        })
        .collect();
    registrar(
        t0,
        format!(
            "{nome}: coleta {} em {} ms, {} candidato(s) {tipos:?}",
            if completa { "completa" } else { "INCOMPLETA (prazo)" },
            inicio.elapsed().as_millis(),
            lista.len()
        ),
    );
    if lista.is_empty() {
        return Err(format!("{nome}: nenhum candidato (o TURN respondeu?)"));
    }
    Ok(sdp_com_candidatos(&sdp, &lista))
}

/// `candidate:<fundação> <componente> <protocolo> <prioridade> <ip> <porta> typ <tipo> …` → "relay/udp".
fn resumo_candidato(candidato: &str) -> String {
    let campos: Vec<&str> = candidato.trim_start_matches("a=").split_whitespace().collect();
    let protocolo = campos.get(2).copied().unwrap_or("?");
    let tipo = campos
        .iter()
        .position(|c| *c == "typ")
        .and_then(|i| campos.get(i + 1))
        .copied()
        .unwrap_or("?");
    format!("{tipo}/{protocolo}")
}

/// Os candidatos no fim da seção `m=` de cada um (pelo `sdp_mline_index`), com `a=end-of-candidates`.
fn sdp_com_candidatos(sdp: &str, candidatos: &[Candidato]) -> String {
    let mut saida = String::with_capacity(sdp.len() + candidatos.len() * 120);
    let fechar = |saida: &mut String, indice: i32| {
        let mut algum = false;
        for c in candidatos.iter().filter(|c| c.linha_m == indice) {
            saida.push_str("a=");
            saida.push_str(c.texto.trim_start_matches("a="));
            saida.push_str("\r\n");
            algum = true;
        }
        if algum {
            saida.push_str("a=end-of-candidates\r\n");
        }
    };
    let mut indice: i32 = -1;
    for linha in sdp.lines() {
        if linha.starts_with("m=") {
            if indice >= 0 {
                fechar(&mut saida, indice);
            }
            indice += 1;
        }
        if !linha.is_empty() {
            saida.push_str(linha);
            saida.push_str("\r\n");
        }
    }
    if indice >= 0 {
        fechar(&mut saida, indice);
    }
    saida
}

/// O MediaMTX responde `Location` a partir da raiz dele (`/<caminho>/whip/<id>`); atrás do nginx essa
/// raiz é `<servidor>/webrtc/` (o mesmo do `recursoDaSessao` do Kotlin).
fn recurso_da_sessao(servidor: &str, pedido: &str, location: &str) -> String {
    if location.starts_with("http://") || location.starts_with("https://") {
        location.to_string()
    } else if location.starts_with("/webrtc/") {
        format!("{servidor}{location}")
    } else if let Some(resto) = location.strip_prefix('/') {
        format!("{servidor}/webrtc/{resto}")
    } else {
        let base = pedido.rsplit_once('/').map(|(b, _)| b).unwrap_or(pedido);
        format!("{base}/{location}")
    }
}

/// POST da oferta (WHIP ou WHEP). `Ok(None)` = 404 (a publicação ainda não está no MediaMTX).
async fn enviar_oferta(
    http: &reqwest::Client,
    servidor: &str,
    url: &str,
    sdp: &str,
) -> Result<Option<SessaoMediaMtx>, String> {
    let resposta = http
        .post(url)
        .header(reqwest::header::CONTENT_TYPE, "application/sdp")
        .body(sdp.to_string())
        .send()
        .await
        .map_err(|e| format!("POST {url}: {}", descrever(&e)))?;
    let status = resposta.status();
    if status == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }
    let location = resposta
        .headers()
        .get(reqwest::header::LOCATION)
        .and_then(|v| v.to_str().ok())
        .map(String::from);
    let recurso = location.as_deref().map(|l| recurso_da_sessao(servidor, url, l));
    let texto = resposta
        .text()
        .await
        .map_err(|e| format!("POST {url}: {}", descrever(&e)))?;
    if !status.is_success() {
        let inicio: String = texto.chars().take(200).collect();
        return Err(format!("POST {url}: HTTP {status}: {inicio}"));
    }
    println!("         HTTP {status}, Location {location:?}");
    Ok(Some(SessaoMediaMtx {
        resposta: texto,
        recurso,
    }))
}

async fn aplicar_resposta(pc: &PeerConnection, sdp: &str, nome: &str) -> Result<(), String> {
    let resposta =
        SessionDescription::parse(sdp, SdpType::Answer).map_err(|e| format!("{nome}: SDP da resposta: {e}"))?;
    pc.set_remote_description(resposta)
        .await
        .map_err(|e| format!("{nome}: set_remote_description: {e:?}"))
}

async fn esperar_conexao(pc: &PeerConnection, nome: &str) -> Result<Duration, String> {
    let inicio = Instant::now();
    loop {
        match pc.connection_state() {
            PeerConnectionState::Connected => return Ok(inicio.elapsed()),
            PeerConnectionState::Failed | PeerConnectionState::Closed => {
                return Err(format!("{nome}: a conexão falhou"));
            }
            _ if inicio.elapsed() > PRAZO_CONEXAO => {
                return Err(format!("{nome}: {} s sem conectar", PRAZO_CONEXAO.as_secs()));
            }
            _ => tokio::time::sleep(Duration::from_millis(20)).await,
        }
    }
}

/// O tom de 440 Hz, 10 ms por quadro. Com a fila de 100 ms da fonte, o `capture_frame` espera quando
/// ela enche: o ritmo é o da própria libwebrtc.
async fn gerar_audio(fonte: NativeAudioSource, parar: Arc<AtomicBool>) {
    let passo = TAU * TOM_HZ / f64::from(TAXA);
    let mut fase = 0.0f64;
    let mut amostras = vec![0i16; AMOSTRAS_10MS];
    while !parar.load(Ordering::Relaxed) {
        for a in amostras.iter_mut() {
            *a = (fase.sin() * AMPLITUDE) as i16;
            fase = (fase + passo) % TAU;
        }
        let quadro = AudioFrame {
            data: Cow::Borrowed(&amostras),
            sample_rate: TAXA,
            num_channels: 1,
            samples_per_channel: AMOSTRAS_10MS as u32,
        };
        if fonte.capture_frame(&quadro).await.is_err() {
            break;
        }
    }
}

/// Barra vermelha andando sobre um degradê cinza vertical: o codificador precisa de movimento, e a
/// cor confere, na janela, a ordem dos canais da conversão para BGRA.
async fn gerar_video(fonte: NativeVideoSource, parar: Arc<AtomicBool>) {
    // Vermelho puro na BT.601 de faixa limitada (a da libyuv): Y 81, U 90, V 240.
    const BARRA: (u8, u8, u8) = (81, 90, 240);
    let mut intervalo = tokio::time::interval(Duration::from_millis(1000 / QUADROS_POR_SEGUNDO));
    let relogio = Instant::now();
    let mut n: u64 = 0;
    while !parar.load(Ordering::Relaxed) {
        intervalo.tick().await;
        let mut buffer = I420Buffer::new(LARGURA, ALTURA);
        let (passo_y, passo_u, passo_v) = buffer.strides();
        let (y, u, v) = buffer.data_mut();
        let barra = (n * 8 % u64::from(LARGURA)) as usize;
        let na_barra = |coluna: usize| coluna.abs_diff(barra) < 16;
        for linha in 0..ALTURA as usize {
            let fundo = 16 + (linha * 200 / ALTURA as usize) as u8;
            let inicio = linha * passo_y as usize;
            for (coluna, px) in y[inicio..inicio + LARGURA as usize].iter_mut().enumerate() {
                *px = if na_barra(coluna) { BARRA.0 } else { fundo };
            }
        }
        // Cor em meia resolução (4:2:0): cada amostra vale para 2×2 pixels.
        for linha in 0..(ALTURA / 2) as usize {
            for coluna in 0..(LARGURA / 2) as usize {
                let (cu, cv) = if na_barra(coluna * 2) {
                    (BARRA.1, BARRA.2)
                } else {
                    (128, 128)
                };
                u[linha * passo_u as usize + coluna] = cu;
                v[linha * passo_v as usize + coluna] = cv;
            }
        }
        // A hora da captura num relógio próprio: a ponte a alinha ao da libwebrtc (`TimestampAligner`).
        // O OpenH264 avisa uma vez, no primeiro quadro, "Actual input framerate 0" (com 0 fixo ou com
        // a hora real): é a conta dele antes de haver dois quadros.
        let quadro = VideoFrame {
            rotation: VideoRotation::VideoRotation0,
            timestamp_us: i64::try_from(relogio.elapsed().as_micros()).unwrap_or(i64::MAX),
            frame_metadata: None,
            buffer,
        };
        fonte.capture_frame(&quadro);
        n += 1;
    }
}

/// O quadro decodificado em BGRA, entregue ao `VideoPlayer` do Aylis. Devolve o tempo da conversão,
/// ou `None` se o quadro não veio em I420.
fn mostrar_quadro(sink: &FrameSink, buffer: &dyn VideoBuffer) -> Option<Duration> {
    let inicio = Instant::now();
    let i420 = buffer.as_i420()?;
    let (largura, altura) = (i420.width(), i420.height());
    let mut bgra = vec![0u8; largura as usize * altura as usize * 4];
    // O "ARGB" da libyuv é little-endian: na memória, B, G, R, A, o que o `Frame::bgra` espera.
    i420.to_argb(
        VideoFormatType::ARGB,
        &mut bgra,
        largura * 4,
        largura as i32,
        altura as i32,
    );
    // Ao vivo, o `VideoPlayer` mostra o último quadro empurrado, sem relógio: o tempo não importa.
    sink.push_frame(Frame::bgra(largura, altura, bgra, 0.0));
    Some(inicio.elapsed())
}

/// Lê as trilhas que chegam pelo WHEP e conta o que veio. Com `sink`, o vídeo vai para a janela.
fn ao_receber_trilha(
    runtime: tokio::runtime::Handle,
    recebido: Arc<Mutex<Recebido>>,
    sink: Option<FrameSink>,
    t0: Instant,
) -> Box<dyn FnMut(TrackEvent) + Send + Sync> {
    let sink = Arc::new(Mutex::new(sink));
    Box::new(move |evento: TrackEvent| {
        let recebido = Arc::clone(&recebido);
        match evento.track {
            MediaStreamTrack::Video(trilha) => {
                registrar(t0, "assinatura: chegou a trilha de vídeo");
                let sink = sink.lock().ok().and_then(|s| s.clone());
                runtime.spawn(async move {
                    let mut fluxo = NativeVideoStream::new(trilha);
                    while let Some(quadro) = fluxo.next().await {
                        let na_tela = sink.as_ref().map(|s| mostrar_quadro(s, quadro.buffer.as_ref()));
                        if let Ok(mut r) = recebido.lock() {
                            r.quadros_video += 1;
                            r.largura = quadro.buffer.width();
                            r.altura = quadro.buffer.height();
                            r.primeiro_quadro.get_or_insert_with(Instant::now);
                            match na_tela {
                                Some(Some(tempo)) => {
                                    r.quadros_na_tela += 1;
                                    r.conversao += tempo;
                                }
                                Some(None) => r.quadros_sem_i420 += 1,
                                None => {}
                            }
                        }
                    }
                });
            }
            MediaStreamTrack::Audio(trilha) => {
                registrar(t0, "assinatura: chegou a trilha de áudio");
                runtime.spawn(async move {
                    let mut fluxo = NativeAudioStream::new(trilha, TAXA as i32, 1);
                    while let Some(quadro) = fluxo.next().await {
                        let Ok(mut r) = recebido.lock() else { break };
                        let dados: &[i16] = &quadro.data;
                        r.amostras_audio += dados.len() as u64;
                        let soma: f64 = dados.iter().map(|&a| f64::from(a) * f64::from(a)).sum();
                        let rms = (soma / dados.len().max(1) as f64).sqrt();
                        if rms >= RMS_MINIMO {
                            r.primeiro_audio.get_or_insert_with(Instant::now);
                            r.amostras_com_som += dados.len() as u64;
                            r.soma_quadrados += soma;
                            let mut anterior = r.ultima_amostra;
                            let mut subidas = 0;
                            for &a in dados {
                                if anterior < 0 && a >= 0 {
                                    subidas += 1;
                                }
                                anterior = a;
                            }
                            r.subidas += subidas;
                        }
                        r.ultima_amostra = dados.last().copied().unwrap_or(0);
                    }
                });
            }
        }
    })
}

/// Codec, contadores e o par de candidatos escolhido, pelas estatísticas da conexão.
fn resumir_estatisticas(nome: &str, stats: &[RtcStats], t0: Instant) {
    let codec = |id: &str| {
        stats
            .iter()
            .find_map(|s| match s {
                RtcStats::Codec(c) if c.rtc.id == id => {
                    Some(format!("{} {}", c.codec.mime_type, c.codec.sdp_fmtp_line))
                }
                _ => None,
            })
            .unwrap_or_else(|| "?".into())
    };
    for s in stats {
        match s {
            RtcStats::OutboundRtp(o) if o.stream.kind == "video" => registrar(
                t0,
                format!(
                    "{nome}: vídeo saindo em {}; {} quadros codificados, {}×{}, codificador {:?}, limitação {:?}, {} bytes",
                    codec(&o.stream.codec_id),
                    o.outbound.frames_encoded,
                    o.outbound.frame_width,
                    o.outbound.frame_height,
                    o.outbound.encoder_implementation,
                    o.outbound.quality_limitation_reason,
                    o.sent.bytes_sent
                ),
            ),
            RtcStats::OutboundRtp(o) if o.stream.kind == "audio" => registrar(
                t0,
                format!(
                    "{nome}: áudio saindo em {}; {} pacotes, {} bytes",
                    codec(&o.stream.codec_id),
                    o.sent.packets_sent,
                    o.sent.bytes_sent
                ),
            ),
            RtcStats::InboundRtp(i) if i.stream.kind == "video" => registrar(
                t0,
                format!(
                    "{nome}: vídeo chegando em {}; {} quadros decodificados, {}×{}, decodificador {:?}, {} perdidos, {} congelamentos",
                    codec(&i.stream.codec_id),
                    i.inbound.frames_decoded,
                    i.inbound.frame_width,
                    i.inbound.frame_height,
                    i.inbound.decoder_implementation,
                    i.received.packets_lost,
                    i.inbound.freeze_count
                ),
            ),
            RtcStats::InboundRtp(i) if i.stream.kind == "audio" => registrar(
                t0,
                format!(
                    "{nome}: áudio chegando em {}; {} amostras, {} ocultadas, {} pacotes perdidos",
                    codec(&i.stream.codec_id),
                    i.inbound.total_samples_received,
                    i.inbound.concealed_samples,
                    i.received.packets_lost
                ),
            ),
            _ => {}
        }
    }
    let par_id = stats.iter().find_map(|s| match s {
        RtcStats::Transport(t) if !t.transport.selected_candidate_pair_id.is_empty() => {
            Some(t.transport.selected_candidate_pair_id.clone())
        }
        _ => None,
    });
    let par = par_id.and_then(|id| {
        stats.iter().find_map(|s| match s {
            RtcStats::CandidatePair(p) if p.rtc.id == id => Some(p),
            _ => None,
        })
    });
    let Some(par) = par else {
        registrar(t0, format!("{nome}: sem par de candidatos escolhido"));
        return;
    };
    let local = stats.iter().find_map(|s| match s {
        RtcStats::LocalCandidate(c) if c.rtc.id == par.candidate_pair.local_candidate_id => Some(&c.local_candidate),
        _ => None,
    });
    let remoto = stats.iter().find_map(|s| match s {
        RtcStats::RemoteCandidate(c) if c.rtc.id == par.candidate_pair.remote_candidate_id => Some(&c.remote_candidate),
        _ => None,
    });
    match (local, remoto) {
        (Some(l), Some(r)) => registrar(
            t0,
            format!(
                "{nome}: par escolhido: local {:?}/{} (até o TURN: {:?}) → remoto {:?}/{} {}:{}",
                l.candidate_type, l.protocol, l.relay_protocol, r.candidate_type, r.protocol, r.address, r.port
            ),
        ),
        _ => registrar(t0, format!("{nome}: par escolhido sem os candidatos nas estatísticas")),
    }
}

async fn encerrar_sessao(http: &reqwest::Client, sessao: &SessaoMediaMtx, nome: &str, t0: Instant) {
    let Some(recurso) = &sessao.recurso else {
        registrar(t0, format!("{nome}: o MediaMTX não mandou Location; sem DELETE"));
        return;
    };
    match http.delete(recurso).send().await {
        Ok(r) => registrar(t0, format!("{nome}: DELETE da sessão → HTTP {}", r.status())),
        Err(e) => registrar(t0, format!("{nome}: DELETE da sessão falhou: {}", descrever(&e))),
    }
}

async fn rodar(op: &Opcoes, t0: Instant, tela: Option<Tela>) -> Result<(), String> {
    let janela_fechada = tela.as_ref().map(|t| Arc::clone(&t.fechada));
    let sink = tela.map(|t| t.sink);
    let http = reqwest::Client::builder()
        .user_agent(concat!("conversa-desktop/prototipo-midia ", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| format!("cliente HTTP: {}", descrever(&e)))?;
    let (usuario_id, token) = entrar(&http, op, t0).await?;
    let ice = buscar_ice(&http, op, &token, t0).await?;
    let caminho = format!("prototipo-p3-u-{usuario_id}");
    let base = format!("{}/webrtc/{caminho}", op.servidor);
    registrar(
        t0,
        format!(
            "caminho {caminho} (não é call-*: o MediaMTX não grava); vídeo pedido {}",
            op.video.mime()
        ),
    );

    let fabrica = PeerConnectionFactory::default();
    let parar = Arc::new(AtomicBool::new(false));

    // Publicação (WHIP): uma trilha de áudio e uma de vídeo, só envio (o MediaMTX recusa mais, 406).
    let publicacao = fabrica
        .create_peer_connection(configuracao(&ice))
        .map_err(|e| format!("publicação: {e:?}"))?;
    let candidatos_pub = observar(&publicacao, "publicação", t0);
    let opcoes_audio = AudioSourceOptions {
        echo_cancellation: false,
        noise_suppression: false,
        auto_gain_control: false,
    };
    let fonte_audio = NativeAudioSource::new(opcoes_audio, TAXA, 1, 100);
    let fonte_video = NativeVideoSource::new(
        VideoResolution {
            width: LARGURA,
            height: ALTURA,
        },
        false,
    );
    let trilha_audio = fabrica.create_audio_track("p3-audio", fonte_audio.clone());
    let trilha_video = fabrica.create_video_track("p3-video", fonte_video.clone());
    let so_envio = || RtpTransceiverInit {
        direction: RtpTransceiverDirection::SendOnly,
        stream_ids: vec!["p3".into()],
        send_encodings: Vec::new(),
    };
    publicacao
        .add_transceiver(MediaStreamTrack::Audio(trilha_audio), so_envio())
        .map_err(|e| format!("publicação: transceptor de áudio: {e:?}"))?;
    let transceptor_video = publicacao
        .add_transceiver(MediaStreamTrack::Video(trilha_video), so_envio())
        .map_err(|e| format!("publicação: transceptor de vídeo: {e:?}"))?;
    preferir_codecs(
        &transceptor_video,
        fabrica.get_rtp_sender_capabilities(MediaType::Video),
        op.video,
    )?;
    let tarefa_audio = tokio::spawn(gerar_audio(fonte_audio, Arc::clone(&parar)));
    let tarefa_video = tokio::spawn(gerar_video(fonte_video, Arc::clone(&parar)));

    let sdp = oferta_com_candidatos(&publicacao, &candidatos_pub, op.prazo_coleta, "publicação", t0).await?;
    let ini = Instant::now();
    let whip = enviar_oferta(&http, &op.servidor, &format!("{base}/whip"), &sdp)
        .await?
        .ok_or("WHIP: 404")?;
    registrar(
        t0,
        format!(
            "WHIP: resposta em {} ms; a sessão para o DELETE: {:?}",
            ini.elapsed().as_millis(),
            whip.recurso
        ),
    );
    aplicar_resposta(&publicacao, &whip.resposta, "publicação").await?;
    let tempo = esperar_conexao(&publicacao, "publicação").await?;
    registrar(
        t0,
        format!("publicação conectada {} ms depois da resposta", tempo.as_millis()),
    );

    // Assinatura (WHEP): recvonly, como o web (`pc.addTransceiver('audio', { direction: 'recvonly' })`).
    let assinatura = fabrica
        .create_peer_connection(configuracao(&ice))
        .map_err(|e| format!("assinatura: {e:?}"))?;
    let candidatos_ass = observar(&assinatura, "assinatura", t0);
    let so_recebimento = || RtpTransceiverInit {
        direction: RtpTransceiverDirection::RecvOnly,
        stream_ids: Vec::new(),
        send_encodings: Vec::new(),
    };
    assinatura
        .add_transceiver_for_media(MediaType::Audio, so_recebimento())
        .map_err(|e| format!("assinatura: transceptor de áudio: {e:?}"))?;
    assinatura
        .add_transceiver_for_media(MediaType::Video, so_recebimento())
        .map_err(|e| format!("assinatura: transceptor de vídeo: {e:?}"))?;
    let recebido = Arc::new(Mutex::new(Recebido::default()));
    assinatura.on_track(Some(ao_receber_trilha(
        tokio::runtime::Handle::current(),
        Arc::clone(&recebido),
        sink,
        t0,
    )));
    let sdp = oferta_com_candidatos(&assinatura, &candidatos_ass, op.prazo_coleta, "assinatura", t0).await?;
    let mut whep = None;
    for tentativa in 1..=TENTATIVAS_WHEP {
        match enviar_oferta(&http, &op.servidor, &format!("{base}/whep"), &sdp).await? {
            Some(sessao) => {
                registrar(
                    t0,
                    format!(
                        "WHEP: resposta na tentativa {tentativa}; a sessão para o DELETE: {:?}",
                        sessao.recurso
                    ),
                );
                whep = Some(sessao);
                break;
            }
            None => tokio::time::sleep(Duration::from_millis(250)).await,
        }
    }
    let whep = whep.ok_or(format!("WHEP: 404 em {TENTATIVAS_WHEP} tentativas"))?;
    let resposta_whep = Instant::now();
    aplicar_resposta(&assinatura, &whep.resposta, "assinatura").await?;
    let tempo = esperar_conexao(&assinatura, "assinatura").await?;
    registrar(
        t0,
        format!("assinatura conectada {} ms depois da resposta", tempo.as_millis()),
    );

    for _ in 0..op.segundos.div_ceil(2) {
        if janela_fechada.as_ref().is_some_and(|f| f.load(Ordering::SeqCst)) {
            registrar(t0, "a janela foi fechada: encerrando antes do fim");
            break;
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
        if let Ok(r) = recebido.lock() {
            registrar(
                t0,
                format!(
                    "recebido até agora: {} quadros de vídeo {}×{}, {:.2} s de áudio",
                    r.quadros_video,
                    r.largura,
                    r.altura,
                    r.amostras_audio as f64 / f64::from(TAXA)
                ),
            );
        }
    }

    resumir_estatisticas(
        "publicação",
        &publicacao.get_stats().await.map_err(|e| format!("{e:?}"))?,
        t0,
    );
    resumir_estatisticas(
        "assinatura",
        &assinatura.get_stats().await.map_err(|e| format!("{e:?}"))?,
        t0,
    );

    parar.store(true, Ordering::Relaxed);
    let _ = tarefa_audio.await;
    let _ = tarefa_video.await;
    encerrar_sessao(&http, &whep, "assinatura", t0).await;
    encerrar_sessao(&http, &whip, "publicação", t0).await;
    assinatura.close();
    publicacao.close();

    let r = recebido.lock().map_err(|_| "contadores envenenados")?;
    let segundos_com_som = r.amostras_com_som as f64 / f64::from(TAXA);
    let frequencia = if segundos_com_som > 0.0 {
        r.subidas as f64 / segundos_com_som
    } else {
        0.0
    };
    let rms = if r.amostras_com_som > 0 {
        (r.soma_quadrados / r.amostras_com_som as f64).sqrt()
    } else {
        0.0
    };
    let depois_do_whep = |quando: Option<Instant>| {
        quando
            .map(|q| format!("{} ms", q.saturating_duration_since(resposta_whep).as_millis()))
            .unwrap_or_else(|| "nunca".into())
    };
    registrar(
        t0,
        format!(
            "RESULTADO: vídeo {} quadros {}×{} (o primeiro {} depois da resposta WHEP); áudio {:.2} s com som, \
             {frequencia:.1} Hz (esperado {TOM_HZ}), RMS {rms:.0} (enviado {:.0}; o primeiro som {} depois)",
            r.quadros_video,
            r.largura,
            r.altura,
            depois_do_whep(r.primeiro_quadro),
            segundos_com_som,
            AMPLITUDE / 2f64.sqrt(),
            depois_do_whep(r.primeiro_audio)
        ),
    );
    if op.janela {
        let media_ms = if r.quadros_na_tela > 0 {
            r.conversao.as_secs_f64() * 1000.0 / r.quadros_na_tela as f64
        } else {
            0.0
        };
        registrar(
            t0,
            format!(
                "RESULTADO: janela: {} quadros entregues ao FrameSink (conversão I420 → BGRA em {media_ms:.2} ms \
                 por quadro, em média), {} fora de I420",
                r.quadros_na_tela, r.quadros_sem_i420
            ),
        );
        if r.quadros_na_tela == 0 {
            return Err("nenhum quadro chegou à janela".into());
        }
    }
    if r.quadros_video == 0 || r.amostras_com_som == 0 {
        return Err("a mídia não voltou pelo WHEP".into());
    }
    if (frequencia - TOM_HZ).abs() > 5.0 {
        return Err(format!("o tom voltou em {frequencia:.1} Hz, não em {TOM_HZ} Hz"));
    }
    Ok(())
}
