//! Os valores pequenos da sincronização (≈ `SyncEstadoDao`), os resumos (≈ `ResumoDao`) e os
//! rascunhos (≈ `RascunhoDao`): o que só existe no app, não no servidor.

use rusqlite::{OptionalExtension, Row, params};

use crate::colunas::Ms;
use crate::{Banco, ErroBanco, RascunhoEntidade, ResumoEntidade, Tabela};

/// A chave do cursor de `GET /mensagens/novas` (o `ate` da última resposta), a mesma do Kotlin
/// (`SyncManager.CURSOR_MENSAGENS`).
pub const CURSOR_MENSAGENS: &str = "mensagens_novas_ate";

fn resumo_da_linha(linha: &Row<'_>) -> rusqlite::Result<ResumoEntidade> {
    Ok(ResumoEntidade {
        usuario_id: linha.get("usuarioId")?,
        conversa_id: linha.get("conversaId")?,
        json: linha.get("json")?,
        gerado_em: linha.get::<_, Ms>("geradoEm")?.0,
    })
}

fn rascunho_da_linha(linha: &Row<'_>) -> rusqlite::Result<RascunhoEntidade> {
    Ok(RascunhoEntidade {
        usuario_id: linha.get("usuarioId")?,
        conversa_id: linha.get("conversaId")?,
        texto: linha.get("texto")?,
        anexos_json: linha.get("anexosJson")?,
        referencia_tipo: linha.get("referenciaTipo")?,
        referencia_mensagem_id: linha.get("referenciaMensagemId")?,
        atualizado_em: linha.get::<_, Ms>("atualizadoEm")?.0,
    })
}

impl Banco {
    pub fn ler_estado(&self, chave: &str) -> Result<Option<String>, ErroBanco> {
        self.ler(|c| {
            c.prepare_cached("SELECT valor FROM sync_estado WHERE chave = ?1")?
                .query_row([chave], |l| l.get(0))
                .optional()
        })
    }

    pub fn gravar_estado(&self, chave: &str, valor: &str) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::SyncEstado], |c| {
            c.execute(
                "INSERT OR REPLACE INTO sync_estado (chave, valor) VALUES (?1, ?2)",
                [chave, valor],
            )
            .map(drop)
        })
    }

    pub fn resumo(&self, usuario_id: i64, conversa_id: i64) -> Result<Option<ResumoEntidade>, ErroBanco> {
        self.ler(|c| {
            c.prepare_cached("SELECT * FROM resumo WHERE usuarioId = ?1 AND conversaId = ?2")?
                .query_row([usuario_id, conversa_id], resumo_da_linha)
                .optional()
        })
    }

    pub fn salvar_resumo(&self, resumo: &ResumoEntidade) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::Resumo], |c| {
            c.execute(
                "INSERT OR REPLACE INTO resumo (usuarioId, conversaId, json, geradoEm) VALUES (?1, ?2, ?3, ?4)",
                params![resumo.usuario_id, resumo.conversa_id, resumo.json, Ms(resumo.gerado_em)],
            )
            .map(drop)
        })
    }

    /// O rascunho da conversa `conversa_id` na conta `usuario_id`.
    pub fn rascunho(&self, usuario_id: i64, conversa_id: i64) -> Result<Option<RascunhoEntidade>, ErroBanco> {
        self.ler(|c| {
            c.prepare_cached("SELECT * FROM rascunho WHERE usuarioId = ?1 AND conversaId = ?2")?
                .query_row([usuario_id, conversa_id], rascunho_da_linha)
                .optional()
        })
    }

    /// Os da conta `usuario_id`, pela conversa (a lista de conversas do Kotlin mostra "Rascunho:").
    pub fn rascunhos(&self, usuario_id: i64) -> Result<Vec<RascunhoEntidade>, ErroBanco> {
        self.ler(|c| {
            c.prepare_cached("SELECT * FROM rascunho WHERE usuarioId = ?1 ORDER BY conversaId")?
                .query_map([usuario_id], rascunho_da_linha)?
                .collect()
        })
    }

    pub fn salvar_rascunho(&self, rascunho: &RascunhoEntidade) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::Rascunho], |c| {
            c.execute(
                "INSERT OR REPLACE INTO rascunho (usuarioId, conversaId, texto, anexosJson, referenciaTipo, referenciaMensagemId, atualizadoEm) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    rascunho.usuario_id,
                    rascunho.conversa_id,
                    rascunho.texto,
                    rascunho.anexos_json,
                    rascunho.referencia_tipo,
                    rascunho.referencia_mensagem_id,
                    Ms(rascunho.atualizado_em),
                ],
            )
            .map(drop)
        })
    }

    pub fn apagar_rascunho(&self, usuario_id: i64, conversa_id: i64) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::Rascunho], |c| {
            c.execute(
                "DELETE FROM rascunho WHERE usuarioId = ?1 AND conversaId = ?2",
                [usuario_id, conversa_id],
            )
            .map(drop)
        })
    }
}
