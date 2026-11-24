//! O zoom da interface guardado (TODO 8.21, FC-820, DSK-27): o porcento que o Aylis usa nas
//! janelas, guardado nas preferências deste computador (`Preferencias::zoom`), para todas as
//! contas. Quem muda o zoom é o Aylis (Ctrl+=, Ctrl+−, Ctrl+0 e Ctrl+roda); o app lê o valor daqui
//! ao abrir e guarda o novo quando ele muda (os limites e o arredondamento são do
//! [`conversa_modelo::zoom`]).
//!
//! Como o tema (8.13): o valor vale na hora, e a gravação, fora da thread de quem muda, leva o
//! valor de quando grava (a última mudança ganha).

use std::sync::Arc;
use std::sync::atomic::{AtomicU16, Ordering};

use conversa_modelo::zoom::zoom_guardado;
use conversa_sessao::PreferenciasStore;
use tokio::runtime::Handle;

/// O zoom guardado e a gravação dele.
#[derive(Clone)]
pub struct ZoomRepositorio {
    preferencias: Option<Arc<PreferenciasStore>>,
    rt: Handle,
    percentual: Arc<AtomicU16>,
}

impl ZoomRepositorio {
    /// Lê o zoom guardado (sem as preferências, ou sem a chave, o normal; fora dos limites, o
    /// limite).
    pub fn new(preferencias: Option<Arc<PreferenciasStore>>, rt: Handle) -> Self {
        let guardado = preferencias.as_ref().and_then(|p| p.ler().zoom);
        Self {
            preferencias,
            rt,
            percentual: Arc::new(AtomicU16::new(zoom_guardado(guardado))),
        }
    }

    /// O zoom de agora, em porcento.
    pub fn percentual(&self) -> u16 {
        self.percentual.load(Ordering::SeqCst)
    }

    /// Guarda o zoom `percentual` (posto dentro dos limites). O mesmo de agora não grava; a
    /// gravação vai às preferências fora da thread de quem chama, com o valor de quando grava. O
    /// normal (100%) fica no arquivo como `null`, o "nunca mudou".
    pub fn definir(&self, percentual: u16) {
        let percentual = zoom_guardado(Some(percentual));
        if self.percentual.swap(percentual, Ordering::SeqCst) == percentual {
            return;
        }
        let Some(preferencias) = self.preferencias.clone() else {
            return;
        };
        let atual = Arc::clone(&self.percentual);
        self.rt.spawn_blocking(move || {
            let percentual = atual.load(Ordering::SeqCst);
            let guardar = (percentual != conversa_modelo::zoom::ZOOM_PADRAO).then_some(percentual);
            if let Err(erro) = preferencias.alterar(|p| p.zoom = guardar) {
                tracing::warn!(%erro, percentual, "o zoom não foi guardado: ele volta ao de antes na próxima abertura");
            }
        });
    }
}
