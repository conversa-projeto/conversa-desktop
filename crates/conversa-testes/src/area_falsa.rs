//! O *fake* da área de transferência (TODO 4.15): o teste põe o que "foi copiado" e o colar do
//! campo lê daqui, sem tocar a área do Windows (que é do usuário e de todos os programas abertos).

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use conversa_sistema::area_de_transferencia::{AreaDeTransferencia, Colado};

/// A área de transferência dos testes: guarda um [`Colado`] e conta as leituras.
#[derive(Debug)]
pub struct AreaFalsa {
    conteudo: Mutex<Colado>,
    leituras: AtomicUsize,
}

impl Default for AreaFalsa {
    fn default() -> Self {
        Self::new(Colado::Nada)
    }
}

impl AreaFalsa {
    pub fn new(conteudo: Colado) -> Self {
        Self {
            conteudo: Mutex::new(conteudo),
            leituras: AtomicUsize::new(0),
        }
    }

    /// "Copia" `conteudo` (o que estava antes sai).
    pub fn copiar(&self, conteudo: Colado) {
        *self.conteudo.lock().unwrap() = conteudo;
    }

    /// Quantas vezes o app leu a área (o "Colar" de cada tecla ou do menu é uma).
    pub fn leituras(&self) -> usize {
        self.leituras.load(Ordering::SeqCst)
    }
}

impl AreaDeTransferencia for AreaFalsa {
    fn ler(&self) -> Colado {
        self.leituras.fetch_add(1, Ordering::SeqCst);
        self.conteudo.lock().unwrap().clone()
    }

    fn tem_algo(&self) -> bool {
        *self.conteudo.lock().unwrap() != Colado::Nada
    }
}
