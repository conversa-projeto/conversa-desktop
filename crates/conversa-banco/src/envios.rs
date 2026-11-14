//! A fila de envio (≈ `EnvioPendenteDao`): a mensagem otimista espera aqui até o servidor aceitar.

use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::colunas::Ms;
use crate::mensagens::gravar_completas;
use crate::{Banco, EnvioPendenteEntidade, ErroBanco, MensagemCompleta, Tabela};

const INSERIR_ENVIO: &str = "INSERT INTO envio_pendente (idFila, conversaId, mensagemIdLocal, payloadJson, tentativas, criadoEm) \
     VALUES (?1, ?2, ?3, ?4, ?5, ?6)";

fn inserir(c: &Connection, envio: &EnvioPendenteEntidade) -> rusqlite::Result<i64> {
    c.prepare_cached(INSERIR_ENVIO)?.execute(params![
        (envio.id_fila != 0).then_some(envio.id_fila),
        envio.conversa_id,
        envio.mensagem_id_local,
        envio.payload_json,
        envio.tentativas,
        Ms(envio.criado_em),
    ])?;
    Ok(c.last_insert_rowid())
}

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
        self.escrever(&[Tabela::EnvioPendente], |c| inserir(c, envio))
    }

    /// Põe a mensagem `otimista` e o `envio` dela na fila numa transação só (as duas ou nenhuma) e
    /// devolve o id local: um abaixo do menor id do banco, e abaixo de zero, escolhido dentro da
    /// transação (duas otimistas ao mesmo tempo não pegam o mesmo). O id que vier na `otimista`,
    /// nos conteúdos, nas reações e no `envio` é trocado por ele.
    pub fn por_na_fila(
        &self,
        mut otimista: MensagemCompleta,
        mut envio: EnvioPendenteEntidade,
    ) -> Result<i64, ErroBanco> {
        self.escrever(&[Tabela::Mensagem, Tabela::EnvioPendente], |c| {
            let menor: Option<i64> = c.query_row("SELECT MIN(id) FROM mensagem", [], |l| l.get(0))?;
            let id = menor.unwrap_or(0).min(0) - 1;
            otimista.mensagem.id = id;
            for conteudo in &mut otimista.conteudos {
                conteudo.mensagem_id = id;
            }
            for reacao in &mut otimista.reacoes {
                reacao.mensagem_id = id;
            }
            envio.mensagem_id_local = id;
            gravar_completas(c, std::slice::from_ref(&otimista))?;
            inserir(c, &envio)?;
            Ok(id)
        })
    }

    /// O servidor aceitou: a otimista `id_local` sai, com a linha dela na fila, e a `real` entra,
    /// numa transação só (a tela nunca vê as duas, nem nenhuma, e a mensagem não volta à fila se o
    /// app cair no meio).
    pub fn trocar_pela_real(&self, id_local: i64, real: &MensagemCompleta) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::Mensagem, Tabela::EnvioPendente], |c| {
            c.execute("DELETE FROM envio_pendente WHERE mensagemIdLocal = ?1", [id_local])?;
            c.execute("DELETE FROM mensagem WHERE id = ?1", [id_local])?;
            gravar_completas(c, std::slice::from_ref(real))
        })
    }

    /// O servidor aceitou a resposta de postagem `id_local` (3.18, MSG-22): ela não entra no fluxo
    /// do chat. A otimista sai, com a linha dela na fila, e a `postagem` relida (o resumo com as
    /// últimas respostas, onde a resposta aparece), se veio, entra, numa transação só: o cartão
    /// nunca fica sem a resposta e com a postagem velha ao mesmo tempo (K `trocarPelaReal`).
    pub fn trocar_a_resposta(&self, id_local: i64, postagem: Option<&MensagemCompleta>) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::Mensagem, Tabela::EnvioPendente], |c| {
            c.execute("DELETE FROM envio_pendente WHERE mensagemIdLocal = ?1", [id_local])?;
            c.execute("DELETE FROM mensagem WHERE id = ?1", [id_local])?;
            match postagem {
                Some(postagem) => gravar_completas(c, std::slice::from_ref(postagem)),
                None => Ok(()),
            }
        })
    }

    /// A otimista que falhou e a pessoa apagou ("Apagar"): ela sai, com a linha dela na fila.
    pub fn descartar_envio(&self, id_local: i64) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::Mensagem, Tabela::EnvioPendente], |c| {
            c.execute("DELETE FROM envio_pendente WHERE mensagemIdLocal = ?1", [id_local])?;
            c.execute("DELETE FROM mensagem WHERE id = ?1", [id_local]).map(drop)
        })
    }

    /// "Reenviar": a otimista volta a sair, com as tentativas do zero.
    pub fn reenviar(&self, id_local: i64) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::Mensagem, Tabela::EnvioPendente], |c| {
            c.execute(
                "UPDATE envio_pendente SET tentativas = 0 WHERE mensagemIdLocal = ?1",
                [id_local],
            )?;
            c.execute("UPDATE mensagem SET enviando = 1, falhou = 0 WHERE id = ?1", [id_local])
                .map(drop)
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
