//! A lógica das chamadas (≈ `:feature:chamada` do Kotlin, sem tela): o [`GerenciadorChamadas`],
//! dono único da chamada e da mídia, e o [`EstadoChamada`], com toda transição testada. Usa o
//! `conversa-dados`, a `conversa-midia` e o `conversa-webrtc` (doc 07 §2). Entra na Etapa 6 do
//! `TODO.md`: na 6.2, o gerenciador, com a mídia, o toque, os toasts e as janelas atrás das
//! [`pecas`] (os falsos em [`falsos`]); a mídia de verdade é da 6.4 (até lá, a [`MidiaAusente`]);
//! o toque ([`ToqueDoComputador`]) e a regra da pessoa longe são da 6.7, e a janela da recebida, do
//! app.

pub mod estado;
pub mod falsos;
mod gerenciador;
pub mod pecas;
// Quem aparece onde na janela da chamada: a grade, o destaque, a tela única e os convidados (6.18,
// 6.28).
pub mod quadros;
// Quem está falando (6.25, CHA-19): a regra do anel verde, sem a mídia.
pub mod fala;
// O microfone sem som na chamada (registro `2026-11-28-62`): a regra do aviso, sem a mídia.
pub mod microfone;
pub mod remoto;

pub use estado::{
    AvisoChamada, EscolhaDeTela, EstadoChamada, EtapaVideo, Exibicao, FaseChamada, FonteDeTela, MidiaLocal,
    ModoExibicao, PedidoVideo, PonteiroRemoto, TipoDeFonte, convidados_aguardando,
};
pub use gerenciador::{
    AoEntrarNaChamada, AoMudarChamadaAtiva, AparelhosDaChamada, ESPERA_CONEXAO, ESPERA_ENCERRAR, ESPERA_PUBLICAR_ANTES,
    GerenciadorChamadas, IDADE_MAXIMA_PENDENTE, INTERVALO_MONITOR, PONTEIRO_SOME, PecasDaChamada, TEMPO_PEDIDO_VIDEO,
    TEMPO_SEM_RESPOSTA, TEMPO_TOCANDO,
};
pub use microfone::{AudioDoMicrofone, INTERVALO_DO_MICROFONE, SEM_SOM_POR, VigiaDoMicrofone};
pub use pecas::{
    AoEtapa, CapturaDeTela, FalhaDaMidia, Futuro, JanelasChamada, MidiaChamada, SinaisDaChamada, ToastsChamada, Toque,
    ToqueChamada,
};
pub use remoto::{ChamadasRemotas, ChamadasRepositorio, requisicao_de_iniciar};

// A chamada recebida (TODO 6.7): o toque no computador e a mídia de antes da 6.4.
mod ausente;
mod toque;
pub use ausente::{CapturaAusente, MidiaAusente};
// A mídia de verdade (TODO 6.4): a `MidiaWebRtc` do `conversa-webrtc` atrás da `MidiaChamada`.
mod webrtc;
pub use toque::ToqueDoComputador;
pub use webrtc::{CapturaWebRtc, seguir_a_qualidade};

// Ligar a partir das conversas, do histórico e do perfil (TODO 6.6).
mod ligar;
pub use ligar::{Ligar, MembrosDaConversa};

#[cfg(test)]
mod regras {
    include!("../../regras-de-dependencia.rs");

    #[test]
    fn respeita_as_regras_de_dependencia() {
        conferir_dependencias(env!("CARGO_PKG_NAME"), include_str!("../Cargo.toml"));
    }
}
