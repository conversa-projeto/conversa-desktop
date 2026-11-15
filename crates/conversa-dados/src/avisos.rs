//! Os avisos de mensagem nova, a regra no núcleo (2.11, CON-04; NOT-01, NOT-02, NOT-03; doc 03
//! §7.8; ≈ K `app` `notificacoes/NotificadorMensagens.kt`): de cada lote da sincronização
//! ([`SyncManager::novas_de_outros`](crate::SyncManager::novas_de_outros)), as conversas que
//! avisam (`conversa_modelo::aviso`: não a arquivada, nem a aberta com a janela focada), e o aviso
//! que fecha quando a conversa é arquivada.
//!
//! Quem mostra o toast e toca o som é a Etapa 5 (5.2, 5.3), assinando
//! [`AvisosDeMensagem::assinar`]: um aviso por conversa e um som só por [`Aviso::Mostrar`]. Quem
//! diz a conversa aberta com a janela focada é a tela da conversa (Etapa 3), pelo
//! [`AvisosDeMensagem::definir_em_foco`]. O registro leva só os ids, nunca o conteúdo.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, PoisonError};

use conversa_modelo::aviso::{avisos_que_fecham, conversas_que_avisam};
use conversa_modelo::conversa::Conversa;
use tokio::runtime::Handle;
use tokio::sync::broadcast;
use tokio::sync::broadcast::error::RecvError;
use tokio::task::JoinHandle;

use crate::conversas::ConversasRepositorio;
use crate::{Estado, Eventos};

/// O que a tela dos avisos faz (Etapa 5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Aviso {
    /// Um aviso para cada conversa (troca o que ela já tinha) e um som só pelo lote, como o web.
    Mostrar(Vec<i64>),
    /// O aviso da conversa fecha: ela foi arquivada (ao zerar o contador e ao abrir, 5.5).
    Fechar(i64),
}

/// Os avisos de mensagem da conta. Clonar é barato (os clones são o mesmo).
#[derive(Clone)]
pub struct AvisosDeMensagem {
    interno: Arc<Interno>,
}

struct Interno {
    avisos: Eventos<Aviso>,
    /// A conversa aberta com a janela focada: a mensagem nova nela não avisa.
    em_foco: Estado<Option<i64>>,
    /// As conversas com o aviso mostrado: o aviso delas fecha ao arquivar.
    abertos: Mutex<BTreeSet<i64>>,
}

impl AvisosDeMensagem {
    pub(crate) fn new() -> Self {
        Self {
            interno: Arc::new(Interno {
                avisos: Eventos::new(),
                em_foco: Estado::new(None),
                abertos: Mutex::new(BTreeSet::new()),
            }),
        }
    }

    /// Os avisos a mostrar e a fechar, a cada lote e a cada mudança da lista.
    pub fn assinar(&self) -> broadcast::Receiver<Aviso> {
        self.interno.avisos.assinar()
    }

    /// A conversa aberta com a janela focada (`None`: nenhuma, ou a janela sem foco).
    pub fn definir_em_foco(&self, conversa: Option<i64>) {
        self.interno.em_foco.definir(conversa);
    }

    /// A conversa aberta com a janela focada, agora (a resposta de postagem nela não avisa, 5.9).
    pub fn em_foco(&self) -> Option<i64> {
        self.interno.em_foco.atual()
    }

    /// Liga as tarefas: os lotes da sincronização (`novas`) e a lista de conversas. O núcleo
    /// guarda e aborta as tarefas.
    pub(crate) fn iniciar(
        &self,
        rt: &Handle,
        mut novas: broadcast::Receiver<BTreeSet<i64>>,
        conversas: ConversasRepositorio,
    ) -> Vec<JoinHandle<()>> {
        let lotes = rt.spawn({
            let interno = Arc::clone(&self.interno);
            let conversas = conversas.clone();
            async move {
                loop {
                    match novas.recv().await {
                        Ok(lote) => interno.avisar(&lote, &conversas),
                        Err(RecvError::Lagged(perdidos)) => {
                            tracing::warn!(perdidos, "lotes de mensagens novas perdidos: sem aviso deles");
                        }
                        Err(RecvError::Closed) => break,
                    }
                }
            }
        });
        let lista = rt.spawn({
            let interno = Arc::clone(&self.interno);
            let mut lista = conversas.assinar();
            async move {
                while lista.changed().await.is_ok() {
                    let atuais = lista.borrow_and_update().clone();
                    interno.fechar_os_arquivados(&atuais);
                }
            }
        });
        vec![lotes, lista]
    }
}

impl Interno {
    fn avisar(&self, lote: &BTreeSet<i64>, conversas: &ConversasRepositorio) {
        let avisam = conversas_que_avisam(lote, &conversas.atuais(), self.em_foco.atual());
        if avisam.is_empty() {
            tracing::debug!(conversas = ?lote, "mensagens novas sem aviso (arquivadas ou na tela)");
            return;
        }
        tracing::info!(conversas = ?avisam, "aviso de mensagem nova");
        trava(&self.abertos).extend(avisam.iter().copied());
        self.avisos.enviar(Aviso::Mostrar(avisam));
    }

    fn fechar_os_arquivados(&self, conversas: &[Conversa]) {
        let fecham = {
            let mut abertos = trava(&self.abertos);
            let fecham = avisos_que_fecham(&abertos, conversas);
            for id in &fecham {
                abertos.remove(id);
            }
            fecham
        };
        for id in fecham {
            tracing::info!(conversa = id, "o aviso fecha: a conversa foi arquivada");
            self.avisos.enviar(Aviso::Fechar(id));
        }
    }
}

/// Trava sem pânico: um pânico em outra thread com a trava na mão não apaga o que ela guarda.
fn trava<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}
