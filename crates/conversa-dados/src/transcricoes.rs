//! A transcrição dos áudios (TODO 4.13, FC-409, ANX-12; ≈ K `core/data`
//! `anexos/TranscricoesRepositorio.kt`; W `components/TranscricaoAudio.vue`; doc 01 §8.6).
//!
//! - **É por anexo:** o resultado vai ao banco em todas as mensagens com o mesmo identificador
//!   (o áudio encaminhado), e o chat lê da mensagem.
//! - [`TranscricoesRepositorio::transcrever`] ("Transcrever" ou "Tentar de novo"): o `PUT
//!   /anexo/transcricao`. A que volta "processando" é consultada a cada 3 s
//!   ([`TranscricoesRepositorio::acompanhar`], que também serve à que chegou processando, pedida
//!   por outra pessoa) até terminar, por uma hora no máximo.
//! - **O servidor sem transcritor** ([`TranscricoesRepositorio::desligada`]): o `GET /recursos`
//!   (4.12) diz; antes dele, ou com ele dizendo que há, o 400 ao pedir vale até o fim da sessão.
//! - **O erro do transcritor** (status 3): o motivo fica em [`EstadoDasTranscricoes::erros`] até
//!   o próximo pedido.
//! - **O fim da sessão** (a troca de usuário) esquece tudo e larga as consultas: outro servidor pode
//!   ter o transcritor. A resposta que chega depois não vai ao banco da conta nova.
//!
//! O texto da transcrição é conteúdo de mensagem: nunca vai ao registro.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use conversa_banco::Banco;
use conversa_modelo::mensagem::StatusTranscricao;
use conversa_rede::dto::TranscricaoDto;
use conversa_rede::{ConversaApi, ErroApi};
use tokio::runtime::Handle;
use tokio::sync::watch;
use tokio::task::{AbortHandle, JoinHandle};

use crate::audio::ConfigDoAudio;
use crate::canais::Estado;
use crate::no_banco::no_banco_da_conta;
use crate::recursos::RecursosRepositorio;

/// Uma hora de consultas no máximo, como o Kotlin (o servidor desiste de um *job* parado em 30
/// min).
pub const MAX_CONSULTAS: u32 = 1_200;

/// O que a tela mostra além do que está na mensagem.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EstadoDasTranscricoes {
    /// O servidor recusou com o 400 (sem transcritor) nesta sessão.
    pub recusou: bool,
    /// Identificador → o motivo do último erro do transcritor, para mostrar embaixo do botão.
    pub erros: HashMap<String, String>,
    /// Os pedidos no ar: o botão fica desligado.
    pub pedindo: HashSet<String>,
}

/// As transcrições da sessão de agora.
#[derive(Clone)]
pub struct TranscricoesRepositorio {
    interno: Arc<Interno>,
}

struct Interno {
    rt: Handle,
    api: ConversaApi,
    banco: Arc<Banco>,
    recursos: RecursosRepositorio,
    config: ConfigDoAudio,
    estado: Estado<EstadoDasTranscricoes>,
    /// As consultas no ar, por identificador.
    acompanhando: Mutex<HashMap<String, AbortHandle>>,
}

fn travar<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl TranscricoesRepositorio {
    pub(crate) fn new(
        rt: Handle,
        api: ConversaApi,
        banco: Arc<Banco>,
        recursos: RecursosRepositorio,
        config: ConfigDoAudio,
    ) -> Self {
        Self {
            interno: Arc::new(Interno {
                rt,
                api,
                banco,
                recursos,
                config,
                estado: Estado::default(),
                acompanhando: Mutex::default(),
            }),
        }
    }

    /// Os pedidos no ar, os erros e a recusa.
    pub fn estado(&self) -> &Estado<EstadoDasTranscricoes> {
        &self.interno.estado
    }

    /// O servidor não tem transcritor: o "Transcrever" some, e o já transcrito continua. Enquanto
    /// os recursos não chegam, fica ligada (como o Kotlin).
    pub fn desligada(&self) -> bool {
        self.interno.estado.assinar().borrow().recusou
            || self.interno.recursos.recursos().atual().is_some_and(|r| !r.transcricao)
    }

    /// "Transcrever" ou "Tentar de novo": o `PUT /anexo/transcricao`. O pedido repetido enquanto o
    /// primeiro está no ar não sai. O 400 (sem transcritor) desliga até o fim da sessão.
    pub async fn transcrever(&self, identificador: &str) -> Result<(), ErroApi> {
        let mut no_ar = false;
        self.interno.estado.alterar(|estado| {
            no_ar = !estado.pedindo.insert(identificador.to_owned());
            if !no_ar {
                estado.erros.remove(identificador);
            }
        });
        if no_ar {
            return Ok(());
        }
        let geracao = self.interno.banco.geracao();
        let resposta = self.interno.api.pedir_transcricao(identificador).await;
        let resultado = match resposta {
            Ok(dto) => {
                let processando = StatusTranscricao::de(dto.status) == StatusTranscricao::Processando;
                self.aplicar(identificador, geracao, dto).await;
                if processando {
                    self.acompanhar(identificador);
                }
                Ok(())
            }
            Err(erro) => {
                tracing::info!(%erro, "a transcrição não foi pedida");
                if matches!(erro, ErroApi::Servidor { status: 400, .. }) && self.interno.banco.geracao() == geracao {
                    self.interno.estado.alterar(|estado| estado.recusou = true);
                }
                Err(erro)
            }
        };
        // Depois do banco: o botão não volta a ligar antes de a mensagem mostrar o resultado.
        self.interno.estado.alterar(|estado| {
            estado.pedindo.remove(identificador);
        });
        resultado
    }

    /// A transcrição "processando" (pedida aqui, ou que chegou assim na mensagem): consulta a cada
    /// [`ConfigDoAudio::intervalo_da_transcricao`] até terminar. A que já está sendo consultada
    /// não começa outra.
    pub fn acompanhar(&self, identificador: &str) {
        let mut acompanhando = travar(&self.interno.acompanhando);
        if acompanhando.contains_key(identificador) {
            return;
        }
        let repositorio = self.clone();
        let id = identificador.to_owned();
        let geracao = self.interno.banco.geracao();
        let tarefa = self.interno.rt.spawn(async move {
            for _ in 0..MAX_CONSULTAS {
                tokio::time::sleep(repositorio.interno.config.intervalo_da_transcricao).await;
                if repositorio.interno.banco.geracao() != geracao {
                    break;
                }
                // A consulta que falhou (sem rede) tenta de novo na próxima volta, como o web.
                let Ok(dto) = repositorio.interno.api.transcricao(&id).await else {
                    continue;
                };
                let processando = StatusTranscricao::de(dto.status) == StatusTranscricao::Processando;
                repositorio.aplicar(&id, geracao, dto).await;
                if !processando {
                    break;
                }
            }
            travar(&repositorio.interno.acompanhando).remove(&id);
        });
        acompanhando.insert(identificador.to_owned(), tarefa.abort_handle());
    }

    /// Grava a resposta em todas as mensagens com o áudio, e o motivo do erro do transcritor.
    async fn aplicar(&self, identificador: &str, geracao: u64, dto: TranscricaoDto) {
        if self.interno.banco.geracao() != geracao {
            return;
        }
        let status = StatusTranscricao::de(dto.status);
        tracing::debug!(status = status.codigo(), "a transcrição respondeu");
        if status == StatusTranscricao::Erro && !dto.erro.trim().is_empty() {
            self.interno.estado.alterar(|estado| {
                estado.erros.insert(identificador.to_owned(), dto.erro.clone());
            });
        }
        let (id, texto) = (identificador.to_owned(), dto.texto);
        no_banco_da_conta(&self.interno.banco, geracao, "a transcrição do áudio", move |banco| {
            banco.atualizar_transcricao(&id, status.codigo(), &texto)
        })
        .await;
    }

    /// O fim da sessão: esquece a recusa, os erros e os pedidos, e larga as consultas.
    pub fn limpar(&self) {
        for (_, tarefa) in travar(&self.interno.acompanhando).drain() {
            tarefa.abort();
        }
        self.interno.estado.definir(EstadoDasTranscricoes::default());
    }

    /// A tarefa que limpa a cada troca de usuário.
    pub(crate) fn iniciar(&self, rt: &Handle, mut usuario: watch::Receiver<Option<i64>>) -> JoinHandle<()> {
        let repositorio = self.clone();
        rt.spawn(async move {
            let mut de_quem = *usuario.borrow_and_update();
            while usuario.changed().await.is_ok() {
                let agora = *usuario.borrow_and_update();
                if agora != de_quem {
                    de_quem = agora;
                    repositorio.limpar();
                }
            }
        })
    }
}
