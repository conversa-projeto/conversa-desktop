//! Os argumentos da linha de comando do app (os do começo e os que outra instância repassa pela
//! instância única, 1.17): o [`ARGUMENTO_MINIMIZADO`] do iniciar com o Windows (TODO 5.7) e o link
//! do `conversa://` (TODO 5.8, o [`crate::protocolo`]); as tarefas da Jump List (TODO 9.10,
//! DSK-28): o [`ARGUMENTO_NOVA_CONVERSA`] e o [`ARGUMENTO_SAIR`]; o toque no toast pelo ativador
//! COM (IR-19, o [`crate::ativador`]): o `-ToastActivated` (o `-Embedding` do COM fica de fora) e o
//! toque que outra instância repassa.
//!
//! Vêm de fora (o atalho, o registro, o navegador, outro programa): o que não é conhecido é
//! ignorado, o link fora do formato é recusado, e nada deles vai ao registro do app, só quantos são.

use crate::ativador::{ARGUMENTO_DO_ATIVADOR, ARGUMENTO_DO_COM, ToqueNoToast};
use crate::iniciar_com_o_windows::ARGUMENTO_MINIMIZADO;
use crate::protocolo::{LeituraDoLink, LinkDoConversa, ler_link};

/// A tarefa "Nova conversa" da Jump List (o menu do clique direito no botão da barra de tarefas):
/// o app vem para a frente com a busca da lista (a "Nova conversa" do web, o mesmo do Ctrl+K).
pub const ARGUMENTO_NOVA_CONVERSA: &str = "--nova-conversa";

/// A tarefa "Sair do Conversa" da Jump List: o mesmo do "Sair do Conversa" da bandeja. Com o app
/// fechado (a Jump List fica no botão fixado), a instância que abre sai sem abrir nada.
pub const ARGUMENTO_SAIR: &str = "--sair";

/// O que os argumentos pedem.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ArgumentosDoApp {
    /// Abrir só na bandeja, sem janela (o iniciar com o Windows, 5.7). Com um link do
    /// `conversa://` (bom ou recusado) ou a "Nova conversa", não vale: quem pede quer ver o app.
    pub minimizado: bool,
    /// A "Nova conversa" da Jump List (9.10).
    pub nova_conversa: bool,
    /// O "Sair do Conversa" da Jump List (9.10): vale sobre todo o resto (nada abre).
    pub sair: bool,
    /// O link do `conversa://` (5.8): só quando há **um**, no formato, e nenhum recusado.
    pub link: Option<LinkDoConversa>,
    /// O app começado pelo COM para um toque no toast (o `-ToastActivated` do ativador, IR-19): sobe
    /// na bandeja, sem janela, como o `--minimizado`, e o toque chega pelo ativador.
    pub ativador: bool,
    /// O toque no toast que outra instância recebeu do ativador e repassou (o
    /// [`ToqueNoToast::para_repassar`]).
    pub toque: Option<ToqueNoToast>,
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
        let mut toque = ToqueNoToast::default();
        for argumento in argumentos {
            if argumento == ARGUMENTO_MINIMIZADO {
                lidos.minimizado = true;
                continue;
            }
            if argumento == ARGUMENTO_NOVA_CONVERSA {
                lidos.nova_conversa = true;
                continue;
            }
            if argumento == ARGUMENTO_SAIR {
                lidos.sair = true;
                continue;
            }
            if argumento == ARGUMENTO_DO_ATIVADOR {
                lidos.ativador = true;
                continue;
            }
            if argumento.eq_ignore_ascii_case(ARGUMENTO_DO_COM) || argumento.eq_ignore_ascii_case("/Embedding") {
                // O que o COM acrescenta ao começar o servidor local: nada a fazer.
                continue;
            }
            if toque.ler_argumento(argumento) {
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
        if !toque.argumentos.is_empty() {
            lidos.toque = Some(toque);
        }
        // O toque no toast (pelo COM ou repassado) sobe sem janela: quem decide é a ação dele.
        if lidos.ativador || lidos.toque.is_some() {
            lidos.minimizado = true;
        }
        if lidos.link.is_some() || lidos.recusados > 0 || lidos.nova_conversa {
            lidos.minimizado = false;
        }
        if lidos.sair {
            // Sair vale sobre todo o resto: nada abre nem vem para a frente.
            lidos.minimizado = false;
            lidos.nova_conversa = false;
            lidos.link = None;
            lidos.toque = None;
            lidos.ativador = false;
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

    #[test]
    fn as_tarefas_da_jump_list_so_com_o_argumento_exato() {
        assert_eq!(
            ler(&["--nova-conversa"]),
            ArgumentosDoApp {
                nova_conversa: true,
                ..ArgumentosDoApp::default()
            }
        );
        assert_eq!(
            ler(&["--sair"]),
            ArgumentosDoApp {
                sair: true,
                ..ArgumentosDoApp::default()
            }
        );
        for outro in [
            "--NOVA-CONVERSA",
            "--nova",
            "--sair=1",
            "sair",
            " --sair",
            "--nova-conversa ",
        ] {
            let lidos = ler(&[outro]);
            assert!(!lidos.nova_conversa && !lidos.sair, "{outro:?}");
            assert_eq!(lidos.ignorados, 1, "{outro:?}");
        }
    }

    #[test]
    fn a_nova_conversa_tira_o_minimizado_e_o_sair_vale_sobre_tudo() {
        assert_eq!(
            ler(&["--minimizado", "--nova-conversa"]),
            ArgumentosDoApp {
                nova_conversa: true,
                ..ArgumentosDoApp::default()
            },
            "quem pede a nova conversa quer ver o app"
        );
        let link = ler(&["--nova-conversa", "conversa://conversa/12"]);
        assert!(link.nova_conversa && link.link.is_some(), "os dois valem");
        assert_eq!(
            ler(&["--minimizado", "--nova-conversa", "conversa://conversa/12", "--sair"]),
            ArgumentosDoApp {
                sair: true,
                ..ArgumentosDoApp::default()
            },
            "sair: nada abre"
        );
    }

    #[test]
    fn o_comeco_pelo_ativador_sobe_na_bandeja_e_o_embedding_fica_de_fora() {
        for argumentos in [
            &["-ToastActivated"][..],
            &["-ToastActivated", "-Embedding"][..],
            &["-ToastActivated", "/Embedding"][..],
        ] {
            assert_eq!(
                ler(argumentos),
                ArgumentosDoApp {
                    ativador: true,
                    minimizado: true,
                    ..ArgumentosDoApp::default()
                },
                "{argumentos:?}"
            );
        }
        for outro in ["-toastactivated", "--ToastActivated", "-ToastActivated=1"] {
            let lidos = ler(&[outro]);
            assert!(!lidos.ativador && !lidos.minimizado, "{outro:?}");
            assert_eq!(lidos.ignorados, 1, "{outro:?}");
        }
        assert!(!ler(&["-ToastActivated", "--sair"]).ativador, "sair vale sobre tudo");
    }

    #[test]
    fn o_toque_repassado_volta_com_o_texto_e_sem_janela() {
        let toque = ToqueNoToast {
            argumentos: "toast;acao=responder;conversa=42".into(),
            entradas: vec![("resposta".into(), "oi --sair conversa://conversa/1".into())],
        };
        let lidos = ArgumentosDoApp::ler(&toque.para_repassar());
        assert_eq!(
            lidos,
            ArgumentosDoApp {
                toque: Some(toque.clone()),
                minimizado: true,
                ..ArgumentosDoApp::default()
            },
            "o texto não vira argumento"
        );
        // Só a entrada, sem o toque: nada.
        assert_eq!(ler(&["--entrada-do-toast=resposta=oi"]), ArgumentosDoApp::default());
    }
}
