//! Embute o projeto (forms, temas, assets) no executável. Gerado pela IDE do Aylis (que só o cria
//! se faltar). O manifesto do Windows é do app (TODO 1.17).

fn main() {
    aylis_build::project();
    manifesto_do_windows();
}

/// O manifesto do Windows no `.exe` (TODO 1.17, FC-115; o contorno da IR-23 até o `aylis-build`
/// fazer): PerMonitorV2, Windows 10 e 11 no `supportedOS` e `asInvoker` (`conversa.manifest`).
/// Pelo próprio link.exe, como faz o crate `embed-manifest`; o ícone que o `aylis-build` põe é
/// outro recurso (`icon.res`) e não se mistura. Só nos executáveis: os testes ficam sem.
fn manifesto_do_windows() {
    let windows = std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "windows");
    let msvc = std::env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|env| env == "msvc");
    let Ok(pasta) = std::env::var("CARGO_MANIFEST_DIR") else {
        return;
    };
    if !(windows && msvc) {
        return;
    }
    let manifesto = std::path::Path::new(&pasta).join("conversa.manifest");
    println!("cargo:rerun-if-changed={}", manifesto.display());
    println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED");
    println!("cargo:rustc-link-arg-bins=/MANIFESTINPUT:{}", manifesto.display());
    // O nível de execução é o do manifesto (`asInvoker`), não um que o link.exe acrescente.
    println!("cargo:rustc-link-arg-bins=/MANIFESTUAC:NO");
}
