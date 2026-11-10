//! A fila de envio (≈ `EnvioPendenteDao`): a mensagem otimista espera aqui até o servidor aceitar.

use rusqlite::{OptionalExtension, Row, params};

use crate::colunas::Ms;
use crate::{Banco, EnvioPendenteEntidade, ErroBanco, Tabela};

fn da_linha(linha: &Row<'_>) -> rusqlite::Result<EnvioPendenteEntidade> {
    Ok(EnvioPendenteEntidade {
        id_fila: linha.get("idFila")?,
        conversa_id: linha.get("conversaId")?,
        mensagem_id_local: linha.get("mensagemIdLocal")?,
        payload_json: linha.get("payloadJson")?,
        tentativas: linha.get("tentativas")?,
        criado_em: linha.get::<_, Ms>("criadoEm")?.0,
    })
}

impl Banco {
    /// Na ordem em que entraram.
    pub fn envios_pendentes(&self) -> Result<Vec<EnvioPendenteEntidade>, ErroBanco> {
        self.ler(|c| {
            c.prepare_cached("SELECT * FROM envio_pendente ORDER BY idFila")?
                .query_map([], da_linha)?
                .collect()
        })
    }

    /// Põe na fila e devolve o `id_fila` (`id_fila` 0 = o banco escolhe). A mesma mensagem duas vezes
    /// é erro (o índice único de `mensagemIdLocal`).
    pub fn inserir_envio(&self, envio: &EnvioPendenteEntidade) -> Result<i64, ErroBanco> {
        self.escrever(&[Tabela::EnvioPendente], |c| {
            c.prepare_cached(
                "INSERT INTO envio_pendente (idFila, conversaId, mensagemIdLocal, payloadJson, tentativas, criadoEm) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            )?
            .execute(params![
                (envio.id_fila != 0).then_some(envio.id_fila),
                envio.conversa_id,
                envio.mensagem_id_local,
                envio.payload_json,
                envio.tentativas,
                Ms(envio.criado_em),
            ])?;
            Ok(c.last_insert_rowid())
        })
    }

    pub fn envio_pendente(&self, mensagem_id_local: i64) -> Result<Option<EnvioPendenteEntidade>, ErroBanco> {
        self.ler(|c| {
            c.prepare_cached("SELECT * FROM envio_pendente WHERE mensagemIdLocal = ?1")?
                .query_row([mensagem_id_local], da_linha)
                .optional()
        })
    }

    /// Corpo do envio atualizado (ex.: o anexo já subiu e ganhou o identificador).
    pub fn atualizar_payload(&self, mensagem_id_local: i64, payload_json: &str) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::EnvioPendente], |c| {
            c.execute(
                "UPDATE envio_pendente SET payloadJson = ?2 WHERE mensagemIdLocal = ?1",
                params![mensagem_id_local, payload_json],
            )
            .map(drop)
        })
    }

    pub fn contar_tentativa(&self, mensagem_id_local: i64) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::EnvioPendente], |c| {
            c.execute(
                "UPDATE envio_pendente SET tentativas = tentativas + 1 WHERE mensagemIdLocal = ?1",
                [mensagem_id_local],
            )
            .map(drop)
        })
    }

    pub fn zerar_tentativas(&self, mensagem_id_local: i64) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::EnvioPendente], |c| {
            c.execute(
                "UPDATE envio_pendente SET tentativas = 0 WHERE mensagemIdLocal = ?1",
                [mensagem_id_local],
            )
            .map(drop)
        })
    }

    pub fn remover_envio(&self, mensagem_id_local: i64) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::EnvioPendente], |c| {
            c.execute(
                "DELETE FROM envio_pendente WHERE mensagemIdLocal = ?1",
                [mensagem_id_local],
            )
            .map(drop)
        })
    }
}
