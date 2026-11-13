//! A mídia (≈ `:core:media` do Kotlin): o `GravadorAudio`, o `PlayerAudio` (com a `FonteOpus` do
//! protótipo P4 enquanto o Aylis não tem a IR-07) e o `ReprodutorVideo`, sobre o `aylis-media`. Usa o
//! `conversa-dados`; do Aylis, só o `aylis-media` (doc 07 §2). Entra na Etapa 4 do `TODO.md`.

#[cfg(test)]
mod regras {
    include!("../../regras-de-dependencia.rs");

    #[test]
    fn respeita_as_regras_de_dependencia() {
        conferir_dependencias(env!("CARGO_PKG_NAME"), include_str!("../Cargo.toml"));
    }
}
