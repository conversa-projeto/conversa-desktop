//! O banco local (≈ `:core:database` do Kotlin): SQLite (`rusqlite`, `bundled`) em
//! `%LOCALAPPDATA%\Conversa\conversa.db`, com as tabelas, as migrações versionadas e as consultas.
//! Nada de rede. Só depende do `conversa-modelo` (doc 07 §2). Entra na linha 1.11 do `TODO.md`.

#[cfg(test)]
mod regras {
    include!("../../regras-de-dependencia.rs");

    #[test]
    fn respeita_as_regras_de_dependencia() {
        conferir_dependencias(env!("CARGO_PKG_NAME"), include_str!("../Cargo.toml"));
    }
}
