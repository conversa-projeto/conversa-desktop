//! `loopback --janela`: o vídeo recebido pelo WHEP num `VideoPlayer` do Aylis, pelo `FrameSink`
//! (TODO 0.7; o contorno da IR-25 até o Aylis ter um componente de vídeo ao vivo).
//!
//! A janela do Aylis fica na thread principal (o laço de eventos do winit). A mídia roda noutra
//! thread, no runtime do tokio, e empurra os quadros convertidos para BGRA no `FrameSink`, que
//! aceita qualquer thread e pede a repintura. Quando a mídia termina, a janela fecha. Se o usuário
//! fechar a janela antes, a mídia para no próximo ciclo e encerra as sessões do mesmo jeito.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Duration;

use aylis_controls_base::Form;
use aylis_core::Ui;
use aylis_media::{FrameSink, VideoPlayer};
use aylis_platform_winit::{Options, Waker};

/// O que a mídia recebe da janela.
pub struct Tela {
    /// Para onde vão os quadros recebidos.
    pub sink: FrameSink,
    /// A janela foi fechada: a mídia para antes do fim.
    pub fechada: Arc<AtomicBool>,
}

/// Abre a janela e roda `midia` noutra thread até ela terminar (ou a janela fechar).
pub fn abrir<F>(titulo: &str, largura: f32, altura: f32, midia: F) -> Result<(), String>
where
    F: FnOnce(Tela) -> Result<(), String> + Send + 'static,
{
    let mut ui = Ui::new();
    let form = ui.add_root(Form::new(titulo, largura, altura));
    // O nome do form é o do arquivo da captura (`AYLIS_SNAPSHOT`/janelaP3.png).
    ui.set_name(form, "janelaP3").map_err(|e| format!("form: nome: {e}"))?;
    let player = ui.add(VideoPlayer::default(), form);
    ui.set_prop(player, "align", "client")
        .map_err(|e| format!("VideoPlayer: align: {e}"))?;
    let sink = VideoPlayer::sink(&ui, player).ok_or("o VideoPlayer não deu o FrameSink")?;

    let fechada = Arc::new(AtomicBool::new(false));
    let terminou = Arc::new(AtomicBool::new(false));
    // O `Waker` só existe quando o laço de eventos começa; a thread da mídia o recebe por aqui.
    let (envia_waker, recebe_waker) = mpsc::channel::<Waker>();
    let tela = Tela {
        sink,
        fechada: Arc::clone(&fechada),
    };
    let terminou_midia = Arc::clone(&terminou);
    let thread_midia = std::thread::Builder::new()
        .name("p3-midia".into())
        .spawn(move || {
            let resultado = midia(tela);
            terminou_midia.store(true, Ordering::SeqCst);
            // Se a janela nunca abriu, o canal fecha e não há quem acordar.
            if let Ok(waker) = recebe_waker.recv_timeout(Duration::from_secs(5)) {
                waker.wake();
            }
            resultado
        })
        .map_err(|e| format!("thread da mídia: {e}"))?;

    let terminou_janela = Arc::clone(&terminou);
    let janela = aylis_platform_winit::run_with_pump(ui, form, Options::default(), move |waker| {
        let _ = envia_waker.send(waker);
        Box::new(move |ui: &mut Ui| {
            if terminou_janela.load(Ordering::SeqCst) {
                ui.request_close();
            }
        })
    });
    fechada.store(true, Ordering::SeqCst);
    let resultado = thread_midia.join().map_err(|_| "a thread da mídia entrou em pânico")?;
    janela.map_err(|e| format!("janela do Aylis: {e}"))?;
    resultado
}
