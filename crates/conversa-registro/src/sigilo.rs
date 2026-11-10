use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, LazyLock, PoisonError, RwLock};

use regex::Regex;

/// Segredos curtos demais ficam de fora: trocariam pedaços comuns do texto.
const TAMANHO_MINIMO: usize = 6;

// Invariante: os dois padrões são constantes e válidos (o teste do módulo os usa); um erro aqui é
// de programação, não de execução.
#[allow(
    clippy::expect_used,
    reason = "invariante: padrão constante, usado pelos testes do módulo"
)]
static BEARER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(Bearer\s+)[A-Za-z0-9._~+/=-]+").expect("padrão constante do Bearer"));

#[allow(
    clippy::expect_used,
    reason = "invariante: padrão constante, usado pelos testes do módulo"
)]
static CHAVE_SENSIVEL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r#"(?i)((?:token|senha|password|passwd|secret|segredo|signature|credential|authorization|apikey|api_key)"#,
        r#"[A-Za-z_-]*["']?\s*[=:]\s*["']?)[^\s&"',;}]+"#,
    ))
    .expect("padrão constante das chaves sensíveis")
});

/// O que nunca entra no registro (≈ `Sigilo` do Kotlin). Quem registra já não passa token, senha nem
/// texto de mensagem; isto é a segunda barreira, aplicada a toda linha:
/// - os segredos em uso ([`guardar`](Self::guardar): o token da sessão, as credenciais do TURN)
///   viram `***` onde aparecerem;
/// - `Bearer …` e os valores de chaves sensíveis (`token=`, `"senha":`, `X-Amz-Signature=`…) também.
///
/// Os clones compartilham os segredos: o [`Registro`](crate::Registro) tem um, e quem conhece um
/// segredo (a sessão, a chamada) o guarda pelo clone que recebeu.
#[derive(Clone, Default)]
pub struct Sigilo {
    segredos: Arc<RwLock<HashMap<String, String>>>,
}

impl Sigilo {
    pub fn new() -> Self {
        Self::default()
    }

    /// Guarda (ou troca) o segredo `chave`; `None` esquece.
    pub fn guardar(&self, chave: &str, valor: Option<&str>) {
        let mut segredos = self.segredos.write().unwrap_or_else(PoisonError::into_inner);
        match valor {
            Some(v) if v.chars().count() >= TAMANHO_MINIMO => {
                segredos.insert(chave.to_string(), v.to_string());
            }
            _ => {
                segredos.remove(chave);
            }
        }
    }

    /// O texto sem os segredos guardados, sem o `Bearer …` e sem os valores das chaves sensíveis.
    pub fn esconder(&self, texto: &str) -> String {
        let mut resultado = texto.to_string();
        {
            let segredos = self.segredos.read().unwrap_or_else(PoisonError::into_inner);
            for segredo in segredos.values() {
                if resultado.contains(segredo.as_str()) {
                    resultado = resultado.replace(segredo.as_str(), "***");
                }
            }
        }
        let resultado = BEARER.replace_all(&resultado, "${1}***");
        CHAVE_SENSIVEL.replace_all(&resultado, "${1}***").into_owned()
    }
}

/// Nunca mostra os segredos, só quantos são.
impl fmt::Debug for Sigilo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let quantos = self.segredos.read().map(|s| s.len()).unwrap_or_default();
        f.debug_struct("Sigilo").field("segredos", &quantos).finish()
    }
}

/// Um valor que nunca aparece no registro: o `Debug` e o `Display` mostram `***`. Serve para o que
/// tem de passar por um campo de nome comum (`tracing::info!(valor = %Sigiloso(&x), …)`); os campos
/// de nome sensível (`texto`, `conteudo`…) já saem como `***` pela [`CamadaDoRegistro`](crate::CamadaDoRegistro).
pub struct Sigiloso<T>(pub T);

impl<T> fmt::Debug for Sigiloso<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("***")
    }
}

impl<T> fmt::Display for Sigiloso<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("***")
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nao_vaza_token_senha_nem_assinatura() {
        let sigilo = Sigilo::new();
        sigilo.guardar("token", Some("abc123def456"));

        assert_eq!(sigilo.esconder("login com abc123def456 ok"), "login com *** ok");
        assert!(!sigilo.esconder("Authorization: Bearer eyJhbGciOi.x.y").contains("eyJ"));
        assert_eq!(
            sigilo.esconder(r#"{"login":"ana","senha":"segredo1"}"#),
            r#"{"login":"ana","senha":"***"}"#
        );
        assert_eq!(
            sigilo.esconder("/storage/a.jpg?X-Amz-Expires=600&X-Amz-Signature=9f8e7d&X-Amz-Credential=AK%2F1"),
            "/storage/a.jpg?X-Amz-Expires=600&X-Amz-Signature=***&X-Amz-Credential=***"
        );
        assert_eq!(sigilo.esconder("?token=zzz&id=3"), "?token=***&id=3");
    }

    #[test]
    fn texto_comum_passa_inteiro() {
        let sigilo = Sigilo::new();
        sigilo.guardar("token", Some("abc"));
        assert_eq!(
            sigilo.esconder("Token não informado (401)"),
            "Token não informado (401)"
        );
        assert_eq!(sigilo.esconder("abc: conversa 8"), "abc: conversa 8");
    }

    #[test]
    fn esquecer_tira_o_segredo_e_os_clones_compartilham() {
        let sigilo = Sigilo::new();
        let da_sessao = sigilo.clone();
        da_sessao.guardar("token", Some("segredo-da-sessao"));
        assert_eq!(sigilo.esconder("x segredo-da-sessao y"), "x *** y");
        da_sessao.guardar("token", None);
        assert_eq!(sigilo.esconder("x segredo-da-sessao y"), "x segredo-da-sessao y");
    }

    #[test]
    fn o_debug_nao_mostra_os_segredos() {
        let sigilo = Sigilo::new();
        sigilo.guardar("token", Some("abc123def456"));
        let texto = format!("{sigilo:?} {:?} {}", Sigiloso("olá, tudo bem?"), Sigiloso(42));
        assert_eq!(texto, "Sigilo { segredos: 1 } *** ***");
    }
}
