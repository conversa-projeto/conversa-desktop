//! As mensagens, com os conteúdos e as reações (≈ `MensagemDao`).

use std::collections::HashMap;

use rusqlite::{Connection, Row, params};
use time::OffsetDateTime;

use crate::colunas::{Ms, data, ids, lista_em_texto, ms, texto_em_lista};
use crate::{
    Banco, ConteudoEntidade, ErroBanco, MensagemCompleta, MensagemEntidade, PastasDaMensagem, ReacaoEntidade, Tabela,
};

/// O `@Upsert` do Room, de verdade (`ON CONFLICT … DO UPDATE`): um `REPLACE` apagaria a linha, e as
/// chaves estrangeiras levariam junto os conteúdos e as reações (`ON DELETE CASCADE`).
const SALVAR_MENSAGEM: &str = "INSERT INTO mensagem (id, conversaId, remetenteId, remetente, inserida, visivelEm, \
     excluidaEm, dataEfetiva, referenciaJson, recebida, visualizada, reproduzida, enviando, falhou, postagemJson, \
     confirmacaoJson, postagemId, pastas) \
     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18) \
     ON CONFLICT (id) DO UPDATE SET conversaId = excluded.conversaId, remetenteId = excluded.remetenteId, \
     remetente = excluded.remetente, inserida = excluded.inserida, visivelEm = excluded.visivelEm, \
     excluidaEm = excluded.excluidaEm, dataEfetiva = excluded.dataEfetiva, referenciaJson = excluded.referenciaJson, \
     recebida = excluded.recebida, visualizada = excluded.visualizada, reproduzida = excluded.reproduzida, \
     enviando = excluded.enviando, falhou = excluded.falhou, postagemJson = excluded.postagemJson, \
     confirmacaoJson = excluded.confirmacaoJson, postagemId = excluded.postagemId, pastas = excluded.pastas";

const SALVAR_CONTEUDO: &str = "INSERT OR REPLACE INTO conteudo (mensagemId, ordem, id, tipo, conteudo, nome, extensao, \
     transcricaoStatus, transcricao, chatChamadaId, duracao, intensidade) \
     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)";

const SALVAR_REACAO: &str = "INSERT OR REPLACE INTO reacao (mensagemId, emoji, quantidade, reagiu, usuariosJson, ordem) VALUES (?1, ?2, ?3, ?4, ?5, ?6)";

fn mensagem_da_linha(linha: &Row<'_>) -> rusqlite::Result<MensagemEntidade> {
    Ok(MensagemEntidade {
        id: linha.get("id")?,
        conversa_id: linha.get("conversaId")?,
        remetente_id: linha.get("remetenteId")?,
        remetente: linha.get("remetente")?,
        inserida: linha.get::<_, Ms>("inserida")?.0,
        visivel_em: data(linha.get("visivelEm")?),
        excluida_em: data(linha.get("excluidaEm")?),
        data_efetiva: linha.get::<_, Ms>("dataEfetiva")?.0,
        referencia_json: linha.get("referenciaJson")?,
        recebida: linha.get("recebida")?,
        visualizada: linha.get("visualizada")?,
        reproduzida: linha.get("reproduzida")?,
        enviando: linha.get("enviando")?,
        falhou: linha.get("falhou")?,
        postagem_json: linha.get("postagemJson")?,
        confirmacao_json: linha.get("confirmacaoJson")?,
        postagem_id: linha.get("postagemId")?,
        pastas: texto_em_lista(&linha.get::<_, String>("pastas")?),
    })
}

fn conteudo_da_linha(linha: &Row<'_>) -> rusqlite::Result<ConteudoEntidade> {
    Ok(ConteudoEntidade {
        mensagem_id: linha.get("mensagemId")?,
        ordem: linha.get("ordem")?,
        id: linha.get("id")?,
        tipo: linha.get("tipo")?,
        conteudo: linha.get("conteudo")?,
        nome: linha.get("nome")?,
        extensao: linha.get("extensao")?,
        transcricao_status: linha.get("transcricaoStatus")?,
        transcricao: linha.get("transcricao")?,
        chat_chamada_id: linha.get("chatChamadaId")?,
        duracao: linha.get("duracao")?,
        intensidade: linha
            .get::<_, Option<String>>("intensidade")?
            .map(|texto| texto_em_lista(&texto)),
    })
}

fn reacao_da_linha(linha: &Row<'_>) -> rusqlite::Result<ReacaoEntidade> {
    Ok(ReacaoEntidade {
        mensagem_id: linha.get("mensagemId")?,
        emoji: linha.get("emoji")?,
        quantidade: linha.get("quantidade")?,
        reagiu: linha.get("reagiu")?,
        usuarios_json: linha.get("usuariosJson")?,
        ordem: linha.get("ordem")?,
    })
}

fn pastas_da_linha(linha: &Row<'_>) -> rusqlite::Result<PastasDaMensagem> {
    Ok(PastasDaMensagem {
        id: linha.get(0)?,
        pastas: texto_em_lista(&linha.get::<_, String>(1)?),
    })
}

/// As mensagens de uma consulta, com os conteúdos e as reações (duas consultas a mais, não uma por
/// mensagem). Cada lista vem pela `ordem` (o `@Relation` do Room não garante ordem).
fn completas(
    conexao: &Connection,
    sql: &str,
    parametros: impl rusqlite::Params,
) -> rusqlite::Result<Vec<MensagemCompleta>> {
    let mensagens: Vec<MensagemEntidade> = conexao
        .prepare_cached(sql)?
        .query_map(parametros, mensagem_da_linha)?
        .collect::<rusqlite::Result<_>>()?;
    if mensagens.is_empty() {
        return Ok(Vec::new());
    }
    let lista = ids(mensagens.iter().map(|m| m.id));
    let mut conteudos: HashMap<i64, Vec<ConteudoEntidade>> = HashMap::new();
    for conteudo in conexao
        .prepare_cached("SELECT * FROM conteudo WHERE mensagemId IN rarray(?1) ORDER BY mensagemId, ordem")?
        .query_map([&lista], conteudo_da_linha)?
    {
        let conteudo = conteudo?;
        conteudos.entry(conteudo.mensagem_id).or_default().push(conteudo);
    }
    let mut reacoes: HashMap<i64, Vec<ReacaoEntidade>> = HashMap::new();
    for reacao in conexao
        .prepare_cached("SELECT * FROM reacao WHERE mensagemId IN rarray(?1) ORDER BY mensagemId, ordem, emoji")?
        .query_map([&lista], reacao_da_linha)?
    {
        let reacao = reacao?;
        reacoes.entry(reacao.mensagem_id).or_default().push(reacao);
    }
    Ok(mensagens
        .into_iter()
        .map(|mensagem| MensagemCompleta {
            conteudos: conteudos.remove(&mensagem.id).unwrap_or_default(),
            reacoes: reacoes.remove(&mensagem.id).unwrap_or_default(),
            mensagem,
        })
        .collect())
}

fn remover_filhos(conexao: &Connection, tabela_sql: &str, mensagens: &[i64]) -> rusqlite::Result<()> {
    conexao
        .prepare_cached(tabela_sql)?
        .execute([ids(mensagens.iter().copied())])
        .map(drop)
}

fn salvar_reacoes(conexao: &Connection, reacoes: &[ReacaoEntidade]) -> rusqlite::Result<()> {
    let mut salvar = conexao.prepare_cached(SALVAR_REACAO)?;
    for r in reacoes {
        salvar.execute(params![
            r.mensagem_id,
            r.emoji,
            r.quantidade,
            r.reagiu,
            r.usuarios_json,
            r.ordem
        ])?;
    }
    Ok(())
}

const REMOVER_CONTEUDOS: &str = "DELETE FROM conteudo WHERE mensagemId IN rarray(?1)";
const REMOVER_REACOES: &str = "DELETE FROM reacao WHERE mensagemId IN rarray(?1)";

/// O corpo do [`Banco::salvar_completas`], dentro da transação de quem chama (a fila de envio grava
/// a otimista junto da linha dela).
pub(crate) fn gravar_completas(c: &Connection, mensagens: &[MensagemCompleta]) -> rusqlite::Result<()> {
    let mut salvar = c.prepare_cached(SALVAR_MENSAGEM)?;
    for MensagemCompleta { mensagem: m, .. } in mensagens {
        salvar.execute(params![
            m.id,
            m.conversa_id,
            m.remetente_id,
            m.remetente,
            Ms(m.inserida),
            ms(m.visivel_em),
            ms(m.excluida_em),
            Ms(m.data_efetiva),
            m.referencia_json,
            m.recebida,
            m.visualizada,
            m.reproduzida,
            m.enviando,
            m.falhou,
            m.postagem_json,
            m.confirmacao_json,
            m.postagem_id,
            lista_em_texto(&m.pastas),
        ])?;
    }
    let gravadas: Vec<i64> = mensagens.iter().map(|m| m.mensagem.id).collect();
    remover_filhos(c, REMOVER_CONTEUDOS, &gravadas)?;
    remover_filhos(c, REMOVER_REACOES, &gravadas)?;
    let mut salvar = c.prepare_cached(SALVAR_CONTEUDO)?;
    for x in mensagens.iter().flat_map(|m| &m.conteudos) {
        salvar.execute(params![
            x.mensagem_id,
            x.ordem,
            x.id,
            x.tipo,
            x.conteudo,
            x.nome,
            x.extensao,
            x.transcricao_status,
            x.transcricao,
            x.chat_chamada_id,
            x.duracao,
            x.intensidade.as_deref().map(lista_em_texto),
        ])?;
    }
    let reacoes: Vec<ReacaoEntidade> = mensagens.iter().flat_map(|m| m.reacoes.iter().cloned()).collect();
    salvar_reacoes(c, &reacoes)
}

impl Banco {
    /// O fluxo do chat, na ordem do web (`utils/ordemMensagens.ts`, TODO 3.3): pela data efetiva
    /// e, no empate, pelo id; as otimistas (id negativo, ainda saindo ou que falharam) no fim. Sem
    /// as respostas de postagem (7.13), que ficam embaixo da postagem. O empate das otimistas vai
    /// pelo id sem o sinal: a mais nova tem o id mais negativo (3.9) e fica depois.
    pub fn mensagens_da_conversa(&self, conversa_id: i64) -> Result<Vec<MensagemCompleta>, ErroBanco> {
        self.ler(|c| {
            completas(
                c,
                "SELECT * FROM mensagem WHERE conversaId = ?1 AND postagemId IS NULL \
                 ORDER BY id < 0, dataEfetiva, abs(id)",
                [conversa_id],
            )
        })
    }

    /// Minhas respostas de postagem ainda na fila (7.13), da mais antiga à mais nova (a ordem do
    /// Kotlin: `inserida`, e no empate o id maior antes).
    pub fn respostas_locais(&self, conversa_id: i64) -> Result<Vec<MensagemCompleta>, ErroBanco> {
        self.ler(|c| {
            completas(
                c,
                "SELECT * FROM mensagem WHERE conversaId = ?1 AND postagemId IS NOT NULL ORDER BY inserida, id DESC",
                [conversa_id],
            )
        })
    }

    pub fn mensagem(&self, id: i64) -> Result<Option<MensagemCompleta>, ErroBanco> {
        self.ler(|c| Ok(completas(c, "SELECT * FROM mensagem WHERE id = ?1", [id])?.pop()))
    }

    /// Grava mensagens vindas do servidor (ou a otimista), trocando conteúdos e reações por completo.
    pub fn salvar_completas(&self, mensagens: &[MensagemCompleta]) -> Result<(), ErroBanco> {
        if mensagens.is_empty() {
            return Ok(());
        }
        self.escrever(&[Tabela::Mensagem], |c| gravar_completas(c, mensagens))
    }

    /// Status vindo de `GET /mensagem/status`, que é sempre o agregado de **todos** os destinatários
    /// (contrato §10.5). Só vale para as minhas mensagens; nas dos outros, os campos guardam o
    /// **meu** status e não podem ser sobrescritos.
    pub fn atualizar_status_da_minha(
        &self,
        id: i64,
        eu: i64,
        recebida: bool,
        visualizada: bool,
        reproduzida: bool,
    ) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::Mensagem], |c| {
            c.prepare_cached(
                "UPDATE mensagem SET recebida = ?3, visualizada = ?4, reproduzida = ?5 WHERE id = ?1 AND remetenteId = ?2",
            )?
            .execute(params![id, eu, recebida, visualizada, reproduzida])
            .map(drop)
        })
    }

    pub fn reacoes_de(&self, mensagem_id: i64) -> Result<Vec<ReacaoEntidade>, ErroBanco> {
        self.ler(|c| {
            c.prepare_cached("SELECT * FROM reacao WHERE mensagemId = ?1 ORDER BY ordem, emoji")?
                .query_map([mensagem_id], reacao_da_linha)?
                .collect()
        })
    }

    /// Troca as reações de uma mensagem (a reação otimista, ENV-17).
    pub fn trocar_reacoes(&self, mensagem_id: i64, reacoes: &[ReacaoEntidade]) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::Mensagem], |c| {
            c.execute("DELETE FROM reacao WHERE mensagemId = ?1", [mensagem_id])?;
            salvar_reacoes(c, reacoes)
        })
    }

    /// Ocultar (`Some`) ou mostrar (`None`); vale para qualquer mensagem.
    pub fn atualizar_oculta(&self, id: i64, excluida_em: Option<OffsetDateTime>) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::Mensagem], |c| {
            c.execute(
                "UPDATE mensagem SET excluidaEm = ?2 WHERE id = ?1",
                params![id, ms(excluida_em)],
            )
            .map(drop)
        })
    }

    /// Eu li a mensagem de outra pessoa (otimista, antes da resposta do servidor).
    pub fn marcar_lida_por_mim(&self, id: i64) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::Mensagem], |c| {
            c.execute("UPDATE mensagem SET recebida = 1, visualizada = 1 WHERE id = ?1", [id])
                .map(drop)
        })
    }

    /// Eu vi as mensagens `ids` da conversa `conversa_id`, e o servidor marcou (3.10): ficam vistas,
    /// e as não lidas da conversa descem quantas eram não vistas aqui (nunca abaixo de zero), numa
    /// transação só. Devolve quantas desceram: a que já estava vista (a sincronização trouxe) não
    /// desconta de novo.
    pub fn marcar_vistas_por_mim(&self, conversa_id: i64, ids: &[i64]) -> Result<usize, ErroBanco> {
        self.escrever(&[Tabela::Mensagem, Tabela::Conversa], |c| {
            let mut vistas = 0;
            for id in ids {
                vistas += c.execute(
                    "UPDATE mensagem SET recebida = 1, visualizada = 1 \
                     WHERE id = ?1 AND conversaId = ?2 AND visualizada = 0",
                    params![id, conversa_id],
                )?;
            }
            if vistas > 0 {
                c.execute(
                    "UPDATE conversa SET naoLidas = MAX(0, naoLidas - ?2) WHERE id = ?1",
                    params![conversa_id, i64::try_from(vistas).unwrap_or(i64::MAX)],
                )?;
            }
            Ok(vistas)
        })
    }

    /// Eu ouvi o áudio de outra pessoa (otimista). Não marca como lida (o servidor também não).
    pub fn marcar_reproduzida_por_mim(&self, id: i64) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::Mensagem], |c| {
            c.execute("UPDATE mensagem SET reproduzida = 1 WHERE id = ?1", [id])
                .map(drop)
        })
    }

    /// Transcrição de um áudio (tipos 4 e 5): é por anexo, vale para todas as mensagens com ele.
    pub fn atualizar_transcricao(&self, identificador: &str, status: i32, texto: &str) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::Mensagem], |c| {
            c.execute(
                "UPDATE conteudo SET transcricaoStatus = ?2, transcricao = ?3 WHERE conteudo = ?1 AND tipo IN (4, 5)",
                params![identificador, status, texto],
            )
            .map(drop)
        })
    }

    /// Duração e onda medidas no envio (ANX-10): a otimista já mostra antes de o servidor responder.
    pub fn gravar_dados_audio(
        &self,
        mensagem_id: i64,
        ordem: i32,
        duracao: f64,
        intensidade: &[i32],
    ) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::Mensagem], |c| {
            c.execute(
                "UPDATE conteudo SET duracao = ?3, intensidade = ?4 WHERE mensagemId = ?1 AND ordem = ?2",
                params![mensagem_id, ordem, duracao, lista_em_texto(intensidade)],
            )
            .map(drop)
        })
    }

    /// As pastas destas mensagens (7.14): o WS 67 põe ou tira uma pasta delas.
    pub fn pastas_das(&self, mensagens: &[i64]) -> Result<Vec<PastasDaMensagem>, ErroBanco> {
        self.ler(|c| {
            c.prepare_cached("SELECT id, pastas FROM mensagem WHERE id IN rarray(?1) ORDER BY id")?
                .query_map([ids(mensagens.iter().copied())], pastas_da_linha)?
                .collect()
        })
    }

    /// As mensagens da conversa que estão em alguma pasta: a pasta que sumiu sai delas.
    pub fn pastas_da_conversa(&self, conversa_id: i64) -> Result<Vec<PastasDaMensagem>, ErroBanco> {
        self.ler(|c| {
            c.prepare_cached("SELECT id, pastas FROM mensagem WHERE conversaId = ?1 AND pastas != '' ORDER BY id")?
                .query_map([conversa_id], pastas_da_linha)?
                .collect()
        })
    }

    pub fn atualizar_pastas(&self, id: i64, pastas: &[i64]) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::Mensagem], |c| {
            c.execute(
                "UPDATE mensagem SET pastas = ?2 WHERE id = ?1",
                params![id, lista_em_texto(pastas)],
            )
            .map(drop)
        })
    }

    /// Mensagem otimista: saindo (`true, false`), saiu (`false, false`) ou desistiu (`false, true`).
    pub fn marcar_envio(&self, id: i64, enviando: bool, falhou: bool) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::Mensagem], |c| {
            c.execute(
                "UPDATE mensagem SET enviando = ?2, falhou = ?3 WHERE id = ?1",
                params![id, enviando, falhou],
            )
            .map(drop)
        })
    }

    /// A primeira mensagem do servidor já salva no fluxo do chat, na ordem dele (a data efetiva e o
    /// id): a referência do `GET /mensagens` para trás, que o servidor acha pela posição dela (W
    /// `primeiraMensagemSalva`, TODO 3.3). As otimistas (negativas, que o servidor não conhece) e as
    /// respostas de postagem ficam fora.
    pub fn primeira_salva(&self, conversa_id: i64) -> Result<Option<i64>, ErroBanco> {
        self.ler(|c| {
            c.query_row(
                "SELECT (SELECT id FROM mensagem WHERE conversaId = ?1 AND id > 0 AND postagemId IS NULL \
                 ORDER BY dataEfetiva, id LIMIT 1)",
                [conversa_id],
                |l| l.get(0),
            )
        })
    }

    /// A última mensagem do servidor já salva no fluxo do chat, na ordem dele: a referência do
    /// `GET /mensagens` para a frente (W `ultimaMensagemSalva`; a sincronização também a usa).
    pub fn ultima_salva(&self, conversa_id: i64) -> Result<Option<i64>, ErroBanco> {
        self.ler(|c| {
            c.query_row(
                "SELECT (SELECT id FROM mensagem WHERE conversaId = ?1 AND id > 0 AND postagemId IS NULL \
                 ORDER BY dataEfetiva DESC, id DESC LIMIT 1)",
                [conversa_id],
                |l| l.get(0),
            )
        })
    }

    /// Remove a mensagem; os conteúdos e as reações vão junto (`ON DELETE CASCADE`).
    pub fn remover_mensagem(&self, id: i64) -> Result<(), ErroBanco> {
        self.escrever(&[Tabela::Mensagem], |c| {
            c.execute("DELETE FROM mensagem WHERE id = ?1", [id]).map(drop)
        })
    }

    /// As últimas `limite` mensagens de outras pessoas ainda não lidas (notificação, NOT-02), da mais
    /// nova para a mais antiga.
    pub fn nao_lidas_de_outros(
        &self,
        conversa_id: i64,
        eu: i64,
        limite: u32,
    ) -> Result<Vec<MensagemCompleta>, ErroBanco> {
        self.ler(|c| {
            completas(
                c,
                "SELECT * FROM mensagem WHERE conversaId = ?1 AND remetenteId != ?2 AND visualizada = 0 \
                 AND excluidaEm IS NULL AND id > 0 ORDER BY dataEfetiva DESC, id DESC LIMIT ?3",
                params![conversa_id, eu, limite],
            )
        })
    }

    /// O menor id de todas as mensagens: a próxima otimista usa um abaixo dele (e abaixo de zero).
    pub fn menor_id(&self) -> Result<Option<i64>, ErroBanco> {
        self.ler(|c| c.query_row("SELECT MIN(id) FROM mensagem", [], |l| l.get(0)))
    }
}
