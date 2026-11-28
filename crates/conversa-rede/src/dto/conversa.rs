//! As conversas e os membros (doc 01 §11; K `ConversaDtos.kt`).

use conversa_modelo::UrlAssinada;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use crate::json::{Campo, data_opcional, nulo_e_padrao, um};

/// Um item de `GET /conversas` (doc 01 §11.2).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ConversaDto {
    pub id: i64,
    pub descricao: Option<String>,
    #[serde(default = "um::padrao", deserialize_with = "um::ou_nulo")]
    pub tipo: i32,
    #[serde(default, deserialize_with = "data_opcional")]
    pub inserida: Option<OffsetDateTime>,
    pub nome: Option<String>,
    pub destinatario_id: Option<i64>,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub mensagem_id: i64,
    #[serde(default, deserialize_with = "data_opcional")]
    pub ultima_mensagem: Option<OffsetDateTime>,
    pub ultima_mensagem_texto: Option<String>,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub mensagens_sem_visualizar: i32,
    pub fixada_ordem: Option<i32>,
    #[serde(default, deserialize_with = "data_opcional")]
    pub arquivada_em: Option<OffsetDateTime>,
    pub avatar_url: Option<UrlAssinada>,
    /// Grupo: o emoji no lugar da inicial; com imagem também, vale a imagem.
    pub emoji: Option<String>,
    /// O chat de uma ligação: vai para a seção "Chamadas (N)" se não está fixado.
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub chamada: bool,
}

/// `PUT /conversa`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CriarConversaRequisicao {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub descricao: Option<String>,
    pub tipo: i32,
}

/// A resposta do `PUT /conversa`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ConversaCriadaDto {
    pub id: i64,
    pub descricao: Option<String>,
    #[serde(default = "um::padrao", deserialize_with = "um::ou_nulo")]
    pub tipo: i32,
    #[serde(default, deserialize_with = "data_opcional")]
    pub inserida: Option<OffsetDateTime>,
    pub criado_por: Option<i64>,
}

/// `PATCH /conversa`: a descrição, a imagem do grupo ou o emoji. A imagem e o emoji vão juntos,
/// um deles `null` (um tira o outro).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct AlterarConversaRequisicao {
    pub id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub descricao: Option<String>,
    #[serde(skip_serializing_if = "Campo::ausente")]
    pub avatar_anexo_id: Campo<i64>,
    #[serde(skip_serializing_if = "Campo::ausente")]
    pub emoji: Campo<String>,
}

/// `PATCH /conversa/fixadas` e a resposta: a ordem das fixadas.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct FixadasDto {
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub conversas: Vec<i64>,
}

/// `PATCH /conversa/arquivada`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ArquivarRequisicao {
    pub conversa: i64,
    pub arquivada: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct ArquivadaResposta {
    pub id: i64,
    pub arquivada: bool,
}

/// Um item de `GET /conversa/usuarios`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct MembroDto {
    /// O id do vínculo `conversa_usuario`.
    pub id: i64,
    pub usuario_id: i64,
    pub nome: String,
    pub avatar_url: Option<UrlAssinada>,
    /// Quem criou a conversa (`conversa.criado_por`): no grupo, remove os outros (S15). O servidor
    /// de antes não manda: ninguém.
    #[serde(default)]
    pub criador: bool,
}

/// `PUT /conversa/usuario`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct IncluirMembroRequisicao {
    pub conversa_id: i64,
    pub usuario_id: i64,
}

/// O vínculo criado ou removido.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct VinculoConversaDto {
    pub id: i64,
    pub conversa_id: Option<i64>,
    pub usuario_id: Option<i64>,
}

/// O corpo `{ "id": n }` de várias rotas (digitando, gravando, chamadas…) e de várias respostas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdDto {
    pub id: i64,
}
