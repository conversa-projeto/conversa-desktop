//! A janela principal numa janela de verdade (TODO 2.1, FC-228): as capturas que o teste sem
//! janela (`tests/navegacao.rs`) não tira, desenhadas pelo renderizador da plataforma.
//!
//! ```text
//! cargo run -p conversa --example janela_principal -- --capturas target/capturas
//! ```
//!
//! - `--capturas <pasta>`: grava `principal-chat-1280x800.png`, `principal-chat-720x480.png`
//!   (a largura mínima), `principal-atividades-1280x800.png` (uma seção ainda sem tela) e
//!   `principal-config-1280x800.png` (as Configurações, com o "Sair da conta" no pé; 2.4) e
//!   fecha. Sem ele, a janela fica aberta;
//! - `--atividades N`: o contador da barra (padrão: 3).
//!
//! Sem o núcleo: o assistente do servidor não abre, e a lista e a conversa ficam vazias até as
//! etapas delas. A pessoa da barra é de exemplo.

use std::error::Error;
use std::path::PathBuf;
use std::time::Duration;

use aylis::core::{ComponentId, Ui};
use conversa::componentes::avatar::inicial_do_nome;
use conversa::generated::FrmPrincipal;
use conversa::telas::principal::Secao;
use conversa::telas::principal::ligacao::{mostrar_atividades, mostrar_secao};

/// Quanto esperar a janela abrir (e a plataforma pôr o desenho fora da tela) antes das capturas.
const ESPERA_PARA_ABRIR: Duration = Duration::from_millis(800);
/// Quanto esperar a troca de seção assentar (as cores do botão marcado mudam com animação).
const ESPERA_DA_TROCA: Duration = Duration::from_millis(500);

/// As capturas: a seção, a largura e a altura.
const CAPTURAS: [(Secao, f32, f32); 4] = [
    (Secao::Chat, 1280.0, 800.0),
    (Secao::Chat, 720.0, 480.0),
    (Secao::Atividades, 1280.0, 800.0),
    (Secao::Configuracoes, 1280.0, 800.0),
];

#[derive(Debug)]
struct Opcoes {
    capturas: Option<PathBuf>,
    atividades: i64,
}

fn main() -> Result<(), Box<dyn Error>> {
    let opcoes = ler_opcoes()?;
    let mut app = conversa::app()?;
    let form = FrmPrincipal::components(&app.ui)
        .ok_or("sem a janela principal")?
        .form
        .id;
    preencher(&mut app.ui, opcoes.atividades);
    if let Some(pasta) = opcoes.capturas {
        std::fs::create_dir_all(&pasta)?;
        let poster = app.ui.poster();
        std::thread::Builder::new().name("capturas".into()).spawn(move || {
            std::thread::sleep(ESPERA_PARA_ABRIR);
            for (secao, largura, altura) in CAPTURAS {
                poster.post_to(form, move |ui| mostrar_secao(ui, secao));
                std::thread::sleep(ESPERA_DA_TROCA);
                let pasta = pasta.clone();
                poster.post_to(form, move |ui| capturar(ui, form, &pasta, secao, largura, altura));
            }
            poster.post_to(form, move |ui| {
                ui.close(form);
            });
        })?;
    }
    app.run()?;
    Ok(())
}

/// A pessoa de exemplo na barra (a inicial e a bolinha) e as atividades pendentes. O `Avatar`
/// do Aylis põe duas iniciais (IR-31): recebe só a primeira, como no web.
fn preencher(ui: &mut Ui, atividades: i64) {
    if let Some(c) = FrmPrincipal::components(ui) {
        c.avtPerfil.set_display_name(ui, inicial_do_nome("Ana Souza"));
        c.avtPerfil.set_presence(ui, "online");
    }
    mostrar_atividades(ui, atividades);
}

/// Grava a janela de `largura` x `altura` com a `secao` à mostra.
fn capturar(ui: &mut Ui, form: ComponentId, pasta: &std::path::Path, secao: Secao, largura: f32, altura: f32) {
    let nome = format!("principal-{}-{largura}x{altura}.png", secao.id());
    match ui.render_png(form, largura, altura, 1.0) {
        Some(png) => match std::fs::write(pasta.join(&nome), png) {
            Ok(()) => println!("{}", pasta.join(&nome).display()),
            Err(erro) => eprintln!("{nome}: {erro}"),
        },
        None => eprintln!("{nome}: sem o desenho fora da tela nesta plataforma"),
    }
}

fn ler_opcoes() -> Result<Opcoes, Box<dyn Error>> {
    let mut opcoes = Opcoes {
        capturas: None,
        atividades: 3,
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--capturas" => opcoes.capturas = Some(args.next().ok_or("--capturas pede a pasta")?.into()),
            "--atividades" => {
                let n = args.next().ok_or("--atividades pede o número")?;
                opcoes.atividades = n.parse().map_err(|_| "--atividades pede um número")?;
            }
            outro => return Err(format!("opção desconhecida: {outro}").into()),
        }
    }
    Ok(opcoes)
}
