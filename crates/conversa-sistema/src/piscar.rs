//! Piscar o botão da janela na barra de tarefas (TODO 5.6, FC-616, DSK-11; o contorno da IR-20):
//! o `FlashWindowEx` pelo `HWND` da janela (o Aylis dá o `hwnd` do form, `aylis::platform::win`).
//! Atrás do *trait* [`PiscarJanela`]: no app, o [`do_sistema`]; nos testes, o `PiscarFalso` do
//! `conversa-testes` (nenhum teste pisca a barra de verdade).
//!
//! - [`Piscada::Algumas`]: a mensagem nova com a janela sem o foco: algumas piscadas, e o botão
//!   fica aceso até a janela vir para a frente (o Windows apaga sozinho ao focar).
//! - [`Piscada::Continua`]: a chamada recebida (Etapa 6): pisca até [`PiscarJanela::parar`] (atender
//!   ou recusar), mesmo com a janela focada.

use std::sync::Arc;

/// Quantas vezes o botão pisca na mensagem nova (depois fica aceso até o foco).
pub const PISCADAS_DA_MENSAGEM: u32 = 3;

/// Como a janela pisca.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Piscada {
    /// Algumas vezes, e aceso até a janela vir para a frente (a mensagem nova).
    Algumas,
    /// Sem parar, até o [`PiscarJanela::parar`] (a chamada recebida).
    Continua,
}

/// Quem pisca o botão da janela `hwnd` (o `HWND` como número) na barra de tarefas.
pub trait PiscarJanela: Send + Sync {
    fn piscar(&self, hwnd: isize, piscada: Piscada);
    /// Para de piscar e apaga o botão.
    fn parar(&self, hwnd: isize);
}

/// O do sistema: o `FlashWindowEx` no Windows; nos outros, nada (ainda).
pub fn do_sistema() -> Arc<dyn PiscarJanela> {
    Arc::new(PiscarDoSistema)
}

struct PiscarDoSistema;

impl PiscarJanela for PiscarDoSistema {
    fn piscar(&self, hwnd: isize, piscada: Piscada) {
        imp::piscar(hwnd, Some(piscada));
    }

    fn parar(&self, hwnd: isize) {
        imp::piscar(hwnd, None);
    }
}

#[cfg(windows)]
mod imp {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        FLASHW_ALL, FLASHW_STOP, FLASHW_TIMER, FLASHW_TIMERNOFG, FLASHW_TRAY, FLASHWINFO, FLASHWINFO_FLAGS,
        FlashWindowEx,
    };

    use super::{PISCADAS_DA_MENSAGEM, Piscada};

    /// Os sinais do `FLASHWINFO` e quantas piscadas (`None`: para).
    fn sinais(piscada: Option<Piscada>) -> (FLASHWINFO_FLAGS, u32) {
        match piscada {
            // O botão da barra (não a barra de título, que a janela focada mostraria): pisca as
            // vezes e fica aceso até a janela vir para a frente.
            Some(Piscada::Algumas) => (FLASHW_TRAY | FLASHW_TIMERNOFG, PISCADAS_DA_MENSAGEM),
            // A barra de título e o botão, sem parar, até o `FLASHW_STOP`.
            Some(Piscada::Continua) => (FLASHW_ALL | FLASHW_TIMER, 0),
            None => (FLASHW_STOP, 0),
        }
    }

    /// `None`: para. O retorno do `FlashWindowEx` diz se a janela estava acesa antes, não se deu
    /// certo: não há o que conferir.
    pub(super) fn piscar(hwnd: isize, piscada: Option<Piscada>) {
        let (flags, vezes) = sinais(piscada);
        let info = FLASHWINFO {
            cbSize: u32::try_from(std::mem::size_of::<FLASHWINFO>()).unwrap_or(u32::MAX),
            hwnd: HWND(hwnd as *mut core::ffi::c_void),
            dwFlags: flags,
            uCount: vezes,
            // O ritmo do cursor do sistema.
            dwTimeout: 0,
        };
        // SAFETY: o `FLASHWINFO` vive até a volta; um `HWND` que já não existe só faz o Windows
        // não piscar nada.
        let _ = unsafe { FlashWindowEx(&info) };
    }

    /// Só os sinais (nenhum teste chama o `FlashWindowEx`: a barra de quem roda o teste não pisca).
    #[cfg(test)]
    mod testes {
        use super::*;

        #[test]
        fn a_mensagem_pisca_o_botao_ate_o_foco_e_a_chamada_tudo_ate_parar() {
            assert_eq!(
                sinais(Some(Piscada::Algumas)),
                (FLASHW_TRAY | FLASHW_TIMERNOFG, PISCADAS_DA_MENSAGEM)
            );
            assert_eq!(sinais(Some(Piscada::Continua)), (FLASHW_ALL | FLASHW_TIMER, 0));
            assert_eq!(sinais(None), (FLASHW_STOP, 0));
            assert_eq!(PISCADAS_DA_MENSAGEM, 3);
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::Piscada;

    pub(super) fn piscar(_hwnd: isize, _piscada: Option<Piscada>) {}
}
