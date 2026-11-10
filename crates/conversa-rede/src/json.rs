//! Os conversores tolerantes do contrato (TODO 1.10, FC-108; ≈ K `json/ConversaJson.kt`). Valem
//! as regras do JSON do Kotlin:
//! - campo desconhecido é ignorado (o servidor evolui): o padrão do `serde`, sem
//!   `deny_unknown_fields`;
//! - campo ausente ou `null` num campo com padrão vira o padrão ([`nulo_e_padrao`] e os
//!   [`padrao!`]), como o `coerceInputValues`;
//! - `None` não é mandado (`skip_serializing_if = "Option::is_none"` nos pedidos): vários campos do
//!   servidor são "opcionais sem null" (doc 01 §3); o `null` de propósito é o [`Campo::Nulo`];
//! - as datas aceitam o `Z`, outro fuso, nenhum fuso (UTC, o JSON do tipo 6, doc 01 §9.8) e o
//!   espaço no lugar do `T` ([`ler_instante`]);
//! - o id que às vezes vem em texto ([`id_flexivel`], o `PUT /anexo` existente, doc 01 §8.2).

use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use time::format_description::well_known::{Iso8601, Rfc3339};
use time::{OffsetDateTime, PrimitiveDateTime, UtcOffset};

/// `null` ou ausente = o `Default` do tipo (0, `false`, `""`, a lista vazia). Usar com
/// `#[serde(default, deserialize_with = "nulo_e_padrao")]`.
pub(crate) fn nulo_e_padrao<'de, D, T>(entrada: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    Ok(Option::<T>::deserialize(entrada)?.unwrap_or_default())
}

/// Um padrão que não é o `Default` do tipo (o `tipo` 1 da conversa, o `true` do cadastro aberto),
/// com o `null` virando ele também. Gera o módulo `nome` com `padrao()` e `ou_nulo`, usados como
/// `#[serde(default = "nome::padrao", deserialize_with = "nome::ou_nulo")]`.
macro_rules! padrao {
    ($nome:ident: $tipo:ty = $valor:expr) => {
        pub(crate) mod $nome {
            #[allow(unused_imports)]
            use super::*;

            pub(crate) fn padrao() -> $tipo {
                $valor
            }

            pub(crate) fn ou_nulo<'de, D: serde::Deserializer<'de>>(entrada: D) -> Result<$tipo, D::Error> {
                Ok(<Option<$tipo> as serde::Deserialize>::deserialize(entrada)?.unwrap_or_else(padrao))
            }
        }
    };
}

pub(crate) use padrao;

padrao!(um: i32 = 1);
padrao!(verdadeiro: bool = true);

/// A data do servidor: ISO-8601 com `Z` (`2026-10-06T12:00:00.123Z`), outro fuso, nenhum fuso
/// (tomado como UTC) ou o espaço no lugar do `T`. Sempre em UTC. `None` se não for uma data.
pub fn ler_instante(texto: &str) -> Option<OffsetDateTime> {
    let texto = texto.trim().replace(' ', "T");
    if texto.is_empty() {
        return None;
    }
    if let Ok(data) = OffsetDateTime::parse(&texto, &Rfc3339) {
        return Some(data.to_offset(UtcOffset::UTC));
    }
    if let Ok(data) = OffsetDateTime::parse(&texto, &Iso8601::DEFAULT) {
        return Some(data.to_offset(UtcOffset::UTC));
    }
    PrimitiveDateTime::parse(&texto, &Iso8601::DEFAULT)
        .ok()
        .map(PrimitiveDateTime::assume_utc)
}

/// A data como o servidor e o Kotlin escrevem (`2026-10-06T12:00:00.123Z`).
pub fn escrever_instante(data: OffsetDateTime) -> String {
    data.to_offset(UtcOffset::UTC)
        .format(&Rfc3339)
        .unwrap_or_else(|_| data.unix_timestamp().to_string())
}

/// Uma data obrigatória (`#[serde(deserialize_with = "data")]`). Os pedidos mandam a data em
/// texto, já escrita por [`escrever_instante`] (como no Kotlin).
pub(crate) fn data<'de, D: Deserializer<'de>>(entrada: D) -> Result<OffsetDateTime, D::Error> {
    let texto = String::deserialize(entrada)?;
    ler_instante(&texto).ok_or_else(|| D::Error::custom("data inválida"))
}

/// Uma data que pode faltar ou vir `null` (`#[serde(default, deserialize_with = "data_opcional")]`).
pub(crate) fn data_opcional<'de, D: Deserializer<'de>>(entrada: D) -> Result<Option<OffsetDateTime>, D::Error> {
    match Option::<String>::deserialize(entrada)? {
        None => Ok(None),
        Some(texto) => ler_instante(&texto)
            .map(Some)
            .ok_or_else(|| D::Error::custom("data inválida")),
    }
}

/// A volta do [`data`]: as respostas que o app guarda em JSON no banco (a citação, a postagem, a
/// confirmação, as reações: TODO 1.15) escrevem a data como o servidor (`serialize_with`).
pub(crate) fn escrever_data<S: Serializer>(data: &OffsetDateTime, saida: S) -> Result<S::Ok, S::Error> {
    saida.serialize_str(&escrever_instante(*data))
}

/// A volta do [`data_opcional`]: `None` vai como `null`.
pub(crate) fn escrever_data_opcional<S: Serializer>(
    data: &Option<OffsetDateTime>,
    saida: S,
) -> Result<S::Ok, S::Error> {
    match data {
        Some(data) => escrever_data(data, saida),
        None => saida.serialize_none(),
    }
}

/// O id em número ou em texto numérico (`#[serde(deserialize_with = "id_flexivel")]`).
pub(crate) fn id_flexivel<'de, D: Deserializer<'de>>(entrada: D) -> Result<i64, D::Error> {
    id_do_valor(serde_json::Value::deserialize(entrada)?).map_err(D::Error::custom)
}

/// O mesmo, podendo faltar ou vir `null` (`#[serde(default, deserialize_with = ...)]`).
pub(crate) fn id_flexivel_opcional<'de, D: Deserializer<'de>>(entrada: D) -> Result<Option<i64>, D::Error> {
    match serde_json::Value::deserialize(entrada)? {
        serde_json::Value::Null => Ok(None),
        valor => id_do_valor(valor).map(Some).map_err(D::Error::custom),
    }
}

fn id_do_valor(valor: serde_json::Value) -> Result<i64, &'static str> {
    match valor {
        serde_json::Value::Number(numero) => numero.as_i64().ok_or("id inválido"),
        serde_json::Value::String(texto) => texto.trim().parse().map_err(|_| "id inválido"),
        _ => Err("id inválido"),
    }
}

/// O `urls` do servidor ICE: texto ou lista de textos (doc 01 §9.5). O que não é texto fica de
/// fora; `null` é a lista vazia.
pub(crate) fn texto_ou_lista<'de, D: Deserializer<'de>>(entrada: D) -> Result<Vec<String>, D::Error> {
    Ok(match serde_json::Value::deserialize(entrada)? {
        serde_json::Value::String(texto) => vec![texto],
        serde_json::Value::Array(itens) => itens
            .into_iter()
            .filter_map(|item| match item {
                serde_json::Value::String(texto) => Some(texto),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    })
}

/// Um campo de pedido que pode não ir, ir `null` (para limpar: o `token_fcm` no logout, o emoji do
/// grupo) ou ir com valor (≈ K `nuloExplicito`). Usar com
/// `#[serde(default, skip_serializing_if = "Campo::ausente")]`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Campo<T> {
    /// Não vai no JSON.
    #[default]
    Ausente,
    /// Vai como `null`.
    Nulo,
    Valor(T),
}

impl<T> Campo<T> {
    pub fn ausente(&self) -> bool {
        matches!(self, Self::Ausente)
    }
}

impl<T: Serialize> Serialize for Campo<T> {
    fn serialize<S: Serializer>(&self, saida: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Ausente | Self::Nulo => saida.serialize_none(),
            Self::Valor(valor) => valor.serialize(saida),
        }
    }
}

/// Lê um JSON que veio dentro de um texto (o conteúdo tipo 6 e o tipo 9). `None` se não servir.
pub(crate) fn de_texto<T: DeserializeOwned>(texto: &str) -> Option<T> {
    serde_json::from_str(texto).ok()
}

#[cfg(test)]
mod testes {
    use serde::Deserialize;
    use time::macros::datetime;

    use super::*;

    #[test]
    fn as_datas_do_servidor() {
        let esperada = datetime!(2026-10-06 12:00:00.123 UTC);
        assert_eq!(ler_instante("2026-10-06T12:00:00.123Z"), Some(esperada));
        assert_eq!(ler_instante("2026-10-06T09:00:00.123-03:00"), Some(esperada));
        assert_eq!(ler_instante(" 2026-10-06 12:00:00.123Z "), Some(esperada));
        // Sem fuso (o resumo da chamada no tipo 6): UTC.
        assert_eq!(
            ler_instante("2026-10-06T12:00:05"),
            Some(datetime!(2026-10-06 12:00:05 UTC))
        );
        assert_eq!(
            ler_instante("2026-10-06 12:00:05.123456"),
            Some(datetime!(2026-10-06 12:00:05.123456 UTC))
        );
        for invalida in ["", "ontem", "2026-13-01T00:00:00Z", "12:00"] {
            assert_eq!(ler_instante(invalida), None, "{invalida:?}");
        }
        assert_eq!(escrever_instante(esperada), "2026-10-06T12:00:00.123Z");
        assert_eq!(
            escrever_instante(datetime!(2026-10-06 09:00:00 -3)),
            "2026-10-06T12:00:00Z"
        );
    }

    #[derive(Debug, Deserialize)]
    struct Exemplo {
        #[serde(default, deserialize_with = "nulo_e_padrao")]
        quantidade: i32,
        #[serde(default = "um::padrao", deserialize_with = "um::ou_nulo")]
        tipo: i32,
        #[serde(default = "verdadeiro::padrao", deserialize_with = "verdadeiro::ou_nulo")]
        aberto: bool,
        #[serde(default, deserialize_with = "data_opcional")]
        quando: Option<OffsetDateTime>,
        #[serde(default, deserialize_with = "id_flexivel_opcional")]
        id: Option<i64>,
        #[serde(default, deserialize_with = "texto_ou_lista")]
        urls: Vec<String>,
    }

    #[test]
    fn ausente_e_null_viram_o_padrao() {
        for json in [
            "{}",
            r#"{"quantidade":null,"tipo":null,"aberto":null,"quando":null,"id":null,"urls":null}"#,
        ] {
            let exemplo: Exemplo = serde_json::from_str(json).expect(json);
            assert_eq!(
                (exemplo.quantidade, exemplo.tipo, exemplo.aberto),
                (0, 1, true),
                "{json}"
            );
            assert_eq!((exemplo.quando, exemplo.id), (None, None), "{json}");
            assert!(exemplo.urls.is_empty());
        }
        let exemplo: Exemplo = serde_json::from_str(
            r#"{"quantidade":3,"tipo":2,"aberto":false,"quando":"2026-10-06T12:00:00Z","id":"5","urls":"turn:a","novo":1}"#,
        )
        .expect("com valores");
        assert_eq!((exemplo.quantidade, exemplo.tipo, exemplo.aberto), (3, 2, false));
        assert_eq!(exemplo.quando, Some(datetime!(2026-10-06 12:00:00 UTC)));
        assert_eq!(exemplo.id, Some(5));
        assert_eq!(exemplo.urls, ["turn:a"]);
    }

    #[test]
    fn id_e_urls_tolerantes() {
        #[derive(Deserialize)]
        struct Id {
            #[serde(deserialize_with = "id_flexivel")]
            id: i64,
        }
        let id = |json: &str| serde_json::from_str::<Id>(json).map(|valor| valor.id).ok();
        assert_eq!(id(r#"{"id":5}"#), Some(5));
        assert_eq!(id(r#"{"id":" 5 "}"#), Some(5));
        assert_eq!(id(r#"{"id":"cinco"}"#), None);
        assert_eq!(id(r#"{"id":5.5}"#), None);

        #[derive(Deserialize)]
        struct Urls {
            #[serde(deserialize_with = "texto_ou_lista")]
            urls: Vec<String>,
        }
        let urls: Urls = serde_json::from_str(r#"{"urls":["turn:a",null,7,"turns:b"]}"#).expect("lista");
        assert_eq!(urls.urls, ["turn:a", "turns:b"]);
    }

    #[test]
    fn data_invalida_e_erro() {
        assert!(serde_json::from_str::<Exemplo>(r#"{"quando":"ontem"}"#).is_err());
    }

    #[test]
    fn o_campo_ausente_nulo_ou_com_valor() {
        #[derive(Serialize)]
        struct Pedido {
            id: i64,
            #[serde(skip_serializing_if = "Campo::ausente")]
            emoji: Campo<String>,
        }
        let json = |emoji| serde_json::to_string(&Pedido { id: 3, emoji }).expect("json");
        assert_eq!(json(Campo::Ausente), r#"{"id":3}"#);
        assert_eq!(json(Campo::Nulo), r#"{"id":3,"emoji":null}"#);
        assert_eq!(json(Campo::Valor("🎉".into())), r#"{"id":3,"emoji":"🎉"}"#);
    }
}
