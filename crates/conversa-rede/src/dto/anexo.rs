//! Os anexos, o MinIO e a transcrição (doc 01 §8; K `AnexoDtos.kt`). As URLs assinadas são
//! [`UrlAssinada`]: o `Debug` não mostra a assinatura.

use conversa_modelo::UrlAssinada;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use crate::json::{data_opcional, id_flexivel, id_flexivel_opcional, nulo_e_padrao};

/// `GET /anexo/existe`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct AnexoExisteDto {
    pub existe: bool,
    #[serde(default, deserialize_with = "id_flexivel_opcional")]
    pub id: Option<i64>,
    pub identificador: Option<String>,
    pub tipo: Option<i32>,
    pub tamanho: Option<i64>,
    pub upload_status: Option<i32>,
}

/// `PUT /anexo`. Até 1 GiB; a `extensao` até 10 caracteres.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct IncluirAnexoRequisicao {
    pub identificador: String,
    pub tipo: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nome: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extensao: Option<String>,
    pub tamanho: i64,
    /// Áudio (4 e 5): os segundos (0 a 86400) e até 200 picos de 0 a 100 (doc 01 §8.2).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duracao: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intensidade: Option<Vec<i32>>,
}

/// A resposta do `PUT /anexo`:
/// - novo: `existe: false`, e a `upload_url` é o PUT assinado (300 s);
/// - existente: `existe: true`, o `id` em **texto** e a `upload_url` é o GET do download (600 s).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct IncluirAnexoResposta {
    pub existe: bool,
    #[serde(deserialize_with = "id_flexivel")]
    pub id: i64,
    pub upload_url: UrlAssinada,
    pub upload_status: Option<i32>,
}

/// `GET /anexo` (a URL do download, 600 s).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct UrlAnexoDto {
    pub url: UrlAssinada,
}

/// `POST /anexo/confirmar`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct ConfirmarAnexoDto {
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub confirmado: bool,
    pub upload_status: Option<i32>,
}

/// Um item de `GET /anexos` (os anexos de uma conversa ou da pessoa).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct AnexoItemDto {
    pub anexo_id: i64,
    pub identificador: String,
    pub nome: Option<String>,
    pub extensao: Option<String>,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub tamanho: i64,
    #[serde(default, deserialize_with = "data_opcional")]
    pub criado_em: Option<OffsetDateTime>,
    pub tipo: i32,
    pub mensagem_id: Option<i64>,
    pub conversa_id: Option<i64>,
    pub conversa_descricao: Option<String>,
    pub autor_id: Option<i64>,
    pub autor_nome: Option<String>,
    pub url: Option<UrlAssinada>,
}

impl AnexoItemDto {
    /// O item no modelo (TODO 8.15 e 8.26). `None` para o que não entra na galeria: o
    /// identificador que não casa com `^[0-9a-f]{64}$` (S45: ele viraria caminho no cache) e o
    /// tipo que não é anexo (o servidor só lista 2 a 5). A `url` assinada não vai ao modelo: o
    /// download pede a dele pelo identificador (o `DownloadsRepositorio`).
    pub fn para_modelo(self) -> Option<conversa_modelo::anexos_da_conversa::AnexoDaConversa> {
        use conversa_modelo::caminho_de_anexo::IdentificadorDeAnexo;
        use conversa_modelo::mensagem::TipoConteudo;

        let Ok(identificador) = IdentificadorDeAnexo::validar(&self.identificador) else {
            tracing::warn!(anexo_id = self.anexo_id, "item da galeria com o identificador inválido");
            return None;
        };
        let tipo = TipoConteudo::de(self.tipo);
        if !tipo.eh_anexo() {
            tracing::warn!(
                anexo_id = self.anexo_id,
                tipo = self.tipo,
                "item da galeria que não é anexo"
            );
            return None;
        }
        Some(conversa_modelo::anexos_da_conversa::AnexoDaConversa {
            anexo_id: self.anexo_id,
            identificador,
            nome: self.nome.unwrap_or_default(),
            extensao: self.extensao.unwrap_or_default(),
            tamanho: u64::try_from(self.tamanho).unwrap_or(0),
            criado_em: self.criado_em,
            tipo,
            mensagem_id: self.mensagem_id.unwrap_or(0),
            conversa_id: self.conversa_id.unwrap_or(0),
            conversa_descricao: self.conversa_descricao.filter(|d| !d.trim().is_empty()),
            autor_id: self.autor_id.unwrap_or(0),
            autor_nome: self.autor_nome.unwrap_or_default(),
        })
    }
}

/// `GET /anexo/transcricao`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct TranscricaoDto {
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub status: i32,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub texto: String,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub erro: String,
}

/// O corpo `{ "identificador": "…" }` do `PUT /anexo/transcricao`. O `POST /anexo/confirmar` leva
/// o identificador **na query**, sem corpo (doc 01 §8.2, pegadinha 39).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdentificadorDto {
    pub identificador: String,
}
