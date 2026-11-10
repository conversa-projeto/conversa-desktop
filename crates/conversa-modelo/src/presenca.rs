//! A presença dos contatos (≈ K `core/model` `Presenca.kt`; doc 01 §15.1): ativo, ausente ou
//! offline, e o "visto por último". O que muda pelo socket (o 60, o 63) entra com a presença da
//! Etapa 2; a 1.15 só relê a lista na ressincronização.

use time::OffsetDateTime;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EstadoPresenca {
    Ativo,
    Ausente,
    Offline,
}

impl EstadoPresenca {
    /// O texto do servidor (`ativo`, `ausente`, `offline`); outro valor = `None`.
    pub fn de(texto: &str) -> Option<Self> {
        match texto {
            "ativo" => Some(Self::Ativo),
            "ausente" => Some(Self::Ausente),
            "offline" => Some(Self::Offline),
            _ => None,
        }
    }
}

/// O estado de um contato. `visto_em` vem `None` quando a pessoa esconde.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PresencaContato {
    pub estado: EstadoPresenca,
    pub visto_em: Option<OffsetDateTime>,
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn os_textos_do_servidor() {
        assert_eq!(EstadoPresenca::de("ativo"), Some(EstadoPresenca::Ativo));
        assert_eq!(EstadoPresenca::de("ausente"), Some(EstadoPresenca::Ausente));
        assert_eq!(EstadoPresenca::de("offline"), Some(EstadoPresenca::Offline));
        assert_eq!(EstadoPresenca::de("Ativo"), None, "como o Kotlin: o texto exato");
        assert_eq!(EstadoPresenca::de(""), None);
    }
}
