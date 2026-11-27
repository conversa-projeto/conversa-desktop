//! Os periféricos escolhidos (TODO 8.20, FC-818, CFG-03, DSK-30): o microfone, a saída de áudio e
//! a câmera que a pessoa escolheu em Chamadas e dispositivos › Sessão e periféricos, guardados nas
//! preferências deste computador (`Preferencias::perifericos`), para todas as contas. O web só
//! lista; lembrar a escolha é a melhoria do desktop (doc 03 §7.9).
//!
//! Quem usa lê daqui a cada abertura: a gravação (4.9, o `MicrofoneDoSistema` do
//! `conversa-midia`), a câmera da foto (4.24), os sons (5.2, que leem a mesma saída nas
//! preferências) e a chamada (6.14, quando a mídia real existir: [`PerifericosRepositorio::escolhidos`]
//! e o [`PerifericosEscolhidos::para_abrir`], sem o `conversa-webrtc` saber das preferências).
//!
//! Como o zoom (8.21): a escolha vale na hora, e a gravação, fora da thread de quem muda, leva a
//! escolha de quando grava (a última ganha).

use std::sync::{Arc, Mutex, PoisonError, RwLock};

use conversa_modelo::perifericos::{PerifericosEscolhidos, TipoDePeriferico};
use conversa_sessao::PreferenciasStore;
use tokio::runtime::Handle;

/// Os periféricos escolhidos e a gravação deles. Clonar é barato (os clones são o mesmo).
#[derive(Clone)]
pub struct PerifericosRepositorio {
    preferencias: Option<Arc<PreferenciasStore>>,
    rt: Handle,
    atuais: Arc<RwLock<PerifericosEscolhidos>>,
    gravando: Arc<Mutex<()>>,
}

impl PerifericosRepositorio {
    /// Lê a escolha guardada (sem as preferências, o padrão de cada tipo).
    pub fn new(preferencias: Option<Arc<PreferenciasStore>>, rt: Handle) -> Self {
        let guardados = preferencias.as_ref().map(|p| p.ler().perifericos()).unwrap_or_default();
        Self {
            preferencias,
            rt,
            atuais: Arc::new(RwLock::new(guardados)),
            gravando: Arc::new(Mutex::new(())),
        }
    }

    /// A escolha de agora.
    pub fn escolhidos(&self) -> PerifericosEscolhidos {
        self.atuais.read().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Escolhe `id` no `tipo` (`None`: o padrão do Windows). A mesma escolha não grava; a gravação
    /// vai às preferências fora da thread de quem chama. O registro leva só o tipo: o nome do
    /// periférico é do computador da pessoa.
    pub fn escolher(&self, tipo: TipoDePeriferico, id: Option<String>) {
        {
            let mut atuais = self.atuais.write().unwrap_or_else(PoisonError::into_inner);
            let antes = atuais.clone();
            atuais.escolher(tipo, id);
            if *atuais == antes {
                return;
            }
            tracing::info!(
                ?tipo,
                padrao = atuais.de(tipo).is_none(),
                "o periférico escolhido mudou"
            );
        }
        let Some(preferencias) = self.preferencias.clone() else {
            return;
        };
        let atuais = Arc::clone(&self.atuais);
        let gravando = Arc::clone(&self.gravando);
        self.rt.spawn_blocking(move || {
            // Uma gravação de cada vez, cada uma com a escolha de quando grava: a que grava por
            // último leva a última escolha (duas ao mesmo tempo deixariam a velha por cima).
            let _vez = gravando.lock().unwrap_or_else(PoisonError::into_inner);
            let escolhidos = atuais.read().unwrap_or_else(PoisonError::into_inner).clone();
            if let Err(erro) = preferencias.alterar(|p| p.guardar_perifericos(&escolhidos)) {
                tracing::warn!(%erro, "a escolha dos periféricos não foi guardada: volta a de antes na próxima abertura");
            }
        });
    }
}
