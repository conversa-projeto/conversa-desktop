//! Os argumentos da linha de comando do app (os do começo e os que outra instância repassa pela
//! instância única, 1.17): o [`ARGUMENTO_MINIMIZADO`] do iniciar com o Windows (TODO 5.7).
//!
//! Vêm de fora (o atalho, o registro, outro programa): o que não é conhecido é ignorado, e nada
//! deles vai ao registro do app, só quantos são.

use crate::iniciar_com_o_windows::ARGUMENTO_MINIMIZADO;

/// O que os argumentos pedem.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ArgumentosDoApp {
    /// Abrir só na bandeja, sem janela (o iniciar com o Windows, 5.7).
    pub minimizado: bool,
    /// Quantos argumentos ficaram de fora (desconhecidos).
    pub ignorados: usize,
}

impl ArgumentosDoApp {
    /// Lê os `argumentos` (sem o nome do executável).
    pub fn ler(argumentos: &[String]) -> Self {
        let mut lidos = Self::default();
        for argumento in argumentos {
            if argumento == ARGUMENTO_MINIMIZADO {
                lidos.minimizado = true;
            } else {
                lidos.ignorados += 1;
            }
        }
        lidos
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn ler(argumentos: &[&str]) -> ArgumentosDoApp {
        ArgumentosDoApp::ler(&argumentos.iter().map(|a| (*a).to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn o_minimizado_so_com_o_argumento_exato() {
        assert_eq!(ler(&[]), ArgumentosDoApp::default());
        assert!(ler(&["--minimizado"]).minimizado);
        for outro in [
            "--MINIMIZADO",
            "-minimizado",
            "--minimizado=1",
            " --minimizado",
            "minimizado",
        ] {
            let lidos = ler(&[outro]);
            assert!(!lidos.minimizado, "{outro:?}");
            assert_eq!(lidos.ignorados, 1, "{outro:?}");
        }
        assert_eq!(
            ler(&["--outro", "--minimizado"]),
            ArgumentosDoApp {
                minimizado: true,
                ignorados: 1
            }
        );
    }
}
