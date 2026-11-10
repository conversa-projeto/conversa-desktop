//! As pastas de mensagens da conversa direta e a sugestão de pasta pela IA (doc 01 §10.17; K
//! `PastasDtos.kt`).

use serde::{Deserialize, Serialize};

use crate::json::nulo_e_padrao;

/// A `PastaResposta`: a mesma em `GET /pastas`, `PUT /pasta` e `PATCH /pasta`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PastaDto {
    pub id: i64,
    pub conversa_id: i64,
    pub dono_id: i64,
    pub nome: String,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub cor: String,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub compartilhada: bool,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub mensagens: i32,
}

/// `PUT /pasta`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CriarPastaRequisicao {
    pub conversa_id: i64,
    pub nome: String,
    pub cor: String,
    pub compartilhada: bool,
}

/// `PATCH /pasta`: só o que vem muda (`cor: ""` tira a cor).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct AlterarPastaRequisicao {
    pub id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nome: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compartilhada: Option<bool>,
}

/// `PUT /pasta/mensagens` e `DELETE /pasta/mensagens` (este com corpo JSON): de 1 a 500 ids.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MensagensDaPastaRequisicao {
    pub pasta_id: i64,
    pub mensagens: Vec<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct PorNaPastaDto {
    pub pasta_id: i64,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub incluidas: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct TirarDaPastaDto {
    pub pasta_id: i64,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub tiradas: i32,
}

/// `POST /pastas/sugerir`: `ignorar` são as que a pessoa já dispensou (até 2000; nunca `null`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PedirSugestoesPastasRequisicao {
    pub conversa_id: i64,
    pub ignorar: Vec<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SugestaoPastaDto {
    pub mensagem_id: i64,
    pub pasta_id: i64,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub autor: String,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub texto: String,
}

/// O mesmo objeto no `POST /pastas/sugerir` e no `GET /pastas/sugestao` (doc 01 §10.17.1).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SugestoesPastasDto {
    pub id: String,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub conversa_id: i64,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub status: String,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub analisadas: i32,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub sugestoes: Vec<SugestaoPastaDto>,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub erro: String,
}
