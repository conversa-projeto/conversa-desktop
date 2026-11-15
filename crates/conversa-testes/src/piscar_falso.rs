//! O *fake* do piscar da barra de tarefas (TODO 5.6): o app pisca por aqui nos testes, sem tocar a
//! barra do Windows de quem roda o teste.

use std::sync::{Mutex, MutexGuard, PoisonError};

use conversa_sistema::piscar::{Piscada, PiscarJanela};

/// O que o app pediu ao piscar falso.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PedidoDePiscar {
    Piscar(isize, Piscada),
    Parar(isize),
}

/// O piscar dos testes: guarda os pedidos, na ordem.
#[derive(Debug, Default)]
pub struct PiscarFalso {
    pedidos: Mutex<Vec<PedidoDePiscar>>,
}

impl PiscarFalso {
    fn travar(&self) -> MutexGuard<'_, Vec<PedidoDePiscar>> {
        self.pedidos.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Os pedidos até agora, na ordem.
    pub fn pedidos(&self) -> Vec<PedidoDePiscar> {
        self.travar().clone()
    }

    /// Tira os pedidos até agora (os próximos começam do zero).
    pub fn tirar(&self) -> Vec<PedidoDePiscar> {
        std::mem::take(&mut *self.travar())
    }
}

impl PiscarJanela for PiscarFalso {
    fn piscar(&self, hwnd: isize, piscada: Piscada) {
        self.travar().push(PedidoDePiscar::Piscar(hwnd, piscada));
    }

    fn parar(&self, hwnd: isize) {
        self.travar().push(PedidoDePiscar::Parar(hwnd));
    }
}
