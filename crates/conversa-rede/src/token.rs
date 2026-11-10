//! O token da sessão (o JWT do `POST /login`, doc 01 §2.2), num tipo próprio para que nenhum
//! `{:?}` o mostre por engano (CLAUDE.md, "Segurança": nunca registrar o token).

use std::fmt;

use serde::Deserialize;

/// O token da sessão. O `Debug` não mostra o valor, e não há `Display`: quem precisa do texto (o
/// cabeçalho `Authorization`, o login do WebSocket, a sessão cifrada da 1.12) pede
/// [`Token::valor`].
#[derive(Clone, PartialEq, Eq, Deserialize)]
#[serde(transparent)]
pub struct Token(String);

impl Token {
    pub fn new(valor: impl Into<String>) -> Self {
        Self(valor.into())
    }

    /// O texto do token, para mandar ao servidor ou guardar cifrado. Nunca no registro.
    pub fn valor(&self) -> &str {
        &self.0
    }

    /// Vazio ou só espaços: o servidor não mandou token (login inválido).
    pub fn esta_vazio(&self) -> bool {
        self.0.trim().is_empty()
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Token(***)")
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_debug_nao_mostra_o_valor() {
        let token = Token::new("eyJhbGciOi.segredo");
        assert_eq!(format!("{token:?}"), "Token(***)");
        assert_eq!(format!("{:?}", Some(&token)), "Some(Token(***))");
        assert_eq!(token.valor(), "eyJhbGciOi.segredo");
    }

    #[test]
    fn le_do_json_como_texto() {
        let token: Token = serde_json::from_str("\"abc\"").expect("token");
        assert_eq!(token.valor(), "abc");
        assert!(Token::new("  ").esta_vazio());
        assert!(!token.esta_vazio());
    }
}
