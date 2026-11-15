//! O que o núcleo usa nos áudios das mensagens: a consulta da transcrição (4.13) e o medidor da
//! duração e da onda dos áudios que saem (4.19).

use std::fmt;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use crate::anexos::DadosDoAudio;

/// A consulta da transcrição "processando": a cada 3 s, como o web (`INTERVALO_CONSULTA_MS` do
/// `TranscricaoAudio.vue`) e o Kotlin.
pub const INTERVALO_DA_TRANSCRICAO: Duration = Duration::from_secs(3);

/// Acima disto, decodificar o áudio para medir pesa demais: ele vai sem a duração e a onda (o
/// `TAMANHO_MAXIMO` do web e do Kotlin, 30 MiB).
pub const TAMANHO_MAXIMO_PARA_MEDIR: u64 = 30 * 1024 * 1024;

/// Mede a duração e a onda de um áudio antes do envio (TODO 4.19, FC-421, ANX-10; K
/// `MedidorAudio`; W `medirAudio`): quem recebe vê as duas sem baixar o arquivo. O app passa o do
/// `conversa-midia`, que decodifica; os testes passam um falso.
///
/// Chamado fora do runtime (no `spawn_blocking` do envio): pode ler o disco e decodificar. `None`:
/// não deu para medir (o formato que não abre, o arquivo vazio, mais de 24 h), e o áudio vai sem
/// os dados, como antes.
pub trait MedidorDeAudio: Send + Sync {
    /// A duração (segundos, com 2 casas) e as barras de 0 a 100 do áudio em `caminho`, com a
    /// `extensao` (sem o ponto) do arquivo.
    fn medir(&self, caminho: &Path, extensao: &str) -> Option<DadosDoAudio>;
}

/// Os tempos dos áudios e o medidor.
#[derive(Clone)]
pub struct ConfigDoAudio {
    /// De quanto em quanto tempo a transcrição "processando" é consultada
    /// ([`INTERVALO_DA_TRANSCRICAO`]; os testes passam um menor).
    pub intervalo_da_transcricao: Duration,
    /// Quem mede os áudios que saem (tipos 4 e 5). `None`: eles vão sem a duração e a onda (os
    /// testes que não são dele).
    pub medidor: Option<Arc<dyn MedidorDeAudio>>,
}

impl Default for ConfigDoAudio {
    fn default() -> Self {
        Self {
            intervalo_da_transcricao: INTERVALO_DA_TRANSCRICAO,
            medidor: None,
        }
    }
}

impl fmt::Debug for ConfigDoAudio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ConfigDoAudio")
            .field("intervalo_da_transcricao", &self.intervalo_da_transcricao)
            .field("medidor", &self.medidor.is_some())
            .finish()
    }
}
