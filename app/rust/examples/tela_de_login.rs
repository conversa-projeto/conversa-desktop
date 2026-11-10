//! A tela de login numa janela de verdade (TODO 2.2, FC-200): as capturas que o teste sem janela
//! (`tests/tela_de_login.rs`) não tira, desenhadas pelo renderizador da plataforma.
//!
//! ```text
//! cargo run -p conversa --example tela_de_login -- --capturas target/capturas
//! ```
//!
//! - `--capturas <pasta>`: grava `login-1280x800.png`, `login-720x480.png` (a janela mínima, com a
//!   rolagem), `login-entrando-1280x800.png` e `login-erro-1280x800.png` e fecha. Sem ele, a
//!   janela fica aberta: qualquer usuário e senha recebem o "Senha incorreta!".
//!
//! O servidor é o falso do `conversa-testes`, em `127.0.0.1`, e o núcleo fica só na memória:
//! nada sai da máquina, e nada é gravado.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::time::Duration;

use conversa::generated::{FrmLogin, FrmLoginComponents, FrmPrincipal};
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_testes::{RespostaFalsa, ServidorHttpFalso};
use iron::core::{ComponentId, EventArgs, Ui};

/// Quanto esperar a janela abrir (e a plataforma pôr o desenho fora da tela) antes das capturas.
const ESPERA_PARA_ABRIR: Duration = Duration::from_millis(800);
/// Quanto esperar o estado novo chegar à tela (e a animação do botão assentar).
const ESPERA_DO_ESTADO: Duration = Duration::from_millis(500);
/// Quanto a resposta do "Entrando..." demora.
const DEMORA_DO_LOGIN: Duration = Duration::from_secs(2);

fn main() -> Result<(), Box<dyn Error>> {
    let capturas = ler_opcoes()?;
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?;
    let servidor = rt.block_on(ServidorHttpFalso::subir());
    // Qualquer login: recusado (o do "Entrando..." demora).
    servidor.despachar(|requisicao| {
        (requisicao.caminho() == "/api/login")
            .then(|| RespostaFalsa::json(401, r#"{"error":"Senha incorreta!"}"#).com_atraso(DEMORA_DO_LOGIN))
    });
    let nucleo = Nucleo::montar(rt.handle().clone(), ConfigDoNucleo::default())?;
    let config = ServerConfig::a_partir_de(&servidor.url("/")).ok_or("o endereço do servidor falso")?;
    nucleo.servidor().salvar(config)?;

    let app = conversa::app_com(nucleo)?;
    let form = FrmPrincipal::components(&app.ui)
        .ok_or("sem a janela principal")?
        .form
        .id;
    if let Some(pasta) = capturas {
        std::fs::create_dir_all(&pasta)?;
        let poster = app.ui.poster();
        std::thread::Builder::new().name("capturas".into()).spawn(move || {
            std::thread::sleep(ESPERA_PARA_ABRIR);
            let captura = |nome: &'static str, largura: f32, altura: f32| {
                let pasta = pasta.clone();
                poster.post_to(form, move |ui| capturar(ui, form, &pasta, nome, largura, altura));
            };
            captura("login", 1280.0, 800.0);
            captura("login", 720.0, 480.0);
            poster.post_to(form, |ui| entrar(ui, "ana.souza", "senha-de-exemplo"));
            std::thread::sleep(ESPERA_DO_ESTADO);
            captura("login-entrando", 1280.0, 800.0);
            std::thread::sleep(DEMORA_DO_LOGIN);
            captura("login-erro", 1280.0, 800.0);
            poster.post_to(form, move |ui| {
                ui.close(form);
            });
        })?;
    }
    app.run()?;
    Ok(())
}

/// O login embutido na janela principal.
fn login(ui: &Ui) -> Option<FrmLoginComponents> {
    let principal = FrmPrincipal::components(ui)?;
    let raiz = *ui.children(principal.pnlEntrada.id).first()?;
    FrmLogin::components_of(ui, raiz)
}

/// Como a pessoa: digita nos campos e clica em "Entrar".
fn entrar(ui: &mut Ui, usuario: &str, senha: &str) {
    let Some(c) = login(ui) else {
        eprintln!("sem a tela de login");
        return;
    };
    c.edtUsuario.set_text(ui, usuario);
    ui.fire(c.edtUsuario.id, "on_change", &EventArgs::None);
    c.edtSenha.set_text(ui, senha);
    ui.fire(c.edtSenha.id, "on_change", &EventArgs::None);
    ui.click(c.btnEntrar.id);
}

/// Grava a janela de `largura` x `altura`.
fn capturar(ui: &mut Ui, form: ComponentId, pasta: &Path, nome: &str, largura: f32, altura: f32) {
    let arquivo = format!("{nome}-{largura}x{altura}.png");
    match ui.render_png(form, largura, altura, 1.0) {
        Some(png) => match std::fs::write(pasta.join(&arquivo), png) {
            Ok(()) => println!("{}", pasta.join(&arquivo).display()),
            Err(erro) => eprintln!("{arquivo}: {erro}"),
        },
        None => eprintln!("{arquivo}: sem o desenho fora da tela nesta plataforma"),
    }
}

fn ler_opcoes() -> Result<Option<PathBuf>, Box<dyn Error>> {
    let mut capturas = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--capturas" => capturas = Some(args.next().ok_or("--capturas pede a pasta")?.into()),
            outro => return Err(format!("opção desconhecida: {outro}").into()),
        }
    }
    Ok(capturas)
}
