//! O contador de não lidas no botão da janela na barra de tarefas com a descrição acessível (DSK-15;
//! o contorno da IR-61): o `ITaskbarList3::SetOverlayIcon` pelo `HWND` da janela, como o
//! [`crate::miniatura`]. O Aylis já põe o selo (o `badge` do `Taskbar`), mas passa o próprio texto
//! do selo (`3`, `99+`) como a descrição, e o Narrador lê só o número. Aqui vai o mesmo ícone
//! ([`desenhar`], o desenho do `badge` do Aylis) com a frase ("3 mensagens não lidas").
//!
//! - **O texto** é regra do app (`telas::principal::barra_de_tarefas`), testada sem o Windows. Aqui
//!   fica só a chamada ao Windows, fina, atrás do *trait* [`SeloDaBarra`]: no app, o
//!   [`do_sistema`]; nos testes do app, um falso (nenhum teste mexe na barra de verdade).
//! - **O Aylis continua pondo o dele** (o `badge` do `tskBarra` segue com o número): quando o Aylis
//!   refaz o selo (o número mudou, ou um botão nasceu na barra), o app põe o daqui logo depois, por
//!   cima. Se o daqui não vier, fica o do Aylis, com o número: o selo nunca some por causa disto.

use std::sync::Arc;

pub use crate::miniatura::IconeRgba;

/// O lado do ícone do selo em pixels (o do Aylis: o Windows o reduz ao canto do botão).
pub const LADO_DO_SELO: u32 = 32;

/// Algarismos 3x5 (os do `badge` do Aylis): um bit por pixel, linha a linha, do alto.
const ALGARISMOS: [u16; 10] = [
    0x7B6F, 0x2C97, 0x73E7, 0x73CF, 0x5BC9, 0x79CF, 0x79EF, 0x7249, 0x7BEF, 0x7BCF,
];

/// Quem põe o selo no botão da janela `hwnd` (o `HWND` como número) na barra de tarefas.
pub trait SeloDaBarra: Send + Sync {
    /// Põe o `icone` com a `descricao` (o que o Narrador lê); `None` tira o selo. `false`: o
    /// Windows recusou (o botão da janela ainda não existe na barra, por exemplo).
    fn definir(&self, hwnd: isize, selo: Option<(&IconeRgba, &str)>) -> bool;
}

/// O do sistema: o `ITaskbarList3` no Windows; nos outros, nada (ainda).
pub fn do_sistema() -> Arc<dyn SeloDaBarra> {
    Arc::new(SeloDoSistema)
}

struct SeloDoSistema;

impl SeloDaBarra for SeloDoSistema {
    fn definir(&self, hwnd: isize, selo: Option<(&IconeRgba, &str)>) -> bool {
        imp::definir(hwnd, selo)
    }
}

/// O ícone do selo, igual ao do Aylis (o `badge::draw` da plataforma, com o círculo do tamanho do
/// ícone): o círculo na `cor` e, se o `texto` tem algarismos, até dois deles em branco ("99+" mostra
/// "99"). Sem texto, o ícone vazio (transparente).
pub fn desenhar(texto: &str, cor: [u8; 3], lado: u32) -> IconeRgba {
    let lado = lado.max(1);
    let mut pixels = vec![0u8; (lado as usize) * (lado as usize) * 4];
    let pintar = |pixels: &mut Vec<u8>, x: u32, y: u32, rgba: [u8; 4]| {
        let i = ((y * lado + x) * 4) as usize;
        pixels[i..i + 4].copy_from_slice(&rgba);
    };
    if !texto.is_empty() {
        let raio = (lado as f32 / 2.0).max(4.0);
        let (cx, cy) = (lado as f32 - raio - 0.5, raio - 0.5);
        for y in 0..lado {
            for x in 0..lado {
                let (dx, dy) = (x as f32 - cx, y as f32 - cy);
                if dx * dx + dy * dy <= raio * raio {
                    pintar(&mut pixels, x, y, [cor[0], cor[1], cor[2], 255]);
                }
            }
        }
        let algarismos: Vec<u32> = texto.chars().filter_map(|c| c.to_digit(10)).take(2).collect();
        if !algarismos.is_empty() && texto != "•" {
            let escala = ((raio * 1.2) / 5.0).floor().max(1.0) as u32;
            let largura = algarismos.len() as u32 * 4 * escala - escala;
            let x0 = (cx - largura as f32 / 2.0).round() as i32;
            let y0 = (cy - 2.5 * escala as f32).round() as i32;
            for (k, d) in algarismos.iter().enumerate() {
                let bits = ALGARISMOS[*d as usize];
                for linha in 0..5 {
                    for coluna in 0..3 {
                        if bits >> (14 - (linha * 3 + coluna)) & 1 == 0 {
                            continue;
                        }
                        for sy in 0..escala {
                            for sx in 0..escala {
                                let x = x0 + (k as u32 * 4 * escala + coluna * escala + sx) as i32;
                                let y = y0 + (linha * escala + sy) as i32;
                                if x >= 0 && y >= 0 && (x as u32) < lado && (y as u32) < lado {
                                    pintar(&mut pixels, x as u32, y as u32, [255, 255, 255, 255]);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    IconeRgba {
        largura: lado,
        altura: lado,
        pixels,
    }
}

#[cfg(windows)]
mod imp {
    use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
    use windows::Win32::UI::Shell::{ITaskbarList3, TaskbarList};
    use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, HICON};
    use windows::core::{HSTRING, PCWSTR};

    use super::IconeRgba;

    pub(super) fn definir(hwnd: isize, selo: Option<(&IconeRgba, &str)>) -> bool {
        // SAFETY: COM já iniciado na thread da tela (o winit inicia o OLE); o objeto é criado e
        // usado aqui mesmo.
        let Ok(lista) = (unsafe { CoCreateInstance::<_, ITaskbarList3>(&TaskbarList, None, CLSCTX_INPROC_SERVER) })
        else {
            tracing::debug!("selo: o ITaskbarList3 não abriu");
            return false;
        };
        // SAFETY: a lista acabou de ser criada.
        if unsafe { lista.HrInit() }.is_err() {
            return false;
        }
        let janela = windows::Win32::Foundation::HWND(hwnd as *mut core::ffi::c_void);
        let resultado = match selo {
            // SAFETY: a janela é a do form (um `HWND` que já não existe só faz o Windows recusar).
            None => unsafe { lista.SetOverlayIcon(janela, HICON::default(), PCWSTR::null()) },
            Some((icone, descricao)) => {
                let Some(hicon) = crate::miniatura::hicon(icone) else {
                    return false;
                };
                // SAFETY: o ícone e a descrição vivem até a volta; o Windows copia o ícone.
                let resultado = unsafe { lista.SetOverlayIcon(janela, hicon, &HSTRING::from(descricao)) };
                // SAFETY: o ícone foi criado aqui e sai uma vez só (o Windows guardou a cópia).
                let _ = unsafe { DestroyIcon(hicon) };
                resultado
            }
        };
        if let Err(erro) = &resultado {
            tracing::debug!("selo: o Windows recusou o selo: {}", erro.message());
        }
        resultado.is_ok()
    }
}

#[cfg(not(windows))]
mod imp {
    use super::IconeRgba;

    pub(super) fn definir(_hwnd: isize, _selo: Option<(&IconeRgba, &str)>) -> bool {
        false
    }
}

/// Só o desenho (nenhum teste chama o `SetOverlayIcon`: a barra de quem roda o teste não muda).
#[cfg(test)]
mod testes {
    use super::*;

    fn pixel(icone: &IconeRgba, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * icone.largura + x) * 4) as usize;
        [
            icone.pixels[i],
            icone.pixels[i + 1],
            icone.pixels[i + 2],
            icone.pixels[i + 3],
        ]
    }

    const VERMELHO: [u8; 3] = [0xE5, 0x39, 0x35];

    #[test]
    fn sem_texto_o_icone_e_vazio() {
        let icone = desenhar("", VERMELHO, LADO_DO_SELO);
        assert_eq!((icone.largura, icone.altura), (32, 32));
        assert_eq!(icone.pixels.len(), 32 * 32 * 4);
        assert!(icone.pixels.iter().all(|&b| b == 0));
    }

    #[test]
    fn o_circulo_na_cor_e_os_cantos_transparentes() {
        let icone = desenhar("3", VERMELHO, LADO_DO_SELO);
        assert_eq!(pixel(&icone, 0, 0), [0, 0, 0, 0], "o canto fica de fora do círculo");
        assert_eq!(pixel(&icone, 31, 31), [0, 0, 0, 0]);
        assert_eq!(pixel(&icone, 2, 15), [0xE5, 0x39, 0x35, 255], "a borda do círculo");
        let brancos = icone
            .pixels
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| **p == [255, 255, 255, 255])
            .count();
        // O "3" tem 11 dos 15 pixels do algarismo, cada um 3x3 na escala do ícone de 32.
        assert_eq!(brancos, 11 * 9);
    }

    #[test]
    fn o_99_mais_mostra_dois_algarismos_e_o_ponto_nenhum() {
        let noventa_e_nove = desenhar("99+", VERMELHO, LADO_DO_SELO);
        assert_eq!(noventa_e_nove, desenhar("99", VERMELHO, LADO_DO_SELO));
        let ponto = desenhar("•", VERMELHO, LADO_DO_SELO);
        assert!(!ponto.pixels.as_chunks::<4>().0.contains(&[255, 255, 255, 255]));
        assert_eq!(pixel(&ponto, 15, 15), [0xE5, 0x39, 0x35, 255]);
    }
}
