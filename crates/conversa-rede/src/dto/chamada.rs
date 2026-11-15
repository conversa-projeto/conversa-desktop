//! As chamadas, o ICE e o chat da chamada (doc 01 §9; K `ChamadaDtos.kt`). A credencial do TURN
//! é [`Segredo`]: o `Debug` não mostra.

use conversa_modelo::{Segredo, UrlAssinada};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use super::conversa::IdDto;
use crate::json::{data_opcional, nulo_e_padrao, padrao, texto_ou_lista, um};

padrao!(todos: String = "all".into());

/// `PUT /chamada/iniciar`. Quem liga vai em `usuarios` também (senão o servidor dá 404 nas ações
/// seguintes).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct IniciarChamadaRequisicao {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tipo: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversa_id: Option<i64>,
    pub usuarios: Vec<IdDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct UsuarioChamadaDto {
    pub usuario_id: i64,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub usuario_nome: String,
    pub status: i32,
    pub adicionado_por: Option<i64>,
    pub adicionado_por_nome: Option<String>,
    #[serde(default, deserialize_with = "data_opcional")]
    pub adicionado_em: Option<OffsetDateTime>,
    #[serde(default, deserialize_with = "data_opcional")]
    pub entrou_em: Option<OffsetDateTime>,
    #[serde(default, deserialize_with = "data_opcional")]
    pub saiu_em: Option<OffsetDateTime>,
    #[serde(default, deserialize_with = "data_opcional")]
    pub recusou_em: Option<OffsetDateTime>,
}

/// `GET /chamada/dados` (doc 01 §9.3). Não traz a conversa de origem, só o `conversa_chat_id`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct DadosChamadaDto {
    pub id: i64,
    #[serde(default, deserialize_with = "data_opcional")]
    pub iniciada: Option<OffsetDateTime>,
    #[serde(default, deserialize_with = "data_opcional")]
    pub finalizada: Option<OffsetDateTime>,
    pub tipo: i32,
    pub status: i32,
    #[serde(default, deserialize_with = "data_opcional")]
    pub criado_em: Option<OffsetDateTime>,
    pub criado_por: Option<i64>,
    pub conversa_chat_id: Option<i64>,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub usuarios: Vec<UsuarioChamadaDto>,
}

/// `POST /chamada/recusar`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct RecusarChamadaRequisicao {
    pub id: i64,
    /// `true` quando o app recusa sozinho (30 s tocando, ocupado, pendente antiga): vira chamada
    /// perdida.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nao_atendeu: Option<bool>,
}

/// `PUT /chamada/usuario`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct AdicionarUsuarioChamadaRequisicao {
    pub chamada_id: i64,
    pub usuario_id: i64,
}

/// `POST /chamada/chamar-novamente` (doc 01 §9.14): a chamada e quem volta a tocar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ChamarNovamenteRequisicao {
    pub chamada_id: i64,
    pub usuario_id: i64,
}

/// A resposta do `PUT /chamada/chat` (o corpo é o [`IdDto`] da chamada).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct ChatChamadaDto {
    pub conversa_id: i64,
}

/// Um item de `GET /chamadas/pendentes`: **sem** `usuarios`; o `conversa_id` nulo vira 0.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ChamadaPendenteDto {
    pub id: i64,
    pub tipo: i32,
    pub status: i32,
    #[serde(default, deserialize_with = "data_opcional")]
    pub iniciada: Option<OffsetDateTime>,
    #[serde(default, deserialize_with = "data_opcional")]
    pub finalizada: Option<OffsetDateTime>,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub conversa_id: i64,
    #[serde(default, deserialize_with = "data_opcional")]
    pub criado_em: Option<OffsetDateTime>,
    pub criado_por: Option<i64>,
}

/// Um participante no histórico (`GET /chamadas`) e no resumo da ligação (o conteúdo tipo 6).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ParticipanteHistoricoDto {
    pub usuario_id: i64,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub nome: String,
    pub status: i32,
    pub duracao: Option<i64>,
    pub avatar_url: Option<UrlAssinada>,
}

/// Um item de `GET /chamadas`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ChamadaHistoricoDto {
    pub id: i64,
    pub tipo: i32,
    pub status: i32,
    #[serde(default, deserialize_with = "data_opcional")]
    pub criado_em: Option<OffsetDateTime>,
    pub criado_por: Option<i64>,
    pub conversa_id: Option<i64>,
    #[serde(default, deserialize_with = "data_opcional")]
    pub iniciada: Option<OffsetDateTime>,
    #[serde(default, deserialize_with = "data_opcional")]
    pub finalizada: Option<OffsetDateTime>,
    /// Segundos; `null` se faltou o início ou o fim.
    pub duracao: Option<i64>,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub participantes: Vec<ParticipanteHistoricoDto>,
    /// O chat da ligação, só para quem é membro dele.
    pub conversa_chat_id: Option<i64>,
}

/// `GET /ice`: a única resposta em camelCase (doc 01 §9.5).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IceDto {
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub ice_servers: Vec<ServidorIceDto>,
    #[serde(default = "todos::padrao", deserialize_with = "todos::ou_nulo")]
    pub ice_transport_policy: String,
}

/// Um servidor ICE: o `urls` em texto ou em lista (desde `383eaaa`, lista com o UDP primeiro).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ServidorIceDto {
    #[serde(default, deserialize_with = "texto_ou_lista")]
    pub urls: Vec<String>,
    pub username: Option<String>,
    pub credential: Option<Segredo>,
}

/// O conteúdo tipo 6: o resumo da ligação em JSON dentro do `conteudo` (doc 01 §9.8). As datas
/// vêm sem fuso e sem milissegundos (UTC).
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
pub struct ChamadaConteudoDto {
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub chamada_id: i64,
    #[serde(default = "um::padrao", deserialize_with = "um::ou_nulo")]
    pub tipo: i32,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub status: i32,
    #[serde(default, deserialize_with = "data_opcional")]
    pub iniciada: Option<OffsetDateTime>,
    #[serde(default, deserialize_with = "data_opcional")]
    pub finalizada: Option<OffsetDateTime>,
    pub duracao: Option<i64>,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub participantes: Vec<ParticipanteHistoricoDto>,
}
