//! Conversa: o aplicativo. Criado pela IDE do Iron (o código é seu; o que a IDE refaz fica
//! em `generated/`).

/// O que a IDE gera: as structs dos forms, o acesso tipado e o registro (e os arquivos
/// dos forms, em `src/forms/`).
#[path = "../generated/mod.rs"]
pub mod generated;

/// A ligação das telas com o núcleo: o estado da tela, a ponte e os ViewModels (TODO 1.5).
pub mod telas;

/// Os componentes base: avatar, diálogos, faixa de aviso e estados (TODO 1.6).
pub mod componentes;

/// Os textos que a tela mostra para os erros do núcleo (TODO 1.7: o certificado recusado).
pub mod mensagens;

use conversa_dados::Nucleo;

/// Cria o aplicativo: tema, idioma, assets e os forms marcados como "criar no início",
/// com os handlers de todos os forms registrados. Sem o núcleo: para os testes de tela que não
/// precisam dele (o `main` usa o [`app_com`]).
///
/// No desenvolvimento os arquivos vêm da pasta do projeto; no aplicativo publicado,
/// de dentro do executável.
pub fn app() -> Result<iron::Application, iron::Error> {
    montar(None)
}

/// O aplicativo com o núcleo (doc 07 §3.8): as telas o pegam do `Ui` com [`telas::nucleo`].
pub fn app_com(nucleo: Nucleo) -> Result<iron::Application, iron::Error> {
    montar(Some(nucleo))
}

fn montar(nucleo: Option<Nucleo>) -> Result<iron::Application, iron::Error> {
    let mut app = iron::Application::bundled(iron::include_project!())?;
    // Antes do registro dos forms: o principal já existe, e a instância dele nasce no `register`.
    app.ui.extension::<telas::NucleoDoApp>().0 = nucleo;
    // As classes do app (o `AvatarConversa`). Os forms do JSON não as usam (a tela cria pelo
    // código: `componentes::avatar`), então vir depois dos forms do início não atrapalha.
    componentes::registrar(&mut app.ui);
    generated::register(&mut app.ui);
    Ok(app)
}

/// Android: a NativeActivity carrega a biblioteca e chama esta função.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(android: iron::platform::android::AndroidApp) {
    iron::run_android(android, app);
}

/// Navegador: a página chama esta função depois de carregar o WebAssembly.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn iron_start() {
    iron::run_web(app);
}
