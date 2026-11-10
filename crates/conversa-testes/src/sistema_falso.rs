//! O *fake* dos eventos do sistema (TODO 1.18): o teste diz o que aconteceu no computador, e quem
//! assinou recebe como receberia do Windows.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use conversa_modelo::sistema::{Atencao, EventoDoSistema};
use conversa_sistema::EventosDoSistema;
use conversa_sistema::eventos::CAPACIDADE;
use tokio::sync::broadcast;

/// Os eventos do sistema na mão do teste. Começa com rede, sem dado de entrada e com a atenção
/// livre.
pub struct SistemaFalso {
    eventos: broadcast::Sender<EventoDoSistema>,
    sem_entrada: Mutex<Option<u64>>,
    atencao: Mutex<Atencao>,
    rede: AtomicBool,
}

impl SistemaFalso {
    /// Quantos eventos esperam por um assinante lento (o mesmo do Windows).
    pub const CAPACIDADE: usize = CAPACIDADE;

    pub fn novo() -> Arc<Self> {
        Arc::new(Self {
            eventos: broadcast::channel(CAPACIDADE).0,
            sem_entrada: Mutex::new(None),
            atencao: Mutex::new(Atencao::Livre),
            rede: AtomicBool::new(true),
        })
    }

    /// Faz acontecer: chega a quem assinou antes. A rede que cai ou volta muda o [`tem_rede`].
    /// Devolve quantos receberam.
    ///
    /// [`tem_rede`]: EventosDoSistema::tem_rede
    pub fn acontecer(&self, evento: EventoDoSistema) -> usize {
        match evento {
            EventoDoSistema::RedeCaiu => self.rede.store(false, Ordering::SeqCst),
            EventoDoSistema::RedeVoltou => self.rede.store(true, Ordering::SeqCst),
            _ => {}
        }
        self.eventos.send(evento).unwrap_or(0)
    }

    /// Há quantos segundos "ninguém mexe" (`None`: o sistema não diz).
    pub fn ficar_sem_entrada(&self, segundos: Option<u64>) {
        *self.sem_entrada.lock().unwrap_or_else(PoisonError::into_inner) = segundos;
    }

    pub fn definir_atencao(&self, atencao: Atencao) {
        *self.atencao.lock().unwrap_or_else(PoisonError::into_inner) = atencao;
    }

    /// O mesmo do [`EventosDoSistema::assinar`], para quem não pode depender do `conversa-sistema`
    /// (o `conversa-dados`, doc 07 §2).
    pub fn assinar(&self) -> broadcast::Receiver<EventoDoSistema> {
        self.eventos.subscribe()
    }

    /// Quantos estão ouvindo.
    pub fn assinantes(&self) -> usize {
        self.eventos.receiver_count()
    }
}

impl EventosDoSistema for SistemaFalso {
    fn assinar(&self) -> broadcast::Receiver<EventoDoSistema> {
        SistemaFalso::assinar(self)
    }

    fn segundos_sem_entrada(&self) -> Option<u64> {
        *self.sem_entrada.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn atencao(&self) -> Atencao {
        *self.atencao.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn tem_rede(&self) -> bool {
        self.rede.load(Ordering::SeqCst)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_que_acontece_chega_a_quem_assinou_e_as_perguntas_respondem_o_definido() {
        let sistema = SistemaFalso::novo();
        let como_o_windows: Arc<dyn EventosDoSistema> = Arc::clone(&sistema) as Arc<dyn EventosDoSistema>;
        assert_eq!(sistema.acontecer(EventoDoSistema::Suspendeu), 0, "ninguém ouvindo");
        let mut rx = como_o_windows.assinar();
        assert_eq!(sistema.assinantes(), 1);
        assert_eq!(sistema.acontecer(EventoDoSistema::RedeCaiu), 1);
        assert_eq!(rx.try_recv(), Ok(EventoDoSistema::RedeCaiu));
        assert!(!como_o_windows.tem_rede());
        sistema.acontecer(EventoDoSistema::RedeVoltou);
        assert!(como_o_windows.tem_rede());

        assert_eq!(como_o_windows.segundos_sem_entrada(), None);
        sistema.ficar_sem_entrada(Some(600));
        assert_eq!(como_o_windows.segundos_sem_entrada(), Some(600));
        sistema.definir_atencao(Atencao::Apresentacao);
        assert_eq!(como_o_windows.atencao(), Atencao::Apresentacao);
    }
}
