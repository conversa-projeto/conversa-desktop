//! A lógica das chamadas (≈ `:feature:chamada` do Kotlin, sem tela): o [`GerenciadorChamadas`],
//! dono único da chamada e da mídia, e o [`EstadoChamada`], com toda transição testada. Usa o
//! `conversa-dados`, a `conversa-midia` e o `conversa-webrtc` (doc 07 §2). Entra na Etapa 6 do
//! `TODO.md`: na 6.2, o gerenciador, com a mídia, o toque, os toasts e as janelas atrás das
//! [`pecas`] (os falsos em [`falsos`]); a mídia de verdade é da 6.4, e a janela da recebida e o
//! toque, da 6.7.

pub mod estado;
pub mod falsos;
mod gerenciador;
pub mod pecas;
pub mod remoto;

pub use estado::{
    AvisoChamada, EstadoChamada, EtapaVideo, Exibicao, FaseChamada, MidiaLocal, ModoExibicao, PedidoVideo,
    PonteiroRemoto, convidados_aguardando,
};
pub use gerenciador::{
    AoMudarChamadaAtiva, AparelhosDaChamada, ESPERA_ENCERRAR, ESPERA_PUBLICAR_ANTES, GerenciadorChamadas,
    IDADE_MAXIMA_PENDENTE, INTERVALO_MONITOR, PONTEIRO_SOME, PecasDaChamada, TEMPO_PEDIDO_VIDEO, TEMPO_SEM_RESPOSTA,
    TEMPO_TOCANDO,
};
pub use pecas::{
    AoEtapa, FalhaDaMidia, Futuro, JanelasChamada, MidiaChamada, SinaisDaChamada, ToastsChamada, Toque, ToqueChamada,
};
pub use remoto::{ChamadasRemotas, ChamadasRepositorio, requisicao_de_iniciar};

#[cfg(test)]
mod regras {
    include!("../../regras-de-dependencia.rs");

    #[test]
    fn respeita_as_regras_de_dependencia() {
        conferir_dependencias(env!("CARGO_PKG_NAME"), include_str!("../Cargo.toml"));
    }
}
