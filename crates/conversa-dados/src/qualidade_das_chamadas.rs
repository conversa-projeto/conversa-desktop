//! A qualidade das chamadas escolhida (TODO 8.14, FC-807, CFG-06, CHA-20; ≈ K `core/data`
//! `preferencias/PreferenciasRepositorio.kt`, o `chamada`): a aba Chamadas e dispositivos ›
//! Qualidade, guardada nas preferências deste computador (`Preferencias::config_chamada`, no texto
//! do Kotlin), para todas as contas. Quem a leva à mídia da chamada em andamento é o
//! `conversa-chamada` (o `seguir_a_qualidade`), pelo [`QualidadeDasChamadasRepositorio::assinar`].
//!
//! Como os periféricos (8.20): a escolha vale na hora, e a gravação, fora da thread de quem muda,
//! leva a de quando grava (a última ganha).

use std::sync::{Arc, Mutex, PoisonError};

use conversa_modelo::config_chamada::ConfigChamada;
use conversa_sessao::PreferenciasStore;
use tokio::runtime::Handle;
use tokio::sync::watch;

use crate::Estado;

/// A qualidade escolhida e a gravação dela. Clonar é barato (os clones são o mesmo).
#[derive(Clone)]
pub struct QualidadeDasChamadasRepositorio {
    preferencias: Option<Arc<PreferenciasStore>>,
    rt: Handle,
    atual: Arc<Estado<ConfigChamada>>,
    gravando: Arc<Mutex<()>>,
}

impl QualidadeDasChamadasRepositorio {
    /// Lê a guardada (sem as preferências, ou sem o texto, o padrão).
    pub fn new(preferencias: Option<Arc<PreferenciasStore>>, rt: Handle) -> Self {
        let texto = preferencias.as_ref().and_then(|p| p.ler().config_chamada);
        Self {
            preferencias,
            rt,
            atual: Arc::new(Estado::new(ConfigChamada::de_texto(texto.as_deref()))),
            gravando: Arc::new(Mutex::new(())),
        }
    }

    /// A qualidade de agora.
    pub fn atual(&self) -> ConfigChamada {
        self.atual.atual()
    }

    /// Quem leva a qualidade à mídia: o valor de agora no `borrow()` e cada troca no `changed()`.
    pub fn assinar(&self) -> watch::Receiver<ConfigChamada> {
        self.atual.assinar()
    }

    /// Troca a qualidade. Vale na hora; a mesma de agora não grava (`false`). A gravação vai às
    /// preferências fora da thread de quem chama.
    pub fn definir(&self, config: ConfigChamada) -> bool {
        if !self.atual.definir(config) {
            return false;
        }
        tracing::info!(config = %config.para_texto(), "a qualidade das chamadas mudou");
        self.gravar();
        true
    }

    /// "Restaurar padrão": volta aos padrões do web no computador.
    pub fn restaurar_padrao(&self) -> bool {
        self.definir(ConfigChamada::PADRAO)
    }

    fn gravar(&self) {
        let Some(preferencias) = self.preferencias.clone() else {
            return;
        };
        let atual = Arc::clone(&self.atual);
        let gravando = Arc::clone(&self.gravando);
        self.rt.spawn_blocking(move || {
            // Uma gravação de cada vez, cada uma com a de quando grava: a última leva a última.
            let _vez = gravando.lock().unwrap_or_else(PoisonError::into_inner);
            let texto = atual.atual().para_texto();
            if let Err(erro) = preferencias.alterar(|p| p.config_chamada = Some(texto)) {
                tracing::warn!(%erro, "a qualidade das chamadas não foi guardada: volta a de antes na próxima abertura");
            }
        });
    }
}
