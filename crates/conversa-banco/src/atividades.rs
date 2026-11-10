//! As atividades (≈ `AtividadeDao`).

use rusqlite::{Connection, Row, params};

use crate::colunas::{data, ms, texto_da_url, url};
use crate::{AtividadeEntidade, Banco, ErroBanco, Tabela};

const SALVAR: &str = "INSERT OR REPLACE INTO atividade (id, tipo, criadoEm, pendente, autorId, autorNome, autorAvatarUrl, \
     conversaId, conversaTipo, conversaDescricao, mensagemId, conteudoTipo, texto, chamadaId, chamadaTipo, emoji) \
     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)";

fn da_linha(linha: &Row<'_>) -> rusqlite::Result<AtividadeEntidade> {
    Ok(AtividadeEntidade {
        id: linha.get("id")?,
        tipo: linha.get("tipo")?,
        criado_em: data(linha.get("criadoEm")?),
        pendente: linha.get("pendente")?,
        autor_id: linha.get("autorId")?,
        autor_nome: linha.get("autorNome")?,
        autor_avatar_url: url(linha.get("autorAvatarUrl")?),
        conversa_id: linha.get("conversaId")?,
        conversa_tipo: linha.get("conversaTipo")?,
        conversa_descricao: linha.get("conversaDescricao")?,
        mensagem_id: linha.get("mensagemId")?,
        conteudo_tipo: linha.get("conteudoTipo")?,
        texto: linha.get("texto")?,
        chamada_id: linha.get("chamadaId")?,
        chamada_tipo: linha.get("chamadaTipo")?,
        emoji: linha.get("emoji")?,
    })
}

fn salvar(conexao: &Connection, atividades: &[AtividadeEntidade]) -> rusqlite::Result<()> {
    let mut salvar = conexao.prepare_cached(SALVAR)?;
    for a in atividades {
        salvar.execute(params![
            a.id,
            a.tipo,
            ms(a.criado_em),
            a.pendente,
            a.autor_id,
            a.autor_nome,
            texto_da_url(&a.autor_avatar_url),
            a.conversa_id,
            a.conversa_tipo,
            a.conversa_descricao,
            a.mensagem_id,
            a.conteudo_tipo,
            a.texto,
            a.chamada_id,
            a.chamada_tipo,
            a.emoji,
        ])?;
    }
    Ok(())
}

impl Banco {
    /// Da mais nova para a mais antiga.
    pub fn atividades(&self) -> Result<Vec<AtividadeEntidade>, ErroBanco> {
        self.ler(|c| {
            c.prepare_cached("SELECT * FROM atividade ORDER BY id DESC")?
                .query_map([], da_linha)?
                .collect()
        })
    }

    pub fn quantas_atividades(&self) -> Result<u32, ErroBanco> {
        self.ler(|c| c.query_row("SELECT COUNT(*) FROM atividade", [], |l| l.get(0)))
    }

    pub fn concluir_atividade(&self, id: i64) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::Atividade], |c| {
            c.execute("UPDATE atividade SET pendente = 0 WHERE id = ?1", [id])
                .map(drop)
        })
    }

    pub fn salvar_atividades(&self, atividades: &[AtividadeEntidade]) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::Atividade], |c| salvar(c, atividades))
    }

    /// A primeira página relida: troca tudo (o que saiu do servidor sai daqui também).
    pub fn trocar_atividades(&self, atividades: &[AtividadeEntidade]) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::Atividade], |c| {
            c.execute("DELETE FROM atividade", [])?;
            salvar(c, atividades)
        })
    }
}
