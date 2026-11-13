//! As mensagens, o status, as reações, a postagem, a confirmação de leitura e as enquetes (doc 01
//! §10; K `MensagemDtos.kt`). O `Debug` mostra o texto das mensagens: DTO não vai ao registro.

use conversa_modelo::UrlAssinada;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use crate::json::{data, data_opcional, escrever_data, escrever_data_opcional, nulo_e_padrao};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConteudoDto {
    pub id: Option<i64>,
    pub ordem: i32,
    pub tipo: i32,
    pub conteudo: Option<String>,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub nome: String,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub extensao: String,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub transcricao_status: i32,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub transcricao: String,
    /// Na mensagem da ligação: o chat criado nela, só para quem é membro.
    pub chat_chamada_id: Option<i64>,
    /// Áudio: os segundos e os picos de 0 a 100, gravados no envio; `null` no resto.
    pub duracao: Option<f64>,
    pub intensidade: Option<Vec<i32>>,
}

/// A mensagem dentro de uma referência.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MensagemResumidaDto {
    pub id: i64,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub conversa_id: i64,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub remetente: String,
    #[serde(
        default,
        deserialize_with = "data_opcional",
        serialize_with = "escrever_data_opcional"
    )]
    pub inserida: Option<OffsetDateTime>,
    #[serde(
        default,
        deserialize_with = "data_opcional",
        serialize_with = "escrever_data_opcional"
    )]
    pub excluida_em: Option<OffsetDateTime>,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub conteudos: Vec<ConteudoDto>,
    pub mensagem_referencia: Option<ReferenciaDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReferenciaDto {
    pub tipo: i32,
    /// Falta quando a referenciada não existe mais.
    pub mensagem: Option<Box<MensagemResumidaDto>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsuarioReacaoDto {
    pub usuario_id: i64,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub nome: String,
    #[serde(
        default,
        deserialize_with = "data_opcional",
        serialize_with = "escrever_data_opcional"
    )]
    pub reagido_em: Option<OffsetDateTime>,
    pub avatar_url: Option<UrlAssinada>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReacaoDto {
    pub emoji: String,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub quantidade: i32,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub reagiu: bool,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub usuarios: Vec<UsuarioReacaoDto>,
}

/// A `MensagemResposta` do servidor (doc 01 §10.2).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MensagemDto {
    pub id: i64,
    pub remetente_id: i64,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub remetente: String,
    pub conversa_id: i64,
    #[serde(deserialize_with = "data", serialize_with = "escrever_data")]
    pub inserida: OffsetDateTime,
    #[serde(
        default,
        deserialize_with = "data_opcional",
        serialize_with = "escrever_data_opcional"
    )]
    pub alterada: Option<OffsetDateTime>,
    #[serde(
        default,
        deserialize_with = "data_opcional",
        serialize_with = "escrever_data_opcional"
    )]
    pub visivel_em: Option<OffsetDateTime>,
    #[serde(
        default,
        deserialize_with = "data_opcional",
        serialize_with = "escrever_data_opcional"
    )]
    pub excluida_em: Option<OffsetDateTime>,
    pub mensagem_referencia: Option<ReferenciaDto>,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub recebida: bool,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub visualizada: bool,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub reproduzida: bool,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub conteudos: Vec<ConteudoDto>,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub reacoes: Vec<ReacaoDto>,
    /// Postagem em grupo (doc 01 §10.15): as respostas ficam embaixo dela.
    pub postagem: Option<PostagemDto>,
    /// Resposta de postagem: fica fora de `/mensagens` (só nas `ultimas` e em
    /// `/postagem/respostas`).
    pub postagem_id: Option<i64>,
    /// A confirmação de leitura pedida por quem enviou (doc 01 §10.14).
    pub confirmacao: Option<ConfirmacaoDto>,
    /// As pastas que eu enxergo em que a mensagem está (doc 01 §10.17); só vem quando há alguma.
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub pastas: Vec<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PostagemDto {
    pub titulo: Option<String>,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub respostas: i32,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub nao_lidas: i32,
    /// As 2 últimas respostas, da mais antiga para a mais nova (inclui as apagadas).
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub ultimas: Vec<MensagemDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfirmacaoDto {
    /// Quantas pessoas precisam confirmar (o tamanho da lista).
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub total: i32,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub confirmou: bool,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub pode_confirmar: bool,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub destinatarios: Vec<DestinatarioConfirmacaoDto>,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub usuarios: Vec<ConfirmouDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DestinatarioConfirmacaoDto {
    pub usuario_id: i64,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub nome: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfirmouDto {
    pub usuario_id: i64,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub nome: String,
    pub avatar_url: Option<UrlAssinada>,
    #[serde(
        default,
        deserialize_with = "data_opcional",
        serialize_with = "escrever_data_opcional"
    )]
    pub confirmada_em: Option<OffsetDateTime>,
}

/// `POST /postagem/visualizar`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct VisualizarPostagemRequisicao {
    pub postagem_id: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct RespostasVistasDto {
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub vistas: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConteudoEnvioDto {
    pub ordem: i32,
    pub tipo: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conteudo: Option<String>,
}

/// `origem_mensagem_id` = a mensagem respondida ou encaminhada (o nome é o contrário do banco).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReferenciaEnvioDto {
    pub tipo: i32,
    pub origem_mensagem_id: i64,
}

/// A `postagem` do `PUT /mensagem`: a mensagem vira uma postagem do grupo, com o título opcional
/// (sem ele, vai `{}`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PostagemEnvioDto {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub titulo: Option<String>,
}

/// `PUT /mensagem`. É também o que a fila de envio guarda no banco (por isso lê de volta).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EnviarMensagemRequisicao {
    pub conversa_id: i64,
    pub conteudos: Vec<ConteudoEnvioDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visivel_em: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mensagem_referencia: Option<ReferenciaEnvioDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postagem: Option<PostagemEnvioDto>,
    /// Resposta a uma postagem: vai para baixo dela. O servidor recusa se for agendada.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postagem_id: Option<i64>,
    /// Pede a confirmação de leitura.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pede_confirmacao: Option<bool>,
    /// Quem precisa confirmar (sem a lista: todos os outros membros).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirmacao_usuarios: Option<Vec<i64>>,
}

/// `POST /mensagem/confirmar`: o corpo e a resposta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MensagemIdDto {
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub mensagem_id: i64,
}

/// `POST /mensagem/pedir-confirmacao`: sem `usuarios`, todos os outros membros.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PedirConfirmacaoRequisicao {
    pub mensagem_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usuarios: Option<Vec<i64>>,
}

/// A resposta do `PUT /mensagem`: a linha crua (com `usuario_id`, sem os conteúdos).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct MensagemCriadaDto {
    pub id: i64,
    pub usuario_id: Option<i64>,
    pub conversa_id: i64,
    #[serde(default, deserialize_with = "data_opcional")]
    pub inserida: Option<OffsetDateTime>,
    #[serde(default, deserialize_with = "data_opcional")]
    pub visivel_em: Option<OffsetDateTime>,
}

/// A resposta do `DELETE /mensagem`: com `excluida_em` (oculta) ou sem (agendada apagada).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct MensagemExcluidaDto {
    pub id: i64,
    pub conversa_id: Option<i64>,
    #[serde(default, deserialize_with = "data_opcional")]
    pub excluida_em: Option<OffsetDateTime>,
}

/// `POST /mensagem/visualizar` e `POST /mensagem/reproduzir`, uma mensagem por vez (doc 01,
/// pegadinha 22). O "recebida" o servidor marca sozinho no `GET /mensagens`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct MarcarStatusRequisicao {
    pub conversa: i64,
    pub mensagem: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct SucessoDto {
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub sucesso: bool,
}

/// `GET /mensagem/status`: aqui os status são booleanos agregados.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct StatusMensagemDto {
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub conversa_id: i64,
    pub mensagem_id: i64,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub recebida: bool,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub visualizada: bool,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub reproduzida: bool,
    #[serde(default, deserialize_with = "data_opcional")]
    pub excluida_em: Option<OffsetDateTime>,
}

/// `GET /mensagem/status/detalhe`: aqui os status são **datas**.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct StatusDetalheDto {
    pub usuario_id: i64,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub nome: String,
    #[serde(default, deserialize_with = "data_opcional")]
    pub recebida: Option<OffsetDateTime>,
    #[serde(default, deserialize_with = "data_opcional")]
    pub visualizada: Option<OffsetDateTime>,
    #[serde(default, deserialize_with = "data_opcional")]
    pub reproduzida: Option<OffsetDateTime>,
}

/// `GET /mensagens/novas`. O `ate` fica em texto, como veio, e é o próximo `desde`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct NovaMensagemDto {
    pub conversa_id: i64,
    pub mensagem_id: i64,
    pub ate: String,
}

/// `PUT /mensagem/reacao`: põe ou tira (a mesma rota alterna).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReacaoRequisicao {
    pub mensagem_id: i64,
    pub emoji: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ReacaoResposta {
    pub mensagem_id: i64,
    pub emoji: String,
    /// "add" ou "remove".
    pub acao: String,
}

/// `PUT /enquete`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CriarEnqueteRequisicao {
    pub conversa_id: i64,
    pub pergunta: String,
    pub opcoes: Vec<String>,
    pub multipla: bool,
    /// A data final em ISO (sem ela, sem data final).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encerra_em: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct EnqueteCriadaDto {
    pub id: i64,
    pub conversa_id: i64,
    pub enquete_id: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct VotanteDto {
    pub id: i64,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub nome: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct OpcaoEnqueteDto {
    pub id: i64,
    pub texto: String,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub votantes: Vec<VotanteDto>,
}

/// `GET /enquete`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct EnqueteDto {
    pub id: i64,
    pub conversa_id: i64,
    pub mensagem_id: Option<i64>,
    pub pergunta: String,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub multipla: bool,
    pub criado_por: Option<i64>,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub opcoes: Vec<OpcaoEnqueteDto>,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub total_votantes: i32,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub meus_votos: Vec<i64>,
    #[serde(default, deserialize_with = "data_opcional")]
    pub encerra_em: Option<OffsetDateTime>,
    #[serde(default, deserialize_with = "data_opcional")]
    pub encerrada_em: Option<OffsetDateTime>,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub encerrada: bool,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub pode_encerrar: bool,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub pode_alterar_prazo: bool,
}

/// `POST /enquete/votar`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VotarEnqueteRequisicao {
    pub enquete_id: i64,
    pub opcoes: Vec<i64>,
}

/// `POST /enquete/encerrar`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct EncerrarEnqueteRequisicao {
    pub enquete_id: i64,
}

/// `PATCH /enquete`: a data final em ISO, ou `null` para tirar a data (o campo vai sempre).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PrazoEnqueteRequisicao {
    pub enquete_id: i64,
    pub encerra_em: Option<String>,
}
