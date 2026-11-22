//! O tema do app (TODO 8.13, FC-805, CFG-02, DSK-13; ≈ K `core/model` `Aparencia.kt`; W
//! `composables/useTheme.ts`): seguir o Windows, sempre claro ou sempre escuro, guardado nas
//! preferências deste computador (`Preferencias::tema`), como o web guarda no navegador.
//!
//! O padrão é o [`PreferenciaTema::Claro`], como no Kotlin, e não o do sistema (o web segue o
//! `prefers-color-scheme` sem escolha): o escuro ainda é a **proposta** do `docs/design/cores.md`
//! §7.5, e o app fica como sempre foi até a pessoa escolher.

/// A escolha do tema.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PreferenciaTema {
    /// O tema dos apps do Windows (o `AppsUseLightTheme`), acompanhando a troca com o app aberto.
    Sistema,
    #[default]
    Claro,
    Escuro,
}

impl PreferenciaTema {
    /// Todas, na ordem da tela.
    pub const TODAS: [Self; 3] = [Self::Claro, Self::Escuro, Self::Sistema];

    /// A chave guardada nas preferências (as do Kotlin).
    pub fn chave(self) -> &'static str {
        match self {
            Self::Sistema => "sistema",
            Self::Claro => "claro",
            Self::Escuro => "escuro",
        }
    }

    /// A chave guardada → o tema; a desconhecida e a ausente são o padrão ([`Self::Claro`]).
    pub fn de(chave: Option<&str>) -> Self {
        Self::TODAS
            .into_iter()
            .find(|tema| Some(tema.chave()) == chave)
            .unwrap_or_default()
    }

    /// Escuro de fato, dado o tema dos apps do Windows agora (`None`: sem o valor, o Windows antigo
    /// ou outro sistema, conta como claro).
    pub fn escuro(self, sistema_escuro: Option<bool>) -> bool {
        match self {
            Self::Sistema => sistema_escuro.unwrap_or(false),
            Self::Claro => false,
            Self::Escuro => true,
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_sistema_segue_o_windows_e_claro_e_escuro_fixam() {
        assert!(PreferenciaTema::Sistema.escuro(Some(true)));
        assert!(!PreferenciaTema::Sistema.escuro(Some(false)));
        assert!(!PreferenciaTema::Claro.escuro(Some(true)));
        assert!(PreferenciaTema::Escuro.escuro(Some(false)));
        // Sem o valor do Windows, o claro.
        assert!(!PreferenciaTema::Sistema.escuro(None));
        assert!(PreferenciaTema::Escuro.escuro(None));
    }

    #[test]
    fn a_chave_desconhecida_ou_ausente_fica_no_padrao_claro() {
        assert_eq!(PreferenciaTema::de(Some("escuro")), PreferenciaTema::Escuro);
        assert_eq!(PreferenciaTema::de(Some("sistema")), PreferenciaTema::Sistema);
        assert_eq!(PreferenciaTema::de(Some("claro")), PreferenciaTema::Claro);
        assert_eq!(PreferenciaTema::de(Some("roxo")), PreferenciaTema::Claro);
        assert_eq!(PreferenciaTema::de(None), PreferenciaTema::Claro);
        for tema in PreferenciaTema::TODAS {
            assert_eq!(PreferenciaTema::de(Some(tema.chave())), tema, "a chave volta ao tema");
        }
    }
}
