//! A recarga da lista sem aviso (TODO 2.7, FC-205; o contorno da S43, doc 08): o servidor não
//! avisa as outras conexões da própria conta (a leitura, o envio, o `PATCH` da conversa), e fixar,
//! arquivar e sair da conversa não geram evento nenhum. Por isso a lista vem de novo do `GET
//! /conversas`:
//! - **ao focar a janela**, se a última recarga tem mais que o [`ConfigDaRecarga::foco_minimo`]
//!   (trocar de janela várias vezes seguidas não repete o pedido);
//! - **a cada [`ConfigDaRecarga::a_cada`]** (~2 min) com a janela visível (o app diz; escondida na
//!   bandeja, 2.19, não). Escondida, o relógio nem anda (TODO Q.5, FC-959: parado não gasta): a
//!   tarefa espera a janela voltar, e a próxima recarga periódica sai um período depois da volta (a
//!   do foco sai antes, se for o caso).
//!
//! Só com sessão, sem *spinner* (a tela só vê a lista mudar) e uma de cada vez: a que chega com
//! outra em andamento não sai. O erro só vai ao registro, e a lista de antes fica. Os eventos do
//! socket (2, 3 e 40) já recarregam a lista pela sincronização (`crate::sincronizacao`).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::time::Duration;

use tokio::runtime::Handle;
use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio::time::Instant;

use crate::conversas::ConversasRepositorio;
use crate::sessao::SessaoRepositorio;

/// Os tempos da recarga.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigDaRecarga {
    /// De quanto em quanto, com a janela visível (2 min, doc 08 S43).
    pub a_cada: Duration,
    /// O foco não recarrega se a última recarga foi há menos que isso.
    pub foco_minimo: Duration,
}

impl Default for ConfigDaRecarga {
    fn default() -> Self {
        Self {
            a_cada: Duration::from_secs(120),
            foco_minimo: Duration::from_secs(10),
        }
    }
}

/// A recarga da lista. Clonar é barato (os clones são a mesma).
#[derive(Clone)]
pub(crate) struct RecargaDaLista {
    interno: Arc<Interno>,
}

struct Interno {
    rt: Handle,
    conversas: ConversasRepositorio,
    sessao: SessaoRepositorio,
    config: ConfigDaRecarga,
    /// A janela à mostra (o app diz); a tarefa periódica espera nele.
    visivel: watch::Sender<bool>,
    em_andamento: AtomicBool,
    /// Quando a última recarga começou.
    ultima: Mutex<Option<Instant>>,
}

impl RecargaDaLista {
    pub(crate) fn new(
        rt: Handle,
        conversas: ConversasRepositorio,
        sessao: SessaoRepositorio,
        config: ConfigDaRecarga,
    ) -> Self {
        Self {
            interno: Arc::new(Interno {
                rt,
                conversas,
                sessao,
                config,
                visivel: watch::Sender::new(true),
                em_andamento: AtomicBool::new(false),
                ultima: Mutex::new(None),
            }),
        }
    }

    /// A recarga de [`ConfigDaRecarga::a_cada`] em [`ConfigDaRecarga::a_cada`], com a janela
    /// visível. A tarefa não segura a recarga: some com ela, e quem a criou também pode abortá-la.
    pub(crate) fn iniciar(&self) -> JoinHandle<()> {
        let fraco: Weak<Interno> = Arc::downgrade(&self.interno);
        let a_cada = self.interno.config.a_cada;
        self.interno.rt.spawn(async move {
            let mut relogio = tokio::time::interval_at(Instant::now() + a_cada, a_cada);
            // O computador suspenso não acumula recargas para a volta.
            relogio.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
            loop {
                relogio.tick().await;
                let Some(interno) = fraco.upgrade() else { break };
                let mut visivel = interno.visivel.subscribe();
                if !*visivel.borrow_and_update() {
                    // Escondida: o relógio para até a janela voltar, sem segurar a recarga (solta,
                    // o `Sender` cai e a espera acaba).
                    drop(interno);
                    if visivel.wait_for(|&visivel| visivel).await.is_err() {
                        break;
                    }
                    relogio.reset();
                    continue;
                }
                RecargaDaLista { interno }.recarregar("periódica").await;
            }
        })
    }

    /// A janela ganhou o foco. A hora fica marcada antes de a recarga sair: dois focos seguidos
    /// não pedem a lista duas vezes.
    pub(crate) fn janela_focada(&self) {
        if self.interno.sessao.atual().is_none() {
            return;
        }
        {
            let mut ultima = trava(&self.interno.ultima);
            if ultima.is_some_and(|quando| quando.elapsed() < self.interno.config.foco_minimo) {
                return;
            }
            *ultima = Some(Instant::now());
        }
        let recarga = self.clone();
        self.interno.rt.spawn(async move { recarga.recarregar("foco").await });
    }

    pub(crate) fn definir_janela_visivel(&self, visivel: bool) {
        self.interno.visivel.send_replace(visivel);
    }

    async fn recarregar(&self, motivo: &'static str) {
        if self.interno.sessao.atual().is_none() {
            return;
        }
        if self.interno.em_andamento.swap(true, Ordering::SeqCst) {
            tracing::debug!(motivo, "a lista já está recarregando");
            return;
        }
        // Solta também se a tarefa for cancelada no meio.
        let _vez = EmAndamento(&self.interno.em_andamento);
        *trava(&self.interno.ultima) = Some(Instant::now());
        tracing::debug!(motivo, "recarregando a lista");
        // O erro já foi ao registro, e a lista de antes fica.
        let _ = self.interno.conversas.atualizar().await;
    }
}

/// A recarga em andamento: solta a vez ao sair.
struct EmAndamento<'a>(&'a AtomicBool);

impl Drop for EmAndamento<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

fn trava<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}
