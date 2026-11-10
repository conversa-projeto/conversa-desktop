//! O banco local é síncrono (o `rusqlite`): cada acesso dos repositórios roda no *pool* de
//! bloqueio do tokio, para não segurar as threads da rede (doc 07 D7; FC-114).

use std::sync::Arc;

use conversa_banco::{Banco, ErroBanco};

/// Roda `fazer` no banco fora das threads do runtime. A falha vai ao registro (com `o_que`, nunca
/// com os dados) e volta `None`: quem chamou segue sem aquela parte.
pub(crate) async fn no_banco<T, F>(banco: &Arc<Banco>, o_que: &'static str, fazer: F) -> Option<T>
where
    T: Send + 'static,
    F: FnOnce(&Banco) -> Result<T, ErroBanco> + Send + 'static,
{
    let banco = Arc::clone(banco);
    match tokio::task::spawn_blocking(move || fazer(&banco)).await {
        Ok(Ok(valor)) => Some(valor),
        Ok(Err(erro)) => {
            tracing::warn!(o_que, %erro, "o banco local falhou");
            None
        }
        Err(erro) => {
            tracing::error!(o_que, %erro, "a tarefa do banco local não terminou");
            None
        }
    }
}
