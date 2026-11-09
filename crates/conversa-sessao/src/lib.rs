//! A sessão e as preferências (≈ `:core:datastore` do Kotlin): o `SessaoStore` guarda **só o
//! token**, cifrado com DPAPI, e **nunca a senha**; o `PreferenciasStore` grava o JSON de forma
//! atômica. Só depende do `conversa-modelo` (doc 07 §2). Entra na linha 1.12 do `TODO.md`.

#[cfg(test)]
mod regras {
    include!("../../regras-de-dependencia.rs");

    #[test]
    fn respeita_as_regras_de_dependencia() {
        conferir_dependencias(env!("CARGO_PKG_NAME"), include_str!("../Cargo.toml"));
    }
}
