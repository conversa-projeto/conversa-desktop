//! A vitrine dos componentes base (TODO 1.6) numa janela de verdade: o desenho que o teste sem
//! janela (`tests/componentes.rs`) não vê, com o texto no modo `core` do projeto e a foto PNG.
//!
//! ```text
//! cargo run -p conversa --features dev --example vitrine -- --estado erro --faixa --dialogo perigo --fechar-em 3
//! ```
//!
//! - `--estado carregando|vazio|erro|conteudo` (padrão: `carregando`, o do começo);
//! - `--faixa`: mostra a faixa de erro;
//! - `--dialogo comum|perigo|aviso`: abre o diálogo por cima;
//! - `--fechar-em N`: fecha N segundos depois de montar (sem ele, fica aberta).
//!
//! Com a feature `dev`, `AYLIS_SNAPSHOT=<pasta>` grava o último quadro de cada janela em
//! `<pasta>/frmComponentes.png` (e `<pasta>/frmConfirmacao.png` com o diálogo).

use std::error::Error;
use std::time::Duration;

use aylis::core::{ModalResult, Ui};
use conversa::componentes::dialogos;
use conversa::generated::{FrmComponentes, FrmComponentesComponents};

/// Quanto esperar a janela abrir (e o `form_show` montar os avatares) antes dos cliques.
const ESPERA_PARA_MONTAR: Duration = Duration::from_millis(600);

#[derive(Debug, Default)]
struct Opcoes {
    estado: Option<String>,
    faixa: bool,
    dialogo: Option<String>,
    fechar_em: Option<u64>,
}

fn main() -> Result<(), Box<dyn Error>> {
    let opcoes = ler_opcoes()?;
    let mut app = conversa::app()?;
    let form = FrmComponentes::create(&mut app.ui)?;
    app.main_form = form;
    let poster = app.ui.poster();

    std::thread::Builder::new().name("vitrine".into()).spawn(move || {
        std::thread::sleep(ESPERA_PARA_MONTAR);
        let fechar_em = opcoes.fechar_em;
        poster.post_to(form, move |ui| {
            if let Some(c) = FrmComponentes::components_of(ui, form) {
                montar(ui, c, &opcoes);
            }
        });
        if let Some(segundos) = fechar_em {
            std::thread::sleep(Duration::from_secs(segundos));
            poster.post_to(form, move |ui| {
                // Com o diálogo modal aberto, a janela de baixo não fecha: ele sai antes.
                if let Some(dialogo) = dialogos::aberto(ui) {
                    ui.set_modal_result(dialogo, ModalResult::Cancel);
                }
                ui.close(form);
            });
        }
    })?;

    app.run()?;
    Ok(())
}

/// Clica nos botões da vitrine, como a pessoa faria: a faixa, o estado e, por último, o diálogo.
fn montar(ui: &mut Ui, c: FrmComponentesComponents, opcoes: &Opcoes) {
    if opcoes.faixa {
        ui.click(c.btnFaixa.id);
    }
    let estado = match opcoes.estado.as_deref() {
        Some("vazio") => Some(c.btnVazio),
        Some("erro") => Some(c.btnErro),
        Some("conteudo") => Some(c.btnConteudo),
        _ => None,
    };
    if let Some(botao) = estado {
        ui.click(botao.id);
    }
    let dialogo = match opcoes.dialogo.as_deref() {
        Some("comum") => Some(c.btnConfirmar),
        Some("perigo") => Some(c.btnPerigo),
        Some("aviso") => Some(c.btnAviso),
        _ => None,
    };
    if let Some(botao) = dialogo {
        ui.click(botao.id);
    }
}

fn ler_opcoes() -> Result<Opcoes, Box<dyn Error>> {
    let mut opcoes = Opcoes::default();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--estado" => opcoes.estado = Some(args.next().ok_or("--estado pede o nome do estado")?),
            "--faixa" => opcoes.faixa = true,
            "--dialogo" => opcoes.dialogo = Some(args.next().ok_or("--dialogo pede o tipo do diálogo")?),
            "--fechar-em" => {
                let segundos = args.next().ok_or("--fechar-em pede os segundos")?;
                opcoes.fechar_em = Some(segundos.parse().map_err(|_| "--fechar-em pede um número de segundos")?);
            }
            outro => return Err(format!("opção desconhecida: {outro}").into()),
        }
    }
    Ok(opcoes)
}
