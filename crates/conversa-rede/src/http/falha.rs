//! O que pode dar errado numa requisição, do ponto de vista do transporte. A 1.9 (`ErroApi`)
//! classifica para a tela: sessão expirada, servidor indisponível, "aguarde"…

use std::error::Error;
use std::fmt;

use crate::tls::{CertificadoRecusado, certificado_recusado, descrever};

/// Até quanto do corpo de uma resposta de erro é guardado: o `{error}` do servidor e a página do
/// nginx cabem com folga.
pub(crate) const MAXIMO_DO_CORPO_DE_ERRO: usize = 64 * 1024;

/// Por que a requisição não deu certo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FalhaHttp {
    /// Ainda não há servidor configurado (a tela "Servidor", TODO 1.13). Nada foi enviado.
    SemServidor,
    /// A requisição não monta: o caminho, o endereço ou o corpo. É erro do código, não da rede, e
    /// nada foi enviado.
    RequisicaoInvalida(String),
    /// O servidor respondeu fora do 2xx (o 3xx também: o cliente não segue redirecionamento).
    Status(RespostaDeErro),
    /// O prazo acabou: para conectar ou numa leitura.
    Prazo,
    /// O certificado do servidor foi recusado (TODO 1.7). A tela mostra o guia do mkcert.
    Certificado(CertificadoRecusado),
    /// Sem conexão: DNS, TCP recusado, conexão que caiu antes da resposta. O texto tem as causas,
    /// sem o endereço (que pode ter a assinatura de uma URL ou o texto de uma pesquisa).
    Conexao(String),
    /// Veio 2xx, mas o corpo não é o JSON esperado (ou não é UTF-8). O texto diz onde e o que se
    /// esperava, sem os textos que vieram ([`sem_valores`]).
    RespostaInvalida(String),
}

impl FalhaHttp {
    /// Classifica o erro do `reqwest`, já sem o endereço.
    pub(crate) fn do_reqwest(erro: reqwest::Error) -> Self {
        let erro = erro.without_url();
        if let Some(recusa) = certificado_recusado(&erro) {
            return Self::Certificado(recusa);
        }
        if erro.is_timeout() {
            return Self::Prazo;
        }
        if erro.is_builder() {
            return Self::RequisicaoInvalida(descrever(&erro));
        }
        Self::Conexao(descrever(&erro))
    }

    /// O corpo de um 2xx que não se lê.
    pub(crate) fn do_json(erro: &serde_json::Error) -> Self {
        Self::RespostaInvalida(sem_valores(&erro.to_string()))
    }

    /// Vale tentar de novo (só um GET ou um HEAD): a conexão falhou antes da resposta. O prazo e o
    /// certificado não: o tempo dobraria, e o certificado não muda.
    pub(crate) fn pode_repetir(&self) -> bool {
        matches!(self, Self::Conexao(_))
    }
}

impl fmt::Display for FalhaHttp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SemServidor => f.write_str("servidor não configurado"),
            Self::RequisicaoInvalida(texto) => write!(f, "requisição inválida: {texto}"),
            Self::Status(resposta) => write!(f, "status {}", resposta.status),
            Self::Prazo => f.write_str("tempo esgotado"),
            Self::Certificado(recusa) => {
                write!(f, "certificado recusado ({:?}): {}", recusa.motivo, recusa.detalhe)
            }
            Self::Conexao(texto) => write!(f, "sem conexão: {texto}"),
            Self::RespostaInvalida(texto) => write!(f, "resposta inválida: {texto}"),
        }
    }
}

impl Error for FalhaHttp {}

/// O que veio numa resposta fora do 2xx.
#[derive(Clone, PartialEq, Eq)]
pub struct RespostaDeErro {
    pub status: u16,
    /// O `Content-Type` sem os parâmetros, em minúsculas (`application/json`, `text/html`).
    pub tipo: Option<String>,
    /// O corpo como texto (UTF-8, com o que não for trocado por `�`), até 64 kB.
    pub corpo: String,
}

impl RespostaDeErro {
    /// O texto do `{ "error": "..." }` do servidor (doc 01 §3), se o corpo for esse JSON.
    pub fn campo_error(&self) -> Option<String> {
        let valor: serde_json::Value = serde_json::from_str(&self.corpo).ok()?;
        valor.get("error")?.as_str().map(str::to_owned)
    }

    /// Uma página HTML (o nginx sem a API, ou no limite de login), e não a API.
    pub fn eh_html(&self) -> bool {
        self.tipo.as_deref() == Some("text/html") || self.corpo.trim_start().starts_with('<')
    }
}

/// Sem o corpo: o `Debug` vai parar em registro e em mensagem de teste.
impl fmt::Debug for RespostaDeErro {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RespostaDeErro")
            .field("status", &self.status)
            .field("tipo", &self.tipo)
            .field("corpo", &format_args!("{} B", self.corpo.len()))
            .finish()
    }
}

/// O erro do `serde_json` cita o texto que não serviu (`invalid type: string "…", expected i64`).
/// Esse texto pode ser o de uma mensagem: cada trecho entre aspas vira `"…"`. Os nomes entre
/// crases (o campo que faltou, `` missing field `token` ``) ficam: são do código.
pub(crate) fn sem_valores(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    let mut dentro = false;
    let mut escapado = false;
    for c in texto.chars() {
        if dentro {
            if escapado {
                escapado = false;
            } else if c == '\\' {
                escapado = true;
            } else if c == '"' {
                dentro = false;
                saida.push_str("…\"");
            }
            continue;
        }
        saida.push(c);
        if c == '"' {
            dentro = true;
        }
    }
    if dentro {
        saida.push('…');
    }
    saida
}

#[cfg(test)]
mod testes {
    use super::*;

    fn resposta(status: u16, tipo: Option<&str>, corpo: &str) -> RespostaDeErro {
        RespostaDeErro {
            status,
            tipo: tipo.map(str::to_owned),
            corpo: corpo.to_owned(),
        }
    }

    #[test]
    fn le_o_campo_error_e_reconhece_o_html() {
        let json = resposta(403, Some("application/json"), r#"{"error":"Acesso negado!"}"#);
        assert_eq!(json.campo_error().as_deref(), Some("Acesso negado!"));
        assert!(!json.eh_html());

        let html = resposta(502, Some("text/html"), "<html>Bad Gateway</html>");
        assert_eq!(html.campo_error(), None);
        assert!(html.eh_html());
        // Sem o tipo, pelo começo do corpo.
        assert!(resposta(503, None, "  <!DOCTYPE html>").eh_html());
        assert_eq!(resposta(500, None, r#"{"erro":1}"#).campo_error(), None);
        assert_eq!(resposta(500, None, r#"{"error":5}"#).campo_error(), None);
    }

    #[test]
    fn o_debug_nao_mostra_o_corpo() {
        let texto = format!("{:?}", resposta(401, Some("application/json"), r#"{"error":"x"}"#));
        assert_eq!(
            texto,
            r#"RespostaDeErro { status: 401, tipo: Some("application/json"), corpo: 13 B }"#
        );
    }

    #[test]
    fn tira_os_textos_do_erro_do_json() {
        let erro = serde_json::from_str::<Vec<i64>>(r#"[1, "o segredo da reunião"]"#).expect_err("tipo errado");
        let falha = FalhaHttp::do_json(&erro).to_string();
        assert!(!falha.contains("segredo"), "{falha}");
        assert!(falha.contains("expected i64"), "{falha}");

        assert_eq!(
            sem_valores(r#"invalid type: string "com \"aspas\" dentro", expected i64"#),
            r#"invalid type: string "…", expected i64"#
        );
        assert_eq!(sem_valores("missing field `token`"), "missing field `token`");
        assert_eq!(sem_valores(r#"sobrou "sem fechar"#), r#"sobrou "…"#);
    }

    #[test]
    fn so_a_falha_de_conexao_se_repete() {
        assert!(FalhaHttp::Conexao("recusada".into()).pode_repetir());
        assert!(!FalhaHttp::Prazo.pode_repetir());
        assert!(!FalhaHttp::SemServidor.pode_repetir());
        assert!(!FalhaHttp::Status(resposta(503, None, "")).pode_repetir());
    }
}
