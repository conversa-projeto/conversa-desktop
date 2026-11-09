//! Os dados do app (≈ `:core:data` do Kotlin): os repositórios, o `SyncManager`, o
//! `EnvioMensagens`, a `ConexaoTempoReal` (presença e a regra D14), anexos, downloads e rascunhos,
//! e o `Nucleo` que os monta. Junta o `conversa-modelo`, o `conversa-rede`, o `conversa-banco`, o
//! `conversa-sessao` e o `conversa-registro` (doc 07 §2). Entra nas linhas 1.5 e 1.15 do `TODO.md`.

#[cfg(test)]
mod regras {
    include!("../../regras-de-dependencia.rs");

    #[test]
    fn respeita_as_regras_de_dependencia() {
        conferir_dependencias(env!("CARGO_PKG_NAME"), include_str!("../Cargo.toml"));
    }
}
