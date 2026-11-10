//! A sugestão de texto e o resumo da conversa pela IA (doc 01 §13.5, §13.6; K `IaDtos.kt`).

use serde::{Deserialize, Serialize};

use crate::json::{nulo_e_padrao, padrao};

padrao!(vinte_e_quatro_horas: String = "24h".into());
padrao!(processando: String = "processando".into());

/// `POST /ia/sugestao`: o `texto` até 4000 caracteres.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PedirSugestaoRequisicao {
    pub conversa_id: i64,
    pub texto: String,
}

/// A continuação do que foi digitado (pode começar com espaço); vazia se a IA falhou.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
pub struct SugestaoDto {
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub sugestao: String,
}

/// `POST /conversa/resumo`: o `periodo` é `24h`, `7d`, `30d` ou `recentes`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PedirResumoRequisicao {
    pub conversa_id: i64,
    pub periodo: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AssuntoResumoDto {
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub titulo: String,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub resumo: String,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub pendencias: Vec<String>,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub mensagens: Vec<i64>,
}

/// A resposta do `POST` e do `GET /conversa/resumo` (o resumo é feito em segundo plano). Também é
/// como o resumo fica guardado no banco local (`Serialize`, ≈ K `ResumoConversa.paraDto`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResumoDto {
    pub id: String,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub conversa_id: i64,
    #[serde(
        default = "vinte_e_quatro_horas::padrao",
        deserialize_with = "vinte_e_quatro_horas::ou_nulo"
    )]
    pub periodo: String,
    #[serde(default = "processando::padrao", deserialize_with = "processando::ou_nulo")]
    pub status: String,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub mensagens: i32,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub assuntos: Vec<AssuntoResumoDto>,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub erro: String,
}
