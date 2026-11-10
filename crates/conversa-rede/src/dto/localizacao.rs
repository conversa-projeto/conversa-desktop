//! O `conteudo` do tipo 9: um JSON dentro do texto (doc 01 §10.16; web `utils/localizacao.ts`; K
//! `LocalizacaoJson.kt`). O servidor confere o formato (`mensagens.ts`, `localizacaoValida`): 1 ou
//! 2 pontos, `|lat| <= 90`, `|lng| <= 180`, o `nome` com até 300 unidades UTF-16 (o `length` do
//! JavaScript), a `rota` só no trajeto e nada de `null`; senão, 400 "Localização inválida!".

use conversa_modelo::localizacao::{Localizacao, PontoMapa};
use serde::{Deserialize, Serialize};

use crate::json::{de_texto, nulo_e_padrao};

/// O limite do `nome` do ponto, em unidades UTF-16.
const LIMITE_NOME: usize = 300;

#[derive(Deserialize)]
struct PontoDto {
    lat: f64,
    lng: f64,
    nome: Option<String>,
}

#[derive(Deserialize)]
struct LocalizacaoDto {
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pontos: Vec<PontoDto>,
    rota: Option<String>,
    distancia: Option<f64>,
    duracao: Option<f64>,
}

/// O conteúdo tipo 9 lido; `None` se não for uma localização com pelo menos um ponto (a bolha
/// mostra "Localização", como o web).
pub fn ler_localizacao(conteudo: &str) -> Option<Localizacao> {
    let dto: LocalizacaoDto = de_texto(conteudo)?;
    if dto.pontos.is_empty() {
        return None;
    }
    Some(Localizacao {
        pontos: dto
            .pontos
            .into_iter()
            .map(|ponto| PontoMapa {
                lat: ponto.lat,
                lng: ponto.lng,
                nome: ponto.nome,
            })
            .collect(),
        rota: dto.rota,
        distancia: dto.distancia,
        duracao: dto.duracao,
    })
}

// A ordem dos campos é a ordem das chaves no JSON, como o web manda.
#[derive(Serialize)]
struct PontoSaida<'a> {
    lat: f64,
    lng: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    nome: Option<&'a str>,
}

#[derive(Serialize)]
struct LocalizacaoSaida<'a> {
    pontos: Vec<PontoSaida<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rota: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    distancia: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    duracao: Option<i64>,
}

/// O texto que vai no `conteudo`: chaves `pontos`, `rota` (só no trajeto), `distancia` e `duracao`
/// (as duas arredondadas para inteiro) e, no ponto, `lat`, `lng` e o `nome` sem espaços nas pontas
/// e só se não ficar vazio. Nada vai `null`.
pub fn localizacao_para_json(localizacao: &Localizacao) -> String {
    let saida = LocalizacaoSaida {
        pontos: localizacao
            .pontos
            .iter()
            .map(|ponto| PontoSaida {
                lat: ponto.lat,
                lng: ponto.lng,
                nome: ponto
                    .nome
                    .as_deref()
                    .map(str::trim)
                    .filter(|nome| !nome.is_empty())
                    .map(|nome| limitar_utf16(nome, LIMITE_NOME)),
            })
            .collect(),
        rota: localizacao.rota.as_deref().filter(|_| localizacao.trajeto()),
        distancia: localizacao.distancia.map(arredondar),
        duracao: localizacao.duracao.map(arredondar),
    };
    // Só números finitos e textos: não falha.
    serde_json::to_string(&saida).unwrap_or_default()
}

/// Arredonda como o `Math.round` do web e o `roundToLong` do Kotlin (metade para cima: os valores
/// são distâncias e tempos, nunca negativos).
fn arredondar(valor: f64) -> i64 {
    (valor + 0.5).floor() as i64
}

/// O começo do texto com até `limite` unidades UTF-16, sem partir um caractere.
fn limitar_utf16(texto: &str, limite: usize) -> &str {
    let mut unidades = 0;
    for (posicao, caractere) in texto.char_indices() {
        unidades += caractere.len_utf16();
        if unidades > limite {
            return &texto[..posicao];
        }
    }
    texto
}

#[cfg(test)]
mod testes {
    use super::*;

    fn ponto(lat: f64, lng: f64, nome: Option<&str>) -> PontoMapa {
        PontoMapa {
            lat,
            lng,
            nome: nome.map(str::to_owned),
        }
    }

    #[test]
    fn um_local_vai_como_o_web_manda() {
        let local = Localizacao {
            pontos: vec![ponto(-23.55, -46.63, Some("  Praça da Sé "))],
            rota: Some("ignorada".into()),
            distancia: None,
            duracao: None,
        };
        assert_eq!(
            localizacao_para_json(&local),
            r#"{"pontos":[{"lat":-23.55,"lng":-46.63,"nome":"Praça da Sé"}]}"#
        );
    }

    #[test]
    fn o_trajeto_leva_a_rota_e_arredonda() {
        let trajeto = Localizacao {
            pontos: vec![ponto(-23.0, -46.0, Some("   ")), ponto(-22.5, -45.5, None)],
            rota: Some("_p~iF~ps|U".into()),
            distancia: Some(1234.5),
            duracao: Some(59.4),
        };
        let json = localizacao_para_json(&trajeto);
        assert_eq!(
            json,
            r#"{"pontos":[{"lat":-23.0,"lng":-46.0},{"lat":-22.5,"lng":-45.5}],"rota":"_p~iF~ps|U","distancia":1235,"duracao":59}"#
        );
        assert_eq!(ler_localizacao(&json).map(|lida| lida.trajeto()), Some(true));
    }

    #[test]
    fn o_nome_fica_em_300_unidades_utf16() {
        // 🎉 são 2 unidades UTF-16: 149 deles (298) + "ab" = 300; mais um "c" passa.
        let nome = format!("{}abc", "🎉".repeat(149));
        let local = Localizacao {
            pontos: vec![ponto(0.0, 0.0, Some(&nome))],
            rota: None,
            distancia: None,
            duracao: None,
        };
        let lida = ler_localizacao(&localizacao_para_json(&local)).expect("lida");
        let gravado = lida.pontos[0].nome.clone().expect("nome");
        assert_eq!(gravado.encode_utf16().count(), 300);
        assert!(gravado.ends_with("ab"));
        // Não parte o emoji ao meio.
        assert_eq!(limitar_utf16("a🎉", 2), "a");
    }

    #[test]
    fn ler_tolera_e_recusa() {
        let lida = ler_localizacao(r#"{"pontos":[{"lat":1,"lng":2,"nome":null}],"extra":true}"#).expect("lida");
        assert_eq!(lida.pontos, [ponto(1.0, 2.0, None)]);
        for invalida in [
            "",
            "texto",
            "{}",
            r#"{"pontos":[]}"#,
            r#"{"pontos":null}"#,
            r#"{"pontos":[{"lat":"1","lng":2}]}"#,
        ] {
            assert_eq!(ler_localizacao(invalida), None, "{invalida}");
        }
    }
}
