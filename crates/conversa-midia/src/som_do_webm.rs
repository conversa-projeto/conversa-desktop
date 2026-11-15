//! O som do WebM da câmera do web (TODO 4.11; o contorno da IR-07 e da IR-58): o vídeo VP9 vem
//! do decodificador do sistema (o Media Foundation, com as extensões de vídeo do Windows), mas o
//! `VideoPlayer` do Aylis só toca o som que o próprio decodificador de vídeo entrega, e o Opus do
//! WebM pode não estar no Windows. A [`SomDoWebm`] embrulha a fábrica do sistema: o vídeo passa
//! direto, e o som vem da [`crate::FonteOpus`] da 4.8 (o arquivo lido inteiro, como os áudios das
//! mensagens), com o do sistema de reserva.
//!
//! O app a registra uma vez, no começo ([`registrar_o_som_do_webm`], no `main`); os testes do app
//! não, e usam o [`crate::VideoFalso`].

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use aylis_media::{AudioOpener, Frame, MediaSource, VideoDecoder, VideoDecoderFactory, VideoInfo, register_decoder};

use crate::fonte_opus::abrir_fonte;

/// As extensões em que o vídeo do web vem com o Opus.
const DO_WEBM: [&str; 2] = ["webm", "mkv"];

/// A fábrica que embrulha outra (a do sistema) e põe o som do Opus no WebM (ver o módulo).
#[derive(Clone)]
pub struct SomDoWebm {
    interna: Arc<dyn VideoDecoderFactory>,
}

impl SomDoWebm {
    /// Sobre a fábrica `interna` (os testes do crate usam a falsa).
    pub fn sobre(interna: Arc<dyn VideoDecoderFactory>) -> Self {
        Self { interna }
    }
}

/// Registra a [`SomDoWebm`] sobre o Media Foundation (uma vez por processo; fora do Windows, nada).
pub fn registrar_o_som_do_webm() {
    static REGISTRADO: OnceLock<()> = OnceLock::new();
    REGISTRADO.get_or_init(|| {
        #[cfg(windows)]
        register_decoder(SomDoWebm::sobre(Arc::new(aylis_media::mf::MediaFoundation)));
    });
}

impl VideoDecoderFactory for SomDoWebm {
    fn name(&self) -> &str {
        "SomDoWebm"
    }

    fn accepts(&self, extension: &str) -> bool {
        DO_WEBM.contains(&extension.to_ascii_lowercase().as_str()) && self.interna.accepts(extension)
    }

    fn open(&self, source: &MediaSource) -> Result<Box<dyn VideoDecoder>, String> {
        let video = self.interna.open(source)?;
        let arquivo = match source {
            MediaSource::File(caminho) => Some(caminho.clone()),
            MediaSource::Bytes { .. } => None,
        };
        Ok(Box::new(ComSomDoOpus {
            video,
            arquivo,
            extensao: source.extension(),
        }))
    }
}

/// O decodificador do vídeo, com o som pela [`crate::FonteOpus`].
struct ComSomDoOpus {
    video: Box<dyn VideoDecoder>,
    arquivo: Option<PathBuf>,
    extensao: String,
}

impl VideoDecoder for ComSomDoOpus {
    fn info(&self) -> VideoInfo {
        self.video.info()
    }

    fn seek(&mut self, seconds: f64) {
        self.video.seek(seconds);
    }

    fn next_frame(&mut self) -> Option<Frame> {
        self.video.next_frame()
    }

    fn set_output_size(&mut self, width: u32, height: u32) {
        self.video.set_output_size(width, height);
    }

    // O `full_frame` e o `set_gpu_device` ficam nos padrões (sem o quadro inteiro e sem a placa
    // de vídeo: os pixels pela CPU): o `aylis-media` não exporta os tipos deles (IR-58).

    fn seek_keyframe(&mut self, seconds: f64) {
        self.video.seek_keyframe(seconds);
    }

    fn skip_until(&mut self, seconds: f64) {
        self.video.skip_until(seconds);
    }

    fn max_queued(&self) -> Option<usize> {
        self.video.max_queued()
    }

    fn error(&self) -> Option<String> {
        self.video.error()
    }

    /// O som: a [`crate::FonteOpus`] (o arquivo inteiro na memória, como os áudios das mensagens)
    /// e, se ela não abrir, o do decodificador do vídeo.
    fn audio(&mut self) -> Option<AudioOpener> {
        let do_video = self.video.audio();
        let Some(arquivo) = self.arquivo.clone() else {
            return do_video;
        };
        let extensao = self.extensao.clone();
        Some(Box::new(move || {
            let pelo_opus = std::fs::read(&arquivo)
                .map_err(|erro| erro.to_string())
                .and_then(|bytes| abrir_fonte(bytes, &extensao));
            match (pelo_opus, do_video) {
                (Ok(fonte), _) => Ok(fonte),
                (Err(_), Some(do_video)) => do_video(),
                (Err(erro), None) => Err(erro),
            }
        }))
    }
}
