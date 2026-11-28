//! A rede do Conversa (≈ `:core:network` do Kotlin): o endereço do servidor (`ServerConfig`), o
//! cliente HTTP com TLS validado pelas raízes do sistema, a `ConversaApi` tipada, os DTOs do
//! contrato (doc 01) com os mapeadores, o `ErroApi` e o tempo real (`RealtimeClient`,
//! `EventoSocket`). Só depende do `conversa-modelo` (doc 07 §2). Entra nas linhas 1.7 a 1.14 do
//! `TODO.md`.
//!
//! - [`ServerConfig`]: o endereço do servidor, com os caminhos do REST, do WebSocket e do WebRTC,
//!   e o "Testar conexão" ([`testar_servidor`]) (1.13);
//! - [`tls`]: o TLS único do REST e do WebSocket (1.7);
//! - [`http`]: o cliente HTTP, com as camadas de endereço, token, repetição e registro (1.8);
//! - [`api`]: a `ConversaApi` tipada (1.8: as rotas da sessão; cada etapa traz as dela);
//! - [`dto`]: os DTOs do contrato e os mapeadores (1.8: os da sessão; 1.10: o resto);
//! - [`json`]: os conversores tolerantes, as datas do servidor e o [`Campo`] dos pedidos (1.10);
//! - [`ErroApi`]: o erro da API classificado para a tela (1.9);
//! - [`AvisoDeSessao`]: o aviso de sessão expirada, que fecha o socket antes de tudo (1.9);
//! - [`Token`]: o token da sessão, que não aparece em `Debug`;
//! - [`tempo_real`]: o [`RealtimeClient`] do WebSocket e os [`EventoSocket`] (1.14).

pub mod api;
pub mod certificado_local;
pub mod dto;
mod erro;
pub mod http;
pub mod json;
mod servidor;
mod sessao;
pub mod tempo_real;
pub mod tls;
mod token;

pub use api::ConversaApi;
pub use erro::{ErroApi, Rota};
pub use json::Campo;
pub use servidor::{PRAZO_DO_TESTE, ResultadoDoTeste, ServerConfig, testar_servidor};
pub use sessao::{AvisoDeSessao, SessaoExpirada};
pub use tempo_real::{EstadoConexao, EventoSocket, RealtimeClient};
pub use token::Token;

#[cfg(test)]
mod regras {
    include!("../../regras-de-dependencia.rs");

    #[test]
    fn respeita_as_regras_de_dependencia() {
        conferir_dependencias(env!("CARGO_PKG_NAME"), include_str!("../Cargo.toml"));
    }
}
