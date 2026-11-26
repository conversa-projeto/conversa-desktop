//! Os emojis recentes da conta (TODO 7.28, FC-418, ENV-03, ENV-17; W `composables/useEmojis.ts`,
//! o `localStorage`): o texto da lista no `sync_estado` do banco, na chave
//! [`CHAVE_DOS_RECENTES`]. A tela lê e grava fora dela (no `spawn_blocking`), sempre na geração do
//! banco em que a conta estava quando pediu: depois do "Sair da conta", nada é lido nem gravado.
//!
//! A tela não toca no banco (só os repositórios deste crate tocam): ela pede um
//! [`EmojisRecentes`] ao [`crate::Nucleo`] e usa só ele.

use std::sync::Arc;

use conversa_banco::{Banco, ErroBanco};
use conversa_modelo::emojis::CHAVE_DOS_RECENTES;

/// Os recentes da conta numa geração do banco ([`crate::Nucleo::emojis_recentes`]).
#[derive(Clone)]
pub struct EmojisRecentes {
    banco: Arc<Banco>,
    geracao: u64,
}

impl EmojisRecentes {
    /// Os recentes do `banco` na geração de agora.
    pub(crate) fn da_conta(banco: &Arc<Banco>) -> Self {
        Self {
            banco: Arc::clone(banco),
            geracao: banco.geracao(),
        }
    }

    /// A geração do banco em que este foi pedido (a tela guarda a lista lida com ela).
    pub fn geracao(&self) -> u64 {
        self.geracao
    }

    /// O texto guardado (`Some(None)`: nada guardado ainda). `None`: a conta saiu (o banco passou
    /// de geração), e nada foi lido. Espera o disco: fora da tela.
    pub fn ler(&self) -> Result<Option<Option<String>>, ErroBanco> {
        self.banco
            .na_geracao(self.geracao, |b| b.ler_estado(CHAVE_DOS_RECENTES))
    }

    /// Grava o `texto` da lista. `None`: a conta saiu, e nada foi gravado. Espera o disco: fora
    /// da tela.
    pub fn gravar(&self, texto: &str) -> Result<Option<()>, ErroBanco> {
        self.banco
            .na_geracao(self.geracao, |b| b.gravar_estado(CHAVE_DOS_RECENTES, texto))
    }
}
