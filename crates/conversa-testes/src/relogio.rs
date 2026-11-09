use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use conversa_modelo::Relogio;
use time::{Duration, OffsetDateTime};

/// Um [`Relogio`] que só anda quando o teste manda (≈ o `Clock.fixed`/`Clock` anônimo dos testes do
/// Kotlin, que aqui também avança). Os clones compartilham a mesma hora: o teste guarda um e entrega
/// outro ao código testado.
#[derive(Debug, Clone)]
pub struct RelogioControlado {
    agora: Arc<Mutex<OffsetDateTime>>,
}

impl RelogioControlado {
    /// Um relógio parado em `inicio` (convertido para UTC).
    pub fn em(inicio: OffsetDateTime) -> Self {
        Self {
            agora: Arc::new(Mutex::new(inicio.to_offset(time::UtcOffset::UTC))),
        }
    }

    /// Avança (ou volta, com uma duração negativa) a hora.
    pub fn avancar(&self, quanto: Duration) {
        let mut agora = self.trava();
        *agora += quanto;
    }

    /// Põe o relógio em `quando` (convertido para UTC).
    pub fn definir(&self, quando: OffsetDateTime) {
        *self.trava() = quando.to_offset(time::UtcOffset::UTC);
    }

    fn trava(&self) -> MutexGuard<'_, OffsetDateTime> {
        // Um teste que entrou em pânico com a trava não estraga a hora: ela continua válida.
        self.agora.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Relogio for RelogioControlado {
    fn agora(&self) -> OffsetDateTime {
        *self.trava()
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use time::macros::datetime;

    #[test]
    fn fica_parado_ate_o_teste_mandar_andar() {
        let relogio = RelogioControlado::em(datetime!(2026-11-09 12:00:00 UTC));
        assert_eq!(relogio.agora(), datetime!(2026-11-09 12:00:00 UTC));
        relogio.avancar(Duration::seconds(30));
        assert_eq!(relogio.agora(), datetime!(2026-11-09 12:00:30 UTC));
    }

    #[test]
    fn os_clones_compartilham_a_hora() {
        let relogio = RelogioControlado::em(datetime!(2026-11-09 12:00:00 UTC));
        let do_codigo: Box<dyn Relogio> = Box::new(relogio.clone());
        relogio.definir(datetime!(2026-11-10 08:15:00 -3));
        assert_eq!(do_codigo.agora(), datetime!(2026-11-10 11:15:00 UTC));
        assert_eq!(do_codigo.agora().offset(), time::UtcOffset::UTC);
    }
}
