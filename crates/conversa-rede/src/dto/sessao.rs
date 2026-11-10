//! A sessão: login, cadastro e o cadastro aberto (doc 01 §2; K `UsuarioDtos.kt`).

use std::fmt;

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use crate::json::{data_opcional, verdadeiro};
use crate::token::Token;

/// `POST /login` (doc 01 §2.1). O `dispositivo_id` é o salvo no computador para esta conta
/// (DSK-40): vai em todo login.
#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct LoginRequisicao {
    pub login: String,
    pub senha: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dispositivo_id: Option<i64>,
}

impl fmt::Debug for LoginRequisicao {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LoginRequisicao")
            .field("login", &self.login)
            .field("senha", &"***")
            .field("dispositivo_id", &self.dispositivo_id)
            .finish()
    }
}

/// A resposta do login: a conta, o dispositivo e o token (sem `login` nem `avatar_url`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct LoginResposta {
    pub id: i64,
    pub nome: String,
    pub email: Option<String>,
    pub telefone: Option<String>,
    /// O `anexo.identificador` do avatar; a URL vem do `GET /anexo` (doc 01 §8).
    pub avatar_identificador: Option<String>,
    pub dispositivo: Option<DispositivoDto>,
    pub token: Token,
}

/// O dispositivo do login (criado com "desconhecido" em tudo no primeiro login; o `PATCH
/// /dispositivo` da Etapa 2 preenche). O desktop não usa o `token_fcm`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct DispositivoDto {
    pub id: i64,
    pub nome: Option<String>,
    pub modelo: Option<String>,
    pub versao_so: Option<String>,
    pub plataforma: Option<String>,
    pub ativo: Option<bool>,
}

/// `GET /cadastro` (pública, doc 01 §2.6): a tela de login só mostra "Cadastre-se" com
/// `aberto: true`. Sem o campo ou com `null`, aberto (o padrão do servidor e do Kotlin).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct CadastroDto {
    #[serde(default = "verdadeiro::padrao", deserialize_with = "verdadeiro::ou_nulo")]
    pub aberto: bool,
}

/// `PUT /usuario` (pública, doc 01 §2.5): a resposta não traz token (entrar depois pelo login).
#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct CadastroRequisicao {
    pub nome: String,
    pub login: String,
    pub email: String,
    pub senha: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telefone: Option<String>,
}

impl fmt::Debug for CadastroRequisicao {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CadastroRequisicao")
            .field("nome", &self.nome)
            .field("login", &self.login)
            .field("email", &self.email)
            .field("senha", &"***")
            .field("telefone", &self.telefone)
            .finish()
    }
}

/// A conta (a linha `usuario` sem a senha): a resposta do `PUT /usuario` e do `PATCH /usuario`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct UsuarioDto {
    pub id: i64,
    pub nome: String,
    pub login: Option<String>,
    pub email: Option<String>,
    pub telefone: Option<String>,
    pub avatar_anexo_id: Option<i64>,
    #[serde(default, deserialize_with = "data_opcional")]
    pub criado_em: Option<OffsetDateTime>,
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_debug_nao_mostra_a_senha_nem_o_token() {
        let login = LoginRequisicao {
            login: "ana".into(),
            senha: "segredo-da-ana".into(),
            dispositivo_id: Some(12),
        };
        assert!(!format!("{login:?}").contains("segredo"));
        let cadastro = CadastroRequisicao {
            nome: "Ana".into(),
            login: "ana".into(),
            email: "ana@x.com".into(),
            senha: "segredo-da-ana".into(),
            telefone: None,
        };
        assert!(!format!("{cadastro:?}").contains("segredo"));

        let resposta: LoginResposta = serde_json::from_str(
            r#"{"id":7,"nome":"Ana Souza","email":"ana@x.com","telefone":null,"avatar_identificador":null,
                "dispositivo":{"id":12,"nome":"desconhecido","modelo":"desconhecido","versao_so":"desconhecido",
                "plataforma":"desconhecido","ativo":true},"token":"eyJ.segredo.assinatura"}"#,
        )
        .expect("login");
        assert_eq!(resposta.token.valor(), "eyJ.segredo.assinatura");
        assert_eq!(resposta.dispositivo.as_ref().map(|d| d.id), Some(12));
        assert!(!format!("{resposta:?}").contains("segredo"));
    }

    #[test]
    fn o_json_mandado_e_o_do_contrato() {
        let sem_dispositivo = LoginRequisicao {
            login: "ana".into(),
            senha: "x".into(),
            dispositivo_id: None,
        };
        assert_eq!(
            serde_json::to_string(&sem_dispositivo).expect("json"),
            r#"{"login":"ana","senha":"x"}"#
        );
        let com_dispositivo = LoginRequisicao {
            dispositivo_id: Some(12),
            ..sem_dispositivo
        };
        assert_eq!(
            serde_json::to_string(&com_dispositivo).expect("json"),
            r#"{"login":"ana","senha":"x","dispositivo_id":12}"#
        );
        let cadastro: CadastroDto = serde_json::from_str("{}").expect("cadastro");
        assert!(cadastro.aberto);
    }
}
