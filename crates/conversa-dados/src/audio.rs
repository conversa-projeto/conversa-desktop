//! O que o núcleo usa nos áudios das mensagens: a consulta da transcrição (4.13).

use std::time::Duration;

/// A consulta da transcrição "processando": a cada 3 s, como o web (`INTERVALO_CONSULTA_MS` do
/// `TranscricaoAudio.vue`) e o Kotlin.
pub const INTERVALO_DA_TRANSCRICAO: Duration = Duration::from_secs(3);

/// Os tempos dos áudios.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigDoAudio {
    /// De quanto em quanto tempo a transcrição "processando" é consultada
    /// ([`INTERVALO_DA_TRANSCRICAO`]; os testes passam um menor).
    pub intervalo_da_transcricao: Duration,
}

impl Default for ConfigDoAudio {
    fn default() -> Self {
        Self {
            intervalo_da_transcricao: INTERVALO_DA_TRANSCRICAO,
        }
    }
}
