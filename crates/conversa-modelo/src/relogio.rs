use time::OffsetDateTime;

/// A hora atual, em UTC. O núcleo pergunta a hora a um `Relogio`, nunca direto ao sistema, para os
/// testes controlarem o tempo (≈ o `java.time.Clock` que o Kotlin injeta nos repositórios e
/// *ViewModels*). O relógio controlado dos testes está no `conversa-testes`.
pub trait Relogio: Send + Sync {
    fn agora(&self) -> OffsetDateTime;
}

/// O relógio do sistema.
#[derive(Debug, Clone, Copy, Default)]
pub struct RelogioDoSistema;

impl Relogio for RelogioDoSistema {
    fn agora(&self) -> OffsetDateTime {
        OffsetDateTime::now_utc()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_relogio_do_sistema_da_a_hora_em_utc() {
        let antes = OffsetDateTime::now_utc();
        let agora = RelogioDoSistema.agora();
        assert_eq!(agora.offset(), time::UtcOffset::UTC);
        assert!(agora >= antes);
    }
}
