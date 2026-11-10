//! As conversas (≈ `ConversaDao`).

use rusqlite::{Connection, OptionalExtension, Row, params};
use time::OffsetDateTime;

use crate::colunas::{Ms, data, ids, ms, texto_da_url, url};
use crate::{Banco, ConversaEntidade, ErroBanco, Tabela};

/// O `@Upsert` do Room: a conversa não tem filhos, então o `REPLACE` dá a mesma linha final.
const SALVAR: &str = "INSERT OR REPLACE INTO conversa (id, tipo, descricao, nome, destinatarioId, ultimaMensagemId, \
     ultimaMensagemEm, ultimaMensagemTexto, naoLidas, fixadaOrdem, arquivadaEm, avatarUrl, emoji, chamada) \
     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)";

fn da_linha(linha: &Row<'_>) -> rusqlite::Result<ConversaEntidade> {
    Ok(ConversaEntidade {
        id: linha.get("id")?,
        tipo: linha.get("tipo")?,
        descricao: linha.get("descricao")?,
        nome: linha.get("nome")?,
        destinatario_id: linha.get("destinatarioId")?,
        ultima_mensagem_id: linha.get("ultimaMensagemId")?,
        ultima_mensagem_em: data(linha.get("ultimaMensagemEm")?),
        ultima_mensagem_texto: linha.get("ultimaMensagemTexto")?,
        nao_lidas: linha.get("naoLidas")?,
        fixada_ordem: linha.get("fixadaOrdem")?,
        arquivada_em: data(linha.get("arquivadaEm")?),
        avatar_url: url(linha.get("avatarUrl")?),
        emoji: linha.get("emoji")?,
        chamada: linha.get("chamada")?,
    })
}

fn salvar(conexao: &Connection, conversas: &[ConversaEntidade]) -> rusqlite::Result<()> {
    let mut salvar = conexao.prepare_cached(SALVAR)?;
    for c in conversas {
        salvar.execute(params![
            c.id,
            c.tipo,
            c.descricao,
            c.nome,
            c.destinatario_id,
            c.ultima_mensagem_id,
            ms(c.ultima_mensagem_em),
            c.ultima_mensagem_texto,
            c.nao_lidas,
            c.fixada_ordem,
            ms(c.arquivada_em),
            texto_da_url(&c.avatar_url),
            c.emoji,
            c.chamada,
        ])?;
    }
    Ok(())
}

/// A ordem completa das fixadas (posição = índice + 1), como o `PATCH /conversa/fixadas`.
fn aplicar_fixadas(conexao: &Connection, ordem: &[i64]) -> rusqlite::Result<()> {
    conexao.execute("UPDATE conversa SET fixadaOrdem = NULL", [])?;
    let mut definir = conexao.prepare_cached("UPDATE conversa SET fixadaOrdem = ?2 WHERE id = ?1")?;
    for (posicao, id) in (1_i64..).zip(ordem) {
        definir.execute(params![id, posicao])?;
    }
    Ok(())
}

impl Banco {
    /// Todas as conversas, pelo id (a ordem da lista é da tela).
    pub fn conversas(&self) -> Result<Vec<ConversaEntidade>, ErroBanco> {
        self.ler(|c| {
            c.prepare_cached("SELECT * FROM conversa ORDER BY id")?
                .query_map([], da_linha)?
                .collect()
        })
    }

    pub fn conversa(&self, id: i64) -> Result<Option<ConversaEntidade>, ErroBanco> {
        self.ler(|c| {
            c.prepare_cached("SELECT * FROM conversa WHERE id = ?1")?
                .query_row([id], da_linha)
                .optional()
        })
    }

    pub fn salvar_conversas(&self, conversas: &[ConversaEntidade]) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::Conversa], |c| salvar(c, conversas))
    }

    /// A lista do servidor é completa: o que não veio saiu da conversa.
    pub fn substituir_conversas(&self, conversas: &[ConversaEntidade]) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::Conversa], |c| {
            c.execute(
                "DELETE FROM conversa WHERE id NOT IN rarray(?1)",
                [ids(conversas.iter().map(|x| x.id))],
            )?;
            salvar(c, conversas)
        })
    }

    pub fn remover_conversa(&self, id: i64) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::Conversa], |c| {
            c.execute("DELETE FROM conversa WHERE id = ?1", [id]).map(drop)
        })
    }

    /// Aplica a ordem completa das fixadas (posição = índice + 1); as outras ficam sem ordem.
    pub fn aplicar_fixadas(&self, ordem: &[i64]) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::Conversa], |c| aplicar_fixadas(c, ordem))
    }

    /// `quantas` não lidas a menos (li mensagens); nunca abaixo de zero.
    pub fn descontar_nao_lidas(&self, id: i64, quantas: i32) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::Conversa], |c| {
            c.execute(
                "UPDATE conversa SET naoLidas = MAX(0, naoLidas - ?2) WHERE id = ?1",
                params![id, quantas],
            )
            .map(drop)
        })
    }

    /// Arquiva (`Some`) ou desarquiva (`None`). Arquivar também desfixa, e as outras fixadas sobem
    /// (contrato §11.7).
    pub fn marcar_arquivada(&self, id: i64, arquivada_em: Option<OffsetDateTime>) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::Conversa], |c| {
            c.execute(
                "UPDATE conversa SET arquivadaEm = ?2 WHERE id = ?1",
                params![id, arquivada_em.map(Ms)],
            )?;
            if arquivada_em.is_some() {
                let restantes: Vec<i64> = c
                    .prepare_cached(
                        "SELECT id FROM conversa WHERE fixadaOrdem IS NOT NULL AND id != ?1 ORDER BY fixadaOrdem, id",
                    )?
                    .query_map([id], |linha| linha.get(0))?
                    .collect::<rusqlite::Result<_>>()?;
                aplicar_fixadas(c, &restantes)?;
            }
            Ok(())
        })
    }
}
