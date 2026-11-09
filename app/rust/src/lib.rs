//! Conversa: o aplicativo. Criado pela IDE do Iron (o código é seu; o que a IDE refaz fica
//! em `generated/`).

/// O que a IDE gera: as structs dos forms, o acesso tipado e o registro (e os arquivos
/// dos forms, em `src/forms/`).
#[path = "../generated/mod.rs"]
pub mod generated;

/// Cria o aplicativo: tema, idioma, assets e os forms marcados como "criar no início",
/// com os handlers de todos os forms registrados.
///
/// No desenvolvimento os arquivos vêm da pasta do projeto; no aplicativo publicado,
/// de dentro do executável.
pub fn app() -> Result<iron::Application, iron::Error> {
    let mut app = iron::Application::bundled(iron::include_project!())?;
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
