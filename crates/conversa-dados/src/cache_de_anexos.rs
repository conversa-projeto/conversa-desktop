//! O cache dos anexos baixados (TODO 4.5, FC-403, DSK-31; doc 07 §3.5): uma pasta com um arquivo
//! por anexo, `<pasta>\<identificador>`.
//!
//! - **O nome é o identificador validado** (S45): o conteúdo de um identificador nunca muda, então
//!   o anexo baixa uma vez só. O nome do anexo (`nome`, do servidor) não entra no caminho.
//! - **O download vai para um temporário** na mesma pasta, `<identificador>.<n>.parcial` (o
//!   renomear fica no mesmo disco), e só vira `<identificador>` depois de o SHA-256 conferir
//!   (`crate::downloads`). Os parciais que sobraram de um app fechado no meio somem ao abrir, e
//!   nenhum nome que não seja um identificador é lido como anexo.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use conversa_modelo::caminho_de_anexo::IdentificadorDeAnexo;

/// O fim do nome dos temporários.
const FIM_DO_PARCIAL: &str = ".parcial";

/// A pasta do cache. `Send + Sync`: vai num `Arc` para quem baixa.
pub struct CacheDeAnexos {
    pasta: PathBuf,
    /// Junta a conferência e o renomear de cada [`guardar`](Self::guardar): dois downloads do
    /// mesmo anexo não trocam um arquivo pelo outro.
    trava: Mutex<()>,
    /// O número de cada temporário.
    parciais: AtomicU64,
}

impl fmt::Debug for CacheDeAnexos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CacheDeAnexos")
            .field("pasta", &self.pasta)
            .finish_non_exhaustive()
    }
}

/// A pasta do cache não abriu.
#[derive(Debug)]
pub enum ErroDoCache {
    /// A pasta não pôde ser criada (ou lida).
    Pasta(io::Error),
}

impl fmt::Display for ErroDoCache {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pasta(erro) => write!(f, "a pasta do cache de anexos não abriu: {erro}"),
        }
    }
}

impl std::error::Error for ErroDoCache {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Pasta(erro) => Some(erro),
        }
    }
}

/// O temporário não entrou no cache.
#[derive(Debug)]
pub(crate) enum ErroAoGuardar {
    /// O renomear falhou.
    Disco(io::Error),
}

impl CacheDeAnexos {
    /// Abre (ou cria) o cache em `pasta` e apaga os temporários que sobraram.
    pub fn abrir(pasta: impl Into<PathBuf>) -> Result<CacheDeAnexos, ErroDoCache> {
        let pasta = pasta.into();
        fs::create_dir_all(&pasta).map_err(ErroDoCache::Pasta)?;
        let cache = CacheDeAnexos {
            pasta,
            trava: Mutex::new(()),
            parciais: AtomicU64::new(0),
        };
        cache.apagar_os_parciais();
        Ok(cache)
    }

    /// A pasta do cache.
    pub fn pasta(&self) -> &Path {
        &self.pasta
    }

    /// O anexo já está no cache (sem mexer em nada).
    pub fn contem(&self, identificador: &IdentificadorDeAnexo) -> bool {
        self.caminho(identificador).is_file()
    }

    /// O arquivo do anexo, se já está no cache. Lê o disco: fora da thread da tela.
    pub(crate) fn procurar(&self, identificador: &IdentificadorDeAnexo) -> Option<PathBuf> {
        let caminho = self.caminho(identificador);
        caminho.is_file().then_some(caminho)
    }

    /// Um temporário novo para baixar o anexo (o arquivo ainda não existe).
    pub(crate) fn novo_parcial(&self, identificador: &IdentificadorDeAnexo) -> PathBuf {
        let n = self.parciais.fetch_add(1, Ordering::Relaxed);
        self.pasta
            .join(format!("{}.{n}{FIM_DO_PARCIAL}", identificador.como_texto()))
    }

    /// Põe no cache o `parcial` já conferido, com o nome do identificador. Se outro download do
    /// mesmo anexo chegou antes, fica o que já está (o conteúdo é o mesmo, e ele pode estar
    /// aberto) e o `parcial` é apagado.
    pub(crate) fn guardar(
        &self,
        parcial: &Path,
        identificador: &IdentificadorDeAnexo,
    ) -> Result<PathBuf, ErroAoGuardar> {
        let _trava = self.travar();
        let destino = self.caminho(identificador);
        if destino.is_file() {
            apagar_se_existe(parcial);
            return Ok(destino);
        }
        fs::rename(parcial, &destino).map_err(ErroAoGuardar::Disco)?;
        Ok(destino)
    }

    fn caminho(&self, identificador: &IdentificadorDeAnexo) -> PathBuf {
        self.pasta.join(identificador.como_texto())
    }

    fn travar(&self) -> MutexGuard<'_, ()> {
        self.trava.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Os `.parcial` de um app que fechou no meio de um download.
    fn apagar_os_parciais(&self) {
        let Ok(entradas) = fs::read_dir(&self.pasta) else {
            return;
        };
        for entrada in entradas.flatten() {
            let nome = entrada.file_name();
            if nome.to_string_lossy().ends_with(FIM_DO_PARCIAL) {
                apagar_se_existe(&entrada.path());
            }
        }
    }
}

/// Apaga o arquivo; o que já não existe não é erro.
pub(crate) fn apagar_se_existe(caminho: &Path) {
    if let Err(erro) = fs::remove_file(caminho)
        && erro.kind() != io::ErrorKind::NotFound
    {
        tracing::warn!(%erro, "um temporário do cache de anexos não foi apagado");
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    fn id(texto: &str) -> IdentificadorDeAnexo {
        IdentificadorDeAnexo::validar(texto).expect("identificador")
    }

    #[test]
    fn os_parciais_que_sobraram_somem_ao_abrir() {
        let pasta = tempfile::tempdir().expect("pasta");
        fs::write(pasta.path().join(format!("{A}.3.parcial")), b"pela metade").expect("sobra");
        fs::write(pasta.path().join(A), b"inteiro").expect("anexo");
        let cache = CacheDeAnexos::abrir(pasta.path()).expect("cache");
        assert!(!pasta.path().join(format!("{A}.3.parcial")).exists());
        assert!(cache.contem(&id(A)));
    }

    #[test]
    fn guardar_renomeia_e_o_segundo_fica_com_o_primeiro() {
        let pasta = tempfile::tempdir().expect("pasta");
        let cache = CacheDeAnexos::abrir(pasta.path()).expect("cache");
        let primeiro = cache.novo_parcial(&id(A));
        let segundo = cache.novo_parcial(&id(A));
        assert_ne!(primeiro, segundo, "cada download com o seu temporário");
        fs::write(&primeiro, b"um").expect("grava");
        fs::write(&segundo, b"dois").expect("grava");

        let destino = cache.guardar(&primeiro, &id(A)).expect("guardado");
        assert_eq!(destino, pasta.path().join(A));
        assert_eq!(cache.guardar(&segundo, &id(A)).expect("guardado"), destino);
        assert_eq!(fs::read(&destino).expect("lê"), b"um");
        assert!(!primeiro.exists() && !segundo.exists());
        assert_eq!(cache.procurar(&id(A)), Some(destino));
    }
}
