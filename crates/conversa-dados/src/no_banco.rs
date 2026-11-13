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

/// O que deu a gravação da resposta de um pedido ao servidor ([`no_banco_da_conta`]).
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Gravacao<T> {
    Feita(T),
    /// A conta saiu enquanto a resposta vinha: nada foi gravado, e a resposta é jogada fora.
    DeOutraConta,
    /// O banco falhou (já foi ao registro).
    Falhou,
}

/// Como o [`no_banco`], para gravar a resposta de um pedido ao servidor: só grava se a geração dos
/// dados da conta ainda é a `geracao`, anotada **antes** do pedido ([`Banco::geracao`]). O "Sair da
/// conta" no meio passa à geração seguinte, e a resposta não volta ao disco (`Banco::na_geracao`).
pub(crate) async fn no_banco_da_conta<T, F>(
    banco: &Arc<Banco>,
    geracao: u64,
    o_que: &'static str,
    fazer: F,
) -> Gravacao<T>
where
    T: Send + 'static,
    F: FnOnce(&Banco) -> Result<T, ErroBanco> + Send + 'static,
{
    let banco = Arc::clone(banco);
    match tokio::task::spawn_blocking(move || banco.na_geracao(geracao, fazer)).await {
        Ok(Ok(Some(valor))) => Gravacao::Feita(valor),
        Ok(Ok(None)) => {
            tracing::info!(o_que, "a conta saiu enquanto a resposta vinha: ela não foi gravada");
            Gravacao::DeOutraConta
        }
        Ok(Err(erro)) => {
            tracing::warn!(o_que, %erro, "o banco local falhou");
            Gravacao::Falhou
        }
        Err(erro) => {
            tracing::error!(o_que, %erro, "a tarefa do banco local não terminou");
            Gravacao::Falhou
        }
    }
}
