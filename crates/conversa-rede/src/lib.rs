//! A rede do Conversa (≈ `:core:network` do Kotlin): o endereço do servidor (`ServerConfig`), o
//! cliente HTTP com TLS validado pelas raízes do sistema, a `ConversaApi` tipada, os DTOs do
//! contrato (doc 01) com os mapeadores, o `ErroApi` e o tempo real (`RealtimeClient`,
//! `EventoSocket`). Só depende do `conversa-modelo` (doc 07 §2). Entra nas linhas 1.7 a 1.14 do
//! `TODO.md`.
//!
//! - [`tls`]: o TLS único do REST e do WebSocket (1.7);
//! - [`http`]: o cliente HTTP, com as camadas de endereço, token, repetição e registro (1.8);
//! - [`api`]: a `ConversaApi` tipada (1.8: as rotas da sessão; cada etapa traz as dela);
//! - [`dto`]: os DTOs do contrato (1.8: os da sessão; 1.10: o resto);
//! - [`Token`]: o token da sessão, que não aparece em `Debug`.

pub mod api;
pub mod dto;
pub mod http;
pub mod tls;
mod token;

pub use api::ConversaApi;
pub use token::Token;

#[cfg(test)]
mod regras {
    include!("../../regras-de-dependencia.rs");

    #[test]
    fn respeita_as_regras_de_dependencia() {
        conferir_dependencias(env!("CARGO_PKG_NAME"), include_str!("../Cargo.toml"));
    }
}
