//! Os valores que não podem ir ao registro (CLAUDE.md, "Segurança"): o `Debug` deles esconde o que
//! importa, para um `{:?}` esquecido num `tracing` não vazar nada.

use std::fmt;

use serde::{Deserialize, Serialize};

/// Uma senha ou credencial que vem do servidor (a do SIP, a do TURN, a chave do FCM): o `Debug`
/// mostra `***`. O texto só pelo [`Segredo::valor`].
#[derive(Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Segredo(String);

impl Segredo {
    pub fn new(valor: impl Into<String>) -> Self {
        Self(valor.into())
    }

    pub fn valor(&self) -> &str {
        &self.0
    }

    pub fn esta_vazio(&self) -> bool {
        self.0.is_empty()
    }
}

impl fmt::Debug for Segredo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Segredo(***)")
    }
}

/// Uma URL assinada do MinIO (o avatar, o anexo, o upload; vale 300 ou 600 s, doc 01 §8): a
/// assinatura e a credencial estão na *query*, e o `Debug` mostra o endereço sem ela.
#[derive(Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct UrlAssinada(String);

impl UrlAssinada {
    pub fn new(url: impl Into<String>) -> Self {
        Self(url.into())
    }

    pub fn como_texto(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for UrlAssinada {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0.split_once('?') {
            Some((endereco, _)) => write!(f, "UrlAssinada({endereco:?} + ?…)"),
            None => write!(f, "UrlAssinada({:?})", self.0),
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_debug_nao_mostra_o_segredo_nem_a_assinatura() {
        let segredo = Segredo::new("senha-do-sip");
        assert_eq!(format!("{segredo:?}"), "Segredo(***)");
        assert_eq!(segredo.valor(), "senha-do-sip");

        let url = UrlAssinada::new("https://s/storage/chat/x.jpg?X-Amz-Credential=AK1&X-Amz-Signature=abc");
        let texto = format!("{url:?}");
        assert!(!texto.contains("AK1") && !texto.contains("abc"), "{texto}");
        assert!(texto.contains("/storage/chat/x.jpg"), "{texto}");
        assert!(url.como_texto().ends_with("Signature=abc"));
    }

    #[test]
    fn o_json_e_o_texto_puro() {
        let url: UrlAssinada = serde_json::from_str(r#""https://s/a?b=1""#).expect("url");
        assert_eq!(url.como_texto(), "https://s/a?b=1");
        assert_eq!(serde_json::to_string(&Segredo::new("x")).expect("json"), r#""x""#);
    }
}
