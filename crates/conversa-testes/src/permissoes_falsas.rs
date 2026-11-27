//! As permissões do Windows falsas (TODO 8.9): o leitor do app nos testes, com o que o teste
//! pedir (o microfone bloqueado, as notificações desligadas). Nenhum teste lê nem muda a Privacidade
//! do Windows de quem roda. Conta as leituras (o app lê fora da thread da tela, a cada vez que
//! precisa). Clonar é barato (o mesmo estado).

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use conversa_modelo::permissoes_do_windows::{AcessoAoAparelho, AcessoAsNotificacoes, PermissoesDoWindows};
use conversa_sistema::permissoes::LeitorDasPermissoes;

#[derive(Clone)]
pub struct PermissoesFalsas {
    atuais: Arc<Mutex<PermissoesDoWindows>>,
    leituras: Arc<AtomicUsize>,
}

impl Default for PermissoesFalsas {
    fn default() -> Self {
        Self::todas_permitidas()
    }
}

impl PermissoesFalsas {
    /// Tudo permitido.
    pub fn todas_permitidas() -> Self {
        Self {
            atuais: Arc::new(Mutex::new(PermissoesDoWindows {
                microfone: AcessoAoAparelho::Permitido,
                camera: AcessoAoAparelho::Permitido,
                notificacoes: AcessoAsNotificacoes::Permitidas,
            })),
            leituras: Arc::new(AtomicUsize::new(0)),
        }
    }

    /// Troca o que a próxima leitura dá.
    pub fn definir(&self, mudar: impl FnOnce(&mut PermissoesDoWindows)) {
        mudar(&mut self.atuais.lock().unwrap_or_else(PoisonError::into_inner));
    }

    /// Quantas vezes o app leu.
    pub fn leituras(&self) -> usize {
        self.leituras.load(Ordering::SeqCst)
    }
}

impl LeitorDasPermissoes for PermissoesFalsas {
    fn ler(&self) -> PermissoesDoWindows {
        self.leituras.fetch_add(1, Ordering::SeqCst);
        *self.atuais.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
