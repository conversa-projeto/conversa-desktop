//! O `SessaoStore` (≈ `SessaoStore.kt`): a sessão de quem entrou, em JSON cifrado (DPAPI no Windows)
//! em `%LOCALAPPDATA%\Conversa\sessao.dat`. Guarda o token e os dados do usuário; **nunca a senha**:
//! nenhuma função daqui a recebe, e a [`Sessao`] não tem campo para ela (D13, DSK-23).

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use conversa_modelo::Segredo;
use conversa_modelo::sessao::Sessao;
use serde::{Deserialize, Serialize};

use crate::cifrador::{Cifrador, ErroCifra};
use crate::gravacao::{apagar, gravar_atomico, ler_se_existir};

/// O que vai cifrado no arquivo (o `SessaoGravada` do Kotlin). Nunca contém a senha.
#[derive(Serialize, Deserialize)]
struct SessaoGravada {
    token: Segredo,
    usuario_id: i64,
    nome: String,
    #[serde(default)]
    email: Option<String>,
    #[serde(default)]
    telefone: Option<String>,
    #[serde(default)]
    avatar_identificador: Option<String>,
    #[serde(default)]
    dispositivo_id: Option<i64>,
}

/// O conteúdo do arquivo, com a versão do formato.
#[derive(Serialize, Deserialize)]
struct ArquivoSessao {
    versao: u32,
    sessao: SessaoGravada,
}

const VERSAO_DO_ARQUIVO: u32 = 1;

impl From<&Sessao> for SessaoGravada {
    fn from(s: &Sessao) -> Self {
        SessaoGravada {
            token: s.token.clone(),
            usuario_id: s.usuario_id,
            nome: s.nome.clone(),
            email: s.email.clone(),
            telefone: s.telefone.clone(),
            avatar_identificador: s.avatar_identificador.clone(),
            dispositivo_id: s.dispositivo_id,
        }
    }
}

impl From<SessaoGravada> for Sessao {
    fn from(s: SessaoGravada) -> Self {
        Sessao {
            token: s.token,
            usuario_id: s.usuario_id,
            nome: s.nome,
            email: s.email,
            telefone: s.telefone,
            avatar_identificador: s.avatar_identificador,
            dispositivo_id: s.dispositivo_id,
        }
    }
}

/// Por que a sessão não foi lida ou gravada. Nenhum texto leva o token nem os dados da sessão.
#[derive(Debug)]
pub enum ErroSessao {
    /// Sem `%LOCALAPPDATA%` (nem `$HOME` fora do Windows): não há onde gravar.
    SemPasta,
    /// O sistema não tem cofre ligado a este app (fora do Windows, por enquanto): a sessão não é
    /// guardada, e a pessoa entra a cada abertura.
    SemCofre,
    Arquivo(std::io::Error),
    Cifra(ErroCifra),
    /// O arquivo existe, mas não se lê: de outra conta do Windows ou de outro computador (a DPAPI
    /// recusa), alterado ou de um formato desconhecido. Quem chama trata como "sem sessão": a pessoa
    /// entra de novo e o arquivo é trocado.
    Ilegivel,
}

impl fmt::Display for ErroSessao {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroSessao::SemPasta => f.write_str("sem pasta para a sessão (LOCALAPPDATA)"),
            ErroSessao::SemCofre => f.write_str("este sistema ainda não tem onde guardar a sessão cifrada"),
            ErroSessao::Arquivo(e) => write!(f, "o arquivo da sessão: {e}"),
            ErroSessao::Cifra(e) => write!(f, "a cifra da sessão: {e}"),
            ErroSessao::Ilegivel => {
                f.write_str("o arquivo da sessão não se lê (de outra conta, alterado ou de outro formato)")
            }
        }
    }
}

impl std::error::Error for ErroSessao {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ErroSessao::Arquivo(e) => Some(e),
            ErroSessao::Cifra(e) => Some(e),
            _ => None,
        }
    }
}

/// `%LOCALAPPDATA%\Conversa\sessao.dat` (fora do Windows, `$XDG_DATA_HOME/conversa/sessao.dat` ou
/// `~/.local/share/conversa/sessao.dat`). Fica na pasta local, que não acompanha o perfil móvel do
/// Windows: a sessão é deste computador.
pub fn caminho_padrao_da_sessao() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var_os("LOCALAPPDATA")
            .filter(|p| !p.is_empty())
            .map(|p| PathBuf::from(p).join("Conversa").join("sessao.dat"))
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
            .map(|p| p.join("conversa").join("sessao.dat"))
    }
}

/// Guarda a sessão cifrada. As operações são curtas e de disco: do runtime do `tokio`, pelo
/// `spawn_blocking`.
pub struct SessaoStore {
    caminho: PathBuf,
    cifrador: Box<dyn Cifrador>,
    /// Uma gravação por vez (o temporário é um só).
    gravando: Mutex<()>,
}

impl fmt::Debug for SessaoStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SessaoStore")
            .field("caminho", &self.caminho)
            .finish_non_exhaustive()
    }
}

impl SessaoStore {
    pub fn novo(caminho: PathBuf, cifrador: impl Cifrador + 'static) -> Self {
        SessaoStore {
            caminho,
            cifrador: Box::new(cifrador),
            gravando: Mutex::new(()),
        }
    }

    /// O do sistema: [`caminho_padrao_da_sessao`] com a DPAPI.
    pub fn do_sistema() -> Result<SessaoStore, ErroSessao> {
        #[cfg(windows)]
        {
            let caminho = caminho_padrao_da_sessao().ok_or(ErroSessao::SemPasta)?;
            Ok(SessaoStore::novo(caminho, crate::cifrador::Dpapi::da_sessao()))
        }
        #[cfg(not(windows))]
        {
            Err(ErroSessao::SemCofre)
        }
    }

    pub fn caminho(&self) -> &Path {
        &self.caminho
    }

    /// A sessão guardada; sem arquivo (ou vazio), `None`.
    pub fn ler(&self) -> Result<Option<Sessao>, ErroSessao> {
        let Some(cifrado) = ler_se_existir(&self.caminho).map_err(ErroSessao::Arquivo)? else {
            return Ok(None);
        };
        if cifrado.is_empty() {
            return Ok(None);
        }
        let mut claro = self.cifrador.decifrar(&cifrado).map_err(|_| ErroSessao::Ilegivel)?;
        let lido = serde_json::from_slice::<ArquivoSessao>(&claro);
        // O texto claro (com o token) não fica na memória além do necessário.
        claro.fill(0);
        match lido {
            Ok(arquivo) if arquivo.versao == VERSAO_DO_ARQUIVO => Ok(Some(arquivo.sessao.into())),
            _ => Err(ErroSessao::Ilegivel),
        }
    }

    /// Grava a sessão (troca a anterior), de forma atômica.
    pub fn salvar(&self, sessao: &Sessao) -> Result<(), ErroSessao> {
        let arquivo = ArquivoSessao {
            versao: VERSAO_DO_ARQUIVO,
            sessao: sessao.into(),
        };
        let mut claro = serde_json::to_vec(&arquivo).map_err(|e| ErroSessao::Arquivo(e.into()))?;
        let cifrado = self.cifrador.cifrar(&claro);
        claro.fill(0);
        let cifrado = cifrado.map_err(ErroSessao::Cifra)?;
        let _vez = self.gravando.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        gravar_atomico(&self.caminho, &cifrado).map_err(ErroSessao::Arquivo)
    }

    /// "Sair da conta": apaga o arquivo. O `dispositivo_id` fica nas preferências (DSK-40).
    pub fn limpar(&self) -> Result<(), ErroSessao> {
        let _vez = self.gravando.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        apagar(&self.caminho).map_err(ErroSessao::Arquivo)
    }
}
