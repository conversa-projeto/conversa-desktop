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
//!   (WASAPI) e o eco, o ruído e o ganho tratados, TODO 6.5;
//! - [`camera`]: a câmera a abrir (a escolhida, ou a padrão), o formato mais perto da qualidade e o
//!   NV12/YUY2 → I420; a captura pelo Media Foundation, o `camera_nativa` (feature `nativa`,
//!   Windows), TODO 6.18;
//! - [`tela`]: a captura da tela ou de uma janela atrás da [`CapturaDaTela`] (TODO 6.31); a de
//!   verdade, a `CapturaLiveKit` (feature `nativa`, `tela_nativa`), sobre o `desktop_capturer`.
//!
//! Nada de SDP, credencial do TURN nem token no registro: só o resumo (os tipos dos candidatos, o
//! status do WHIP/WHEP, o estado das conexões).

// A câmera da chamada (TODO 6.18): a escolha e a conversão para o I420 sempre; a captura pelo
// Media Foundation só com a `nativa`, no Windows.
pub mod camera;
#[cfg(all(feature = "nativa", windows))]
pub mod camera_nativa;
pub mod coleta;
pub mod config;
pub mod falsos;
pub mod ice;
mod midia;
pub mod motor;
#[cfg(feature = "nativa")]
pub mod nativa;
pub mod sdp;
// A captura da tela (TODO 6.31): a *trait* sempre; a da libwebrtc só com a `nativa`.
pub mod tela;
#[cfg(feature = "nativa")]
pub mod tela_nativa;
pub mod whip;

pub use coleta::EsperaColeta;
pub use config::{BandaVideo, ConfigChamada, ConfigDaMidia, PrioridadeTela, QualidadeAudio, ResolucaoVideo};
pub use ice::{FonteDoIce, PoliticaIce};
pub use midia::{
    ESPERA_RECONEXAO, ESPERA_VIDEO, EtapaDoVideo, FalhaWebRtc, INTERVALO_AUDIO, INTERVALO_VIDEO, MidiaAberta,
    MidiaWebRtc, TENTATIVAS_AUDIO, TENTATIVAS_VIDEO, TrilhaRemota, TrilhasDaChamada, prazo_para_conectar,
};
pub use motor::{
    AudioEnviado, AvisosDaConexao, Conexao, EstadoDaConexao, Futuro, Motor, PedidoDeConexao, TipoDeConexao,
    dispositivo_pelo_nome,
};
pub use tela::{CapturaDaTela, FonteDaCaptura, TipoDaFonte};
pub use whip::{BaseDaMidia, ClienteWhipWhep, FalhaWhip, SessaoWhip, caminho_stream, recurso_da_sessao};

#[cfg(test)]
mod regras {
    include!("../../regras-de-dependencia.rs");

    #[test]
    fn respeita_as_regras_de_dependencia() {
        conferir_dependencias(env!("CARGO_PKG_NAME"), include_str!("../Cargo.toml"));
    }

    /// A libwebrtc com versão fixa (TODO 6.5): o Cargo.lock tem as versões do P3, que ligam o
    /// binário `webrtc-a545de4` conferido pelo SHA-256 do `baixar-webrtc.ps1`.
    #[test]
    fn versoes_fixas_da_libwebrtc() {
        let trava = include_str!("../../../Cargo.lock");
        for (nome, versao) in [
            ("libwebrtc", "0.4.0"),
            ("webrtc-sys", "0.3.53"),
            ("webrtc-sys-build", "0.3.21"),
        ] {
            let pacote = format!("name = \"{nome}\"\nversion = \"{versao}\"\n");
            assert!(
                trava.replace("\r\n", "\n").contains(&pacote),
                "o Cargo.lock não tem {nome} {versao}"
            );
        }
        let script = include_str!("../../../ferramentas/prototipo-midia/baixar-webrtc.ps1");
        assert!(script.contains("$Tag = 'webrtc-a545de4'"));
        assert!(script.contains("$Sha256 = '862403FCB248C7D8803487E4C22B8821C6130E89100CB9C69BE95EF45FF46146'"));
    }
}
