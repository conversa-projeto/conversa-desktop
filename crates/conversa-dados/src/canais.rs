//! Os canais do núcleo para as telas (doc 07 D8): [`Estado`] para o estado atual (≈ `StateFlow`
//! do Kotlin) e [`Eventos`] para o que acontece uma vez (≈ `SharedFlow` e `EventosUnicos`). A
//! tela assina pela ponte do form (`app/rust/src/telas/ponte.rs`), que entrega por `post_to`.

use tokio::sync::{broadcast, watch};

/// Quantos eventos esperam quem assina, no máximo (quem ficar para trás perde os mais antigos e
/// fica sabendo quantos).
pub const CAPACIDADE_EVENTOS: usize = 64;

/// O estado atual de algo (≈ `MutableStateFlow`): quem assina recebe o valor de agora e cada
/// mudança, e quem demora vê só o último. Guarda o valor mesmo sem ninguém assinando (o `send` do
/// `watch` descartaria a mudança).
#[derive(Debug)]
pub struct Estado<T> {
    envio: watch::Sender<T>,
}

impl<T> Estado<T> {
    pub fn new(inicial: T) -> Self {
        Self {
            envio: watch::Sender::new(inicial),
        }
    }

    /// Troca o valor. Um valor igual ao atual não avisa ninguém (como o `StateFlow`).
    pub fn definir(&self, valor: T) -> bool
    where
        T: PartialEq,
    {
        self.envio.send_if_modified(|atual| {
            if *atual == valor {
                return false;
            }
            *atual = valor;
            true
        })
    }

    /// Muda o valor no lugar e avisa quem assina.
    pub fn alterar(&self, mudar: impl FnOnce(&mut T)) {
        self.envio.send_modify(mudar);
    }

    /// Um assinante: o `changed()` dele avisa a próxima mudança; o valor de agora está no
    /// `borrow()` (a ponte entrega o de agora logo ao assinar).
    pub fn assinar(&self) -> watch::Receiver<T> {
        self.envio.subscribe()
    }

    /// Quantos assinam agora (nos testes: a ponte de um form fechado já soltou o dela).
    pub fn assinantes(&self) -> usize {
        self.envio.receiver_count()
    }
}

impl<T: Clone> Estado<T> {
    pub fn atual(&self) -> T {
        self.envio.borrow().clone()
    }
}

impl<T: Default> Default for Estado<T> {
    fn default() -> Self {
        Self::new(T::default())
    }
}

/// O que acontece uma vez (≈ `SharedFlow`, e o `EventosUnicos` de um ViewModel): navegar, mostrar
/// um aviso, uma mensagem nova. Cada assinante recebe todos, na ordem, desde que assinou.
#[derive(Debug, Clone)]
pub struct Eventos<T> {
    envio: broadcast::Sender<T>,
}

impl<T: Clone> Eventos<T> {
    pub fn new() -> Self {
        let (envio, _) = broadcast::channel(CAPACIDADE_EVENTOS);
        Self { envio }
    }

    /// Manda para quem assina agora (sem ninguém, o evento se perde: é o combinado).
    pub fn enviar(&self, evento: T) {
        let _ = self.envio.send(evento);
    }

    pub fn assinar(&self) -> broadcast::Receiver<T> {
        self.envio.subscribe()
    }

    pub fn assinantes(&self) -> usize {
        self.envio.receiver_count()
    }
}

impl<T: Clone> Default for Eventos<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use tokio::sync::broadcast::error::RecvError;

    #[tokio::test]
    async fn o_estado_guarda_o_valor_sem_assinante_e_avisa_a_mudanca() {
        let estado = Estado::new(1);
        assert!(estado.definir(2), "sem ninguém assinando, o valor fica guardado");
        let mut assinante = estado.assinar();
        assert_eq!(*assinante.borrow_and_update(), 2);
        assert!(estado.definir(3));
        assinante.changed().await.expect("a mudança chega");
        assert_eq!(*assinante.borrow_and_update(), 3);
    }

    #[test]
    fn valor_igual_nao_avisa() {
        let estado = Estado::new("a");
        let assinante = estado.assinar();
        assert!(!estado.definir("a"));
        assert!(!assinante.has_changed().expect("o estado existe"));
        estado.alterar(|v| *v = "b");
        assert!(assinante.has_changed().expect("o estado existe"));
        assert_eq!(estado.atual(), "b");
    }

    #[test]
    fn soltar_o_assinante_diminui_a_conta() {
        let estado = Estado::new(0);
        let assinante = estado.assinar();
        assert_eq!(estado.assinantes(), 1);
        drop(assinante);
        assert_eq!(estado.assinantes(), 0);
    }

    #[tokio::test]
    async fn eventos_chegam_todos_na_ordem_e_quem_atrasa_fica_sabendo() {
        let eventos = Eventos::new();
        eventos.enviar(0); // ninguém assinava: perdido
        let mut assinante = eventos.assinar();
        for i in 1..=3 {
            eventos.enviar(i);
        }
        for i in 1..=3 {
            assert_eq!(assinante.recv().await.expect("evento"), i);
        }
        for i in 0..CAPACIDADE_EVENTOS + 5 {
            eventos.enviar(i);
        }
        assert_eq!(assinante.recv().await, Err(RecvError::Lagged(5)));
        assert_eq!(assinante.recv().await.expect("o mais antigo que sobrou"), 5);
    }
}
