//! Os anexos que a pessoa manda (Etapa 4; ≈ K `core/data` `anexos/`): o arquivo do computador
//! escolhido para uma mensagem ([`AnexoLocal`], com o tipo pelo conteúdo, TODO 4.4) e o envio dele
//! ao servidor ([`AnexosRepositorio`], TODO 4.2).
//!
//! O envio (doc 01 §8.2; doc 07 §3.5; K `AnexosRepositorio.kt`), sempre em *streaming* (o arquivo
//! de até 1 GiB nunca fica inteiro na memória):
//! 1. o SHA-256 do arquivo, aos pedaços, fora do runtime (`spawn_blocking`): é o identificador, e o
//!    mesmo arquivo de novo não sobe;
//! 2. `PUT /anexo`: o novo volta com a URL assinada de envio (300 s); o que já existe volta sem o
//!    `upload_status` e com a URL de leitura (600 s), e o `GET /anexo/existe` diz se está pronto
//!    (1). Pendente (0) ou que falhou (2): o confirmar (o objeto pode já estar lá) e, se não
//!    estiver, a URL de envio que ainda vale desta sessão; sem ela, o servidor não dá outra
//!    (pegadinha 38, S51): pendente espera, falhou desiste (o contrário do web, que reaproveita
//!    qualquer um: W3). O que termina pronto entrega a de leitura ao [`DownloadsRepositorio`]
//!    (4.5): a bolha recém-enviada não pede outra;
//! 3. o `PUT` dos bytes na URL, sem o `Authorization`, lendo de novo o arquivo e conferindo o
//!    SHA-256 antes do último pedaço: o arquivo que mudou no meio não chega inteiro ao MinIO. A URL
//!    recusada (venceu: o 400 do Garage, o 403 do MinIO) pede outra uma vez;
//! 4. `POST /anexo/confirmar?identificador=` (o web não chama: W3).
//!
//! O registro leva o tamanho, os tempos e o começo do identificador, nunca o nome nem o caminho do
//! arquivo (CLAUDE.md, "Segurança": o nome é conteúdo da mensagem).

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use conversa_modelo::UrlAssinada;
use conversa_modelo::caminho_de_anexo::TAMANHO_MAXIMO_DO_ANEXO;
use conversa_modelo::mensagem::TipoConteudo;
use conversa_modelo::tipo_de_anexo::{
    LIMITE_DA_EXTENSAO, TAMANHO_DA_CABECA, TipoDoArquivo, classificar_arquivo, mime_do_envio,
};
use conversa_rede::api::EnvioAoArmazenamento;
use conversa_rede::dto::{AnexoExisteDto, IncluirAnexoRequisicao};
use conversa_rede::{ConversaApi, ErroApi};
use sha2::{Digest, Sha256};
use tokio::sync::mpsc;

use crate::audio::{MedidorDeAudio, TAMANHO_MAXIMO_PARA_MEDIR};
use crate::downloads::DownloadsRepositorio;

/// O máximo da coluna `nome` do anexo no servidor (`varchar(255)`, doc 01 §8.1).
pub const LIMITE_DO_NOME: usize = 255;

/// Um arquivo do computador pronto para entrar numa mensagem (≈ K `AnexoLocal` do
/// `FontesArquivo.kt`): onde está, o nome que vai ao servidor, o tamanho e o que ele é.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnexoLocal {
    /// De onde o envio lê.
    pub caminho: PathBuf,
    /// O nome do `PUT /anexo` e da bolha: o do arquivo, pelo [`nome_seguro`].
    pub nome: String,
    pub tamanho: u64,
    /// Imagem (2), arquivo (3, o vídeo inclusive), áudio (4) ou gravação (5).
    pub tipo: TipoConteudo,
    /// A extensão do `PUT /anexo` (vazia: sem extensão), pelo conteúdo (`conversa-modelo`
    /// `tipo_de_anexo`).
    pub extensao: String,
    pub mime: &'static str,
}

impl AnexoLocal {
    /// Lê o tamanho e o começo do arquivo em `caminho` e diz o que ele é (TODO 4.4): a gravação do
    /// microfone (`gravacao`) é sempre 5; o resto, pela assinatura do conteúdo e, sem ela, pela
    /// extensão. Só os primeiros 64 KiB são lidos. É disco: fora da thread da tela.
    pub fn descrever(caminho: &Path, gravacao: bool) -> io::Result<AnexoLocal> {
        let dados = fs::metadata(caminho)?;
        if !dados.is_file() {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "não é um arquivo"));
        }
        let mut cabeca = Vec::with_capacity(TAMANHO_DA_CABECA.min(usize::try_from(dados.len()).unwrap_or(usize::MAX)));
        File::open(caminho)?
            .take(TAMANHO_DA_CABECA as u64)
            .read_to_end(&mut cabeca)?;
        let nome = nome_seguro(&caminho.file_name().map(|n| n.to_string_lossy()).unwrap_or_default());
        let TipoDoArquivo { tipo, extensao, mime } = classificar_arquivo(&nome, &cabeca, gravacao);
        Ok(AnexoLocal {
            caminho: caminho.to_path_buf(),
            nome,
            tamanho: dados.len(),
            tipo,
            extensao,
            mime,
        })
    }

    /// Quem recebe mostra como vídeo (o arquivo com a extensão de vídeo).
    pub fn eh_video(&self) -> bool {
        TipoDoArquivo {
            tipo: self.tipo,
            extensao: self.extensao.clone(),
            mime: self.mime,
        }
        .eh_video()
    }
}

/// Só o nome do arquivo (≈ K `nomeSeguro`): sem a pasta, sem caracteres de controle nem `:`, nunca
/// vazio, `.` ou `..` (vira "arquivo"), e com até [`LIMITE_DO_NOME`] caracteres, guardando a
/// extensão.
pub fn nome_seguro(nome: &str) -> String {
    let arquivo = nome.rsplit(['/', '\\']).next().unwrap_or(nome);
    let limpo: String = arquivo.chars().filter(|c| !c.is_control() && *c != ':').collect();
    let limpo = limpo.trim();
    if limpo.is_empty() || limpo.chars().all(|c| c == '.') {
        return "arquivo".to_owned();
    }
    if limpo.chars().count() <= LIMITE_DO_NOME {
        return limpo.to_owned();
    }
    let (radical, extensao) = match limpo.rsplit_once('.') {
        Some((radical, extensao)) if !radical.is_empty() && extensao.chars().count() <= LIMITE_DA_EXTENSAO => {
            (radical, Some(extensao))
        }
        _ => (limpo, None),
    };
    let cabe = LIMITE_DO_NOME - extensao.map_or(0, |e| e.chars().count() + 1);
    let mut curto: String = radical.chars().take(cabe).collect::<String>().trim_end().to_owned();
    if let Some(extensao) = extensao {
        curto.push('.');
        curto.push_str(extensao);
    }
    curto
}

/// O pedaço da leitura do arquivo (o SHA-256 e o envio). A memória do envio é uns poucos destes
/// (o canal até o cliente HTTP guarda [`PEDACOS_NO_CANAL`]), qualquer que seja o tamanho.
pub const PEDACO: usize = 64 * 1024;

/// Os pedaços lidos que esperam o cliente HTTP: o disco adianta um pouco, sem encher a memória.
const PEDACOS_NO_CANAL: usize = 4;

/// Quanto a URL de envio guardada vale para recomeçar o mesmo arquivo nesta sessão: os 300 s do
/// servidor, menos a margem da viagem e do relógio (o MinIO confere a validade quando o `PUT`
/// começa, não quando termina).
const VALIDADE_DA_URL: Duration = Duration::from_secs(270);

/// O que o áudio leva no `PUT /anexo` (tipos 4 e 5; doc 01 §8.2, `ef13c22`): os segundos e os
/// picos de 0 a 100 da onda. Quem envia mede ([`AnexosRepositorio::medir_o_audio`], 4.19).
#[derive(Debug, Clone, PartialEq)]
pub struct DadosDoAudio {
    pub duracao: Option<f64>,
    pub intensidade: Option<Vec<i32>>,
}

/// Quantos bytes do arquivo já foram ao armazenamento (a barra da bolha, W
/// `useUploadProgress.ts`). Chamado da thread que lê o arquivo.
pub type ProgressoDoEnvio = Arc<dyn Fn(u64) + Send + Sync>;

/// O anexo pronto no servidor: o `conteudo` da mensagem é o `identificador`; o `id` serve ao
/// avatar (`avatar_anexo_id`, doc 01 §8.2 passo 7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnexoEnviado {
    pub id: i64,
    /// O SHA-256 do conteúdo, em hexadecimal minúsculo (64 caracteres).
    pub identificador: String,
    pub tamanho: u64,
    /// O servidor já tinha o arquivo pronto: nada subiu.
    pub ja_existia: bool,
}

/// O anexo não foi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroAnexo {
    /// Mais de [`TAMANHO_MAXIMO_DO_ANEXO`] (o servidor daria 400 "Arquivo muito grande!").
    MuitoGrande,
    /// O arquivo não se lê, sumiu ou mudou no meio do envio (o motivo técnico, sem o caminho).
    Arquivo(String),
    /// O servidor tem o identificador pendente (outro envio dele, aqui ou em outro aparelho, ou um
    /// que caiu) e não dá outra URL de envio (S51): tentar depois. A tarefa do servidor o marca
    /// como falhou com 15 min.
    Pendente,
    /// O servidor tem o identificador como falhou e não aceita outro envio dele (pegadinha 38,
    /// S51): repetir não adianta.
    SemComoReenviar,
    /// O armazenamento recusou a URL de envio de novo, depois de pedir outra (o relógio do MinIO).
    UrlRecusada,
    /// A imagem do grupo não se lê (formato sem decodificador, arquivo que não é imagem; 2.23).
    ImagemIlegivel,
    /// A API ou o armazenamento falharam ([`ErroApi`], como em qualquer rota).
    Api(ErroApi),
}

impl ErroAnexo {
    /// Para o registro: o tipo do erro, sem o caminho do arquivo.
    pub fn para_registro(&self) -> String {
        match self {
            Self::MuitoGrande => "maior que 1 GiB".into(),
            Self::Arquivo(motivo) => format!("arquivo: {motivo}"),
            Self::Pendente => "pendente no servidor".into(),
            Self::SemComoReenviar => "falhou no servidor, sem como reenviar".into(),
            Self::UrlRecusada => "o armazenamento recusou a URL de envio".into(),
            Self::ImagemIlegivel => "a imagem não se lê".into(),
            Self::Api(erro) => erro.para_registro(),
        }
    }
}

/// Para onde o envio vai depois do `PUT /anexo`.
enum Destino {
    /// O servidor já tem o arquivo pronto.
    Pronto(i64),
    /// Os bytes vão para esta URL.
    Subir { id: i64, url: UrlAssinada },
}

/// A URL de envio que o servidor deu, guardada para recomeçar o mesmo arquivo (a rede que caiu no
/// meio): o servidor não dá outra (S51).
struct UrlDeEnvio {
    id: i64,
    url: UrlAssinada,
    recebida: Instant,
}

/// O envio de anexos (doc 07 §3.5). Clonar é barato (o mesmo repositório).
#[derive(Clone)]
pub struct AnexosRepositorio {
    interno: Arc<InternoDosAnexos>,
}

struct InternoDosAnexos {
    api: ConversaApi,
    /// Recebe a URL de leitura do que já estava pronto no servidor.
    downloads: DownloadsRepositorio,
    /// Quem mede a duração e a onda dos áudios que saem (4.19). `None`: eles vão sem as duas.
    medidor: Option<Arc<dyn MedidorDeAudio>>,
    /// Pelo identificador.
    urls_de_envio: Mutex<HashMap<String, UrlDeEnvio>>,
    /// Quantos envios estão no meio agora (fechar o app pergunta antes; 4.2).
    ativos: AtomicUsize,
}

/// De onde o envio lê: o arquivo do computador, ou os bytes já prontos (a imagem do grupo, 2.23;
/// ≈ K `ImagemEmMemoria`).
#[derive(Clone)]
enum Origem {
    Arquivo(PathBuf),
    Memoria(Arc<[u8]>),
}

impl Origem {
    fn abrir(&self) -> io::Result<Box<dyn Read + Send>> {
        Ok(match self {
            Self::Arquivo(caminho) => Box::new(File::open(caminho)?),
            Self::Memoria(dados) => Box::new(io::Cursor::new(Arc::clone(dados))),
        })
    }
}

/// O que vai ao servidor: de onde ler e o que dizer no `PUT /anexo`.
struct Descricao {
    origem: Origem,
    nome: String,
    tipo: TipoConteudo,
    extensao: String,
    mime: &'static str,
    tamanho: u64,
}

/// Conta o envio no meio enquanto vive.
struct EnvioAtivo<'a>(&'a AtomicUsize);

impl<'a> EnvioAtivo<'a> {
    fn comecar(ativos: &'a AtomicUsize) -> Self {
        ativos.fetch_add(1, Ordering::Relaxed);
        Self(ativos)
    }
}

impl Drop for EnvioAtivo<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

impl AnexosRepositorio {
    pub fn new(api: ConversaApi, downloads: DownloadsRepositorio, medidor: Option<Arc<dyn MedidorDeAudio>>) -> Self {
        Self {
            interno: Arc::new(InternoDosAnexos {
                api,
                downloads,
                medidor,
                urls_de_envio: Mutex::new(HashMap::new()),
                ativos: AtomicUsize::new(0),
            }),
        }
    }

    /// A duração e a onda do áudio `anexo` (tipos 4 e 5) para o `PUT /anexo` (4.19, FC-421; K o
    /// `medidor.medir` do `subirAnexos`), medidas fora do runtime. `None`: não é áudio, não há
    /// medidor, passa de [`TAMANHO_MAXIMO_PARA_MEDIR`] ou não deu para medir (vai sem as duas).
    pub async fn medir_o_audio(&self, anexo: &AnexoLocal) -> Option<DadosDoAudio> {
        if !anexo.tipo.eh_audio() {
            return None;
        }
        let medidor = self.interno.medidor.clone()?;
        if anexo.tamanho > TAMANHO_MAXIMO_PARA_MEDIR {
            tracing::info!(tamanho = anexo.tamanho, "o áudio é grande demais para medir");
            return None;
        }
        let (caminho, extensao) = (anexo.caminho.clone(), anexo.extensao.clone());
        let inicio = Instant::now();
        let medido = tokio::task::spawn_blocking(move || medidor.medir(&caminho, &extensao))
            .await
            .ok()
            .flatten()
            .filter(|m| m.duracao.is_some());
        tracing::info!(
            medido = medido.is_some(),
            ms = inicio.elapsed().as_millis() as u64,
            "a duração e a onda do áudio"
        );
        medido
    }

    /// Quantos envios estão no meio agora (o da fila e o da imagem do grupo).
    pub fn envios_ativos(&self) -> usize {
        self.interno.ativos.load(Ordering::Relaxed)
    }

    /// Manda o `anexo` ao servidor (o passo a passo no começo do módulo) e diz o identificador.
    /// O `progresso` recebe os bytes que já foram ao armazenamento (nada, se o servidor já tinha).
    pub async fn enviar(
        &self,
        anexo: &AnexoLocal,
        audio: Option<&DadosDoAudio>,
        progresso: ProgressoDoEnvio,
    ) -> Result<AnexoEnviado, ErroAnexo> {
        let descricao = Descricao {
            origem: Origem::Arquivo(anexo.caminho.clone()),
            nome: anexo.nome.clone(),
            tipo: anexo.tipo,
            extensao: anexo.extensao.clone(),
            mime: anexo.mime,
            tamanho: anexo.tamanho,
        };
        self.enviar_de(descricao, audio, progresso).await
    }

    /// A imagem do grupo (2.23, FC-217; ≈ K `AvatarDoGrupo.enviarImagem`): a do `caminho`, no
    /// quadrado do meio, com 256×256 em JPEG 85% ([`preparar_o_avatar`], fora do runtime), sobe
    /// como imagem (2) com o nome `avatar.jpg`. Devolve o anexo próprio e concluído (S19): o id
    /// vai no `PATCH /conversa`, e os bytes vão à tela (a prévia).
    pub async fn enviar_imagem_do_grupo(&self, caminho: &Path) -> Result<(AnexoEnviado, Arc<[u8]>), ErroAnexo> {
        let jpeg = Self::preparar_a_imagem_do_grupo(caminho).await?;
        let enviado = self.enviar_a_imagem_preparada(Arc::clone(&jpeg)).await?;
        Ok((enviado, jpeg))
    }

    /// Só o preparo da imagem do grupo ([`preparar_o_avatar`], fora do runtime): o "Criar grupo"
    /// mostra a prévia ao escolher e só manda ao criar (W `CreateGroupModal.vue`).
    pub async fn preparar_a_imagem_do_grupo(caminho: &Path) -> Result<Arc<[u8]>, ErroAnexo> {
        let caminho = caminho.to_path_buf();
        let jpeg = tokio::task::spawn_blocking(move || preparar_o_avatar(&caminho))
            .await
            .map_err(|erro| ErroAnexo::Arquivo(format!("o preparo parou: {erro}")))?
            .map_err(|motivo| {
                tracing::info!(%motivo, "a imagem do grupo não se lê");
                ErroAnexo::ImagemIlegivel
            })?;
        Ok(jpeg.into())
    }

    /// Manda a imagem do grupo já preparada (o JPEG do [`preparar_a_imagem_do_grupo`]): o mesmo
    /// JPEG de novo (o "Tentar de novo" do grupo incompleto) não sobe outra vez.
    pub async fn enviar_a_imagem_preparada(&self, jpeg: Arc<[u8]>) -> Result<AnexoEnviado, ErroAnexo> {
        let descricao = Descricao {
            tamanho: jpeg.len() as u64,
            origem: Origem::Memoria(jpeg),
            nome: "avatar.jpg".into(),
            tipo: TipoConteudo::Imagem,
            extensao: "jpg".into(),
            mime: "image/jpeg",
        };
        self.enviar_de(descricao, None, Arc::new(|_| {})).await
    }

    async fn enviar_de(
        &self,
        anexo: Descricao,
        audio: Option<&DadosDoAudio>,
        progresso: ProgressoDoEnvio,
    ) -> Result<AnexoEnviado, ErroAnexo> {
        if anexo.tamanho > TAMANHO_MAXIMO_DO_ANEXO {
            return Err(ErroAnexo::MuitoGrande);
        }
        let _ativo = EnvioAtivo::comecar(&self.interno.ativos);
        let inicio = Instant::now();
        let origem = anexo.origem.clone();
        let (identificador, tamanho) = tokio::task::spawn_blocking(move || resumir_de(&origem))
            .await
            .map_err(|erro| ErroAnexo::Arquivo(format!("a leitura parou: {erro}")))?
            .map_err(|erro| ErroAnexo::Arquivo(erro.to_string()))?;
        if tamanho > TAMANHO_MAXIMO_DO_ANEXO {
            return Err(ErroAnexo::MuitoGrande);
        }
        let curto = &identificador[..12];
        tracing::info!(
            identificador = curto,
            tamanho,
            ms = inicio.elapsed().as_millis() as u64,
            "o SHA-256 do anexo"
        );
        let pedido = IncluirAnexoRequisicao {
            identificador: identificador.clone(),
            tipo: anexo.tipo.codigo(),
            nome: Some(anexo.nome.clone()).filter(|n| !n.trim().is_empty()),
            extensao: Some(anexo.extensao.clone()).filter(|e| !e.is_empty()),
            tamanho: i64::try_from(tamanho).map_err(|_| ErroAnexo::MuitoGrande)?,
            duracao: audio.and_then(|a| a.duracao),
            intensidade: audio.and_then(|a| a.intensidade.clone()),
        };
        let pronto = |id| AnexoEnviado {
            id,
            identificador: identificador.clone(),
            tamanho,
            ja_existia: true,
        };
        let (id, url) = match self.pedir_a_url(&pedido).await? {
            Destino::Pronto(id) => {
                tracing::info!(identificador = curto, id, "o anexo já estava no servidor: não sobe");
                return Ok(pronto(id));
            }
            Destino::Subir { id, url } => (id, url),
        };
        let mime = mime_do_envio(anexo.mime);
        let subida = Subida {
            origem: &anexo.origem,
            identificador: &identificador,
            tamanho,
            mime,
            progresso: &progresso,
        };
        let id = match self.subir(&subida, &url).await? {
            Subiu::Sim => id,
            Subiu::UrlVencida => {
                tracing::info!(identificador = curto, "a URL de envio venceu: pede outra");
                self.esquecer_a_url(&identificador);
                match self.pedir_a_url(&pedido).await? {
                    Destino::Pronto(id) => return Ok(pronto(id)),
                    Destino::Subir { id, url } => match self.subir(&subida, &url).await? {
                        Subiu::Sim => id,
                        Subiu::UrlVencida => {
                            self.esquecer_a_url(&identificador);
                            return Err(ErroAnexo::UrlRecusada);
                        }
                    },
                }
            }
        };
        let confirmado = self.interno.api.confirmar_anexo(&identificador).await;
        self.esquecer_a_url(&identificador);
        confirmado.map_err(ErroAnexo::Api)?;
        tracing::info!(
            identificador = curto,
            id,
            tamanho,
            ms = inicio.elapsed().as_millis() as u64,
            "anexo enviado e confirmado"
        );
        Ok(AnexoEnviado {
            id,
            identificador,
            tamanho,
            ja_existia: false,
        })
    }

    /// `PUT /anexo`: a URL de envio do novo, ou o que fazer com o que já existe.
    async fn pedir_a_url(&self, pedido: &IncluirAnexoRequisicao) -> Result<Destino, ErroAnexo> {
        // A de antes do pedido: a URL de leitura que chegar depois do fim da sessão não fica.
        let geracao = self.interno.downloads.geracao_das_urls();
        let resposta = self.interno.api.incluir_anexo(pedido).await.map_err(ErroAnexo::Api)?;
        if !resposta.existe {
            self.guardar_a_url(&pedido.identificador, resposta.id, resposta.upload_url.clone());
            return Ok(Destino::Subir {
                id: resposta.id,
                url: resposta.upload_url,
            });
        }
        // A `upload_url` do existente é a de leitura (GET, 600 s), e o `upload_status` não vem.
        let existe = self
            .interno
            .api
            .anexo_existe(&pedido.identificador)
            .await
            .map_err(ErroAnexo::Api)?;
        let destino = self
            .do_que_ja_existe(&pedido.identificador, resposta.id, &existe)
            .await?;
        if matches!(destino, Destino::Pronto(_)) {
            // O arquivo está no armazenamento: a de leitura serve à bolha (≈ K `guardarUrl`
            // depois do confirmar). O que recomeça a subida não a guarda: os 600 s dela correm
            // enquanto sobe.
            self.interno
                .downloads
                .guardar_url_pedida_em(&pedido.identificador, resposta.upload_url, geracao);
        }
        Ok(destino)
    }

    /// O identificador já está no servidor: pronto (1), ou pendente (0) e falhou (2), que o
    /// confirmar resolve se o objeto já estiver no armazenamento (W3: o web toma qualquer um por
    /// pronto).
    async fn do_que_ja_existe(
        &self,
        identificador: &str,
        id: i64,
        existe: &AnexoExisteDto,
    ) -> Result<Destino, ErroAnexo> {
        let id = existe.id.unwrap_or(id);
        let status = existe.upload_status;
        if !existe.existe {
            // Apagado entre o `PUT /anexo` e a consulta: a próxima tentativa o cria.
            return Err(ErroAnexo::Pendente);
        }
        if status == Some(1) {
            return Ok(Destino::Pronto(id));
        }
        match self.interno.api.confirmar_anexo(identificador).await {
            Ok(_) => {
                tracing::info!(id, ?status, "o anexo que estava pendente já estava no armazenamento");
                Ok(Destino::Pronto(id))
            }
            Err(ErroApi::Servidor { status: 400 | 404, .. }) => {
                if let Some(guardada) = self.url_que_vale(identificador) {
                    tracing::info!(id, ?status, "o anexo pendente recomeça pela URL desta sessão");
                    return Ok(Destino::Subir {
                        id: guardada.0,
                        url: guardada.1,
                    });
                }
                tracing::warn!(
                    id,
                    ?status,
                    "o anexo está no servidor sem o arquivo e sem como reenviar (S51)"
                );
                Err(if status == Some(2) {
                    ErroAnexo::SemComoReenviar
                } else {
                    ErroAnexo::Pendente
                })
            }
            Err(erro) => Err(ErroAnexo::Api(erro)),
        }
    }

    /// O `PUT` dos bytes: um leitor fora do runtime manda os pedaços pelo canal, e o cliente HTTP
    /// os entrega ao armazenamento conforme a rede aceita.
    async fn subir(&self, subida: &Subida<'_>, url: &UrlAssinada) -> Result<Subiu, ErroAnexo> {
        let (saida, partes) = mpsc::channel(PEDACOS_NO_CANAL);
        let leitor = {
            let origem = subida.origem.clone();
            let identificador = subida.identificador.to_owned();
            let tamanho = subida.tamanho;
            let progresso = Arc::clone(subida.progresso);
            tokio::task::spawn_blocking(move || ler_para_o_envio(&origem, &identificador, tamanho, &saida, &progresso))
        };
        let enviado = self
            .interno
            .api
            .enviar_ao_armazenamento(url, partes, subida.mime, subida.tamanho)
            .await;
        // O erro do arquivo vem antes do da rede: ele é a causa (o corpo cortado no meio).
        match leitor.await {
            Ok(Ok(())) => {}
            Ok(Err(erro)) => return Err(ErroAnexo::Arquivo(erro.to_string())),
            Err(erro) => return Err(ErroAnexo::Arquivo(format!("a leitura parou: {erro}"))),
        }
        match enviado {
            Ok(()) => Ok(Subiu::Sim),
            Err(EnvioAoArmazenamento::UrlVencida) => Ok(Subiu::UrlVencida),
            Err(EnvioAoArmazenamento::Falhou(erro)) => Err(ErroAnexo::Api(erro)),
        }
    }

    fn urls(&self) -> std::sync::MutexGuard<'_, HashMap<String, UrlDeEnvio>> {
        self.interno
            .urls_de_envio
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn guardar_a_url(&self, identificador: &str, id: i64, url: UrlAssinada) {
        let mut urls = self.urls();
        urls.retain(|_, guardada| guardada.recebida.elapsed() < VALIDADE_DA_URL);
        urls.insert(
            identificador.to_owned(),
            UrlDeEnvio {
                id,
                url,
                recebida: Instant::now(),
            },
        );
    }

    fn url_que_vale(&self, identificador: &str) -> Option<(i64, UrlAssinada)> {
        self.urls()
            .get(identificador)
            .filter(|guardada| guardada.recebida.elapsed() < VALIDADE_DA_URL)
            .map(|guardada| (guardada.id, guardada.url.clone()))
    }

    fn esquecer_a_url(&self, identificador: &str) {
        self.urls().remove(identificador);
    }
}

/// O que o `PUT` dos bytes precisa saber do arquivo.
struct Subida<'a> {
    origem: &'a Origem,
    identificador: &'a str,
    tamanho: u64,
    mime: &'a str,
    progresso: &'a ProgressoDoEnvio,
}

enum Subiu {
    Sim,
    /// O armazenamento recusou a URL (o 400 do Garage, o 403 do MinIO: o `url_assinada_recusada`).
    UrlVencida,
}

/// O SHA-256 (hexadecimal minúsculo) e o tamanho do arquivo, lido aos pedaços de [`PEDACO`].
pub fn resumir(caminho: &Path) -> io::Result<(String, u64)> {
    resumir_de(&Origem::Arquivo(caminho.to_path_buf()))
}

fn resumir_de(origem: &Origem) -> io::Result<(String, u64)> {
    let mut arquivo = origem.abrir()?;
    let mut sha = Sha256::new();
    let mut pedaco = vec![0u8; PEDACO];
    let mut total = 0u64;
    loop {
        let lidos = ler_o_pedaco(&mut arquivo, &mut pedaco)?;
        if lidos == 0 {
            break;
        }
        sha.update(&pedaco[..lidos]);
        total += lidos as u64;
    }
    Ok((format!("{:x}", sha.finalize()), total))
}

/// Lê o arquivo de novo, pedaço a pedaço, para o canal do `PUT`. O último pedaço só vai depois de
/// conferir o tamanho e o SHA-256 contra o identificador: o arquivo que mudou depois do resumo
/// manda um erro no lugar dele, e o armazenamento não recebe o objeto inteiro (o `Content-Length`
/// não fecha). Quem recebe parou (a rede caiu): para sem erro, o da rede é o que conta.
fn ler_para_o_envio(
    origem: &Origem,
    identificador: &str,
    tamanho: u64,
    saida: &mpsc::Sender<io::Result<Vec<u8>>>,
    progresso: &ProgressoDoEnvio,
) -> io::Result<()> {
    let resultado = (|| {
        let mut arquivo = origem.abrir()?;
        let mut sha = Sha256::new();
        let mut lidos = 0u64;
        let mut anterior: Option<Vec<u8>> = None;
        loop {
            let mut pedaco = vec![0u8; PEDACO];
            let n = ler_o_pedaco(&mut arquivo, &mut pedaco)?;
            if n == 0 {
                break;
            }
            pedaco.truncate(n);
            sha.update(&pedaco);
            lidos += n as u64;
            if lidos > tamanho {
                return Err(mudou());
            }
            if let Some(pronto) = anterior.replace(pedaco) {
                if saida.blocking_send(Ok(pronto)).is_err() {
                    return Ok(false);
                }
                // Tudo o que foi lido menos o pedaço que ficou guardado.
                progresso(lidos - n as u64);
            }
        }
        if lidos != tamanho || format!("{:x}", sha.finalize()) != identificador {
            return Err(mudou());
        }
        if let Some(ultimo) = anterior {
            if saida.blocking_send(Ok(ultimo)).is_err() {
                return Ok(false);
            }
            progresso(lidos);
        }
        Ok(true)
    })();
    match resultado {
        Ok(_) => Ok(()),
        Err(erro) => {
            // O corpo para com erro: o cliente HTTP corta a requisição.
            let _ = saida.blocking_send(Err(io::Error::new(erro.kind(), erro.to_string())));
            Err(erro)
        }
    }
}

fn mudou() -> io::Error {
    io::Error::other("o arquivo mudou durante o envio")
}

/// O lado do avatar (o do web e do Kotlin, `LADO_AVATAR`).
pub const LADO_DO_AVATAR: u32 = 256;
/// A qualidade do JPEG do avatar (o web usa 0,85).
const QUALIDADE_DO_AVATAR: u8 = 85;

/// A imagem do `caminho` pronta para avatar (≈ K `PreparadorAvatar`; W `redimensionarImagem`): o
/// quadrado do meio (girado pela orientação do EXIF), reduzido a [`LADO_DO_AVATAR`] e em JPEG 85%.
/// Lê PNG, JPEG, GIF (o primeiro quadro) e BMP; o resto (e o arquivo que não é imagem) é recusado
/// com o motivo técnico. É disco e CPU: fora do runtime.
pub fn preparar_o_avatar(caminho: &Path) -> Result<Vec<u8>, String> {
    quadrado_em_jpeg(caminho, LADO_DO_AVATAR, QUALIDADE_DO_AVATAR)
}

/// O lado da miniatura da faixa de anexos do campo (4.3): o dobro dos 44 da tela, para a tela com
/// escala de 200% (K `FilaAnexos`, 44 dp).
pub const LADO_DA_MINIATURA: u32 = 88;
/// A imagem maior que isto fica com o ícone na faixa: abrir só para a miniatura demoraria.
pub const LIMITE_DA_MINIATURA: u64 = 32 * 1024 * 1024;
const QUALIDADE_DA_MINIATURA: u8 = 80;

/// A miniatura do arquivo escolhido para a faixa de anexos do campo (4.3, ANX-01; K `FilaAnexos`,
/// o `ContentScale.Crop`): o quadrado do meio, com [`LADO_DA_MINIATURA`] de lado, em JPEG. Só a
/// imagem de até [`LIMITE_DA_MINIATURA`] ganha uma; a outra, a que passa e a que não abre ficam
/// com `None` (o ícone do tipo). É disco e CPU: fora do runtime.
pub fn miniatura_do_anexo(anexo: &AnexoLocal) -> Option<Vec<u8>> {
    if anexo.tipo != TipoConteudo::Imagem || anexo.tamanho > LIMITE_DA_MINIATURA {
        return None;
    }
    match quadrado_em_jpeg(&anexo.caminho, LADO_DA_MINIATURA, QUALIDADE_DA_MINIATURA) {
        Ok(jpeg) => Some(jpeg),
        Err(erro) => {
            tracing::debug!(%erro, "a miniatura do anexo não saiu: fica o ícone");
            None
        }
    }
}

/// O quadrado do meio da imagem do `caminho` (girada pela orientação do EXIF), reduzido a
/// `lado_final` de lado, em JPEG com a `qualidade`.
fn quadrado_em_jpeg(caminho: &Path, lado_final: u32, qualidade: u8) -> Result<Vec<u8>, String> {
    use image::{DynamicImage, ImageDecoder, ImageReader, imageops::FilterType};
    let leitor = ImageReader::open(caminho)
        .and_then(ImageReader::with_guessed_format)
        .map_err(|erro| erro.to_string())?;
    let mut decodificador = leitor.into_decoder().map_err(|erro| erro.to_string())?;
    let orientacao = decodificador.orientation().map_err(|erro| erro.to_string())?;
    let mut imagem = DynamicImage::from_decoder(decodificador).map_err(|erro| erro.to_string())?;
    imagem.apply_orientation(orientacao);
    let lado = imagem.width().min(imagem.height());
    if lado == 0 {
        return Err("a imagem está vazia".into());
    }
    let quadrado = imagem.crop_imm((imagem.width() - lado) / 2, (imagem.height() - lado) / 2, lado, lado);
    let reduzido = quadrado
        .resize_exact(lado_final, lado_final, FilterType::Triangle)
        .into_rgb8();
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, qualidade)
        .encode_image(&reduzido)
        .map_err(|erro| erro.to_string())?;
    Ok(jpeg)
}

/// Enche `pedaco` (menos no fim do arquivo) e diz quantos bytes vieram.
fn ler_o_pedaco(arquivo: &mut dyn Read, pedaco: &mut [u8]) -> io::Result<usize> {
    let mut cheio = 0;
    while cheio < pedaco.len() {
        match arquivo.read(&mut pedaco[cheio..]) {
            Ok(0) => break,
            Ok(n) => cheio += n,
            Err(erro) if erro.kind() == io::ErrorKind::Interrupted => {}
            Err(erro) => return Err(erro),
        }
    }
    Ok(cheio)
}

#[cfg(test)]
mod testes {
    use super::*;

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01";

    #[test]
    fn descreve_o_arquivo_pelo_conteudo() {
        let pasta = tempfile::tempdir().expect("pasta temporária");
        let caminho = pasta.path().join("foto.txt");
        fs::write(&caminho, PNG).expect("grava");
        let anexo = AnexoLocal::descrever(&caminho, false).expect("descreve");
        assert_eq!(
            anexo,
            AnexoLocal {
                caminho: caminho.clone(),
                nome: "foto.txt".into(),
                tamanho: PNG.len() as u64,
                tipo: TipoConteudo::Imagem,
                extensao: "png".into(),
                mime: "image/png",
            }
        );
        let gravacao = pasta.path().join("gravacao.ogg");
        fs::write(&gravacao, b"OggS\0\x02").expect("grava");
        assert_eq!(
            AnexoLocal::descrever(&gravacao, true).expect("descreve").tipo,
            TipoConteudo::GravacaoAudio
        );
    }

    #[test]
    fn o_arquivo_grande_tem_o_tamanho_todo_e_o_tipo_pelo_comeco() {
        let pasta = tempfile::tempdir().expect("pasta temporária");
        let caminho = pasta.path().join("filme.bin");
        let mut conteudo = b"\0\0\0\x18ftypisom\0\0\0\0isomiso2".to_vec();
        conteudo.resize(3 * TAMANHO_DA_CABECA + 7, 0);
        fs::write(&caminho, &conteudo).expect("grava");
        let anexo = AnexoLocal::descrever(&caminho, false).expect("descreve");
        assert_eq!(anexo.tamanho, conteudo.len() as u64);
        assert_eq!((anexo.tipo, anexo.extensao.as_str()), (TipoConteudo::Arquivo, "mp4"));
        assert!(anexo.eh_video());
    }

    #[test]
    fn pasta_e_arquivo_que_nao_existe_nao_sao_anexo() {
        let pasta = tempfile::tempdir().expect("pasta temporária");
        let erro = AnexoLocal::descrever(pasta.path(), false).expect_err("pasta");
        assert_eq!(erro.kind(), io::ErrorKind::InvalidInput);
        assert!(AnexoLocal::descrever(&pasta.path().join("sumiu.pdf"), false).is_err());
    }

    #[test]
    fn a_miniatura_e_o_quadrado_do_meio_e_so_da_imagem_que_abre() {
        let pasta = tempfile::tempdir().expect("pasta temporária");
        // 300×100: o terço do meio verde (o quadrado de 100 a 200), as pontas vermelha e azul.
        let imagem = image::RgbImage::from_fn(300, 100, |x, _| match x {
            0..100 => image::Rgb([220, 0, 0]),
            100..200 => image::Rgb([0, 200, 0]),
            _ => image::Rgb([0, 0, 220]),
        });
        let caminho = pasta.path().join("faixa.png");
        imagem.save(&caminho).expect("grava o PNG");
        let anexo = AnexoLocal::descrever(&caminho, false).expect("descreve");
        let jpeg = miniatura_do_anexo(&anexo).expect("a miniatura");
        let miniatura = image::load_from_memory_with_format(&jpeg, image::ImageFormat::Jpeg)
            .expect("é JPEG")
            .into_rgb8();
        assert_eq!(miniatura.dimensions(), (LADO_DA_MINIATURA, LADO_DA_MINIATURA));
        for (x, y) in [(1, 1), (44, 44), (86, 86), (1, 86), (86, 1)] {
            let [r, g, b] = miniatura.get_pixel(x, y).0;
            assert!(
                g > 150 && r < 60 && b < 60,
                "({x}, {y}) não é o verde do meio: {r} {g} {b}"
            );
        }
        // A grande demais, a que não é imagem e a imagem que não abre ficam com o ícone.
        let grande = AnexoLocal {
            tamanho: LIMITE_DA_MINIATURA + 1,
            ..anexo.clone()
        };
        assert_eq!(miniatura_do_anexo(&grande), None);
        let pdf = AnexoLocal {
            tipo: TipoConteudo::Arquivo,
            ..anexo
        };
        assert_eq!(miniatura_do_anexo(&pdf), None);
        let estragada = pasta.path().join("estragada.png");
        fs::write(&estragada, PNG).expect("grava");
        let estragada = AnexoLocal::descrever(&estragada, false).expect("descreve");
        assert_eq!(estragada.tipo, TipoConteudo::Imagem, "pela assinatura");
        assert_eq!(miniatura_do_anexo(&estragada), None);
    }

    #[test]
    fn o_nome_seguro_nunca_sai_da_pasta() {
        assert_eq!(nome_seguro("../../segredo.txt"), "segredo.txt");
        assert_eq!(nome_seguro("C:\\Windows\\a.exe"), "a.exe");
        assert_eq!(nome_seguro(".."), "arquivo");
        assert_eq!(nome_seguro("."), "arquivo");
        assert_eq!(nome_seguro("  "), "arquivo");
        assert_eq!(nome_seguro("nota\u{0}fiscal.pdf"), "notafiscal.pdf");
        assert_eq!(nome_seguro("a:b.txt"), "ab.txt");
        assert_eq!(nome_seguro(".bashrc"), ".bashrc");
        assert_eq!(nome_seguro("Relatório de março.docx"), "Relatório de março.docx");
    }

    #[test]
    fn o_nome_comprido_encurta_e_guarda_a_extensao() {
        let comprido = format!("{}.pdf", "ã".repeat(400));
        let curto = nome_seguro(&comprido);
        assert_eq!(curto.chars().count(), LIMITE_DO_NOME);
        assert!(curto.ends_with("ãã.pdf"), "{curto}");
        let sem_extensao = "b".repeat(300);
        assert_eq!(nome_seguro(&sem_extensao), "b".repeat(LIMITE_DO_NOME));
        // A "extensão" comprida demais não é extensão: corta no fim.
        let falsa = format!("a.{}", "c".repeat(300));
        assert_eq!(nome_seguro(&falsa).chars().count(), LIMITE_DO_NOME);
    }
}
