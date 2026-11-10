//! Os dados do app (≈ `:core:data` do Kotlin): os repositórios, o `SyncManager`, o
//! `EnvioMensagens`, a `ConexaoTempoReal` (presença e a regra D14), anexos, downloads e rascunhos,
//! e o [`Nucleo`] que os monta. Junta o `conversa-modelo`, o `conversa-rede`, o `conversa-banco`, o
//! `conversa-sessao` e o `conversa-registro` (doc 07 §2).
//!
//! As telas leem o núcleo por dois canais (doc 07 D8): [`Estado`] (o valor de agora, ≈
//! `StateFlow`) e [`Eventos`] (o que acontece uma vez, ≈ `SharedFlow`). Ninguém do núcleo chama a
//! tela: a ponte de cada form assina e entrega por `Poster::post_to` (`app/rust/src/telas/`).

mod canais;
mod nucleo;
mod servidor;

pub use canais::{CAPACIDADE_EVENTOS, Estado, Eventos};
pub use nucleo::{ConfigDoNucleo, ErroDoNucleo, Nucleo};
pub use servidor::{ServidorRepositorio, TrocaDeServidor};

#[cfg(test)]
mod regras {
    include!("../../regras-de-dependencia.rs");

    #[test]
    fn respeita_as_regras_de_dependencia() {
        conferir_dependencias(env!("CARGO_PKG_NAME"), include_str!("../Cargo.toml"));
    }
}
