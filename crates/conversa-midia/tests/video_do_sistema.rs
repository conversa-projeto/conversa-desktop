//! O `ReprodutorVideo::do_sistema` (TODO 4.11) com o Media Foundation de verdade, num binário só
//! dele (sem o decodificador falso registrado): um MP4 H.264 gravado no teste, numa pasta
//! temporária, pelo codificador do próprio Windows, dá o primeiro quadro no tamanho da miniatura.
//! Sem som e sem janela: a trilha de áudio nem existe, e só o primeiro quadro é decodificado.

#![cfg(windows)]

use conversa_midia::{ErroDoVideo, ReprodutorVideo};

#[test]
fn o_media_foundation_da_o_primeiro_quadro_de_um_mp4_h264() {
    let pasta = tempfile::tempdir().expect("pasta");
    let mp4 = pasta.path().join("gravado.mp4");
    let (largura, altura) = (160u32, 96u32);
    // Dez quadros BGRA lisos (um segundo a 10 por segundo).
    let quadros = (0..10).map(|i| {
        let mut pixels = Vec::with_capacity((largura * altura * 4) as usize);
        for _ in 0..largura * altura {
            pixels.extend_from_slice(&[200, 120, (i * 20) as u8, 255]);
        }
        pixels
    });
    aylis_media::mf::write_mp4(&mp4, largura, altura, 10, quadros).expect("o MP4 do teste");

    let primeiro = ReprodutorVideo::do_sistema()
        .primeiro_quadro(&mp4, "mp4", 80)
        .expect("o primeiro quadro pelo Media Foundation");
    assert_eq!((primeiro.largura, primeiro.altura), (largura, altura));
    assert_eq!(primeiro.miniatura, (80, 48), "o tamanho pedido");
    // Sem a placa de vídeo, o Media Foundation entrega no tamanho do vídeo (IR-58): quem mostra
    // reduz os pixels (o `precisa_reduzir`).
    match primeiro.tamanho_do_quadro() {
        (80, 48) => assert!(!primeiro.precisa_reduzir()),
        (160, 96) => assert!(primeiro.precisa_reduzir()),
        outro => panic!("o quadro do tamanho errado: {outro:?}"),
    }
    assert_eq!(primeiro.quadro.time, 0.0, "o primeiro, do começo");
    let duracao = primeiro.duracao.expect("a duração do MP4");
    assert!((duracao - 1.0).abs() < 0.2, "{duracao}");

    // O arquivo que não é vídeo, com o nome de MP4: não abre.
    let texto = pasta.path().join("notas.mp4");
    std::fs::write(&texto, "isto não é um vídeo").expect("o texto");
    assert_eq!(
        ReprodutorVideo::do_sistema()
            .primeiro_quadro(&texto, "mp4", 80)
            .map(|_| ()),
        Err(ErroDoVideo::NaoAbriu)
    );
}
