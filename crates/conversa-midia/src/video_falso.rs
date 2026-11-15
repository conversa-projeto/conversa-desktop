//! O decodificador de vídeo falso dos testes (TODO 4.11): nada do sistema (nem o Media Foundation)
//! e **sem som** (o vídeo não tem trilha de áudio). O "vídeo" é um arquivo de texto que diz o que
//! ele é:
//!
//! - `video-falso 1280x720 12.5`: um vídeo de 1280 × 720 com 12,5 s, de quadros lisos (10 por
//!   segundo, a metade de cima azul e a de baixo verde-escura), que acaba no fim;
//! - `video-falso sem-codec`: o vídeo que abre e não decodifica (como o WebM sem o VP9 no Windows);
//! - qualquer outra coisa: o que não é vídeo (abre, sem quadro nenhum).
//!
//! Ele aceita todo arquivo: registrado ([`registrar_o_video_falso`]), ele vem antes da fábrica do
//! sistema e o Media Foundation nunca é chamado nos testes. A [`VideoFalso::abertos`] diz quais
//! arquivos foram abertos (o primeiro quadro e o `VideoPlayer`).

use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use aylis_media::{Frame, MediaSource, VideoDecoder, VideoDecoderFactory, VideoInfo, register_decoder};

/// O começo do texto de um vídeo falso.
pub const CABECA_DO_VIDEO_FALSO: &str = "video-falso";
/// Quantos quadros por segundo o vídeo falso tem.
const QUADROS_POR_SEGUNDO: f64 = 10.0;

/// O texto de um vídeo falso de `largura` × `altura` com `duracao` segundos (o conteúdo do arquivo
/// do teste).
pub fn video_falso(largura: u32, altura: u32, duracao: f64) -> String {
    format!("{CABECA_DO_VIDEO_FALSO} {largura}x{altura} {duracao}")
}

/// O texto do vídeo falso que abre e não decodifica (o codec que falta).
pub fn video_falso_sem_codec() -> String {
    format!("{CABECA_DO_VIDEO_FALSO} sem-codec")
}

/// A fábrica falsa (clonar é barato: os mesmos abertos).
#[derive(Clone, Default)]
pub struct VideoFalso {
    abertos: Arc<Mutex<Vec<PathBuf>>>,
}

impl VideoFalso {
    /// Os arquivos abertos até agora, na ordem.
    pub fn abertos(&self) -> Vec<PathBuf> {
        self.abertos.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

/// Registra a [`VideoFalso`] no `aylis-media` (uma vez por processo: o registro é global) e a
/// devolve. Daí em diante, o `VideoPlayer` e o [`crate::ReprodutorVideo::do_sistema`] abrem tudo
/// por ela.
pub fn registrar_o_video_falso() -> VideoFalso {
    static REGISTRADO: OnceLock<VideoFalso> = OnceLock::new();
    REGISTRADO
        .get_or_init(|| {
            let falso = VideoFalso::default();
            register_decoder(falso.clone());
            falso
        })
        .clone()
}

impl VideoDecoderFactory for VideoFalso {
    fn name(&self) -> &str {
        "VideoFalso"
    }

    fn open(&self, source: &MediaSource) -> Result<Box<dyn VideoDecoder>, String> {
        let texto = match source {
            MediaSource::File(caminho) => {
                self.abertos
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .push(caminho.clone());
                std::fs::read_to_string(caminho).unwrap_or_default()
            }
            MediaSource::Bytes { data, .. } => String::from_utf8_lossy(data).into_owned(),
        };
        Ok(Box::new(Decodificador::do_texto(&texto)))
    }
}

/// O que o arquivo diz que é.
enum Tipo {
    Video { largura: u32, altura: u32, duracao: f64 },
    SemCodec,
    NaoEVideo,
}

struct Decodificador {
    tipo: Tipo,
    /// O tamanho em que os quadros saem (o `set_output_size`).
    saida: (u32, u32),
    /// O tempo do próximo quadro.
    tempo: f64,
}

impl Decodificador {
    fn do_texto(texto: &str) -> Self {
        let mut partes = texto.split_whitespace();
        let tipo = match (partes.next(), partes.next(), partes.next()) {
            (Some(CABECA_DO_VIDEO_FALSO), Some("sem-codec"), _) => Tipo::SemCodec,
            (Some(CABECA_DO_VIDEO_FALSO), Some(medidas), duracao) => {
                let medidas = medidas
                    .split_once('x')
                    .and_then(|(l, a)| Some((l.parse().ok()?, a.parse().ok()?)));
                match medidas {
                    Some((largura, altura)) if largura > 0 && altura > 0 => Tipo::Video {
                        largura,
                        altura,
                        duracao: duracao.and_then(|d| d.parse().ok()).unwrap_or(3.0),
                    },
                    _ => Tipo::NaoEVideo,
                }
            }
            _ => Tipo::NaoEVideo,
        };
        let saida = match tipo {
            Tipo::Video { largura, altura, .. } => (largura, altura),
            _ => (0, 0),
        };
        Self {
            tipo,
            saida,
            tempo: 0.0,
        }
    }
}

impl VideoDecoder for Decodificador {
    fn info(&self) -> VideoInfo {
        match self.tipo {
            Tipo::Video {
                largura,
                altura,
                duracao,
            } => VideoInfo {
                width: largura,
                height: altura,
                duration: Some(duracao),
                fps: Some(QUADROS_POR_SEGUNDO),
            },
            _ => VideoInfo::default(),
        }
    }

    fn seek(&mut self, seconds: f64) {
        self.tempo = seconds.max(0.0);
    }

    fn next_frame(&mut self) -> Option<Frame> {
        let Tipo::Video { duracao, .. } = self.tipo else {
            return None;
        };
        if self.tempo >= duracao {
            return None;
        }
        let (largura, altura) = self.saida;
        let mut pixels = Vec::with_capacity(largura as usize * altura as usize * 4);
        for y in 0..altura {
            let cor: [u8; 4] = if y < altura / 2 {
                [37, 99, 235, 255]
            } else {
                [22, 101, 52, 255]
            };
            for _ in 0..largura {
                pixels.extend_from_slice(&cor);
            }
        }
        let quadro = Frame::rgba(largura, altura, pixels, self.tempo);
        self.tempo += 1.0 / QUADROS_POR_SEGUNDO;
        Some(quadro)
    }

    fn set_output_size(&mut self, width: u32, height: u32) {
        if matches!(self.tipo, Tipo::Video { .. }) && width > 0 && height > 0 {
            self.saida = (width, height);
        }
    }

    fn error(&self) -> Option<String> {
        match self.tipo {
            Tipo::Video { .. } => None,
            Tipo::SemCodec => Some("o decodificador do VP9 não está instalado".into()),
            Tipo::NaoEVideo => Some("o arquivo não é um vídeo".into()),
        }
    }
}
