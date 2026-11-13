//! A regra D14 (doc 07 D14; doc 08 §2.2, item 3; FC-609): enquanto o servidor não tiver o S2/S18,
//! o desktop conectado tira o *push* dos outros aparelhos da pessoa (o servidor não manda *push* a
//! quem tem um socket aberto). Por isso o socket fecha quando ela está longe do computador, e o
//! celular volta a receber.

use std::time::Duration;

/// Sem teclado nem mouse por isso, a pessoa está longe do computador e o socket fecha (os 10 min
/// do doc 08 §2.2, item 3; a D13 do FMX).
pub const TEMPO_LONGE: Duration = Duration::from_secs(10 * 60);

/// Por que a regra fecha o socket.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotivoDoFechamento {
    /// O computador vai dormir (ou já dorme).
    Suspenso,
    /// A sessão do Windows está bloqueada (Win+L, ou o protetor de tela com senha).
    SessaoBloqueada,
    /// Sem entrada há [`TEMPO_LONGE`] ou mais.
    Longe,
}

impl MotivoDoFechamento {
    /// O motivo de agora (`None`: a pessoa está no computador, e o socket fica aberto). Com
    /// chamada, nunca fecha: a chamada precisa do socket (os sinais, o 52 e o 53).
    pub fn de(suspenso: bool, sessao_bloqueada: bool, longe: bool, em_chamada: bool) -> Option<Self> {
        if em_chamada {
            None
        } else if suspenso {
            Some(Self::Suspenso)
        } else if sessao_bloqueada {
            Some(Self::SessaoBloqueada)
        } else if longe {
            Some(Self::Longe)
        } else {
            None
        }
    }

    /// O nome no registro.
    pub fn nome(self) -> &'static str {
        match self {
            Self::Suspenso => "suspenso",
            Self::SessaoBloqueada => "sessão bloqueada",
            Self::Longe => "sem entrada",
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_motivo_de_fechar() {
        use MotivoDoFechamento::*;
        assert_eq!(
            MotivoDoFechamento::de(false, false, false, false),
            None,
            "no computador"
        );
        assert_eq!(MotivoDoFechamento::de(true, false, false, false), Some(Suspenso));
        assert_eq!(MotivoDoFechamento::de(false, true, false, false), Some(SessaoBloqueada));
        assert_eq!(MotivoDoFechamento::de(false, false, true, false), Some(Longe));
        // Mais de um: o mais forte vai ao registro.
        assert_eq!(MotivoDoFechamento::de(true, true, true, false), Some(Suspenso));
        assert_eq!(MotivoDoFechamento::de(false, true, true, false), Some(SessaoBloqueada));
        // Com chamada, nunca fecha.
        for suspenso in [false, true] {
            for bloqueada in [false, true] {
                for longe in [false, true] {
                    assert_eq!(MotivoDoFechamento::de(suspenso, bloqueada, longe, true), None);
                }
            }
        }
        assert_eq!(TEMPO_LONGE, Duration::from_secs(600));
    }
}
