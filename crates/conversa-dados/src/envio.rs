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

use std::sync::Arc;
use std::time::{Duration, Instant};

use conversa_banco::{Banco, ConteudoEntidade, EnvioPendenteEntidade, MensagemCompleta, MensagemEntidade};
use conversa_modelo::Relogio;
use conversa_rede::dto::{ConteudoEnvioDto, EnviarMensagemRequisicao, MensagemCriadaDto};
use conversa_rede::{ConversaApi, ErroApi, EstadoConexao};
use serde::{Deserialize, Serialize};
use tokio::runtime::Handle;
use tokio::sync::{Notify, broadcast, watch};
use tokio::task::JoinHandle;

use crate::Eventos;
use crate::conversas::ConversasRepositorio;
use crate::mapeadores::mensagem_para_entidade;
use crate::no_banco::{Gravacao, no_banco, no_banco_da_conta};
use crate::sessao::SessaoRepositorio;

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

/// O que fica em `envio_pendente.payloadJson`: o corpo do `PUT /mensagem`. Os anexos (Etapa 4)
/// entram aqui, com o `serde(default)`, sem estragar o que já estiver na fila.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PacoteEnvio {
    pub corpo: EnviarMensagemRequisicao,
}

/// O servidor recusou a mensagem com um motivo para a pessoa (o 403 "Você não tem permissão
/// para: …", GER-09), na conversa `conversa_id`: a bolha fica "falhou", e a tela mostra o motivo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecusaEnvio {
    pub conversa_id: i64,
    pub motivo: String,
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

/// O envio de mensagens: a fila no banco e a tarefa que a manda. Clonar é barato (o mesmo envio).
#[derive(Clone)]
pub struct EnvioMensagens {
    interno: Arc<Interno>,
}

struct Interno {
    api: ConversaApi,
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
        banco: Arc<Banco>,
        sessao: SessaoRepositorio,
        conversas: ConversasRepositorio,
        relogio: Arc<dyn Relogio>,
        config: ConfigDoEnvio,
    ) -> Self {
        Self {
            interno: Arc::new(Interno {
                api,
                banco,
                sessao,
                conversas,
                relogio,
                config,
                acordar: Notify::new(),
                recusas: Eventos::new(),
            }),
        }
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

    async fn por_o_texto(&self, conversa_id: i64, texto: &str, postagem_id: Option<i64>) -> Result<i64, ErroEnvio> {
        let texto = texto.trim();
        if texto.is_empty() {
            return Err(ErroEnvio::Vazia);
        }
        let sessao = self.interno.sessao.atual().ok_or(ErroEnvio::SemSessao)?;
        let agora = self.interno.relogio.agora();
        let pacote = PacoteEnvio {
            corpo: EnviarMensagemRequisicao {
                conversa_id,
                conteudos: vec![ConteudoEnvioDto {
                    ordem: 1,
                    tipo: TIPO_TEXTO,
                    conteudo: Some(texto.to_owned()),
                }],
                postagem_id,
                ..EnviarMensagemRequisicao::default()
            },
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
                postagem_id,
                pastas: Vec::new(),
            },
            conteudos: vec![ConteudoEntidade {
                mensagem_id: 0,
                ordem: 1,
                tipo: TIPO_TEXTO,
                conteudo: texto.to_owned(),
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
        let id_local = no_banco(&self.interno.banco, "a mensagem na fila", move |b| {
            b.por_na_fila(otimista, envio)
        })
        .await
        .ok_or(ErroEnvio::Banco)?;
        match postagem_id {
            Some(postagem_id) => tracing::info!(id_local, conversa_id, postagem_id, "na fila: resposta de postagem"),
            None => tracing::info!(id_local, conversa_id, "na fila: mensagem de texto"),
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
    async fn processar_pendentes(&self) -> Passada {
        let banco = &self.interno.banco;
        let Some(fila) = no_banco(banco, "a fila de envio", Banco::envios_pendentes).await else {
            return Passada::TentarDepois;
        };
        if fila.is_empty() {
            return Passada::Concluida;
        }
        tracing::info!(pendentes = fila.len(), "mandando a fila de envio");
        let mut enviou = false;
        for pendente in fila {
            let id_local = pendente.mensagem_id_local;
            let Some(mensagem) = no_banco(banco, "a mensagem da fila", move |b| b.mensagem(id_local)).await else {
                return Passada::TentarDepois;
            };
            let Some(mensagem) = mensagem else {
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
                    self.marcar_falhou(id_local).await;
                    continue;
                }
            };
            let geracao = banco.geracao();
            let inicio = Instant::now();
            tracing::info!(
                id_local,
                conversa_id = pendente.conversa_id,
                tentativa = pendente.tentativas + 1,
                "enviando a mensagem local"
            );
            let resultado = self.interno.api.enviar_mensagem(&pacote.corpo).await;
            let ms = inicio.elapsed().as_millis() as u64;
            match resultado {
                Ok(criada) => {
                    tracing::info!(id_local, id = criada.id, ms, "mensagem enviada");
                    match pacote.corpo.postagem_id {
                        Some(postagem_id) => self.trocar_a_resposta(&mensagem, postagem_id, geracao).await,
                        None => self.trocar_pela_real(&mensagem, criada, geracao).await,
                    }
                    enviou = true;
                }
                Err(erro) => {
                    tracing::warn!(id_local, ms, erro = %erro.para_registro(), "a mensagem não foi");
                    match decidir(&erro) {
                        Decisao::Esperar => return Passada::TentarDepois,
                        Decisao::Parar => return Passada::Concluida,
                        Decisao::Contar => {
                            if !self.contar_falha(&pendente).await {
                                return Passada::TentarDepois;
                            }
                        }
                        Decisao::Desistir { motivo } => {
                            tracing::warn!(id_local, "o servidor recusou a mensagem: ela fica como falhou");
                            self.marcar_falhou(id_local).await;
                            if let Some(motivo) = motivo {
                                self.interno.recusas.enviar(RecusaEnvio {
                                    conversa_id: pendente.conversa_id,
                                    motivo,
                                });
                            }
                        }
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

    /// Conta uma falha do servidor; na [`MAX_TENTATIVAS`]ª, desiste (marca `falhou`) e devolve
    /// `true`.
    async fn contar_falha(&self, pendente: &EnvioPendenteEntidade) -> bool {
        let id_local = pendente.mensagem_id_local;
        no_banco(&self.interno.banco, "a tentativa do envio", move |b| {
            b.contar_tentativa(id_local)
        })
        .await;
        let falhas = pendente.tentativas + 1;
        if falhas < MAX_TENTATIVAS {
            tracing::info!(id_local, falhas, maximo = MAX_TENTATIVAS, "tenta de novo depois");
            return false;
        }
        tracing::warn!(id_local, falhas, "a mensagem local desistiu: fica como falhou");
        self.marcar_falhou(id_local).await;
        true
    }

    async fn marcar_falhou(&self, id_local: i64) {
        no_banco(&self.interno.banco, "a marca de falhou", move |b| {
            b.marcar_envio(id_local, false, true)
        })
        .await;
    }

    /// Troca a otimista pela real: a do `GET /mensagens` pelo id (sem prévias nem seguintes, só
    /// ela); sem ela, a otimista com o id e a data do servidor. A troca só grava se a conta é a
    /// mesma de quando o envio saiu.
    async fn trocar_pela_real(&self, otimista: &MensagemCompleta, criada: MensagemCriadaDto, geracao: u64) {
        let conversa_id = otimista.mensagem.conversa_id;
        let do_servidor = match self.interno.api.mensagens(conversa_id, criada.id, 0, 0).await {
            Ok(lista) => lista
                .into_iter()
                .find(|m| m.id == criada.id)
                .map(mensagem_para_entidade),
            Err(erro) => {
                tracing::info!(id = criada.id, erro = %erro.para_registro(), "a real não veio: fica a otimista com o id real");
                None
            }
        };
        let real = do_servidor.unwrap_or_else(|| com_o_id_real(otimista, &criada));
        let id_local = otimista.mensagem.id;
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
                .map(mensagem_para_entidade),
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

/// A otimista com o id e as datas do servidor, quando a real não veio.
fn com_o_id_real(otimista: &MensagemCompleta, criada: &MensagemCriadaDto) -> MensagemCompleta {
    let mut real = otimista.clone();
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
        };
        let json = serde_json::to_string(&pacote).expect("json");
        assert_eq!(
            json,
            r#"{"corpo":{"conversa_id":42,"conteudos":[{"ordem":1,"tipo":1,"conteudo":"oi"}]}}"#
        );
        assert_eq!(serde_json::from_str::<PacoteEnvio>(&json).expect("lê"), pacote);
    }
}
