//! A mídia (≈ `:core:media` do Kotlin): o `GravadorAudio`, o [`PlayerAudio`] (com a [`FonteOpus`]
//! do protótipo P4 enquanto o Aylis não tem a IR-07) e o `ReprodutorVideo`, sobre o `aylis-media`.
//! Usa o `conversa-dados`; do Aylis, só o `aylis-media` (doc 07 §2). Entra na Etapa 4 do `TODO.md`:
//! o player na 4.8; o [`MedidorDoSistema`] (a duração e a onda dos áudios que saem) na 4.19.

mod falso;
mod fonte_opus;
mod medidor;
mod player;
mod sons;
mod velocidade;

pub use falso::AbridorFalso;
pub use fonte_opus::{FonteOpus, abrir_fonte};
pub use medidor::{MedidorDoSistema, medir_fonte};
pub use player::{AbridorDeAudio, AbridorDoSistema, AoTerminar, AvisoDoPlayer, EstadoAudio, PlayerAudio, Tocador};
pub use sons::{AjustesDosSons, SaidaDeSom, SaidaDoSistema, SaidaFalsa, Som, SomTocado, Sons};
// A velocidade dos áudios com o tom preservado (TODO 9.8, o contorno da IR-09).
pub use velocidade::{FonteAcelerada, VelocidadeCompartilhada};

// A gravação de voz (TODO 4.9): o `GravadorAudio`, o microfone por trás de uma interface e o falso.
mod gravador;
mod gravador_falso;
pub use gravador::{
    Captura, EXTENSAO_DA_GRAVACAO, EntradasDeAudio, GravadorAudio, MIME_DA_GRAVACAO, Microfone, MicrofoneDoSistema,
    MicrofoneEscolhido, SemMicrofone, SomPcm, juntar_trechos, ler_wav,
};
pub use gravador_falso::{EntradasFalsas, MicrofoneFalso, TAXA_DO_MICROFONE_FALSO};

// Os periféricos que o `aylis-media` lista (TODO 8.20): microfones, saídas e câmeras.
mod perifericos;
pub use perifericos::{ListaDoAylis, listar_do_sistema, microfones_do_sistema, sem_loopback};

// A foto da câmera (TODO 4.24): o quadro em PNG do `CameraView` vira o JPEG do envio (IR-57).
mod camera;
pub use camera::{EXTENSAO_DA_FOTO, MIME_DA_FOTO, QUALIDADE_DA_FOTO, foto_em_jpeg};
// O vídeo da câmera (ANX-20): os quadros do `CameraView` e o microfone num MP4 (IR-57).
mod gravador_de_video;
pub use gravador_de_video::{
    EXTENSAO_DO_VIDEO, GravadorDeVideo, MIME_DO_VIDEO, OrdemDasCores, QuadroDaCamera, som_para_o_video, tamanho_par,
};
#[cfg(windows)]
pub use gravador_de_video::{InfoDoMp4, ler_mp4};

// O vídeo (TODO 4.11): o `ReprodutorVideo`, o som do WebM e o decodificador falso dos testes.
mod som_do_webm;
mod video;
mod video_falso;

pub use som_do_webm::{SomDoWebm, registrar_o_som_do_webm};
pub use video::{
    ErroDoVideo, FormatoDoVideo, PrimeiroQuadro, ReprodutorVideo, reduzir_os_pixels, tamanho_da_miniatura,
};
pub use video_falso::{CABECA_DO_VIDEO_FALSO, VideoFalso, registrar_o_video_falso, video_falso, video_falso_sem_codec};

// Os toques da chamada em laço (TODO 6.7): o de verdade e o falso dos testes.
mod toques;
pub use toques::{AcaoDoLaco, LacoDoSistema, LacoFalso, SaidaEmLaco, SomEmLaco};

#[cfg(test)]
mod regras {
    include!("../../regras-de-dependencia.rs");

    #[test]
    fn respeita_as_regras_de_dependencia() {
        conferir_dependencias(env!("CARGO_PKG_NAME"), include_str!("../Cargo.toml"));
    }
}
