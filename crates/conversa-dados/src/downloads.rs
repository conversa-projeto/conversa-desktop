//! Os downloads dos anexos (TODO 4.5, FC-403, ANX-14; doc 01 §8.3, doc 07 §3.5; ≈ K `core/data`
//! `anexos/ArquivosLocais.kt`, o `baixar`, e o `url`/`esquecerUrl` do `AnexosRepositorio.kt`; W
//! `composables/useAttachments.ts`). O "Baixar" para a pasta Downloads (o resto do
//! `DownloadsRepositorio.kt`) entra aqui na 4.10.
//!
//! - **O identificador** passa por [`IdentificadorDeAnexo::validar`] antes de tudo (S45, S4): o
//!   que não casa com `^[0-9a-f]{64}$` é recusado sem pedido nenhum e sem tocar no disco.
//! - **A URL assinada:** `GET /anexo?identificador=` → `{url}`, um GET que vale 600 s. Fica na
//!   memória, pelo identificador (o conteúdo não muda; a URL vence), até 1 min antes de vencer,
//!   como no Kotlin e no web. Quem recebe uma URL de leitura por outro caminho (a resposta
//!   `existe` do `PUT /anexo`, a galeria) a entrega em [`DownloadsRepositorio::guardar_url`].
//! - **Sem `Authorization`:** o cliente HTTP só põe o token nos endereços embaixo do `/api/` do
//!   servidor configurado; a URL assinada (`/storage/…`) vai sem ele (o MinIO recusa duas
//!   autenticações, e o token não sai da API).
//! - **Baixar:** se não está no cache, baixa para um temporário, calcula o SHA-256 enquanto grava
//!   e só renomeia para `cache\<identificador>` se o resumo for o identificador. O que não confere
//!   (o arquivo corrompido, o de outro anexo, o que passa de 1 GiB) não entra no cache, e o
//!   temporário some também na falha da rede e no download largado no meio.
//! - **A URL vencida** (a recusada pelo armazenamento, [`url_assinada_recusada`]: o 400 do Garage,
//!   o 403 do MinIO) é esquecida, e o download pede outra **uma vez**; a recusa da nova é o erro,
//!   sem laço (≈ K `ArquivosLocais.baixar`).
//! - **Limpar** ([`DownloadsRepositorio::limpar`]: o "Limpar cache" e o fim da sessão, 4.6):
//!   esquece as URLs e apaga o cache; o download e o pedido de URL que estavam no meio não guardam
//!   nada depois.

use std::collections::HashMap;
use std::fmt::{self, Write as _};
use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use conversa_modelo::caminho_de_anexo::{IdentificadorDeAnexo, TAMANHO_MAXIMO_DO_ANEXO};
use conversa_modelo::{Relogio, UrlAssinada};
use conversa_rede::api::url_assinada_recusada;
use conversa_rede::http::{FalhaHttp, Method, Requisicao, Url};
use conversa_rede::{ConversaApi, ErroApi, Rota};
use sha2::{Digest, Sha256};
use time::OffsetDateTime;
use tokio::sync::mpsc;

use crate::cache_de_anexos::{CacheDeAnexos, ErroAoGuardar, ErroDoCache, apagar_se_existe};

/// Quanto a URL assinada do download vale (doc 01 §8.3).
const VALIDADE_DA_URL: time::Duration = time::Duration::seconds(600);
/// A URL guardada é trocada por outra este tanto antes de vencer (o `MARGEM_URL_S` do Kotlin, o
/// `MARGEM_RENOVACAO_MS` do web).
const MARGEM_DA_URL: time::Duration = time::Duration::seconds(60);
/// Quantos pedaços do download esperam a gravação no disco.
const PEDACOS_NA_FILA: usize = 16;

/// Por que o anexo não baixou.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroDownload {
    /// O identificador não é um SHA-256 em hexadecimal minúsculo (S45): nada foi pedido nem
    /// gravado.
    IdentificadorInvalido,
    /// O `GET /anexo` não deu a URL (404 "Anexo não encontrado", 400 "Upload ainda não foi
    /// concluído", a rede, a sessão).
    Url(ErroApi),
    /// A URL assinada não baixou: a rede, o 404 do armazenamento, o 400 ou o 403 mesmo com a URL
    /// nova.
    Baixar(ErroApi),
    /// O que chegou não é o anexo (o SHA-256 não é o identificador, ou passa de 1 GiB): não entrou
    /// no cache.
    Corrompido,
    /// O disco: o temporário, a gravação, o renomear.
    Disco(String),
    /// O app está sem a pasta do cache (ela não abriu).
    SemCache,
    /// O cache foi limpo (o "Limpar cache", o fim da sessão) no meio do download: nada entrou.
    Cancelado,
}

impl ErroDownload {
    /// Para o registro, sem endereço nem identificador.
    pub fn para_registro(&self) -> String {
        match self {
            Self::IdentificadorInvalido => "IdentificadorInvalido".into(),
            Self::Url(erro) => format!("Url: {}", erro.para_registro()),
            Self::Baixar(erro) => format!("Baixar: {}", erro.para_registro()),
            Self::Corrompido => "Corrompido".into(),
            Self::Disco(motivo) => format!("Disco: {motivo}"),
            Self::SemCache => "SemCache".into(),
            Self::Cancelado => "Cancelado".into(),
        }
    }
}

impl fmt::Display for ErroDownload {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.para_registro())
    }
}

impl std::error::Error for ErroDownload {}

/// Uma URL de leitura e até quando ela serve.
struct UrlGuardada {
    url: UrlAssinada,
    serve_ate: OffsetDateTime,
}

/// Os downloads dos anexos: as URLs assinadas e o cache. Clonar é barato (o mesmo repositório).
#[derive(Clone)]
pub struct DownloadsRepositorio {
    interno: Arc<Interno>,
}

struct Interno {
    api: ConversaApi,
    /// `None`: a pasta do cache não abriu (ou o teste não é dele), e nada baixa.
    cache: Option<Arc<CacheDeAnexos>>,
    relogio: Arc<dyn Relogio>,
    urls: Mutex<HashMap<IdentificadorDeAnexo, UrlGuardada>>,
    /// Muda a cada [`limpar`](DownloadsRepositorio::limpar) (com a trava das `urls`): a URL pedida
    /// antes não é guardada depois.
    geracao_das_urls: AtomicU64,
}

impl fmt::Debug for DownloadsRepositorio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DownloadsRepositorio")
            .field("cache", &self.interno.cache)
            .finish_non_exhaustive()
    }
}

impl DownloadsRepositorio {
    pub fn new(api: ConversaApi, cache: Option<Arc<CacheDeAnexos>>, relogio: Arc<dyn Relogio>) -> Self {
        Self {
            interno: Arc::new(Interno {
                api,
                cache,
                relogio,
                urls: Mutex::new(HashMap::new()),
                geracao_das_urls: AtomicU64::new(0),
            }),
        }
    }

    /// O cache dos anexos, se a pasta abriu.
    pub fn cache(&self) -> Option<&Arc<CacheDeAnexos>> {
        self.interno.cache.as_ref()
    }

    /// A URL assinada do anexo: a guardada, enquanto serve (até 1 min antes dos 600 s), ou uma
    /// nova do `GET /anexo`.
    pub async fn url(&self, identificador: &str) -> Result<UrlAssinada, ErroDownload> {
        let identificador = validar(identificador)?;
        self.url_validada(&identificador).await
    }

    /// Guarda a URL de leitura que veio por outro caminho (a resposta `existe` do `PUT /anexo`, os
    /// itens do `GET /anexos`): vale os mesmos 600 s a partir de agora. O identificador inválido
    /// é ignorado.
    pub fn guardar_url(&self, identificador: &str, url: UrlAssinada) {
        self.guardar_url_pedida_em(identificador, url, self.geracao_das_urls());
    }

    /// O [`guardar_url`](Self::guardar_url) da URL que veio de um pedido feito na `geracao` (a
    /// [`geracao_das_urls`](Self::geracao_das_urls) de antes dele): a que chega depois do
    /// [`limpar`](Self::limpar) (o fim da sessão no meio do envio, 4.2) não fica para a próxima.
    pub(crate) fn guardar_url_pedida_em(&self, identificador: &str, url: UrlAssinada, geracao: u64) {
        match IdentificadorDeAnexo::validar(identificador) {
            Ok(identificador) => self.guardar_url_validada(identificador, url, geracao),
            Err(_) => tracing::warn!("URL de anexo com identificador inválido: não guardada (S45)"),
        }
    }

    /// Esquece a URL guardada (a imagem que não carregou com ela): a próxima vem do servidor.
    pub fn esquecer_url(&self, identificador: &str) {
        if let Ok(identificador) = IdentificadorDeAnexo::validar(identificador) {
            self.urls().remove(&identificador);
        }
    }

    /// O arquivo do anexo no cache, baixado agora se ainda não estava (ver o módulo). Lê e grava
    /// o disco fora das threads do `tokio`.
    pub async fn baixar(&self, identificador: &str) -> Result<PathBuf, ErroDownload> {
        let identificador = validar(identificador)?;
        let cache = self.interno.cache.clone().ok_or(ErroDownload::SemCache)?;
        let ja_esta = {
            let cache = Arc::clone(&cache);
            let identificador = identificador.clone();
            no_disco(move || {
                let geracao = cache.geracao();
                Ok((cache.procurar(&identificador), geracao))
            })
            .await
        };
        // A geração de quando o download começou: se o cache for limpo no meio, nada entra.
        let geracao = match ja_esta {
            Ok((Some(caminho), _)) => return Ok(caminho),
            Ok((None, geracao)) => geracao,
            Err(erro) => return Err(ErroDownload::Disco(erro.to_string())),
        };
        let mut renovou = false;
        loop {
            let url = self.url_validada(&identificador).await?;
            let parcial = Parcial(cache.novo_parcial(&identificador));
            match self.baixar_para(&url, &parcial.0, &identificador).await {
                Ok(()) => return self.guardar(cache, parcial, identificador, geracao).await,
                // A URL venceu (o 400 do Garage, o 403 do MinIO): outra, uma vez.
                Err(ErroDownload::Baixar(ErroApi::Servidor { status, .. }))
                    if !renovou && url_assinada_recusada(status) =>
                {
                    tracing::info!(
                        anexo = identificador.resumo(),
                        status,
                        "a URL do anexo venceu: pede outra"
                    );
                    self.urls().remove(&identificador);
                    renovou = true;
                }
                Err(erro) => {
                    tracing::info!(
                        anexo = identificador.resumo(),
                        "o anexo não baixou: {}",
                        erro.para_registro()
                    );
                    return Err(erro);
                }
            }
        }
    }

    /// "Limpar cache" (4.6; o botão das Configurações entra com o FC-804) e o fim da sessão: esquece
    /// as URLs e apaga os anexos baixados. O download que estava no meio volta
    /// [`ErroDownload::Cancelado`]. O que não apagou (aberto por outro programa) sai na próxima
    /// abertura do app.
    pub async fn limpar(&self) -> Result<(), ErroDoCache> {
        {
            let mut urls = self.urls();
            self.interno.geracao_das_urls.fetch_add(1, Ordering::Relaxed);
            urls.clear();
        }
        let Some(cache) = self.interno.cache.clone() else {
            return Ok(());
        };
        tokio::task::spawn_blocking(move || cache.limpar())
            .await
            .unwrap_or_else(|erro| Err(ErroDoCache::Limpar(io::Error::other(erro))))
    }

    async fn url_validada(&self, identificador: &IdentificadorDeAnexo) -> Result<UrlAssinada, ErroDownload> {
        let agora = self.interno.relogio.agora();
        if let Some(guardada) = self.urls().get(identificador)
            && agora < guardada.serve_ate
        {
            return Ok(guardada.url.clone());
        }
        let geracao = self.geracao_das_urls();
        let resposta = self
            .interno
            .api
            .url_do_anexo(identificador)
            .await
            .map_err(ErroDownload::Url)?;
        self.guardar_url_validada(identificador.clone(), resposta.url.clone(), geracao);
        Ok(resposta.url)
    }

    /// Guarda a URL, se nada foi limpo desde a `geracao` em que ela foi pedida.
    fn guardar_url_validada(&self, identificador: IdentificadorDeAnexo, url: UrlAssinada, geracao: u64) {
        let serve_ate = self.interno.relogio.agora() + VALIDADE_DA_URL - MARGEM_DA_URL;
        let mut urls = self.urls();
        if self.interno.geracao_das_urls.load(Ordering::Relaxed) == geracao {
            urls.insert(identificador, UrlGuardada { url, serve_ate });
        }
    }

    /// Muda a cada [`limpar`](Self::limpar): tomada antes de um pedido que traz URL, diz depois se
    /// ela ainda é desta sessão.
    pub(crate) fn geracao_das_urls(&self) -> u64 {
        self.interno.geracao_das_urls.load(Ordering::Relaxed)
    }

    /// Baixa a `url` para o `parcial`, conferindo o SHA-256 contra o identificador.
    async fn baixar_para(
        &self,
        url: &UrlAssinada,
        parcial: &Path,
        identificador: &IdentificadorDeAnexo,
    ) -> Result<(), ErroDownload> {
        let endereco = Url::parse(url.como_texto()).map_err(|_| {
            ErroDownload::Url(ErroApi::RespostaInvalida {
                motivo: "a URL do anexo não é um endereço".into(),
            })
        })?;
        let mut resposta = self
            .interno
            .api
            .http()
            .enviar(Requisicao::url(Method::GET, endereco))
            .await
            .map_err(erro_do_armazenamento)?;
        if resposta
            .tamanho()
            .is_some_and(|tamanho| tamanho > TAMANHO_MAXIMO_DO_ANEXO)
        {
            return Err(ErroDownload::Corrompido);
        }
        let (envio, recebimento) = mpsc::channel(PEDACOS_NA_FILA);
        let gravacao = {
            let parcial = parcial.to_path_buf();
            tokio::task::spawn_blocking(move || gravar_e_resumir(&parcial, recebimento))
        };
        let mut recebidos: u64 = 0;
        let leitura = loop {
            match resposta.parte().await {
                Ok(Some(pedaco)) => {
                    recebidos = recebidos.saturating_add(u64::try_from(pedaco.len()).unwrap_or(u64::MAX));
                    if recebidos > TAMANHO_MAXIMO_DO_ANEXO {
                        break Err(ErroDownload::Corrompido);
                    }
                    // A gravação parou: o erro dela vem do `await` logo abaixo.
                    if envio.send(pedaco).await.is_err() {
                        break Ok(());
                    }
                }
                Ok(None) => break Ok(()),
                Err(falha) => break Err(erro_do_armazenamento(falha)),
            }
        };
        drop(envio);
        let resumo = gravacao.await.map_err(|erro| ErroDownload::Disco(erro.to_string()))?;
        leitura?;
        let resumo = resumo.map_err(|erro| ErroDownload::Disco(erro.to_string()))?;
        if resumo != identificador.como_texto() {
            tracing::warn!(
                anexo = identificador.resumo(),
                bytes = recebidos,
                "o anexo baixado não confere com o identificador: fica fora do cache"
            );
            return Err(ErroDownload::Corrompido);
        }
        Ok(())
    }

    /// O temporário conferido entra no cache, se ele não foi limpo desde a `geracao`.
    async fn guardar(
        &self,
        cache: Arc<CacheDeAnexos>,
        parcial: Parcial,
        identificador: IdentificadorDeAnexo,
        geracao: u64,
    ) -> Result<PathBuf, ErroDownload> {
        let resumo = identificador.resumo().to_owned();
        let guardado = no_disco(move || {
            let guardado = cache.guardar(&parcial.0, &identificador, geracao);
            drop(parcial);
            Ok(guardado)
        })
        .await
        .map_err(|erro| ErroDownload::Disco(erro.to_string()))?;
        match guardado {
            Ok(caminho) => {
                tracing::info!(anexo = resumo, "anexo baixado para o cache");
                Ok(caminho)
            }
            Err(ErroAoGuardar::Disco(erro)) => {
                tracing::warn!(anexo = resumo, %erro, "o anexo baixado não entrou no cache");
                Err(ErroDownload::Disco(erro.to_string()))
            }
            Err(ErroAoGuardar::Cancelado) => {
                tracing::info!(
                    anexo = resumo,
                    "o cache foi limpo no meio do download: o anexo não entrou"
                );
                Err(ErroDownload::Cancelado)
            }
        }
    }

    fn urls(&self) -> MutexGuard<'_, HashMap<IdentificadorDeAnexo, UrlGuardada>> {
        self.interno.urls.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A falha do GET na URL assinada. A URL é de fora da API: vai sem o token, e o 401 dela não é a
/// sessão. O armazenamento responde em XML (o `<Error>`, que a classificação da API tomaria pela
/// página do nginx): o status fica como veio, para o 400 e o 403 da URL vencida; o 502 a 504 é o
/// armazenamento fora.
fn erro_do_armazenamento(falha: FalhaHttp) -> ErroDownload {
    let erro = match falha {
        FalhaHttp::Status(resposta) if matches!(resposta.status, 502..=504) => ErroApi::ServidorIndisponivel {
            status: Some(resposta.status),
        },
        FalhaHttp::Status(resposta) => ErroApi::Servidor {
            status: resposta.status,
            detalhe: format!("Erro {}", resposta.status),
        },
        falha => ErroApi::classificar(falha, Rota::Publica),
    };
    ErroDownload::Baixar(erro)
}

fn validar(identificador: &str) -> Result<IdentificadorDeAnexo, ErroDownload> {
    IdentificadorDeAnexo::validar(identificador).map_err(|_| {
        tracing::warn!("identificador de anexo recusado (S45): não vira caminho nem URL");
        ErroDownload::IdentificadorInvalido
    })
}

/// O temporário de um download: some quando largado (a falha, o download largado no meio). Depois
/// do renomear, o caminho não existe mais, e o apagar não faz nada.
struct Parcial(PathBuf);

impl Drop for Parcial {
    fn drop(&mut self) {
        apagar_se_existe(&self.0);
    }
}

/// Grava os pedaços em `parcial` (que ainda não existe) e devolve o SHA-256 deles em hexadecimal
/// minúsculo. Roda fora das threads do `tokio`.
fn gravar_e_resumir<B: AsRef<[u8]>>(parcial: &Path, mut pedacos: mpsc::Receiver<B>) -> io::Result<String> {
    if let Some(pasta) = parcial.parent() {
        fs::create_dir_all(pasta)?;
    }
    let mut arquivo = OpenOptions::new().write(true).create_new(true).open(parcial)?;
    let mut sha = Sha256::new();
    while let Some(pedaco) = pedacos.blocking_recv() {
        let pedaco = pedaco.as_ref();
        sha.update(pedaco);
        arquivo.write_all(pedaco)?;
    }
    // No disco antes do renomear: o cache não fica com um arquivo pela metade depois de uma queda
    // de energia.
    arquivo.sync_all()?;
    Ok(em_hexadecimal(&sha.finalize()))
}

fn em_hexadecimal(bytes: &[u8]) -> String {
    let mut texto = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(texto, "{byte:02x}");
    }
    texto
}

/// Roda `trabalho` (disco) fora das threads do `tokio`.
async fn no_disco<T: Send + 'static>(trabalho: impl FnOnce() -> io::Result<T> + Send + 'static) -> io::Result<T> {
    tokio::task::spawn_blocking(trabalho)
        .await
        .unwrap_or_else(|erro| Err(io::Error::other(erro)))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_resumo_e_o_sha256_em_hexadecimal_minusculo() {
        assert_eq!(
            em_hexadecimal(&Sha256::digest(b"test")),
            "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"
        );
    }
}
