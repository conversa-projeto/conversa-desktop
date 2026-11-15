//! A mídia (≈ `:core:media` do Kotlin): o `GravadorAudio`, o [`PlayerAudio`] (com a [`FonteOpus`]
//! do protótipo P4 enquanto o Aylis não tem a IR-07) e o `ReprodutorVideo`, sobre o `aylis-media`.
//! Usa o `conversa-dados`; do Aylis, só o `aylis-media` (doc 07 §2). Entra na Etapa 4 do `TODO.md`:
//! o player na 4.8; o [`MedidorDoSistema`] (a duração e a onda dos áudios que saem) na 4.19.

mod falso;
mod fonte_opus;
mod medidor;
mod player;
mod sons;

pub use falso::AbridorFalso;
pub use fonte_opus::{FonteOpus, abrir_fonte};
pub use medidor::{MedidorDoSistema, medir_fonte};
pub use player::{AbridorDeAudio, AbridorDoSistema, AoTerminar, AvisoDoPlayer, EstadoAudio, PlayerAudio, Tocador};
pub use sons::{AjustesDosSons, SaidaDeSom, SaidaDoSistema, SaidaFalsa, Som, SomTocado, Sons};

#[cfg(test)]
mod regras {
    include!("../../regras-de-dependencia.rs");

    #[test]
    fn respeita_as_regras_de_dependencia() {
        conferir_dependencias(env!("CARGO_PKG_NAME"), include_str!("../Cargo.toml"));
    }
}
