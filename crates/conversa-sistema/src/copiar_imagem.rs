//! A escrita da imagem na área de transferência: o "Copiar imagem (Ctrl+C)" do visualizador (TODO
//! 4.7, FC-404, ANX-04; W `utils/copiarImagem.ts`). É a outra metade do contorno da IR-04 (o
//! `ClipboardService` do Aylis só escreve texto): o [`AreaDeTransferencia::copiar_imagem`] da área
//! do Windows chega aqui.
//!
//! Os formatos, na ordem em que entram (quem cola escolhe o que entende):
//! - **"PNG"** (o formato registrado com esse nome): a imagem com a transparência. É o que o web
//!   põe (o navegador só aceita `image/png`), e o que o Office, o Paint.NET e o próprio Windows (a
//!   ferramenta de captura) leem primeiro;
//! - **`CF_DIBV5`**: 32 bits com as máscaras e o alfa no cabeçalho ([`dibv5_da_imagem`]), de baixo
//!   para cima; é o que o colar do próprio app lê primeiro;
//! - **`CF_DIB`**: 24 bits, sem alfa, com a transparência pintada sobre o branco
//!   ([`dib_da_imagem`]): o Paint, o WordPad e os programas antigos;
//! - **"HTML Format"**: o `<img>` com o arquivo original num `data:` ([`html_da_imagem`]), como o
//!   `text/html` do web: o GIF chega animado a quem cola HTML (o web, pelo `gifDoHtml`).
//!
//! As funções que montam os bytes são puras (o teste confere cada formato, e o `CF_DIBV5` e o
//! `CF_DIB` voltam pelo [`imagem_do_dib`](crate::area_de_transferencia::imagem_do_dib) do colar).
//! Só a escrita no Windows toca a área do usuário, e nenhum teste a chama.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use conversa_modelo::sistema::{ImagemColada, PIXELS_PARA_COPIAR_NO_MAXIMO};

/// `BI_RGB`: sem compressão.
const BI_RGB: u32 = 0;
/// `BI_BITFIELDS`: as máscaras de cor dizem onde está cada canal.
const BI_BITFIELDS: u32 = 3;
/// O `BITMAPINFOHEADER`.
const CABECALHO_DO_DIB: u32 = 40;
/// O `BITMAPV5HEADER`.
const CABECALHO_DO_DIBV5: u32 = 124;
/// `LCS_sRGB`: as cores no espaço sRGB.
const LCS_SRGB: u32 = 0x7352_4742;
/// `LCS_GM_IMAGES`: a intenção de cor das fotos.
const LCS_GM_IMAGES: u32 = 4;
/// 96 pontos por polegada, em pontos por metro.
const PONTOS_POR_METRO: i32 = 3780;

/// A imagem cabe na área: com pixels, os pixels todos e até [`PIXELS_PARA_COPIAR_NO_MAXIMO`].
pub fn cabe_na_area(imagem: &ImagemColada) -> bool {
    let pixels = u64::from(imagem.largura) * u64::from(imagem.altura);
    pixels > 0
        && pixels <= PIXELS_PARA_COPIAR_NO_MAXIMO
        && u64::try_from(imagem.rgba.len()).is_ok_and(|bytes| bytes == pixels * 4)
}

/// O começo comum dos dois cabeçalhos (os primeiros 40 bytes).
fn cabecalho(tamanho: u32, imagem: &ImagemColada, bits: u16, compressao: u32, bytes_dos_pixels: usize) -> Vec<u8> {
    let mut c = Vec::with_capacity(tamanho as usize + bytes_dos_pixels);
    c.extend_from_slice(&tamanho.to_le_bytes());
    c.extend_from_slice(&i32::try_from(imagem.largura).unwrap_or(i32::MAX).to_le_bytes());
    // A altura positiva: a primeira linha guardada é a de baixo (o jeito que todo programa lê).
    c.extend_from_slice(&i32::try_from(imagem.altura).unwrap_or(i32::MAX).to_le_bytes());
    c.extend_from_slice(&1_u16.to_le_bytes());
    c.extend_from_slice(&bits.to_le_bytes());
    c.extend_from_slice(&compressao.to_le_bytes());
    c.extend_from_slice(&u32::try_from(bytes_dos_pixels).unwrap_or(0).to_le_bytes());
    c.extend_from_slice(&PONTOS_POR_METRO.to_le_bytes());
    c.extend_from_slice(&PONTOS_POR_METRO.to_le_bytes());
    // As cores usadas e as importantes: nenhuma paleta.
    c.extend_from_slice(&[0; 8]);
    c
}

/// As linhas da imagem de baixo para cima (a ordem do DIB de altura positiva).
fn linhas_de_baixo_para_cima(imagem: &ImagemColada) -> impl Iterator<Item = &[u8]> {
    let largura = imagem.largura as usize * 4;
    imagem.rgba.chunks_exact(largura.max(1)).rev()
}

/// O `CF_DIBV5`: o `BITMAPV5HEADER` de 32 bits com as máscaras BGRA e a do alfa (o alfa como veio,
/// sem multiplicar), sRGB, de baixo para cima. `None`: a imagem não cabe ([`cabe_na_area`]).
pub fn dibv5_da_imagem(imagem: &ImagemColada) -> Option<Vec<u8>> {
    if !cabe_na_area(imagem) {
        return None;
    }
    let mut dib = cabecalho(CABECALHO_DO_DIBV5, imagem, 32, BI_BITFIELDS, imagem.rgba.len());
    // As máscaras: o azul no byte de baixo, depois o verde, o vermelho e o alfa.
    for mascara in [0x00FF_0000_u32, 0x0000_FF00, 0x0000_00FF, 0xFF00_0000] {
        dib.extend_from_slice(&mascara.to_le_bytes());
    }
    dib.extend_from_slice(&LCS_SRGB.to_le_bytes());
    // Os pontos extremos (36 bytes) e as três gamas: sem uso com o sRGB.
    dib.extend_from_slice(&[0; 48]);
    dib.extend_from_slice(&LCS_GM_IMAGES.to_le_bytes());
    // O perfil de cor (onde e quanto) e o reservado.
    dib.extend_from_slice(&[0; 12]);
    debug_assert_eq!(dib.len(), CABECALHO_DO_DIBV5 as usize);
    for linha in linhas_de_baixo_para_cima(imagem) {
        for &[r, g, b, a] in linha.as_chunks::<4>().0 {
            dib.extend_from_slice(&[b, g, r, a]);
        }
    }
    Some(dib)
}

/// O canal `cor` com o alfa `alfa` pintado sobre o branco.
fn sobre_o_branco(cor: u8, alfa: u8) -> u8 {
    let (cor, alfa) = (u32::from(cor), u32::from(alfa));
    u8::try_from((cor * alfa + 255 * (255 - alfa) + 127) / 255).unwrap_or(u8::MAX)
}

/// O `CF_DIB`: o `BITMAPINFOHEADER` de 24 bits (BGR, cada linha completada até um múltiplo de 4
/// bytes), de baixo para cima, com a transparência pintada sobre o branco: quem lê o `CF_DIB` não
/// entende o alfa. `None`: a imagem não cabe ([`cabe_na_area`]).
pub fn dib_da_imagem(imagem: &ImagemColada) -> Option<Vec<u8>> {
    if !cabe_na_area(imagem) {
        return None;
    }
    let passo = (imagem.largura as usize * 3).div_ceil(4) * 4;
    let mut dib = cabecalho(CABECALHO_DO_DIB, imagem, 24, BI_RGB, passo * imagem.altura as usize);
    for linha in linhas_de_baixo_para_cima(imagem) {
        let inicio = dib.len();
        for &[r, g, b, alfa] in linha.as_chunks::<4>().0 {
            dib.extend_from_slice(&[
                sobre_o_branco(b, alfa),
                sobre_o_branco(g, alfa),
                sobre_o_branco(r, alfa),
            ]);
        }
        dib.resize(inicio + passo, 0);
    }
    Some(dib)
}

/// O "HTML Format" (o `CF_HTML` do Windows): o cabeçalho com as posições, em bytes, do HTML e do
/// trecho, e o `<img>` com o arquivo `original` num `data:` do tipo `mime`, como o `text/html`
/// do `copiarImagem.ts` do web.
pub fn html_da_imagem(mime: &str, original: &[u8]) -> Vec<u8> {
    const MODELO: &str = "Version:0.9\r\nStartHTML:0000000000\r\nEndHTML:0000000000\r\n\
                          StartFragment:0000000000\r\nEndFragment:0000000000\r\n";
    const ANTES: &str = "<html><body>\r\n<!--StartFragment-->";
    const DEPOIS: &str = "<!--EndFragment-->\r\n</body></html>";
    let trecho = format!("<img src=\"data:{mime};base64,{}\">", STANDARD.encode(original));
    let inicio_do_html = MODELO.len();
    let inicio_do_trecho = inicio_do_html + ANTES.len();
    let fim_do_trecho = inicio_do_trecho + trecho.len();
    let fim_do_html = fim_do_trecho + DEPOIS.len();
    let mut html = format!(
        "Version:0.9\r\nStartHTML:{inicio_do_html:010}\r\nEndHTML:{fim_do_html:010}\r\n\
         StartFragment:{inicio_do_trecho:010}\r\nEndFragment:{fim_do_trecho:010}\r\n"
    );
    debug_assert_eq!(html.len(), MODELO.len());
    html.push_str(ANTES);
    html.push_str(&trecho);
    html.push_str(DEPOIS);
    html.into_bytes()
}

#[cfg(windows)]
pub(crate) mod no_windows {
    use std::time::Duration;

    use conversa_modelo::sistema::ImagemParaCopiar;
    use windows::Win32::Foundation::{GlobalFree, HANDLE, HWND};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
    };
    use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, HWND_MESSAGE, WINDOW_EX_STYLE, WINDOW_STYLE,
    };
    use windows::core::w;

    use super::{dib_da_imagem, dibv5_da_imagem, html_da_imagem};

    const CF_DIB: u32 = 8;
    const CF_DIBV5: u32 = 17;
    /// Quantas vezes abrir a área, se outro programa a segura, e quanto esperar entre elas.
    const TENTATIVAS: u32 = 5;
    const ESPERA: Duration = Duration::from_millis(10);

    /// A janela só de mensagens que fica dona da área (com a área aberta sem dona, o Windows recusa o
    /// `SetClipboardData` depois do `EmptyClipboard`); some ao sair. O que foi posto fica na área.
    struct Dona(HWND);

    impl Dona {
        fn criar() -> Result<Self, String> {
            // SAFETY: uma janela da classe do sistema "STATIC", só de mensagens, sem estado nosso.
            unsafe {
                CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    w!("STATIC"),
                    w!("Conversa: área de transferência"),
                    WINDOW_STYLE(0),
                    0,
                    0,
                    0,
                    0,
                    Some(HWND_MESSAGE),
                    None,
                    None,
                    None,
                )
            }
            .map(Self)
            .map_err(|erro| format!("a janela da área não abriu: {erro}"))
        }
    }

    impl Drop for Dona {
        fn drop(&mut self) {
            // SAFETY: a janela é desta thread, criada no `criar`.
            if let Err(erro) = unsafe { DestroyWindow(self.0) } {
                tracing::warn!(%erro, "a janela da área não fechou");
            }
        }
    }

    /// A área aberta por esta thread, com a dona; fecha ao sair.
    struct Aberta;

    impl Aberta {
        fn abrir(dona: &Dona) -> Result<Self, String> {
            for vez in 0..TENTATIVAS {
                // SAFETY: a dona é uma janela desta thread; a área fica com ela até o `CloseClipboard`.
                if unsafe { OpenClipboard(Some(dona.0)) }.is_ok() {
                    return Ok(Self);
                }
                if vez + 1 < TENTATIVAS {
                    std::thread::sleep(ESPERA);
                }
            }
            Err("a área de transferência está com outro programa".into())
        }

        /// Põe `bytes` no `formato`: a memória passa a ser do sistema (no erro, é solta aqui).
        fn por(&self, formato: u32, bytes: &[u8]) -> Result<(), String> {
            // SAFETY: a área está aberta por esta thread (o `Aberta`); a memória é alocada aqui no
            // tamanho dos `bytes`, escrita entre o `GlobalLock` e o `GlobalUnlock` e, aceita pelo
            // `SetClipboardData`, deixa de ser nossa.
            unsafe {
                let global = GlobalAlloc(GMEM_MOVEABLE, bytes.len()).map_err(|erro| format!("sem memória: {erro}"))?;
                let destino = GlobalLock(global);
                if destino.is_null() {
                    let _ = GlobalFree(Some(global));
                    return Err("a memória da área não travou".into());
                }
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), destino.cast::<u8>(), bytes.len());
                // O `GlobalUnlock` dá "erro" quando a trava chega a zero: não é falha.
                let _ = GlobalUnlock(global);
                if let Err(erro) = SetClipboardData(formato, Some(HANDLE(global.0))) {
                    // O `GlobalFree` devolve nulo quando solta: o "erro" dele não é falha.
                    let _ = GlobalFree(Some(global));
                    return Err(format!("o formato {formato} não entrou: {erro}"));
                }
            }
            Ok(())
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

    /// Escreve a `imagem` na área do Windows, nos quatro formatos do módulo (o que estava lá sai).
    /// Os bytes são montados antes de abrir a área: ela fica com o app o menor tempo possível.
    pub(crate) fn escrever(imagem: &ImagemParaCopiar) -> Result<(), String> {
        let (Some(dibv5), Some(dib)) = (dibv5_da_imagem(&imagem.imagem), dib_da_imagem(&imagem.imagem)) else {
            return Err(format!("a imagem não cabe na área ({:?})", imagem.imagem));
        };
        let html = html_da_imagem(imagem.mime, &imagem.original);
        // SAFETY: só registra (ou acha) o número dos formatos pelo nome.
        let (png, formato_html) = unsafe {
            (
                RegisterClipboardFormatW(w!("PNG")),
                RegisterClipboardFormatW(w!("HTML Format")),
            )
        };
        let dona = Dona::criar()?;
        let area = Aberta::abrir(&dona)?;
        // SAFETY: a área está aberta por esta thread, com a dona.
        unsafe { EmptyClipboard() }.map_err(|erro| format!("a área não esvaziou: {erro}"))?;
        let mut postos = 0;
        let mut falhas = Vec::new();
        for (formato, bytes) in [
            (png, imagem.png.as_slice()),
            (CF_DIBV5, dibv5.as_slice()),
            (CF_DIB, dib.as_slice()),
            (formato_html, html.as_slice()),
        ] {
            if formato == 0 {
                continue;
            }
            match area.por(formato, bytes) {
                Ok(()) => postos += 1,
                Err(erro) => falhas.push(erro),
            }
        }
        drop(area);
        drop(dona);
        if postos == 0 {
            return Err(falhas.join("; "));
        }
        if !falhas.is_empty() {
            tracing::warn!("a imagem foi copiada sem algum formato: {}", falhas.join("; "));
        }
        Ok(())
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::area_de_transferencia::imagem_do_dib;

    /// 3 × 2: vermelho, verde e azul em cima; branco, preto e um azul meio transparente embaixo.
    fn imagem() -> ImagemColada {
        ImagemColada {
            largura: 3,
            altura: 2,
            rgba: vec![
                255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, //
                255, 255, 255, 255, 0, 0, 0, 255, 0, 0, 255, 128,
            ],
        }
    }

    fn u32_em(bytes: &[u8], em: usize) -> u32 {
        u32::from_le_bytes(bytes[em..em + 4].try_into().expect("4 bytes"))
    }

    #[test]
    fn o_dibv5_volta_pelo_colar_com_o_alfa_e_o_cabecalho_certo() {
        let original = imagem();
        let dib = dibv5_da_imagem(&original).expect("cabe");
        assert_eq!(u32_em(&dib, 0), 124, "o BITMAPV5HEADER");
        assert_eq!(u32_em(&dib, 4), 3);
        assert_eq!(u32_em(&dib, 8), 2, "a altura positiva: de baixo para cima");
        assert_eq!(u16::from_le_bytes([dib[14], dib[15]]), 32);
        assert_eq!(u32_em(&dib, 16), BI_BITFIELDS);
        assert_eq!(u32_em(&dib, 20), 3 * 2 * 4, "o tamanho dos pixels");
        assert_eq!(
            [u32_em(&dib, 40), u32_em(&dib, 44), u32_em(&dib, 48), u32_em(&dib, 52)],
            [0x00FF_0000, 0x0000_FF00, 0x0000_00FF, 0xFF00_0000]
        );
        assert_eq!(u32_em(&dib, 56), LCS_SRGB);
        assert_eq!(u32_em(&dib, 108), LCS_GM_IMAGES);
        assert_eq!(dib.len(), 124 + 3 * 2 * 4, "os pixels logo depois do cabeçalho");
        // A primeira linha guardada é a de baixo, em BGRA.
        assert_eq!(&dib[124..128], &[255, 255, 255, 255]);
        assert_eq!(&dib[132..136], &[255, 0, 0, 128]);
        assert_eq!(
            imagem_do_dib(&dib),
            Some(original),
            "o colar lê de volta a mesma imagem"
        );
    }

    #[test]
    fn o_dib_de_24_bits_volta_pelo_colar_com_o_enchimento_e_a_transparencia_no_branco() {
        let original = imagem();
        let dib = dib_da_imagem(&original).expect("cabe");
        assert_eq!(u32_em(&dib, 0), 40, "o BITMAPINFOHEADER");
        assert_eq!(u16::from_le_bytes([dib[14], dib[15]]), 24);
        assert_eq!(u32_em(&dib, 16), BI_RGB);
        // 3 pixels de 3 bytes = 9, completados até 12.
        assert_eq!(u32_em(&dib, 20), 12 * 2);
        assert_eq!(dib.len(), 40 + 12 * 2);
        assert_eq!(&dib[49..52], &[0, 0, 0], "o enchimento da linha");
        let lido = imagem_do_dib(&dib).expect("o colar lê");
        assert_eq!((lido.largura, lido.altura), (3, 2));
        let pixels: Vec<&[u8]> = lido.rgba.chunks(4).collect();
        assert_eq!(
            pixels[..5],
            [
                [255, 0, 0, 255],
                [0, 255, 0, 255],
                [0, 0, 255, 255],
                [255, 255, 255, 255],
                [0, 0, 0, 255]
            ]
        );
        // O azul com metade do alfa, sobre o branco: o vermelho e o verde vão à metade.
        assert_eq!(pixels[5], [127, 127, 255, 255]);
    }

    #[test]
    fn a_imagem_vazia_errada_ou_grande_demais_nao_vai() {
        let vazia = ImagemColada {
            largura: 0,
            altura: 0,
            rgba: Vec::new(),
        };
        assert!(dibv5_da_imagem(&vazia).is_none());
        assert!(dib_da_imagem(&vazia).is_none());
        let faltando = ImagemColada {
            largura: 2,
            altura: 2,
            rgba: vec![0; 15],
        };
        assert!(dibv5_da_imagem(&faltando).is_none(), "os pixels não fecham");
        assert!(dib_da_imagem(&faltando).is_none());
        assert!(cabe_na_area(&imagem()));
        // O limite, com os pixels todos (zerados: a memória nem é tocada, e nada é montado): 8192 ×
        // 8192 cabe; uma linha a mais, não.
        let no_limite = |altura: u32| ImagemColada {
            largura: 8192,
            altura,
            rgba: vec![0; 8192 * altura as usize * 4],
        };
        assert!(cabe_na_area(&no_limite(8192)), "o limite cabe");
        let grande = no_limite(8193);
        assert!(u64::from(grande.largura) * u64::from(grande.altura) > PIXELS_PARA_COPIAR_NO_MAXIMO);
        assert!(!cabe_na_area(&grande), "uma linha acima do limite");
        assert!(dibv5_da_imagem(&grande).is_none());
        assert!(dib_da_imagem(&grande).is_none());
    }

    /// O número de 10 dígitos depois de `chave:` no cabeçalho do CF_HTML.
    fn posicao(html: &str, chave: &str) -> usize {
        let inicio = html.find(&format!("{chave}:")).expect("a chave") + chave.len() + 1;
        html[inicio..inicio + 10].parse().expect("o número")
    }

    #[test]
    fn o_html_tem_as_posicoes_certas_e_a_imagem_original_num_data() {
        let gif = b"GIF89a e o resto dos quadros".to_vec();
        let bytes = html_da_imagem("image/gif", &gif);
        let html = String::from_utf8(bytes).expect("UTF-8");
        assert!(html.starts_with("Version:0.9\r\nStartHTML:"));
        let (inicio, fim) = (posicao(&html, "StartHTML"), posicao(&html, "EndHTML"));
        let (trecho_inicio, trecho_fim) = (posicao(&html, "StartFragment"), posicao(&html, "EndFragment"));
        assert_eq!(&html[inicio..inicio + 12], "<html><body>");
        assert_eq!(fim, html.len());
        assert!(html.ends_with("</body></html>"));
        assert!(html[..trecho_inicio].ends_with("<!--StartFragment-->"));
        assert!(html[trecho_fim..].starts_with("<!--EndFragment-->"));
        let trecho = &html[trecho_inicio..trecho_fim];
        let esperado = format!("<img src=\"data:image/gif;base64,{}\">", STANDARD.encode(&gif));
        assert_eq!(trecho, esperado);
        // O que o `gifDoHtml` do web acha: o GIF de volta.
        let base64 = trecho
            .strip_prefix("<img src=\"data:image/gif;base64,")
            .and_then(|t| t.strip_suffix("\">"))
            .expect("o data:");
        assert_eq!(STANDARD.decode(base64).expect("base64"), gif);
    }
}
