//! O [`MotorLiveKit`]: o [`Motor`] sobre a libwebrtc da LiveKit (TODO 6.5, FC-704; ADR 0004; o que
//! o protótipo P3 provou em `ferramentas/prototipo-midia/src/loopback.rs`). Só com a feature
//! `nativa`.
//!
//! - **Uma fábrica por processo** ([`fabrica`]), criada na primeira chamada e nunca trocada (a
//!   libwebrtc tem as threads e o ADM dela; uma segunda fábrica abriria outro ADM).
//! - **A conexão âncora (registro `2026-11-28-61`):** quando a última `PeerConnection` do processo
//!   é solta, a libwebrtc 0.4.0 termina o ADM (o `Terminate`), e o `Init` do `AdmProxy` da LiveKit
//!   não faz nada: o ADM ficava morto (o `recording_devices()` e o `playout_devices()` davam -1), e
//!   a segunda chamada do processo não abria o microfone (nem tocava o som dos outros). A fábrica
//!   nasce com uma conexão vazia que nunca é fechada nem solta ([`ANCORA`]): sem transceptor nem
//!   ICE, não abre porta nem fala com ninguém, e o ADM fica vivo do começo ao fim do processo.
//! - **Áudio pelo ADM do Windows (WASAPI):** a fábrica pega o ADM da plataforma
//!   (`acquire_platform_adm`) com a reprodução ligada (o áudio de quem fala sai no alto-falante, e o
//!   cancelamento de eco tem a referência do que tocou) e a gravação desligada até abrir o
//!   microfone. O microfone é a trilha do ADM (`create_device_audio_track`), que a ponte da LiveKit
//!   cria com o **cancelamento de eco, a supressão de ruído e o ganho automático** ligados
//!   (`webrtc-sys` 0.3.53, `peer_connection_factory.cpp`): o APM da libwebrtc, o mesmo do Chrome.
//! - **ICE:** os servidores do `GET /api/ice` de cada conexão, o `relay` quando o servidor força o
//!   TURN e o `GatherOnce` (com o padrão da LiveKit, `GatherContinually`, a coleta nunca chega a
//!   `Complete`); a oferta sai pela [`EsperaColeta`] com os candidatos do `on_ice_candidate`
//!   ([`sdp_com_candidatos`]), porque a 0.4.0 só expõe o `current_local_description`, vazio até a
//!   resposta.
//! - **Codecs:** o vídeo com o H264 e o VP9 primeiro ([`ordenar_gravaveis`]); o Opus estéreo na
//!   oferta da "Música" e na de toda assinatura (como o Kotlin); o teto do Opus no `RtpSender`.
//! - **Câmera (6.18):** a libwebrtc 0.4.0 da LiveKit não captura a câmera (só a tela, pelo
//!   `desktop_capturer`): os quadros vêm do Media Foundation (o `CapturaDaCamera` do
//!   `camera_nativa`, no Windows) para uma `NativeVideoSource` própria, com a trilha `video0`. A
//!   câmera é a escolhida nas Configurações (o [`MotorLiveKit::com_camera_escolhida`]), no tamanho e
//!   nos quadros da qualidade. Desligada na chamada ([`Motor::camera`] com `false`), a captura para e
//!   a câmera é solta (a trilha fica, sem quadros); ligada de novo, volta a capturar. Sem câmera (ou
//!   fora do Windows), o [`Motor::abrir_camera`] diz que não há, e a chamada de vídeo sai só com o
//!   áudio (o `fallback` do gerenciador).
//! - **Registro:** o estado das conexões, os tipos dos candidatos e o tempo da coleta; nunca o SDP,
//!   a credencial do TURN nem os endereços dos candidatos. O erro da libwebrtc vai só pelo tipo (a
//!   mensagem pode trazer uma linha do SDP).
//!
//! O binário vem do cache conferido (o `LK_CUSTOM_WEBRTC` do `.cargo/config.toml` da raiz) e é
//! ligado estático: não há DLL para carregar. Ligar pede o `+crt-static` no executável.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use libwebrtc::peer_connection::{IceCandidateError, TrackEvent};
use libwebrtc::peer_connection_factory::native::PeerConnectionFactoryExt;
use libwebrtc::prelude::*;
use libwebrtc::stats::RtcStats;
#[cfg(windows)]
use libwebrtc::video_source::native::NativeVideoSource;

#[cfg(windows)]
use crate::camera_nativa::{CapturaDaCamera, PedidoDaCamera};

use crate::coleta::{CandidatoColhido, EsperaColeta, resumo_dos_candidatos, sdp_com_candidatos};
use crate::config::ConfigDaMidia;
use crate::ice::{self, PoliticaIce};
use crate::midia::FalhaWebRtc;
use crate::motor::{
    AudioEnviado, AvisosDaConexao, Conexao, EstadoDaConexao, Futuro, Motor, PedidoDeConexao, TipoDeConexao,
};
use crate::sdp::{com_opus_estereo, ordenar_gravaveis};

/// O nome do *stream* das trilhas publicadas (o do Kotlin).
const STREAM: &str = "conversa";

/// A fábrica do processo (o `@Singleton` do Kotlin): criada uma vez, nunca trocada.
static FABRICA: OnceLock<PeerConnectionFactory> = OnceLock::new();

/// A conexão vazia que segura o ADM vivo (ver o topo do módulo): criada com a fábrica, nunca
/// fechada nem solta. `None` se a libwebrtc a recusou (fica no registro).
static ANCORA: OnceLock<Option<PeerConnection>> = OnceLock::new();

/// A fábrica única, com o ADM do Windows: a reprodução ligada e a gravação desligada até o microfone
/// abrir, e a [`ANCORA`] criada junto.
pub fn fabrica() -> &'static PeerConnectionFactory {
    FABRICA.get_or_init(|| {
        let fabrica = PeerConnectionFactory::default();
        let adm = fabrica.acquire_platform_adm();
        fabrica.set_adm_recording_enabled(false);
        fabrica.set_adm_playout_enabled(true);
        let ancora = match fabrica.create_peer_connection(RtcConfiguration::default()) {
            Ok(ancora) => Some(ancora),
            Err(erro) => {
                tracing::warn!(
                    "libwebrtc: a conexão âncora não abriu ({:?}): o ADM morre ao fim da primeira chamada",
                    erro.error_type
                );
                None
            }
        };
        let _ = ANCORA.set(ancora);
        tracing::info!(
            "libwebrtc: fábrica criada; ADM do sistema {}, {} microfone(s), {} saída(s) de som",
            if adm { "ativo" } else { "indisponível" },
            fabrica.recording_devices().max(0),
            fabrica.playout_devices().max(0)
        );
        registrar_os_dispositivos(&fabrica, "na criação da fábrica");
        fabrica
    })
}

/// Os nomes dos dispositivos de gravação do ADM, na ordem dos índices (vazio: nenhum, ou o ADM não
/// iniciado).
fn nomes_de_gravacao(fabrica: &PeerConnectionFactory) -> Vec<String> {
    let quantos = u16::try_from(fabrica.recording_devices()).unwrap_or(0);
    (0..quantos).map(|i| fabrica.recording_device_name(i)).collect()
}

fn nomes_de_reproducao(fabrica: &PeerConnectionFactory) -> Vec<String> {
    let quantos = u16::try_from(fabrica.playout_devices()).unwrap_or(0);
    (0..quantos).map(|i| fabrica.playout_device_name(i)).collect()
}

/// "0: Microfone (Realtek); 1: Headset" (ou "nenhum").
fn lista_numerada(nomes: &[String]) -> String {
    if nomes.is_empty() {
        return "nenhum".into();
    }
    nomes
        .iter()
        .enumerate()
        .map(|(i, nome)| format!("{i}: {nome}"))
        .collect::<Vec<_>>()
        .join("; ")
}

/// O que o ADM vê (registro `2026-11-28-62`, o diagnóstico do microfone): a contagem (negativa = o
/// ADM não iniciado), os dispositivos de gravação e de reprodução com o índice e o nome (os nomes
/// dos aparelhos, sem nada da pessoa) e se a gravação está ligada.
fn registrar_os_dispositivos(fabrica: &PeerConnectionFactory, quando: &str) {
    let gravacao = fabrica.recording_devices();
    let reproducao = fabrica.playout_devices();
    if gravacao < 0 || reproducao < 0 {
        tracing::warn!(
            "ADM {quando}: não iniciado (gravação {gravacao}, reprodução {reproducao}); ativo: {}, referências: {}",
            fabrica.is_platform_adm_active(),
            fabrica.platform_adm_ref_count()
        );
    }
    tracing::info!(
        "ADM {quando}: gravação ({gravacao}) [{}]; reprodução ({reproducao}) [{}]; gravação ligada: {}, \
         iniciada: {}; reprodução ligada: {}, iniciada: {}",
        lista_numerada(&nomes_de_gravacao(fabrica)),
        lista_numerada(&nomes_de_reproducao(fabrica)),
        fabrica.adm_recording_enabled(),
        fabrica.recording_is_initialized(),
        fabrica.adm_playout_enabled(),
        fabrica.playout_is_initialized()
    );
}

fn trava<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A câmera escolhida agora (o identificador das Configurações; `None`: a padrão do Windows).
pub type CameraEscolhida = Arc<dyn Fn() -> Option<String> + Send + Sync>;

/// O microfone escolhido agora (o nome das Configurações, DSK-30; `None`: o padrão).
pub type MicrofoneEscolhido = Arc<dyn Fn() -> Option<String> + Send + Sync>;

/// O motor de verdade. Um por app (a fábrica é uma só de qualquer jeito).
#[derive(Default)]
pub struct MotorLiveKit {
    local: Mutex<Local>,
    #[cfg_attr(not(windows), allow(dead_code))]
    camera_escolhida: Option<CameraEscolhida>,
    microfone_escolhido: Option<MicrofoneEscolhido>,
    /// O dispositivo de gravação posto no ADM (o índice e o nome); `None`: o da libwebrtc, o
    /// padrão de comunicação do Windows.
    gravacao_posta: Mutex<Option<(u16, String)>>,
}

#[derive(Default)]
struct Local {
    audio: Option<RtcAudioTrack>,
    /// A trilha da câmera (6.18), sobre a fonte própria.
    video: Option<RtcVideoTrack>,
    #[cfg(windows)]
    camera: Option<CameraAberta>,
}

/// A câmera aberta: a fonte dos quadros, o pedido (para voltar a capturar depois de desligada) e a
/// captura (`None` com a câmera desligada; solta, a câmera fecha).
#[cfg(windows)]
struct CameraAberta {
    fonte: NativeVideoSource,
    pedido: PedidoDaCamera,
    captura: Option<CapturaDaCamera>,
}

impl MotorLiveKit {
    pub fn new() -> Self {
        Self::default()
    }

    /// Lê a câmera a abrir de `escolhida` a cada abertura (a escolha das Configurações, DSK-30).
    /// Sem isto, a padrão do Windows.
    #[must_use]
    pub fn com_camera_escolhida(mut self, escolhida: CameraEscolhida) -> Self {
        self.camera_escolhida = Some(escolhida);
        self
    }

    /// Lê o microfone a abrir de `escolhido` a cada abertura (a escolha das Configurações, DSK-30)
    /// e o põe no ADM. Sem isto (ou sem escolha), o da libwebrtc: o padrão de comunicação do
    /// Windows.
    #[must_use]
    pub fn com_microfone_escolhido(mut self, escolhido: MicrofoneEscolhido) -> Self {
        self.microfone_escolhido = Some(escolhido);
        self
    }

    /// Põe no ADM o microfone escolhido, antes de ligar a gravação (com a gravação iniciada, o ADM
    /// do Windows recusa a troca). Registra a escolha e o resultado.
    fn aplicar_o_microfone_escolhido(&self, fabrica: &PeerConnectionFactory) {
        let escolhido = self.microfone_escolhido.as_ref().and_then(|escolhido| escolhido());
        let mut posta = trava(&self.gravacao_posta);
        let Some(escolhido) = escolhido.filter(|e| !e.trim().is_empty()) else {
            match posta.as_ref() {
                None => tracing::info!(
                    "microfone: sem escolha nas Configurações; em uso o padrão de comunicação do Windows"
                ),
                // A ponte da 0.4.0 só troca por índice ou GUID: não há como voltar ao padrão.
                Some((indice, nome)) => tracing::info!(
                    "microfone: sem escolha nas Configurações; segue o posto antes ({indice}: {nome}) até o app \
                     reabrir"
                ),
            }
            return;
        };
        let nomes = nomes_de_gravacao(fabrica);
        let Some(indice) = crate::motor::dispositivo_pelo_nome(&nomes, &escolhido) else {
            tracing::warn!(
                "microfone: o escolhido nas Configurações ({escolhido}) não está na lista do ADM [{}]; em uso {}",
                lista_numerada(&nomes),
                posta.as_ref().map_or_else(
                    || "o padrão de comunicação do Windows".to_owned(),
                    |(i, n)| format!("{i}: {n}")
                )
            );
            return;
        };
        let Ok(indice) = u16::try_from(indice) else {
            return;
        };
        let nome = nomes.get(usize::from(indice)).cloned().unwrap_or_default();
        if fabrica.recording_is_initialized() {
            let parou = fabrica.stop_recording();
            tracing::info!("microfone: a gravação do ADM estava iniciada; parar antes da troca: {parou}");
        }
        let aplicado = fabrica.set_recording_device(indice);
        if aplicado {
            tracing::info!(
                "microfone: o escolhido nas Configurações ({escolhido}) foi aplicado ao ADM: {indice}: {nome}"
            );
            *posta = Some((indice, nome));
        } else {
            tracing::warn!(
                "microfone: o ADM recusou o escolhido nas Configurações ({escolhido}, {indice}: {nome}); em uso {}",
                posta.as_ref().map_or_else(
                    || "o padrão de comunicação do Windows".to_owned(),
                    |(i, n)| format!("{i}: {n}")
                )
            );
        }
    }
}

impl Motor for MotorLiveKit {
    fn abrir_microfone(&self, config: &ConfigDaMidia) -> bool {
        let mut local = trava(&self.local);
        if local.audio.is_some() {
            return true;
        }
        let fabrica = fabrica();
        registrar_os_dispositivos(fabrica, "ao abrir o microfone");
        let dispositivos = fabrica.recording_devices();
        if dispositivos < 0 {
            // O ADM terminado (a falta da âncora; registro `2026-11-28-61`).
            tracing::warn!("microfone indisponível: o ADM do sistema não está iniciado");
            return false;
        }
        if dispositivos == 0 {
            tracing::warn!("microfone indisponível: nenhum dispositivo de gravação");
            return false;
        }
        if !(config.cancelamento_eco && config.reducao_ruido && config.ganho_automatico) {
            // A trilha do ADM da 0.4.0 sempre liga os três (não há como escolher na ponte).
            tracing::debug!("o eco, o ruído e o ganho ficam ligados: a trilha do ADM não os separa");
        }
        self.aplicar_o_microfone_escolhido(fabrica);
        fabrica.set_adm_recording_enabled(true);
        tracing::info!(
            "microfone: set_adm_recording_enabled(true) → gravação ligada: {}, iniciada: {}",
            fabrica.adm_recording_enabled(),
            fabrica.recording_is_initialized()
        );
        let audio = fabrica.create_device_audio_track("audio0");
        tracing::info!(
            "microfone: trilha {} criada ({:?}, ligada: {})",
            audio.id(),
            audio.state(),
            audio.enabled()
        );
        local.audio = Some(audio);
        true
    }

    /// Abre a câmera escolhida e espera o primeiro quadro (até alguns segundos); a trilha nasce só
    /// com a câmera mandando quadros.
    #[cfg(windows)]
    fn abrir_camera(&self, config: &ConfigDaMidia) -> bool {
        let mut local = trava(&self.local);
        if local.video.is_some() {
            return true;
        }
        let tamanho = config.resolucao.largura_altura();
        let pedido = PedidoDaCamera {
            escolhida: self.camera_escolhida.as_ref().and_then(|escolhida| escolhida()),
            tamanho,
            quadros: config.quadros,
        };
        let fonte = NativeVideoSource::new(
            VideoResolution {
                width: tamanho.0,
                height: tamanho.1,
            },
            false,
        );
        match CapturaDaCamera::abrir(pedido.clone(), fonte.clone()) {
            Ok(captura) => {
                local.video = Some(fabrica().create_video_track("video0", fonte.clone()));
                local.camera = Some(CameraAberta {
                    fonte,
                    pedido,
                    captura: Some(captura),
                });
                true
            }
            Err(falha) => {
                tracing::warn!("a câmera não abriu: {falha}");
                false
            }
        }
    }

    #[cfg(not(windows))]
    fn abrir_camera(&self, _config: &ConfigDaMidia) -> bool {
        tracing::debug!("a câmera da chamada só é capturada no Windows (TODO 6.18): só o áudio");
        trava(&self.local).video.is_some()
    }

    fn microfone(&self, ligado: bool) {
        if let Some(audio) = &trava(&self.local).audio {
            let aceitou = audio.set_enabled(ligado);
            tracing::info!(
                "microfone: trilha {} (o mudo), aceito: {aceitou}",
                if ligado { "ligada" } else { "desligada" }
            );
        }
    }

    /// Desligada, a captura para e a câmera é solta (a luz apaga); ligada, volta a capturar na
    /// mesma fonte (a trilha publicada não muda).
    fn camera(&self, ligada: bool) {
        #[cfg_attr(not(windows), allow(unused_mut))]
        let mut local = trava(&self.local);
        if let Some(video) = &local.video {
            video.set_enabled(ligada);
        }
        #[cfg(windows)]
        if let Some(camera) = local.camera.as_mut() {
            if !ligada {
                if let Some(mut captura) = camera.captura.take() {
                    captura.parar();
                }
            } else if camera.captura.is_none() {
                match CapturaDaCamera::abrir(camera.pedido.clone(), camera.fonte.clone()) {
                    Ok(captura) => camera.captura = Some(captura),
                    Err(falha) => tracing::warn!("a câmera não voltou: {falha}"),
                }
            }
        }
    }

    fn conexao(&self, pedido: PedidoDeConexao) -> Result<Arc<dyn Conexao>, FalhaWebRtc> {
        let fabrica = fabrica();
        let pc = fabrica
            .create_peer_connection(configuracao(&pedido.ice))
            .map_err(|erro| {
                FalhaWebRtc(format!(
                    "{}: a conexão não abriu ({:?})",
                    pedido.rotulo, erro.error_type
                ))
            })?;
        let espera = Arc::new(EsperaColeta::new());
        let candidatos: Arc<Mutex<Vec<CandidatoColhido>>> = Arc::default();
        // O som recebido (CHA-23): ligado até o `som(false)`; a trilha que chegar depois segue.
        let som = Arc::new(AtomicBool::new(true));
        observar(&pc, &pedido.rotulo, &pedido.avisos, &espera, &candidatos, &som);
        let transceptores = match pedido.tipo {
            TipoDeConexao::Publicacao { .. } => self.trilhas_da_publicacao(&pc, fabrica),
            TipoDeConexao::Assinatura { video } => trilhas_da_assinatura(&pc, video),
        };
        if let Err(falha) = transceptores {
            pc.close();
            return Err(FalhaWebRtc(format!("{}: {falha}", pedido.rotulo)));
        }
        Ok(Arc::new(ConexaoLiveKit {
            pc,
            tipo: pedido.tipo,
            rotulo: pedido.rotulo,
            espera,
            candidatos,
            som,
        }))
    }

    fn fechar_local(&self) {
        let mut local = trava(&self.local);
        if let Some(audio) = local.audio.take() {
            audio.set_enabled(false);
            fabrica().set_adm_recording_enabled(false);
            tracing::info!("microfone: fechado (a gravação do ADM desligada)");
        }
        if let Some(video) = local.video.take() {
            video.set_enabled(false);
        }
        // Solta a câmera: a thread da captura sai e desliga a fonte do Media Foundation.
        #[cfg(windows)]
        {
            local.camera = None;
        }
    }
}

impl MotorLiveKit {
    /// Só envio: o microfone e, se houver, a câmera com os codecs graváveis primeiro (o MediaMTX
    /// recusa mais de uma trilha de cada tipo, 406).
    fn trilhas_da_publicacao(&self, pc: &PeerConnection, fabrica: &PeerConnectionFactory) -> Result<(), String> {
        let (audio, video) = {
            let local = trava(&self.local);
            (local.audio.clone(), local.video.clone())
        };
        if audio.is_none() && video.is_none() {
            return Err("nada para publicar".into());
        }
        let so_envio = || RtpTransceiverInit {
            direction: RtpTransceiverDirection::SendOnly,
            stream_ids: vec![STREAM.into()],
            send_encodings: Vec::new(),
        };
        if let Some(audio) = audio {
            pc.add_transceiver(MediaStreamTrack::Audio(audio), so_envio())
                .map_err(|erro| format!("transceptor do áudio ({:?})", erro.error_type))?;
        }
        if let Some(video) = video {
            let transceptor = pc
                .add_transceiver(MediaStreamTrack::Video(video), so_envio())
                .map_err(|erro| format!("transceptor do vídeo ({:?})", erro.error_type))?;
            let codecs = ordenar_gravaveis(fabrica.get_rtp_sender_capabilities(MediaType::Video).codecs, |c| {
                c.mime_type.as_str()
            });
            if let Err(erro) = transceptor.set_codec_preferences(codecs) {
                tracing::warn!("a preferência de codec foi recusada ({:?})", erro.error_type);
            }
        }
        Ok(())
    }
}

/// Só recepção, como o web (`addTransceiver('audio', { direction: 'recvonly' })`).
fn trilhas_da_assinatura(pc: &PeerConnection, video: bool) -> Result<(), String> {
    let so_recepcao = || RtpTransceiverInit {
        direction: RtpTransceiverDirection::RecvOnly,
        stream_ids: Vec::new(),
        send_encodings: Vec::new(),
    };
    pc.add_transceiver_for_media(MediaType::Audio, so_recepcao())
        .map_err(|erro| format!("transceptor do áudio ({:?})", erro.error_type))?;
    if video {
        pc.add_transceiver_for_media(MediaType::Video, so_recepcao())
            .map_err(|erro| format!("transceptor do vídeo ({:?})", erro.error_type))?;
    }
    Ok(())
}

/// A `RtcConfiguration` de uma conexão: os servidores com URL, o `relay` e o `GatherOnce`.
fn configuracao(ice: &conversa_modelo::chamada::ServidoresIce) -> RtcConfiguration {
    let (servidores, politica) = ice::configuracao(ice);
    let mut config = RtcConfiguration::default();
    config.ice_servers = servidores
        .into_iter()
        .map(|s| IceServer {
            urls: s.urls.clone(),
            username: s.usuario.clone().unwrap_or_default(),
            password: s.credencial.as_ref().map(|c| c.valor().to_owned()).unwrap_or_default(),
        })
        .collect();
    config.ice_transport_type = match politica {
        PoliticaIce::SoRelay => IceTransportsType::Relay,
        PoliticaIce::Todos => IceTransportsType::All,
    };
    config.continual_gathering_policy = ContinualGatheringPolicy::GatherOnce;
    config
}

/// Os avisos da libwebrtc: os candidatos e a coleta (para a [`EsperaColeta`]), o estado da conexão e
/// a trilha de vídeo que chega. Ligados ao criar: antes do `setRemoteDescription`.
fn observar(
    pc: &PeerConnection,
    rotulo: &str,
    avisos: &AvisosDaConexao,
    espera: &Arc<EsperaColeta>,
    candidatos: &Arc<Mutex<Vec<CandidatoColhido>>>,
    som: &Arc<AtomicBool>,
) {
    {
        let espera = Arc::clone(espera);
        let candidatos = Arc::clone(candidatos);
        pc.on_ice_candidate(Some(Box::new(move |candidato: IceCandidate| {
            let texto = candidato.candidate();
            espera.ao_candidato(&texto);
            trava(&candidatos).push(CandidatoColhido {
                linha_m: candidato.sdp_mline_index(),
                texto,
            });
        })));
    }
    {
        let espera = Arc::clone(espera);
        pc.on_ice_gathering_state_change(Some(Box::new(move |estado: IceGatheringState| {
            espera.ao_mudar_coleta(estado == IceGatheringState::Complete);
        })));
    }
    {
        let rotulo = rotulo.to_owned();
        pc.on_ice_candidate_error(Some(Box::new(move |erro: IceCandidateError| {
            // O código e o texto do TURN (a alocação recusada, por exemplo); o endereço do TURN é o
            // do `GET /api/ice`, sem a credencial.
            tracing::debug!(
                "{rotulo}: erro na coleta ICE em {}: {} {}",
                erro.url,
                erro.error_code,
                erro.error_text
            );
        })));
    }
    {
        let ao_mudar = Arc::clone(&avisos.ao_mudar);
        pc.on_connection_state_change(Some(Box::new(move |estado: PeerConnectionState| {
            ao_mudar(estado_da_conexao(estado));
        })));
    }
    {
        let ao_video = Arc::clone(&avisos.ao_video);
        let som = Arc::clone(som);
        pc.on_track(Some(Box::new(move |evento: TrackEvent| {
            // O áudio de quem fala toca sozinho, pelo ADM, no processo (sem janela nenhuma:
            // CHA-23), com o som dos outros como está; o vídeo vai para a tela (6.18).
            match &evento.track {
                MediaStreamTrack::Video(_) => ao_video(),
                MediaStreamTrack::Audio(audio) => {
                    if !som.load(Ordering::Relaxed) {
                        audio.set_enabled(false);
                    }
                }
            }
        })));
    }
}

fn estado_da_conexao(estado: PeerConnectionState) -> EstadoDaConexao {
    match estado {
        PeerConnectionState::New => EstadoDaConexao::Nova,
        PeerConnectionState::Connecting => EstadoDaConexao::Conectando,
        PeerConnectionState::Connected => EstadoDaConexao::Conectada,
        PeerConnectionState::Disconnected => EstadoDaConexao::Desconectada,
        PeerConnectionState::Failed => EstadoDaConexao::Falhou,
        PeerConnectionState::Closed => EstadoDaConexao::Fechada,
    }
}

struct ConexaoLiveKit {
    pc: PeerConnection,
    tipo: TipoDeConexao,
    rotulo: String,
    espera: Arc<EsperaColeta>,
    candidatos: Arc<Mutex<Vec<CandidatoColhido>>>,
    /// O som recebido ligado (CHA-23), também para a trilha que o `on_track` trouxer depois.
    som: Arc<AtomicBool>,
}

impl ConexaoLiveKit {
    async fn montar_oferta(&self) -> Result<String, FalhaWebRtc> {
        let opcoes = OfferOptions {
            ice_restart: false,
            // `None`: os transceptores ficam com a direção que têm (o `Some(false)` padrão da 0.4.0
            // deixaria a assinatura inativa).
            offer_to_receive_audio: None,
            offer_to_receive_video: None,
        };
        let oferta = self
            .pc
            .create_offer(opcoes)
            .await
            .map_err(|erro| FalhaWebRtc(format!("{}: create_offer ({:?})", self.rotulo, erro.error_type)))?;
        let estereo = match self.tipo {
            TipoDeConexao::Publicacao { estereo } => estereo,
            TipoDeConexao::Assinatura { .. } => true,
        };
        let (sdp, local) = if estereo {
            let sdp = com_opus_estereo(&oferta.to_string());
            let local = SessionDescription::parse(&sdp, SdpType::Offer)
                .map_err(|_| FalhaWebRtc(format!("{}: a oferta estéreo não se lê", self.rotulo)))?;
            (sdp, local)
        } else {
            (oferta.to_string(), oferta)
        };
        self.pc.set_local_description(local).await.map_err(|erro| {
            FalhaWebRtc(format!(
                "{}: set_local_description ({:?})",
                self.rotulo, erro.error_type
            ))
        })?;
        let inicio = tokio::time::Instant::now();
        self.espera.esperar().await;
        let lista = trava(&self.candidatos).clone();
        tracing::info!(
            "{}: oferta pronta depois de {} ms de coleta (candidatos: {})",
            self.rotulo,
            inicio.elapsed().as_millis(),
            resumo_dos_candidatos(lista.iter().map(|c| c.texto.as_str()))
        );
        if lista.is_empty() {
            return Err(FalhaWebRtc(format!(
                "{}: nenhum candidato ICE (o TURN respondeu?)",
                self.rotulo
            )));
        }
        Ok(sdp_com_candidatos(&sdp, &lista))
    }

    async fn aplicar(&self, sdp: String) -> Result<(), FalhaWebRtc> {
        let resposta = SessionDescription::parse(&sdp, SdpType::Answer)
            .map_err(|_| FalhaWebRtc(format!("{}: a resposta do MediaMTX não se lê", self.rotulo)))?;
        self.pc.set_remote_description(resposta).await.map_err(|erro| {
            FalhaWebRtc(format!(
                "{}: set_remote_description ({:?})",
                self.rotulo, erro.error_type
            ))
        })
    }
}

impl Conexao for ConexaoLiveKit {
    fn oferta(&self) -> Futuro<'_, Result<String, FalhaWebRtc>> {
        Box::pin(self.montar_oferta())
    }

    fn aplicar_resposta(&self, sdp: String) -> Futuro<'_, Result<(), FalhaWebRtc>> {
        Box::pin(self.aplicar(sdp))
    }

    /// O teto do Opus (32/64/128 kbps) e, no vídeo, os quadros e a banda, como o
    /// `aplicarParametrosEnvio` do web.
    fn aplicar_limites(&self, config: &ConfigDaMidia) {
        for transceptor in self.pc.transceivers() {
            let envio = transceptor.sender();
            let Some(trilha) = envio.track() else {
                continue;
            };
            let mut parametros = envio.parameters();
            let Some(codificacao) = parametros.encodings.first_mut() else {
                continue;
            };
            match trilha {
                MediaStreamTrack::Audio(_) => codificacao.max_bitrate = Some(config.qualidade_audio.bitrate()),
                MediaStreamTrack::Video(_) => {
                    codificacao.max_framerate = Some(f64::from(config.quadros));
                    codificacao.max_bitrate = config.banda.bitrate();
                }
            }
            if let Err(erro) = envio.set_parameters(parametros) {
                tracing::warn!(
                    "{}: os limites de envio foram recusados ({:?})",
                    self.rotulo,
                    erro.error_type
                );
            }
        }
    }

    /// O som recebido (CHA-23): o `set_enabled` das trilhas de áudio dos receptores (desligada, a
    /// libwebrtc põe o volume da saída dela em zero, como o `track.enabled` do navegador). A
    /// trilha que chegar depois pega o valor no `on_track`.
    fn som(&self, ligado: bool) {
        self.som.store(ligado, Ordering::Relaxed);
        for receptor in self.pc.receivers() {
            if let Some(MediaStreamTrack::Audio(audio)) = receptor.track() {
                audio.set_enabled(ligado);
            }
        }
    }

    /// O `media-source` de áudio (o `audioLevel` e o `totalAudioEnergy`) e o `outbound-rtp` de
    /// áudio (os pacotes e os bytes) das estatísticas da publicação. Só números.
    fn audio_enviado(&self) -> Futuro<'_, Option<AudioEnviado>> {
        Box::pin(async move {
            if !matches!(self.tipo, TipoDeConexao::Publicacao { .. }) {
                return None;
            }
            let estatisticas = match self.pc.get_stats().await {
                Ok(estatisticas) => estatisticas,
                Err(erro) => {
                    tracing::debug!("{}: as estatísticas não vieram ({:?})", self.rotulo, erro.error_type);
                    return None;
                }
            };
            let mut audio = AudioEnviado::default();
            let mut achou = false;
            for item in estatisticas {
                match item {
                    RtcStats::MediaSource(fonte) if fonte.source.kind == "audio" => {
                        audio.com_fonte = true;
                        audio.nivel = fonte.audio.audio_level;
                        audio.energia_total = fonte.audio.total_audio_energy;
                        achou = true;
                    }
                    RtcStats::OutboundRtp(saida) if saida.stream.kind == "audio" => {
                        audio.pacotes = saida.sent.packets_sent;
                        audio.bytes = saida.sent.bytes_sent;
                        achou = true;
                    }
                    _ => {}
                }
            }
            achou.then_some(audio)
        })
    }

    fn fechar(&self) {
        self.pc.on_connection_state_change(None);
        self.pc.on_track(None);
        self.pc.on_ice_candidate(None);
        self.pc.on_ice_gathering_state_change(None);
        self.pc.on_ice_candidate_error(None);
        self.pc.close();
    }
}

#[cfg(test)]
mod testes {
    use conversa_modelo::Segredo;
    use conversa_modelo::chamada::{ServidorIce, ServidoresIce};

    use super::*;

    #[test]
    fn a_configuracao_leva_o_turn_o_relay_e_o_gather_once() {
        let ice = ServidoresIce {
            servidores: vec![
                ServidorIce {
                    urls: vec!["turn:h:3478?transport=udp".into()],
                    usuario: Some("1791:7".into()),
                    credencial: Some(Segredo::new("c")),
                },
                ServidorIce {
                    urls: Vec::new(),
                    usuario: None,
                    credencial: None,
                },
            ],
            somente_relay: true,
        };
        let config = configuracao(&ice);
        assert_eq!(config.ice_servers.len(), 1);
        assert_eq!(config.ice_servers[0].username, "1791:7");
        assert_eq!(config.ice_servers[0].password, "c");
        assert_eq!(config.ice_transport_type, IceTransportsType::Relay);
        assert_eq!(config.continual_gathering_policy, ContinualGatheringPolicy::GatherOnce);
    }

    /// A fábrica de verdade sobe, com o ADM, sem abrir o microfone, e os codecs de envio têm o H264
    /// e o VP9 (o que o MediaMTX grava), que a ordenação põe na frente.
    #[test]
    fn a_fabrica_sobe_e_tem_os_codecs_gravaveis() {
        let fabrica = fabrica();
        assert!(std::ptr::eq(fabrica, super::fabrica()), "uma fábrica só");
        let codecs = ordenar_gravaveis(fabrica.get_rtp_sender_capabilities(MediaType::Video).codecs, |c| {
            c.mime_type.as_str()
        });
        let mimes: Vec<String> = codecs.iter().map(|c| c.mime_type.to_ascii_lowercase()).collect();
        assert_eq!(mimes.first().map(String::as_str), Some("video/h264"), "{mimes:?}");
        assert!(mimes.iter().any(|m| m == "video/vp9"), "{mimes:?}");
        let audio: Vec<String> = fabrica
            .get_rtp_sender_capabilities(MediaType::Audio)
            .codecs
            .iter()
            .map(|c| c.mime_type.to_ascii_lowercase())
            .collect();
        assert!(audio.iter().any(|m| m == "audio/opus"), "{audio:?}");
    }

    /// A conexão âncora nasce com a fábrica (registro `2026-11-28-61`).
    #[test]
    fn a_ancora_nasce_com_a_fabrica() {
        let _ = fabrica();
        assert!(ANCORA.get().is_some_and(Option::is_some), "sem a âncora");
    }

    /// O ADM sobrevive à última conexão de uma chamada (registro `2026-11-28-61`): duas chamadas
    /// seguidas, cada uma com o microfone aberto, a publicação com a oferta, o fechar, o `drop` da
    /// conexão e o `fechar_local`; a segunda ainda abre o microfone e vê os mesmos dispositivos. Sem a
    /// âncora, o `recording_devices()` e o `playout_devices()` davam -1 depois da primeira, e o
    /// microfone não abria. **Abre o microfone de verdade** (sem rede), por isso fica de fora da
    /// bateria: `cargo test -p conversa-webrtc --features nativa --lib -- --ignored o_adm`.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    #[ignore = "abre o microfone de verdade"]
    async fn o_adm_sobrevive_a_ultima_conexao_da_chamada() {
        let motor = MotorLiveKit::new();
        let fabrica = fabrica();
        let config = ConfigDaMidia::default();
        let antes = (fabrica.recording_devices(), fabrica.playout_devices());
        assert!(antes.0 > 0, "sem microfone nesta máquina: {antes:?}");
        for vez in 1..=2 {
            assert!(motor.abrir_microfone(&config), "o microfone não abriu na chamada {vez}");
            let conexao = motor
                .conexao(PedidoDeConexao {
                    ice: ServidoresIce {
                        servidores: Vec::new(),
                        somente_relay: false,
                    },
                    tipo: TipoDeConexao::Publicacao { estereo: false },
                    avisos: AvisosDaConexao {
                        ao_mudar: Arc::new(|_| {}),
                        ao_video: Arc::new(|| {}),
                    },
                    rotulo: format!("publicação {vez}"),
                })
                .expect("conexão");
            let _ = conexao.oferta().await;
            conexao.fechar();
            drop(conexao);
            motor.fechar_local();
            tokio::time::sleep(std::time::Duration::from_millis(200)).await;
            assert_eq!(
                (fabrica.recording_devices(), fabrica.playout_devices()),
                antes,
                "o ADM morreu com a conexão da chamada {vez}"
            );
        }
    }

    /// Uma assinatura de verdade monta a oferta sem rede (sem TURN, só os candidatos `host`), com o
    /// Opus estéreo e os candidatos no SDP. Não fala com servidor nenhum.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_oferta_da_assinatura_sai_com_os_candidatos_e_o_opus_estereo() {
        let motor = MotorLiveKit::new();
        let avisos = AvisosDaConexao {
            ao_mudar: Arc::new(|_| {}),
            ao_video: Arc::new(|| {}),
        };
        let conexao = motor
            .conexao(PedidoDeConexao {
                ice: ServidoresIce {
                    servidores: Vec::new(),
                    somente_relay: false,
                },
                tipo: TipoDeConexao::Assinatura { video: true },
                avisos,
                rotulo: "assinatura de teste".into(),
            })
            .expect("conexão");

        let oferta = conexao.oferta().await;
        conexao.fechar();

        // Sem placa de rede nenhuma (uma máquina de CI isolada), não há candidato: a falha diz isso.
        let oferta = match oferta {
            Ok(oferta) => oferta,
            Err(falha) => {
                assert!(falha.0.contains("nenhum candidato"), "{falha}");
                return;
            }
        };
        assert!(oferta.contains("m=audio"), "sem a seção do áudio");
        assert!(oferta.contains("m=video"), "sem a seção do vídeo");
        assert!(oferta.contains("a=recvonly"));
        assert!(oferta.contains("stereo=1;sprop-stereo=1"));
        assert!(oferta.contains("a=candidate:") && oferta.contains("a=end-of-candidates"));
    }
}
