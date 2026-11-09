//! A rede do Conversa (≈ `:core:network` do Kotlin): o endereço do servidor (`ServerConfig`), o
//! cliente HTTP com TLS validado pelas raízes do sistema, a `ConversaApi` tipada, os DTOs do
//! contrato (doc 01) com os mapeadores, o `ErroApi` e o tempo real (`RealtimeClient`,
//! `EventoSocket`). Só depende do `conversa-modelo` (doc 07 §2). Entra nas linhas 1.7 a 1.14 do
//! `TODO.md`.

pub mod tls;

#[cfg(test)]
mod regras {
    include!("../../regras-de-dependencia.rs");

    #[test]
    fn respeita_as_regras_de_dependencia() {
        conferir_dependencias(env!("CARGO_PKG_NAME"), include_str!("../Cargo.toml"));
    }
}
