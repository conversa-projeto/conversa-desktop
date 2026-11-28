//! O microfone sem som na chamada (registro `2026-11-28-62`): a regra do aviso "Seu microfone não
//! está captando som", sem a mídia nem a tela. O gerenciador lê o áudio que a publicação manda (as
//! estatísticas da conexão, pela [`MidiaChamada::audio_enviado`](crate::MidiaChamada::audio_enviado))
//! a cada [`INTERVALO_DO_MICROFONE`] e passa cada amostra para a [`VigiaDoMicrofone`], que diz se
//! o aviso aparece.
//!
//! - **Só vigia** com a chamada ativa, o microfone aberto e ligado (não mudo) e a publicação
//!   conectada (as estatísticas vieram). Fora disso, o aviso some e a conta recomeça: ficar mudo de
//!   propósito nunca avisa.
//! - **Sem som** é a amostra em que o `totalAudioEnergy` não cresceu e o `audioLevel` está perto de
//!   zero. Sem o `media-source` nas estatísticas (o nível e a energia não dizem nada), vale o
//!   `outbound-rtp`: sem som é não ter saído pacote novo.
//! - **Avisa** depois de [`SEM_SOM_POR`] seguidos sem som; a primeira amostra com som tira o aviso.

use std::time::Duration;

use tokio::time::Instant;

/// De quanto em quanto o gerenciador lê o áudio enviado.
pub const INTERVALO_DO_MICROFONE: Duration = Duration::from_secs(1);
/// Sem som por isso seguido, com o microfone ligado, o aviso aparece.
pub const SEM_SOM_POR: Duration = Duration::from_secs(5);
/// O `audioLevel` acima disto é som (o nível vai de 0 a 1; o ruído de um microfone de verdade passa
/// disto, e o microfone parado dá zero).
pub const NIVEL_MINIMO: f64 = 0.000_1;

/// O áudio que a publicação está mandando (as estatísticas da conexão): só os números.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AudioDoMicrofone {
    /// O `media-source` de áudio apareceu nas estatísticas.
    pub com_fonte: bool,
    /// O `audioLevel` (0 a 1).
    pub nivel: f64,
    /// O `totalAudioEnergy`: cresce enquanto o microfone capta som.
    pub energia_total: f64,
    /// O `packetsSent` e o `bytesSent` do `outbound-rtp` de áudio.
    pub pacotes: u64,
    pub bytes: u64,
}

/// A regra do aviso, amostra a amostra.
#[derive(Debug, Clone, Default)]
pub struct VigiaDoMicrofone {
    anterior: Option<AudioDoMicrofone>,
    sem_som_desde: Option<Instant>,
    avisando: bool,
}

impl VigiaDoMicrofone {
    /// Mais uma amostra: `vigiar` diz se a chamada está ativa com o microfone ligado; `audio`, o
    /// que as estatísticas disseram (`None`: sem publicação conectada, ou não vieram). Devolve se o
    /// aviso fica à mostra.
    pub fn amostra(&mut self, agora: Instant, vigiar: bool, audio: Option<AudioDoMicrofone>) -> bool {
        let anterior = std::mem::replace(&mut self.anterior, audio);
        let Some(audio) = audio.filter(|_| vigiar) else {
            self.sem_som_desde = None;
            self.avisando = false;
            return false;
        };
        let com_som = if audio.com_fonte {
            audio.nivel > NIVEL_MINIMO || anterior.is_some_and(|a| audio.energia_total > a.energia_total)
        } else {
            anterior.is_some_and(|a| audio.pacotes > a.pacotes)
        };
        if com_som {
            self.sem_som_desde = None;
            self.avisando = false;
        } else {
            let desde = *self.sem_som_desde.get_or_insert(agora);
            self.avisando = agora.duration_since(desde) >= SEM_SOM_POR;
        }
        self.avisando
    }

    /// O aviso está à mostra.
    pub fn avisando(&self) -> bool {
        self.avisando
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn com_fonte(nivel: f64, energia_total: f64, pacotes: u64) -> Option<AudioDoMicrofone> {
        Some(AudioDoMicrofone {
            com_fonte: true,
            nivel,
            energia_total,
            pacotes,
            bytes: pacotes * 80,
        })
    }

    #[test]
    fn o_nivel_zero_por_cinco_segundos_com_o_microfone_ligado_avisa() {
        let mut vigia = VigiaDoMicrofone::default();
        let t0 = Instant::now();
        for s in 0..5 {
            assert!(
                !vigia.amostra(t0 + Duration::from_secs(s), true, com_fonte(0.0, 0.0, 50 * s)),
                "ainda não: {s} s"
            );
        }
        assert!(vigia.amostra(t0 + Duration::from_secs(5), true, com_fonte(0.0, 0.0, 250)));
    }

    #[test]
    fn o_som_que_volta_tira_o_aviso_e_o_mudo_nunca_avisa() {
        let mut vigia = VigiaDoMicrofone::default();
        let t0 = Instant::now();
        for s in 0..=5 {
            vigia.amostra(t0 + Duration::from_secs(s), true, com_fonte(0.0, 0.0, 0));
        }
        assert!(vigia.avisando());
        // A energia cresce: o som voltou.
        assert!(!vigia.amostra(t0 + Duration::from_secs(6), true, com_fonte(0.0, 0.02, 0)));
        // Mudo de propósito, sem som nenhum por muito tempo: nada.
        for s in 7..20 {
            assert!(!vigia.amostra(t0 + Duration::from_secs(s), false, com_fonte(0.0, 0.02, 0)));
        }
        // Ligado de novo: a conta recomeça do zero.
        assert!(!vigia.amostra(t0 + Duration::from_secs(20), true, com_fonte(0.0, 0.02, 0)));
        assert!(!vigia.amostra(t0 + Duration::from_secs(24), true, com_fonte(0.0, 0.02, 0)));
        assert!(vigia.amostra(t0 + Duration::from_secs(25), true, com_fonte(0.0, 0.02, 0)));
    }

    #[test]
    fn sem_as_estatisticas_nao_avisa_e_sem_a_fonte_valem_os_pacotes() {
        let mut vigia = VigiaDoMicrofone::default();
        let t0 = Instant::now();
        for s in 0..10 {
            assert!(!vigia.amostra(t0 + Duration::from_secs(s), true, None));
        }
        let sem_fonte = |pacotes| {
            Some(AudioDoMicrofone {
                pacotes,
                ..AudioDoMicrofone::default()
            })
        };
        // Os pacotes saindo: sem aviso, mesmo com o nível e a energia em zero.
        for s in 10..20 {
            assert!(!vigia.amostra(t0 + Duration::from_secs(s), true, sem_fonte(50 * s)));
        }
        // Os pacotes param (a amostra dos 20 s ainda viu os 50 últimos saírem).
        for s in 20..26 {
            assert!(!vigia.amostra(t0 + Duration::from_secs(s), true, sem_fonte(1_000)));
        }
        assert!(vigia.amostra(t0 + Duration::from_secs(26), true, sem_fonte(1_000)));
    }

    #[test]
    fn um_nivel_acima_do_minimo_e_som_mesmo_sem_a_energia_crescer() {
        let mut vigia = VigiaDoMicrofone::default();
        let t0 = Instant::now();
        for s in 0..10 {
            assert!(!vigia.amostra(t0 + Duration::from_secs(s), true, com_fonte(0.01, 0.5, 0)));
        }
    }
}
