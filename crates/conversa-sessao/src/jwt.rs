//! O `exp` do JWT (DSK-38): o servidor não renova o token (S13), então o app avisa antes de ele
//! vencer (FC-202) e pede o login de novo. Só a leitura da carga: a assinatura é do servidor, e o
//! app não tem como (nem por que) conferir.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use conversa_modelo::sessao::Sessao;
use time::OffsetDateTime;

/// Quando o token vence (`exp`, segundos desde 1970). `None` se o token não é um JWT legível ou
/// não tem `exp`.
pub fn expiracao_do_token(token: &str) -> Option<OffsetDateTime> {
    let mut partes = token.split('.');
    let (_cabecalho, carga, _assinatura) = (partes.next()?, partes.next()?, partes.next()?);
    if partes.next().is_some() {
        return None;
    }
    let bytes = URL_SAFE_NO_PAD.decode(carga.trim_end_matches('=')).ok()?;
    let json: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    let exp = json.get("exp")?;
    let segundos = exp
        .as_i64()
        .or_else(|| exp.as_f64().filter(|s| s.is_finite()).map(|s| s.floor() as i64))?;
    OffsetDateTime::from_unix_timestamp(segundos).ok()
}

/// Quando a sessão vence (o `exp` do token dela).
pub fn expiracao(sessao: &Sessao) -> Option<OffsetDateTime> {
    expiracao_do_token(sessao.token.valor())
}

#[cfg(test)]
mod testes {
    use super::*;
    use time::macros::datetime;

    fn token(carga: &str) -> String {
        format!("eyJhbGciOiJIUzI1NiJ9.{}.YXNzaW5hdHVyYQ", URL_SAFE_NO_PAD.encode(carga))
    }

    #[test]
    fn le_o_exp() {
        let exp = token(r#"{"sub":"7","iss":"conversa.login","iat":1791244800,"exp":1791288000}"#);
        assert_eq!(expiracao_do_token(&exp), Some(datetime!(2026-10-06 12:00:00 UTC)));
        // Em número com fração e com o `=` no fim (base64 com preenchimento).
        let fracao = token(r#"{"exp":1791288000.9}"#);
        assert_eq!(expiracao_do_token(&fracao), Some(datetime!(2026-10-06 12:00:00 UTC)));
        let com_igual = format!("eyJhbGciOiJIUzI1NiJ9.{}==.x", URL_SAFE_NO_PAD.encode(r#"{"exp":1}"#));
        assert_eq!(expiracao_do_token(&com_igual), Some(datetime!(1970-01-01 00:00:01 UTC)));
    }

    #[test]
    fn sem_exp_ou_ilegivel_e_nenhum() {
        // O token das *fixtures* não tem `exp`.
        assert_eq!(
            expiracao_do_token(
                "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiI3IiwiaXNzIjoiY29udmVyc2EubG9naW4ifQ.YXNzaW5hdHVyYS1mYWxzYQ"
            ),
            None
        );
        assert_eq!(expiracao_do_token(""), None);
        assert_eq!(expiracao_do_token("a.b"), None);
        assert_eq!(expiracao_do_token("a.b.c.d"), None);
        assert_eq!(expiracao_do_token("a.!!!.c"), None);
        assert_eq!(expiracao_do_token(&token("não é json")), None);
        assert_eq!(expiracao_do_token(&token(r#"{"exp":"amanhã"}"#)), None);
        assert_eq!(expiracao_do_token(&token(r#"{"exp":1e300}"#)), None);
    }
}
