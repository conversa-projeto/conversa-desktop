//! A [`CapturaLiveKit`]: a [`CapturaDaTela`] sobre o `desktop_capturer` da libwebrtc da LiveKit
//! (TODO 6.31; o que o TODO pedia: o seletor de monitor ou janela pela própria libwebrtc). Só com a
//! feature `nativa`. **Escrita sem build** (2026-11-27): falta compilar com a libwebrtc e ligar a
//! [`fonte_de_video`](CapturaLiveKit::fonte_de_video) à publicação (o `Motor` cria a trilha
//! `create_video_track` com ela no lugar da câmera); até lá, a `MidiaWebRtc` recusa o
//! `MidiaChamada::tela`, e o app segue com a `CapturaAusente`.
//!
//! - **A lista:** um `DesktopCapturer` de monitores e um de janelas, só para o `get_source_list`
//!   (nada é capturado ao listar).
//! - **A captura:** numa thread própria (`conversa-tela`), que cria o capturador, escolhe a fonte
//!   pelo `id` da lista, chama o `capture_frame` 15 vezes por segundo e converte cada quadro (BGRA na
//!   memória, o "ARGB" do libyuv) em I420 para a [`NativeVideoSource`] de *screencast*. O erro
//!   permanente (a janela fechou) para a captura.
//! - **O som do computador** (CHA-15): a 0.4.0 não captura o *loopback* do WASAPI; a tela vai sem
//!   o som, e o registro diz.
//! - **Registro:** o tipo da fonte e o tamanho dos quadros; nunca o título da janela.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use libwebrtc::desktop_capturer::{
    CaptureError, DesktopCaptureSourceType, DesktopCapturer, DesktopCapturerOptions, DesktopFrame,
};
use libwebrtc::native::yuv_helper;
use libwebrtc::prelude::{I420Buffer, VideoFrame, VideoResolution, VideoRotation};
use libwebrtc::video_source::native::NativeVideoSource;
use tokio::sync::oneshot;

use crate::midia::FalhaWebRtc;
use crate::motor::Futuro;
use crate::tela::{CapturaDaTela, FonteDaCaptura, TipoDaFonte};

/// Quantos quadros por segundo a captura pede (a "Fluidez" da qualidade fica para a 6.31).
const QUADROS_POR_SEGUNDO: u64 = 15;

fn trava<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

fn tipo_da_libwebrtc(tipo: TipoDaFonte) -> DesktopCaptureSourceType {
    match tipo {
        TipoDaFonte::Monitor => DesktopCaptureSourceType::Screen,
        TipoDaFonte::Janela => DesktopCaptureSourceType::Window,
    }
}

fn capturador(tipo: TipoDaFonte) -> Option<DesktopCapturer> {
    let mut opcoes = DesktopCapturerOptions::new(tipo_da_libwebrtc(tipo));
    // O ponteiro aparece na tela compartilhada (como no navegador).
    opcoes.set_include_cursor(true);
    DesktopCapturer::new(opcoes)
}

/// A captura rodando: o pedido de parar e a thread.
struct Rodando {
    parar: Arc<AtomicBool>,
    thread: JoinHandle<()>,
}

/// A captura de verdade. Uma por app: a fonte de vídeo é a mesma em todas as capturas, para a
/// trilha publicada não mudar a cada tela.
pub struct CapturaLiveKit {
    fonte_de_video: NativeVideoSource,
    rodando: Mutex<Option<Rodando>>,
}

impl Default for CapturaLiveKit {
    fn default() -> Self {
        Self {
            fonte_de_video: NativeVideoSource::new(
                VideoResolution {
                    width: 1920,
                    height: 1080,
                },
                true,
            ),
            rodando: Mutex::new(None),
        }
    }
}

impl CapturaLiveKit {
    /// A fonte de vídeo que recebe os quadros (o `Motor` cria a trilha da tela com ela).
    pub fn fonte_de_video(&self) -> NativeVideoSource {
        self.fonte_de_video.clone()
    }
}

/// Um quadro BGRA da tela vira I420 na fonte de vídeo (largura e altura pares, como o I420 pede).
fn enviar_quadro(destino: &NativeVideoSource, quadro: &DesktopFrame, inicio: Instant) {
    let largura = quadro.width() & !1;
    let altura = quadro.height() & !1;
    let (Ok(largura_u), Ok(altura_u)) = (u32::try_from(largura), u32::try_from(altura)) else {
        return;
    };
    if largura_u == 0 || altura_u == 0 {
        return;
    }
    let mut buffer = I420Buffer::new(largura_u, altura_u);
    let (passo_y, passo_u, passo_v) = buffer.strides();
    let (y, u, v) = buffer.data_mut();
    yuv_helper::argb_to_i420(
        quadro.data(),
        quadro.stride(),
        y,
        passo_y,
        u,
        passo_u,
        v,
        passo_v,
        largura,
        altura,
    );
    let mut video = VideoFrame::new(VideoRotation::VideoRotation0, buffer);
    video.timestamp_us = i64::try_from(inicio.elapsed().as_micros()).unwrap_or(i64::MAX);
    destino.capture_frame(&video);
}

impl CapturaDaTela for CapturaLiveKit {
    fn fontes(&self) -> Futuro<'_, Vec<FonteDaCaptura>> {
        Box::pin(async move {
            let mut fontes = Vec::new();
            for tipo in [TipoDaFonte::Monitor, TipoDaFonte::Janela] {
                let Some(lista) = capturador(tipo) else {
                    tracing::warn!(?tipo, "libwebrtc: o capturador da tela não abriu para listar");
                    continue;
                };
                fontes.extend(lista.get_source_list().into_iter().map(|fonte| FonteDaCaptura {
                    tipo,
                    id: fonte.id(),
                    titulo: fonte.title(),
                }));
            }
            tracing::info!(fontes = fontes.len(), "libwebrtc: as fontes da tela");
            fontes
        })
    }

    fn iniciar(&self, fonte: FonteDaCaptura, com_som: bool) -> Futuro<'_, Result<(), FalhaWebRtc>> {
        Box::pin(async move {
            self.parar();
            if com_som {
                tracing::info!("libwebrtc: o som do computador ainda não é capturado (a 0.4.0 não tem o loopback)");
            }
            let parar = Arc::new(AtomicBool::new(false));
            let (pronto, comecou) = oneshot::channel::<Result<(), FalhaWebRtc>>();
            let destino = self.fonte_de_video.clone();
            let parar_na_thread = Arc::clone(&parar);
            let tipo = fonte.tipo;
            let id = fonte.id;
            let thread = std::thread::Builder::new()
                .name("conversa-tela".into())
                .spawn(move || {
                    let Some(mut capturador) = capturador(tipo) else {
                        let _ = pronto.send(Err(FalhaWebRtc("o capturador da tela não abriu".into())));
                        return;
                    };
                    let Some(escolhida) = capturador.get_source_list().into_iter().find(|f| f.id() == id) else {
                        let _ = pronto.send(Err(FalhaWebRtc("a tela escolhida não está mais na lista".into())));
                        return;
                    };
                    let inicio = Instant::now();
                    let parar_no_erro = Arc::clone(&parar_na_thread);
                    capturador.start_capture(Some(escolhida), move |resultado| match resultado {
                        Ok(quadro) => enviar_quadro(&destino, &quadro, inicio),
                        Err(CaptureError::Permanent) => {
                            tracing::info!("libwebrtc: a fonte da tela acabou (a janela fechou?)");
                            parar_no_erro.store(true, Ordering::SeqCst);
                        }
                        Err(CaptureError::Temporary) => {}
                    });
                    tracing::info!(?tipo, "libwebrtc: a captura da tela começou");
                    let _ = pronto.send(Ok(()));
                    let intervalo = Duration::from_millis(1000 / QUADROS_POR_SEGUNDO);
                    while !parar_na_thread.load(Ordering::SeqCst) {
                        capturador.capture_frame();
                        std::thread::sleep(intervalo);
                    }
                    tracing::info!("libwebrtc: a captura da tela parou");
                })
                .map_err(|erro| FalhaWebRtc(format!("a thread da captura não abriu: {erro}")))?;
            match comecou.await {
                Ok(Ok(())) => {
                    *trava(&self.rodando) = Some(Rodando { parar, thread });
                    Ok(())
                }
                Ok(Err(falha)) => Err(falha),
                Err(_) => Err(FalhaWebRtc("a thread da captura acabou antes de começar".into())),
            }
        })
    }

    fn parar(&self) {
        let Some(rodando) = trava(&self.rodando).take() else {
            return;
        };
        rodando.parar.store(true, Ordering::SeqCst);
        // Sem esperar a thread: ela sai no próximo quadro (no máximo 1/15 s).
        drop(rodando.thread);
    }
}
