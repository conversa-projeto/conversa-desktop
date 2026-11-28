//! O vídeo da câmera (TODO 4.24, ANX-20) com o Media Foundation de verdade e **sem câmera**: os
//! quadros são feitos no teste e o som vem do `MicrofoneFalso` (o tom de 440 Hz). O `IMFSinkWriter`
//! grava o MP4 H.264 + AAC numa pasta temporária, e o leitor do Media Foundation confere o tamanho,
//! a duração e a trilha de som.

#![cfg(windows)]

use std::time::Duration;

use conversa_midia::{GravadorDeVideo, Microfone, MicrofoneFalso, OrdemDasCores, QuadroDaCamera, ler_mp4};

fn quadro(largura: u32, altura: u32, i: u32) -> QuadroDaCamera {
    let mut pixels = Vec::with_capacity((largura * altura * 4) as usize);
    for _ in 0..largura * altura {
        pixels.extend_from_slice(&[200, 120, (i * 4) as u8, 255]);
    }
    QuadroDaCamera {
        largura,
        altura,
        ordem: OrdemDasCores::Bgra,
        pixels: Box::new(pixels),
    }
}

#[test]
fn dois_segundos_de_quadros_e_som_dao_um_mp4_de_dois_segundos_com_som() {
    let pasta = tempfile::tempdir().expect("pasta");
    let mp4 = pasta.path().join("video-1.mp4");
    let microfone = MicrofoneFalso::novo();
    microfone.com_trechos_de(2.0);
    let som = microfone.abrir().expect("o microfone falso");
    let mut gravador = GravadorDeVideo::iniciar(&mp4, Some(som)).expect("começa");
    // 60 quadros em 2 s; a largura ímpar perde a última coluna.
    for i in 0..60 {
        gravador.quadro_em(quadro(321, 240, i), Duration::from_millis(u64::from(i) * 1000 / 30));
        // A fila é curta: o teste espera o codificador como o relógio da tela esperaria.
        std::thread::sleep(Duration::from_millis(15));
    }
    let duracao = gravador.terminar().expect("o vídeo fecha");
    assert!((duracao - 2.0).abs() < 0.1, "a duração: {duracao}");
    assert!(
        microfone.fechamentos() >= 1 && !microfone.aberto(),
        "o microfone fechou"
    );

    let info = ler_mp4(&mp4).expect("o MP4 abre");
    assert_eq!((info.largura, info.altura), (320, 240));
    assert!(info.tem_som, "a trilha de som");
    assert!(
        (info.duracao - 2.0).abs() < 0.25,
        "a duração do arquivo: {}",
        info.duracao
    );
    let cabeca = std::fs::read(&mp4).expect("o arquivo");
    assert_eq!(&cabeca[4..8], b"ftyp", "um MP4");
    // O WAV do som saiu.
    let sobras: Vec<_> = std::fs::read_dir(pasta.path())
        .expect("pasta")
        .flatten()
        .map(|a| a.file_name())
        .collect();
    assert_eq!(sobras, ["video-1.mp4"]);
}

#[test]
fn sem_microfone_o_video_vai_sem_som() {
    let pasta = tempfile::tempdir().expect("pasta");
    let mp4 = pasta.path().join("video-2.mp4");
    let mut gravador = GravadorDeVideo::iniciar(&mp4, None).expect("começa");
    for i in 0..15 {
        gravador.quadro_em(quadro(160, 96, i), Duration::from_millis(u64::from(i) * 1000 / 15));
        std::thread::sleep(Duration::from_millis(10));
    }
    gravador.terminar().expect("o vídeo fecha");
    let info = ler_mp4(&mp4).expect("o MP4 abre");
    assert_eq!((info.largura, info.altura), (160, 96));
    assert!(!info.tem_som);
}

#[test]
fn jogado_fora_o_video_sai_do_disco_e_o_microfone_fecha() {
    let pasta = tempfile::tempdir().expect("pasta");
    let mp4 = pasta.path().join("video-3.mp4");
    let microfone = MicrofoneFalso::novo();
    let mut gravador = GravadorDeVideo::iniciar(&mp4, Some(microfone.abrir().expect("o microfone"))).expect("começa");
    // Os quadros até o arquivo existir (o codificador o abre no primeiro).
    let inicio = std::time::Instant::now();
    let mut i = 0;
    while !mp4.exists() {
        assert!(inicio.elapsed() < Duration::from_secs(10), "o arquivo abriu");
        gravador.quadro_em(quadro(160, 96, i), Duration::from_millis(u64::from(i) * 100));
        i += 1;
        std::thread::sleep(Duration::from_millis(20));
    }
    drop(gravador);
    assert!(!microfone.aberto(), "o microfone fechou na hora");
    let inicio = std::time::Instant::now();
    while mp4.exists() {
        assert!(inicio.elapsed() < Duration::from_secs(10), "o arquivo saiu do disco");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn sem_nenhum_quadro_nao_ha_video() {
    let pasta = tempfile::tempdir().expect("pasta");
    let mp4 = pasta.path().join("video-4.mp4");
    let gravador = GravadorDeVideo::iniciar(&mp4, None).expect("começa");
    assert!(gravador.terminar().is_err());
    assert!(!mp4.exists());
}
