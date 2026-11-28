//! As imagens das bolhas e do visualizador (TODO 4.7, FC-404, ANX-04; W `BolhaImagem.vue` e
//! `ImageViewerModal.vue`; K `Anexos.kt`, a `ImagemAnexo` e o `VisualizadorImagens`): o arquivo do
//! cache (ou o do computador, na otimista) vira uma imagem pronta para a tela, reduzida, girada
//! pela orientação do EXIF e codificada de novo. O JPEG e o PNG que já cabem e não giram vão como
//! estão (sem perder qualidade com outro JPEG).
//!
//! - **A miniatura** ([`LADO_DA_MINIATURA_DA_BOLHA`]) vai na bolha e na galeria do visualizador; o
//!   visualizador usa a maior ([`LADO_NO_VISUALIZADOR`]). O tamanho original vem junto: a bolha
//!   reserva o espaço pela proporção dele.
//! - **Os formatos** que o `image` lê aqui: PNG, JPEG, GIF e BMP. Do GIF animado fica o primeiro
//!   quadro; os quadros do GIF animado saem à parte, para o visualizador ([`quadros_do_gif`],
//!   IR-11). A imagem com transparência sai em PNG; a outra, em JPEG.
//! - **O WebP** (o `image` daqui não o lê: a *feature* traria outra dependência) vai como está ao
//!   canvas do Aylis, que o decodifica, e o tamanho sai do cabeçalho ([`tamanho_do_webp`]); sem
//!   giro pelo EXIF e só até [`LIMITE_DO_WEBP`].
//! - **O que não é imagem**, a vazia e a grande demais (mais lado ou área que o canvas aceita,
//!   [`LADO_MAXIMO`] e [`AREA_MAXIMA`]) são recusadas com o motivo técnico, e a bolha fica com o
//!   ícone da imagem quebrada.
//!
//! É disco e CPU: fora do runtime (`spawn_blocking`).

use std::fs;
use std::io::{BufReader, Read};
use std::path::Path;

use conversa_modelo::sistema::{ImagemColada, ImagemParaCopiar, PIXELS_PARA_COPIAR_NO_MAXIMO};
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, imageops::FilterType};

/// O maior lado da miniatura da bolha e da galeria: a bolha tem até uns 320 de largura e 256 de
/// altura, e a tela com escala de 200% pede o dobro.
pub const LADO_DA_MINIATURA_DA_BOLHA: u32 = 640;
/// O maior lado da imagem no visualizador (o zoom passa disso esticando).
pub const LADO_NO_VISUALIZADOR: u32 = 4096;
/// O maior lado que o canvas desenha (o `MAX_IMAGE_SIDE` do Aylis, a textura do Direct3D 11).
pub const LADO_MAXIMO: u32 = 16_384;
/// A maior área que se decodifica (100 megapixels, o `MAX_IMAGE_PIXELS` do Aylis): um PNG pequeno
/// pode declarar 40.000 × 40.000.
pub const AREA_MAXIMA: u64 = 100_000_000;
/// O maior WebP que vai como está ao canvas.
pub const LIMITE_DO_WEBP: u64 = 32 * 1024 * 1024;
/// A qualidade do JPEG da miniatura e do visualizador.
const QUALIDADE: u8 = 85;

/// Uma imagem pronta para a tela.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImagemPronta {
    /// Os bytes codificados (JPEG, PNG ou o WebP como veio), para o `Image::encoded` do Aylis.
    pub bytes: Vec<u8>,
    /// O tamanho dos `bytes`, em pixels.
    pub largura: u32,
    pub altura: u32,
    /// O tamanho da imagem original, já girada pelo EXIF (a proporção da bolha).
    pub largura_original: u32,
    pub altura_original: u32,
}

/// A imagem do `caminho` pronta para a tela, com até `lado` pixels no maior lado (ver o módulo).
pub fn preparar_a_imagem(caminho: &Path, lado: u32) -> Result<ImagemPronta, String> {
    let lado = lado.max(1);
    let mut cabeca = Vec::with_capacity(32);
    fs::File::open(caminho)
        .and_then(|arquivo| arquivo.take(32).read_to_end(&mut cabeca))
        .map_err(|erro| erro.to_string())?;
    if let Some((largura, altura)) = tamanho_do_webp(&cabeca) {
        return webp_como_esta(caminho, largura, altura);
    }
    let leitor = ImageReader::new(BufReader::new(
        fs::File::open(caminho).map_err(|erro| erro.to_string())?,
    ))
    .with_guessed_format()
    .map_err(|erro| erro.to_string())?;
    let Some(formato) = leitor.format() else {
        return Err("o arquivo não é uma imagem conhecida".into());
    };
    let mut decodificador = leitor.into_decoder().map_err(|erro| erro.to_string())?;
    let (largura, altura) = decodificador.dimensions();
    conferir_o_tamanho(largura, altura)?;
    let orientacao = decodificador.orientation().map_err(|erro| erro.to_string())?;
    // O JPEG e o PNG que já cabem e não giram vão como estão (o canvas os decodifica): sem perder
    // qualidade com outro JPEG.
    if matches!(formato, ImageFormat::Jpeg | ImageFormat::Png)
        && orientacao == Orientation::NoTransforms
        && largura.max(altura) <= lado
    {
        let bytes = fs::read(caminho).map_err(|erro| erro.to_string())?;
        return Ok(ImagemPronta {
            bytes,
            largura,
            altura,
            largura_original: largura,
            altura_original: altura,
        });
    }
    // Do GIF animado, o primeiro quadro (o decodificador do GIF entrega só ele aqui).
    let mut imagem = DynamicImage::from_decoder(decodificador).map_err(|erro| erro.to_string())?;
    imagem.apply_orientation(orientacao);
    let (largura_original, altura_original) = (imagem.width(), imagem.height());
    if largura_original.max(altura_original) > lado {
        imagem = imagem.resize(lado, lado, FilterType::Triangle);
    }
    let (largura, altura) = (imagem.width(), imagem.height());
    let mut bytes = Vec::new();
    if imagem.color().has_alpha() {
        imagem
            .into_rgba8()
            .write_to(&mut std::io::Cursor::new(&mut bytes), ImageFormat::Png)
            .map_err(|erro| erro.to_string())?;
    } else {
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, QUALIDADE)
            .encode_image(&imagem.into_rgb8())
            .map_err(|erro| erro.to_string())?;
    }
    Ok(ImagemPronta {
        bytes,
        largura,
        altura,
        largura_original,
        altura_original,
    })
}

/// A imagem do `caminho` para o "Copiar imagem (Ctrl+C)" do visualizador (4.7; W
/// `utils/copiarImagem.ts`): os pixels inteiros, girados pela orientação do EXIF (o
/// `createImageBitmap` do web também gira), o PNG deles e o arquivo como veio, com o tipo (o HTML
/// do web, que leva o GIF animado inteiro). Do GIF, os pixels e o PNG são do primeiro quadro, como
/// o PNG do web. O PNG que não gira vai como está.
///
/// Recusa o que o `image` daqui não lê (o WebP: o web o converte pelo canvas), a imagem vazia e a
/// maior que [`PIXELS_PARA_COPIAR_NO_MAXIMO`] (antes de decodificar). É disco e CPU: fora do
/// runtime.
pub fn imagem_para_copiar(caminho: &Path) -> Result<ImagemParaCopiar, String> {
    let original = fs::read(caminho).map_err(|erro| erro.to_string())?;
    if tamanho_do_webp(&original).is_some() {
        return Err("o WebP não copia: o `image` daqui não o lê".into());
    }
    let leitor = ImageReader::new(std::io::Cursor::new(original.as_slice()))
        .with_guessed_format()
        .map_err(|erro| erro.to_string())?;
    let mime = match leitor.format() {
        Some(ImageFormat::Png) => "image/png",
        Some(ImageFormat::Jpeg) => "image/jpeg",
        Some(ImageFormat::Gif) => "image/gif",
        Some(ImageFormat::Bmp) => "image/bmp",
        _ => return Err("o arquivo não é uma imagem conhecida".into()),
    };
    let mut decodificador = leitor.into_decoder().map_err(|erro| erro.to_string())?;
    let (largura, altura) = decodificador.dimensions();
    conferir_o_tamanho(largura, altura)?;
    if u64::from(largura) * u64::from(altura) > PIXELS_PARA_COPIAR_NO_MAXIMO {
        return Err(format!("imagem grande demais para copiar ({largura} × {altura})"));
    }
    let orientacao = decodificador.orientation().map_err(|erro| erro.to_string())?;
    let mut imagem = DynamicImage::from_decoder(decodificador).map_err(|erro| erro.to_string())?;
    imagem.apply_orientation(orientacao);
    let rgba = imagem.into_rgba8();
    let png = if mime == "image/png" && orientacao == Orientation::NoTransforms {
        original.clone()
    } else {
        let mut png = Vec::new();
        rgba.write_to(&mut std::io::Cursor::new(&mut png), ImageFormat::Png)
            .map_err(|erro| erro.to_string())?;
        png
    };
    Ok(ImagemParaCopiar {
        imagem: ImagemColada {
            largura: rgba.width(),
            altura: rgba.height(),
            rgba: rgba.into_raw(),
        },
        png,
        original,
        mime,
    })
}

/// Quanto os quadros de um GIF animado podem ocupar na memória, em RGBA (o canvas do Aylis guarda
/// 96 MB de pixels na placa: os quadros cabem, e cada um sobe uma vez só).
pub const BYTES_DOS_QUADROS: u64 = 64 * 1024 * 1024;
/// Os quadros de um GIF que contam (o resto da animação fica de fora).
pub const QUADROS_NO_MAXIMO: usize = 1000;
/// A espera de um quadro abaixo desta (o 0 e o 10 ms) vira [`ESPERA_PADRAO_MS`], como nos
/// navegadores (o GIF "o mais rápido possível" anima a 10 quadros por segundo).
pub const ESPERA_MINIMA_MS: u32 = 20;
pub const ESPERA_PADRAO_MS: u32 = 100;

/// Um quadro do GIF animado: a imagem inteira já composta (com o que ficou dos anteriores), em
/// RGBA sem pré-multiplicar, e quanto ele fica à mostra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuadroDoGif {
    pub rgba: Vec<u8>,
    pub espera_ms: u32,
}

/// Os quadros de um GIF animado, todos do mesmo tamanho.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GifAnimado {
    pub largura: u32,
    pub altura: u32,
    pub quadros: Vec<QuadroDoGif>,
}

/// Os quadros do GIF animado do `caminho` (IR-11, ANX-04; o web anima o GIF pelo `<img>`), com até
/// `lado` pixels no maior lado e, juntos, até [`BYTES_DOS_QUADROS`] (o GIF comprido sai menor).
/// `None`: não é GIF, ou tem um quadro só. Do GIF com mais de [`QUADROS_NO_MAXIMO`], os primeiros.
/// A animação repete sem fim (o `image` não diz quantas voltas o GIF pede). É disco e CPU: fora
/// do runtime.
pub fn quadros_do_gif(caminho: &Path, lado: u32) -> Result<Option<GifAnimado>, String> {
    use image::AnimationDecoder;
    use image::codecs::gif::GifDecoder;

    let bytes = fs::read(caminho).map_err(|erro| erro.to_string())?;
    if !bytes.starts_with(b"GIF8") {
        return Ok(None);
    }
    let decodificador = || GifDecoder::new(std::io::Cursor::new(bytes.as_slice())).map_err(|erro| erro.to_string());
    let (largura, altura) = decodificador()?.dimensions();
    conferir_o_tamanho(largura, altura)?;
    // Primeiro, quantos quadros há (o tamanho deles depende disso).
    let mut quantos = 0usize;
    for quadro in decodificador()?.into_frames() {
        quadro.map_err(|erro| erro.to_string())?;
        quantos += 1;
        if quantos >= QUADROS_NO_MAXIMO {
            break;
        }
    }
    if quantos < 2 {
        return Ok(None);
    }
    let escala = escala_dos_quadros(largura, altura, quantos, lado);
    let (nova_largura, nova_altura) = if escala < 1.0 {
        (
            ((largura as f64 * escala).round() as u32).max(1),
            ((altura as f64 * escala).round() as u32).max(1),
        )
    } else {
        (largura, altura)
    };
    let mut quadros = Vec::with_capacity(quantos);
    for quadro in decodificador()?.into_frames().take(quantos) {
        let quadro = quadro.map_err(|erro| erro.to_string())?;
        let (numerador, denominador) = quadro.delay().numer_denom_ms();
        let espera = numerador.checked_div(denominador).unwrap_or(0);
        let espera_ms = if espera < ESPERA_MINIMA_MS {
            ESPERA_PADRAO_MS
        } else {
            espera
        };
        let mut buffer = quadro.into_buffer();
        if (buffer.width(), buffer.height()) != (nova_largura, nova_altura) {
            buffer = image::imageops::resize(&buffer, nova_largura, nova_altura, FilterType::Triangle);
        }
        quadros.push(QuadroDoGif {
            rgba: buffer.into_raw(),
            espera_ms,
        });
    }
    Ok(Some(GifAnimado {
        largura: nova_largura,
        altura: nova_altura,
        quadros,
    }))
}

/// A escala dos quadros (até 1): o maior lado até `lado`, e os `quantos` quadros em RGBA até
/// [`BYTES_DOS_QUADROS`].
fn escala_dos_quadros(largura: u32, altura: u32, quantos: usize, lado: u32) -> f64 {
    let pelo_lado = f64::from(lado.max(1)) / f64::from(largura.max(altura).max(1));
    let bytes = 4.0 * f64::from(largura) * f64::from(altura) * quantos as f64;
    let pela_memoria = (BYTES_DOS_QUADROS as f64 / bytes.max(1.0)).sqrt();
    pelo_lado.min(pela_memoria).min(1.0)
}

/// O WebP como veio (o canvas decodifica), se não passa do limite.
fn webp_como_esta(caminho: &Path, largura: u32, altura: u32) -> Result<ImagemPronta, String> {
    conferir_o_tamanho(largura, altura)?;
    let tamanho = fs::metadata(caminho).map_err(|erro| erro.to_string())?.len();
    if tamanho > LIMITE_DO_WEBP {
        return Err(format!("WebP grande demais ({tamanho} bytes)"));
    }
    let bytes = fs::read(caminho).map_err(|erro| erro.to_string())?;
    Ok(ImagemPronta {
        bytes,
        largura,
        altura,
        largura_original: largura,
        altura_original: altura,
    })
}

/// A imagem vazia ou maior que o canvas aceita é recusada antes de decodificar.
fn conferir_o_tamanho(largura: u32, altura: u32) -> Result<(), String> {
    if largura == 0 || altura == 0 {
        return Err(format!("imagem vazia ({largura} × {altura})"));
    }
    if largura > LADO_MAXIMO || altura > LADO_MAXIMO || u64::from(largura) * u64::from(altura) > AREA_MAXIMA {
        return Err(format!("imagem grande demais ({largura} × {altura})"));
    }
    Ok(())
}

/// O tamanho de um WebP pelo cabeçalho (`RIFF....WEBP` e o primeiro pedaço: `VP8 `, `VP8L` ou
/// `VP8X`), ou `None` se os bytes não são de um WebP. Precisa dos primeiros 30 bytes.
pub fn tamanho_do_webp(cabeca: &[u8]) -> Option<(u32, u32)> {
    if cabeca.len() < 30 || &cabeca[0..4] != b"RIFF" || &cabeca[8..12] != b"WEBP" {
        return None;
    }
    let u16_em = |i: usize| u32::from(u16::from_le_bytes([cabeca[i], cabeca[i + 1]]));
    let u24_em = |i: usize| u32::from_le_bytes([cabeca[i], cabeca[i + 1], cabeca[i + 2], 0]);
    match &cabeca[12..16] {
        // Com perdas: o código de início 9d 01 2a e os 14 bits de cada lado.
        b"VP8 " if cabeca[23..26] == [0x9d, 0x01, 0x2a] => Some((u16_em(26) & 0x3fff, u16_em(28) & 0x3fff)),
        // Sem perdas: a assinatura 0x2f e os lados menos 1, em 14 bits cada.
        b"VP8L" if cabeca[20] == 0x2f => {
            let bits = u32::from_le_bytes([cabeca[21], cabeca[22], cabeca[23], cabeca[24]]);
            Some(((bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1))
        }
        // Estendido: os lados da tela menos 1, em 24 bits cada.
        b"VP8X" => Some((u24_em(24) + 1, u24_em(27) + 1)),
        _ => None,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, reason = "teste")]
mod testes {
    use super::*;
    use image::{Rgb, RgbImage, Rgba, RgbaImage};

    fn gravar(pasta: &Path, nome: &str, imagem: DynamicImage, formato: ImageFormat) -> std::path::PathBuf {
        let caminho = pasta.join(nome);
        imagem.save_with_format(&caminho, formato).expect("grava a imagem");
        caminho
    }

    fn decodificar(bytes: &[u8]) -> DynamicImage {
        image::load_from_memory(bytes).expect("os bytes prontos abrem")
    }

    #[test]
    fn a_grande_fica_com_o_lado_pedido_e_guarda_o_tamanho_original() {
        let pasta = tempfile::tempdir().unwrap();
        let caminho = gravar(
            pasta.path(),
            "foto.jpg",
            DynamicImage::ImageRgb8(RgbImage::from_pixel(1200, 800, Rgb([200, 30, 30]))),
            ImageFormat::Jpeg,
        );
        let pronta = preparar_a_imagem(&caminho, 600).unwrap();
        assert_eq!((pronta.largura, pronta.altura), (600, 400));
        assert_eq!((pronta.largura_original, pronta.altura_original), (1200, 800));
        let imagem = decodificar(&pronta.bytes);
        assert_eq!((imagem.width(), imagem.height()), (600, 400));
        assert_eq!(&pronta.bytes[0..2], &[0xff, 0xd8], "sem transparência, JPEG");
    }

    #[test]
    fn a_pequena_nao_cresce() {
        let pasta = tempfile::tempdir().unwrap();
        let caminho = gravar(
            pasta.path(),
            "icone.png",
            DynamicImage::ImageRgb8(RgbImage::from_pixel(40, 30, Rgb([0, 0, 255]))),
            ImageFormat::Png,
        );
        let pronta = preparar_a_imagem(&caminho, 640).unwrap();
        assert_eq!((pronta.largura, pronta.altura), (40, 30));
        assert_eq!((pronta.largura_original, pronta.altura_original), (40, 30));
    }

    #[test]
    fn o_jpeg_e_o_png_que_cabem_vao_como_estao() {
        let pasta = tempfile::tempdir().unwrap();
        let jpeg = gravar(
            pasta.path(),
            "foto.jpg",
            DynamicImage::ImageRgb8(RgbImage::from_fn(300, 200, |x, y| Rgb([x as u8, y as u8, 90]))),
            ImageFormat::Jpeg,
        );
        let pronta = preparar_a_imagem(&jpeg, 640).unwrap();
        assert_eq!(pronta.bytes, fs::read(&jpeg).unwrap(), "o JPEG sem outra compressão");
        assert_eq!((pronta.largura, pronta.altura), (300, 200));
        // Maior que o lado pedido: reduzida (e codificada de novo).
        let reduzida = preparar_a_imagem(&jpeg, 150).unwrap();
        assert_eq!((reduzida.largura, reduzida.altura), (150, 100));
        assert_ne!(reduzida.bytes, fs::read(&jpeg).unwrap());
    }

    #[test]
    fn a_transparente_sai_em_png_com_o_alfa() {
        let pasta = tempfile::tempdir().unwrap();
        let caminho = gravar(
            pasta.path(),
            "logo.png",
            DynamicImage::ImageRgba8(RgbaImage::from_pixel(20, 20, Rgba([10, 20, 30, 0]))),
            ImageFormat::Png,
        );
        let pronta = preparar_a_imagem(&caminho, 640).unwrap();
        assert_eq!(&pronta.bytes[1..4], b"PNG");
        assert_eq!(decodificar(&pronta.bytes).to_rgba8().get_pixel(5, 5)[3], 0);
    }

    #[test]
    fn do_gif_animado_fica_o_primeiro_quadro() {
        use image::codecs::gif::GifEncoder;
        use image::{Delay, Frame};
        let pasta = tempfile::tempdir().unwrap();
        let caminho = pasta.path().join("animado.gif");
        {
            let arquivo = fs::File::create(&caminho).unwrap();
            let mut gif = GifEncoder::new(arquivo);
            let quadro = |cor: [u8; 4]| {
                Frame::from_parts(
                    RgbaImage::from_pixel(16, 12, Rgba(cor)),
                    0,
                    0,
                    Delay::from_numer_denom_ms(100, 1),
                )
            };
            gif.encode_frames([quadro([255, 0, 0, 255]), quadro([0, 0, 255, 255])])
                .unwrap();
        }
        let pronta = preparar_a_imagem(&caminho, 640).unwrap();
        assert_eq!((pronta.largura, pronta.altura), (16, 12));
        let pixel = decodificar(&pronta.bytes).to_rgb8().get_pixel(8, 6).0;
        assert!(
            pixel[0] > 200 && pixel[2] < 60,
            "o vermelho do primeiro quadro: {pixel:?}"
        );
    }

    #[test]
    fn o_que_nao_e_imagem_e_recusado() {
        let pasta = tempfile::tempdir().unwrap();
        let caminho = pasta.path().join("texto.png");
        fs::write(&caminho, b"isto nao e uma imagem de verdade, so texto").unwrap();
        assert!(preparar_a_imagem(&caminho, 640).is_err());
        assert!(preparar_a_imagem(&pasta.path().join("nao-existe.png"), 640).is_err());
    }

    #[test]
    fn a_grande_demais_e_recusada_pelo_cabecalho() {
        // Um PNG de 1×1 com o cabeçalho trocado para 20.000 × 20.000: recusado sem decodificar.
        let pasta = tempfile::tempdir().unwrap();
        let caminho = gravar(
            pasta.path(),
            "bomba.png",
            DynamicImage::ImageRgb8(RgbImage::from_pixel(1, 1, Rgb([0, 0, 0]))),
            ImageFormat::Png,
        );
        let mut bytes = fs::read(&caminho).unwrap();
        bytes[16..20].copy_from_slice(&20_000u32.to_be_bytes());
        bytes[20..24].copy_from_slice(&20_000u32.to_be_bytes());
        // O CRC do IHDR (o tipo e os 13 bytes), para o PNG continuar válido.
        let crc = crc32(&bytes[12..29]);
        bytes[29..33].copy_from_slice(&crc.to_be_bytes());
        fs::write(&caminho, bytes).unwrap();
        let erro = preparar_a_imagem(&caminho, 640).unwrap_err();
        assert!(erro.contains("grande demais"), "{erro}");
    }

    #[test]
    fn copiar_o_jpeg_da_os_pixels_inteiros_o_png_deles_e_o_original() {
        let pasta = tempfile::tempdir().unwrap();
        // Maior que o lado do visualizador não importa: a cópia é inteira.
        let caminho = gravar(
            pasta.path(),
            "foto.jpg",
            DynamicImage::ImageRgb8(RgbImage::from_pixel(300, 200, Rgb([200, 30, 30]))),
            ImageFormat::Jpeg,
        );
        let copia = imagem_para_copiar(&caminho).unwrap();
        assert_eq!((copia.imagem.largura, copia.imagem.altura), (300, 200));
        assert_eq!(copia.imagem.rgba.len(), 300 * 200 * 4);
        let pixel = &copia.imagem.rgba[0..4];
        assert!(pixel[0] > 180 && pixel[1] < 60 && pixel[3] == 255, "{pixel:?}");
        assert_eq!(copia.mime, "image/jpeg");
        assert_eq!(copia.original, fs::read(&caminho).unwrap(), "o arquivo como veio");
        assert_eq!(&copia.png[1..4], b"PNG");
        let png = decodificar(&copia.png).to_rgba8();
        assert_eq!(png.as_raw(), &copia.imagem.rgba, "o PNG tem os mesmos pixels");
    }

    #[test]
    fn copiar_o_png_que_nao_gira_leva_o_arquivo_como_esta_com_a_transparencia() {
        let pasta = tempfile::tempdir().unwrap();
        let caminho = gravar(
            pasta.path(),
            "logo.png",
            DynamicImage::ImageRgba8(RgbaImage::from_fn(8, 4, |x, _| Rgba([10, 20, 30, (x * 30) as u8]))),
            ImageFormat::Png,
        );
        let copia = imagem_para_copiar(&caminho).unwrap();
        assert_eq!(copia.mime, "image/png");
        assert_eq!(copia.png, fs::read(&caminho).unwrap());
        assert_eq!(copia.original, copia.png);
        assert_eq!(
            &copia.imagem.rgba[0..8],
            &[10, 20, 30, 0, 10, 20, 30, 30],
            "o alfa como veio"
        );
    }

    #[test]
    fn copiar_o_gif_da_o_primeiro_quadro_e_o_gif_inteiro() {
        use image::codecs::gif::GifEncoder;
        use image::{Delay, Frame};
        let pasta = tempfile::tempdir().unwrap();
        let caminho = pasta.path().join("animado.gif");
        {
            let arquivo = fs::File::create(&caminho).unwrap();
            let mut gif = GifEncoder::new(arquivo);
            let quadro = |cor: [u8; 4]| {
                Frame::from_parts(
                    RgbaImage::from_pixel(6, 4, Rgba(cor)),
                    0,
                    0,
                    Delay::from_numer_denom_ms(100, 1),
                )
            };
            gif.encode_frames([quadro([255, 0, 0, 255]), quadro([0, 0, 255, 255])])
                .unwrap();
        }
        let copia = imagem_para_copiar(&caminho).unwrap();
        assert_eq!(copia.mime, "image/gif");
        assert_eq!(
            copia.original,
            fs::read(&caminho).unwrap(),
            "os dois quadros vão no HTML"
        );
        assert_eq!((copia.imagem.largura, copia.imagem.altura), (6, 4));
        let pixel = &copia.imagem.rgba[0..4];
        assert!(
            pixel[0] > 200 && pixel[2] < 60,
            "o vermelho do primeiro quadro: {pixel:?}"
        );
        assert_eq!(decodificar(&copia.png).to_rgba8().as_raw(), &copia.imagem.rgba);
    }

    #[test]
    fn copiar_gira_pela_orientacao_do_exif() {
        let pasta = tempfile::tempdir().unwrap();
        let sem_exif = gravar(
            pasta.path(),
            "deitada.jpg",
            DynamicImage::ImageRgb8(RgbImage::from_pixel(30, 20, Rgb([20, 160, 40]))),
            ImageFormat::Jpeg,
        );
        // O EXIF com a orientação 6 (girar 90° no sentido do relógio), logo depois do SOI.
        let mut tiff = b"II*\0".to_vec();
        tiff.extend_from_slice(&8u32.to_le_bytes());
        tiff.extend_from_slice(&1u16.to_le_bytes());
        tiff.extend_from_slice(&0x0112u16.to_le_bytes());
        tiff.extend_from_slice(&3u16.to_le_bytes());
        tiff.extend_from_slice(&1u32.to_le_bytes());
        tiff.extend_from_slice(&[6, 0, 0, 0]);
        tiff.extend_from_slice(&0u32.to_le_bytes());
        let mut app1 = b"Exif\0\0".to_vec();
        app1.extend_from_slice(&tiff);
        let jpeg = fs::read(&sem_exif).unwrap();
        let mut com_exif = jpeg[..2].to_vec();
        com_exif.extend_from_slice(&[0xff, 0xe1]);
        com_exif.extend_from_slice(&u16::try_from(app1.len() + 2).unwrap().to_be_bytes());
        com_exif.extend_from_slice(&app1);
        com_exif.extend_from_slice(&jpeg[2..]);
        let caminho = pasta.path().join("em-pe.jpg");
        fs::write(&caminho, &com_exif).unwrap();

        let copia = imagem_para_copiar(&caminho).unwrap();
        assert_eq!((copia.imagem.largura, copia.imagem.altura), (20, 30), "girada");
        let png = decodificar(&copia.png);
        assert_eq!((png.width(), png.height()), (20, 30), "o PNG também");
        assert_eq!(copia.original, com_exif, "o original fica como veio");
    }

    #[test]
    fn o_webp_o_que_nao_e_imagem_e_a_grande_demais_nao_copiam() {
        let pasta = tempfile::tempdir().unwrap();
        let webp = pasta.path().join("figura.webp");
        let bits: u32 = (30 - 1) | ((20 - 1) << 14);
        let mut vp8l = vec![0x2f];
        vp8l.extend_from_slice(&bits.to_le_bytes());
        fs::write(&webp, cabeca_webp(b"VP8L", &vp8l)).unwrap();
        assert!(imagem_para_copiar(&webp).unwrap_err().contains("WebP"));
        let texto = pasta.path().join("texto.png");
        fs::write(&texto, b"isto nao e uma imagem de verdade, so um texto comprido").unwrap();
        assert!(imagem_para_copiar(&texto).is_err());
        assert!(imagem_para_copiar(&pasta.path().join("nao-existe.png")).is_err());
        // 9000 × 8000 cabe no canvas (72 megapixels), mas passa do limite da cópia: recusado pelo
        // cabeçalho, sem decodificar.
        let grande = gravar(
            pasta.path(),
            "grande.png",
            DynamicImage::ImageRgb8(RgbImage::from_pixel(1, 1, Rgb([0, 0, 0]))),
            ImageFormat::Png,
        );
        let mut bytes = fs::read(&grande).unwrap();
        bytes[16..20].copy_from_slice(&9_000u32.to_be_bytes());
        bytes[20..24].copy_from_slice(&8_000u32.to_be_bytes());
        let crc = crc32(&bytes[12..29]);
        bytes[29..33].copy_from_slice(&crc.to_be_bytes());
        fs::write(&grande, bytes).unwrap();
        let erro = imagem_para_copiar(&grande).unwrap_err();
        assert!(erro.contains("grande demais para copiar"), "{erro}");
    }

    /// O CRC-32 do PNG (o da ISO 3309).
    fn crc32(bytes: &[u8]) -> u32 {
        let mut crc = 0xffff_ffffu32;
        for &b in bytes {
            crc ^= u32::from(b);
            for _ in 0..8 {
                crc = if crc & 1 == 1 {
                    (crc >> 1) ^ 0xedb8_8320
                } else {
                    crc >> 1
                };
            }
        }
        !crc
    }

    /// O cabeçalho de um WebP: `RIFF`, o tamanho, `WEBP` e o primeiro pedaço.
    fn cabeca_webp(pedaco: &[u8; 4], dados: &[u8]) -> Vec<u8> {
        let mut bytes = b"RIFF\0\0\0\0WEBP".to_vec();
        bytes.extend_from_slice(pedaco);
        bytes.extend_from_slice(&[0, 0, 0, 0]);
        bytes.extend_from_slice(dados);
        bytes.resize(40, 0);
        bytes
    }

    #[test]
    fn o_tamanho_do_webp_sai_do_cabecalho_nos_tres_jeitos() {
        // Com perdas (VP8): 3 bytes do quadro, o código de início e 14 bits de cada lado.
        let mut vp8 = vec![0, 0, 0, 0x9d, 0x01, 0x2a];
        vp8.extend_from_slice(&640u16.to_le_bytes());
        vp8.extend_from_slice(&(480u16 | 0xc000).to_le_bytes());
        assert_eq!(tamanho_do_webp(&cabeca_webp(b"VP8 ", &vp8)), Some((640, 480)));
        // Sem perdas (VP8L): a assinatura e os lados menos 1.
        let bits: u32 = (100 - 1) | ((50 - 1) << 14);
        let mut vp8l = vec![0x2f];
        vp8l.extend_from_slice(&bits.to_le_bytes());
        assert_eq!(tamanho_do_webp(&cabeca_webp(b"VP8L", &vp8l)), Some((100, 50)));
        // Estendido (VP8X): 4 bytes de marcas e os lados menos 1 em 24 bits.
        let mut vp8x = vec![0, 0, 0, 0];
        vp8x.extend_from_slice(&[0xff, 0x0f, 0x00]);
        vp8x.extend_from_slice(&[0x1f, 0x00, 0x00]);
        assert_eq!(tamanho_do_webp(&cabeca_webp(b"VP8X", &vp8x)), Some((4096, 32)));
        assert_eq!(tamanho_do_webp(b"RIFF\0\0\0\0WAVEfmt "), None);
        assert_eq!(tamanho_do_webp(b"curto"), None);
    }

    #[test]
    fn o_webp_vai_como_esta_com_o_tamanho_do_cabecalho() {
        let pasta = tempfile::tempdir().unwrap();
        let caminho = pasta.path().join("figura.webp");
        let bits: u32 = (300 - 1) | ((200 - 1) << 14);
        let mut vp8l = vec![0x2f];
        vp8l.extend_from_slice(&bits.to_le_bytes());
        let bytes = cabeca_webp(b"VP8L", &vp8l);
        fs::write(&caminho, &bytes).unwrap();
        let pronta = preparar_a_imagem(&caminho, 64).unwrap();
        assert_eq!(pronta.bytes, bytes, "o canvas decodifica o WebP");
        assert_eq!((pronta.largura, pronta.altura), (300, 200));
        assert_eq!((pronta.largura_original, pronta.altura_original), (300, 200));
    }

    /// Um GIF de `lado` × `lado` com um quadro de cada cor, cada um com a sua espera.
    fn gif(pasta: &Path, nome: &str, lado: u32, quadros: &[([u8; 4], u32)]) -> std::path::PathBuf {
        use image::codecs::gif::{GifEncoder, Repeat};
        use image::{Delay, Frame};
        let caminho = pasta.join(nome);
        let arquivo = fs::File::create(&caminho).unwrap();
        let mut codificador = GifEncoder::new(arquivo);
        codificador.set_repeat(Repeat::Infinite).unwrap();
        for &(cor, espera) in quadros {
            let buffer = RgbaImage::from_pixel(lado, lado, Rgba(cor));
            codificador
                .encode_frame(Frame::from_parts(buffer, 0, 0, Delay::from_numer_denom_ms(espera, 1)))
                .unwrap();
        }
        drop(codificador);
        caminho
    }

    #[test]
    fn o_gif_animado_da_os_quadros_com_as_esperas_e_o_parado_nao() {
        let pasta = tempfile::tempdir().unwrap();
        let animado = gif(
            pasta.path(),
            "pisca.gif",
            40,
            &[([255, 0, 0, 255], 200), ([0, 0, 255, 255], 0), ([0, 255, 0, 255], 500)],
        );
        let quadros = quadros_do_gif(&animado, 4096).unwrap().expect("animado");
        assert_eq!((quadros.largura, quadros.altura), (40, 40));
        let esperas: Vec<u32> = quadros.quadros.iter().map(|q| q.espera_ms).collect();
        assert_eq!(
            esperas,
            vec![200, ESPERA_PADRAO_MS, 500],
            "o 0 vira 100 ms, como no navegador"
        );
        let cor = |q: &QuadroDoGif| [q.rgba[0], q.rgba[1], q.rgba[2]];
        assert_eq!(cor(&quadros.quadros[0]), [255, 0, 0]);
        assert_eq!(cor(&quadros.quadros[1]), [0, 0, 255]);
        assert_eq!(quadros.quadros[1].rgba.len(), 40 * 40 * 4);
        // O lado pedido reduz os quadros; a imagem parada continua a do primeiro quadro.
        let menor = quadros_do_gif(&animado, 20).unwrap().expect("animado");
        assert_eq!(
            (menor.largura, menor.altura, menor.quadros[0].rgba.len()),
            (20, 20, 20 * 20 * 4)
        );
        let pronta = preparar_a_imagem(&animado, 4096).unwrap();
        assert_eq!((pronta.largura_original, pronta.altura_original), (40, 40));
        // O GIF de um quadro e o que não é GIF ficam parados.
        let parado = gif(pasta.path(), "parado.gif", 10, &[([9, 9, 9, 255], 100)]);
        assert_eq!(quadros_do_gif(&parado, 4096).unwrap(), None);
        let png = gravar(
            pasta.path(),
            "foto.png",
            DynamicImage::ImageRgba8(RgbaImage::from_pixel(4, 4, Rgba([1, 2, 3, 255]))),
            ImageFormat::Png,
        );
        assert_eq!(quadros_do_gif(&png, 4096).unwrap(), None);
    }

    #[test]
    fn o_gif_comprido_sai_menor_para_caber_na_memoria() {
        // 1000 × 1000 em 100 quadros: 400 MB em RGBA; cabe em 64 MB com 0,4 do lado.
        let escala = escala_dos_quadros(1000, 1000, 100, 4096);
        let bytes = 4.0 * (1000.0 * escala).powi(2) * 100.0;
        assert!(bytes <= BYTES_DOS_QUADROS as f64 + 1.0 && escala > 0.39, "{escala}");
        assert_eq!(escala_dos_quadros(100, 50, 10, 4096), 1.0, "o pequeno fica como é");
        assert_eq!(escala_dos_quadros(2000, 1000, 2, 500), 0.25, "o lado pedido");
    }
}
