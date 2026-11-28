//! A câmera da chamada pelo Media Foundation do Windows (TODO 6.18): a libwebrtc 0.4.0 da LiveKit
//! não captura a câmera, então os quadros vêm daqui para a [`NativeVideoSource`] do
//! `MotorLiveKit`. Só com a feature `nativa`, no Windows.
//!
//! - **A lista:** o `MFEnumDeviceSources` das câmeras (`VIDCAP`), com o *symbolic link* de cada uma,
//!   o mesmo identificador que o `aylis_media::cameras` dá às Configurações (DSK-30).
//! - **A captura:** numa thread própria (`conversa-camera`), com o COM e o Media Foundation dela: o
//!   `IMFMediaSource` da câmera escolhida ([`camera_para_abrir`]), o `IMFSourceReader` com o formato
//!   mais perto da qualidade ([`escolher_formato`]) e a saída em NV12 (o leitor decodifica o MJPG e
//!   converte as cores, com o `ADVANCED_VIDEO_PROCESSING`) ou, se recusar, em YUY2. Cada quadro vira
//!   I420 ([`nv12_para_i420`], [`yuy2_para_i420`]) e vai ao `capture_frame`.
//! - **Abrir** espera o primeiro quadro (até [`ESPERA_PRIMEIRO_QUADRO`]): a câmera ocupada, negada
//!   pela privacidade do Windows ou parada com a tela travada falha aqui, com o erro do sistema.
//! - **Parar** (a câmera desligada, o fim da chamada) espera a thread sair e desliga a fonte
//!   (`Shutdown`): a luz da câmera apaga.
//! - **Registro:** o tamanho, os quadros e o tipo do formato; nunca o nome nem o identificador da
//!   câmera (são do computador da pessoa).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use conversa_modelo::perifericos::CameraListada;
use libwebrtc::prelude::{I420Buffer, VideoFrame, VideoRotation};
use libwebrtc::video_source::native::NativeVideoSource;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoTaskMemFree, CoUninitialize};
use windows::core::{GUID, PWSTR};

use crate::camera::{
    FormatoDaCamera, PlanosI420, QuadroCru, TipoDePixel, camera_para_abrir, escolher_formato, nv12_para_i420,
    tamanho_par, yuy2_para_i420,
};

/// Quanto abrir a câmera espera o primeiro quadro.
pub const ESPERA_PRIMEIRO_QUADRO: Duration = Duration::from_secs(8);

/// O primeiro fluxo de vídeo do leitor (`MF_SOURCE_READER_FIRST_VIDEO_STREAM`).
const VIDEO: u32 = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;

/// O pedido: a câmera escolhida (`None`: a padrão), o tamanho e os quadros da qualidade.
#[derive(Debug, Clone)]
pub struct PedidoDaCamera {
    pub escolhida: Option<String>,
    pub tamanho: (u32, u32),
    pub quadros: u32,
}

/// A captura rodando. Solta (ou [`parar`](Self::parar)), a thread sai e a câmera desliga.
pub struct CapturaDaCamera {
    parar: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl CapturaDaCamera {
    /// Abre a câmera do `pedido` e manda os quadros para o `destino`. Espera o primeiro quadro; o
    /// erro diz o que o Windows respondeu.
    pub fn abrir(pedido: PedidoDaCamera, destino: NativeVideoSource) -> Result<Self, String> {
        let parar = Arc::new(AtomicBool::new(false));
        let (pronto, comecou) = mpsc::channel::<Result<(), String>>();
        let parar_na_thread = Arc::clone(&parar);
        let thread = std::thread::Builder::new()
            .name("conversa-camera".into())
            .spawn(move || capturar(&pedido, &destino, &parar_na_thread, &pronto))
            .map_err(|erro| format!("a thread da câmera não abriu: {erro}"))?;
        let mut captura = Self {
            parar,
            thread: Some(thread),
        };
        match comecou.recv_timeout(ESPERA_PRIMEIRO_QUADRO) {
            Ok(Ok(())) => Ok(captura),
            Ok(Err(erro)) => {
                captura.parar();
                Err(erro)
            }
            Err(_) => {
                captura.parar();
                Err(format!(
                    "a câmera não mandou nenhum quadro em {} s (a tela travada ou outro app com ela?)",
                    ESPERA_PRIMEIRO_QUADRO.as_secs()
                ))
            }
        }
    }

    /// Para a captura e espera a câmera ser solta (no máximo um quadro). Idempotente.
    pub fn parar(&mut self) {
        self.parar.store(true, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for CapturaDaCamera {
    fn drop(&mut self) {
        self.parar();
    }
}

/// As câmeras ligadas: o nome e o *symbolic link* (a primeira é a padrão).
pub fn cameras() -> Vec<CameraListada> {
    // SAFETY: o COM e o Media Foundation desta thread; a lista do sistema é lida e liberada aqui.
    unsafe {
        let _com = Com::iniciar();
        dispositivos()
            .map(|lista| lista.into_iter().map(|(camera, _)| camera).collect())
            .unwrap_or_default()
    }
}

/// O COM (MTA) e o Media Foundation da thread, desfeitos ao sair.
struct Com {
    com: bool,
    mf: bool,
}

impl Com {
    /// SAFETY: chamar na thread que usa o Media Foundation, e soltar nela.
    unsafe fn iniciar() -> Self {
        // SAFETY: sem parâmetros de saída; repetir é permitido (o `S_FALSE` também conta).
        unsafe {
            let com = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
            let mf = MFStartup(MF_VERSION, MFSTARTUP_NOSOCKET).is_ok();
            Self { com, mf }
        }
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        // SAFETY: desfaz o que o `iniciar` fez, na mesma thread.
        unsafe {
            if self.mf {
                let _ = MFShutdown();
            }
            if self.com {
                CoUninitialize();
            }
        }
    }
}

/// O `MF_E_HW_MFT_FAILED_START_STREAMING`: o Frame Server do Windows abriu a câmera e não
/// conseguiu começar o fluxo (visto no ensaio de 2026-11-28 com a sessão travada e em conexão
/// remota).
const MF_E_HW_MFT_FAILED_START_STREAMING: i32 = 0xC00D_3704_u32 as i32;

fn erro(o_que: &str, e: &windows::core::Error) -> String {
    let dica = if e.code().0 == MF_E_HW_MFT_FAILED_START_STREAMING {
        "; outro app com a câmera, ou a sessão do Windows travada ou remota"
    } else {
        ""
    };
    format!("{o_que}: {} (0x{:08X}{dica})", e.message().trim_end(), e.code().0)
}

/// As câmeras com o `IMFActivate` de cada uma.
///
/// SAFETY: com o COM e o Media Foundation iniciados nesta thread.
unsafe fn dispositivos() -> Result<Vec<(CameraListada, IMFActivate)>, String> {
    // SAFETY: os atributos e a lista são do sistema; cada item é tirado da lista e a lista liberada.
    unsafe {
        let mut atributos = None;
        MFCreateAttributes(&mut atributos, 1).map_err(|e| erro("os atributos da lista", &e))?;
        let atributos = atributos.ok_or("os atributos da lista")?;
        atributos
            .SetGUID(
                &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE,
                &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID,
            )
            .map_err(|e| erro("os atributos da lista", &e))?;
        let mut lista: *mut Option<IMFActivate> = std::ptr::null_mut();
        let mut quantas = 0u32;
        MFEnumDeviceSources(&atributos, &mut lista, &mut quantas).map_err(|e| erro("a lista das câmeras", &e))?;
        let mut saida = Vec::new();
        if lista.is_null() {
            return Ok(saida);
        }
        for i in 0..quantas as usize {
            let Some(dispositivo) = (*lista.add(i)).take() else {
                continue;
            };
            let texto = |chave: &GUID| {
                let mut ptr = PWSTR::null();
                let mut tamanho = 0u32;
                dispositivo
                    .GetAllocatedString(chave, &mut ptr, &mut tamanho)
                    .ok()
                    .map(|_| {
                        let s = ptr.to_string().unwrap_or_default();
                        CoTaskMemFree(Some(ptr.0 as *const _));
                        s
                    })
            };
            if let Some(id) = texto(&MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_SYMBOLIC_LINK) {
                let nome = texto(&MF_DEVSOURCE_ATTRIBUTE_FRIENDLY_NAME).unwrap_or_default();
                saida.push((CameraListada { id, nome }, dispositivo));
            }
        }
        CoTaskMemFree(Some(lista as *const _));
        Ok(saida)
    }
}

fn tipo_de(subtipo: &GUID) -> TipoDePixel {
    if *subtipo == MFVideoFormat_NV12 {
        TipoDePixel::Nv12
    } else if *subtipo == MFVideoFormat_YUY2 {
        TipoDePixel::Yuy2
    } else {
        TipoDePixel::Outro
    }
}

/// O tamanho de um tipo de mídia (`MF_MT_FRAME_SIZE`: a largura nos 32 bits de cima).
fn tamanho_de(tipo: &IMFMediaType) -> Option<(u32, u32)> {
    // SAFETY: tipo de mídia válido, só lido.
    let valor = unsafe { tipo.GetUINT64(&MF_MT_FRAME_SIZE) }.ok()?;
    Some(((valor >> 32) as u32, valor as u32))
}

/// Os quadros por segundo de um tipo (`MF_MT_FRAME_RATE`: o numerador em cima).
fn quadros_de(tipo: &IMFMediaType) -> f64 {
    // SAFETY: tipo de mídia válido, só lido.
    unsafe { tipo.GetUINT64(&MF_MT_FRAME_RATE) }
        .map(|r| f64::from((r >> 32) as u32) / f64::from((r as u32).max(1)))
        .unwrap_or(0.0)
}

/// O formato de saída: NV12 ou, se o leitor recusar, YUY2. Devolve o tipo e o tamanho.
///
/// SAFETY: leitor válido desta thread.
unsafe fn escolher_saida(
    leitor: &IMFSourceReader,
    tamanho: Option<(u32, u32)>,
) -> Result<(TipoDePixel, (u32, u32)), String> {
    // SAFETY: o tipo de mídia é criado aqui; o leitor só recebe o pedido.
    unsafe {
        let mut ultimo = None;
        for subtipo in [MFVideoFormat_NV12, MFVideoFormat_YUY2] {
            let tipo = MFCreateMediaType().map_err(|e| erro("o tipo de saída", &e))?;
            tipo.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)
                .map_err(|e| erro("o tipo de saída", &e))?;
            tipo.SetGUID(&MF_MT_SUBTYPE, &subtipo)
                .map_err(|e| erro("o tipo de saída", &e))?;
            if let Some((l, a)) = tamanho {
                tipo.SetUINT64(&MF_MT_FRAME_SIZE, (u64::from(l) << 32) | u64::from(a))
                    .map_err(|e| erro("o tipo de saída", &e))?;
            }
            match leitor.SetCurrentMediaType(VIDEO, None, &tipo) {
                Ok(()) => {
                    let atual = leitor
                        .GetCurrentMediaType(VIDEO)
                        .map_err(|e| erro("o formato da saída", &e))?;
                    let tamanho = tamanho_de(&atual).ok_or("a câmera não diz o tamanho")?;
                    return Ok((tipo_de(&subtipo), tamanho));
                }
                Err(e) => ultimo = Some(e),
            }
        }
        Err(ultimo
            .map(|e| erro("a câmera não sai em NV12 nem em YUY2", &e))
            .unwrap_or_else(|| "a câmera não sai em NV12 nem em YUY2".into()))
    }
}

/// O corpo da thread: abre, avisa o primeiro quadro (ou o erro) e lê até pedirem para parar.
fn capturar(
    pedido: &PedidoDaCamera,
    destino: &NativeVideoSource,
    parar: &AtomicBool,
    pronto: &mpsc::Sender<Result<(), String>>,
) {
    // SAFETY: o COM e o Media Foundation são desta thread, e todos os objetos também.
    let _com = unsafe { Com::iniciar() };
    // SAFETY: idem.
    let aberta = unsafe { abrir_leitor(pedido) };
    let (fonte, leitor, tipo, (largura, altura)) = match aberta {
        Ok(aberta) => aberta,
        Err(falha) => {
            let _ = pronto.send(Err(falha));
            return;
        }
    };
    tracing::info!(largura, altura, ?tipo, "a câmera da chamada abriu");
    let inicio = Instant::now();
    let mut avisou = false;
    let mut quadros = 0u64;
    while !parar.load(Ordering::SeqCst) {
        // SAFETY: leitor desta thread; o quadro é lido e solto aqui.
        match unsafe { ler_quadro(&leitor, tipo, (largura, altura)) } {
            Ok(Some(buffer)) => {
                let mut video = VideoFrame::new(VideoRotation::VideoRotation0, buffer);
                video.timestamp_us = i64::try_from(inicio.elapsed().as_micros()).unwrap_or(i64::MAX);
                destino.capture_frame(&video);
                quadros += 1;
                if !avisou {
                    avisou = true;
                    let _ = pronto.send(Ok(()));
                }
            }
            Ok(None) => {}
            Err(falha) => {
                tracing::warn!("a câmera da chamada parou: {falha}");
                if !avisou {
                    let _ = pronto.send(Err(falha));
                }
                break;
            }
        }
    }
    // SAFETY: a fonte é desta thread; desligá-la solta a câmera (a luz apaga).
    unsafe {
        let _ = fonte.Shutdown();
    }
    drop(leitor);
    tracing::info!(quadros, "a câmera da chamada fechou");
}

/// A fonte da câmera e o leitor no formato escolhido.
///
/// SAFETY: com o COM e o Media Foundation iniciados nesta thread.
unsafe fn abrir_leitor(
    pedido: &PedidoDaCamera,
) -> Result<(IMFMediaSource, IMFSourceReader, TipoDePixel, (u32, u32)), String> {
    // SAFETY: objetos COM criados e usados nesta thread.
    unsafe {
        let lista = dispositivos()?;
        let cameras: Vec<CameraListada> = lista.iter().map(|(c, _)| c.clone()).collect();
        let escolhida = camera_para_abrir(pedido.escolhida.as_deref(), &cameras).ok_or("nenhuma câmera ligada")?;
        if pedido.escolhida.as_deref().is_some_and(|id| id != escolhida.id) {
            tracing::info!("a câmera escolhida não está ligada: abre a padrão");
        }
        let (_, ativador) = lista
            .iter()
            .find(|(c, _)| c.id == escolhida.id)
            .ok_or("a câmera saiu da lista")?;
        let fonte: IMFMediaSource = ativador.ActivateObject().map_err(|e| {
            erro(
                "a câmera não abriu (o acesso à câmera está ligado na privacidade do Windows?)",
                &e,
            )
        })?;
        let atributos = {
            let mut a = None;
            MFCreateAttributes(&mut a, 1).map_err(|e| erro("os atributos do leitor", &e))?;
            a.ok_or("os atributos do leitor")?
        };
        // O leitor decodifica o MJPG e converte as cores para o NV12.
        atributos
            .SetUINT32(&MF_SOURCE_READER_ENABLE_ADVANCED_VIDEO_PROCESSING, 1)
            .map_err(|e| erro("os atributos do leitor", &e))?;
        let leitor = match MFCreateSourceReaderFromMediaSource(&fonte, &atributos) {
            Ok(leitor) => leitor,
            Err(e) => {
                let _ = fonte.Shutdown();
                return Err(erro("o leitor da câmera não abriu", &e));
            }
        };
        let mut nativos = Vec::new();
        let mut indice = 0;
        while let Ok(tipo) = leitor.GetNativeMediaType(VIDEO, indice) {
            if let Some((largura, altura)) = tamanho_de(&tipo) {
                let subtipo = tipo.GetGUID(&MF_MT_SUBTYPE).unwrap_or_default();
                nativos.push((
                    FormatoDaCamera {
                        largura,
                        altura,
                        quadros: quadros_de(&tipo),
                        tipo: tipo_de(&subtipo),
                    },
                    tipo,
                ));
            }
            indice += 1;
        }
        let formatos: Vec<FormatoDaCamera> = nativos.iter().map(|(f, _)| *f).collect();
        let mut tamanho = None;
        if let Some(i) = escolher_formato(&formatos, pedido.tamanho, pedido.quadros) {
            let (formato, tipo) = &nativos[i];
            match leitor.SetCurrentMediaType(VIDEO, None, tipo) {
                Ok(()) => {
                    tamanho = Some((formato.largura, formato.altura));
                    tracing::info!(
                        largura = formato.largura,
                        altura = formato.altura,
                        quadros = formato.quadros,
                        tipo = ?formato.tipo,
                        formatos = formatos.len(),
                        "o formato da câmera"
                    );
                }
                Err(e) => tracing::warn!("a câmera recusou o formato escolhido ({}): fica o dela", e.code().0),
            }
        }
        match escolher_saida(&leitor, tamanho) {
            Ok((tipo, tamanho)) => Ok((fonte, leitor, tipo, tamanho)),
            Err(falha) => {
                let _ = fonte.Shutdown();
                Err(falha)
            }
        }
    }
}

/// Um quadro da câmera em I420 (`None`: o leitor não trouxe quadro desta vez).
///
/// SAFETY: leitor válido desta thread.
unsafe fn ler_quadro(
    leitor: &IMFSourceReader,
    tipo: TipoDePixel,
    (largura, altura): (u32, u32),
) -> Result<Option<I420Buffer>, String> {
    // SAFETY: o quadro e o buffer são do leitor; o buffer fica travado só durante a cópia.
    unsafe {
        let mut flags = 0u32;
        let mut amostra = None;
        leitor
            .ReadSample(VIDEO, 0, None, Some(&mut flags), None, Some(&mut amostra))
            .map_err(|e| erro("a leitura da câmera", &e))?;
        if flags & (MF_SOURCE_READERF_ERROR.0 as u32) != 0 {
            return Err("a câmera deu erro na leitura".into());
        }
        if flags & (MF_SOURCE_READERF_ENDOFSTREAM.0 as u32) != 0 {
            return Err("a câmera parou de mandar quadros".into());
        }
        let Some(amostra) = amostra else {
            return Ok(None);
        };
        let buffer = amostra
            .ConvertToContiguousBuffer()
            .map_err(|e| erro("o quadro da câmera", &e))?;
        let mut ptr: *mut u8 = std::ptr::null_mut();
        let mut usado = 0u32;
        buffer
            .Lock(&mut ptr, None, Some(&mut usado))
            .map_err(|e| erro("o quadro da câmera", &e))?;
        let dados = if ptr.is_null() {
            &[][..]
        } else {
            std::slice::from_raw_parts(ptr, usado as usize)
        };
        let (l, a) = (largura as usize, altura as usize);
        let por_pixel = if tipo == TipoDePixel::Yuy2 { 2 } else { 1 };
        // O passo das linhas: o do NV12 e o do YUY2 no buffer contíguo são a largura (em bytes);
        // um buffer maior traz o enchimento, dividido igual entre as linhas.
        let linhas = if tipo == TipoDePixel::Yuy2 { a } else { a + a / 2 };
        let passo = dados
            .len()
            .checked_div(linhas)
            .map_or(0, |passo| passo.max(l * por_pixel));
        let quadro = QuadroCru {
            dados,
            passo,
            largura: l,
            altura: a,
        };
        let (pl, pa) = tamanho_par(l, a);
        let mut saida = I420Buffer::new(pl as u32, pa as u32);
        let (passo_y, passo_u, passo_v) = saida.strides();
        let (y, u, v) = saida.data_mut();
        let mut planos = PlanosI420 {
            y,
            passo_y: passo_y as usize,
            u,
            passo_u: passo_u as usize,
            v,
            passo_v: passo_v as usize,
        };
        let escrito = match tipo {
            TipoDePixel::Nv12 => nv12_para_i420(quadro, &mut planos),
            TipoDePixel::Yuy2 => yuy2_para_i420(quadro, &mut planos),
            TipoDePixel::Outro => false,
        };
        let _ = buffer.Unlock();
        Ok(escrito.then_some(saida))
    }
}
