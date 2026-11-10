//! A sessão de quem entrou (≈ `Sessao.kt`).

use crate::Segredo;

/// A sessão do usuário logado. O token JWT vale 12 h e não tem renovação no servidor (contrato §2.2,
/// S13): ao vencer ou ao receber 401, a sessão acaba e a pessoa entra de novo. **A senha nunca é
/// guardada** (D13): não há campo para ela.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sessao {
    /// O JWT; o `Debug` mostra `***`.
    pub token: Segredo,
    pub usuario_id: i64,
    pub nome: String,
    pub email: Option<String>,
    pub telefone: Option<String>,
    pub avatar_identificador: Option<String>,
    /// O dispositivo devolvido no login, reenviado no próximo (contrato §2.1, DSK-40).
    pub dispositivo_id: Option<i64>,
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_debug_nao_mostra_o_token() {
        let sessao = Sessao {
            token: Segredo::new("eyJ.token.secreto"),
            usuario_id: 7,
            nome: "Ana".into(),
            email: None,
            telefone: None,
            avatar_identificador: None,
            dispositivo_id: Some(12),
        };
        let texto = format!("{sessao:?}");
        assert!(!texto.contains("secreto"), "{texto}");
        assert!(texto.contains("usuario_id: 7"), "{texto}");
    }
}
