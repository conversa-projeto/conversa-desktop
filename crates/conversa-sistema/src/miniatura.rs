//! Os botões na miniatura da barra de tarefas (a *thumbnail toolbar* do Windows; TODO 6.17,
//! FC-717, CHA-13; o contorno da IR-80): o `ITaskbarList3::ThumbBarAddButtons` e o
//! `ThumbBarUpdateButtons` pelo `HWND` da janela, como o [`crate::piscar`]. O Aylis já tem a barra
//! (o `Taskbar`), mas só lê o ícone de um PNG no disco, e o botão posto não some nem trava: aqui o
//! ícone vem em pixels (o app desenha os do catálogo dele) e cada botão diz se aparece e se aperta.
//!
//! - **Quais botões e em que estado** é regra do app (`telas::chamada::miniatura`), testada sem o
//!   Windows. Aqui fica só a chamada ao Windows, fina, atrás do *trait* [`BarraDaMiniatura`]: no
//!   app, o [`do_sistema`]; nos testes do app, um falso (nenhum teste mexe na barra de verdade).
//! - **O clique** chega pela mensagem da janela (`WM_COMMAND` com o `THBN_CLICKED` no alto do
//!   `wparam` e o número do botão embaixo). A *subclass* do Aylis já entrega esse clique ao
//!   `on_button` do `Taskbar` do form (o `tskChamando`), pelo número: os botões daqui usam os
//!   mesmos números (0, 1, 2), e o `Taskbar` fica sem botões próprios (o `buttons` vazio), para o
//!   Aylis não pôr os dele por cima.
//! - **O Windows só aceita os botões depois que o botão da janela existe na barra** (a mensagem
//!   registrada `TaskbarButtonCreated`, [`e_o_botao_criado`]) e só os acrescenta **uma vez**: os
//!   seguintes são atualizados. Se o Explorer reinicia, o botão nasce de novo, e o app avisa com o
//!   [`BarraDaMiniatura::botao_recriado`] antes de pôr de novo.

use std::sync::Arc;

/// Um ícone em pixels RGBA (4 bytes por pixel, linha a linha, sem pré-multiplicar).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IconeRgba {
    pub largura: u32,
    pub altura: u32,
    pub pixels: Vec<u8>,
}

/// Um botão da miniatura, como o Windows o mostra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BotaoDaMiniatura {
    /// O número que volta no clique (o `on_button` do `Taskbar`).
    pub id: u32,
    pub icone: Option<Arc<IconeRgba>>,
    /// A dica do mouse parado (e o nome para o Narrador).
    pub dica: String,
    /// Escondido (`THBF_HIDDEN`): o botão continua na lista, sem aparecer.
    pub visivel: bool,
    /// Travado (`THBF_DISABLED`): aparece apagado e não aperta.
    pub ativo: bool,
}

/// Quem põe os botões na miniatura da janela `hwnd` (o `HWND` como número).
pub trait BarraDaMiniatura: Send + Sync {
    /// Põe os botões: a primeira vez acrescenta (todos os que a janela vai ter: o Windows não aceita
    /// mais depois), as outras atualizam, com os mesmos números. `false`: o Windows recusou (o
    /// botão da janela ainda não existe na barra, por exemplo); o app tenta de novo no próximo
    /// estado ou quando o botão nascer.
    fn definir(&self, hwnd: isize, botoes: &[BotaoDaMiniatura]) -> bool;

    /// O botão da janela na barra nasceu de novo (o `TaskbarButtonCreated`: a janela apareceu, ou o
    /// Explorer reiniciou): os botões de antes sumiram, e o próximo [`definir`](Self::definir)
    /// acrescenta de novo.
    fn botao_recriado(&self, hwnd: isize);

    /// A janela vai fechar: solta o que guardava dela (os ícones).
    fn esquecer(&self, hwnd: isize);
}

/// O do sistema: o `ITaskbarList3` no Windows; nos outros, nada (ainda).
pub fn do_sistema() -> Arc<dyn BarraDaMiniatura> {
    Arc::new(imp::MiniaturaDoSistema::default())
}

/// A mensagem é o `TaskbarButtonCreated` (registrada pelo nome; o número muda a cada sessão do
/// Windows). Fora do Windows, nunca.
pub fn e_o_botao_criado(mensagem: u32) -> bool {
    imp::e_o_botao_criado(mensagem)
}

/// Os sinais do botão (`THBF_*`): escondido (8) e travado (1); aparecendo e solto, o 0
/// (`THBF_ENABLED`).
pub fn sinais(visivel: bool, ativo: bool) -> i32 {
    let mut sinais = 0;
    if !visivel {
        sinais |= 0x8;
    }
    if !ativo {
        sinais |= 0x1;
    }
    sinais
}

/// O ícone do Windows dos pixels, também para o selo do contador ([`crate::selo`]).
#[cfg(windows)]
pub(crate) use imp::hicon;

#[cfg(windows)]
mod imp {
    use std::collections::HashMap;
    use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
    use windows::Win32::UI::Shell::{
        ITaskbarList3, THB_FLAGS, THB_ICON, THB_TOOLTIP, THUMBBUTTON, THUMBBUTTONFLAGS, TaskbarList,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateIconFromResourceEx, DestroyIcon, HICON, LR_DEFAULTCOLOR, RegisterWindowMessageW,
    };
    use windows::core::HSTRING;

    use super::{BarraDaMiniatura, BotaoDaMiniatura, IconeRgba, sinais};

    /// As janelas que já têm os botões, com os ícones postos (vivos até a próxima troca: o Windows
    /// usa o ícone que recebeu).
    #[derive(Default)]
    pub(super) struct MiniaturaDoSistema {
        postos: Mutex<HashMap<isize, Vec<isize>>>,
    }

    impl MiniaturaDoSistema {
        fn postos(&self) -> MutexGuard<'_, HashMap<isize, Vec<isize>>> {
            self.postos.lock().unwrap_or_else(PoisonError::into_inner)
        }
    }

    fn destruir(icones: Vec<isize>) {
        for icone in icones {
            // SAFETY: os ícones foram criados aqui (`CreateIconFromResourceEx`) e saem uma vez só.
            let _ = unsafe { DestroyIcon(HICON(icone as *mut core::ffi::c_void)) };
        }
    }

    /// O ícone do Windows dos pixels: o recurso de ícone (o cabeçalho do bitmap, os pixels em BGRA
    /// de baixo para cima e a máscara vazia), como o `hicon_from_rgba` do Aylis.
    pub(crate) fn hicon(icone: &IconeRgba) -> Option<HICON> {
        let (w, h) = (icone.largura, icone.altura);
        let tamanho = usize::try_from(w.checked_mul(h)?.checked_mul(4)?).ok()?;
        if w == 0 || h == 0 || icone.pixels.len() != tamanho {
            return None;
        }
        let mascara = usize::try_from(h * w.div_ceil(32) * 4).ok()?;
        let mut recurso = Vec::with_capacity(40 + tamanho + mascara);
        let u32_ = |v: &mut Vec<u8>, x: u32| v.extend_from_slice(&x.to_le_bytes());
        u32_(&mut recurso, 40);
        u32_(&mut recurso, w);
        u32_(&mut recurso, h * 2);
        recurso.extend_from_slice(&1u16.to_le_bytes());
        recurso.extend_from_slice(&32u16.to_le_bytes());
        for _ in 0..6 {
            u32_(&mut recurso, 0);
        }
        let linha = usize::try_from(w).ok()? * 4;
        for y in (0..usize::try_from(h).ok()?).rev() {
            for px in icone.pixels[y * linha..(y + 1) * linha].as_chunks::<4>().0 {
                recurso.extend_from_slice(&[px[2], px[1], px[0], px[3]]);
            }
        }
        recurso.extend(std::iter::repeat_n(0u8, mascara));
        let (lado_w, lado_h) = (i32::try_from(w).ok()?, i32::try_from(h).ok()?);
        // SAFETY: o recurso montado acima tem o formato que a função espera.
        unsafe { CreateIconFromResourceEx(&recurso, true, 0x0003_0000, lado_w, lado_h, LR_DEFAULTCOLOR) }.ok()
    }

    impl BarraDaMiniatura for MiniaturaDoSistema {
        fn definir(&self, hwnd: isize, botoes: &[BotaoDaMiniatura]) -> bool {
            // SAFETY: COM já iniciado na thread da tela (o winit inicia o OLE); o objeto é criado
            // e usado aqui mesmo.
            let Ok(lista) = (unsafe { CoCreateInstance::<_, ITaskbarList3>(&TaskbarList, None, CLSCTX_INPROC_SERVER) })
            else {
                tracing::debug!("miniatura: o ITaskbarList3 não abriu");
                return false;
            };
            // SAFETY: a lista acabou de ser criada.
            if unsafe { lista.HrInit() }.is_err() {
                return false;
            }
            let mut icones = Vec::new();
            let botoes: Vec<THUMBBUTTON> = botoes
                .iter()
                .map(|b| {
                    let mut t = THUMBBUTTON {
                        dwMask: THB_ICON | THB_TOOLTIP | THB_FLAGS,
                        iId: b.id,
                        dwFlags: THUMBBUTTONFLAGS(sinais(b.visivel, b.ativo)),
                        ..Default::default()
                    };
                    if let Some(icone) = b.icone.as_deref().and_then(hicon) {
                        t.hIcon = icone;
                        icones.push(icone.0 as isize);
                    }
                    for (k, c) in b.dica.encode_utf16().take(259).enumerate() {
                        t.szTip[k] = c;
                    }
                    t
                })
                .collect();
            let janela = HWND(hwnd as *mut core::ffi::c_void);
            let ja_postos = self.postos().contains_key(&hwnd);
            // SAFETY: a janela é a do form (um `HWND` que já não existe só faz o Windows recusar);
            // os botões vivem até a volta.
            let resultado = unsafe {
                if ja_postos {
                    lista.ThumbBarUpdateButtons(janela, &botoes)
                } else {
                    lista.ThumbBarAddButtons(janela, &botoes)
                }
            };
            match resultado {
                Ok(()) => {
                    let antigos = self.postos().insert(hwnd, icones).unwrap_or_default();
                    destruir(antigos);
                    true
                }
                Err(erro) => {
                    tracing::debug!(
                        "miniatura: o Windows recusou os botões ({}): {}",
                        if ja_postos { "atualizar" } else { "acrescentar" },
                        erro.message()
                    );
                    destruir(icones);
                    false
                }
            }
        }

        fn botao_recriado(&self, hwnd: isize) {
            let antigos = self.postos().remove(&hwnd).unwrap_or_default();
            destruir(antigos);
        }

        fn esquecer(&self, hwnd: isize) {
            self.botao_recriado(hwnd);
        }
    }

    pub(super) fn e_o_botao_criado(mensagem: u32) -> bool {
        static NUMERO: OnceLock<u32> = OnceLock::new();
        // SAFETY: registra (ou obtém) o número da mensagem pelo nome.
        let numero = *NUMERO.get_or_init(|| unsafe { RegisterWindowMessageW(&HSTRING::from("TaskbarButtonCreated")) });
        numero != 0 && mensagem == numero
    }
}

#[cfg(not(windows))]
mod imp {
    use super::{BarraDaMiniatura, BotaoDaMiniatura};

    #[derive(Default)]
    pub(super) struct MiniaturaDoSistema;

    impl BarraDaMiniatura for MiniaturaDoSistema {
        fn definir(&self, _hwnd: isize, _botoes: &[BotaoDaMiniatura]) -> bool {
            false
        }

        fn botao_recriado(&self, _hwnd: isize) {}

        fn esquecer(&self, _hwnd: isize) {}
    }

    pub(super) fn e_o_botao_criado(_mensagem: u32) -> bool {
        false
    }
}

/// Só os sinais (nenhum teste chama o `ITaskbarList3`: a barra de quem roda o teste não muda).
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn os_sinais_escondem_e_travam() {
        assert_eq!(sinais(true, true), 0, "o THBF_ENABLED");
        assert_eq!(sinais(false, true), 0x8, "o THBF_HIDDEN");
        assert_eq!(sinais(true, false), 0x1, "o THBF_DISABLED");
        assert_eq!(sinais(false, false), 0x9);
    }

    #[cfg(windows)]
    #[test]
    fn os_sinais_sao_os_do_windows() {
        use windows::Win32::UI::Shell::{THBF_DISABLED, THBF_ENABLED, THBF_HIDDEN};
        assert_eq!(sinais(true, true), THBF_ENABLED.0);
        assert_eq!(sinais(false, true), THBF_HIDDEN.0);
        assert_eq!(sinais(true, false), THBF_DISABLED.0);
    }

    #[test]
    fn uma_mensagem_qualquer_nao_e_a_do_botao_criado() {
        assert!(!e_o_botao_criado(0x0111), "o WM_COMMAND");
        assert!(!e_o_botao_criado(0));
    }
}
