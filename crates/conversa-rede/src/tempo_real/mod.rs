//! O tempo real (TODO 1.14, FC-112): o [`RealtimeClient`] do WebSocket e os [`EventoSocket`] que
//! ele entrega (doc 01 §6).

mod cliente;
mod evento;

pub use cliente::{
    AbrindoFluxo, AbrirSocket, ConfigTempoReal, EstadoConexao, Fluxo, PRAZO_DO_FECHAMENTO, RealtimeClient, espera_com,
    espera_padrao,
};
pub use evento::{AcaoDaPasta, EventoSocket, acao_do_sinal, tipo};
