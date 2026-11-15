//! O `ReprodutorVideo` (TODO 4.11, FC-408, ANX-05; ≈ K `core/media` `ReprodutorVideo.kt`; W
//! `PlayerVideo.vue` e a prévia do `MessageContent.vue`): o vídeo das mensagens, sobre o
//! `aylis-media`.
//!
//! - **O primeiro quadro** ([`ReprodutorVideo::primeiro_quadro`]) vai na bolha (o `url#t=0.1` do
//!   web): o decodificador do sistema abre o arquivo do cache, entrega o primeiro quadro, pedido no
//!   tamanho da miniatura ([`tamanho_da_miniatura`], sem aumentar), e fecha. O Media Foundation sem
//!   a placa de vídeo não reduz (IR-58): o que vem maior é reduzido pelos pixels
//!   ([`reduzir_os_pixels`]). Sem som: a trilha de áudio nem é aberta. Lê o disco e decodifica:
//!   fora da thread da tela.
//! - **A reprodução** é do `VideoPlayer` do Aylis, no visualizador do app: o MP4 com H.264 (e o
//!   AAC) pelo Media Foundation, que vem com o Windows. O visualizador confere antes, pelo mesmo
//!   primeiro quadro, se o vídeo abre: o que não abre ganha o aviso claro no lugar do player.
//! - **O WebM** da câmera do web (VP9 com Opus, IR-07) depende das extensões de vídeo do Windows
//!   (as "Extensões de Vídeo VP9" da Microsoft Store): sem elas, o [`ErroDoVideo::SemCodec`], e a
//!   tela diz o que falta ([`FormatoDoVideo::depende_de_codec_instalado`]).
//! - **Quem decodifica** é a fábrica do `aylis-media`: as registradas (os testes registram a
//!   [`crate::VideoFalso`], que não abre nada do sistema nem toca som) e depois a do sistema
//!   ([`aylis_media::open_video`]); ou uma fábrica só, a de [`ReprodutorVideo::com_a_fabrica`].
//!
//! O erro do decodificador vem como texto livre, sem tipo (o codec que falta e o arquivo estragado
//! dão o mesmo `Err(String)`; IR-58): o tipo do aviso sai do formato, e o texto do sistema não vai
//! para a tela nem para o registro.

use std::fmt;
use std::path::Path;
use std::sync::Arc;

use aylis_media::{Frame, MediaSource, VideoDecoder, VideoDecoderFactory, open_video};

/// Quantos quadros vazios (sem imagem) o primeiro quadro espera antes de desistir (o
/// decodificador que entrega um quadro de áudio ou de cabeçalho antes do primeiro de verdade).
const TENTATIVAS_DO_PRIMEIRO_QUADRO: usize = 8;

/// O formato do vídeo pela extensão: o contêiner e o codec que costuma vir nele.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatoDoVideo {
    /// O MP4 (e o `mov`, o `m4v`) com H.264: o Media Foundation do Windows toca sem nada a mais.
    Mp4,
    /// O WebM (e o `mkv`): o VP9 e o Opus da câmera do web, que dependem das extensões do Windows.
    WebM,
    /// O resto (o `ogg` com Theora, o que vier sem extensão): também depende do que há instalado.
    Outro,
}

impl FormatoDoVideo {
    /// O formato da `extensao` (sem o ponto, de qualquer caixa).
    pub fn da_extensao(extensao: &str) -> Self {
        match extensao.trim().trim_start_matches('.').to_lowercase().as_str() {
            "mp4" | "m4v" | "mov" => Self::Mp4,
            "webm" | "mkv" => Self::WebM,
            _ => Self::Outro,
        }
    }

    /// O vídeo deste formato só toca com um codec que o Windows não traz de fábrica (o VP9 do WebM
    /// vem da Microsoft Store): o que não abre é o codec que falta, e a tela diz isso.
    pub fn depende_de_codec_instalado(self) -> bool {
        !matches!(self, Self::Mp4)
    }
}

/// O vídeo não abriu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroDoVideo {
    /// O formato depende de um codec que este computador não tem (o WebM/VP9 sem as extensões de
    /// vídeo do Windows): o aviso claro.
    SemCodec(FormatoDoVideo),
    /// O arquivo não abriu como vídeo (estragado, ou não é vídeo), num formato que o Windows toca.
    NaoAbriu,
}

impl fmt::Display for ErroDoVideo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SemCodec(formato) => write!(f, "sem o codec do vídeo ({formato:?})"),
            Self::NaoAbriu => f.write_str("o vídeo não abriu"),
        }
    }
}

impl std::error::Error for ErroDoVideo {}

/// O primeiro quadro de um vídeo: a imagem e as medidas do vídeo.
#[derive(Debug, Clone)]
pub struct PrimeiroQuadro {
    /// O quadro, com os pixels na CPU: no tamanho da [`miniatura`](Self::miniatura) quando o
    /// decodificador reduz (o falso; o Media Foundation só reduz com a placa de vídeo, que aqui não
    /// há: sem ela, o quadro vem no tamanho do vídeo, IR-58, e quem o mostra reduz os pixels com
    /// [`reduzir_os_pixels`], ver [`precisa_reduzir`](Self::precisa_reduzir)).
    pub quadro: Frame,
    /// A largura e a altura do vídeo (as originais, para a proporção na bolha).
    pub largura: u32,
    pub altura: u32,
    /// O tamanho pedido ([`tamanho_da_miniatura`] do vídeo no lado pedido).
    pub miniatura: (u32, u32),
    /// A duração, em segundos, se o arquivo diz.
    pub duracao: Option<f64>,
}

impl PrimeiroQuadro {
    /// O tamanho do quadro entregue.
    pub fn tamanho_do_quadro(&self) -> (u32, u32) {
        self.quadro
            .size()
            .map_or((0, 0), |s| (s.width.round() as u32, s.height.round() as u32))
    }

    /// O quadro veio maior que a miniatura (o decodificador não reduziu).
    pub fn precisa_reduzir(&self) -> bool {
        let (largura, altura) = self.tamanho_do_quadro();
        self.miniatura.0 > 0 && self.miniatura.1 > 0 && (largura > self.miniatura.0 || altura > self.miniatura.1)
    }
}

/// Os `pixels` (4 bytes por pixel, linha a linha, em qualquer ordem de cor: RGBA ou BGRA) de uma
/// imagem `de` reduzidos `para` um tamanho menor, pela média de cada bloco (a miniatura nítida o
/// bastante para a bolha, sem dependência nova). `None` se os pixels não batem com o tamanho, ou se
/// `para` é vazio ou maior que `de`.
pub fn reduzir_os_pixels(pixels: &[u8], de: (u32, u32), para: (u32, u32)) -> Option<Vec<u8>> {
    let (largura, altura) = (de.0 as usize, de.1 as usize);
    let (nova_largura, nova_altura) = (para.0 as usize, para.1 as usize);
    if nova_largura == 0 || nova_altura == 0 || nova_largura > largura || nova_altura > altura {
        return None;
    }
    if pixels.len() != largura.checked_mul(altura)?.checked_mul(4)? {
        return None;
    }
    // O começo de cada bloco (o fim é o começo do próximo; ao menos um pixel).
    let blocos = |de: usize, para: usize| -> Vec<(usize, usize)> {
        (0..para)
            .map(|i| {
                let inicio = i * de / para;
                (inicio, ((i + 1) * de / para).max(inicio + 1))
            })
            .collect()
    };
    let colunas = blocos(largura, nova_largura);
    let linhas = blocos(altura, nova_altura);
    let mut saida = Vec::with_capacity(nova_largura * nova_altura * 4);
    for &(y0, y1) in &linhas {
        for &(x0, x1) in &colunas {
            let mut soma = [0u32; 4];
            for y in y0..y1 {
                let linha = &pixels[(y * largura + x0) * 4..(y * largura + x1) * 4];
                for pixel in linha.as_chunks::<4>().0 {
                    for (s, p) in soma.iter_mut().zip(pixel) {
                        *s += u32::from(*p);
                    }
                }
            }
            let quantos = ((y1 - y0) * (x1 - x0)) as u32;
            // A média de bytes cabe num byte.
            saida.extend(soma.map(|s| ((s + quantos / 2) / quantos) as u8));
        }
    }
    Some(saida)
}

/// O tamanho em que o quadro de um vídeo `largura` × `altura` cabe num quadrado de `lado`, na
/// proporção, sem aumentar, em números pares (o conversor de cor do Media Foundation pede).
pub fn tamanho_da_miniatura(largura: u32, altura: u32, lado: u32) -> (u32, u32) {
    if largura == 0 || altura == 0 || lado == 0 {
        return (0, 0);
    }
    let escala = (f64::from(lado) / f64::from(largura.max(altura))).min(1.0);
    let par = |v: f64| ((v / 2.0).round() as u32 * 2).max(2);
    (par(f64::from(largura) * escala), par(f64::from(altura) * escala))
}

/// O vídeo das mensagens (ver o módulo). Clonar é barato.
#[derive(Clone, Default)]
pub struct ReprodutorVideo {
    /// A fábrica única (os testes do crate); `None`: as do `aylis-media` (as registradas e a do
    /// sistema).
    fabrica: Option<Arc<dyn VideoDecoderFactory>>,
}

impl fmt::Debug for ReprodutorVideo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ReprodutorVideo")
            .field("fabrica", &self.fabrica.as_ref().map(|f| f.name().to_owned()))
            .finish()
    }
}

impl ReprodutorVideo {
    /// O do app: as fábricas do `aylis-media` (no Windows, o Media Foundation; nos testes, a
    /// [`crate::VideoFalso`] registrada antes).
    pub fn do_sistema() -> Self {
        Self::default()
    }

    /// Só com a `fabrica` (sem a do sistema).
    pub fn com_a_fabrica(fabrica: Arc<dyn VideoDecoderFactory>) -> Self {
        Self { fabrica: Some(fabrica) }
    }

    /// Abre o `arquivo` (da `extensao`, sem o ponto: a cópia com o nome tem a extensão certa) e
    /// entrega o primeiro quadro, no tamanho que cabe num quadrado de `lado`. Lê o disco e
    /// decodifica: fora da thread da tela.
    pub fn primeiro_quadro(&self, arquivo: &Path, extensao: &str, lado: u32) -> Result<PrimeiroQuadro, ErroDoVideo> {
        let formato = FormatoDoVideo::da_extensao(extensao);
        let erro = || {
            if formato.depende_de_codec_instalado() {
                ErroDoVideo::SemCodec(formato)
            } else {
                ErroDoVideo::NaoAbriu
            }
        };
        let fonte = MediaSource::File(arquivo.to_path_buf());
        let mut decodificador = self.abrir(&fonte).map_err(|_| erro())?;
        // O do sistema só lê o arquivo no primeiro uso (o `info` vem vazio antes): a busca ao
        // começo o abre, e o primeiro quadro é mesmo o do começo.
        decodificador.seek(0.0);
        let mut info = decodificador.info();
        let miniatura = tamanho_da_miniatura(info.width, info.height, lado);
        if miniatura.0 > 0 && miniatura.1 > 0 {
            decodificador.set_output_size(miniatura.0, miniatura.1);
        }
        for _ in 0..TENTATIVAS_DO_PRIMEIRO_QUADRO {
            let Some(quadro) = decodificador.next_frame() else {
                break;
            };
            // O quadro na placa (só com um `GpuDevice`, que aqui não há) desce para a CPU.
            let Some(imagem) = quadro.to_image() else {
                continue;
            };
            let quadro = Frame {
                time: quadro.time,
                image: imagem,
                gpu: None,
            };
            if quadro.size().is_none_or(|s| s.width < 1.0 || s.height < 1.0) {
                continue;
            }
            if info.width == 0 || info.height == 0 {
                info = decodificador.info();
            }
            let (largura, altura) = if info.width > 0 && info.height > 0 {
                (info.width, info.height)
            } else {
                quadro
                    .size()
                    .map_or((0, 0), |s| (s.width.round() as u32, s.height.round() as u32))
            };
            return Ok(PrimeiroQuadro {
                quadro,
                largura,
                altura,
                miniatura: tamanho_da_miniatura(largura, altura, lado),
                duracao: info.duration.filter(|d| d.is_finite() && *d > 0.0),
            });
        }
        Err(erro())
    }

    fn abrir(&self, fonte: &MediaSource) -> Result<Box<dyn VideoDecoder>, String> {
        match &self.fabrica {
            Some(fabrica) => fabrica.open(fonte),
            None => open_video(fonte),
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_formato_sai_da_extensao_e_so_o_mp4_vem_com_o_windows() {
        for (extensao, formato) in [
            ("mp4", FormatoDoVideo::Mp4),
            ("MOV", FormatoDoVideo::Mp4),
            (".m4v", FormatoDoVideo::Mp4),
            ("webm", FormatoDoVideo::WebM),
            ("mkv", FormatoDoVideo::WebM),
            ("ogg", FormatoDoVideo::Outro),
            ("", FormatoDoVideo::Outro),
        ] {
            assert_eq!(FormatoDoVideo::da_extensao(extensao), formato, "{extensao}");
        }
        assert!(!FormatoDoVideo::Mp4.depende_de_codec_instalado());
        assert!(FormatoDoVideo::WebM.depende_de_codec_instalado());
        assert!(FormatoDoVideo::Outro.depende_de_codec_instalado());
    }

    #[test]
    fn a_miniatura_cabe_no_lado_na_proporcao_sem_aumentar_e_par() {
        assert_eq!(tamanho_da_miniatura(1920, 1080, 640), (640, 360));
        assert_eq!(tamanho_da_miniatura(1080, 1920, 640), (360, 640));
        assert_eq!(tamanho_da_miniatura(320, 240, 640), (320, 240), "sem aumentar");
        assert_eq!(tamanho_da_miniatura(1001, 333, 500), (500, 166), "par");
        assert_eq!(tamanho_da_miniatura(0, 100, 640), (0, 0));
        assert_eq!(tamanho_da_miniatura(100, 100, 0), (0, 0));
    }

    #[test]
    fn os_pixels_reduzidos_sao_a_media_de_cada_bloco() {
        // 4 × 2: a metade esquerda preta e a direita branca, com a segunda linha mais clara.
        let mut pixels = Vec::new();
        for y in 0..2u8 {
            for x in 0..4u8 {
                let v = if x < 2 { 10 * y } else { 200 + 10 * y };
                pixels.extend_from_slice(&[v, v, v, 255]);
            }
        }
        assert_eq!(
            reduzir_os_pixels(&pixels, (4, 2), (2, 1)),
            Some(vec![5, 5, 5, 255, 205, 205, 205, 255])
        );
        assert_eq!(
            reduzir_os_pixels(&pixels, (4, 2), (4, 2)),
            Some(pixels.clone()),
            "do mesmo tamanho"
        );
        // 3 → 2 colunas: blocos de 1 e de 2 pixels.
        let linha = [0, 0, 0, 0, 30, 30, 30, 30, 90, 90, 90, 90];
        assert_eq!(
            reduzir_os_pixels(&linha, (3, 1), (2, 1)),
            Some(vec![0, 0, 0, 0, 60, 60, 60, 60])
        );
        // A média arredonda (0 e 1 dão 1, não 0).
        assert_eq!(
            reduzir_os_pixels(&[0, 0, 0, 0, 1, 1, 1, 1], (2, 1), (1, 1)),
            Some(vec![1, 1, 1, 1])
        );
        assert_eq!(reduzir_os_pixels(&pixels, (4, 2), (8, 4)), None, "não aumenta");
        assert_eq!(reduzir_os_pixels(&pixels, (4, 2), (0, 1)), None);
        assert_eq!(reduzir_os_pixels(&pixels[..12], (4, 2), (2, 1)), None, "faltam pixels");
    }

    #[test]
    fn o_erro_nao_leva_o_texto_do_sistema() {
        assert_eq!(
            ErroDoVideo::SemCodec(FormatoDoVideo::WebM).to_string(),
            "sem o codec do vídeo (WebM)"
        );
        assert_eq!(ErroDoVideo::NaoAbriu.to_string(), "o vídeo não abriu");
    }
}
