//! Os contatos, que são também os usuários conhecidos (≈ `ContatoDao`).

use rusqlite::{Connection, Row, params};

use crate::colunas::{data, ids, ms, texto_da_url, url};
use crate::{Banco, ContatoEntidade, ErroBanco, Tabela};

const SALVAR: &str = "INSERT OR REPLACE INTO contato (id, nome, login, email, telefone, avatarUrl, bot, criadoEm) \
     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)";

fn da_linha(linha: &Row<'_>) -> rusqlite::Result<ContatoEntidade> {
    Ok(ContatoEntidade {
        id: linha.get("id")?,
        nome: linha.get("nome")?,
        login: linha.get("login")?,
        email: linha.get("email")?,
        telefone: linha.get("telefone")?,
        avatar_url: url(linha.get("avatarUrl")?),
        bot: linha.get("bot")?,
        criado_em: data(linha.get("criadoEm")?),
    })
}

fn salvar(conexao: &Connection, contatos: &[ContatoEntidade]) -> rusqlite::Result<()> {
    let mut salvar = conexao.prepare_cached(SALVAR)?;
    for c in contatos {
        salvar.execute(params![
            c.id,
            c.nome,
            c.login,
            c.email,
            c.telefone,
            texto_da_url(&c.avatar_url),
            c.bot,
            ms(c.criado_em)
        ])?;
    }
    Ok(())
}

impl Banco {
    /// Pelo nome, sem diferenciar maiúscula de minúscula (o `COLLATE NOCASE` do Kotlin, que só
    /// dobra o ASCII: a ordem com acento é da tela).
    pub fn contatos(&self) -> Result<Vec<ContatoEntidade>, ErroBanco> {
        self.ler(|c| {
            c.prepare_cached("SELECT * FROM contato ORDER BY nome COLLATE NOCASE, id")?
                .query_map([], da_linha)?
                .collect()
        })
    }

    pub fn salvar_contatos(&self, contatos: &[ContatoEntidade]) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::Contato], |c| salvar(c, contatos))
    }

    /// A lista do servidor é completa: quem não veio sai.
    pub fn substituir_contatos(&self, contatos: &[ContatoEntidade]) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::Contato], |c| {
            c.execute(
                "DELETE FROM contato WHERE id NOT IN rarray(?1)",
                [ids(contatos.iter().map(|x| x.id))],
            )?;
            salvar(c, contatos)
        })
    }
}
