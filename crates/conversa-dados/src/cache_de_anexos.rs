//! O cache dos anexos baixados (TODO 4.5 e 4.6, FC-403, FC-956, DSK-31; doc 07 §3.5): uma pasta
//! com um arquivo por anexo, `<pasta>\<identificador>`.
//!
//! - **Onde** ([`caminho_padrao_do_cache`]): `%LOCALAPPDATA%\Conversa\cache\anexos`, no perfil
//!   local. Nunca no `%APPDATA%` (o perfil móvel, que o Windows copia para o servidor do domínio a
//!   cada entrada e saída) nem na pasta do exe (a instalação em `Program Files` não é gravável).
//!   Fora do Windows, `$XDG_CACHE_HOME/conversa/anexos` ou `~/.cache/conversa/anexos`.
//! - **O nome é o identificador validado** (S45): o conteúdo de um identificador nunca muda, então
//!   o anexo baixa uma vez só. O nome do anexo (`nome`, do servidor) não entra no caminho.
//! - **O download vai para um temporário** na mesma pasta, `<identificador>.<n>.parcial` (o
//!   renomear fica no mesmo disco), e só vira `<identificador>` depois de o SHA-256 conferir
//!   (`crate::downloads`). Os parciais que sobraram de um app fechado no meio somem ao abrir, e
//!   nenhum nome que não seja um identificador é lido como anexo.
//! - **A cota** ([`COTA_PADRAO`], 2 GiB): ao abrir e depois de cada anexo novo, os usados há mais
//!   tempo saem até o total caber. O último anexo guardado não sai pela cota, nem se for maior que
//!   ela (é o que a tela vai abrir): sai no próximo.
//! - **"Usado há mais tempo"** é a data de modificação do arquivo (o LRU fica no próprio disco, sem
//!   índice): o download a define, e cada vez que o anexo sai do cache ela passa a ser agora. O
//!   conteúdo nunca muda, então a data de modificação está livre para isso. A data de acesso do
//!   NTFS não serve (o Windows costuma não atualizá-la, e quando atualiza é com até 1 h de atraso),
//!   e um índice à parte poderia ficar diferente da pasta (o app fechado no meio, o arquivo apagado
//!   à mão) e pediria uma gravação a mais a cada uso.
//! - **Com o nome** ([`CacheDeAnexos::com_o_nome`], 4.18): quem abre pelo nome (o visualizador de
//!   PDF, o programa do sistema) recebe `<pasta>\abertos\<identificador>\<nome saneado>`, uma
//!   cópia do anexo, fora da cota, que sai junto com ele.
//! - **Limpar** ([`CacheDeAnexos::limpar`]: o "Limpar cache" e o fim da sessão, 4.6): apaga os
//!   anexos, os temporários e os abertos com o nome, e o download que estava no meio não entra
//!   depois (a geração do cache muda). O que não apagou (um arquivo aberto por outro programa)
//!   deixa uma marca, e a próxima abertura apaga o resto.
//! - **As imagens coladas** ([`CacheDeAnexos::guardar_colada`], 4.15): a captura de tela colada no
//!   campo vira `<pasta>\colados\print-<ms>.png` (o nome do web), que vai para a faixa de anexos
//!   como um arquivo do disco. Fora da cota (é o que a fila vai mandar: a mensagem sem rede espera
//!   o arquivo), sai no [`limpar`](CacheDeAnexos::limpar) e, esquecida, na abertura depois de
//!   [`VIDA_DO_COLADO`].
//! - **As gravações de voz e as fotos da câmera** ([`CacheDeAnexos::pasta_das_gravacoes`], 4.9, e
//!   [`CacheDeAnexos::pasta_da_camera`], 4.24): `<pasta>\gravacoes\gravacao-<instante>-<n>\` (os
//!   trechos, a prévia e o arquivo que vai) e `<pasta>\camera\foto-<ms>.jpg`, gravados pelo app (o
//!   microfone e a câmera usam o [`caminho_padrao_das_gravacoes`] e o [`caminho_padrao_da_camera`],
//!   dentro do cache padrão). Como as coladas: fora da cota, saem no
//!   [`limpar`](CacheDeAnexos::limpar) e, esquecidas, na abertura depois de [`VIDA_DO_COLADO`].

use std::fmt;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime};

use conversa_modelo::caminho_de_anexo::{IdentificadorDeAnexo, e_identificador_valido, nome_de_arquivo_seguro};
use conversa_modelo::sistema::ImagemColada;

/// O fim do nome dos temporários.
const FIM_DO_PARCIAL: &str = ".parcial";
/// A marca da limpeza que não terminou: a próxima abertura apaga o resto.
const MARCA_DA_LIMPEZA: &str = "limpeza-pendente";
/// A pasta dos anexos com o nome ([`CacheDeAnexos::com_o_nome`], 4.18).
const PASTA_DOS_ABERTOS: &str = "abertos";
/// A pasta das imagens coladas no campo ([`CacheDeAnexos::guardar_colada`], 4.15).
const PASTA_DOS_COLADOS: &str = "colados";
/// A pasta das gravações de voz ([`CacheDeAnexos::pasta_das_gravacoes`], 4.9).
const PASTA_DAS_GRAVACOES: &str = "gravacoes";
/// A pasta das fotos da câmera ([`CacheDeAnexos::pasta_da_camera`], 4.24).
const PASTA_DA_CAMERA: &str = "camera";
/// As pastas do que o app gravou para mandar, fora da cota: saem no [`CacheDeAnexos::limpar`] e,
/// esquecidas, depois de [`VIDA_DO_COLADO`].
const PASTAS_DO_QUE_VAI: [&str; 3] = [PASTA_DOS_COLADOS, PASTA_DAS_GRAVACOES, PASTA_DA_CAMERA];
/// Quanto a imagem colada (e a gravação e a foto da câmera) fica, se nada a tirar antes: a
/// mensagem na fila pode esperar a rede por dias, e uma semana depois ela já saiu ou foi esquecida.
pub const VIDA_DO_COLADO: Duration = Duration::from_secs(7 * 24 * 60 * 60);
/// A cota do cache do app: 2 GiB (dois anexos do tamanho máximo, ou milhares de fotos).
pub const COTA_PADRAO: u64 = 2 * 1024 * 1024 * 1024;

/// `%LOCALAPPDATA%\Conversa\cache\anexos` (fora do Windows, `$XDG_CACHE_HOME/conversa/anexos` ou
/// `~/.cache/conversa/anexos`).
pub fn caminho_padrao_do_cache() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var_os("LOCALAPPDATA")
            .filter(|p| !p.is_empty())
            .map(|p| PathBuf::from(p).join("Conversa").join("cache").join("anexos"))
    }
    #[cfg(not(windows))]
    {
        std::env::var_os("XDG_CACHE_HOME")
            .filter(|p| !p.is_empty())
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME")
                    .filter(|h| !h.is_empty())
                    .map(|h| PathBuf::from(h).join(".cache"))
            })
            .map(|p| p.join("conversa").join("anexos"))
    }
}

/// A pasta das gravações de voz no cache padrão (`%LOCALAPPDATA%\Conversa\cache\anexos\gravacoes`):
/// a mesma do [`CacheDeAnexos::pasta_das_gravacoes`] do cache do app, que o "Limpar cache" e o tempo
/// esvaziam.
pub fn caminho_padrao_das_gravacoes() -> Option<PathBuf> {
    caminho_padrao_do_cache().map(|cache| cache.join(PASTA_DAS_GRAVACOES))
}

/// A pasta das fotos da câmera no cache padrão (`%LOCALAPPDATA%\Conversa\cache\anexos\camera`): a
/// mesma do [`CacheDeAnexos::pasta_da_camera`] do cache do app.
pub fn caminho_padrao_da_camera() -> Option<PathBuf> {
    caminho_padrao_do_cache().map(|cache| cache.join(PASTA_DA_CAMERA))
}

/// A pasta do cache. `Send + Sync`: vai num `Arc` para quem baixa.
pub struct CacheDeAnexos {
    pasta: PathBuf,
    /// O total, em bytes, que os anexos podem ocupar.
    cota: u64,
    /// A geração do cache: o [`limpar`](Self::limpar) passa para a próxima, e o download que
    /// começou antes não entra. A trava também junta a conferência e o renomear de cada
    /// [`guardar`](Self::guardar) (dois downloads do mesmo anexo não trocam um arquivo pelo outro).
    geracao: Mutex<u64>,
    /// O número de cada temporário.
    parciais: AtomicU64,
}

impl fmt::Debug for CacheDeAnexos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CacheDeAnexos")
            .field("pasta", &self.pasta)
            .field("cota", &self.cota)
            .finish_non_exhaustive()
    }
}

/// O cache não abriu, ou não foi apagado por inteiro.
#[derive(Debug)]
pub enum ErroDoCache {
    /// Sem `%LOCALAPPDATA%` (nem `$HOME` fora do Windows): não há onde guardar.
    SemPasta,
    /// A pasta não pôde ser criada (ou lida).
    Pasta(io::Error),
    /// Algum arquivo não foi apagado (aberto por outro programa): a próxima abertura apaga.
    Limpar(io::Error),
}

impl fmt::Display for ErroDoCache {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SemPasta => f.write_str("sem pasta para o cache de anexos (LOCALAPPDATA)"),
            Self::Pasta(erro) => write!(f, "a pasta do cache de anexos não abriu: {erro}"),
            Self::Limpar(erro) => write!(
                f,
                "o cache de anexos não foi apagado por inteiro (o resto sai na próxima abertura): {erro}"
            ),
        }
    }
}

impl std::error::Error for ErroDoCache {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::SemPasta => None,
            Self::Pasta(erro) | Self::Limpar(erro) => Some(erro),
        }
    }
}

/// O temporário não entrou no cache.
#[derive(Debug)]
pub(crate) enum ErroAoGuardar {
    /// O renomear falhou.
    Disco(io::Error),
    /// O cache foi limpo depois de o download começar: o temporário foi apagado.
    Cancelado,
}

/// Um anexo no cache, para a cota.
struct NoCache {
    caminho: PathBuf,
    tamanho: u64,
    usado_em: SystemTime,
}

impl CacheDeAnexos {
    /// Abre (ou cria) o cache do app, em [`caminho_padrao_do_cache`], com a [`COTA_PADRAO`].
    pub fn abrir_padrao() -> Result<CacheDeAnexos, ErroDoCache> {
        let pasta = caminho_padrao_do_cache().ok_or(ErroDoCache::SemPasta)?;
        Self::abrir(pasta, COTA_PADRAO)
    }

    /// Abre (ou cria) o cache em `pasta`, com a `cota` em bytes: apaga os temporários que
    /// sobraram (e tudo, se a última limpeza não terminou) e tira o que passa da cota. Lê o disco:
    /// no começo do app, antes da janela, como o banco.
    pub fn abrir(pasta: impl Into<PathBuf>, cota: u64) -> Result<CacheDeAnexos, ErroDoCache> {
        let pasta = pasta.into();
        fs::create_dir_all(&pasta).map_err(ErroDoCache::Pasta)?;
        let cache = CacheDeAnexos {
            pasta,
            cota,
            geracao: Mutex::new(0),
            parciais: AtomicU64::new(0),
        };
        if cache.marca().exists() {
            tracing::info!("a última limpeza do cache de anexos não terminou: apaga o resto");
            if let Err(erro) = cache.apagar_tudo() {
                tracing::warn!(%erro, "o cache de anexos ainda não foi apagado por inteiro");
            }
        } else {
            cache.apagar_os_parciais();
            cache.apagar_o_que_vai_velho(SystemTime::now());
        }
        cache.aplicar_cota(None);
        Ok(cache)
    }

    /// A pasta do cache.
    pub fn pasta(&self) -> &Path {
        &self.pasta
    }

    /// A pasta das gravações de voz (4.9): cada gravação ganha a sua subpasta, com os trechos, a
    /// prévia e o arquivo que vai. Fora da cota (a mensagem sem rede espera o arquivo), sai no
    /// [`limpar`](Self::limpar) e, esquecida, na abertura depois de [`VIDA_DO_COLADO`].
    pub fn pasta_das_gravacoes(&self) -> PathBuf {
        self.pasta.join(PASTA_DAS_GRAVACOES)
    }

    /// A pasta das fotos da câmera (4.24): o quadro e a foto que vai. Como a das gravações.
    pub fn pasta_da_camera(&self) -> PathBuf {
        self.pasta.join(PASTA_DA_CAMERA)
    }

    /// O total, em bytes, que os anexos podem ocupar.
    pub fn cota(&self) -> u64 {
        self.cota
    }

    /// Quanto os anexos ocupam agora, em bytes (o "Limpar cache" das Configurações, FC-804). Lê o
    /// disco: fora da thread da tela.
    pub fn ocupado(&self) -> u64 {
        self.anexos().iter().map(|anexo| anexo.tamanho).sum()
    }

    /// O anexo já está no cache (sem mexer em nada).
    pub fn contem(&self, identificador: &IdentificadorDeAnexo) -> bool {
        self.caminho(identificador).is_file()
    }

    /// Apaga os anexos e os temporários ("Limpar cache" e o fim da sessão, 4.6), os abertos com o
    /// nome, as imagens coladas, as gravações de voz e as fotos da câmera. O download que estava no
    /// meio não entra depois. O que não apagou fica para a próxima abertura. Lê e apaga no disco:
    /// fora da thread da tela.
    pub fn limpar(&self) -> Result<(), ErroDoCache> {
        let mut geracao = self.travar();
        *geracao = geracao.wrapping_add(1);
        self.apagar_tudo().map_err(ErroDoCache::Limpar)
    }

    /// A geração de agora: quem baixa a guarda antes de começar e a entrega ao [`guardar`](Self::guardar).
    pub(crate) fn geracao(&self) -> u64 {
        *self.travar()
    }

    /// O arquivo do anexo, se já está no cache, marcado como usado agora (a cota tira os usados há
    /// mais tempo). Lê o disco: fora da thread da tela.
    pub(crate) fn procurar(&self, identificador: &IdentificadorDeAnexo) -> Option<PathBuf> {
        let caminho = self.caminho(identificador);
        if !caminho.is_file() {
            return None;
        }
        marcar_o_uso(&caminho);
        Some(caminho)
    }

    /// O `arquivo` do cache (`<pasta>\<identificador>`, o que o
    /// [`DownloadsRepositorio::baixar`](crate::DownloadsRepositorio::baixar) devolve) com o `nome`
    /// do anexo, para quem abre pelo nome: o visualizador de PDF, que escolhe o formato pela
    /// extensão, e o programa do sistema (4.18). Fica em `<pasta>\abertos\<identificador>\<nome>`,
    /// com o nome saneado ([`nome_de_arquivo_seguro`]): uma cópia, feita na primeira vez, e a mesma
    /// depois (o programa que já a abriu só vem para a frente). Cópia, não vínculo (*hard link*): o
    /// programa do sistema que gravasse por cima mudaria o conteúdo do anexo do cache, que é o do
    /// identificador. A cota não a conta, mas ela sai junto com o anexo (pela cota) e no
    /// [`limpar`](Self::limpar) (o fim da sessão, o "Limpar cache"). Recusa o arquivo de fora do
    /// cache. Lê e grava o disco: fora da thread da tela.
    pub fn com_o_nome(&self, arquivo: &Path, nome: &str) -> io::Result<PathBuf> {
        let identificador = arquivo
            .file_name()
            .filter(|_| arquivo.parent() == Some(self.pasta.as_path()))
            .and_then(|nome| IdentificadorDeAnexo::validar(&nome.to_string_lossy()).ok())
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "o arquivo não é um anexo do cache"))?;
        // Junto com o limpar: o aberto não entra depois de o cache ser apagado.
        let _trava = self.travar();
        if !arquivo.is_file() {
            return Err(io::Error::new(io::ErrorKind::NotFound, "o anexo saiu do cache"));
        }
        let pasta = self.pasta.join(PASTA_DOS_ABERTOS).join(identificador.como_texto());
        fs::create_dir_all(&pasta)?;
        let destino = pasta.join(nome_de_arquivo_seguro(nome));
        if !destino.is_file() {
            // Por um temporário: a cópia pela metade nunca tem o nome.
            let parcial = pasta.join(format!(
                "{}{FIM_DO_PARCIAL}",
                self.parciais.fetch_add(1, Ordering::Relaxed)
            ));
            let copiado = fs::copy(arquivo, &parcial).and_then(|_| fs::rename(&parcial, &destino));
            if let Err(erro) = copiado {
                apagar_se_existe(&parcial);
                return Err(erro);
            }
        }
        marcar_o_uso(arquivo);
        Ok(destino)
    }

    /// Grava a `imagem` colada no campo (a captura de tela, 4.15) em
    /// `<pasta>\colados\print-<agora_ms>.png`, o nome do web (`print-${Date.now()}.png`), para a
    /// faixa de anexos mandá-la como qualquer arquivo. Duas no mesmo milissegundo: `print-<ms>-2.png`.
    /// Por um temporário (a gravação pela metade nunca tem o nome) e junto com o
    /// [`limpar`](Self::limpar) (a colada não entra depois de o cache ser apagado). Grava o disco:
    /// fora da thread da tela.
    pub fn guardar_colada(&self, imagem: &ImagemColada, agora_ms: i64) -> io::Result<PathBuf> {
        let esperado = u64::from(imagem.largura) * u64::from(imagem.altura) * 4;
        if imagem.largura == 0 || imagem.altura == 0 || imagem.rgba.len() as u64 != esperado {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "a imagem colada não fecha"));
        }
        let _trava = self.travar();
        let pasta = self.pasta.join(PASTA_DOS_COLADOS);
        fs::create_dir_all(&pasta)?;
        let destino = (1..)
            .map(|n| match n {
                1 => pasta.join(format!("print-{agora_ms}.png")),
                n => pasta.join(format!("print-{agora_ms}-{n}.png")),
            })
            .find(|caminho| !caminho.exists())
            .ok_or_else(|| io::Error::other("sem nome livre para a imagem colada"))?;
        let parcial = pasta.join(format!(
            "{}{FIM_DO_PARCIAL}",
            self.parciais.fetch_add(1, Ordering::Relaxed)
        ));
        let gravado = File::create(&parcial)
            .and_then(|arquivo| {
                use image::ImageEncoder as _;
                image::codecs::png::PngEncoder::new(io::BufWriter::new(arquivo))
                    .write_image(
                        &imagem.rgba,
                        imagem.largura,
                        imagem.altura,
                        image::ExtendedColorType::Rgba8,
                    )
                    .map_err(io::Error::other)
            })
            .and_then(|()| fs::rename(&parcial, &destino));
        if let Err(erro) = gravado {
            apagar_se_existe(&parcial);
            return Err(erro);
        }
        Ok(destino)
    }

    /// Tira o que o app gravou para mandar e ficou mais velho que [`VIDA_DO_COLADO`]: as imagens
    /// coladas (e os temporários delas), as gravações de voz (cada uma, a pasta inteira) e as fotos
    /// da câmera.
    fn apagar_o_que_vai_velho(&self, agora: SystemTime) {
        let limite = agora.checked_sub(VIDA_DO_COLADO).unwrap_or(SystemTime::UNIX_EPOCH);
        for pasta in PASTAS_DO_QUE_VAI {
            let Ok(entradas) = fs::read_dir(self.pasta.join(pasta)) else {
                continue;
            };
            for entrada in entradas.flatten() {
                let caminho = entrada.path();
                let parcial = entrada.file_name().to_string_lossy().ends_with(FIM_DO_PARCIAL);
                let velho = ultima_mudanca(&caminho).is_some_and(|quando| quando < limite);
                if !parcial && !velho {
                    continue;
                }
                if entrada.file_type().is_ok_and(|tipo| tipo.is_dir()) {
                    if let Err(erro) = fs::remove_dir_all(&caminho)
                        && erro.kind() != io::ErrorKind::NotFound
                    {
                        tracing::warn!(%erro, "uma gravação esquecida não saiu do cache de anexos");
                    }
                } else {
                    apagar_se_existe(&caminho);
                }
            }
        }
    }

    /// Tira os abertos com o nome do `anexo` que saiu do cache.
    fn apagar_os_abertos_de(&self, anexo: &Path) {
        let Some(nome) = anexo.file_name() else {
            return;
        };
        if let Err(erro) = fs::remove_dir_all(self.pasta.join(PASTA_DOS_ABERTOS).join(nome))
            && erro.kind() != io::ErrorKind::NotFound
        {
            tracing::debug!(%erro, "o aberto com o nome não saiu com o anexo");
        }
    }

    /// Um temporário novo para baixar o anexo (o arquivo ainda não existe).
    pub(crate) fn novo_parcial(&self, identificador: &IdentificadorDeAnexo) -> PathBuf {
        let n = self.parciais.fetch_add(1, Ordering::Relaxed);
        self.pasta
            .join(format!("{}.{n}{FIM_DO_PARCIAL}", identificador.como_texto()))
    }

    /// Põe no cache o `parcial` já conferido, com o nome do identificador, e tira o que passa da
    /// cota. Se outro download do mesmo anexo chegou antes, fica o que já está (o conteúdo é o
    /// mesmo, e ele pode estar aberto) e o `parcial` é apagado; se o cache foi limpo depois da
    /// `geracao` em que o download começou, o `parcial` é apagado e nada entra.
    pub(crate) fn guardar(
        &self,
        parcial: &Path,
        identificador: &IdentificadorDeAnexo,
        geracao: u64,
    ) -> Result<PathBuf, ErroAoGuardar> {
        let atual = self.travar();
        if *atual != geracao {
            apagar_se_existe(parcial);
            return Err(ErroAoGuardar::Cancelado);
        }
        let destino = self.caminho(identificador);
        if destino.is_file() {
            apagar_se_existe(parcial);
            marcar_o_uso(&destino);
            return Ok(destino);
        }
        fs::rename(parcial, &destino).map_err(ErroAoGuardar::Disco)?;
        self.aplicar_cota(Some(&destino));
        drop(atual);
        Ok(destino)
    }

    fn caminho(&self, identificador: &IdentificadorDeAnexo) -> PathBuf {
        self.pasta.join(identificador.como_texto())
    }

    fn marca(&self) -> PathBuf {
        self.pasta.join(MARCA_DA_LIMPEZA)
    }

    fn travar(&self) -> MutexGuard<'_, u64> {
        self.geracao.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Os anexos da pasta (só os nomes que são identificadores), com o tamanho e a data de uso.
    fn anexos(&self) -> Vec<NoCache> {
        let Ok(entradas) = fs::read_dir(&self.pasta) else {
            return Vec::new();
        };
        entradas
            .flatten()
            .filter(|entrada| e_identificador_valido(&entrada.file_name().to_string_lossy()))
            .filter_map(|entrada| {
                let caminho = entrada.path();
                // Pelo arquivo, não pela listagem da pasta: no NTFS, a data da listagem pode estar
                // atrasada.
                let dados = fs::metadata(&caminho).ok().filter(fs::Metadata::is_file)?;
                Some(NoCache {
                    tamanho: dados.len(),
                    usado_em: dados.modified().unwrap_or(SystemTime::UNIX_EPOCH),
                    caminho,
                })
            })
            .collect()
    }

    /// Tira os anexos usados há mais tempo até o total caber na cota; o `protegido` (o que acabou
    /// de entrar) fica.
    fn aplicar_cota(&self, protegido: Option<&Path>) {
        let mut anexos = self.anexos();
        let mut total: u64 = anexos.iter().map(|anexo| anexo.tamanho).sum();
        if total <= self.cota {
            return;
        }
        anexos.sort_by(|a, b| a.usado_em.cmp(&b.usado_em).then_with(|| a.caminho.cmp(&b.caminho)));
        let mut sairam = 0_u32;
        for anexo in anexos {
            if total <= self.cota {
                break;
            }
            if protegido == Some(anexo.caminho.as_path()) {
                continue;
            }
            match fs::remove_file(&anexo.caminho) {
                Ok(()) => {
                    total = total.saturating_sub(anexo.tamanho);
                    sairam += 1;
                    self.apagar_os_abertos_de(&anexo.caminho);
                }
                Err(erro) if erro.kind() == io::ErrorKind::NotFound => {
                    total = total.saturating_sub(anexo.tamanho);
                }
                Err(erro) => tracing::warn!(%erro, "um anexo não saiu do cache pela cota"),
            }
        }
        tracing::info!(
            sairam,
            total,
            cota = self.cota,
            "a cota do cache de anexos tirou os usados há mais tempo"
        );
    }

    /// Apaga os anexos, os temporários, os abertos com o nome, as imagens coladas, as gravações e
    /// as fotos da câmera. Se algum ficou, deixa a marca (a próxima abertura tenta de novo) e
    /// devolve o erro; se não, tira a marca.
    fn apagar_tudo(&self) -> io::Result<()> {
        let mut falha = None;
        for pasta in std::iter::once(PASTA_DOS_ABERTOS).chain(PASTAS_DO_QUE_VAI) {
            if let Err(erro) = fs::remove_dir_all(self.pasta.join(pasta))
                && erro.kind() != io::ErrorKind::NotFound
            {
                falha = Some(erro);
            }
        }
        match fs::read_dir(&self.pasta) {
            Ok(entradas) => {
                for entrada in entradas.flatten() {
                    let nome = entrada.file_name();
                    let nome = nome.to_string_lossy();
                    if !e_identificador_valido(&nome) && !nome.ends_with(FIM_DO_PARCIAL) {
                        continue;
                    }
                    if let Err(erro) = fs::remove_file(entrada.path())
                        && erro.kind() != io::ErrorKind::NotFound
                    {
                        falha = Some(erro);
                    }
                }
            }
            // A pasta sumiu: não há o que apagar (o próximo download a cria de novo).
            Err(erro) if erro.kind() == io::ErrorKind::NotFound => {}
            Err(erro) => falha = Some(erro),
        }
        match falha {
            None => {
                apagar_se_existe(&self.marca());
                Ok(())
            }
            Some(erro) => {
                if let Err(erro) = fs::write(self.marca(), b"") {
                    tracing::warn!(%erro, "a marca da limpeza do cache de anexos não foi gravada");
                }
                Err(erro)
            }
        }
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

/// A última mudança no `caminho`: a data dele e, numa pasta (a de uma gravação), a do arquivo mais
/// novo dentro dela, porque a prévia regravada por cima não muda a data da pasta. Pelo arquivo, não
/// pela listagem (no NTFS, a data da listagem pode estar atrasada).
fn ultima_mudanca(caminho: &Path) -> Option<SystemTime> {
    let dados = fs::metadata(caminho).ok()?;
    let propria = dados.modified().ok()?;
    if !dados.is_dir() {
        return Some(propria);
    }
    let Ok(entradas) = fs::read_dir(caminho) else {
        return Some(propria);
    };
    Some(
        entradas
            .flatten()
            .filter_map(|entrada| fs::metadata(entrada.path()).and_then(|dados| dados.modified()).ok())
            .fold(propria, SystemTime::max),
    )
}

/// Apaga o arquivo; o que já não existe não é erro.
pub(crate) fn apagar_se_existe(caminho: &Path) {
    if let Err(erro) = fs::remove_file(caminho)
        && erro.kind() != io::ErrorKind::NotFound
    {
        tracing::warn!(%erro, "um arquivo do cache de anexos não foi apagado");
    }
}

/// A data de modificação passa a ser agora: o anexo foi usado. A falha só atrasa a saída dele pela
/// cota.
fn marcar_o_uso(caminho: &Path) {
    if let Err(erro) = abrir_para_marcar(caminho).and_then(|arquivo| arquivo.set_modified(SystemTime::now())) {
        tracing::debug!(%erro, "a data de uso de um anexo do cache não mudou");
    }
}

/// Só com a permissão de mudar os atributos: o arquivo aberto por outro programa (o visualizador,
/// o player) não impede, e o conteúdo nunca é aberto para escrita.
#[cfg(windows)]
fn abrir_para_marcar(caminho: &Path) -> io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    const FILE_WRITE_ATTRIBUTES: u32 = 0x0100;
    File::options().access_mode(FILE_WRITE_ATTRIBUTES).open(caminho)
}

#[cfg(not(windows))]
fn abrir_para_marcar(caminho: &Path) -> io::Result<File> {
    File::open(caminho)
}

#[cfg(test)]
mod testes {
    use std::time::Duration;

    use super::*;

    const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    const C: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
    const D: &str = "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd";

    fn id(texto: &str) -> IdentificadorDeAnexo {
        IdentificadorDeAnexo::validar(texto).expect("identificador")
    }

    /// Um arquivo de `tamanho` bytes em `pasta`, usado há `horas`.
    fn anexo(pasta: &Path, nome: &str, tamanho: usize, horas: u64) {
        let caminho = pasta.join(nome);
        fs::write(&caminho, vec![b'x'; tamanho]).expect("grava");
        let quando = SystemTime::now() - Duration::from_secs(horas * 3600);
        File::options()
            .write(true)
            .open(&caminho)
            .and_then(|arquivo| arquivo.set_modified(quando))
            .expect("data");
    }

    /// Um temporário pronto para o `guardar`.
    fn parcial(cache: &CacheDeAnexos, nome: &str, tamanho: usize) -> PathBuf {
        let parcial = cache.novo_parcial(&id(nome));
        fs::write(&parcial, vec![b'x'; tamanho]).expect("grava");
        parcial
    }

    fn nomes(pasta: &Path) -> Vec<String> {
        let mut nomes: Vec<String> = fs::read_dir(pasta)
            .expect("pasta")
            .map(|e| e.expect("entrada").file_name().to_string_lossy().into_owned())
            .collect();
        nomes.sort();
        nomes
    }

    #[test]
    fn os_parciais_que_sobraram_somem_ao_abrir() {
        let pasta = tempfile::tempdir().expect("pasta");
        fs::write(pasta.path().join(format!("{A}.3.parcial")), b"pela metade").expect("sobra");
        fs::write(pasta.path().join(A), b"inteiro").expect("anexo");
        let cache = CacheDeAnexos::abrir(pasta.path(), COTA_PADRAO).expect("cache");
        assert!(!pasta.path().join(format!("{A}.3.parcial")).exists());
        assert!(cache.contem(&id(A)));
    }

    #[test]
    fn guardar_renomeia_e_o_segundo_fica_com_o_primeiro() {
        let pasta = tempfile::tempdir().expect("pasta");
        let cache = CacheDeAnexos::abrir(pasta.path(), COTA_PADRAO).expect("cache");
        let geracao = cache.geracao();
        let primeiro = cache.novo_parcial(&id(A));
        let segundo = cache.novo_parcial(&id(A));
        assert_ne!(primeiro, segundo, "cada download com o seu temporário");
        fs::write(&primeiro, b"um").expect("grava");
        fs::write(&segundo, b"dois").expect("grava");

        let destino = cache.guardar(&primeiro, &id(A), geracao).expect("guardado");
        assert_eq!(destino, pasta.path().join(A));
        assert_eq!(cache.guardar(&segundo, &id(A), geracao).expect("guardado"), destino);
        assert_eq!(fs::read(&destino).expect("lê"), b"um");
        assert!(!primeiro.exists() && !segundo.exists());
        assert_eq!(cache.procurar(&id(A)), Some(destino));
    }

    #[test]
    fn a_cota_tira_os_usados_ha_mais_tempo_e_fica_com_o_que_acabou_de_entrar() {
        let pasta = tempfile::tempdir().expect("pasta");
        anexo(pasta.path(), A, 100, 3);
        anexo(pasta.path(), B, 100, 2);
        // O que não é anexo não conta nem sai.
        fs::write(pasta.path().join("leia-me.txt"), vec![b'x'; 1000]).expect("grava");
        let cache = CacheDeAnexos::abrir(pasta.path(), 250).expect("cache");
        assert_eq!(cache.ocupado(), 200);

        // O A (o mais antigo) é aberto de novo: passa a ser o mais novo, e o B sai no lugar dele.
        assert!(cache.procurar(&id(A)).is_some());
        let geracao = cache.geracao();
        cache
            .guardar(&parcial(&cache, C, 100), &id(C), geracao)
            .expect("guardado");
        assert_eq!(nomes(pasta.path()), [A, C, "leia-me.txt"]);
        assert_eq!(cache.ocupado(), 200);

        // Maior que a cota inteira: os outros saem, e ele fica (é o que a tela vai abrir).
        cache
            .guardar(&parcial(&cache, D, 400), &id(D), geracao)
            .expect("guardado");
        assert_eq!(nomes(pasta.path()), [D, "leia-me.txt"]);
    }

    #[test]
    fn abrir_tira_o_que_passa_da_cota() {
        let pasta = tempfile::tempdir().expect("pasta");
        anexo(pasta.path(), A, 100, 1);
        anexo(pasta.path(), B, 100, 2);
        let cache = CacheDeAnexos::abrir(pasta.path(), 150).expect("cache");
        assert_eq!(nomes(pasta.path()), [A]);
        assert_eq!(cache.ocupado(), 100);
    }

    #[test]
    fn limpar_apaga_os_anexos_e_os_temporarios_e_o_download_do_meio_nao_entra() {
        let pasta = tempfile::tempdir().expect("pasta");
        let cache = CacheDeAnexos::abrir(pasta.path(), COTA_PADRAO).expect("cache");
        anexo(pasta.path(), A, 10, 0);
        fs::write(pasta.path().join("leia-me.txt"), b"de fora").expect("grava");
        let geracao = cache.geracao();
        let no_meio = parcial(&cache, B, 10);

        cache.limpar().expect("limpo");
        assert_eq!(nomes(pasta.path()), ["leia-me.txt"]);
        assert!(!cache.contem(&id(A)));

        // O download que começou antes de limpar termina depois: não entra.
        let depois = parcial(&cache, B, 10);
        assert!(matches!(
            cache.guardar(&depois, &id(B), geracao),
            Err(ErroAoGuardar::Cancelado)
        ));
        assert!(!no_meio.exists() && !depois.exists());
        assert!(!cache.contem(&id(B)));

        // O que começou depois entra.
        let geracao = cache.geracao();
        cache
            .guardar(&parcial(&cache, B, 10), &id(B), geracao)
            .expect("guardado");
        assert!(cache.contem(&id(B)));
    }

    #[test]
    fn com_o_nome_e_o_anexo_com_o_nome_saneado_fora_da_cota_e_sai_no_limpar() {
        let pasta = tempfile::tempdir().expect("pasta");
        let cache = CacheDeAnexos::abrir(pasta.path(), COTA_PADRAO).expect("cache");
        anexo(pasta.path(), A, 10, 3);
        let arquivo = pasta.path().join(A);

        // O nome do servidor saneado (sem subir pasta, sem o `:`), com o conteúdo do anexo.
        let aberto = cache.com_o_nome(&arquivo, "..\\notas: março.pdf").expect("com o nome");
        assert_eq!(
            aberto,
            pasta.path().join(PASTA_DOS_ABERTOS).join(A).join("notas_ março.pdf")
        );
        assert_eq!(fs::read(&aberto).expect("lê"), fs::read(&arquivo).expect("lê"));
        assert_eq!(
            cache.com_o_nome(&arquivo, "..\\notas: março.pdf").expect("de novo"),
            aberto,
            "o mesmo, de novo"
        );
        assert_eq!(cache.ocupado(), 10, "a cota não conta o aberto");
        let usado = fs::metadata(&arquivo).and_then(|m| m.modified()).expect("data");
        assert!(
            usado > SystemTime::now() - Duration::from_secs(60),
            "o anexo aberto foi usado agora"
        );
        // Uma cópia: o programa que grava por cima do aberto não muda o anexo do cache.
        fs::write(&aberto, b"anotado").expect("grava por cima");
        assert_eq!(fs::read(&arquivo).expect("lê"), vec![b'x'; 10]);

        // Só o arquivo do próprio cache, com o nome de identificador.
        let fora = tempfile::tempdir().expect("outra pasta");
        anexo(fora.path(), A, 10, 0);
        let recusado = |caminho: &Path| {
            cache
                .com_o_nome(caminho, "x.pdf")
                .is_err_and(|erro| erro.kind() == io::ErrorKind::InvalidInput)
        };
        assert!(recusado(&fora.path().join(A)), "de fora do cache");
        fs::write(pasta.path().join("leia-me.txt"), b"de fora").expect("grava");
        assert!(recusado(&pasta.path().join("leia-me.txt")), "não é anexo");
        assert!(
            cache
                .com_o_nome(&pasta.path().join(B), "x.pdf")
                .is_err_and(|erro| erro.kind() == io::ErrorKind::NotFound),
            "não está no cache"
        );

        // O limpar leva os abertos junto.
        cache.limpar().expect("limpo");
        assert!(!aberto.exists());
        assert_eq!(nomes(pasta.path()), ["leia-me.txt"]);
    }

    #[test]
    fn o_anexo_que_sai_pela_cota_leva_o_aberto_com_o_nome() {
        let pasta = tempfile::tempdir().expect("pasta");
        anexo(pasta.path(), A, 100, 2);
        let cache = CacheDeAnexos::abrir(pasta.path(), 150).expect("cache");
        let aberto = cache.com_o_nome(&pasta.path().join(A), "a.pdf").expect("com o nome");
        anexo(pasta.path(), A, 100, 2);

        let geracao = cache.geracao();
        cache
            .guardar(&parcial(&cache, B, 100), &id(B), geracao)
            .expect("guardado");
        assert_eq!(nomes(pasta.path()), [PASTA_DOS_ABERTOS, B]);
        assert!(!aberto.exists(), "o aberto saiu com o anexo");
    }

    #[test]
    fn a_limpeza_marcada_termina_na_proxima_abertura() {
        let pasta = tempfile::tempdir().expect("pasta");
        anexo(pasta.path(), A, 10, 0);
        fs::write(pasta.path().join(MARCA_DA_LIMPEZA), b"").expect("marca");
        let cache = CacheDeAnexos::abrir(pasta.path(), COTA_PADRAO).expect("cache");
        assert!(!cache.contem(&id(A)));
        assert!(nomes(pasta.path()).is_empty(), "nem a marca fica");
    }

    /// O arquivo aberto sem o compartilhamento de apagar (outro programa) não sai: a limpeza
    /// deixa a marca, e a próxima abertura apaga.
    #[cfg(windows)]
    #[test]
    fn o_arquivo_preso_por_outro_programa_sai_na_proxima_abertura() {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_SHARE_READ: u32 = 0x1;

        let pasta = tempfile::tempdir().expect("pasta");
        let cache = CacheDeAnexos::abrir(pasta.path(), COTA_PADRAO).expect("cache");
        anexo(pasta.path(), A, 10, 0);
        anexo(pasta.path(), B, 10, 0);
        let preso = File::options()
            .read(true)
            .share_mode(FILE_SHARE_READ)
            .open(pasta.path().join(A))
            .expect("aberto");

        assert!(matches!(cache.limpar(), Err(ErroDoCache::Limpar(_))));
        assert_eq!(
            nomes(pasta.path()),
            [A, MARCA_DA_LIMPEZA],
            "o B saiu, o A ficou com a marca"
        );
        drop(preso);
        drop(cache);

        let cache = CacheDeAnexos::abrir(pasta.path(), COTA_PADRAO).expect("cache");
        assert!(nomes(pasta.path()).is_empty());
        assert_eq!(cache.ocupado(), 0);
    }

    /// Uma imagem de 2 × 1: um pixel vermelho opaco e um azul pela metade.
    fn colada() -> ImagemColada {
        ImagemColada {
            largura: 2,
            altura: 1,
            rgba: vec![255, 0, 0, 255, 0, 0, 255, 128],
        }
    }

    #[test]
    fn a_imagem_colada_vira_um_png_com_o_nome_do_web_fora_da_cota_e_sai_no_limpar() {
        let pasta = tempfile::tempdir().expect("pasta");
        let cache = CacheDeAnexos::abrir(pasta.path(), COTA_PADRAO).expect("cache");

        let png = cache.guardar_colada(&colada(), 1_731_000_000_123).expect("gravada");
        assert_eq!(
            png,
            pasta.path().join(PASTA_DOS_COLADOS).join("print-1731000000123.png")
        );
        let lida = image::open(&png).expect("um PNG").into_rgba8();
        assert_eq!(lida.dimensions(), (2, 1));
        assert_eq!(lida.into_raw(), colada().rgba, "os pixels e o alfa como vieram");
        // A segunda no mesmo milissegundo não grava por cima.
        let outra = cache.guardar_colada(&colada(), 1_731_000_000_123).expect("gravada");
        assert_eq!(
            outra,
            pasta.path().join(PASTA_DOS_COLADOS).join("print-1731000000123-2.png")
        );
        assert_eq!(
            nomes(&pasta.path().join(PASTA_DOS_COLADOS)),
            ["print-1731000000123-2.png", "print-1731000000123.png"],
            "sem temporário"
        );
        assert_eq!(cache.ocupado(), 0, "a cota não conta a colada");

        // Os pixels que não fecham com o tamanho não viram arquivo.
        let torta = ImagemColada { largura: 3, ..colada() };
        assert!(
            cache
                .guardar_colada(&torta, 1)
                .is_err_and(|erro| erro.kind() == io::ErrorKind::InvalidInput)
        );
        let vazia = ImagemColada {
            largura: 0,
            altura: 0,
            rgba: Vec::new(),
        };
        assert!(cache.guardar_colada(&vazia, 1).is_err());

        cache.limpar().expect("limpo");
        assert!(nomes(pasta.path()).is_empty(), "o limpar leva as coladas");
    }

    #[test]
    fn a_colada_esquecida_sai_na_abertura_e_a_da_semana_fica() {
        let pasta = tempfile::tempdir().expect("pasta");
        let colados = pasta.path().join(PASTA_DOS_COLADOS);
        fs::create_dir_all(&colados).expect("pasta");
        let semana = VIDA_DO_COLADO.as_secs() / 3600;
        anexo(&colados, "print-1.png", 10, semana + 1);
        anexo(&colados, "print-2.png", 10, semana - 1);
        fs::write(colados.join("7.parcial"), b"pela metade").expect("sobra");

        let _cache = CacheDeAnexos::abrir(pasta.path(), COTA_PADRAO).expect("cache");
        assert_eq!(nomes(&colados), ["print-2.png"]);
    }

    /// A data da `pasta` passa a ser de `horas` atrás (depois de criar o que vai dentro: criar
    /// muda a data da pasta).
    fn pasta_de_horas_atras(pasta: &Path, horas: u64) {
        let quando = SystemTime::now() - Duration::from_secs(horas * 3600);
        #[cfg(windows)]
        let aberta = {
            use std::os::windows::fs::OpenOptionsExt;
            const FILE_WRITE_ATTRIBUTES: u32 = 0x0100;
            const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
            File::options()
                .access_mode(FILE_WRITE_ATTRIBUTES)
                .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
                .open(pasta)
        };
        #[cfg(not(windows))]
        let aberta = File::open(pasta);
        aberta
            .and_then(|pasta| pasta.set_modified(quando))
            .expect("data da pasta");
    }

    #[test]
    fn as_gravacoes_e_as_fotos_da_camera_ficam_no_cache_fora_da_cota_e_saem_no_limpar() {
        let pasta = tempfile::tempdir().expect("pasta");
        let cache = CacheDeAnexos::abrir(pasta.path(), COTA_PADRAO).expect("cache");
        assert_eq!(cache.pasta_das_gravacoes(), pasta.path().join("gravacoes"));
        assert_eq!(cache.pasta_da_camera(), pasta.path().join("camera"));
        // O que o microfone e a câmera usam sem pasta escolhida é a do cache padrão do app.
        assert_eq!(
            caminho_padrao_das_gravacoes(),
            caminho_padrao_do_cache().map(|cache| cache.join("gravacoes"))
        );
        assert_eq!(
            caminho_padrao_da_camera(),
            caminho_padrao_do_cache().map(|cache| cache.join("camera"))
        );

        let gravacao = cache.pasta_das_gravacoes().join("gravacao-1-0");
        fs::create_dir_all(&gravacao).expect("pasta da gravação");
        anexo(&gravacao, "trecho-0.webm", 100, 0);
        anexo(&gravacao, "ouvir.webm", 100, 0);
        fs::create_dir_all(cache.pasta_da_camera()).expect("pasta da câmera");
        anexo(&cache.pasta_da_camera(), "quadro-1.png", 100, 0);
        anexo(&cache.pasta_da_camera(), "foto-1.jpg", 100, 0);
        anexo(pasta.path(), A, 10, 0);
        assert_eq!(cache.ocupado(), 10, "a cota não conta a gravação nem a foto");

        cache.limpar().expect("limpo");
        assert!(nomes(pasta.path()).is_empty(), "o limpar leva as gravações e as fotos");
    }

    #[test]
    fn a_gravacao_e_a_foto_esquecidas_saem_na_abertura_e_as_da_semana_ficam() {
        let pasta = tempfile::tempdir().expect("pasta");
        let gravacoes = pasta.path().join(PASTA_DAS_GRAVACOES);
        let camera = pasta.path().join(PASTA_DA_CAMERA);
        let semana = VIDA_DO_COLADO.as_secs() / 3600;
        // As idades em horas: a do trecho, a da prévia e a da pasta da gravação.
        let gravacao = |nome: &str, trecho: u64, previa: u64, da_pasta: u64| {
            let caminho = gravacoes.join(nome);
            fs::create_dir_all(&caminho).expect("pasta da gravação");
            anexo(&caminho, "trecho-0.webm", 10, trecho);
            anexo(&caminho, "ouvir.webm", 10, previa);
            pasta_de_horas_atras(&caminho, da_pasta);
        };
        gravacao("gravacao-velha", semana + 2, semana + 1, semana + 1);
        gravacao("gravacao-da-semana", semana - 2, semana - 1, semana - 1);
        // A prévia regravada ontem numa gravação mais velha: a gravação ainda é usada.
        gravacao("gravacao-ouvida-ontem", semana + 2, 24, semana + 2);
        fs::create_dir_all(&camera).expect("pasta da câmera");
        anexo(&camera, "quadro-1.png", 10, semana + 1);
        anexo(&camera, "foto-1.jpg", 10, semana + 1);
        anexo(&camera, "foto-2.jpg", 10, semana - 1);

        let _cache = CacheDeAnexos::abrir(pasta.path(), COTA_PADRAO).expect("cache");
        assert_eq!(nomes(&gravacoes), ["gravacao-da-semana", "gravacao-ouvida-ontem"]);
        assert_eq!(
            nomes(&gravacoes.join("gravacao-ouvida-ontem")),
            ["ouvir.webm", "trecho-0.webm"],
            "a gravação usada fica inteira"
        );
        assert_eq!(nomes(&camera), ["foto-2.jpg"]);
    }
}
