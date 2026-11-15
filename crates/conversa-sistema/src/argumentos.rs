//! Os argumentos da linha de comando do app (os do começo e os que outra instância repassa pela
//! instância única, 1.17): o [`ARGUMENTO_MINIMIZADO`] do iniciar com o Windows (TODO 5.7) e o link
//! do `conversa://` (TODO 5.8, o [`crate::protocolo`]).
//!
//! Vêm de fora (o atalho, o registro, o navegador, outro programa): o que não é conhecido é
//! ignorado, o link fora do formato é recusado, e nada deles vai ao registro do app, só quantos são.

use crate::iniciar_com_o_windows::ARGUMENTO_MINIMIZADO;
use crate::protocolo::{LeituraDoLink, LinkDoConversa, ler_link};

/// O que os argumentos pedem.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ArgumentosDoApp {
    /// Abrir só na bandeja, sem janela (o iniciar com o Windows, 5.7). Com um link do
    /// `conversa://` (bom ou recusado), não vale: quem clica num link quer ver o app.
    pub minimizado: bool,
    /// O link do `conversa://` (5.8): só quando há **um**, no formato, e nenhum recusado.
    pub link: Option<LinkDoConversa>,
    /// Quantos argumentos do `conversa://` ficaram de fora (fora do formato, ou mais de um link):
    /// com algum, nenhum link abre.
    pub recusados: usize,
    /// Quantos argumentos ficaram de fora (desconhecidos).
    pub ignorados: usize,
}

impl ArgumentosDoApp {
    /// Lê os `argumentos` (sem o nome do executável).
    pub fn ler(argumentos: &[String]) -> Self {
        let mut lidos = Self::default();
        let mut links = Vec::new();
        for argumento in argumentos {
            if argumento == ARGUMENTO_MINIMIZADO {
                lidos.minimizado = true;
                continue;
            }
            match ler_link(argumento) {
                LeituraDoLink::NaoE => lidos.ignorados += 1,
                LeituraDoLink::Recusado => lidos.recusados += 1,
                LeituraDoLink::Link(link) => links.push(link),
            }
        }
        if lidos.recusados == 0 && links.len() == 1 {
            lidos.link = links.pop();
        } else {
            lidos.recusados += links.len();
        }
        if lidos.link.is_some() || lidos.recusados > 0 {
            lidos.minimizado = false;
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
                ignorados: 1,
                ..ArgumentosDoApp::default()
            }
        );
    }

    #[test]
    fn um_link_bom_abre_e_tira_o_minimizado() {
        let link = Some(LinkDoConversa {
            conversa_id: 12,
            mensagem_id: Some(345),
        });
        assert_eq!(
            ler(&["conversa://conversa/12?mensagem=345"]),
            ArgumentosDoApp {
                link,
                ..ArgumentosDoApp::default()
            }
        );
        assert_eq!(
            ler(&["--minimizado", "conversa://conversa/12?mensagem=345", "--outro"]),
            ArgumentosDoApp {
                link,
                ignorados: 1,
                ..ArgumentosDoApp::default()
            },
            "quem clica no link quer a janela"
        );
    }

    #[test]
    fn com_um_recusado_ou_dois_links_nada_abre() {
        let recusado = ler(&["conversa://conversa/../12"]);
        assert_eq!(recusado.link, None);
        assert_eq!(recusado.recusados, 1);
        assert_eq!(
            ler(&["--minimizado", "conversa://conversa/x"]),
            ArgumentosDoApp {
                recusados: 1,
                ..ArgumentosDoApp::default()
            }
        );
        assert_eq!(
            ler(&["conversa://conversa/12", "conversa://conversa/13"]),
            ArgumentosDoApp {
                recusados: 2,
                ..ArgumentosDoApp::default()
            },
            "dois links: qual? nenhum"
        );
        assert_eq!(
            ler(&["conversa://conversa/12", "conversa://conversa/-1"]),
            ArgumentosDoApp {
                recusados: 2,
                ..ArgumentosDoApp::default()
            },
            "o bom junto com o recusado também não abre"
        );
        // O link de outro esquema não é do Conversa: só ignorado.
        assert_eq!(
            ler(&["https://conversa/12"]),
            ArgumentosDoApp {
                ignorados: 1,
                ..ArgumentosDoApp::default()
            }
        );
    }
}
