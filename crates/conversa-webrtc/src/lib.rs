//! A mídia da chamada (≈ `:core:webrtc` do Kotlin; doc 07 §3.7, ADR 0004, protótipo P3): publica a
//! minha mídia no MediaMTX por WHIP e assina a de cada participante por WHEP, pelo TURN que o
//! `GET /api/ice` manda antes de cada conexão. A *trait* `MidiaChamada` do gerenciador fica no
//! `conversa-chamada` (que depende deste crate, e não o contrário: doc 07 §2); lá, a
//! [`MidiaWebRtc`] daqui faz o papel dela.
//!
//! - [`ice`]: o `GET /api/ice` antes de cada conexão (`urls` em lista ou texto, `relay` quando o
//!   servidor força o TURN), TODO 6.3;
//! - [`coleta`]: a espera da coleta sem *trickle* (5 s, ou 1 s depois do primeiro candidato do TURN) e
//!   o SDP da oferta com os candidatos do `on_ice_candidate`, TODO 6.3;
//! - [`sdp`]: o Opus estéreo, os codecs graváveis primeiro (H264 → VP9) e o "a resposta manda vídeo?",
//!   TODO 6.5;
//! - [`config`]: a qualidade da chamada (o Opus a 32/64/128 kbps, a câmera, a banda), TODO 6.5;
//! - [`whip`]: o [`ClienteWhipWhep`] (o caminho `call-<chamada>-u-<id>`, sem Bearer, o `Location` e o
//!   `DELETE`), TODO 6.4;
//! - [`motor`]: o que a libwebrtc faz, atrás de *traits* ([`Motor`], [`Conexao`]): a lógica é testada
//!   com o [`falsos::MotorFalso`];
//! - [`midia`]: a [`MidiaWebRtc`], o porte do `MidiaWebRtc.kt` (quando publicar, assinar, repetir e
//!   refazer), TODO 6.4;
//! - `nativa` (feature `nativa`): o `MotorLiveKit` sobre a libwebrtc da LiveKit, com o ADM do Windows
//!   (WASAPI) e o eco, o ruído e o ganho tratados, TODO 6.5.
//!
//! Nada de SDP, credencial do TURN nem token no registro: só o resumo (os tipos dos candidatos, o
//! status do WHIP/WHEP, o estado das conexões).

pub mod coleta;
pub mod config;
pub mod falsos;
pub mod ice;
mod midia;
pub mod motor;
pub mod sdp;
pub mod whip;

pub use coleta::EsperaColeta;
pub use config::{BandaVideo, ConfigDaMidia, QualidadeAudio, ResolucaoVideo};
pub use ice::{FonteDoIce, PoliticaIce};
pub use midia::{
    ESPERA_RECONEXAO, ESPERA_VIDEO, EtapaDoVideo, FalhaWebRtc, INTERVALO_AUDIO, INTERVALO_VIDEO, MidiaAberta,
    MidiaWebRtc, TENTATIVAS_AUDIO, TENTATIVAS_VIDEO, TrilhaRemota, TrilhasDaChamada, prazo_para_conectar,
};
pub use motor::{AvisosDaConexao, Conexao, EstadoDaConexao, Futuro, Motor, PedidoDeConexao, TipoDeConexao};
pub use whip::{BaseDaMidia, ClienteWhipWhep, FalhaWhip, SessaoWhip, caminho_stream, recurso_da_sessao};

#[cfg(test)]
mod regras {
    include!("../../regras-de-dependencia.rs");

    #[test]
    fn respeita_as_regras_de_dependencia() {
        conferir_dependencias(env!("CARGO_PKG_NAME"), include_str!("../Cargo.toml"));
    }
}
