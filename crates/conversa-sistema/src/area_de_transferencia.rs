//! A área de transferência para o colar do campo de mensagem (TODO 4.15, FC-412, ENV-11; W
//! `MessageInput.vue`, o `aoColarNoChat`): os arquivos copiados no Explorer (`CF_HDROP`), a imagem
//! (`CF_DIBV5`, senão `CF_DIB`: a captura de tela do Win+Shift+S, a imagem copiada de um programa)
//! e o texto (`CF_UNICODETEXT`). É o contorno da IR-04 no app: o `ClipboardService` do Aylis só lê
//! texto.
//!
//! - **A ordem** ([`AreaDeTransferencia::ler`]): os arquivos, como no web; depois o texto; a imagem
//!   só quando não há texto. O Excel e o Word põem também uma figura do que foi copiado (o
//!   `CF_BITMAP`, de onde o Windows tira o `CF_DIB`), e quem copia células ou um parágrafo quer o
//!   texto; a captura de tela e a imagem copiada não trazem texto.
//! - **Grava só a imagem** ([`AreaDeTransferencia::copiar_imagem`]): o "Copiar imagem (Ctrl+C)"
//!   do visualizador (TODO 4.7), pelo [`copiar_imagem`](crate::copiar_imagem). O "Copiar" do texto
//!   do campo e da bolha é o do Aylis.
//! - **A imagem** sai em RGBA, de cima para baixo ([`imagem_do_dib`], sem o sistema: o teste
//!   monta os bytes): 1, 4, 8, 16, 24 e 32 bits, com as máscaras (`BI_BITFIELDS`) e o alfa da
//!   `BITMAPV5HEADER`. O alfa todo zerado (o "reservado" do `BI_RGB`) é opaco. Comprimida (JPEG,
//!   PNG, RLE) não sai, nem a maior que [`PIXELS_NO_MAXIMO`].
//!
//! Lê o sistema e pode esperar outro programa soltar a área (até ~50 ms): fora da thread da tela.

use std::path::PathBuf;
use std::sync::Arc;

use conversa_modelo::sistema::{ImagemColada, ImagemParaCopiar};

/// A maior imagem colada: 64 megapixels (8K por 8K), 256 MB em RGBA.
pub const PIXELS_NO_MAXIMO: u64 = 64 * 1024 * 1024;

/// O que há para colar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Colado {
    /// Os arquivos copiados no Explorer, na ordem.
    Arquivos(Vec<PathBuf>),
    /// A imagem (a captura de tela).
    Imagem(ImagemColada),
    /// O texto, sem formatação.
    Texto(String),
    /// Nada que o campo cole.
    Nada,
}

/// A área de transferência do sistema (no app, a do Windows; nos testes, a falsa do
/// `conversa-testes`).
pub trait AreaDeTransferencia: Send + Sync {
    /// O que há para colar, na ordem do módulo. Lê o sistema: fora da thread da tela.
    fn ler(&self) -> Colado;

    /// Há algo que o campo cola (só os formatos, sem ler o conteúdo): o "Colar" do menu do campo
    /// habilitado.
    fn tem_algo(&self) -> bool;

    /// Põe a `imagem` na área (o que estava lá sai): o "Copiar imagem (Ctrl+C)" do visualizador.
    /// Escreve no sistema e pode esperar outro programa soltar a área: fora da thread da tela.
    /// O erro diz o porquê, sem o conteúdo.
    fn copiar_imagem(&self, imagem: &ImagemParaCopiar) -> Result<(), String>;
}

/// A do sistema (`None` fora do Windows, por enquanto).
pub fn do_sistema() -> Option<Arc<dyn AreaDeTransferencia>> {
    #[cfg(windows)]
    {
        Some(Arc::new(imp::AreaDoWindows))
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// `BI_RGB`: sem compressão.
const BI_RGB: u32 = 0;
/// `BI_BITFIELDS`: as máscaras de cor dizem onde está cada canal.
const BI_BITFIELDS: u32 = 3;
/// `BI_ALPHABITFIELDS`: as máscaras com a do alfa.
const BI_ALPHABITFIELDS: u32 = 6;
/// O `BITMAPINFOHEADER`, o menor cabeçalho.
const CABECALHO_MINIMO: usize = 40;
/// A partir deste tamanho (o `BITMAPV2INFOHEADER`), as máscaras de cor estão no cabeçalho.
const CABECALHO_COM_MASCARAS: usize = 52;
/// A partir deste (o `BITMAPV3INFOHEADER`), a do alfa também.
const CABECALHO_COM_ALFA: usize = 56;

fn u16_em(bytes: &[u8], em: usize) -> Option<u16> {
    Some(u16::from_le_bytes(bytes.get(em..em + 2)?.try_into().ok()?))
}

fn u32_em(bytes: &[u8], em: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(em..em + 4)?.try_into().ok()?))
}

fn i32_em(bytes: &[u8], em: usize) -> Option<i32> {
    Some(i32::from_le_bytes(bytes.get(em..em + 4)?.try_into().ok()?))
}

/// O canal da `mascara` em `valor`, em 8 bits.
fn canal(valor: u32, mascara: u32) -> u8 {
    if mascara == 0 {
        return 0;
    }
    let deslocamento = mascara.trailing_zeros();
    let bits = (mascara >> deslocamento).count_ones();
    let bruto = (valor & mascara) >> deslocamento;
    if bits >= 8 {
        // Os 8 bits de cima.
        u8::try_from(bruto >> (bits - 8)).unwrap_or(u8::MAX)
    } else {
        let maximo = (1_u32 << bits) - 1;
        u8::try_from((bruto * 255 + maximo / 2) / maximo).unwrap_or(u8::MAX)
    }
}

/// As máscaras de cor (vermelho, verde, azul, alfa) e quantos bytes elas ocupam depois do
/// cabeçalho.
struct Mascaras {
    cores: [u32; 4],
    depois_do_cabecalho: usize,
}

fn mascaras(dib: &[u8], cabecalho: usize, compressao: u32, bits: u16) -> Option<Mascaras> {
    if compressao == BI_RGB {
        let cores = match bits {
            16 => [0x7C00, 0x03E0, 0x001F, 0],
            _ => [0x00FF_0000, 0x0000_FF00, 0x0000_00FF, 0],
        };
        return Some(Mascaras {
            cores,
            depois_do_cabecalho: 0,
        });
    }
    if !matches!(compressao, BI_BITFIELDS | BI_ALPHABITFIELDS) || !matches!(bits, 16 | 32) {
        // A comprimida (RLE, JPEG, PNG) não sai.
        return None;
    }
    let com_alfa = compressao == BI_ALPHABITFIELDS;
    if cabecalho >= CABECALHO_COM_MASCARAS {
        let alfa = if cabecalho >= CABECALHO_COM_ALFA {
            u32_em(dib, 52)?
        } else {
            0
        };
        return Some(Mascaras {
            cores: [u32_em(dib, 40)?, u32_em(dib, 44)?, u32_em(dib, 48)?, alfa],
            depois_do_cabecalho: 0,
        });
    }
    // O `BITMAPINFOHEADER`: as máscaras vêm logo depois dele.
    let alfa = if com_alfa { u32_em(dib, cabecalho + 12)? } else { 0 };
    Some(Mascaras {
        cores: [
            u32_em(dib, cabecalho)?,
            u32_em(dib, cabecalho + 4)?,
            u32_em(dib, cabecalho + 8)?,
            alfa,
        ],
        depois_do_cabecalho: if com_alfa { 16 } else { 12 },
    })
}

/// A imagem de um DIB do Windows (o conteúdo do `CF_DIB` ou do `CF_DIBV5`: o cabeçalho, as máscaras
/// ou a paleta e os pixels), em RGBA de cima para baixo. `None`: o DIB estragado, comprimido, de um
/// formato que não sai ou maior que [`PIXELS_NO_MAXIMO`].
pub fn imagem_do_dib(dib: &[u8]) -> Option<ImagemColada> {
    let cabecalho = usize::try_from(u32_em(dib, 0)?).ok()?;
    if cabecalho < CABECALHO_MINIMO || cabecalho > dib.len() {
        return None;
    }
    let largura = u32::try_from(i32_em(dib, 4)?).ok().filter(|&l| l > 0)?;
    let altura_bruta = i32_em(dib, 8)?;
    let altura = altura_bruta.unsigned_abs();
    // Altura positiva: a primeira linha guardada é a de baixo.
    let de_baixo_para_cima = altura_bruta > 0;
    let bits = u16_em(dib, 14)?;
    let compressao = u32_em(dib, 16)?;
    let cores_usadas = u32_em(dib, 32)?;
    if altura == 0 || u64::from(largura) * u64::from(altura) > PIXELS_NO_MAXIMO {
        return None;
    }
    if !matches!(bits, 1 | 4 | 8 | 16 | 24 | 32) {
        return None;
    }
    let paletada = bits <= 8;
    let (mascaras, paleta_em) = if paletada {
        if compressao != BI_RGB {
            return None;
        }
        (None, cabecalho)
    } else {
        let m = mascaras(dib, cabecalho, compressao, bits)?;
        let depois = cabecalho + m.depois_do_cabecalho;
        (Some(m), depois)
    };
    // A paleta: as cores usadas (ou todas as do número de bits). Acima de 8 bits, a tabela que
    // vier é só uma sugestão de cores, e os pixels começam depois dela.
    let na_paleta = match (paletada, cores_usadas) {
        (true, 0) => 1_usize << bits,
        (_, n) => usize::try_from(n).ok()?,
    };
    let paleta = dib.get(paleta_em..paleta_em.checked_add(na_paleta.checked_mul(4)?)?)?;
    let inicio = paleta_em + paleta.len();
    let passo = usize::try_from((u64::from(largura) * u64::from(bits)).div_ceil(32) * 4).ok()?;
    let (largura, altura) = (usize::try_from(largura).ok()?, usize::try_from(altura).ok()?);
    let pixels = dib.get(inicio..inicio.checked_add(passo.checked_mul(altura)?)?)?;

    let mut rgba = vec![0_u8; largura * altura * 4];
    let mut algum_alfa = false;
    for y in 0..altura {
        let guardada = if de_baixo_para_cima { altura - 1 - y } else { y };
        let linha = &pixels[guardada * passo..(guardada + 1) * passo];
        let saida = &mut rgba[y * largura * 4..(y + 1) * largura * 4];
        for x in 0..largura {
            let pixel = &mut saida[x * 4..x * 4 + 4];
            match (bits, &mascaras) {
                (24, _) => {
                    let p = &linha[x * 3..x * 3 + 3];
                    pixel.copy_from_slice(&[p[2], p[1], p[0], u8::MAX]);
                }
                (16 | 32, Some(m)) => {
                    let valor = if bits == 32 {
                        u32::from_le_bytes([linha[x * 4], linha[x * 4 + 1], linha[x * 4 + 2], linha[x * 4 + 3]])
                    } else {
                        u32::from(u16::from_le_bytes([linha[x * 2], linha[x * 2 + 1]]))
                    };
                    // O quarto byte do `BI_RGB` de 32 bits é o "reservado": alfa talvez.
                    let alfa = if bits == 32 && compressao == BI_RGB {
                        linha[x * 4 + 3]
                    } else if m.cores[3] != 0 {
                        canal(valor, m.cores[3])
                    } else {
                        u8::MAX
                    };
                    algum_alfa |= alfa != 0;
                    pixel.copy_from_slice(&[
                        canal(valor, m.cores[0]),
                        canal(valor, m.cores[1]),
                        canal(valor, m.cores[2]),
                        alfa,
                    ]);
                }
                _ => {
                    // A paleta: o índice com `bits` bits, a partir do bit mais alto do byte.
                    let por_byte = 8 / usize::from(bits);
                    let byte = linha[x / por_byte];
                    let deslocamento = 8 - usize::from(bits) * (x % por_byte + 1);
                    let indice = usize::from(byte >> deslocamento) & ((1_usize << bits) - 1);
                    let cor = paleta.get(indice * 4..indice * 4 + 3).unwrap_or(&[0, 0, 0]);
                    pixel.copy_from_slice(&[cor[2], cor[1], cor[0], u8::MAX]);
                }
            }
        }
    }
    // O alfa todo zerado não é transparência: é o "reservado" de quem não usa alfa.
    if !paletada && bits != 24 && !algum_alfa {
        for pixel in rgba.as_chunks_mut::<4>().0 {
            pixel[3] = u8::MAX;
        }
    }
    Some(ImagemColada {
        largura: u32::try_from(largura).ok()?,
        altura: u32::try_from(altura).ok()?,
        rgba,
    })
}

#[cfg(windows)]
mod imp {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use std::path::PathBuf;
    use std::time::Duration;

    use windows::Win32::Foundation::HGLOBAL;
    use windows::Win32::System::DataExchange::{
        CloseClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard,
    };
    use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
    use windows::Win32::UI::Shell::{DragQueryFileW, HDROP};

    use super::{AreaDeTransferencia, Colado, ImagemParaCopiar, imagem_do_dib};

    // Os formatos padrão (o `CLIPBOARD_FORMAT` do `Win32_System_Ole`, sem trazer o módulo todo).
    const CF_UNICODETEXT: u32 = 13;
    const CF_HDROP: u32 = 15;
    const CF_DIB: u32 = 8;
    const CF_DIBV5: u32 = 17;

    /// Quantas vezes abrir a área, se outro programa a segura, e quanto esperar entre elas.
    const TENTATIVAS: u32 = 5;
    const ESPERA: Duration = Duration::from_millis(10);

    pub struct AreaDoWindows;

    /// A área aberta por esta thread; fecha ao sair.
    struct Aberta;

    impl Aberta {
        fn abrir() -> Option<Self> {
            for vez in 0..TENTATIVAS {
                // SAFETY: sem janela dona; a área fica com esta thread até o `CloseClipboard`.
                if unsafe { OpenClipboard(None) }.is_ok() {
                    return Some(Self);
                }
                if vez + 1 < TENTATIVAS {
                    std::thread::sleep(ESPERA);
                }
            }
            tracing::warn!("a área de transferência está com outro programa: nada colado");
            None
        }

        fn tem(&self, formato: u32) -> bool {
            tem(formato)
        }

        /// O conteúdo de `formato`, copiado (`None`: não há, ou não abriu).
        fn bytes(&self, formato: u32) -> Option<Vec<u8>> {
            // SAFETY: a área está aberta por esta thread (o `Aberta`); o identificador é dela e
            // só é lido entre o `GlobalLock` e o `GlobalUnlock`, no tamanho que o `GlobalSize` dá.
            unsafe {
                let dados = GetClipboardData(formato).ok()?;
                // O `HANDLE` do `GetClipboardData` é o `HGLOBAL` do conteúdo (o mesmo ponteiro).
                let global = HGLOBAL(dados.0);
                let tamanho = GlobalSize(global);
                if tamanho == 0 {
                    return None;
                }
                let ponteiro = GlobalLock(global);
                if ponteiro.is_null() {
                    return None;
                }
                let copia = std::slice::from_raw_parts(ponteiro.cast::<u8>(), tamanho).to_vec();
                // O `GlobalUnlock` dá "erro" quando a trava chega a zero: não é falha.
                let _ = GlobalUnlock(global);
                Some(copia)
            }
        }

        fn arquivos(&self) -> Vec<PathBuf> {
            // SAFETY: a área está aberta por esta thread; o `HDROP` é dela, e o
            // `DragQueryFileW` só escreve no tamanho do pedaço que recebe.
            unsafe {
                let Ok(dados) = GetClipboardData(CF_HDROP) else {
                    return Vec::new();
                };
                let hdrop = HDROP(dados.0);
                let quantos = DragQueryFileW(hdrop, u32::MAX, None);
                (0..quantos)
                    .filter_map(|i| {
                        let tamanho = usize::try_from(DragQueryFileW(hdrop, i, None)).ok()?;
                        let mut texto = vec![0_u16; tamanho + 1];
                        let lidos = usize::try_from(DragQueryFileW(hdrop, i, Some(&mut texto))).ok()?;
                        (lidos > 0).then(|| PathBuf::from(OsString::from_wide(&texto[..lidos.min(tamanho)])))
                    })
                    .collect()
            }
        }
    }

    impl Drop for Aberta {
        fn drop(&mut self) {
            // SAFETY: aberta por esta thread no `abrir`.
            if let Err(erro) = unsafe { CloseClipboard() } {
                tracing::warn!(%erro, "a área de transferência não fechou");
            }
        }
    }

    fn tem(formato: u32) -> bool {
        // SAFETY: só consulta os formatos, sem abrir a área.
        unsafe { IsClipboardFormatAvailable(formato) }.is_ok()
    }

    /// O texto UTF-16 até o primeiro zero.
    fn texto(bytes: &[u8]) -> String {
        let unidades: Vec<u16> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&par| u16::from_le_bytes(par))
            .take_while(|&u| u != 0)
            .collect();
        String::from_utf16_lossy(&unidades)
    }

    impl AreaDeTransferencia for AreaDoWindows {
        fn ler(&self) -> Colado {
            let Some(area) = Aberta::abrir() else {
                return Colado::Nada;
            };
            if area.tem(CF_HDROP) {
                let arquivos = area.arquivos();
                if !arquivos.is_empty() {
                    return Colado::Arquivos(arquivos);
                }
            }
            if area.tem(CF_UNICODETEXT)
                && let Some(texto) = area.bytes(CF_UNICODETEXT).map(|b| texto(&b))
                && !texto.is_empty()
            {
                return Colado::Texto(texto);
            }
            for formato in [CF_DIBV5, CF_DIB] {
                if area.tem(formato)
                    && let Some(imagem) = area.bytes(formato).as_deref().and_then(imagem_do_dib)
                {
                    return Colado::Imagem(imagem);
                }
            }
            Colado::Nada
        }

        fn tem_algo(&self) -> bool {
            [CF_HDROP, CF_UNICODETEXT, CF_DIBV5, CF_DIB].into_iter().any(tem)
        }

        fn copiar_imagem(&self, imagem: &ImagemParaCopiar) -> Result<(), String> {
            crate::copiar_imagem::no_windows::escrever(imagem)
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Um `BITMAPINFOHEADER` de `largura` × `altura` (negativa: de cima para baixo).
    fn cabecalho(largura: i32, altura: i32, bits: u16, compressao: u32, cores_usadas: u32) -> Vec<u8> {
        let mut c = Vec::new();
        c.extend_from_slice(&40_u32.to_le_bytes());
        c.extend_from_slice(&largura.to_le_bytes());
        c.extend_from_slice(&altura.to_le_bytes());
        c.extend_from_slice(&1_u16.to_le_bytes());
        c.extend_from_slice(&bits.to_le_bytes());
        c.extend_from_slice(&compressao.to_le_bytes());
        c.extend_from_slice(&[0; 12]);
        c.extend_from_slice(&cores_usadas.to_le_bytes());
        c.extend_from_slice(&0_u32.to_le_bytes());
        c
    }

    fn pixels(imagem: &ImagemColada) -> Vec<[u8; 4]> {
        imagem.rgba.as_chunks::<4>().0.to_vec()
    }

    const VERMELHO: [u8; 4] = [255, 0, 0, 255];
    const VERDE: [u8; 4] = [0, 255, 0, 255];
    const AZUL: [u8; 4] = [0, 0, 255, 255];
    const BRANCO: [u8; 4] = [255, 255, 255, 255];

    #[test]
    fn trinta_e_dois_bits_de_baixo_para_cima_com_o_alfa_zerado_e_opaco() {
        // 2 × 2, BGRA: a linha de baixo (guardada primeiro) azul e branco; a de cima vermelho e verde.
        let mut dib = cabecalho(2, 2, 32, BI_RGB, 0);
        dib.extend_from_slice(&[255, 0, 0, 0, 255, 255, 255, 0]);
        dib.extend_from_slice(&[0, 0, 255, 0, 0, 255, 0, 0]);
        let imagem = imagem_do_dib(&dib).expect("a imagem");
        assert_eq!((imagem.largura, imagem.altura), (2, 2));
        assert_eq!(pixels(&imagem), [VERMELHO, VERDE, AZUL, BRANCO]);
    }

    #[test]
    fn trinta_e_dois_bits_com_alfa_de_cima_para_baixo() {
        let mut dib = cabecalho(2, -1, 32, BI_RGB, 0);
        dib.extend_from_slice(&[0, 0, 255, 128, 0, 255, 0, 0]);
        let imagem = imagem_do_dib(&dib).expect("a imagem");
        assert_eq!(pixels(&imagem), [[255, 0, 0, 128], [0, 255, 0, 0]]);
    }

    #[test]
    fn vinte_e_quatro_bits_com_o_enchimento_da_linha() {
        // 3 pixels de 3 bytes = 9, e a linha guardada tem 12 (múltiplo de 4).
        let mut dib = cabecalho(3, 2, 24, BI_RGB, 0);
        dib.extend_from_slice(&[255, 0, 0, 255, 255, 255, 0, 0, 255, 9, 9, 9]);
        dib.extend_from_slice(&[0, 0, 255, 0, 255, 0, 255, 0, 0, 9, 9, 9]);
        let imagem = imagem_do_dib(&dib).expect("a imagem");
        assert_eq!(pixels(&imagem), [VERMELHO, VERDE, AZUL, AZUL, BRANCO, VERMELHO]);
    }

    #[test]
    fn a_v5_com_as_mascaras_e_o_alfa_no_cabecalho() {
        // A `BITMAPV5HEADER` (124 bytes), `BI_BITFIELDS`, em RGBA (o vermelho no byte de baixo).
        let mut dib = cabecalho(1, 1, 32, BI_BITFIELDS, 0);
        dib[0..4].copy_from_slice(&124_u32.to_le_bytes());
        for mascara in [0x0000_00FF_u32, 0x0000_FF00, 0x00FF_0000, 0xFF00_0000] {
            dib.extend_from_slice(&mascara.to_le_bytes());
        }
        dib.resize(124, 0);
        dib.extend_from_slice(&[10, 20, 30, 40]);
        let imagem = imagem_do_dib(&dib).expect("a imagem");
        assert_eq!(pixels(&imagem), [[10, 20, 30, 40]]);
    }

    #[test]
    fn as_mascaras_depois_do_cabecalho_pequeno_e_os_16_bits() {
        // 16 bits 5-6-5: as três máscaras logo depois dos 40 bytes.
        let mut dib = cabecalho(2, -1, 16, BI_BITFIELDS, 0);
        for mascara in [0xF800_u32, 0x07E0, 0x001F] {
            dib.extend_from_slice(&mascara.to_le_bytes());
        }
        dib.extend_from_slice(&0xF800_u16.to_le_bytes());
        dib.extend_from_slice(&0x07E0_u16.to_le_bytes());
        let imagem = imagem_do_dib(&dib).expect("a imagem");
        assert_eq!(pixels(&imagem), [VERMELHO, VERDE]);
        // O 16 bits sem máscaras: o 5-5-5.
        let mut dib = cabecalho(1, 1, 16, BI_RGB, 0);
        dib.extend_from_slice(&0x001F_u16.to_le_bytes());
        dib.extend_from_slice(&[0, 0]);
        assert_eq!(pixels(&imagem_do_dib(&dib).expect("a imagem")), [AZUL]);
    }

    #[test]
    fn a_paleta_de_8_4_e_1_bit() {
        // 8 bits com 2 cores usadas: verde (0) e vermelho (1), BGRx.
        let mut dib = cabecalho(3, 1, 8, BI_RGB, 2);
        dib.extend_from_slice(&[0, 255, 0, 0, 0, 0, 255, 0]);
        dib.extend_from_slice(&[1, 0, 1, 0]);
        assert_eq!(
            pixels(&imagem_do_dib(&dib).expect("a imagem")),
            [VERMELHO, VERDE, VERMELHO]
        );
        // 4 bits: dois pixels por byte, o de cima primeiro.
        let mut dib = cabecalho(2, 1, 4, BI_RGB, 2);
        dib.extend_from_slice(&[255, 0, 0, 0, 255, 255, 255, 0]);
        dib.extend_from_slice(&[0x10, 0, 0, 0]);
        assert_eq!(pixels(&imagem_do_dib(&dib).expect("a imagem")), [BRANCO, AZUL]);
        // 1 bit sem as cores usadas: as duas da paleta.
        let mut dib = cabecalho(3, 1, 1, BI_RGB, 0);
        dib.extend_from_slice(&[0, 0, 0, 0, 255, 255, 255, 0]);
        dib.extend_from_slice(&[0b1010_0000, 0, 0, 0]);
        assert_eq!(
            pixels(&imagem_do_dib(&dib).expect("a imagem")),
            [BRANCO, [0, 0, 0, 255], BRANCO]
        );
    }

    #[test]
    fn o_dib_estragado_comprimido_ou_grande_demais_nao_sai() {
        let mut bom = cabecalho(1, 1, 32, BI_RGB, 0);
        bom.extend_from_slice(&[0, 0, 0, 0]);
        assert!(imagem_do_dib(&bom).is_some());
        // Faltam os pixels.
        assert!(imagem_do_dib(&bom[..bom.len() - 1]).is_none());
        // Sem cabeçalho, ou com um cabeçalho menor que o mínimo.
        assert!(imagem_do_dib(&[]).is_none());
        let mut curto = bom.clone();
        curto[0..4].copy_from_slice(&12_u32.to_le_bytes());
        assert!(imagem_do_dib(&curto).is_none());
        // Largura zero ou negativa, altura zero.
        assert!(imagem_do_dib(&cabecalho(0, 1, 32, BI_RGB, 0)).is_none());
        assert!(imagem_do_dib(&cabecalho(-1, 1, 32, BI_RGB, 0)).is_none());
        assert!(imagem_do_dib(&cabecalho(1, 0, 32, BI_RGB, 0)).is_none());
        // O JPEG (4), o RLE (1) e o número de bits que não existe.
        for (bits, compressao) in [(32, 4), (8, 1), (12, BI_RGB)] {
            let mut dib = cabecalho(1, 1, bits, compressao, 0);
            dib.extend_from_slice(&[0; 1028]);
            assert!(imagem_do_dib(&dib).is_none(), "{bits} bits, compressão {compressao}");
        }
        // Grande demais, com os pixels todos (1 bit: 8 MB guardados, que seriam 256 MB em RGBA):
        // uma linha acima do limite não sai, para a cópia de um programa não levar a memória.
        let (largura, altura) = (8192_i32, 8193_i32);
        let mut grande = cabecalho(largura, altura, 1, BI_RGB, 0);
        grande.extend_from_slice(&[0, 0, 0, 0, 255, 255, 255, 0]);
        grande.resize(grande.len() + 1024 * 8193, 0);
        assert!(u64::from(largura.unsigned_abs()) * u64::from(altura.unsigned_abs()) > PIXELS_NO_MAXIMO);
        assert!(imagem_do_dib(&grande).is_none(), "acima do limite");
        // A paleta maior que o DIB.
        assert!(imagem_do_dib(&cabecalho(1, 1, 8, BI_RGB, 1_000_000)).is_none());
    }

    #[test]
    fn o_canal_das_mascaras_vai_a_8_bits() {
        assert_eq!(canal(0x1F, 0x1F), 255);
        assert_eq!(canal(0x10, 0x1F), 132);
        assert_eq!(canal(0, 0x1F), 0);
        assert_eq!(canal(0xFFFF, 0), 0);
        assert_eq!(canal(0x3FF << 20, 0x3FF << 20), 255);
    }
}
