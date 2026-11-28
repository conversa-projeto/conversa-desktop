//! O envio de mensagens (TODO 3.9, FC-307, ENV-01; ≈ K `core/data` `mensagens/EnvioMensagens.kt`;
//! doc 07 §3.4). A mensagem nunca se perde:
//! 1. vira uma mensagem otimista no banco (id negativo, `enviando`) e uma linha na fila
//!    ([`PacoteEnvio`]), numa transação só, antes de qualquer rede;
//! 2. uma tarefa do núcleo manda a fila pelo `PUT /mensagem`, uma de cada vez, na ordem em que
//!    entraram;
//! 3. deu certo: a otimista vira a real (a do `GET /mensagens` pelo id, ou a otimista com o id
//!    real), e a linha sai da fila, na mesma transação. Erro definitivo (4xx, uma resposta 2xx que
//!    não se lê) ou [`MAX_TENTATIVAS`] erros do servidor: a otimista fica `falhou` ("Reenviar" ou
//!    "Apagar"); o 403 manda o motivo à tela ([`RecusaEnvio`]). Sem rede, espera, sem contar
//!    tentativa.
//!
//! Sem o WorkManager do Android, a tarefa acorda: com uma mensagem nova e com o "Reenviar"; com a
//! sessão que começa (o que ficou na fila da vez anterior); com o socket que conecta (o servidor
//! responde de novo); e, depois de uma falha, pelo relógio ([`ConfigDoEnvio`]).
//!
//! O registro leva os ids, os tempos e o tipo do erro, nunca o texto da mensagem (CLAUDE.md,
//! "Segurança").
//!
//! Os anexos (TODO 4.2, FC-400; K `EnvioMensagens.subirAnexos`): a mensagem com arquivos leva na
//! fila o caminho de cada um ([`AnexoPendente`]); a otimista mostra o arquivo local (`local:` no
//! conteúdo) e, antes do `PUT /mensagem`, cada arquivo sobe pelo [`AnexosRepositorio`], com o
//! [`progresso`](EnvioMensagens::progresso) para a bolha. O identificador de cada um que subiu
//! fica na fila na hora: a tentativa seguinte não manda de novo. Um anexo que não vai (o arquivo
//! sumiu, o servidor recusou) derruba a mensagem inteira, que fica `falhou` (4.3).
//!
//! O áudio (tipos 4 e 5; TODO 4.19, FC-421, ANX-10; K `subirAnexos`): o [`AnexosRepositorio`] mede
//! a duração e a onda uma vez, antes de subir, e elas vão no `PUT /anexo` e na otimista (a bolha
//! mostra antes de o servidor responder). A tentativa seguinte usa as da otimista.
//!
//! A resposta a uma mensagem (TODO 7.4, FC-502; K `EnvioMensagens.enviar` com a `referencia`): o
//! `PUT /mensagem` leva a `mensagem_referencia {tipo: 1, origem_mensagem_id}`, e a otimista já
//! guarda a citação no formato do servidor (a bolha a mostra antes da resposta).
//!
//! O encaminhamento (TODO 7.9, FC-506): os conteúdos da original, renumerados, com a
//! `mensagem_referencia {tipo: 2, …}` ([`EnvioMensagens::encaminhar_mensagem`]).

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use conversa_banco::{Banco, ConteudoEntidade, EnvioPendenteEntidade, MensagemCompleta, MensagemEntidade};
use conversa_modelo::Relogio;
use conversa_modelo::agendamento::visivel_em_iso;
use conversa_modelo::confirmacao::PedidoDeConfirmacao;
use conversa_modelo::encaminhar::conteudos_para_encaminhar;
use conversa_modelo::mensagem::{Mensagem, TipoConteudo, TipoReferencia, titulo_da_postagem};
use conversa_modelo::tipo_de_anexo::{MIME_GENERICO, mime_pela_extensao};
use conversa_rede::dto::{
    ConfirmacaoDto, ConteudoEnvioDto, EnviarMensagemRequisicao, MensagemCriadaDto, PostagemDto, PostagemEnvioDto,
    ReferenciaEnvioDto,
};
use conversa_rede::{ConversaApi, ErroApi, EstadoConexao};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use tokio::runtime::Handle;
use tokio::sync::{Notify, broadcast, watch};
use tokio::task::JoinHandle;

use crate::anexos::{AnexoLocal, AnexosRepositorio, DadosDoAudio, ErroAnexo, ProgressoDoEnvio};
use crate::conversas::ConversasRepositorio;
use crate::mapeadores::{citacao_da_otimista, mensagem_para_entidade};
use crate::no_banco::{Gravacao, no_banco, no_banco_da_conta};
use crate::sessao::SessaoRepositorio;
use crate::{Estado, Eventos};

/// Erros do servidor (5xx, fora do ar, o limite) até a mensagem desistir: a quinta falha marca
/// `falhou` (o mesmo número do Kotlin).
pub const MAX_TENTATIVAS: i32 = 5;

/// O tipo do conteúdo de texto (doc 01 §10.1).
const TIPO_TEXTO: i32 = 1;

/// Quando a tarefa tenta de novo depois de uma falha: a primeira espera e o teto, dobrando a cada
/// falha seguida (o WorkManager do Kotlin começa em 10 s). O socket que conecta acorda antes.
#[derive(Debug, Clone)]
pub struct ConfigDoEnvio {
    pub primeira_espera: Duration,
    pub espera_maxima: Duration,
}

impl Default for ConfigDoEnvio {
    fn default() -> Self {
        Self {
            primeira_espera: Duration::from_secs(10),
            espera_maxima: Duration::from_secs(300),
        }
    }
}

/// O prefixo do conteúdo da otimista com um arquivo que ainda não subiu: `local:<caminho>` (≈ K
/// `local:<uri>`). A bolha mostra o arquivo do computador; a troca pela real põe o identificador.
pub const PREFIXO_LOCAL: &str = "local:";

/// O que fica em `envio_pendente.payloadJson`: o corpo do `PUT /mensagem` e os arquivos (4.2), que
/// entram com o `serde(default)`, sem estragar o que já estava na fila (e sem aparecer no JSON da
/// mensagem só de texto).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PacoteEnvio {
    pub corpo: EnviarMensagemRequisicao,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub anexos: Vec<AnexoPendente>,
}

impl PacoteEnvio {
    /// O corpo do `PUT /mensagem` com os anexos que já subiram, todos os conteúdos pela `ordem`.
    fn corpo_com_os_anexos(&self) -> EnviarMensagemRequisicao {
        let mut corpo = self.corpo.clone();
        corpo.conteudos.extend(self.anexos.iter().filter_map(|anexo| {
            anexo.identificador.as_ref().map(|identificador| ConteudoEnvioDto {
                ordem: anexo.ordem,
                tipo: anexo.tipo,
                conteudo: Some(identificador.clone()),
            })
        }));
        corpo.conteudos.sort_by_key(|conteudo| conteudo.ordem);
        corpo
    }

    /// Falta subir algum arquivo.
    fn falta_subir(&self) -> bool {
        self.anexos.iter().any(|anexo| anexo.identificador.is_none())
    }
}

/// Um arquivo da mensagem na fila (≈ K `AnexoPendente`): de onde ler e o que mandar no `PUT
/// /anexo`. O `identificador` aparece quando ele subiu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnexoPendente {
    pub ordem: i32,
    pub caminho: PathBuf,
    pub nome: String,
    pub tamanho: u64,
    pub tipo: i32,
    pub extensao: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identificador: Option<String>,
}

impl AnexoPendente {
    /// O arquivo do jeito que o [`AnexosRepositorio`] manda. O MIME sai da extensão (a do formato,
    /// pela 4.4), que é o que a fila guarda.
    fn como_local(&self) -> AnexoLocal {
        AnexoLocal {
            caminho: self.caminho.clone(),
            nome: self.nome.clone(),
            tamanho: self.tamanho,
            tipo: TipoConteudo::de(self.tipo),
            extensao: self.extensao.clone(),
            mime: mime_pela_extensao(&self.extensao).unwrap_or(MIME_GENERICO),
        }
    }
}

/// A fração enviada de cada mensagem com anexos (pelo id local), de 0 a 1, em passos de 1% (a
/// bolha não redesenha a cada pedaço). Sai quando a mensagem vai ou falha.
pub type ProgressoDosEnvios = BTreeMap<i64, f32>;

/// O servidor recusou a mensagem com um motivo para a pessoa (o 403 "Você não tem permissão
/// para: …", GER-09), na conversa `conversa_id`: a bolha fica "falhou", e a tela mostra o motivo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecusaEnvio {
    pub conversa_id: i64,
    pub motivo: String,
}

/// Uma parte da mensagem, na ordem do campo (o campo rico, ENV-21 e ENV-28; W `BlocoMensagem`):
/// um texto, um arquivo do computador ou uma figurinha (`pacote/nome`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParteDoEnvio {
    Texto(String),
    Arquivo(AnexoLocal),
    Figurinha(String),
}

/// A mensagem não entrou na fila.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroEnvio {
    /// Só espaços: nada a mandar.
    Vazia,
    /// Sem sessão (a conta saiu).
    SemSessao,
    /// O banco local falhou (já foi ao registro): a mensagem não foi guardada.
    Banco,
}

/// O que a passada pela fila deixou.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Passada {
    /// Nada mais esperando a rede (enviadas, ou marcadas como falhou).
    Concluida,
    /// Sem rede ou o servidor fora: tenta de novo depois.
    TentarDepois,
}

/// O que fazer com a mensagem depois de um erro do `PUT /mensagem`.
#[derive(Debug, PartialEq, Eq)]
enum Decisao {
    /// O servidor não foi alcançado: espera, sem contar tentativa.
    Esperar,
    /// A sessão acabou: o fim da sessão apaga a fila junto com o resto.
    Parar,
    /// O servidor falhou: conta uma tentativa.
    Contar,
    /// Não adianta repetir: `falhou`, com o motivo para a pessoa (o 403).
    Desistir { motivo: Option<String> },
}

fn decidir(erro: &ErroApi) -> Decisao {
    match erro {
        ErroApi::SemConexao { .. } | ErroApi::Certificado(_) | ErroApi::ServidorNaoConfigurado => Decisao::Esperar,
        ErroApi::SessaoExpirada { .. } => Decisao::Parar,
        ErroApi::ServidorIndisponivel { .. } | ErroApi::MuitasTentativas => Decisao::Contar,
        ErroApi::Servidor { status, .. } if *status >= 500 => Decisao::Contar,
        ErroApi::Servidor { status, .. } => Decisao::Desistir {
            motivo: (*status == 403)
                .then(|| erro.texto_do_servidor().map(str::to_owned))
                .flatten(),
        },
        // A resposta 2xx que não se lê: o servidor gravou, e repetir duplicaria. O pedido que não
        // monta é erro do app: repetir dá no mesmo.
        ErroApi::RespostaInvalida { .. } | ErroApi::Interno { .. } => Decisao::Desistir { motivo: None },
    }
}

/// O mesmo para o anexo que não subiu: o arquivo e o "falhou" do servidor não melhoram com o
/// tempo; o pendente e a URL recusada, talvez.
fn decidir_o_anexo(erro: &ErroAnexo) -> Decisao {
    match erro {
        ErroAnexo::MuitoGrande | ErroAnexo::ImagemIlegivel | ErroAnexo::Arquivo(_) | ErroAnexo::SemComoReenviar => {
            Decisao::Desistir { motivo: None }
        }
        ErroAnexo::Pendente | ErroAnexo::UrlRecusada => Decisao::Contar,
        ErroAnexo::Api(erro) => decidir(erro),
    }
}

/// O envio de mensagens: a fila no banco e a tarefa que a manda. Clonar é barato (o mesmo envio).
#[derive(Clone)]
pub struct EnvioMensagens {
    interno: Arc<Interno>,
    /// O pedido de confirmação de leitura das mensagens que esta cópia põe na fila (7.19, ENV-24):
    /// só na de [`com_confirmacao`](Self::com_confirmacao); o envio do núcleo fica sem.
    confirmacao: Option<PedidoDeConfirmacao>,
}

struct Interno {
    api: ConversaApi,
    anexos: AnexosRepositorio,
    /// A fração enviada das mensagens com anexos (a barra da bolha).
    progresso: Arc<Estado<ProgressoDosEnvios>>,
    banco: Arc<Banco>,
    sessao: SessaoRepositorio,
    conversas: ConversasRepositorio,
    relogio: Arc<dyn Relogio>,
    config: ConfigDoEnvio,
    /// Acorda a tarefa: mensagem nova, "Reenviar".
    acordar: Notify,
    recusas: Eventos<RecusaEnvio>,
}

impl EnvioMensagens {
    pub(crate) fn new(
        api: ConversaApi,
        anexos: AnexosRepositorio,
        banco: Arc<Banco>,
        sessao: SessaoRepositorio,
        conversas: ConversasRepositorio,
        relogio: Arc<dyn Relogio>,
        config: ConfigDoEnvio,
    ) -> Self {
        Self {
            interno: Arc::new(Interno {
                api,
                anexos,
                progresso: Arc::new(Estado::new(ProgressoDosEnvios::new())),
                banco,
                sessao,
                conversas,
                relogio,
                config,
                acordar: Notify::new(),
                recusas: Eventos::new(),
            }),
            confirmacao: None,
        }
    }

    /// O mesmo envio (a mesma fila e a mesma tarefa), mas a mensagem que a cópia põe na fila pede a
    /// confirmação de leitura com o `pedido` (7.19, FC-521, ENV-24; W `pedeConfirmacao` do
    /// `enviarMensagem`): o `PUT /mensagem` leva `pede_confirmacao: true` e, com a lista, o
    /// `confirmacao_usuarios` (doc 01 §10.14), e a otimista já mostra "Aguardando confirmação".
    /// Vale para o texto, os anexos, a legenda, a postagem, a resposta, a agendada, a resposta no
    /// privado e a figurinha; o encaminhamento não leva (vai para outra conversa). `None`: sem
    /// pedido.
    pub fn com_confirmacao(&self, pedido: Option<PedidoDeConfirmacao>) -> Self {
        Self {
            interno: Arc::clone(&self.interno),
            confirmacao: pedido,
        }
    }

    /// Os campos do pedido de confirmação no corpo (`pede_confirmacao`, `confirmacao_usuarios`) e a
    /// confirmação da otimista: ninguém confirmou, com o total da lista (sem a lista, 0). As duas
    /// dão "Aguardando confirmação" até a mensagem do servidor chegar.
    fn confirmacao_do_envio(&self) -> (Option<bool>, Option<Vec<i64>>, Option<String>) {
        let Some(pedido) = &self.confirmacao else {
            return (None, None, None);
        };
        let otimista = ConfirmacaoDto {
            total: pedido
                .usuarios
                .as_ref()
                .map_or(0, |u| i32::try_from(u.len()).unwrap_or(i32::MAX)),
            confirmou: false,
            pode_confirmar: false,
            destinatarios: Vec::new(),
            usuarios: Vec::new(),
        };
        let json = serde_json::to_string(&otimista)
            .map_err(|erro| tracing::warn!(%erro, "a confirmação da otimista não virou JSON"))
            .ok();
        (Some(true), pedido.usuarios.clone(), json)
    }

    /// As recusas do servidor com o motivo (o 403), para a tela da conversa mostrar.
    pub fn recusas(&self) -> broadcast::Receiver<RecusaEnvio> {
        self.interno.recusas.assinar()
    }

    /// Põe o `texto` (sem os espaços das pontas) na fila da conversa `conversa_id` como uma
    /// mensagem otimista e acorda a tarefa. Devolve o id local (negativo). A otimista aparece na
    /// lista da conversa pela releitura do banco, antes de qualquer rede.
    pub async fn enviar_texto(&self, conversa_id: i64, texto: &str) -> Result<i64, ErroEnvio> {
        self.por_o_texto(conversa_id, texto, None).await
    }

    /// Põe o `texto` na fila como resposta à postagem `postagem_id` da conversa `conversa_id`
    /// (3.18, MSG-22; `PUT /mensagem {…, postagem_id}`, doc 01 §10.15), do mesmo jeito que
    /// [`enviar_texto`](Self::enviar_texto). A otimista não entra no fluxo do chat: fica embaixo da
    /// postagem ([`Banco::respostas_locais`]) até o servidor aceitar, e então sai, com a postagem
    /// relida, que traz a resposta nas últimas (K `EnvioMensagens`, `PostagemEnvio.Resposta`).
    pub async fn responder_postagem(&self, conversa_id: i64, postagem_id: i64, texto: &str) -> Result<i64, ErroEnvio> {
        self.por_o_texto(conversa_id, texto, Some(postagem_id)).await
    }

    /// Põe na fila a mensagem com o `texto` (pode ser vazio) e os `anexos`, nesta ordem (4.3: o
    /// texto primeiro, depois os arquivos, na ordem escolhida; W `stores/chat.ts`). A otimista
    /// aparece na hora, com os arquivos do computador; eles sobem pela tarefa da fila, antes do
    /// `PUT /mensagem` (o [`progresso`](Self::progresso) mostra quanto). Sem texto e sem anexo,
    /// [`ErroEnvio::Vazia`].
    pub async fn enviar_com_anexos(
        &self,
        conversa_id: i64,
        texto: &str,
        anexos: Vec<AnexoLocal>,
    ) -> Result<i64, ErroEnvio> {
        self.por_na_fila(conversa_id, texto, None, None, anexos, false, None)
            .await
    }

    /// A foto da câmera com a legenda (4.24, ENV-21; W `onEnviarCamera`, o `enviarBlocos([arquivo,
    /// legenda])`): os `anexos` primeiro e a `legenda` (pode ser vazia) depois, na mesma mensagem.
    /// Com a `postagem_id`, vai como resposta dela, como o
    /// [`responder_postagem_com_anexos`](Self::responder_postagem_com_anexos).
    pub async fn enviar_com_legenda(
        &self,
        conversa_id: i64,
        postagem_id: Option<i64>,
        anexos: Vec<AnexoLocal>,
        legenda: &str,
    ) -> Result<i64, ErroEnvio> {
        self.por_na_fila(conversa_id, legenda, postagem_id, None, anexos, true, None)
            .await
    }

    /// A resposta à postagem `postagem_id` com o `texto` e os `anexos` (4.3; W `stores/chat.ts`, o
    /// `postagemAlvo` com os arquivos): a mesma ordem do [`enviar_com_anexos`](Self::enviar_com_anexos),
    /// e a otimista fica embaixo da postagem, como a do
    /// [`responder_postagem`](Self::responder_postagem).
    pub async fn responder_postagem_com_anexos(
        &self,
        conversa_id: i64,
        postagem_id: i64,
        texto: &str,
        anexos: Vec<AnexoLocal>,
    ) -> Result<i64, ErroEnvio> {
        self.por_na_fila(conversa_id, texto, Some(postagem_id), None, anexos, false, None)
            .await
    }

    /// A postagem nova do grupo `conversa_id` (7.20, FC-522, ENV-26; W `postagemPendente` no
    /// `enviarMensagemComConteudos`, K `PostagemEnvio.Nova`): a mensagem vai como as outras (o
    /// `texto` e os `anexos`, na ordem do [`enviar_com_anexos`](Self::enviar_com_anexos); com
    /// `texto_depois`, como a legenda da câmera), e o `PUT /mensagem` leva a `postagem {titulo}`. O
    /// `titulo` sai como o digitado: aparado e cortado em 150 ([`titulo_da_postagem`]), e o vazio
    /// vai `{}` (a postagem sem título). Com a `citada`, a postagem também a cita (o servidor deixa,
    /// doc 01 §10.15). A otimista já é o cartão da postagem, sem resposta, no fluxo do chat: a real
    /// do servidor toma o lugar dela, como a de qualquer mensagem. Só em grupo: na direta, o
    /// servidor recusa com 400, e a otimista fica "falhou".
    pub async fn postar(
        &self,
        conversa_id: i64,
        titulo: &str,
        citada: Option<&Mensagem>,
        texto: &str,
        anexos: Vec<AnexoLocal>,
        texto_depois: bool,
    ) -> Result<i64, ErroEnvio> {
        let postagem = PostagemEnvioDto {
            titulo: titulo_da_postagem(titulo),
        };
        self.por_na_fila(conversa_id, texto, None, citada, anexos, texto_depois, Some(postagem))
            .await
    }

    /// A resposta à mensagem `citada` (TODO 7.4, FC-502, ENV-06; W `responderMensagem`, K
    /// `EnvioMensagens.enviar` com a `referencia`): o `PUT /mensagem` leva a `mensagem_referencia
    /// {tipo: 1, origem_mensagem_id}`, e a otimista já mostra a citação. O `texto` e os `anexos` vão
    /// como no [`enviar_com_anexos`](Self::enviar_com_anexos); com `texto_depois`, como no
    /// [`enviar_com_legenda`](Self::enviar_com_legenda) (a gravação e a foto da câmera). A citada sem
    /// o id do servidor (ainda saindo) não vira citação (W `respostaMsg.id > 0`).
    pub async fn responder_mensagem(
        &self,
        conversa_id: i64,
        citada: &Mensagem,
        texto: &str,
        anexos: Vec<AnexoLocal>,
        texto_depois: bool,
    ) -> Result<i64, ErroEnvio> {
        self.por_na_fila(conversa_id, texto, None, Some(citada), anexos, texto_depois, None)
            .await
    }

    /// A mensagem agendada para `visivel_em` (TODO 7.24, FC-514, ENV-13; W `enviarMensagem(quando)`;
    /// K `EnvioMensagens.enviar` com o `visivelEm`): o `texto` e os `anexos` vão como no
    /// [`enviar_com_anexos`](Self::enviar_com_anexos) (com a `citada`, como resposta a ela, 7.4),
    /// e o `PUT /mensagem` leva o `visivel_em` em ISO UTC ([`visivel_em_iso`]). A otimista já guarda
    /// o horário (a data da ordem é ele): a tela a tira do chat até a hora (a lista "Mensagens
    /// agendadas"). O intervalo (de 5 minutos a 1 ano) é de quem chama; a fila que só sai depois da
    /// hora leva o 400 do servidor, e a mensagem fica `falhou`, como no Kotlin. A resposta de
    /// postagem não se agenda (o servidor recusa: doc 01 §10.15).
    pub async fn agendar(
        &self,
        conversa_id: i64,
        citada: Option<&Mensagem>,
        texto: &str,
        anexos: Vec<AnexoLocal>,
        visivel_em: OffsetDateTime,
    ) -> Result<i64, ErroEnvio> {
        let id_local = self
            .por_na_fila_agendada(conversa_id, texto, None, citada, anexos, false, None, Some(visivel_em))
            .await?;
        tracing::info!(id_local, conversa_id, "a mensagem na fila é agendada");
        Ok(id_local)
    }

    /// O encaminhamento da mensagem `original` para a conversa `conversa_id` (TODO 7.9, FC-506,
    /// ENV-08; W `encaminharMensagemParaConversa`, K `EnvioMensagens.enviar` com a referência de
    /// encaminhamento): os conteúdos dela ([`conteudos_para_encaminhar`]: pela ordem, renumerados de
    /// 1 a n, sem o `local:`, sem a votação e sem o anexo de identificador inválido) vão como estão,
    /// os anexos pelo identificador (não sobem de novo), com a `mensagem_referencia {tipo: 2,
    /// origem_mensagem_id}`, pela fila (3.9). A otimista já mostra o "Encaminhado de" e a cópia,
    /// antes da rede. A original sem o id do servidor, ou sem nada que vá: [`ErroEnvio::Vazia`]. A
    /// permissão de uso é de quem chama (S28: o servidor só confere o `encaminhar`).
    pub async fn encaminhar_mensagem(&self, conversa_id: i64, original: &Mensagem) -> Result<i64, ErroEnvio> {
        let conteudos = conteudos_para_encaminhar(&original.conteudos);
        if original.id <= 0 || conteudos.is_empty() {
            return Err(ErroEnvio::Vazia);
        }
        let sessao = self.interno.sessao.atual().ok_or(ErroEnvio::SemSessao)?;
        let agora = self.interno.relogio.agora();
        let referencia_json = serde_json::to_string(&citacao_da_otimista(TipoReferencia::Encaminhamento, original))
            .map_err(|erro| tracing::warn!(%erro, "a citação da encaminhada não virou JSON"))
            .ok();
        let pacote = PacoteEnvio {
            corpo: EnviarMensagemRequisicao {
                conversa_id,
                conteudos: conteudos
                    .iter()
                    .map(|c| ConteudoEnvioDto {
                        ordem: c.ordem,
                        tipo: c.tipo.codigo(),
                        conteudo: Some(c.conteudo.clone()),
                    })
                    .collect(),
                mensagem_referencia: Some(ReferenciaEnvioDto {
                    tipo: TipoReferencia::Encaminhamento.codigo(),
                    origem_mensagem_id: original.id,
                }),
                ..EnviarMensagemRequisicao::default()
            },
            anexos: Vec::new(),
        };
        let payload_json = serde_json::to_string(&pacote).map_err(|erro| {
            tracing::error!(%erro, "o pacote do encaminhamento não virou JSON");
            ErroEnvio::Banco
        })?;
        let otimista = MensagemCompleta {
            mensagem: MensagemEntidade {
                // O id vem do banco, na transação (`por_na_fila`).
                id: 0,
                conversa_id,
                remetente_id: sessao.usuario_id,
                remetente: primeiro_nome(&sessao.nome),
                inserida: agora,
                visivel_em: None,
                excluida_em: None,
                data_efetiva: agora,
                referencia_json,
                recebida: false,
                visualizada: false,
                reproduzida: false,
                enviando: true,
                falhou: false,
                postagem_json: None,
                confirmacao_json: None,
                postagem_id: None,
                pastas: Vec::new(),
            },
            // O áudio leva a duração e a onda da original (ANX-10), como no Kotlin.
            conteudos: conteudos
                .into_iter()
                .map(|c| ConteudoEntidade {
                    mensagem_id: 0,
                    ordem: c.ordem,
                    tipo: c.tipo.codigo(),
                    conteudo: c.conteudo,
                    nome: c.nome,
                    extensao: c.extensao,
                    duracao: c.duracao,
                    intensidade: c.intensidade,
                    ..ConteudoEntidade::default()
                })
                .collect(),
            reacoes: Vec::new(),
        };
        let envio = EnvioPendenteEntidade {
            id_fila: 0,
            conversa_id,
            mensagem_id_local: 0,
            payload_json,
            tentativas: 0,
            criado_em: agora,
        };
        let id_local = no_banco(&self.interno.banco, "a encaminhada na fila", move |b| {
            b.por_na_fila(otimista, envio)
        })
        .await
        .ok_or(ErroEnvio::Banco)?;
        tracing::info!(
            id_local,
            conversa_id,
            origem = original.id,
            "na fila: mensagem encaminhada"
        );
        self.interno.acordar.notify_one();
        Ok(id_local)
    }

    /// O "Responder no privado" (TODO 7.22, FC-512, ENV-07; W `responderNoPrivado` e o
    /// `enviarMensagemComConteudos` com a referência `Encaminhada`; K `ChatViewModel.enviar` com a
    /// `ENCAMINHAMENTO`): a mensagem `original` do grupo vai para a direta `conversa_id` como
    /// encaminhada (`mensagem_referencia {tipo: 2, origem_mensagem_id}`), com os conteúdos dela
    /// primeiro ([`conteudos_para_encaminhar`]: renumerados de 1 a n, os anexos pelo identificador,
    /// sem subir de novo) e depois o comentário: o `texto` e os `anexos` novos, que sobem pela fila
    /// como os do [`enviar_com_anexos`](Self::enviar_com_anexos) (com `texto_depois`, os arquivos
    /// antes do texto, como a gravação e a foto da câmera). Pode ir sem texto e sem arquivo (W "a
    /// encaminhada pode ir sem texto"). A otimista já mostra o "Encaminhado de". A original sem o id
    /// do servidor, ou nada que vá (a original sem conteúdo que se copie e o comentário vazio):
    /// [`ErroEnvio::Vazia`]. A permissão de uso dos tipos copiados é de quem chama (S28).
    pub async fn responder_no_privado(
        &self,
        conversa_id: i64,
        original: &Mensagem,
        texto: &str,
        anexos: Vec<AnexoLocal>,
        texto_depois: bool,
    ) -> Result<i64, ErroEnvio> {
        let texto = texto.trim();
        let copiados = conteudos_para_encaminhar(&original.conteudos);
        if original.id <= 0 || (copiados.is_empty() && texto.is_empty() && anexos.is_empty()) {
            return Err(ErroEnvio::Vazia);
        }
        let sessao = self.interno.sessao.atual().ok_or(ErroEnvio::SemSessao)?;
        let agora = self.interno.relogio.agora();
        let (ordem_do_texto, primeira) = ordens_do_comentario(
            i32::try_from(copiados.len()).unwrap_or(i32::MAX),
            !texto.is_empty(),
            i32::try_from(anexos.len()).unwrap_or(i32::MAX),
            texto_depois,
        );
        let mut conteudos_do_corpo: Vec<ConteudoEnvioDto> = copiados
            .iter()
            .map(|c| ConteudoEnvioDto {
                ordem: c.ordem,
                tipo: c.tipo.codigo(),
                conteudo: Some(c.conteudo.clone()),
            })
            .collect();
        // O áudio copiado leva a duração e a onda da original (ANX-10), como no encaminhar.
        let mut conteudos: Vec<ConteudoEntidade> = copiados
            .into_iter()
            .map(|c| ConteudoEntidade {
                mensagem_id: 0,
                ordem: c.ordem,
                tipo: c.tipo.codigo(),
                conteudo: c.conteudo,
                nome: c.nome,
                extensao: c.extensao,
                duracao: c.duracao,
                intensidade: c.intensidade,
                ..ConteudoEntidade::default()
            })
            .collect();
        if !texto.is_empty() {
            conteudos_do_corpo.push(ConteudoEnvioDto {
                ordem: ordem_do_texto,
                tipo: TIPO_TEXTO,
                conteudo: Some(texto.to_owned()),
            });
            conteudos.push(ConteudoEntidade {
                mensagem_id: 0,
                ordem: ordem_do_texto,
                tipo: TIPO_TEXTO,
                conteudo: texto.to_owned(),
                ..ConteudoEntidade::default()
            });
        }
        let anexos: Vec<AnexoPendente> = anexos
            .into_iter()
            .zip(primeira..)
            .map(|(anexo, ordem)| AnexoPendente {
                ordem,
                caminho: anexo.caminho,
                nome: anexo.nome,
                tamanho: anexo.tamanho,
                tipo: anexo.tipo.codigo(),
                extensao: anexo.extensao,
                identificador: None,
            })
            .collect();
        conteudos.extend(anexos.iter().map(|anexo| ConteudoEntidade {
            mensagem_id: 0,
            ordem: anexo.ordem,
            tipo: anexo.tipo,
            conteudo: format!("{PREFIXO_LOCAL}{}", anexo.caminho.display()),
            nome: anexo.nome.clone(),
            extensao: anexo.extensao.clone(),
            ..ConteudoEntidade::default()
        }));
        conteudos.sort_by_key(|conteudo| conteudo.ordem);
        conteudos_do_corpo.sort_by_key(|conteudo| conteudo.ordem);
        let quantos_anexos = anexos.len();
        let referencia_json = serde_json::to_string(&citacao_da_otimista(TipoReferencia::Encaminhamento, original))
            .map_err(|erro| tracing::warn!(%erro, "a citação da resposta no privado não virou JSON"))
            .ok();
        let (pede_confirmacao, confirmacao_usuarios, confirmacao_json) = self.confirmacao_do_envio();
        let pacote = PacoteEnvio {
            corpo: EnviarMensagemRequisicao {
                conversa_id,
                conteudos: conteudos_do_corpo,
                mensagem_referencia: Some(ReferenciaEnvioDto {
                    tipo: TipoReferencia::Encaminhamento.codigo(),
                    origem_mensagem_id: original.id,
                }),
                pede_confirmacao,
                confirmacao_usuarios,
                ..EnviarMensagemRequisicao::default()
            },
            anexos,
        };
        let payload_json = serde_json::to_string(&pacote).map_err(|erro| {
            tracing::error!(%erro, "o pacote da resposta no privado não virou JSON");
            ErroEnvio::Banco
        })?;
        let otimista = MensagemCompleta {
            mensagem: MensagemEntidade {
                // O id vem do banco, na transação (`por_na_fila`).
                id: 0,
                conversa_id,
                remetente_id: sessao.usuario_id,
                remetente: primeiro_nome(&sessao.nome),
                inserida: agora,
                visivel_em: None,
                excluida_em: None,
                data_efetiva: agora,
                referencia_json,
                recebida: false,
                visualizada: false,
                reproduzida: false,
                enviando: true,
                falhou: false,
                postagem_json: None,
                confirmacao_json,
                postagem_id: None,
                pastas: Vec::new(),
            },
            conteudos,
            reacoes: Vec::new(),
        };
        let envio = EnvioPendenteEntidade {
            id_fila: 0,
            conversa_id,
            mensagem_id_local: 0,
            payload_json,
            tentativas: 0,
            criado_em: agora,
        };
        let id_local = no_banco(&self.interno.banco, "a resposta no privado na fila", move |b| {
            b.por_na_fila(otimista, envio)
        })
        .await
        .ok_or(ErroEnvio::Banco)?;
        tracing::info!(
            id_local,
            conversa_id,
            origem = original.id,
            anexos = quantos_anexos,
            "na fila: resposta no privado"
        );
        self.interno.acordar.notify_one();
        Ok(id_local)
    }

    /// A `figurinha` (`pacote/nome`; TODO 7.13, FC-509, ENV-04; W `enviarFigurinha`, o
    /// `enviarMensagemComConteudos('', [], null, figurinha)`; K `EnvioMensagens` com o conteúdo tipo
    /// 7): sozinha numa mensagem, o conteúdo tipo 7 na ordem 1, pela fila (3.9). Com a
    /// `postagem_id`, vai como resposta da postagem; senão, com a `citada`, como resposta a ela (W:
    /// "Figurinha vai sozinha, como no envio pelo seletor (ou como resposta)"). Só as do catálogo
    /// ([`conversa_modelo::figurinhas`]); o resto é [`ErroEnvio::Vazia`]. A permissão de uso
    /// (`figurinha`) é de quem chama.
    pub async fn enviar_figurinha(
        &self,
        conversa_id: i64,
        postagem_id: Option<i64>,
        citada: Option<&Mensagem>,
        figurinha: &str,
    ) -> Result<i64, ErroEnvio> {
        if conversa_modelo::figurinhas::figurinha(figurinha).is_none() {
            return Err(ErroEnvio::Vazia);
        }
        let sessao = self.interno.sessao.atual().ok_or(ErroEnvio::SemSessao)?;
        let agora = self.interno.relogio.agora();
        let tipo = TipoConteudo::Figurinha.codigo();
        // A resposta da postagem não leva a citação (uma faixa ou a outra, como no texto).
        let citada = citada.filter(|m| m.id > 0 && postagem_id.is_none());
        let referencia_json = citada.and_then(|m| {
            serde_json::to_string(&citacao_da_otimista(TipoReferencia::Resposta, m))
                .map_err(|erro| tracing::warn!(%erro, "a citação da figurinha não virou JSON"))
                .ok()
        });
        let (pede_confirmacao, confirmacao_usuarios, confirmacao_json) = self.confirmacao_do_envio();
        let pacote = PacoteEnvio {
            corpo: EnviarMensagemRequisicao {
                conversa_id,
                conteudos: vec![ConteudoEnvioDto {
                    ordem: 1,
                    tipo,
                    conteudo: Some(figurinha.to_owned()),
                }],
                postagem_id,
                mensagem_referencia: citada.map(|m| ReferenciaEnvioDto {
                    tipo: TipoReferencia::Resposta.codigo(),
                    origem_mensagem_id: m.id,
                }),
                pede_confirmacao,
                confirmacao_usuarios,
                ..EnviarMensagemRequisicao::default()
            },
            anexos: Vec::new(),
        };
        let payload_json = serde_json::to_string(&pacote).map_err(|erro| {
            tracing::error!(%erro, "o pacote da figurinha não virou JSON");
            ErroEnvio::Banco
        })?;
        let otimista = MensagemCompleta {
            mensagem: MensagemEntidade {
                // O id vem do banco, na transação (`por_na_fila`).
                id: 0,
                conversa_id,
                remetente_id: sessao.usuario_id,
                remetente: primeiro_nome(&sessao.nome),
                inserida: agora,
                visivel_em: None,
                excluida_em: None,
                data_efetiva: agora,
                referencia_json,
                recebida: false,
                visualizada: false,
                reproduzida: false,
                enviando: true,
                falhou: false,
                postagem_json: None,
                confirmacao_json,
                postagem_id,
                pastas: Vec::new(),
            },
            conteudos: vec![ConteudoEntidade {
                mensagem_id: 0,
                ordem: 1,
                tipo,
                conteudo: figurinha.to_owned(),
                ..ConteudoEntidade::default()
            }],
            reacoes: Vec::new(),
        };
        let envio = EnvioPendenteEntidade {
            id_fila: 0,
            conversa_id,
            mensagem_id_local: 0,
            payload_json,
            tentativas: 0,
            criado_em: agora,
        };
        let id_local = no_banco(&self.interno.banco, "a figurinha na fila", move |b| {
            b.por_na_fila(otimista, envio)
        })
        .await
        .ok_or(ErroEnvio::Banco)?;
        // Sem o identificador da figurinha: é conteúdo de mensagem.
        tracing::info!(id_local, conversa_id, "na fila: figurinha");
        self.interno.acordar.notify_one();
        Ok(id_local)
    }

    /// A fração enviada das mensagens com anexos, pelo id local (a barra da bolha).
    pub fn progresso(&self) -> watch::Receiver<ProgressoDosEnvios> {
        self.interno.progresso.assinar()
    }

    async fn por_o_texto(&self, conversa_id: i64, texto: &str, postagem_id: Option<i64>) -> Result<i64, ErroEnvio> {
        self.por_na_fila(conversa_id, texto, postagem_id, None, Vec::new(), false, None)
            .await
    }

    /// `texto_depois`: o texto vai depois dos arquivos (a legenda da câmera); senão, antes. Com a
    /// `citada`, a resposta a ela (7.4). Com a `postagem`, a mensagem vira uma postagem nova do grupo
    /// (7.20).
    #[allow(clippy::too_many_arguments, reason = "cada um é uma parte do pedido; todos privados")]
    async fn por_na_fila(
        &self,
        conversa_id: i64,
        texto: &str,
        postagem_id: Option<i64>,
        citada: Option<&Mensagem>,
        anexos: Vec<AnexoLocal>,
        texto_depois: bool,
        postagem: Option<PostagemEnvioDto>,
    ) -> Result<i64, ErroEnvio> {
        self.por_na_fila_agendada(
            conversa_id,
            texto,
            postagem_id,
            citada,
            anexos,
            texto_depois,
            postagem,
            None,
        )
        .await
    }

    /// O [`por_na_fila`](Self::por_na_fila) (com a postagem nova, 7.20) e o horário da agendada (7.24): o `visivel_em` vai no
    /// corpo e na otimista.
    #[allow(clippy::too_many_arguments, reason = "o mesmo envio, com o horário da agendada")]
    async fn por_na_fila_agendada(
        &self,
        conversa_id: i64,
        texto: &str,
        postagem_id: Option<i64>,
        citada: Option<&Mensagem>,
        anexos: Vec<AnexoLocal>,
        texto_depois: bool,
        postagem: Option<PostagemEnvioDto>,
        visivel_em: Option<OffsetDateTime>,
    ) -> Result<i64, ErroEnvio> {
        // O texto antes dos arquivos, ou depois (a legenda), numa ordem só.
        let texto = ParteDoEnvio::Texto(texto.to_owned());
        let arquivos = anexos.into_iter().map(ParteDoEnvio::Arquivo);
        let partes: Vec<ParteDoEnvio> = if texto_depois {
            arquivos.chain(std::iter::once(texto)).collect()
        } else {
            std::iter::once(texto).chain(arquivos).collect()
        };
        self.por_as_partes_na_fila(conversa_id, partes, postagem_id, citada, postagem, visivel_em)
            .await
    }

    /// A mensagem com as `partes` na ordem dada (o campo rico, ENV-21 e ENV-28; W `blocosDoDocumento`
    /// e o `enviarMensagemComConteudos` com os blocos): cada texto (sem os espaços das pontas; o
    /// vazio sai), cada arquivo e cada figurinha (só as do catálogo) é um conteúdo, com a `ordem` de
    /// 1 a n. Com a `postagem_id`, a resposta da postagem; com a `citada`, a resposta a ela (7.4);
    /// com o `titulo_da_postagem`, a postagem nova (7.20); com o `visivel_em`, a agendada (7.24).
    /// Nada que vá: [`ErroEnvio::Vazia`].
    pub async fn enviar_em_partes(
        &self,
        conversa_id: i64,
        partes: Vec<ParteDoEnvio>,
        postagem_id: Option<i64>,
        citada: Option<&Mensagem>,
        titulo_da_postagem_nova: Option<&str>,
        visivel_em: Option<OffsetDateTime>,
    ) -> Result<i64, ErroEnvio> {
        let postagem = titulo_da_postagem_nova.map(|titulo| PostagemEnvioDto {
            titulo: titulo_da_postagem(titulo),
        });
        self.por_as_partes_na_fila(conversa_id, partes, postagem_id, citada, postagem, visivel_em)
            .await
    }

    /// O [`por_na_fila_agendada`](Self::por_na_fila_agendada) com as partes já na ordem.
    async fn por_as_partes_na_fila(
        &self,
        conversa_id: i64,
        partes: Vec<ParteDoEnvio>,
        postagem_id: Option<i64>,
        citada: Option<&Mensagem>,
        postagem: Option<PostagemEnvioDto>,
        visivel_em: Option<OffsetDateTime>,
    ) -> Result<i64, ErroEnvio> {
        let partes: Vec<ParteDoEnvio> = partes
            .into_iter()
            .filter_map(|parte| match parte {
                ParteDoEnvio::Texto(texto) => {
                    let texto = texto.trim();
                    (!texto.is_empty()).then(|| ParteDoEnvio::Texto(texto.to_owned()))
                }
                ParteDoEnvio::Figurinha(id) => conversa_modelo::figurinhas::figurinha(&id)
                    .is_some()
                    .then_some(ParteDoEnvio::Figurinha(id)),
                arquivo @ ParteDoEnvio::Arquivo(_) => Some(arquivo),
            })
            .collect();
        if partes.is_empty() {
            return Err(ErroEnvio::Vazia);
        }
        let sessao = self.interno.sessao.atual().ok_or(ErroEnvio::SemSessao)?;
        let agora = self.interno.relogio.agora();
        let mut conteudos_do_corpo = Vec::new();
        let mut conteudos = Vec::new();
        let mut anexos: Vec<AnexoPendente> = Vec::new();
        for (parte, ordem) in partes.into_iter().zip(1..) {
            let (tipo, conteudo) = match parte {
                ParteDoEnvio::Texto(texto) => (TIPO_TEXTO, texto),
                ParteDoEnvio::Figurinha(id) => (TipoConteudo::Figurinha.codigo(), id),
                ParteDoEnvio::Arquivo(anexo) => {
                    anexos.push(AnexoPendente {
                        ordem,
                        caminho: anexo.caminho,
                        nome: anexo.nome,
                        tamanho: anexo.tamanho,
                        tipo: anexo.tipo.codigo(),
                        extensao: anexo.extensao,
                        identificador: None,
                    });
                    continue;
                }
            };
            conteudos_do_corpo.push(ConteudoEnvioDto {
                ordem,
                tipo,
                conteudo: Some(conteudo.clone()),
            });
            conteudos.push(ConteudoEntidade {
                mensagem_id: 0,
                ordem,
                tipo,
                conteudo,
                ..ConteudoEntidade::default()
            });
        }
        conteudos.extend(anexos.iter().map(|anexo| ConteudoEntidade {
            mensagem_id: 0,
            ordem: anexo.ordem,
            tipo: anexo.tipo,
            conteudo: format!("{PREFIXO_LOCAL}{}", anexo.caminho.display()),
            nome: anexo.nome.clone(),
            extensao: anexo.extensao.clone(),
            ..ConteudoEntidade::default()
        }));
        conteudos.sort_by_key(|conteudo| conteudo.ordem);
        let quantos_anexos = anexos.len();
        let citada = citada.filter(|m| m.id > 0);
        let referencia_json = citada.and_then(|m| {
            serde_json::to_string(&citacao_da_otimista(TipoReferencia::Resposta, m))
                .map_err(|erro| tracing::warn!(%erro, "a citação da otimista não virou JSON"))
                .ok()
        });
        // A postagem nova (7.20): a otimista já é o cartão, sem resposta (K `postagemJson` com o
        // `PostagemDto(titulo)`).
        let nova_postagem = postagem.is_some();
        let postagem_json = postagem.as_ref().and_then(|p| {
            let resumo = PostagemDto {
                titulo: p.titulo.clone(),
                respostas: 0,
                nao_lidas: 0,
                ultimas: Vec::new(),
            };
            serde_json::to_string(&resumo)
                .map_err(|erro| tracing::warn!(%erro, "a postagem da otimista não virou JSON"))
                .ok()
        });
        let (pede_confirmacao, confirmacao_usuarios, confirmacao_json) = self.confirmacao_do_envio();
        let pacote = PacoteEnvio {
            corpo: EnviarMensagemRequisicao {
                conversa_id,
                conteudos: conteudos_do_corpo,
                postagem,
                visivel_em: visivel_em.map(visivel_em_iso),
                postagem_id,
                mensagem_referencia: citada.map(|m| ReferenciaEnvioDto {
                    tipo: TipoReferencia::Resposta.codigo(),
                    origem_mensagem_id: m.id,
                }),
                pede_confirmacao,
                confirmacao_usuarios,
            },
            anexos,
        };
        let payload_json = serde_json::to_string(&pacote).map_err(|erro| {
            tracing::error!(%erro, "o pacote do envio não virou JSON");
            ErroEnvio::Banco
        })?;
        let otimista = MensagemCompleta {
            mensagem: MensagemEntidade {
                // O id vem do banco, na transação (`por_na_fila`).
                id: 0,
                conversa_id,
                remetente_id: sessao.usuario_id,
                // O servidor manda só o primeiro nome do remetente.
                remetente: primeiro_nome(&sessao.nome),
                inserida: agora,
                // A agendada (7.24) já fica na ordem do horário dela, fora do chat até lá.
                visivel_em,
                excluida_em: None,
                data_efetiva: visivel_em.unwrap_or(agora),
                referencia_json,
                recebida: false,
                visualizada: false,
                reproduzida: false,
                enviando: true,
                falhou: false,
                postagem_json,
                confirmacao_json,
                postagem_id,
                pastas: Vec::new(),
            },
            conteudos,
            reacoes: Vec::new(),
        };
        let envio = EnvioPendenteEntidade {
            id_fila: 0,
            conversa_id,
            mensagem_id_local: 0,
            payload_json,
            tentativas: 0,
            criado_em: agora,
        };
        let id_local = no_banco(&self.interno.banco, "a mensagem na fila", move |b| {
            b.por_na_fila(otimista, envio)
        })
        .await
        .ok_or(ErroEnvio::Banco)?;
        let origem = citada.map(|m| m.id);
        match (postagem_id, origem) {
            _ if nova_postagem => tracing::info!(
                id_local,
                conversa_id,
                anexos = quantos_anexos,
                citando = origem.is_some(),
                "na fila: postagem nova"
            ),
            (Some(postagem_id), _) => {
                tracing::info!(id_local, conversa_id, postagem_id, "na fila: resposta de postagem")
            }
            (None, Some(origem)) => tracing::info!(
                id_local,
                conversa_id,
                origem,
                anexos = quantos_anexos,
                "na fila: resposta a uma mensagem"
            ),
            (None, None) if quantos_anexos > 0 => {
                tracing::info!(
                    id_local,
                    conversa_id,
                    anexos = quantos_anexos,
                    "na fila: mensagem com anexos"
                );
            }
            (None, None) => tracing::info!(id_local, conversa_id, "na fila: mensagem de texto"),
        }
        self.interno.acordar.notify_one();
        Ok(id_local)
    }

    /// "Reenviar" numa mensagem que falhou: volta a sair, com as tentativas do zero.
    pub async fn reenviar(&self, id_local: i64) {
        tracing::info!(id_local, "reenviar a mensagem local (pedido da pessoa)");
        if no_banco(&self.interno.banco, "o reenviar", move |b| b.reenviar(id_local))
            .await
            .is_some()
        {
            self.interno.acordar.notify_one();
        }
    }

    /// "Apagar" numa mensagem que falhou (ela nunca chegou ao servidor): sai do chat e da fila.
    pub async fn descartar(&self, id_local: i64) {
        tracing::info!(id_local, "apagar a mensagem local que não foi (pedido da pessoa)");
        no_banco(&self.interno.banco, "o apagar da mensagem local", move |b| {
            b.descartar_envio(id_local)
        })
        .await;
    }

    /// A tarefa da fila, que vive com o núcleo. Só manda com a sessão de pé (o `usuario` posto
    /// pelo ciclo da sessão); acorda também quando ela começa e quando o socket conecta.
    pub(crate) fn iniciar(
        &self,
        rt: &Handle,
        usuario: watch::Receiver<Option<i64>>,
        conexao: watch::Receiver<EstadoConexao>,
    ) -> JoinHandle<()> {
        rt.spawn(self.clone().rodar(usuario, conexao))
    }

    async fn rodar(self, mut usuario: watch::Receiver<Option<i64>>, mut conexao: watch::Receiver<EstadoConexao>) {
        let mut espera: Option<Duration> = None;
        loop {
            let com_sessao = usuario.borrow_and_update().is_some();
            if com_sessao {
                espera = match self.processar_pendentes().await {
                    Passada::Concluida => None,
                    Passada::TentarDepois => Some(self.proxima_espera(espera)),
                };
            }
            let relogio = async {
                match espera {
                    Some(tempo) => tokio::time::sleep(tempo).await,
                    None => std::future::pending().await,
                }
            };
            tokio::select! {
                () = self.interno.acordar.notified() => {}
                mudou = usuario.changed() => {
                    if mudou.is_err() {
                        return;
                    }
                }
                () = ate_conectar(&mut conexao) => {
                    tracing::debug!("o socket conectou: a fila tenta de novo");
                }
                () = relogio => {}
            }
        }
    }

    fn proxima_espera(&self, atual: Option<Duration>) -> Duration {
        let config = &self.interno.config;
        atual
            .map_or(config.primeira_espera, |tempo| tempo.saturating_mul(2))
            .min(config.espera_maxima)
    }

    /// Manda tudo o que está na fila, na ordem. Para na primeira que precisa esperar: as de trás
    /// não passam na frente.
    ///
    /// A fila é da conta de quando a passada começou (a geração do banco, anotada antes de ler a
    /// fila). Se a conta sai no meio (o "Sair da conta" apaga o banco e passa à geração seguinte),
    /// a passada para ([`a_conta_saiu`](Self::a_conta_saiu)): nada do que volta do servidor grava
    /// na fila da conta seguinte, que pode ter as mesmas ids locais (a otimista é a menor id menos
    /// 1, e o banco vazio recomeça do -1), e a mensagem da conta que saiu não vai com o token da
    /// outra (TODO 3.24, registro `2026-11-15-07`).
    async fn processar_pendentes(&self) -> Passada {
        let banco = &self.interno.banco;
        let geracao = banco.geracao();
        let Some(fila) = no_banco(banco, "a fila de envio", Banco::envios_pendentes).await else {
            return Passada::TentarDepois;
        };
        if fila.is_empty() {
            return Passada::Concluida;
        }
        tracing::info!(pendentes = fila.len(), "mandando a fila de envio");
        let mut enviou = false;
        for pendente in fila {
            if self.a_conta_saiu(geracao) {
                return Passada::Concluida;
            }
            let id_local = pendente.mensagem_id_local;
            let Some(mensagem) = no_banco(banco, "a mensagem da fila", move |b| b.mensagem(id_local)).await else {
                return Passada::TentarDepois;
            };
            let Some(mut mensagem) = mensagem else {
                tracing::info!(id_local, "a mensagem local sumiu do banco: sai da fila");
                no_banco(banco, "a linha da fila sem mensagem", move |b| {
                    b.remover_envio(id_local)
                })
                .await;
                continue;
            };
            if mensagem.mensagem.falhou {
                tracing::debug!(id_local, "a mensagem local está como falhou: espera o \"Reenviar\"");
                continue;
            }
            let pacote = match serde_json::from_str::<PacoteEnvio>(&pendente.payload_json) {
                Ok(pacote) => pacote,
                Err(erro) => {
                    tracing::warn!(id_local, %erro, "a linha da fila não se lê: a mensagem fica como falhou");
                    self.marcar_falhou(id_local, geracao).await;
                    continue;
                }
            };
            let pacote = if pacote.falta_subir() {
                match self.subir_os_anexos(&pendente, &mut mensagem, pacote, geracao).await {
                    Ok(pacote) => pacote,
                    Err(decisao) => {
                        if let Some(passada) = self.depois_do_erro(&pendente, decisao, geracao).await {
                            return passada;
                        }
                        continue;
                    }
                }
            } else {
                pacote
            };
            // O arquivo grande leva minutos: a conta pode ter saído enquanto ele subia.
            if self.a_conta_saiu(geracao) {
                return Passada::Concluida;
            }
            let inicio = Instant::now();
            tracing::info!(
                id_local,
                conversa_id = pendente.conversa_id,
                tentativa = pendente.tentativas + 1,
                "enviando a mensagem local"
            );
            let resultado = self.interno.api.enviar_mensagem(&pacote.corpo_com_os_anexos()).await;
            let ms = inicio.elapsed().as_millis() as u64;
            match resultado {
                Ok(criada) => {
                    tracing::info!(id_local, id = criada.id, ms, "mensagem enviada");
                    match pacote.corpo.postagem_id {
                        Some(postagem_id) => self.trocar_a_resposta(&mensagem, postagem_id, geracao).await,
                        None => self.trocar_pela_real(&mensagem, &pacote, criada, geracao).await,
                    }
                    self.tirar_o_progresso(id_local);
                    enviou = true;
                }
                Err(erro) => {
                    tracing::warn!(id_local, ms, erro = %erro.para_registro(), "a mensagem não foi");
                    if let Some(passada) = self.depois_do_erro(&pendente, decidir(&erro), geracao).await {
                        return passada;
                    }
                }
            }
        }
        if enviou {
            // A lista das conversas: a última mensagem e a ordem. O servidor não manda o WS 2 a
            // quem enviou.
            if let Err(erro) = self.interno.conversas.atualizar().await {
                tracing::info!(erro = %erro.para_registro(), "a lista não atualizou depois do envio");
            }
        }
        Passada::Concluida
    }

    /// A conta da passada (a da `geracao`) saiu: a passada para, e a barra dos envios dela some (a
    /// otimista da conta seguinte pode ter a mesma id local).
    fn a_conta_saiu(&self, geracao: u64) -> bool {
        if self.interno.banco.geracao() == geracao {
            return false;
        }
        tracing::info!("a conta saiu no meio da fila de envio: a passada para");
        self.limpar_o_progresso();
        true
    }

    /// A barra de todos os envios some. O fim da sessão (`fim.rs`) chama logo depois de apagar o
    /// banco: o arquivo grande da conta que saiu ainda sobe por minutos até a passada ver que a
    /// conta saiu, e a otimista da conta seguinte pode ter a mesma id local.
    pub(crate) fn limpar_o_progresso(&self) {
        if !self.interno.progresso.atual().is_empty() {
            self.interno.progresso.alterar(BTreeMap::clear);
        }
    }

    /// O que a passada faz depois do erro da mensagem (ou de um anexo dela): `Some`, para a fila
    /// aqui (as de trás não passam na frente); `None`, segue para a próxima. O erro que voltou
    /// depois de a conta sair não conta nem marca nada: a passada para.
    async fn depois_do_erro(
        &self,
        pendente: &EnvioPendenteEntidade,
        decisao: Decisao,
        geracao: u64,
    ) -> Option<Passada> {
        let id_local = pendente.mensagem_id_local;
        if self.a_conta_saiu(geracao) {
            return Some(Passada::Concluida);
        }
        match decisao {
            Decisao::Esperar => Some(Passada::TentarDepois),
            Decisao::Parar => Some(Passada::Concluida),
            Decisao::Contar => {
                if self.contar_falha(pendente, geracao).await {
                    self.tirar_o_progresso(id_local);
                    None
                } else {
                    Some(Passada::TentarDepois)
                }
            }
            Decisao::Desistir { motivo } => {
                tracing::warn!(id_local, "o servidor recusou a mensagem: ela fica como falhou");
                self.marcar_falhou(id_local, geracao).await;
                self.tirar_o_progresso(id_local);
                if let Some(motivo) = motivo {
                    self.interno.recusas.enviar(RecusaEnvio {
                        conversa_id: pendente.conversa_id,
                        motivo,
                    });
                }
                None
            }
        }
    }

    /// Sobe os arquivos da mensagem que ainda não subiram, um de cada vez, na ordem. O
    /// identificador de cada um vai para a fila assim que ele sobe (a tentativa seguinte não manda
    /// de novo), só se a conta ainda é a da `geracao`; senão, a passada para. O primeiro que não vai
    /// para tudo: a mensagem inteira segue a [`Decisao`] dele. A barra só anda com a conta de pé. A
    /// duração e a onda medidas dos áudios vão também à `otimista` (a troca pela real as leva).
    async fn subir_os_anexos(
        &self,
        pendente: &EnvioPendenteEntidade,
        otimista: &mut MensagemCompleta,
        mut pacote: PacoteEnvio,
        geracao: u64,
    ) -> Result<PacoteEnvio, Decisao> {
        let id_local = pendente.mensagem_id_local;
        let total = pacote.anexos.iter().map(|a| a.tamanho).sum::<u64>().max(1);
        let mut prontos: u64 = pacote
            .anexos
            .iter()
            .filter(|a| a.identificador.is_some())
            .map(|a| a.tamanho)
            .sum();
        publicar_o_progresso(&self.interno.progresso, id_local, prontos, total);
        for indice in 0..pacote.anexos.len() {
            if pacote.anexos[indice].identificador.is_some() {
                continue;
            }
            let anexo = pacote.anexos[indice].como_local();
            let ordem = pacote.anexos[indice].ordem;
            let progresso: ProgressoDoEnvio = {
                let estado = Arc::clone(&self.interno.progresso);
                let banco = Arc::clone(&self.interno.banco);
                let antes = prontos;
                Arc::new(move |bytes| {
                    if banco.geracao() == geracao {
                        publicar_o_progresso(&estado, id_local, antes + bytes, total);
                    }
                })
            };
            let audio = self.dados_do_audio(id_local, &anexo, ordem, otimista, geracao).await;
            // A medida leva um tempo fora do runtime: se a conta saiu no meio, o arquivo dela não
            // sobe com a sessão da seguinte.
            if self.interno.banco.geracao() != geracao {
                return Err(Decisao::Parar);
            }
            match self.interno.anexos.enviar(&anexo, audio.as_ref(), progresso).await {
                Ok(enviado) => {
                    prontos += anexo.tamanho;
                    pacote.anexos[indice].identificador = Some(enviado.identificador);
                    let Ok(payload_json) = serde_json::to_string(&pacote) else {
                        tracing::error!(id_local, "o pacote do envio não virou JSON");
                        return Err(Decisao::Desistir { motivo: None });
                    };
                    // Sem a gravação, o anexo sobe de novo na próxima tentativa (o servidor já o tem:
                    // só o SHA-256 e o `PUT /anexo`). Da conta que saiu, nada grava, e a passada para.
                    let gravacao =
                        no_banco_da_conta(&self.interno.banco, geracao, "o anexo enviado na fila", move |b| {
                            b.atualizar_payload(id_local, &payload_json)
                        })
                        .await;
                    if gravacao == Gravacao::DeOutraConta {
                        return Err(Decisao::Parar);
                    }
                }
                Err(erro) => {
                    tracing::warn!(id_local, ordem, erro = %erro.para_registro(), "o anexo da mensagem não subiu");
                    return Err(decidir_o_anexo(&erro));
                }
            }
        }
        Ok(pacote)
    }

    /// A duração e a onda do áudio `anexo` (tipos 4 e 5) para o `PUT /anexo` (K `subirAnexos`):
    /// as que a `otimista` já tem (medidas numa tentativa anterior), ou medidas agora
    /// ([`AnexosRepositorio::medir_o_audio`]) e gravadas nela, para a bolha mostrar antes de o
    /// servidor responder, só se a conta ainda é a da `geracao` (a da seguinte pode ter a mesma id
    /// local). `None`: o que não é áudio, ou o que não deu para medir.
    async fn dados_do_audio(
        &self,
        id_local: i64,
        anexo: &AnexoLocal,
        ordem: i32,
        otimista: &mut MensagemCompleta,
        geracao: u64,
    ) -> Option<DadosDoAudio> {
        if !anexo.tipo.eh_audio() {
            return None;
        }
        let conteudo = otimista.conteudos.iter_mut().find(|c| c.ordem == ordem);
        if let Some(c) = &conteudo
            && c.duracao.is_some()
        {
            return Some(DadosDoAudio {
                duracao: c.duracao,
                intensidade: c.intensidade.clone().filter(|i| !i.is_empty()),
            });
        }
        let Some(DadosDoAudio {
            duracao: Some(duracao),
            intensidade,
        }) = self.interno.anexos.medir_o_audio(anexo).await
        else {
            tracing::info!(id_local, ordem, "o áudio vai sem a duração e a onda");
            return None;
        };
        let intensidade = intensidade.filter(|i| !i.is_empty());
        if let Some(c) = conteudo {
            c.duracao = Some(duracao);
            c.intensidade.clone_from(&intensidade);
        }
        let barras = intensidade.clone().unwrap_or_default();
        no_banco_da_conta(
            &self.interno.banco,
            geracao,
            "a duração e a onda do áudio",
            move |b| b.gravar_dados_audio(id_local, ordem, duracao, &barras),
        )
        .await;
        Some(DadosDoAudio {
            duracao: Some(duracao),
            intensidade,
        })
    }

    fn tirar_o_progresso(&self, id_local: i64) {
        if self.interno.progresso.atual().contains_key(&id_local) {
            self.interno.progresso.alterar(|mapa| {
                mapa.remove(&id_local);
            });
        }
    }

    /// Conta uma falha do servidor; na [`MAX_TENTATIVAS`]ª, desiste (marca `falhou`) e devolve
    /// `true`. Só na fila da conta da `geracao`.
    async fn contar_falha(&self, pendente: &EnvioPendenteEntidade, geracao: u64) -> bool {
        let id_local = pendente.mensagem_id_local;
        no_banco_da_conta(&self.interno.banco, geracao, "a tentativa do envio", move |b| {
            b.contar_tentativa(id_local)
        })
        .await;
        let falhas = pendente.tentativas + 1;
        if falhas < MAX_TENTATIVAS {
            tracing::info!(id_local, falhas, maximo = MAX_TENTATIVAS, "tenta de novo depois");
            return false;
        }
        tracing::warn!(id_local, falhas, "a mensagem local desistiu: fica como falhou");
        self.marcar_falhou(id_local, geracao).await;
        true
    }

    /// A otimista `id_local` fica como falhou, só na conta da `geracao` (a da conta seguinte pode
    /// ter a mesma id).
    async fn marcar_falhou(&self, id_local: i64, geracao: u64) {
        no_banco_da_conta(&self.interno.banco, geracao, "a marca de falhou", move |b| {
            b.marcar_envio(id_local, false, true)
        })
        .await;
    }

    /// Troca a otimista pela real: a do `GET /mensagens` pelo id (sem prévias nem seguintes, só
    /// ela); sem ela, a otimista com o id e a data do servidor. A troca só grava se a conta é a
    /// mesma de quando o envio saiu. Com o id ≤ 0 na resposta, a otimista só sai.
    async fn trocar_pela_real(
        &self,
        otimista: &MensagemCompleta,
        pacote: &PacoteEnvio,
        criada: MensagemCriadaDto,
        geracao: u64,
    ) {
        let id_local = otimista.mensagem.id;
        if criada.id <= 0 {
            // O id ≤ 0 é a marca da otimista: gravada com ele, a real passaria por uma ainda saindo
            // (o `local:` abriria o arquivo do computador) e trocaria a otimista de mesmo id. A
            // mensagem está no servidor: a otimista sai, com a linha da fila (não sai de novo), e a
            // real vem na próxima leitura da conversa.
            tracing::warn!(
                id_local,
                id = criada.id,
                "o servidor aceitou a mensagem com o id ≤ 0: a otimista sai, e a real vem com a conversa"
            );
            no_banco_da_conta(&self.interno.banco, geracao, "a otimista sem o id real", move |b| {
                b.descartar_envio(id_local)
            })
            .await;
            return;
        }
        let conversa_id = otimista.mensagem.conversa_id;
        let do_servidor = match self.interno.api.mensagens(conversa_id, criada.id, 0, 0).await {
            Ok(lista) => lista
                .into_iter()
                .find(|m| m.id == criada.id)
                .and_then(mensagem_para_entidade),
            Err(erro) => {
                tracing::info!(id = criada.id, erro = %erro.para_registro(), "a real não veio: fica a otimista com o id real");
                None
            }
        };
        let real = do_servidor.unwrap_or_else(|| com_o_id_real(otimista, &pacote.anexos, &criada));
        if let Gravacao::Falhou = no_banco_da_conta(&self.interno.banco, geracao, "a troca pela real", move |b| {
            b.trocar_pela_real(id_local, &real)
        })
        .await
        {
            tracing::error!(
                id_local,
                id = criada.id,
                "a troca pela real falhou: a mensagem pode sair de novo"
            );
        }
    }

    /// A resposta de postagem foi aceita: ela não entra no fluxo. A postagem é relida (o
    /// `GET /mensagens` pelo id dela traz o resumo, com as últimas respostas), e a otimista sai
    /// junto, numa transação só (K `trocarPelaReal`). Sem a postagem (a rede, ou ela sumiu), a
    /// otimista sai do mesmo jeito: a resposta está no servidor, e a postagem relida depois (a
    /// abertura do chat, a volta do socket) a traz.
    async fn trocar_a_resposta(&self, otimista: &MensagemCompleta, postagem_id: i64, geracao: u64) {
        let conversa_id = otimista.mensagem.conversa_id;
        let postagem = match self.interno.api.mensagens(conversa_id, postagem_id, 0, 0).await {
            Ok(lista) => lista
                .into_iter()
                .find(|m| m.id == postagem_id && m.conversa_id == conversa_id)
                .and_then(mensagem_para_entidade),
            Err(erro) => {
                tracing::info!(postagem_id, erro = %erro.para_registro(), "a postagem não foi relida depois da resposta");
                None
            }
        };
        let id_local = otimista.mensagem.id;
        if let Gravacao::Falhou = no_banco_da_conta(&self.interno.banco, geracao, "a troca da resposta", move |b| {
            b.trocar_a_resposta(id_local, postagem.as_ref())
        })
        .await
        {
            tracing::error!(
                id_local,
                postagem_id,
                "a troca da resposta falhou: a resposta pode sair de novo"
            );
        }
    }
}

/// Põe a fração `prontos / total` da mensagem `id_local`, em passos de 1%: só avisa quem assina
/// quando o passo muda (o arquivo grande manda milhares de pedaços).
fn publicar_o_progresso(estado: &Estado<ProgressoDosEnvios>, id_local: i64, prontos: u64, total: u64) {
    let fracao = ((prontos.min(total) as f64 / total as f64) * 100.0).floor() as f32 / 100.0;
    if estado.atual().get(&id_local) != Some(&fracao) {
        estado.alterar(|mapa| {
            mapa.insert(id_local, fracao);
        });
    }
}

/// A otimista com o id e as datas do servidor, quando a real não veio: os arquivos ganham o
/// identificador no lugar do `local:` (o `anexos` do pacote, pela ordem).
fn com_o_id_real(
    otimista: &MensagemCompleta,
    anexos: &[AnexoPendente],
    criada: &MensagemCriadaDto,
) -> MensagemCompleta {
    let mut real = otimista.clone();
    for conteudo in &mut real.conteudos {
        if let Some(identificador) = anexos
            .iter()
            .find(|a| a.ordem == conteudo.ordem)
            .and_then(|a| a.identificador.as_ref())
        {
            conteudo.conteudo = identificador.clone();
        }
    }
    let inserida = criada.inserida.unwrap_or(real.mensagem.inserida);
    real.mensagem.id = criada.id;
    real.mensagem.inserida = inserida;
    real.mensagem.visivel_em = criada.visivel_em;
    real.mensagem.data_efetiva = criada.visivel_em.unwrap_or(inserida);
    real.mensagem.enviando = false;
    real.mensagem.falhou = false;
    for conteudo in &mut real.conteudos {
        conteudo.mensagem_id = criada.id;
    }
    for reacao in &mut real.reacoes {
        reacao.mensagem_id = criada.id;
    }
    real
}

/// O primeiro nome, como o servidor manda o `remetente`.
fn primeiro_nome(nome: &str) -> String {
    nome.split_whitespace().next().unwrap_or_default().to_owned()
}

/// As ordens do comentário da resposta no privado (7.22), depois dos `copiados` conteúdos da
/// original (1..n): a do texto (0 sem texto) e a do primeiro dos `anexos`. O texto vem antes dos
/// arquivos; com `texto_depois` (a gravação e a foto da câmera), depois deles.
fn ordens_do_comentario(copiados: i32, com_texto: bool, anexos: i32, texto_depois: bool) -> (i32, i32) {
    let proxima = copiados.saturating_add(1);
    match (com_texto, texto_depois) {
        (false, _) => (0, proxima),
        (true, false) => (proxima, proxima.saturating_add(1)),
        (true, true) => (proxima.saturating_add(anexos), proxima),
    }
}

/// Espera o socket passar a conectado (uma vez por conexão). Sem o socket, espera para sempre.
async fn ate_conectar(conexao: &mut watch::Receiver<EstadoConexao>) {
    loop {
        if conexao.changed().await.is_err() {
            std::future::pending::<()>().await;
        }
        if *conexao.borrow_and_update() == EstadoConexao::Conectado {
            return;
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_o_servidor_alcancado_conta_tentativa_e_o_4xx_desiste() {
        let sem_rede = ErroApi::SemConexao {
            motivo: "recusada".into(),
        };
        assert_eq!(decidir(&sem_rede), Decisao::Esperar);
        assert_eq!(decidir(&ErroApi::ServidorNaoConfigurado), Decisao::Esperar);
        assert_eq!(decidir(&ErroApi::SessaoExpirada { detalhe: None }), Decisao::Parar);
        assert_eq!(
            decidir(&ErroApi::ServidorIndisponivel { status: Some(502) }),
            Decisao::Contar
        );
        assert_eq!(decidir(&ErroApi::MuitasTentativas), Decisao::Contar);
        let erro_500 = ErroApi::Servidor {
            status: 500,
            detalhe: "erro no banco".into(),
        };
        assert_eq!(decidir(&erro_500), Decisao::Contar);
        let recusa = ErroApi::Servidor {
            status: 403,
            detalhe: "Você não tem permissão para: usar emojis.".into(),
        };
        assert_eq!(
            decidir(&recusa),
            Decisao::Desistir {
                motivo: Some("Você não tem permissão para: usar emojis.".into())
            }
        );
        // O 400 não manda motivo (é erro do app), e o texto técnico do 403 também não.
        let invalido = ErroApi::Servidor {
            status: 400,
            detalhe: "Tipo de referência inválido!".into(),
        };
        assert_eq!(decidir(&invalido), Decisao::Desistir { motivo: None });
        let tecnico = ErroApi::Servidor {
            status: 403,
            detalhe: "Campo \"conteudos\" inválido".into(),
        };
        assert_eq!(decidir(&tecnico), Decisao::Desistir { motivo: None });
        // A resposta 2xx que não se lê: o servidor gravou, e repetir duplicaria.
        let ilegivel = ErroApi::RespostaInvalida { motivo: "json".into() };
        assert_eq!(decidir(&ilegivel), Decisao::Desistir { motivo: None });
    }

    #[test]
    fn o_remetente_da_otimista_e_o_primeiro_nome() {
        assert_eq!(primeiro_nome("  Ana Maria Souza "), "Ana");
        assert_eq!(primeiro_nome("Bruno"), "Bruno");
        assert_eq!(primeiro_nome(""), "");
    }

    #[test]
    fn o_comentario_da_resposta_no_privado_vem_depois_dos_conteudos_da_original() {
        // Dois copiados: o texto no 3 e os arquivos do 4 em diante.
        assert_eq!(ordens_do_comentario(2, true, 2, false), (3, 4));
        // Sem texto, os arquivos logo depois dos copiados.
        assert_eq!(ordens_do_comentario(2, false, 1, false), (0, 3));
        // A gravação e a foto da câmera: os arquivos primeiro e a legenda depois deles.
        assert_eq!(ordens_do_comentario(2, true, 1, true), (4, 3));
        // A original sem nada que se copie (a votação): o comentário começa no 1.
        assert_eq!(ordens_do_comentario(0, true, 0, false), (1, 2));
    }

    #[test]
    fn o_pacote_na_fila_volta_igual() {
        let pacote = PacoteEnvio {
            corpo: EnviarMensagemRequisicao {
                conversa_id: 42,
                conteudos: vec![ConteudoEnvioDto {
                    ordem: 1,
                    tipo: TIPO_TEXTO,
                    conteudo: Some("oi".into()),
                }],
                ..EnviarMensagemRequisicao::default()
            },
            anexos: Vec::new(),
        };
        let json = serde_json::to_string(&pacote).expect("json");
        assert_eq!(
            json,
            r#"{"corpo":{"conversa_id":42,"conteudos":[{"ordem":1,"tipo":1,"conteudo":"oi"}]}}"#
        );
        assert_eq!(serde_json::from_str::<PacoteEnvio>(&json).expect("lê"), pacote);
    }

    fn anexo(ordem: i32, identificador: Option<&str>) -> AnexoPendente {
        AnexoPendente {
            ordem,
            caminho: PathBuf::from(format!("C:\\fotos\\{ordem}.png")),
            nome: format!("{ordem}.png"),
            tamanho: 10,
            tipo: 2,
            extensao: "png".into(),
            identificador: identificador.map(str::to_owned),
        }
    }

    #[test]
    fn os_anexos_vao_na_fila_e_no_corpo_pela_ordem_depois_de_subir() {
        let pacote = PacoteEnvio {
            corpo: EnviarMensagemRequisicao {
                conversa_id: 42,
                conteudos: vec![ConteudoEnvioDto {
                    ordem: 1,
                    tipo: TIPO_TEXTO,
                    conteudo: Some("veja".into()),
                }],
                ..EnviarMensagemRequisicao::default()
            },
            anexos: vec![anexo(3, Some("bb")), anexo(2, Some("aa"))],
        };
        // A linha da fila de antes da 4.2 (sem `anexos`) ainda se lê.
        let antigo = r#"{"corpo":{"conversa_id":42,"conteudos":[{"ordem":1,"tipo":1,"conteudo":"oi"}]}}"#;
        assert!(
            serde_json::from_str::<PacoteEnvio>(antigo)
                .expect("lê")
                .anexos
                .is_empty()
        );
        let json = serde_json::to_string(&pacote).expect("json");
        assert!(json.contains(r#""identificador":"aa""#), "{json}");
        assert_eq!(serde_json::from_str::<PacoteEnvio>(&json).expect("lê"), pacote);
        assert!(!pacote.falta_subir());
        let corpo = pacote.corpo_com_os_anexos();
        let ordem: Vec<(i32, i32, Option<&str>)> = corpo
            .conteudos
            .iter()
            .map(|c| (c.ordem, c.tipo, c.conteudo.as_deref()))
            .collect();
        assert_eq!(
            ordem,
            vec![(1, 1, Some("veja")), (2, 2, Some("aa")), (3, 2, Some("bb"))]
        );
        // O que não subiu não vai no corpo, e a fila sabe que falta.
        let faltando = PacoteEnvio {
            anexos: vec![anexo(2, None)],
            ..pacote
        };
        assert!(faltando.falta_subir());
        assert_eq!(faltando.corpo_com_os_anexos().conteudos.len(), 1);
    }

    #[test]
    fn o_anexo_que_nao_sobe_desiste_ou_tenta_de_novo() {
        for definitivo in [
            ErroAnexo::MuitoGrande,
            ErroAnexo::Arquivo("sumiu".into()),
            ErroAnexo::SemComoReenviar,
        ] {
            assert_eq!(
                decidir_o_anexo(&definitivo),
                Decisao::Desistir { motivo: None },
                "{definitivo:?}"
            );
        }
        assert_eq!(decidir_o_anexo(&ErroAnexo::Pendente), Decisao::Contar);
        assert_eq!(decidir_o_anexo(&ErroAnexo::UrlRecusada), Decisao::Contar);
        let sem_rede = ErroAnexo::Api(ErroApi::SemConexao { motivo: "caiu".into() });
        assert_eq!(decidir_o_anexo(&sem_rede), Decisao::Esperar);
    }

    #[test]
    fn o_progresso_anda_de_1_em_1_por_cento() {
        let estado = Estado::new(ProgressoDosEnvios::new());
        let mut assinado = estado.assinar();
        publicar_o_progresso(&estado, -1, 0, 1000);
        assert!(assinado.has_changed().expect("vivo"));
        assinado.borrow_and_update();
        publicar_o_progresso(&estado, -1, 5, 1000);
        assert!(!assinado.has_changed().expect("vivo"), "0,5% ainda é 0%");
        publicar_o_progresso(&estado, -1, 333, 1000);
        assert_eq!(assinado.borrow_and_update().get(&-1), Some(&0.33));
        publicar_o_progresso(&estado, -1, 2000, 1000);
        assert_eq!(estado.atual().get(&-1), Some(&1.0));
    }

    #[test]
    fn a_otimista_sem_a_real_troca_o_local_pelo_identificador() {
        let agora = time::OffsetDateTime::UNIX_EPOCH;
        let otimista = MensagemCompleta {
            mensagem: MensagemEntidade {
                id: -3,
                conversa_id: 42,
                remetente_id: 7,
                remetente: "Ana".into(),
                inserida: agora,
                visivel_em: None,
                excluida_em: None,
                data_efetiva: agora,
                referencia_json: None,
                recebida: false,
                visualizada: false,
                reproduzida: false,
                enviando: true,
                falhou: false,
                postagem_json: None,
                confirmacao_json: None,
                postagem_id: None,
                pastas: Vec::new(),
            },
            conteudos: vec![
                ConteudoEntidade {
                    ordem: 1,
                    tipo: TIPO_TEXTO,
                    conteudo: "veja".into(),
                    ..ConteudoEntidade::default()
                },
                ConteudoEntidade {
                    ordem: 2,
                    tipo: 2,
                    conteudo: "local:C:\\fotos\\2.png".into(),
                    ..ConteudoEntidade::default()
                },
            ],
            reacoes: Vec::new(),
        };
        let criada = MensagemCriadaDto {
            id: 101,
            usuario_id: Some(7),
            conversa_id: 42,
            inserida: None,
            visivel_em: None,
        };
        let real = com_o_id_real(&otimista, &[anexo(2, Some("aa"))], &criada);
        let conteudos: Vec<(i64, &str)> = real
            .conteudos
            .iter()
            .map(|c| (c.mensagem_id, c.conteudo.as_str()))
            .collect();
        assert_eq!(conteudos, vec![(101, "veja"), (101, "aa")]);
    }
}
