//! O usuário, o dispositivo, a privacidade, os contatos e a presença (doc 01 §2, §5.1, §7.3; K
//! `UsuarioDtos.kt`). Os do login e do cadastro estão em `sessao.rs`.

use std::fmt;

use conversa_modelo::UrlAssinada;
use serde::{Deserialize, Deserializer, Serialize};
use time::OffsetDateTime;

use crate::json::{Campo, data_opcional, nulo_e_padrao, padrao, verdadeiro};

padrao!(offline: String = "offline".into());

/// Um item de `GET /contatos/presenca`: `estado` é `ativo`, `ausente` ou `offline`; `visto_em`
/// vem `null` quando a pessoa esconde.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PresencaContatoDto {
    pub usuario_id: i64,
    #[serde(default = "offline::padrao", deserialize_with = "offline::ou_nulo")]
    pub estado: String,
    #[serde(default, deserialize_with = "data_opcional")]
    pub visto_em: Option<OffsetDateTime>,
}

/// Uma lista de ids (`GET /contatos/online`, `GET /conversa/presentes`), com cada id em número ou
/// em texto numérico (o servidor já mandou `[8, "9"]`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IdsDto(pub Vec<i64>);

impl<'de> Deserialize<'de> for IdsDto {
    fn deserialize<D: Deserializer<'de>>(entrada: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct Id(#[serde(deserialize_with = "crate::json::id_flexivel")] i64);
        let ids: Option<Vec<Id>> = Option::deserialize(entrada)?;
        Ok(Self(ids.unwrap_or_default().into_iter().map(|Id(id)| id).collect()))
    }
}

/// `PATCH /dispositivo`: só o que mudou. Limites: nome e modelo 50, versão e plataforma 15 (acima
/// disso o servidor dá 500). O desktop não manda o `token_fcm` (doc 07: sem FCM).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct AlterarDispositivoRequisicao {
    pub id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nome: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modelo: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub versao_so: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plataforma: Option<String>,
}

/// `GET /usuario/espaco`: os bytes dos arquivos que a pessoa enviou, cada um uma vez.
#[derive(Debug, Clone, Copy, PartialEq, Default, Deserialize)]
pub struct EspacoDto {
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub bytes: f64,
}

/// `PATCH /usuario`. O `telefone` e o `avatar_anexo_id` aceitam o `null` para limpar; a
/// privacidade vai só com a chave que mudou.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct AlterarUsuarioRequisicao {
    pub id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nome: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(skip_serializing_if = "Campo::ausente")]
    pub telefone: Campo<String>,
    #[serde(skip_serializing_if = "Campo::ausente")]
    pub avatar_anexo_id: Campo<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mostrar_visto_em: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mostrar_na_conversa: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aparecer_offline: Option<bool>,
}

/// `GET /usuario/privacidade`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct PrivacidadeDto {
    #[serde(default = "verdadeiro::padrao", deserialize_with = "verdadeiro::ou_nulo")]
    pub mostrar_visto_em: bool,
    #[serde(default = "verdadeiro::padrao", deserialize_with = "verdadeiro::ou_nulo")]
    pub mostrar_na_conversa: bool,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub aparecer_offline: bool,
}

/// `POST /alterar-senha`. A senha não aparece no `Debug`.
#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct AlterarSenhaRequisicao {
    pub senha_atual: String,
    pub senha: String,
}

impl fmt::Debug for AlterarSenhaRequisicao {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AlterarSenhaRequisicao").finish_non_exhaustive()
    }
}

/// Um contato (`GET /usuario/contatos`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ContatoDto {
    pub id: i64,
    pub nome: String,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub login: String,
    pub email: Option<String>,
    pub telefone: Option<String>,
    pub avatar_url: Option<UrlAssinada>,
    /// Bot de IA (CON-16): a única rota que marca quem é bot.
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub bot: bool,
    /// "Usuário desde".
    #[serde(default, deserialize_with = "data_opcional")]
    pub criado_em: Option<OffsetDateTime>,
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_senha_nao_aparece_no_debug() {
        let pedido = AlterarSenhaRequisicao {
            senha_atual: "antiga-secreta".into(),
            senha: "nova-secreta".into(),
        };
        assert!(!format!("{pedido:?}").contains("secreta"));
    }
}
