//! O registro do app (≈ `:core:registro` do Kotlin): o `tracing` num arquivo diário com rotação, o
//! `Sigilo` (redação de token, senha e conteúdo de mensagem **por padrão**) e o `ResumoDoErro`. Só
//! depende do `conversa-modelo` (doc 07 §2). Entra na linha 1.4 do `TODO.md`.

#[cfg(test)]
mod regras {
    include!("../../regras-de-dependencia.rs");

    #[test]
    fn respeita_as_regras_de_dependencia() {
        conferir_dependencias(env!("CARGO_PKG_NAME"), include_str!("../Cargo.toml"));
    }
}
