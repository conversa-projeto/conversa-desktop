//! O banco local (≈ `:core:database` do Kotlin): SQLite (`rusqlite`, `bundled`) em
//! `%LOCALAPPDATA%\Conversa\conversa.db`, com as tabelas, as migrações versionadas e as consultas.
//! Nada de rede. Só depende do `conversa-modelo` (doc 07 §2).
//!
//! - **O esquema é o do Room do Kotlin na versão 13**: as mesmas tabelas, colunas, chaves e índices,
//!   com os nomes de lá. As diferenças estão no [`esquema`] (e o teste dele compara coluna a coluna).
//! - **As chamadas são síncronas e curtas.** O banco não conhece o `tokio`: do runtime, quem chama usa
//!   o `spawn_blocking`. Uma conexão só, atrás de um `Mutex`; cada escrita é uma transação.
//! - **No lugar do `Flow` do Room, o [`Banco::ao_mudar`]:** depois de cada escrita, o aviso com as
//!   tabelas que mudaram, para a camada de dados reler o que a tela mostra.
//! - É um cache do servidor (a fonte da verdade continua lá), mais o que só existe aqui: a fila de
//!   envio, os rascunhos, os resumos e o cursor da sincronização.
//! - **A [geração](Banco::geracao) dos dados da conta:** o [`Banco::apagar_tudo`] do "Sair da conta"
//!   passa à seguinte. Quem grava a resposta de um pedido ao servidor anota a geração antes de
//!   pedir e grava pelo [`Banco::na_geracao`]: a resposta que chega depois de a conta sair não
//!   volta ao disco.

mod atividades;
mod chamadas;
mod colunas;
mod contatos;
mod conversas;
pub mod entidades;
mod envios;
pub mod esquema;
mod estado;
mod mensagens;

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock};
use std::time::Duration;

use rusqlite::{Connection, TransactionBehavior};

pub use entidades::*;
pub use estado::CURSOR_MENSAGENS;

/// O que mudou numa escrita, para o aviso do [`Banco::ao_mudar`]. A `Mensagem` inclui os conteúdos
/// e as reações (a [`MensagemCompleta`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tabela {
    Conversa,
    Mensagem,
    Contato,
    Atividade,
    ChamadaHistorico,
    EnvioPendente,
    SyncEstado,
    Resumo,
    Rascunho,
}

impl Tabela {
    pub const TODAS: [Tabela; 9] = [
        Tabela::Conversa,
        Tabela::Mensagem,
        Tabela::Contato,
        Tabela::Atividade,
        Tabela::ChamadaHistorico,
        Tabela::EnvioPendente,
        Tabela::SyncEstado,
        Tabela::Resumo,
        Tabela::Rascunho,
    ];
}

/// Por que o banco não abriu ou a consulta falhou. O texto não leva valores das linhas: o do SQLite
/// diz a restrição e a coluna, nunca o conteúdo.
#[derive(Debug)]
pub enum ErroBanco {
    Sqlite(rusqlite::Error),
    /// O arquivo é de uma versão mais nova do app (voltou-se a uma versão anterior): o banco não é
    /// mexido, e quem abriu decide (é um cache: dá para apagar e recomeçar, depois de avisar).
    VersaoMaisNova {
        banco: u32,
        app: u32,
    },
    /// Sem `%LOCALAPPDATA%` (nem `$HOME` fora do Windows): não há onde gravar.
    SemPasta,
    /// A pasta do banco não pôde ser criada.
    Pasta(std::io::Error),
}

impl fmt::Display for ErroBanco {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroBanco::Sqlite(e) => write!(f, "erro do SQLite: {e}"),
            ErroBanco::VersaoMaisNova { banco, app } => {
                write!(f, "o banco está na versão {banco}, mais nova que a deste app ({app})")
            }
            ErroBanco::SemPasta => f.write_str("sem pasta para o banco local (LOCALAPPDATA)"),
            ErroBanco::Pasta(e) => write!(f, "a pasta do banco local não pôde ser criada: {e}"),
        }
    }
}

impl std::error::Error for ErroBanco {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ErroBanco::Sqlite(e) => Some(e),
            ErroBanco::Pasta(e) => Some(e),
            _ => None,
        }
    }
}

impl From<rusqlite::Error> for ErroBanco {
    fn from(e: rusqlite::Error) -> Self {
        ErroBanco::Sqlite(e)
    }
}

/// `%LOCALAPPDATA%\Conversa\conversa.db` (fora do Windows, `$XDG_DATA_HOME/conversa/conversa.db` ou
/// `~/.local/share/conversa/conversa.db`).
pub fn caminho_padrao() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var_os("LOCALAPPDATA")
            .filter(|p| !p.is_empty())
            .map(|p| PathBuf::from(p).join("Conversa").join("conversa.db"))
    }
    #[cfg(not(windows))]
    {
        std::env::var_os("XDG_DATA_HOME")
            .filter(|p| !p.is_empty())
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME")
                    .filter(|h| !h.is_empty())
                    .map(|h| PathBuf::from(h).join(".local").join("share"))
            })
            .map(|p| p.join("conversa").join("conversa.db"))
    }
}

type Aviso = dyn Fn(&[Tabela]) + Send + Sync;

/// O banco local aberto. `Send + Sync`: vai num `Arc` para quem precisar.
pub struct Banco {
    conexao: Mutex<Connection>,
    avisos: Mutex<Vec<Arc<Aviso>>>,
    /// A geração dos dados da conta. O `apagar_tudo` a avança com a trava de escrita; o
    /// `na_geracao` confere e grava com a de leitura, então as duas coisas nunca se cruzam.
    geracao: RwLock<u64>,
}

impl fmt::Debug for Banco {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Banco").finish_non_exhaustive()
    }
}

impl Banco {
    /// Abre (ou cria) o banco em `caminho`, criando a pasta, e leva o esquema à versão atual.
    pub fn abrir(caminho: &Path) -> Result<Banco, ErroBanco> {
        if let Some(pasta) = caminho.parent()
            && !pasta.as_os_str().is_empty()
        {
            std::fs::create_dir_all(pasta).map_err(ErroBanco::Pasta)?;
        }
        let conexao = Connection::open(caminho)?;
        // WAL, como o Room no Android: a leitura não espera a escrita, e uma escrita interrompida
        // não corrompe o arquivo.
        conexao.pragma_update_and_check(None, "journal_mode", "WAL", |linha| linha.get::<_, String>(0))?;
        Banco::preparar(conexao)
    }

    /// Abre o banco em [`caminho_padrao`].
    pub fn abrir_padrao() -> Result<Banco, ErroBanco> {
        let caminho = caminho_padrao().ok_or(ErroBanco::SemPasta)?;
        Banco::abrir(&caminho)
    }

    /// Um banco em memória, com o mesmo esquema (testes e *fakes*).
    pub fn em_memoria() -> Result<Banco, ErroBanco> {
        Banco::preparar(Connection::open_in_memory()?)
    }

    fn preparar(mut conexao: Connection) -> Result<Banco, ErroBanco> {
        conexao.busy_timeout(Duration::from_secs(5))?;
        // As chaves estrangeiras (conteúdo e reação → mensagem, com `ON DELETE CASCADE`) só valem
        // com este pragma, que o Room também liga ao abrir.
        conexao.pragma_update(None, "foreign_keys", true)?;
        // Cada transação confirmada vai ao disco: a mensagem otimista e a fila de envio não se
        // perdem nem com o computador desligando (doc 07 §3.3).
        conexao.pragma_update(None, "synchronous", "FULL")?;
        rusqlite::vtab::array::load_module(&conexao)?;
        esquema::migrar(&mut conexao, esquema::MIGRACOES)?;
        Ok(Banco {
            conexao: Mutex::new(conexao),
            avisos: Mutex::new(Vec::new()),
            geracao: RwLock::new(0),
        })
    }

    /// A versão do esquema gravada no arquivo (`PRAGMA user_version`).
    pub fn versao(&self) -> Result<u32, ErroBanco> {
        self.ler(|conexao| conexao.pragma_query_value(None, "user_version", |linha| linha.get(0)))
    }

    /// Chama `aviso` depois de cada escrita confirmada, com as tabelas que ela mexeu. Fora do
    /// `Mutex` da conexão: o aviso pode consultar o banco.
    pub fn ao_mudar(&self, aviso: impl Fn(&[Tabela]) + Send + Sync + 'static) {
        travar(&self.avisos).push(Arc::new(aviso));
    }

    /// A geração dos dados da conta de agora. Quem vai gravar a resposta de um pedido ao servidor
    /// a anota **antes** de pedir e grava pelo [`Banco::na_geracao`].
    pub fn geracao(&self) -> u64 {
        *self.geracao.read().unwrap_or_else(PoisonError::into_inner)
    }

    /// Roda `fazer` só se a geração ainda é a `geracao` anotada: `Ok(None)` se a conta saiu (o
    /// [`Banco::apagar_tudo`]) depois da anotação, e nada foi gravado. Durante `fazer`, o
    /// `apagar_tudo` espera: a gravação conferida nunca chega depois dele. `fazer`, e os avisos do
    /// [`Banco::ao_mudar`] que ele dispara, não podem chamar o `geracao`, o `na_geracao` nem o
    /// `apagar_tudo` (a trava não é reentrante).
    pub fn na_geracao<T>(
        &self,
        geracao: u64,
        fazer: impl FnOnce(&Banco) -> Result<T, ErroBanco>,
    ) -> Result<Option<T>, ErroBanco> {
        let atual = self.geracao.read().unwrap_or_else(PoisonError::into_inner);
        if *atual != geracao {
            return Ok(None);
        }
        fazer(self).map(Some)
    }

    /// Esvazia todas as tabelas (≈ `clearAllTables` do Room, no "Sair da conta") e passa à
    /// geração seguinte: o que foi pedido ao servidor antes não grava mais. Depois, o `VACUUM` e o
    /// *checkpoint* do WAL: o que foi apagado não fica nas páginas livres do arquivo.
    pub fn apagar_tudo(&self) -> Result<(), ErroBanco> {
        {
            // A geração passa antes de apagar, e mesmo se o apagar falhar no meio.
            let mut geracao = self.geracao.write().unwrap_or_else(PoisonError::into_inner);
            *geracao = geracao.wrapping_add(1);
            let mut conexao = self.conexao();
            let transacao = conexao.transaction_with_behavior(TransactionBehavior::Immediate)?;
            transacao.execute_batch(esquema::APAGAR_TUDO)?;
            transacao.commit()?;
            conexao.execute_batch("VACUUM")?;
            conexao.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))?;
        }
        self.avisar(&Tabela::TODAS);
        Ok(())
    }

    fn conexao(&self) -> MutexGuard<'_, Connection> {
        travar(&self.conexao)
    }

    /// Uma leitura. Sem transação: cada consulta é atômica no SQLite.
    pub(crate) fn ler<T>(&self, consulta: impl FnOnce(&Connection) -> rusqlite::Result<T>) -> Result<T, ErroBanco> {
        let conexao = self.conexao();
        Ok(consulta(&conexao)?)
    }

    /// Uma escrita numa transação (tudo ou nada); confirmada, avisa as `tabelas`.
    pub(crate) fn escrever<T>(
        &self,
        tabelas: &[Tabela],
        escrita: impl FnOnce(&Connection) -> rusqlite::Result<T>,
    ) -> Result<T, ErroBanco> {
        let valor = {
            let mut conexao = self.conexao();
            let transacao = conexao.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let valor = escrita(&transacao)?;
            transacao.commit()?;
            valor
        };
        self.avisar(tabelas);
        Ok(valor)
    }

    fn avisar(&self, tabelas: &[Tabela]) {
        let avisos = travar(&self.avisos).clone();
        for aviso in avisos {
            aviso(tabelas);
        }
    }
}

/// O `Mutex` envenenado (um *panic* com ele preso) continua utilizável: a transação aberta no
/// *panic* é desfeita quando sai de escopo, e a conexão fica como estava antes dela.
fn travar<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod regras {
    include!("../../regras-de-dependencia.rs");

    #[test]
    fn respeita_as_regras_de_dependencia() {
        conferir_dependencias(env!("CARGO_PKG_NAME"), include_str!("../Cargo.toml"));
    }
}
