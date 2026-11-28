//! Quem está falando na chamada (TODO 6.25, FC-720, CHA-19; W `composables/useFalaChamada.ts`): o
//! volume de cada um, medido a cada 100 ms, conta como fala acima de [`LIMIAR_DE_FALA`], e a
//! pessoa continua marcada por [`SEGURA_A_FALA`] depois de parar, para o anel não piscar entre as
//! palavras.
//!
//! Só a regra, sem a mídia: quem mede o nível (o `audioLevel` da libwebrtc, de 0 a 1, do microfone
//! e de cada trilha recebida) é a mídia, quando ela estiver ligada (6.4), e chama
//! [`DetectorDeFala::medir`]; a tela pinta o anel verde em quem está em [`DetectorDeFala::falando`].

use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

/// O volume (RMS, de 0 a 1) a partir do qual o som conta como fala (o `LIMIAR` do web).
pub const LIMIAR_DE_FALA: f32 = 0.02;
/// Quanto tempo a pessoa continua falando depois de parar (o `SEGURA_MS` do web).
pub const SEGURA_A_FALA: Duration = Duration::from_millis(400);
/// De quanto em quanto tempo o nível é medido (o `INTERVALO_MS` do web).
pub const INTERVALO_DA_FALA: Duration = Duration::from_millis(100);

/// A última vez que cada pessoa falou.
#[derive(Debug, Default, Clone)]
pub struct DetectorDeFala {
    ultima_fala: BTreeMap<i64, Instant>,
}

impl DetectorDeFala {
    pub fn new() -> Self {
        Self::default()
    }

    /// O nível de `usuario_id` medido `agora`: acima do limiar, conta como fala.
    pub fn medir(&mut self, usuario_id: i64, nivel: f32, agora: Instant) {
        if nivel > LIMIAR_DE_FALA {
            self.ultima_fala.insert(usuario_id, agora);
        }
    }

    /// A pessoa saiu da chamada (ou a trilha dela acabou): deixa de ser medida.
    pub fn esquecer(&mut self, usuario_id: i64) {
        self.ultima_fala.remove(&usuario_id);
    }

    /// Quem está falando `agora`: falou há no máximo [`SEGURA_A_FALA`].
    pub fn falando(&self, agora: Instant) -> BTreeSet<i64> {
        self.ultima_fala
            .iter()
            .filter(|&(_, &quando)| agora.saturating_duration_since(quando) <= SEGURA_A_FALA)
            .map(|(&id, _)| id)
            .collect()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn acima_do_limiar_conta_como_fala_e_abaixo_nao() {
        let inicio = Instant::now();
        let mut d = DetectorDeFala::new();
        d.medir(8, 0.5, inicio);
        d.medir(9, LIMIAR_DE_FALA, inicio);
        d.medir(7, 0.01, inicio);
        assert_eq!(d.falando(inicio), BTreeSet::from([8]));
    }

    #[test]
    fn segura_400_ms_depois_de_parar_para_nao_piscar_entre_as_palavras() {
        let inicio = Instant::now();
        let mut d = DetectorDeFala::new();
        d.medir(8, 0.3, inicio);
        // As medidas em silêncio não apagam a fala de antes.
        d.medir(8, 0.0, inicio + INTERVALO_DA_FALA);
        assert_eq!(d.falando(inicio + SEGURA_A_FALA), BTreeSet::from([8]));
        assert!(d.falando(inicio + SEGURA_A_FALA + Duration::from_millis(1)).is_empty());
        // Falou de novo: volta.
        d.medir(8, 0.3, inicio + Duration::from_secs(1));
        assert_eq!(d.falando(inicio + Duration::from_secs(1)), BTreeSet::from([8]));
    }

    #[test]
    fn quem_saiu_deixa_de_falar_na_hora() {
        let inicio = Instant::now();
        let mut d = DetectorDeFala::new();
        d.medir(8, 0.3, inicio);
        d.medir(7, 0.3, inicio);
        d.esquecer(8);
        assert_eq!(d.falando(inicio), BTreeSet::from([7]));
    }

    #[test]
    fn o_relogio_que_volta_nao_apaga_a_fala() {
        let inicio = Instant::now() + Duration::from_secs(5);
        let mut d = DetectorDeFala::new();
        d.medir(8, 0.3, inicio);
        assert_eq!(d.falando(inicio - Duration::from_secs(1)), BTreeSet::from([8]));
    }
}
