//! Protótipo P3 (TODO 0.7, FC-119): a libwebrtc da LiveKit (opção A do ADR 0004) no Windows.
//! Descartável. Uso e resultados: LEIA.md.
//!
//! - `codecs`: os codecs que a fábrica oferece para enviar e receber (o MediaMTX grava H264 ou
//!   VP9 + Opus) e quantos dispositivos de áudio o ADM do sistema vê, **sem abrir o microfone**: a
//!   gravação e a reprodução do ADM ficam desligadas antes de ele ser criado.
//! - `loopback`: tom e vídeo sintéticos publicados por WHIP e assistidos por WHEP no MediaMTX do
//!   servidor de desenvolvimento, pelo TURN (`loopback.rs`). Sem microfone, câmera nem chamada.
//!   Com `--janela`, o vídeo recebido aparece num `VideoPlayer` do Aylis (`janela.rs`).

mod janela;
mod loopback;

use std::time::Instant;

use libwebrtc::peer_connection_factory::native::PeerConnectionFactoryExt;
use libwebrtc::prelude::*;

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let comando = args.next().unwrap_or_default();
    match comando.as_str() {
        "codecs" => codecs(),
        "loopback" => loopback::executar(args.collect()),
        _ => Err("uso: prototipo-midia codecs | loopback [--video h264|vp9] [--segundos N] [--janela]".into()),
    }
}

fn codecs() -> Result<(), String> {
    let inicio = Instant::now();
    let fabrica = PeerConnectionFactory::default();
    println!("fábrica criada em {} ms", inicio.elapsed().as_millis());

    for (nome, tipo) in [("áudio", MediaType::Audio), ("vídeo", MediaType::Video)] {
        println!("{nome}, envio: {}", nomes(&fabrica.get_rtp_sender_capabilities(tipo)));
        println!(
            "{nome}, recebimento: {}",
            nomes(&fabrica.get_rtp_receiver_capabilities(tipo))
        );
    }
    for (nome, backend) in [
        ("software", VideoEncoderBackend::Software),
        ("hardware", VideoEncoderBackend::Hardware),
        ("auto", VideoEncoderBackend::Auto),
    ] {
        println!(
            "codificadores de vídeo ({nome}): {:?}",
            fabrica.video_encoder_codecs(backend)
        );
    }

    // Só contar os dispositivos: com a gravação e a reprodução do ADM desligadas, o InitRecording e o
    // StartRecording viram nada (o microfone não abre).
    fabrica.set_adm_recording_enabled(false);
    fabrica.set_adm_playout_enabled(false);
    let inicio = Instant::now();
    if !fabrica.acquire_platform_adm() {
        return Err("o ADM do sistema não iniciou".into());
    }
    println!("ADM do sistema iniciado em {} ms", inicio.elapsed().as_millis());
    println!(
        "microfones: {}; alto-falantes: {}; gravação ligada: {}",
        fabrica.recording_devices(),
        fabrica.playout_devices(),
        fabrica.adm_recording_enabled()
    );
    // A documentação do crate diz `false` no desktop; no Windows deu `true` (o DSP de captura de voz do
    // Windows, pelo msdmo/wmcodecdspuuid que o webrtc-sys liga). O AEC em software da WebRTC fica de reserva.
    println!(
        "AEC/AGC/NS do aparelho: {}/{}/{}",
        fabrica.builtin_aec_is_available(),
        fabrica.builtin_agc_is_available(),
        fabrica.builtin_ns_is_available()
    );
    fabrica.release_platform_adm();
    Ok(())
}

/// Os tipos MIME dos codecs, sem repetir (cada perfil do H264 aparece uma vez por `fmtp`).
fn nomes(capacidades: &RtpCapabilities) -> String {
    let mut vistos: Vec<&str> = Vec::new();
    for codec in &capacidades.codecs {
        if !vistos.contains(&codec.mime_type.as_str()) {
            vistos.push(&codec.mime_type);
        }
    }
    vistos.join(", ")
}
