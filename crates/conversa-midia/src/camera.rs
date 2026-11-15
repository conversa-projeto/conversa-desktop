//! A foto da câmera (TODO 4.24, FC-426, ANX-20; W `CameraModal.vue`, o `tirarFoto`; K
//! `CameraDoCampo.kt`). O `CameraView` do Aylis salva o quadro só em PNG (IR-57); a foto vai em
//! JPEG de qualidade 92, como o `canvas.toBlob(..., 'image/jpeg', 0.92)` do web.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

use image::codecs::jpeg::JpegEncoder;

/// A extensão da foto da câmera (o `foto-<ms>.jpg` do web).
pub const EXTENSAO_DA_FOTO: &str = "jpg";

/// O tipo da foto da câmera no envio.
pub const MIME_DA_FOTO: &str = "image/jpeg";

/// A qualidade do JPEG da foto (o 0.92 do web).
pub const QUALIDADE_DA_FOTO: u8 = 92;

/// Converte o quadro `png` (o que o `CameraView` salvou) na foto JPEG `destino`, sem a
/// transparência. Devolve a largura e a altura. O `destino` que ficou pela metade sai.
pub fn foto_em_jpeg(png: &Path, destino: &Path) -> Result<(u32, u32), String> {
    let quadro = image::ImageReader::open(png)
        .map_err(|erro| format!("o quadro da câmera não abriu: {:?}", erro.kind()))?
        .with_guessed_format()
        .map_err(|erro| format!("o quadro da câmera não foi lido: {:?}", erro.kind()))?
        .decode()
        .map_err(|erro| format!("o quadro da câmera não é uma imagem: {erro}"))?
        .to_rgb8();
    let (largura, altura) = quadro.dimensions();
    let escrita = File::create(destino)
        .map_err(|erro| format!("a foto não foi criada: {:?}", erro.kind()))
        .and_then(|arquivo| {
            let mut saida = BufWriter::new(arquivo);
            quadro
                .write_with_encoder(JpegEncoder::new_with_quality(&mut saida, QUALIDADE_DA_FOTO))
                .map_err(|erro| format!("a foto não virou JPEG: {erro}"))?;
            saida
                .flush()
                .map_err(|erro| format!("a foto não foi gravada: {:?}", erro.kind()))
        });
    if let Err(erro) = escrita {
        let _ = std::fs::remove_file(destino);
        return Err(erro);
    }
    Ok((largura, altura))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn quadro_de_teste(pasta: &Path, largura: u32, altura: u32) -> std::path::PathBuf {
        let caminho = pasta.join("quadro.png");
        let imagem = image::RgbaImage::from_fn(largura, altura, |x, y| {
            image::Rgba([(x * 7 % 256) as u8, (y * 5 % 256) as u8, 128, 200])
        });
        imagem.save(&caminho).expect("o PNG do teste");
        caminho
    }

    #[test]
    fn o_quadro_em_png_vira_um_jpeg_do_mesmo_tamanho() {
        let pasta = tempfile::tempdir().expect("a pasta");
        let png = quadro_de_teste(pasta.path(), 64, 48);
        let destino = pasta.path().join("foto.jpg");
        assert_eq!(foto_em_jpeg(&png, &destino), Ok((64, 48)));
        let bytes = std::fs::read(&destino).expect("a foto");
        assert_eq!(&bytes[..3], &[0xFF, 0xD8, 0xFF], "o começo de um JPEG");
        let lida = image::load_from_memory(&bytes).expect("o JPEG abre");
        assert_eq!((lida.width(), lida.height()), (64, 48));
    }

    #[test]
    fn o_quadro_que_nao_e_imagem_nao_deixa_foto() {
        let pasta = tempfile::tempdir().expect("a pasta");
        let png = pasta.path().join("quadro.png");
        std::fs::write(&png, b"isto nao e um png").expect("o arquivo");
        let destino = pasta.path().join("foto.jpg");
        assert!(foto_em_jpeg(&png, &destino).is_err());
        assert!(!destino.exists());
        assert!(foto_em_jpeg(&pasta.path().join("nao-existe.png"), &destino).is_err());
        assert!(!destino.exists());
    }
}
