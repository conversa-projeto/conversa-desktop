//! Os formatos das colunas, iguais aos do Room: datas em milissegundos desde 1970 (UTC), as listas
//! de números em texto separado por vírgula e as URLs assinadas em texto.

use std::fmt::Display;
use std::rc::Rc;
use std::str::FromStr;

use conversa_modelo::UrlAssinada;
use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ToSql, ToSqlOutput, Value, ValueRef};
use rusqlite::vtab::array::Array;
use time::OffsetDateTime;

/// Uma data na coluna: milissegundos desde 1970 em UTC (o `Instant.toEpochMilli` dos conversores do
/// Room). O que passa do milissegundo fica de fora, como lá.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Ms(pub OffsetDateTime);

impl ToSql for Ms {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        let ms = self.0.unix_timestamp_nanos().div_euclid(1_000_000);
        // Cabe sempre: o `time` vai até o ano 9999, uns 2,5 × 10¹⁴ ms.
        Ok(ToSqlOutput::from(ms as i64))
    }
}

impl FromSql for Ms {
    fn column_result(valor: ValueRef<'_>) -> FromSqlResult<Self> {
        let ms = valor.as_i64()?;
        OffsetDateTime::from_unix_timestamp_nanos(i128::from(ms) * 1_000_000)
            .map(Ms)
            .map_err(|e| FromSqlError::Other(Box::new(e)))
    }
}

pub(crate) fn ms(data: Option<OffsetDateTime>) -> Option<Ms> {
    data.map(Ms)
}

pub(crate) fn data(coluna: Option<Ms>) -> Option<OffsetDateTime> {
    coluna.map(|Ms(data)| data)
}

/// `[1, 3]` → `"1,3"`; vazio → `""`.
pub(crate) fn lista_em_texto<T: Display>(lista: &[T]) -> String {
    lista.iter().map(ToString::to_string).collect::<Vec<_>>().join(",")
}

/// `"1,3"` → `[1, 3]`. O que não se lê fica de fora (o texto é sempre escrito por aqui).
pub(crate) fn texto_em_lista<T: FromStr>(texto: &str) -> Vec<T> {
    texto.split(',').filter_map(|parte| parte.trim().parse().ok()).collect()
}

pub(crate) fn url(texto: Option<String>) -> Option<UrlAssinada> {
    texto.map(UrlAssinada::new)
}

pub(crate) fn texto_da_url(url: &Option<UrlAssinada>) -> Option<&str> {
    url.as_ref().map(UrlAssinada::como_texto)
}

/// Uma lista de ids para o `rarray(?)` (`IN rarray(?1)`): uma consulta só, qualquer tamanho.
pub(crate) fn ids(ids: impl IntoIterator<Item = i64>) -> Array {
    Rc::new(ids.into_iter().map(Value::from).collect())
}

#[cfg(test)]
mod testes {
    use super::*;
    use time::macros::datetime;

    #[test]
    fn listas_em_texto_e_de_volta() {
        assert_eq!(lista_em_texto(&[1_i64, 3]), "1,3");
        assert_eq!(lista_em_texto::<i64>(&[]), "");
        assert_eq!(texto_em_lista::<i64>("1,3"), vec![1, 3]);
        assert_eq!(texto_em_lista::<i64>(""), Vec::<i64>::new());
        assert_eq!(texto_em_lista::<i32>("0, 12,x,100"), vec![0, 12, 100]);
    }

    #[test]
    fn a_data_vai_em_milissegundos() {
        let conexao = rusqlite::Connection::open_in_memory().expect("banco");
        let data = datetime!(2026-10-06 12:00:00.123456789 UTC);
        let ms: i64 = conexao.query_row("SELECT ?1", [Ms(data)], |l| l.get(0)).expect("ms");
        assert_eq!(ms, 1_791_288_000_123);
        let lida: Ms = conexao.query_row("SELECT ?1", [ms], |l| l.get(0)).expect("data");
        assert_eq!(lida.0, datetime!(2026-10-06 12:00:00.123 UTC));
        // Antes de 1970, o milissegundo de baixo (como o `toEpochMilli`).
        let antes = datetime!(1969-12-31 23:59:59.9995 UTC);
        let ms: i64 = conexao.query_row("SELECT ?1", [Ms(antes)], |l| l.get(0)).expect("ms");
        assert_eq!(ms, -1);
    }
}
