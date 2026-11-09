//! A lógica das chamadas (≈ `:feature:chamada` do Kotlin, sem tela): o `GerenciadorChamadas`,
//! dono único da chamada e da mídia, e o `EstadoChamada`, com toda transição testada. Usa o
//! `conversa-dados`, a `conversa-midia` e o `conversa-webrtc` (doc 07 §2). Entra na Etapa 6 do
//! `TODO.md`.

#[cfg(test)]
mod regras {
    include!("../../regras-de-dependencia.rs");

    #[test]
    fn respeita_as_regras_de_dependencia() {
        conferir_dependencias(env!("CARGO_PKG_NAME"), include_str!("../Cargo.toml"));
    }
}
