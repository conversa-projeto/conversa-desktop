//! O esquema e as migrações. A versão do banco fica no `PRAGMA user_version`; cada migração leva o
//! banco da versão `n` para a `n + 1`, numa transação (falhou, a versão não muda).
//!
//! A versão 1 é o esquema do Room do Kotlin na **versão 13** (`core/database/schemas/…/13.json`):
//! as mesmas tabelas, colunas (nomes em `camelCase`, tipos, `NOT NULL`, padrões), chaves primárias,
//! chaves estrangeiras e índices, com os mesmos nomes. As diferenças:
//! - **a versão começa em 1**: as 12 migrações do Room são o caminho do Android até o esquema atual,
//!   e o desktop já nasce nele;
//! - **sem a `room_master_table`**: o Room confere o esquema pelo *hash* ao abrir; aqui, quem confere é
//!   o teste [`testes::o_esquema_e_o_do_room_na_versao_13`], coluna a coluna;
//! - **banco de versão mais nova não abre** ([`crate::ErroBanco::VersaoMaisNova`]), sem mexer no
//!   arquivo; o Room, sem migração, também recusa.
//!
//! A versão 2 ([`V2`], TODO 7.18) põe a conta na chave do `rascunho` (`usuarioId`, `conversaId`),
//! como a do `resumo` e a do web (`usuarioId:conversaId`). O teste
//! [`testes::a_versao_2_leva_o_banco_da_1`] migra um banco da versão 1 com dados em todas as tabelas.
//!
//! Mudou o esquema? Uma migração nova no fim de [`MIGRACOES`] (nunca editar uma que já saiu), o teste
//! de migração a partir da versão anterior (TODO 1.11) e o registro no histórico.

use rusqlite::{Connection, TransactionBehavior};

use crate::ErroBanco;

/// As migrações, em ordem: a de índice `i` leva da versão `i` à `i + 1`.
pub(crate) const MIGRACOES: &[&str] = &[V1, V2];

/// A versão do esquema deste app.
pub const VERSAO: u32 = MIGRACOES.len() as u32;

/// Versão 1: o esquema do Room na versão 13.
const V1: &str = "
CREATE TABLE conversa (
    id INTEGER NOT NULL,
    tipo INTEGER NOT NULL,
    descricao TEXT,
    nome TEXT,
    destinatarioId INTEGER,
    ultimaMensagemId INTEGER NOT NULL,
    ultimaMensagemEm INTEGER,
    ultimaMensagemTexto TEXT,
    naoLidas INTEGER NOT NULL,
    fixadaOrdem INTEGER,
    arquivadaEm INTEGER,
    avatarUrl TEXT,
    emoji TEXT,
    chamada INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (id)
);

CREATE TABLE mensagem (
    id INTEGER NOT NULL,
    conversaId INTEGER NOT NULL,
    remetenteId INTEGER NOT NULL,
    remetente TEXT NOT NULL,
    inserida INTEGER NOT NULL,
    visivelEm INTEGER,
    excluidaEm INTEGER,
    dataEfetiva INTEGER NOT NULL,
    referenciaJson TEXT,
    recebida INTEGER NOT NULL,
    visualizada INTEGER NOT NULL,
    reproduzida INTEGER NOT NULL,
    enviando INTEGER NOT NULL,
    falhou INTEGER NOT NULL,
    postagemJson TEXT,
    confirmacaoJson TEXT,
    postagemId INTEGER,
    pastas TEXT NOT NULL DEFAULT '',
    PRIMARY KEY (id)
);
CREATE INDEX index_mensagem_conversaId ON mensagem (conversaId);
CREATE INDEX index_mensagem_conversaId_dataEfetiva ON mensagem (conversaId, dataEfetiva);

CREATE TABLE conteudo (
    mensagemId INTEGER NOT NULL,
    ordem INTEGER NOT NULL,
    id INTEGER,
    tipo INTEGER NOT NULL,
    conteudo TEXT NOT NULL,
    nome TEXT NOT NULL,
    extensao TEXT NOT NULL,
    transcricaoStatus INTEGER NOT NULL,
    transcricao TEXT NOT NULL,
    chatChamadaId INTEGER,
    duracao REAL,
    intensidade TEXT,
    PRIMARY KEY (mensagemId, ordem),
    FOREIGN KEY (mensagemId) REFERENCES mensagem (id) ON UPDATE NO ACTION ON DELETE CASCADE
);

CREATE TABLE reacao (
    mensagemId INTEGER NOT NULL,
    emoji TEXT NOT NULL,
    quantidade INTEGER NOT NULL,
    reagiu INTEGER NOT NULL,
    usuariosJson TEXT NOT NULL,
    ordem INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (mensagemId, emoji),
    FOREIGN KEY (mensagemId) REFERENCES mensagem (id) ON UPDATE NO ACTION ON DELETE CASCADE
);

CREATE TABLE contato (
    id INTEGER NOT NULL,
    nome TEXT NOT NULL,
    login TEXT NOT NULL,
    email TEXT,
    telefone TEXT,
    avatarUrl TEXT,
    bot INTEGER NOT NULL DEFAULT 0,
    criadoEm INTEGER,
    PRIMARY KEY (id)
);

CREATE TABLE atividade (
    id INTEGER NOT NULL,
    tipo INTEGER NOT NULL,
    criadoEm INTEGER,
    pendente INTEGER NOT NULL,
    autorId INTEGER,
    autorNome TEXT,
    autorAvatarUrl TEXT,
    conversaId INTEGER,
    conversaTipo INTEGER,
    conversaDescricao TEXT,
    mensagemId INTEGER,
    conteudoTipo INTEGER,
    texto TEXT,
    chamadaId INTEGER,
    chamadaTipo INTEGER,
    emoji TEXT,
    PRIMARY KEY (id)
);

CREATE TABLE chamada_historico (
    id INTEGER NOT NULL,
    tipo INTEGER NOT NULL,
    status INTEGER NOT NULL,
    criadoEm INTEGER,
    criadoPor INTEGER,
    conversaId INTEGER,
    iniciada INTEGER,
    finalizada INTEGER,
    duracaoSegundos INTEGER,
    participantesJson TEXT NOT NULL,
    PRIMARY KEY (id)
);

CREATE TABLE envio_pendente (
    idFila INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    conversaId INTEGER NOT NULL,
    mensagemIdLocal INTEGER NOT NULL,
    payloadJson TEXT NOT NULL,
    tentativas INTEGER NOT NULL,
    criadoEm INTEGER NOT NULL
);
CREATE UNIQUE INDEX index_envio_pendente_mensagemIdLocal ON envio_pendente (mensagemIdLocal);

CREATE TABLE sync_estado (
    chave TEXT NOT NULL,
    valor TEXT NOT NULL,
    PRIMARY KEY (chave)
);

CREATE TABLE rascunho (
    conversaId INTEGER NOT NULL,
    texto TEXT NOT NULL,
    anexosJson TEXT NOT NULL,
    referenciaTipo INTEGER,
    referenciaMensagemId INTEGER,
    atualizadoEm INTEGER NOT NULL,
    PRIMARY KEY (conversaId)
);

CREATE TABLE resumo (
    usuarioId INTEGER NOT NULL,
    conversaId INTEGER NOT NULL,
    json TEXT NOT NULL,
    geradoEm INTEGER NOT NULL,
    PRIMARY KEY (usuarioId, conversaId)
);
";

/// Versão 2 (TODO 7.18, registro `2026-11-22-69`): o rascunho de cada conta e conversa (a chave do
/// web, `usuarioId:conversaId`, e a do `resumo`). O fim da sessão já apaga o banco (W2, 2.4); a
/// conta na chave é a defesa a mais para o rascunho, que guarda o texto da mensagem. A tabela da
/// versão 1 nunca foi escrita pelo app (o rascunho chegou com esta versão): sai e volta com a
/// coluna nova, sem nada a levar.
const V2: &str = "
DROP TABLE rascunho;
CREATE TABLE rascunho (
    usuarioId INTEGER NOT NULL,
    conversaId INTEGER NOT NULL,
    texto TEXT NOT NULL,
    anexosJson TEXT NOT NULL,
    referenciaTipo INTEGER,
    referenciaMensagemId INTEGER,
    atualizadoEm INTEGER NOT NULL,
    PRIMARY KEY (usuarioId, conversaId)
);
";

/// Esvazia todas as tabelas (os filhos antes da mensagem). Tabela nova entra aqui também (o teste
/// [`testes::apagar_tudo_cobre_todas_as_tabelas`] confere).
pub(crate) const APAGAR_TUDO: &str = "
DELETE FROM conteudo;
DELETE FROM reacao;
DELETE FROM mensagem;
DELETE FROM conversa;
DELETE FROM contato;
DELETE FROM atividade;
DELETE FROM chamada_historico;
DELETE FROM envio_pendente;
DELETE FROM sync_estado;
DELETE FROM rascunho;
DELETE FROM resumo;
";

/// Leva o banco até a última das `migracoes`. Cada passo lê a versão dentro da própria transação
/// (`IMMEDIATE`, que já pega a trava de escrita): dois processos abrindo juntos não aplicam a mesma
/// migração duas vezes.
pub(crate) fn migrar(conexao: &mut Connection, migracoes: &[&str]) -> Result<(), ErroBanco> {
    let app = migracoes.len() as u32;
    loop {
        let transacao = conexao.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let banco: u32 = transacao.pragma_query_value(None, "user_version", |linha| linha.get(0))?;
        if banco > app {
            return Err(ErroBanco::VersaoMaisNova { banco, app });
        }
        let Some(migracao) = migracoes.get(banco as usize) else {
            return Ok(());
        };
        transacao.execute_batch(migracao)?;
        transacao.pragma_update(None, "user_version", banco + 1)?;
        transacao.commit()?;
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// (coluna, tipo, `NOT NULL`, padrão, posição na chave primária), do `13.json` do Room.
    type Coluna = (&'static str, &'static str, bool, Option<&'static str>, i64);

    /// O esquema do Room na versão 13 (K `core/database/schemas/com.conversa.app.core.database.ConversaBanco/13.json`,
    /// `identityHash` `e32136f120576be7831162babc1ccf46`), escrito daquele arquivo, não do [`V1`].
    const ROOM_13: &[(&str, &[Coluna])] = &[
        (
            "conversa",
            &[
                ("id", "INTEGER", true, None, 1),
                ("tipo", "INTEGER", true, None, 0),
                ("descricao", "TEXT", false, None, 0),
                ("nome", "TEXT", false, None, 0),
                ("destinatarioId", "INTEGER", false, None, 0),
                ("ultimaMensagemId", "INTEGER", true, None, 0),
                ("ultimaMensagemEm", "INTEGER", false, None, 0),
                ("ultimaMensagemTexto", "TEXT", false, None, 0),
                ("naoLidas", "INTEGER", true, None, 0),
                ("fixadaOrdem", "INTEGER", false, None, 0),
                ("arquivadaEm", "INTEGER", false, None, 0),
                ("avatarUrl", "TEXT", false, None, 0),
                ("emoji", "TEXT", false, None, 0),
                ("chamada", "INTEGER", true, Some("0"), 0),
            ],
        ),
        (
            "mensagem",
            &[
                ("id", "INTEGER", true, None, 1),
                ("conversaId", "INTEGER", true, None, 0),
                ("remetenteId", "INTEGER", true, None, 0),
                ("remetente", "TEXT", true, None, 0),
                ("inserida", "INTEGER", true, None, 0),
                ("visivelEm", "INTEGER", false, None, 0),
                ("excluidaEm", "INTEGER", false, None, 0),
                ("dataEfetiva", "INTEGER", true, None, 0),
                ("referenciaJson", "TEXT", false, None, 0),
                ("recebida", "INTEGER", true, None, 0),
                ("visualizada", "INTEGER", true, None, 0),
                ("reproduzida", "INTEGER", true, None, 0),
                ("enviando", "INTEGER", true, None, 0),
                ("falhou", "INTEGER", true, None, 0),
                ("postagemJson", "TEXT", false, None, 0),
                ("confirmacaoJson", "TEXT", false, None, 0),
                ("postagemId", "INTEGER", false, None, 0),
                ("pastas", "TEXT", true, Some("''"), 0),
            ],
        ),
        (
            "conteudo",
            &[
                ("mensagemId", "INTEGER", true, None, 1),
                ("ordem", "INTEGER", true, None, 2),
                ("id", "INTEGER", false, None, 0),
                ("tipo", "INTEGER", true, None, 0),
                ("conteudo", "TEXT", true, None, 0),
                ("nome", "TEXT", true, None, 0),
                ("extensao", "TEXT", true, None, 0),
                ("transcricaoStatus", "INTEGER", true, None, 0),
                ("transcricao", "TEXT", true, None, 0),
                ("chatChamadaId", "INTEGER", false, None, 0),
                ("duracao", "REAL", false, None, 0),
                ("intensidade", "TEXT", false, None, 0),
            ],
        ),
        (
            "reacao",
            &[
                ("mensagemId", "INTEGER", true, None, 1),
                ("emoji", "TEXT", true, None, 2),
                ("quantidade", "INTEGER", true, None, 0),
                ("reagiu", "INTEGER", true, None, 0),
                ("usuariosJson", "TEXT", true, None, 0),
                ("ordem", "INTEGER", true, Some("0"), 0),
            ],
        ),
        (
            "contato",
            &[
                ("id", "INTEGER", true, None, 1),
                ("nome", "TEXT", true, None, 0),
                ("login", "TEXT", true, None, 0),
                ("email", "TEXT", false, None, 0),
                ("telefone", "TEXT", false, None, 0),
                ("avatarUrl", "TEXT", false, None, 0),
                ("bot", "INTEGER", true, Some("0"), 0),
                ("criadoEm", "INTEGER", false, None, 0),
            ],
        ),
        (
            "atividade",
            &[
                ("id", "INTEGER", true, None, 1),
                ("tipo", "INTEGER", true, None, 0),
                ("criadoEm", "INTEGER", false, None, 0),
                ("pendente", "INTEGER", true, None, 0),
                ("autorId", "INTEGER", false, None, 0),
                ("autorNome", "TEXT", false, None, 0),
                ("autorAvatarUrl", "TEXT", false, None, 0),
                ("conversaId", "INTEGER", false, None, 0),
                ("conversaTipo", "INTEGER", false, None, 0),
                ("conversaDescricao", "TEXT", false, None, 0),
                ("mensagemId", "INTEGER", false, None, 0),
                ("conteudoTipo", "INTEGER", false, None, 0),
                ("texto", "TEXT", false, None, 0),
                ("chamadaId", "INTEGER", false, None, 0),
                ("chamadaTipo", "INTEGER", false, None, 0),
                ("emoji", "TEXT", false, None, 0),
            ],
        ),
        (
            "chamada_historico",
            &[
                ("id", "INTEGER", true, None, 1),
                ("tipo", "INTEGER", true, None, 0),
                ("status", "INTEGER", true, None, 0),
                ("criadoEm", "INTEGER", false, None, 0),
                ("criadoPor", "INTEGER", false, None, 0),
                ("conversaId", "INTEGER", false, None, 0),
                ("iniciada", "INTEGER", false, None, 0),
                ("finalizada", "INTEGER", false, None, 0),
                ("duracaoSegundos", "INTEGER", false, None, 0),
                ("participantesJson", "TEXT", true, None, 0),
            ],
        ),
        (
            "envio_pendente",
            &[
                ("idFila", "INTEGER", true, None, 1),
                ("conversaId", "INTEGER", true, None, 0),
                ("mensagemIdLocal", "INTEGER", true, None, 0),
                ("payloadJson", "TEXT", true, None, 0),
                ("tentativas", "INTEGER", true, None, 0),
                ("criadoEm", "INTEGER", true, None, 0),
            ],
        ),
        (
            "sync_estado",
            &[("chave", "TEXT", true, None, 1), ("valor", "TEXT", true, None, 0)],
        ),
        (
            "rascunho",
            &[
                ("conversaId", "INTEGER", true, None, 1),
                ("texto", "TEXT", true, None, 0),
                ("anexosJson", "TEXT", true, None, 0),
                ("referenciaTipo", "INTEGER", false, None, 0),
                ("referenciaMensagemId", "INTEGER", false, None, 0),
                ("atualizadoEm", "INTEGER", true, None, 0),
            ],
        ),
        (
            "resumo",
            &[
                ("usuarioId", "INTEGER", true, None, 1),
                ("conversaId", "INTEGER", true, None, 2),
                ("json", "TEXT", true, None, 0),
                ("geradoEm", "INTEGER", true, None, 0),
            ],
        ),
    ];

    /// (nome, tabela, único, colunas), do mesmo `13.json`.
    const INDICES_ROOM_13: &[(&str, &str, bool, &[&str])] = &[
        ("index_mensagem_conversaId", "mensagem", false, &["conversaId"]),
        (
            "index_mensagem_conversaId_dataEfetiva",
            "mensagem",
            false,
            &["conversaId", "dataEfetiva"],
        ),
        (
            "index_envio_pendente_mensagemIdLocal",
            "envio_pendente",
            true,
            &["mensagemIdLocal"],
        ),
    ];

    /// O `rascunho` da versão 2: o da 13 do Room com a conta na frente da chave.
    const RASCUNHO_V2: &[Coluna] = &[
        ("usuarioId", "INTEGER", true, None, 1),
        ("conversaId", "INTEGER", true, None, 2),
        ("texto", "TEXT", true, None, 0),
        ("anexosJson", "TEXT", true, None, 0),
        ("referenciaTipo", "INTEGER", false, None, 0),
        ("referenciaMensagemId", "INTEGER", false, None, 0),
        ("atualizadoEm", "INTEGER", true, None, 0),
    ];

    /// Um banco em memória levado até a última das `migracoes`.
    fn na_versao(migracoes: &[&str]) -> Connection {
        let mut conexao = Connection::open_in_memory().expect("banco em memória");
        migrar(&mut conexao, migracoes).expect("migrar");
        conexao
    }

    fn aberto() -> Connection {
        na_versao(MIGRACOES)
    }

    fn versao(conexao: &Connection) -> u32 {
        conexao
            .pragma_query_value(None, "user_version", |l| l.get(0))
            .expect("versão")
    }

    fn tabelas(conexao: &Connection) -> Vec<String> {
        let mut consulta = conexao
            .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name")
            .expect("consulta");
        consulta
            .query_map([], |l| l.get(0))
            .expect("tabelas")
            .collect::<Result<_, _>>()
            .expect("tabelas")
    }

    /// A versão 1 é o esquema do Room na versão 13.
    #[test]
    fn o_esquema_e_o_do_room_na_versao_13() {
        conferir_o_esquema(&na_versao(&[V1]), ROOM_13);
    }

    /// A versão 2 é a 1 com a conta na chave do `rascunho`; o resto, igual.
    #[test]
    fn a_versao_2_e_a_do_room_com_o_rascunho_por_conta() {
        let esquema: Vec<(&str, &[Coluna])> = ROOM_13
            .iter()
            .map(|&(tabela, colunas)| (tabela, if tabela == "rascunho" { RASCUNHO_V2 } else { colunas }))
            .collect();
        conferir_o_esquema(&aberto(), &esquema);
    }

    /// As tabelas, as colunas (tipo, `NOT NULL`, padrão, chave) e os índices de `conexao` são os do
    /// `esquema` (e os do [`INDICES_ROOM_13`]).
    fn conferir_o_esquema(conexao: &Connection, esquema: &[(&str, &[Coluna])]) {
        let mut esperadas: Vec<&str> = esquema.iter().map(|(tabela, _)| *tabela).collect();
        esperadas.sort_unstable();
        assert_eq!(tabelas(conexao), esperadas);

        for (tabela, colunas) in esquema {
            let mut consulta = conexao
                .prepare("SELECT name, type, \"notnull\", dflt_value, pk FROM pragma_table_info(?1) ORDER BY cid")
                .expect("consulta");
            let lidas: Vec<(String, String, bool, Option<String>, i64)> = consulta
                .query_map([tabela], |l| {
                    Ok((l.get(0)?, l.get(1)?, l.get(2)?, l.get(3)?, l.get(4)?))
                })
                .expect("colunas")
                .collect::<Result<_, _>>()
                .expect("colunas");
            let esperadas: Vec<(String, String, bool, Option<String>, i64)> = colunas
                .iter()
                .map(|(nome, tipo, nao_nulo, padrao, chave)| {
                    (
                        nome.to_string(),
                        tipo.to_string(),
                        *nao_nulo,
                        padrao.map(str::to_string),
                        *chave,
                    )
                })
                .collect();
            assert_eq!(lidas, esperadas, "colunas de {tabela}");
        }

        let mut consulta = conexao
            .prepare("SELECT name FROM sqlite_master WHERE type = 'index' AND name NOT LIKE 'sqlite_autoindex_%' ORDER BY name")
            .expect("consulta");
        let nomes: Vec<String> = consulta
            .query_map([], |l| l.get(0))
            .expect("índices")
            .collect::<Result<_, _>>()
            .expect("índices");
        let mut esperados: Vec<&str> = INDICES_ROOM_13.iter().map(|(nome, ..)| *nome).collect();
        esperados.sort_unstable();
        assert_eq!(nomes, esperados);
        for (nome, tabela, unico, colunas) in INDICES_ROOM_13 {
            let lido: bool = conexao
                .query_row(
                    "SELECT \"unique\" FROM pragma_index_list(?1) WHERE name = ?2",
                    [tabela, nome],
                    |l| l.get(0),
                )
                .expect("índice");
            assert_eq!(lido, *unico, "{nome}");
            let mut consulta = conexao
                .prepare("SELECT name FROM pragma_index_info(?1) ORDER BY seqno")
                .expect("consulta");
            let lidas: Vec<String> = consulta
                .query_map([nome], |l| l.get(0))
                .expect("colunas")
                .collect::<Result<_, _>>()
                .expect("colunas");
            assert_eq!(lidas, *colunas, "{nome}");
        }
    }

    #[test]
    fn as_chaves_estrangeiras_sao_as_do_room() {
        let conexao = aberto();
        for tabela in ["conteudo", "reacao"] {
            let chave: (String, String, String, String, String) = conexao
                .query_row(
                    "SELECT \"table\", \"from\", \"to\", on_update, on_delete FROM pragma_foreign_key_list(?1)",
                    [tabela],
                    |l| Ok((l.get(0)?, l.get(1)?, l.get(2)?, l.get(3)?, l.get(4)?)),
                )
                .expect("chave estrangeira");
            assert_eq!(
                chave,
                (
                    "mensagem".into(),
                    "mensagemId".into(),
                    "id".into(),
                    "NO ACTION".into(),
                    "CASCADE".into()
                )
            );
        }
        let outras: i64 = conexao
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master m, pragma_foreign_key_list(m.name) WHERE m.type = 'table' AND m.name NOT IN ('conteudo', 'reacao')",
                [],
                |l| l.get(0),
            )
            .expect("contagem");
        assert_eq!(outras, 0);
    }

    #[test]
    fn apagar_tudo_cobre_todas_as_tabelas() {
        let apagadas: Vec<&str> = APAGAR_TUDO
            .lines()
            .filter_map(|l| l.strip_prefix("DELETE FROM ")?.strip_suffix(';'))
            .collect();
        let mut apagadas: Vec<String> = apagadas.into_iter().map(str::to_string).collect();
        apagadas.sort_unstable();
        let conexao = aberto();
        // A `sqlite_sequence` (do AUTOINCREMENT) não é dado: fica.
        assert_eq!(apagadas, tabelas(&conexao));
    }

    #[test]
    fn abrir_de_novo_nao_reaplica() {
        let mut conexao = aberto();
        assert_eq!(versao(&conexao), VERSAO);
        conexao
            .execute("INSERT INTO contato (id, nome, login) VALUES (8, 'Bia', 'bia')", [])
            .expect("contato");
        migrar(&mut conexao, MIGRACOES).expect("migrar de novo");
        assert_eq!(versao(&conexao), VERSAO);
        let nome: String = conexao
            .query_row("SELECT nome FROM contato WHERE id = 8", [], |l| l.get(0))
            .expect("contato");
        assert_eq!(nome, "Bia");
    }

    /// A migração de verdade (TODO 1.11; K `MigracoesTest.kt`): um banco criado na versão 1, com
    /// uma linha em cada tabela, vai à 2. O que estava gravado fica, tabela a tabela; o rascunho da
    /// versão 1 sai (o app nunca o escreveu), e o novo guarda um por conta e conversa.
    #[test]
    fn a_versao_2_leva_o_banco_da_1() {
        let mut conexao = na_versao(&[V1]);
        assert_eq!(versao(&conexao), 1);
        conexao
            .execute_batch(
                "INSERT INTO conversa (id, tipo, ultimaMensagemId, naoLidas) VALUES (42, 2, 900, 3);
                 INSERT INTO mensagem (id, conversaId, remetenteId, remetente, inserida, dataEfetiva, recebida, visualizada, reproduzida, enviando, falhou)
                     VALUES (900, 42, 8, 'Bia', 1, 1, 1, 1, 0, 0, 0);
                 INSERT INTO conteudo (mensagemId, ordem, tipo, conteudo, nome, extensao, transcricaoStatus, transcricao)
                     VALUES (900, 1, 1, 'oi', '', '', 0, '');
                 INSERT INTO reacao (mensagemId, emoji, quantidade, reagiu, usuariosJson) VALUES (900, '👍', 1, 0, '[]');
                 INSERT INTO contato (id, nome, login) VALUES (8, 'Bia', 'bia');
                 INSERT INTO atividade (id, tipo, pendente) VALUES (1, 1, 1);
                 INSERT INTO chamada_historico (id, tipo, status, participantesJson) VALUES (1, 1, 1, '[]');
                 INSERT INTO envio_pendente (conversaId, mensagemIdLocal, payloadJson, tentativas, criadoEm) VALUES (42, -1, '{}', 0, 1);
                 INSERT INTO sync_estado (chave, valor) VALUES ('mensagens_novas_ate', '2026-11-22');
                 INSERT INTO rascunho (conversaId, texto, anexosJson, atualizadoEm) VALUES (42, 'da versão 1', '[]', 1);
                 INSERT INTO resumo (usuarioId, conversaId, json, geradoEm) VALUES (7, 42, '{}', 1);",
            )
            .expect("uma linha em cada tabela");

        migrar(&mut conexao, MIGRACOES).expect("versão 2");
        assert_eq!(versao(&conexao), 2);
        let linhas = |tabela: &str| -> i64 {
            conexao
                .query_row(&format!("SELECT COUNT(*) FROM {tabela}"), [], |l| l.get(0))
                .expect("contagem")
        };
        for (tabela, _) in ROOM_13 {
            let esperadas = if *tabela == "rascunho" { 0 } else { 1 };
            assert_eq!(linhas(tabela), esperadas, "as linhas de {tabela}");
        }
        let (nao_lidas, texto): (i64, String) = conexao
            .query_row(
                "SELECT c.naoLidas, t.conteudo FROM conversa c JOIN mensagem m ON m.conversaId = c.id JOIN conteudo t ON t.mensagemId = m.id",
                [],
                |l| Ok((l.get(0)?, l.get(1)?)),
            )
            .expect("a conversa com a mensagem");
        assert_eq!((nao_lidas, texto.as_str()), (3, "oi"));

        // Um rascunho por conta e conversa: a mesma conversa em duas contas, e não duas vezes na
        // mesma conta.
        let gravar = |usuario: i64| {
            conexao.execute(
                "INSERT INTO rascunho (usuarioId, conversaId, texto, anexosJson, atualizadoEm) VALUES (?1, 42, 'oi', '[]', 1)",
                [usuario],
            )
        };
        gravar(7).expect("o da conta 7");
        gravar(8).expect("o da conta 8, na mesma conversa");
        assert!(gravar(7).is_err(), "a chave é a conta e a conversa");
        assert_eq!(linhas("rascunho"), 2);
    }

    /// O mecanismo, com uma versão nova de mentira: o que estava gravado fica e a coluna nova tem
    /// o padrão (como o `MigracoesTest.kt`). A de verdade é a [`a_versao_2_leva_o_banco_da_1`].
    #[test]
    fn uma_versao_nova_leva_o_banco_da_anterior() {
        let mut conexao = Connection::open_in_memory().expect("banco");
        migrar(&mut conexao, &[V1]).expect("versão 1");
        conexao
            .execute(
                "INSERT INTO conversa (id, tipo, ultimaMensagemId, naoLidas) VALUES (42, 2, 900, 3)",
                [],
            )
            .expect("conversa");
        let v2 = "ALTER TABLE conversa ADD COLUMN silenciada INTEGER NOT NULL DEFAULT 0;";
        migrar(&mut conexao, &[V1, v2]).expect("versão 2");
        assert_eq!(versao(&conexao), 2);
        let (nao_lidas, silenciada): (i64, i64) = conexao
            .query_row("SELECT naoLidas, silenciada FROM conversa WHERE id = 42", [], |l| {
                Ok((l.get(0)?, l.get(1)?))
            })
            .expect("conversa");
        assert_eq!((nao_lidas, silenciada), (3, 0));
    }

    #[test]
    fn migracao_com_erro_nao_muda_a_versao() {
        let mut conexao = aberto();
        let quebrada = "ALTER TABLE conversa ADD COLUMN boa INTEGER; ALTER TABLE nao_existe ADD COLUMN x INTEGER;";
        let mut com_a_quebrada = MIGRACOES.to_vec();
        com_a_quebrada.push(quebrada);
        assert!(matches!(
            migrar(&mut conexao, &com_a_quebrada),
            Err(ErroBanco::Sqlite(_))
        ));
        assert_eq!(versao(&conexao), VERSAO);
        // Nem a primeira metade ficou.
        let colunas: i64 = conexao
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('conversa') WHERE name = 'boa'",
                [],
                |l| l.get(0),
            )
            .expect("colunas");
        assert_eq!(colunas, 0);
    }

    #[test]
    fn banco_de_versao_mais_nova_nao_abre() {
        let mut conexao = aberto();
        conexao.pragma_update(None, "user_version", 99).expect("versão");
        match migrar(&mut conexao, MIGRACOES) {
            Err(ErroBanco::VersaoMaisNova { banco, app }) => assert_eq!((banco, app), (99, VERSAO)),
            outro => panic!("esperava VersaoMaisNova, veio {outro:?}"),
        }
        assert_eq!(versao(&conexao), 99);
    }
}
