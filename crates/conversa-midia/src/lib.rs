//! A mídia (≈ `:core:media` do Kotlin): o `GravadorAudio`, o [`PlayerAudio`] (com a [`FonteOpus`]
//! do protótipo P4 enquanto o Aylis não tem a IR-07) e o `ReprodutorVideo`, sobre o `aylis-media`.
//! Usa o `conversa-dados`; do Aylis, só o `aylis-media` (doc 07 §2). Entra na Etapa 4 do `TODO.md`:
//! o player na 4.8; o [`MedidorDoSistema`] (a duração e a onda dos áudios que saem) na 4.19.

mod falso;
mod fonte_opus;
mod medidor;
mod player;

pub use falso::AbridorFalso;
pub use fonte_opus::{FonteOpus, abrir_fonte};
pub use medidor::{MedidorDoSistema, medir_fonte};
pub use player::{AbridorDeAudio, AbridorDoSistema, AoTerminar, AvisoDoPlayer, EstadoAudio, PlayerAudio, Tocador};

// O vídeo (TODO 4.11): o `ReprodutorVideo`, o som do WebM e o decodificador falso dos testes.
mod som_do_webm;
mod video;
mod video_falso;

pub use som_do_webm::{SomDoWebm, registrar_o_som_do_webm};
pub use video::{
    ErroDoVideo, FormatoDoVideo, PrimeiroQuadro, ReprodutorVideo, reduzir_os_pixels, tamanho_da_miniatura,
};
pub use video_falso::{CABECA_DO_VIDEO_FALSO, VideoFalso, registrar_o_video_falso, video_falso, video_falso_sem_codec};

#[cfg(test)]
mod regras {
    include!("../../regras-de-dependencia.rs");

    #[test]
    fn respeita_as_regras_de_dependencia() {
        conferir_dependencias(env!("CARGO_PKG_NAME"), include_str!("../Cargo.toml"));
    }
}
