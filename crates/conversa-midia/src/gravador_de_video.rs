//! O vídeo da câmera (TODO 4.24, ANX-20; W `CameraModal.vue`, o `MediaRecorder`): os quadros que a
//! câmera já mostra (os do `CameraView`) e o som do microfone viram um MP4 H.264 + AAC pelo
//! `IMFSinkWriter` do Media Foundation do Windows, sem crate novo (o contorno da IR-57).
//!
//! - **Os quadros** chegam da tela ([`GravadorDeVideo::quadro`], a cada volta do relógio da
//!   câmera) e vão por um canal curto até a thread do codificador: o que não cabe (o codificador
//!   atrasado) fica de fora, e nada se acumula na memória. O instante de cada um é o da chegada.
//! - **O som** é o do microfone ([`Captura`], o mesmo da gravação de voz), aberto só enquanto o
//!   vídeo grava. Ele vai para o arquivo no fim, de uma vez (o `aylis-media` só entrega o som
//!   gravado em WAV, no `stop_recording`), em AAC de 48 kHz, mono. Sem microfone, o vídeo vai
//!   sem som, como no web.
//! - **O formato:** o web grava WebM (VP9 e Opus) pelo navegador; o servidor aceita o `mp4` como
//!   vídeo (doc 01, a extensão do anexo), e o MP4 H.264 toca no web, no Kotlin e aqui.
//! - O vídeo é conteúdo de mensagem: o registro leva só o tipo do erro.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, SyncSender, TrySendError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::gravador::{Captura, SomPcm, ler_wav};

/// A extensão dos vídeos da câmera (o `video-<ms>.mp4` do web, quando ele grava MP4).
pub const EXTENSAO_DO_VIDEO: &str = "mp4";
/// O tipo dos vídeos da câmera no `PUT /anexo`.
pub const MIME_DO_VIDEO: &str = "video/mp4";
/// Quantos quadros esperam o codificador; o resto fica de fora.
const QUADROS_NA_FILA: usize = 4;
/// A taxa do som no arquivo (o AAC do Media Foundation aceita 44,1 e 48 kHz).
const TAXA_DO_SOM: u32 = 48_000;

/// A ordem das cores dos pixels de um quadro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrdemDasCores {
    Bgra,
    Rgba,
}

/// Um quadro da câmera: os pixels sem espaço no fim das linhas (`largura * altura * 4`). Os pixels
/// vêm emprestados de quem os tem (a imagem do `CameraView`), sem cópia na tela.
pub struct QuadroDaCamera {
    pub largura: u32,
    pub altura: u32,
    pub ordem: OrdemDasCores,
    pub pixels: Box<dyn AsRef<[u8]> + Send>,
}

enum Pedido {
    Quadro(QuadroDaCamera, Duration),
    /// O fim: o som (se houve microfone), e o arquivo fecha.
    Fim(Option<SomPcm>),
}

/// O MP4 sendo gravado. Solto sem [`GravadorDeVideo::terminar`], o vídeo é jogado fora (o
/// microfone fecha e o arquivo sai do disco).
pub struct GravadorDeVideo {
    pedidos: Option<SyncSender<Pedido>>,
    codificador: Option<JoinHandle<Result<f64, String>>>,
    som: Option<Box<dyn Captura>>,
    inicio: Instant,
    destino: PathBuf,
}

impl GravadorDeVideo {
    /// Começa a gravar em `destino` (`.mp4`), com o som do microfone `som` (aberto por quem chama;
    /// `None`: sem som). O codificador começa no primeiro quadro, com o tamanho dele.
    pub fn iniciar(destino: &Path, som: Option<Box<dyn Captura>>) -> Result<Self, String> {
        let (pedidos, fila) = mpsc::sync_channel(QUADROS_NA_FILA);
        let arquivo = destino.to_path_buf();
        let com_som = som.is_some();
        let codificador = std::thread::Builder::new()
            .name("conversa-video-da-camera".into())
            .spawn(move || codificar(&arquivo, &fila, com_som))
            .map_err(|erro| format!("a thread do vídeo não começou: {:?}", erro.kind()))?;
        Ok(Self {
            pedidos: Some(pedidos),
            codificador: Some(codificador),
            som,
            inicio: Instant::now(),
            destino: destino.to_path_buf(),
        })
    }

    /// O quadro de agora (na tela, a cada volta do relógio da câmera).
    pub fn quadro(&mut self, quadro: QuadroDaCamera) {
        let instante = self.inicio.elapsed();
        self.quadro_em(quadro, instante);
    }

    /// O quadro no `instante` da gravação (o [`GravadorDeVideo::quadro`] usa o do relógio). Com
    /// o codificador atrasado, o quadro fica de fora.
    pub fn quadro_em(&mut self, quadro: QuadroDaCamera, instante: Duration) {
        let Some(pedidos) = self.pedidos.as_ref() else {
            return;
        };
        match pedidos.try_send(Pedido::Quadro(quadro, instante)) {
            Ok(()) | Err(TrySendError::Full(_)) => {}
            Err(TrySendError::Disconnected(_)) => self.pedidos = None,
        }
    }

    /// O nível do microfone agora (0 sem microfone).
    pub fn nivel(&self) -> f32 {
        self.som.as_ref().map_or(0.0, |som| som.nivel())
    }

    /// Para: o microfone fecha, o som vai para o arquivo e o arquivo fecha. Devolve a duração em
    /// segundos. Espera o codificador: fora da thread da tela.
    pub fn terminar(mut self) -> Result<f64, String> {
        let som = self.som.take().and_then(|captura| {
            let wav = self.destino.with_extension("som.wav");
            let lido = captura.terminar(&wav).and_then(|_| ler_wav(&wav));
            let _ = std::fs::remove_file(&wav);
            match lido {
                Ok(som) => Some(som),
                Err(erro) => {
                    // O vídeo vai sem som, como o web sem microfone.
                    tracing::warn!(%erro, "o som do vídeo da câmera não foi lido");
                    None
                }
            }
        });
        let pedidos = self.pedidos.take().ok_or("o codificador do vídeo parou")?;
        // O fim espera a fila andar (o `send`, não o `try_send`).
        let enviado = pedidos.send(Pedido::Fim(som)).is_ok();
        drop(pedidos);
        let codificador = self.codificador.take().ok_or("o codificador do vídeo parou")?;
        let resultado = codificador
            .join()
            .map_err(|_| "o codificador do vídeo parou".to_owned())
            .and_then(|r| r);
        if !enviado || resultado.is_err() {
            apagar(&self.destino);
        }
        resultado
    }
}

impl Drop for GravadorDeVideo {
    /// Jogado fora: o microfone fecha (com a captura), o codificador para sem fechar o arquivo, e
    /// o arquivo sai do disco.
    fn drop(&mut self) {
        self.som = None;
        self.pedidos = None;
        if let Some(codificador) = self.codificador.take() {
            let destino = self.destino.clone();
            // Não espera na tela: quem apaga é uma thread curta, depois do codificador.
            let _ = std::thread::Builder::new()
                .name("conversa-video-descartado".into())
                .spawn(move || {
                    let _ = codificador.join();
                    apagar(&destino);
                });
        }
    }
}

fn apagar(arquivo: &Path) {
    if let Err(erro) = std::fs::remove_file(arquivo)
        && erro.kind() != std::io::ErrorKind::NotFound
    {
        tracing::info!(erro = ?erro.kind(), "o vídeo da câmera jogado fora ficou no disco");
    }
}

/// O som do microfone em mono, na taxa do arquivo (a média dos canais e a interpolação linear).
pub fn som_para_o_video(som: &SomPcm) -> Vec<i16> {
    let mono = som.em_mono();
    if som.taxa == TAXA_DO_SOM || som.taxa == 0 || mono.is_empty() {
        return mono;
    }
    let passo = f64::from(som.taxa) / f64::from(TAXA_DO_SOM);
    let quantas = (mono.len() as f64 / passo).floor() as usize;
    (0..quantas)
        .map(|i| {
            let posicao = i as f64 * passo;
            let antes = posicao.floor() as usize;
            let fracao = posicao - antes as f64;
            let a = f64::from(mono[antes.min(mono.len() - 1)]);
            let b = f64::from(mono[(antes + 1).min(mono.len() - 1)]);
            (a + (b - a) * fracao)
                .round()
                .clamp(f64::from(i16::MIN), f64::from(i16::MAX)) as i16
        })
        .collect()
}

/// O tamanho no arquivo: o H.264 pede largura e altura pares (a última coluna ou linha ímpar sai).
pub fn tamanho_par(largura: u32, altura: u32) -> Option<(u32, u32)> {
    let (l, a) = (largura & !1, altura & !1);
    (l >= 2 && a >= 2).then_some((l, a))
}

/// Os pixels do quadro em BGRA no tamanho `(largura, altura)` (par, até o do quadro), linhas de
/// cima para baixo.
fn pixels_bgra(quadro: &QuadroDaCamera, (largura, altura): (u32, u32), destino: &mut [u8]) -> bool {
    let origem: &[u8] = AsRef::<[u8]>::as_ref(&*quadro.pixels);
    let passo = quadro.largura as usize * 4;
    let linha = largura as usize * 4;
    if origem.len() < passo * quadro.altura as usize || destino.len() < linha * altura as usize {
        return false;
    }
    for y in 0..altura as usize {
        let de = &origem[y * passo..y * passo + linha];
        let para = &mut destino[y * linha..(y + 1) * linha];
        para.copy_from_slice(de);
        if quadro.ordem == OrdemDasCores::Rgba {
            for pixel in para.as_chunks_mut::<4>().0 {
                pixel.swap(0, 2);
            }
        }
    }
    true
}

/// A thread do codificador: espera o primeiro quadro, abre o arquivo no tamanho dele, escreve os
/// quadros até o fim, o som e fecha. Sem o fim (o gravador jogado fora), o arquivo não fecha.
fn codificar(destino: &Path, fila: &Receiver<Pedido>, com_som: bool) -> Result<f64, String> {
    let mut escritor: Option<mf::Escritor> = None;
    let mut primeiro: Option<Duration> = None;
    let mut ultimo = Duration::ZERO;
    let mut escritos = 0_usize;
    loop {
        let Ok(pedido) = fila.recv() else {
            return Err("o vídeo foi jogado fora".into());
        };
        match pedido {
            Pedido::Quadro(quadro, instante) => {
                let escritor = match escritor.as_mut() {
                    Some(escritor) => escritor,
                    None => {
                        let Some(tamanho) = tamanho_par(quadro.largura, quadro.altura) else {
                            continue;
                        };
                        escritor.insert(mf::Escritor::abrir(destino, tamanho, com_som)?)
                    }
                };
                // Trocar de câmera gravando não existe (o botão some): outro tamanho fica de fora.
                if tamanho_par(quadro.largura, quadro.altura) != Some(escritor.tamanho) {
                    continue;
                }
                let zero = *primeiro.get_or_insert(instante);
                let tempo = instante.saturating_sub(zero);
                // O tempo só anda para a frente.
                if escritos > 0 && tempo <= ultimo {
                    continue;
                }
                escritor.quadro(&quadro, tempo)?;
                ultimo = tempo;
                escritos += 1;
            }
            Pedido::Fim(som) => {
                let escritor = escritor.ok_or("a câmera não mandou nenhum quadro")?;
                let som = som.map(|som| som_para_o_video(&som));
                return escritor.fechar(som.as_deref(), ultimo);
            }
        }
    }
}

/// O Media Foundation do Windows: o `IMFSinkWriter` com o H.264 e o AAC do sistema.
#[cfg(windows)]
mod mf {
    use std::path::Path;
    use std::time::Duration;

    use windows::Win32::Media::MediaFoundation::*;
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
    use windows::core::HSTRING;

    use super::{QuadroDaCamera, TAXA_DO_SOM, pixels_bgra};

    /// Os quadros por segundo anunciados (o tempo de cada um é o da chegada).
    const QUADROS_POR_SEGUNDO: u32 = 30;
    /// O H.264 do vídeo, em bits por segundo (a câmera de 720p fica nítida).
    const BITS_DO_VIDEO: u32 = 2_500_000;
    /// O AAC do som, em bytes por segundo (128 kbit/s).
    const BYTES_DO_SOM: u32 = 16_000;
    /// As amostras de cada pedaço do som (o quadro do AAC).
    const AMOSTRAS_POR_PEDACO: usize = 1024;
    /// O tempo do Media Foundation: 100 ns.
    const POR_SEGUNDO: i64 = 10_000_000;

    fn erro(contexto: &str, e: &windows::core::Error) -> String {
        format!("{contexto}: 0x{:08X}", e.code().0)
    }

    /// O Media Foundation ligado nesta thread (o `MFStartup`); solto, o `MFShutdown` (ele conta as
    /// chamadas).
    struct MfLigado;

    impl MfLigado {
        fn ligar() -> Result<Self, String> {
            // SAFETY: COM e Media Foundation nesta thread, sem parâmetros de saída; repetir é
            // permitido (a thread que já é STA fica como está).
            unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                MFStartup(MF_VERSION, MFSTARTUP_NOSOCKET).map_err(|e| erro("o Media Foundation não começou", &e))?;
            }
            Ok(Self)
        }
    }

    impl Drop for MfLigado {
        fn drop(&mut self) {
            // SAFETY: o `MFStartup` do `ligar`.
            unsafe {
                let _ = MFShutdown();
            }
        }
    }

    pub(super) struct Escritor {
        escritor: IMFSinkWriter,
        video: u32,
        som: Option<u32>,
        pub(super) tamanho: (u32, u32),
        quadro: Vec<u8>,
        /// Por último: o Media Foundation desliga depois do escritor.
        _mf: MfLigado,
    }

    impl Escritor {
        /// O arquivo em `destino`, com o vídeo no `tamanho` (par) e, `com_som`, o som.
        pub(super) fn abrir(destino: &Path, tamanho: (u32, u32), com_som: bool) -> Result<Self, String> {
            let (largura, altura) = tamanho;
            let tamanho_mf = (u64::from(largura) << 32) | u64::from(altura);
            let taxa = (u64::from(QUADROS_POR_SEGUNDO) << 32) | 1;
            let mf = MfLigado::ligar()?;
            // SAFETY: os objetos do Media Foundation são criados e usados nesta thread (a do
            // codificador, só desta gravação).
            unsafe {
                let escritor = MFCreateSinkWriterFromURL(&HSTRING::from(destino.as_os_str()), None, None)
                    .map_err(|e| erro("o arquivo do vídeo não abriu", &e))?;
                let tipo = |contexto: &str| MFCreateMediaType().map_err(|e| erro(contexto, &e));
                let ok = |contexto: &'static str| move |e: windows::core::Error| erro(contexto, &e);

                let saida = tipo("o tipo do vídeo")?;
                saida
                    .SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)
                    .map_err(ok("o tipo do vídeo"))?;
                saida
                    .SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_H264)
                    .map_err(ok("o tipo do vídeo"))?;
                saida
                    .SetUINT32(&MF_MT_AVG_BITRATE, BITS_DO_VIDEO)
                    .map_err(ok("o tipo do vídeo"))?;
                saida
                    .SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)
                    .map_err(ok("o tipo do vídeo"))?;
                saida
                    .SetUINT64(&MF_MT_FRAME_SIZE, tamanho_mf)
                    .map_err(ok("o tipo do vídeo"))?;
                saida
                    .SetUINT64(&MF_MT_FRAME_RATE, taxa)
                    .map_err(ok("o tipo do vídeo"))?;
                saida
                    .SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, (1 << 32) | 1)
                    .map_err(ok("o tipo do vídeo"))?;
                let video = escritor.AddStream(&saida).map_err(ok("a trilha do vídeo"))?;

                let entrada = tipo("a entrada do vídeo")?;
                entrada
                    .SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)
                    .map_err(ok("a entrada do vídeo"))?;
                entrada
                    .SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)
                    .map_err(ok("a entrada do vídeo"))?;
                entrada
                    .SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)
                    .map_err(ok("a entrada do vídeo"))?;
                entrada
                    .SetUINT64(&MF_MT_FRAME_SIZE, tamanho_mf)
                    .map_err(ok("a entrada do vídeo"))?;
                entrada
                    .SetUINT64(&MF_MT_FRAME_RATE, taxa)
                    .map_err(ok("a entrada do vídeo"))?;
                entrada
                    .SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, (1 << 32) | 1)
                    .map_err(ok("a entrada do vídeo"))?;
                // As linhas de cima para baixo.
                entrada
                    .SetUINT32(&MF_MT_DEFAULT_STRIDE, largura * 4)
                    .map_err(ok("a entrada do vídeo"))?;
                escritor
                    .SetInputMediaType(video, &entrada, None)
                    .map_err(ok("o codificador H.264"))?;

                let som = if com_som {
                    let saida = tipo("o tipo do som")?;
                    saida
                        .SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)
                        .map_err(ok("o tipo do som"))?;
                    saida
                        .SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_AAC)
                        .map_err(ok("o tipo do som"))?;
                    saida
                        .SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)
                        .map_err(ok("o tipo do som"))?;
                    saida
                        .SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, TAXA_DO_SOM)
                        .map_err(ok("o tipo do som"))?;
                    saida
                        .SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, 1)
                        .map_err(ok("o tipo do som"))?;
                    saida
                        .SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, BYTES_DO_SOM)
                        .map_err(ok("o tipo do som"))?;
                    let trilha = escritor.AddStream(&saida).map_err(ok("a trilha do som"))?;
                    let entrada = tipo("a entrada do som")?;
                    entrada
                        .SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)
                        .map_err(ok("a entrada do som"))?;
                    entrada
                        .SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM)
                        .map_err(ok("a entrada do som"))?;
                    entrada
                        .SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)
                        .map_err(ok("a entrada do som"))?;
                    entrada
                        .SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, TAXA_DO_SOM)
                        .map_err(ok("a entrada do som"))?;
                    entrada
                        .SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, 1)
                        .map_err(ok("a entrada do som"))?;
                    entrada
                        .SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, 2)
                        .map_err(ok("a entrada do som"))?;
                    entrada
                        .SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, TAXA_DO_SOM * 2)
                        .map_err(ok("a entrada do som"))?;
                    escritor
                        .SetInputMediaType(trilha, &entrada, None)
                        .map_err(ok("o codificador AAC"))?;
                    Some(trilha)
                } else {
                    None
                };
                escritor.BeginWriting().map_err(ok("o vídeo não começou"))?;
                Ok(Self {
                    escritor,
                    video,
                    som,
                    tamanho,
                    quadro: vec![0; largura as usize * altura as usize * 4],
                    _mf: mf,
                })
            }
        }

        /// Escreve o quadro no `tempo` da gravação.
        pub(super) fn quadro(&mut self, quadro: &QuadroDaCamera, tempo: Duration) -> Result<(), String> {
            if !pixels_bgra(quadro, self.tamanho, &mut self.quadro) {
                return Ok(());
            }
            let instante = i64::try_from(tempo.as_nanos() / 100).unwrap_or(i64::MAX);
            let duracao = POR_SEGUNDO / i64::from(QUADROS_POR_SEGUNDO);
            escrever(&self.escritor, self.video, &self.quadro, instante, duracao).map_err(|e| erro("o quadro", &e))
        }

        /// O som (mono, 48 kHz, desde o começo da gravação) e o fim do arquivo. Devolve a duração
        /// do vídeo em segundos.
        pub(super) fn fechar(self, som: Option<&[i16]>, ultimo: Duration) -> Result<f64, String> {
            if let (Some(trilha), Some(som)) = (self.som, som) {
                let mut bytes = Vec::with_capacity(AMOSTRAS_POR_PEDACO * 2);
                for (i, pedaco) in som.chunks(AMOSTRAS_POR_PEDACO).enumerate() {
                    bytes.clear();
                    for amostra in pedaco {
                        bytes.extend_from_slice(&amostra.to_le_bytes());
                    }
                    let inicio = (i * AMOSTRAS_POR_PEDACO) as i64 * POR_SEGUNDO / i64::from(TAXA_DO_SOM);
                    let duracao = pedaco.len() as i64 * POR_SEGUNDO / i64::from(TAXA_DO_SOM);
                    escrever(&self.escritor, trilha, &bytes, inicio, duracao).map_err(|e| erro("o som", &e))?;
                }
            }
            // SAFETY: o escritor é desta thread; o `Finalize` fecha o arquivo.
            unsafe { self.escritor.Finalize() }.map_err(|e| erro("o vídeo não fechou", &e))?;
            Ok(ultimo.as_secs_f64() + 1.0 / f64::from(QUADROS_POR_SEGUNDO))
        }
    }

    /// Uma amostra com os `bytes` no `instante` (em 100 ns) na trilha.
    fn escrever(
        escritor: &IMFSinkWriter,
        trilha: u32,
        bytes: &[u8],
        instante: i64,
        duracao: i64,
    ) -> windows::core::Result<()> {
        let tamanho = u32::try_from(bytes.len()).unwrap_or(u32::MAX);
        // SAFETY: o buffer é criado aqui com `tamanho` bytes e travado durante a cópia.
        unsafe {
            let buffer = MFCreateMemoryBuffer(tamanho)?;
            let mut ponteiro: *mut u8 = std::ptr::null_mut();
            buffer.Lock(&mut ponteiro, None, None)?;
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), ponteiro, tamanho as usize);
            buffer.Unlock()?;
            buffer.SetCurrentLength(tamanho)?;
            let amostra = MFCreateSample()?;
            amostra.AddBuffer(&buffer)?;
            amostra.SetSampleTime(instante)?;
            amostra.SetSampleDuration(duracao)?;
            escritor.WriteSample(trilha, &amostra)
        }
    }

    /// O que um MP4 tem: o tamanho do vídeo, a duração e se tem som (o teste confere o arquivo).
    #[derive(Debug, Clone, PartialEq)]
    pub struct InfoDoMp4 {
        pub largura: u32,
        pub altura: u32,
        pub duracao: f64,
        pub tem_som: bool,
    }

    /// Lê o `arquivo` pelo Media Foundation (sem decodificar).
    pub fn ler_mp4(arquivo: &Path) -> Result<InfoDoMp4, String> {
        let _mf = MfLigado::ligar()?;
        // SAFETY: o leitor é criado e usado nesta thread.
        unsafe {
            let lido = (|| -> windows::core::Result<InfoDoMp4> {
                let leitor = MFCreateSourceReaderFromURL(&HSTRING::from(arquivo.as_os_str()), None)?;
                let duracao = leitor
                    .GetPresentationAttribute(MF_SOURCE_READER_MEDIASOURCE.0 as u32, &MF_PD_DURATION)
                    .ok()
                    .and_then(|valor| u64::try_from(&valor).ok())
                    .map_or(0.0, |d| d as f64 / POR_SEGUNDO as f64);
                let video = leitor.GetNativeMediaType(MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32, 0)?;
                let tamanho = video.GetUINT64(&MF_MT_FRAME_SIZE)?;
                let tem_som = leitor
                    .GetNativeMediaType(MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32, 0)
                    .is_ok();
                Ok(InfoDoMp4 {
                    largura: (tamanho >> 32) as u32,
                    altura: (tamanho & 0xFFFF_FFFF) as u32,
                    duracao,
                    tem_som,
                })
            })();
            lido.map_err(|e| erro("o vídeo não abriu", &e))
        }
    }
}

/// Fora do Windows, o vídeo da câmera ainda não grava (o GStreamer e o AVFoundation, depois).
#[cfg(not(windows))]
mod mf {
    use std::path::Path;
    use std::time::Duration;

    use super::QuadroDaCamera;

    pub(super) struct Escritor {
        pub(super) tamanho: (u32, u32),
    }

    impl Escritor {
        pub(super) fn abrir(_destino: &Path, _tamanho: (u32, u32), _com_som: bool) -> Result<Self, String> {
            Err("o vídeo da câmera só grava no Windows".into())
        }

        pub(super) fn quadro(&mut self, _quadro: &QuadroDaCamera, _tempo: Duration) -> Result<(), String> {
            Ok(())
        }

        pub(super) fn fechar(self, _som: Option<&[i16]>, _ultimo: Duration) -> Result<f64, String> {
            Err("o vídeo da câmera só grava no Windows".into())
        }
    }
}

#[cfg(windows)]
pub use mf::{InfoDoMp4, ler_mp4};

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_tamanho_fica_par_e_o_minimo_e_dois() {
        assert_eq!(tamanho_par(1280, 720), Some((1280, 720)));
        assert_eq!(tamanho_par(641, 481), Some((640, 480)));
        assert_eq!(tamanho_par(1, 480), None);
        assert_eq!(tamanho_par(0, 0), None);
    }

    #[test]
    fn os_pixels_rgba_viram_bgra_e_a_coluna_impar_sai() {
        // 3×2: a terceira coluna sai.
        let pixels: Vec<u8> = (0..3 * 2 * 4).map(|i| i as u8).collect();
        let quadro = QuadroDaCamera {
            largura: 3,
            altura: 2,
            ordem: OrdemDasCores::Rgba,
            pixels: Box::new(pixels),
        };
        let mut destino = vec![0; 2 * 2 * 4];
        assert!(pixels_bgra(&quadro, (2, 2), &mut destino));
        assert_eq!(&destino[0..4], &[2, 1, 0, 3]);
        assert_eq!(&destino[8..12], &[14, 13, 12, 15], "a segunda linha começa no pixel 3");
    }

    #[test]
    fn o_som_vira_mono_de_48_khz() {
        let som = SomPcm {
            taxa: 8000,
            canais: 2,
            amostras: [100_i16, 300].repeat(8000),
        };
        let convertido = som_para_o_video(&som);
        assert_eq!(convertido.len(), 48_000);
        assert!(convertido.iter().all(|&a| a == 200));
        let ja = SomPcm {
            taxa: 48_000,
            canais: 1,
            amostras: vec![7; 480],
        };
        assert_eq!(som_para_o_video(&ja), vec![7; 480]);
    }
}
