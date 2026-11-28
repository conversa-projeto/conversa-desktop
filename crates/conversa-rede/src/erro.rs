//! O erro padrão da API (TODO 1.9, FC-109, GER-09; ≈ K `ErroApi.kt`): o [`FalhaHttp`] do cliente,
//! classificado para a tela. O servidor sempre responde `{ "error": "..." }` (doc 01 §3); o nginx
//! responde HTML quando a API está fora ou no limite de login.
//!
//! O texto que a pessoa lê fica no app (`app/rust/src/mensagens.rs`, pelo catálogo): aqui ficam o
//! tipo e o texto do servidor, com [`ErroApi::texto_do_servidor`] dizendo se ele é para a pessoa.

use std::error::Error;
use std::fmt;

use crate::http::{FalhaHttp, sem_valores};
use crate::tls::CertificadoRecusado;

/// Que tipo de rota fez a requisição: muda o que o 401 e o 503 querem dizer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rota {
    /// Leva o token: o 401 é a sessão que acabou.
    Autenticada,
    /// Sem token (cadastro): o 401 é um erro comum, com o texto do servidor.
    Publica,
    /// `POST /login`: pública e com o limite do nginx (10 por minuto, mais 5 de folga), que
    /// responde 503 em HTML (doc 01 §2.1).
    Login,
}

impl Rota {
    pub fn e_publica(self) -> bool {
        matches!(self, Self::Publica | Self::Login)
    }
}

/// Os erros da API, já classificados.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroApi {
    /// 401 numa rota autenticada: o token venceu ou é inválido.
    SessaoExpirada { detalhe: Option<String> },
    /// A resposta `{error}` do servidor (400, 401 do login, 403, 404, 409, 500…).
    Servidor { status: u16, detalhe: String },
    /// O nginx sem a API (HTML 502/504) ou o serviço fora (502/503/504 sem `{error}`).
    ServidorIndisponivel { status: Option<u16> },
    /// O limite de login do nginx (o 503 em HTML) ou 429.
    MuitasTentativas,
    /// Sem rede, DNS, conexão recusada ou que caiu, tempo esgotado.
    SemConexao { motivo: String },
    /// O certificado do servidor foi recusado (1.7): a tela mostra o guia do mkcert.
    Certificado(CertificadoRecusado),
    /// O servidor ainda não foi configurado no app.
    ServidorNaoConfigurado,
    /// Uma resposta 2xx num formato que o app não entende.
    RespostaInvalida { motivo: String },
    /// Uma requisição que não monta: erro do código.
    Interno { motivo: String },
}

/// O começo dos textos que o servidor gera sozinho, que não são para a pessoa ler: a validação de
/// esquema, o JSON malformado e a rota inexistente (`src/app.ts`, `mensagemValidacao` e
/// `onError`). Indicam erro do app ou servidor de outra versão: a tela mostra a mensagem própria,
/// e o texto vai para o registro.
const TEXTOS_TECNICOS: &[&str] = &[
    "Campo \"",
    "O valor de \"",
    "Valor inválido em \"",
    "Dados inválidos em \"",
    "Corpo da requisição inválido",
];

impl ErroApi {
    /// Classifica a falha do cliente HTTP numa requisição de `rota` (≈ K `erroDeResposta`).
    pub fn classificar(falha: FalhaHttp, rota: Rota) -> Self {
        match falha {
            FalhaHttp::SemServidor => Self::ServidorNaoConfigurado,
            FalhaHttp::RequisicaoInvalida(motivo) => Self::Interno { motivo },
            FalhaHttp::Prazo => Self::SemConexao {
                motivo: "tempo esgotado".into(),
            },
            FalhaHttp::Conexao(motivo) => Self::SemConexao { motivo },
            FalhaHttp::Certificado(recusa) => Self::Certificado(recusa),
            FalhaHttp::RespostaInvalida(motivo) => Self::RespostaInvalida { motivo },
            FalhaHttp::Status(resposta) => {
                let status = resposta.status;
                let detalhe = resposta.campo_error();
                match detalhe {
                    _ if status == 429 => Self::MuitasTentativas,
                    None if resposta.eh_html() && status == 503 && rota == Rota::Login => Self::MuitasTentativas,
                    None if resposta.eh_html() || matches!(status, 502..=504) => {
                        Self::ServidorIndisponivel { status: Some(status) }
                    }
                    detalhe if status == 401 && rota == Rota::Autenticada => Self::SessaoExpirada { detalhe },
                    detalhe => Self::Servidor {
                        status,
                        detalhe: detalhe.unwrap_or_else(|| format!("Erro {status}")),
                    },
                }
            }
        }
    }

    /// O texto do servidor, quando ele é para a pessoa ler: o `{error}` de um 4xx escrito para
    /// ela ("Senha incorreta!", "Login já cadastrado!", "Você não tem permissão para: enviar
    /// imagens."). `None` para o 5xx (pode ser o texto cru do Postgres), para os textos técnicos
    /// ([`TEXTOS_TECNICOS`], a rota inexistente) e para os outros erros: a tela usa a mensagem
    /// própria.
    pub fn texto_do_servidor(&self) -> Option<&str> {
        match self {
            Self::Servidor { status, detalhe } if !e_tecnico(*status, detalhe) => Some(detalhe),
            _ => None,
        }
    }

    /// Precisa ir ao registro com o detalhe: a pessoa vê a mensagem própria, e quem investiga
    /// precisa do texto do servidor (o 5xx e os textos técnicos). As falhas sem resposta já estão
    /// na linha do cliente HTTP.
    pub fn vale_registrar(&self) -> bool {
        matches!(self, Self::Servidor { status, detalhe } if e_tecnico(*status, detalhe))
    }

    /// Para o registro (≈ K `paraRegistro`): o tipo, o status e o texto do servidor, com o que
    /// estiver entre aspas trocado por `"…"` (o erro cru do Postgres pode citar o valor que veio).
    pub fn para_registro(&self) -> String {
        match self {
            Self::SessaoExpirada { detalhe } => match detalhe {
                Some(detalhe) => format!("SessaoExpirada: {}", sem_valores(detalhe)),
                None => "SessaoExpirada".into(),
            },
            Self::Servidor { status, detalhe } => format!("Servidor {status}: {}", sem_valores(detalhe)),
            Self::ServidorIndisponivel { status: Some(status) } => format!("ServidorIndisponivel {status}"),
            Self::ServidorIndisponivel { status: None } => "ServidorIndisponivel".into(),
            Self::MuitasTentativas => "MuitasTentativas".into(),
            Self::SemConexao { motivo } => format!("SemConexao: {motivo}"),
            Self::Certificado(recusa) => format!("Certificado {:?}: {}", recusa.motivo, recusa.detalhe),
            Self::ServidorNaoConfigurado => "ServidorNaoConfigurado".into(),
            Self::RespostaInvalida { motivo } => format!("RespostaInvalida: {motivo}"),
            Self::Interno { motivo } => format!("Interno: {motivo}"),
        }
    }
}

fn e_tecnico(status: u16, detalhe: &str) -> bool {
    status >= 500
        || TEXTOS_TECNICOS.iter().any(|inicio| detalhe.starts_with(inicio))
        || (status == 404 && detalhe.starts_with("Rota ") && detalhe.ends_with(" não encontrada"))
        || detalhe == format!("Erro {status}")
}

impl fmt::Display for ErroApi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.para_registro())
    }
}

impl Error for ErroApi {}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::http::RespostaDeErro;
    use crate::tls::MotivoDoCertificado;

    fn status(status: u16, tipo: &str, corpo: &str) -> FalhaHttp {
        FalhaHttp::Status(RespostaDeErro {
            status,
            tipo: Some(tipo.into()),
            corpo: corpo.into(),
        })
    }

    fn json(codigo: u16, error: &str) -> FalhaHttp {
        status(codigo, "application/json", &format!(r#"{{"error":"{error}"}}"#))
    }

    fn html(codigo: u16) -> FalhaHttp {
        status(codigo, "text/html", "<html><body>erro do nginx</body></html>")
    }

    use Rota::{Autenticada, Login, Publica};

    #[test]
    fn o_401_de_rota_autenticada_e_a_sessao_que_acabou() {
        assert_eq!(
            ErroApi::classificar(json(401, "Token inválido ou expirado"), Autenticada),
            ErroApi::SessaoExpirada {
                detalhe: Some("Token inválido ou expirado".into())
            }
        );
        assert_eq!(
            ErroApi::classificar(status(401, "text/plain", ""), Autenticada),
            ErroApi::SessaoExpirada { detalhe: None }
        );
    }

    #[test]
    fn o_401_do_login_e_das_publicas_e_erro_comum_com_o_texto() {
        for rota in [Login, Publica] {
            let erro = ErroApi::classificar(json(401, "Senha incorreta!"), rota);
            assert_eq!(
                erro,
                ErroApi::Servidor {
                    status: 401,
                    detalhe: "Senha incorreta!".into()
                }
            );
            assert_eq!(erro.texto_do_servidor(), Some("Senha incorreta!"));
        }
    }

    #[test]
    fn html_do_nginx_e_servidor_indisponivel() {
        for codigo in [502, 504] {
            for rota in [Autenticada, Publica, Login] {
                assert_eq!(
                    ErroApi::classificar(html(codigo), rota),
                    ErroApi::ServidorIndisponivel { status: Some(codigo) }
                );
            }
        }
        // Sem o tipo, pelo começo do corpo; 503 fora do login também.
        assert_eq!(
            ErroApi::classificar(status(503, "", "<!DOCTYPE html>"), Autenticada),
            ErroApi::ServidorIndisponivel { status: Some(503) }
        );
        // 502 sem `{error}`, mesmo sem HTML.
        assert_eq!(
            ErroApi::classificar(status(502, "text/plain", ""), Autenticada),
            ErroApi::ServidorIndisponivel { status: Some(502) }
        );
    }

    #[test]
    fn o_503_do_login_e_o_429_sao_muitas_tentativas() {
        assert_eq!(ErroApi::classificar(html(503), Login), ErroApi::MuitasTentativas);
        for rota in [Autenticada, Publica, Login] {
            assert_eq!(
                ErroApi::classificar(json(429, "Calma"), rota),
                ErroApi::MuitasTentativas
            );
            assert_eq!(ErroApi::classificar(html(429), rota), ErroApi::MuitasTentativas);
        }
    }

    #[test]
    fn o_403_de_permissao_de_uso_traz_o_texto_do_servidor() {
        let erro = ErroApi::classificar(json(403, "Você não tem permissão para: enviar imagens."), Autenticada);
        assert_eq!(
            erro.texto_do_servidor(),
            Some("Você não tem permissão para: enviar imagens.")
        );
        assert!(!erro.vale_registrar());
        let erro = ErroApi::classificar(json(403, "Acesso negado!"), Autenticada);
        assert_eq!(erro.texto_do_servidor(), Some("Acesso negado!"));
    }

    #[test]
    fn os_textos_tecnicos_e_o_500_ficam_para_o_registro() {
        let tecnicos = [
            json(400, r#"Campo \"conversa\" é obrigatório e não foi informado!"#),
            json(400, r#"O valor de \"id\" deve ser do tipo inteiro!"#),
            json(400, r#"Valor inválido em \"tipo\": Expected union value"#),
            json(400, r#"Dados inválidos em \"body\""#),
            json(400, "Corpo da requisição inválido!"),
            json(404, "Rota GET:/api/xyz não encontrada"),
            json(
                500,
                r#"duplicate key value violates unique constraint \"usuario_email_key\""#,
            ),
            status(418, "text/plain", "sem json"),
        ];
        for falha in tecnicos {
            let erro = ErroApi::classificar(falha, Autenticada);
            assert!(matches!(erro, ErroApi::Servidor { .. }), "{erro:?}");
            assert_eq!(erro.texto_do_servidor(), None, "{erro:?}");
            assert!(erro.vale_registrar(), "{erro:?}");
        }
        // O que o servidor escreveu para a pessoa, mesmo num 400 ou num 404.
        for (codigo, texto) in [
            (400, "Login já cadastrado!"),
            (404, "Mensagem não encontrada"),
            (409, "Já votou"),
        ] {
            let erro = ErroApi::classificar(json(codigo, texto), Autenticada);
            assert_eq!(erro.texto_do_servidor(), Some(texto), "{erro:?}");
        }
    }

    #[test]
    fn os_erros_sem_resposta() {
        assert_eq!(
            ErroApi::classificar(FalhaHttp::SemServidor, Autenticada),
            ErroApi::ServidorNaoConfigurado
        );
        assert!(matches!(
            ErroApi::classificar(FalhaHttp::Prazo, Login),
            ErroApi::SemConexao { .. }
        ));
        assert!(matches!(
            ErroApi::classificar(FalhaHttp::Conexao("recusada".into()), Autenticada),
            ErroApi::SemConexao { .. }
        ));
        assert!(matches!(
            ErroApi::classificar(FalhaHttp::RespostaInvalida("x".into()), Autenticada),
            ErroApi::RespostaInvalida { .. }
        ));
        assert!(matches!(
            ErroApi::classificar(FalhaHttp::RequisicaoInvalida("x".into()), Autenticada),
            ErroApi::Interno { .. }
        ));
        let recusa = CertificadoRecusado {
            motivo: MotivoDoCertificado::AutoridadeDesconhecida,
            detalhe: "UnknownIssuer".into(),
            impressao: None,
        };
        assert_eq!(
            ErroApi::classificar(FalhaHttp::Certificado(recusa.clone()), Autenticada),
            ErroApi::Certificado(recusa)
        );
    }

    #[test]
    fn no_registro_sem_os_valores_entre_aspas() {
        let erro = ErroApi::classificar(
            json(500, r#"invalid input syntax for type integer: \"o segredo\""#),
            Autenticada,
        );
        let texto = erro.para_registro();
        assert_eq!(texto, r#"Servidor 500: invalid input syntax for type integer: "…""#);
        assert_eq!(
            ErroApi::ServidorIndisponivel { status: Some(502) }.to_string(),
            "ServidorIndisponivel 502"
        );
    }
}
