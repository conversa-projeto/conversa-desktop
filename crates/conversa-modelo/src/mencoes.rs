//! As menções no campo de texto (TODO 7.11, FC-508, ENV-05; W `utils/mencoesTexto.ts` e
//! `components/MencaoDropdown.vue`; K `core/model` `Mencoes.kt`).
//!
//! O campo mostra `@Nome` e guarda à parte o id de cada menção escolhida na lista do `@`; no
//! envio (e no rascunho, 7.18), o texto volta ao formato `@[Nome](id)` do servidor. O texto que
//! já vem nesse formato (o rascunho, o colado) mostra `@Nome` e devolve as menções
//! ([`extrair_mencoes_cruas`]).

use crate::conversa::Contato;
use crate::texto::{TrechoDeTexto, separar_mencoes};

/// Quantos contatos a lista do `@` mostra (W `slice(0, 6)`; K `MAXIMO_SUGESTOES_MENCAO`).
pub const MAXIMO_DE_SUGESTOES: usize = 6;

/// Uma menção escolhida na lista: o nome que aparece no campo e o id do usuário.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MencaoInserida {
    pub nome: String,
    pub id: i64,
}

impl MencaoInserida {
    pub fn new(nome: impl Into<String>, id: i64) -> Self {
        Self { nome: nome.into(), id }
    }

    /// Como aparece no campo: `@Nome`.
    pub fn no_campo(&self) -> String {
        format!("@{}", self.nome)
    }
}

/// Um pedaço do texto do campo: texto comum ou uma menção inserida.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrechoDoCampo {
    pub texto: String,
    pub mencao: Option<MencaoInserida>,
}

impl TrechoDoCampo {
    fn comum(texto: &str) -> Self {
        Self {
            texto: texto.to_owned(),
            mencao: None,
        }
    }
}

/// Letra, número ou `_` depois do nome: ainda é parte de outra palavra (o `[\p{L}\p{N}_]` do web;
/// K `continuaNome`).
fn continua_o_nome(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Divide o texto em trechos, marcando cada `@Nome` de uma menção inserida (W e K
/// `dividirMencoes`). O nome precisa terminar ali: `@Ana` não marca o começo de `@Anabela` (os
/// nomes maiores são tentados antes, e `@Ana Paula` vence `@Ana`).
pub fn dividir_mencoes(texto: &str, mencoes: &[MencaoInserida]) -> Vec<TrechoDoCampo> {
    let mut ordenadas: Vec<&MencaoInserida> = mencoes.iter().filter(|m| !m.nome.is_empty()).collect();
    ordenadas.sort_by_key(|m| std::cmp::Reverse(m.nome.chars().count()));
    let mut trechos = Vec::new();
    let mut inicio = 0;
    let mut i = 0;
    while i < texto.len() {
        let resto = &texto[i..];
        let mencao = resto.strip_prefix('@').and_then(|depois| {
            ordenadas.iter().copied().find(|m| {
                depois
                    .strip_prefix(m.nome.as_str())
                    .is_some_and(|fim| !fim.chars().next().is_some_and(continua_o_nome))
            })
        });
        let Some(mencao) = mencao else {
            i += resto.chars().next().map_or(1, char::len_utf8);
            continue;
        };
        if i > inicio {
            trechos.push(TrechoDoCampo::comum(&texto[inicio..i]));
        }
        trechos.push(TrechoDoCampo {
            texto: mencao.no_campo(),
            mencao: Some(mencao.clone()),
        });
        i += 1 + mencao.nome.len();
        inicio = i;
    }
    if inicio < texto.len() {
        trechos.push(TrechoDoCampo::comum(&texto[inicio..]));
    }
    trechos
}

/// O texto que vai ao servidor: cada `@Nome` inserido vira `@[Nome](id)` (W e K
/// `textoParaEnvio`).
pub fn texto_para_envio(texto: &str, mencoes: &[MencaoInserida]) -> String {
    if mencoes.is_empty() {
        return texto.to_owned();
    }
    dividir_mencoes(texto, mencoes)
        .into_iter()
        .map(|t| match t.mencao {
            Some(m) => format!("@[{}]({})", m.nome, m.id),
            None => t.texto,
        })
        .collect()
}

/// O texto que já vem com `@[Nome](id)` (o rascunho, o colado): mostra `@Nome` e devolve as
/// menções, na ordem (W e K `extrairMencoesCruas`; o mesmo leitor da bolha, o
/// [`separar_mencoes`]).
pub fn extrair_mencoes_cruas(texto: &str) -> (String, Vec<MencaoInserida>) {
    let mut limpo = String::with_capacity(texto.len());
    let mut mencoes = Vec::new();
    for trecho in separar_mencoes(texto) {
        match trecho {
            TrechoDeTexto::Mencao { nome, usuario_id } => {
                limpo.push('@');
                limpo.push_str(&nome);
                mencoes.push(MencaoInserida::new(nome, usuario_id));
            }
            TrechoDeTexto::Texto(t) | TrechoDeTexto::Link(t) => limpo.push_str(&t),
        }
    }
    (limpo, mencoes)
}

/// As menções que ainda estão no texto, uma vez cada, na ordem em que aparecem: a que foi apagada
/// do campo sai (não vai no envio nem fica destacada).
pub fn mencoes_no_texto(texto: &str, mencoes: &[MencaoInserida]) -> Vec<MencaoInserida> {
    let mut presentes: Vec<MencaoInserida> = Vec::new();
    for m in dividir_mencoes(texto, mencoes).into_iter().filter_map(|t| t.mencao) {
        if !presentes.contains(&m) {
            presentes.push(m);
        }
    }
    presentes
}

/// As palavras que o campo destaca (o `highlight_words` do `Memo`: `@Ana;@Bruno`). O nome com
/// `;` fica sem destaque (o `;` separa as palavras), mas vai no envio do mesmo jeito.
pub fn palavras_destacadas(mencoes: &[MencaoInserida]) -> String {
    let mut palavras: Vec<String> = Vec::new();
    for m in mencoes.iter().filter(|m| !m.nome.is_empty() && !m.nome.contains(';')) {
        let palavra = m.no_campo();
        if !palavras.contains(&palavra) {
            palavras.push(palavra);
        }
    }
    palavras.join(";")
}

/// O termo do pedido do `Memo` (o trecho do `@` até o cursor, `@an`): sem o `@`.
pub fn termo_do_pedido(pedido: &str) -> &str {
    pedido.strip_prefix('@').unwrap_or(pedido)
}

/// As sugestões do `@`: o termo no nome ou no login, sem diferença de maiúsculas, no máximo
/// [`MAXIMO_DE_SUGESTOES`] (W `contatosFiltrados`; K `sugestoesDeMencao`). O termo vazio dá os
/// primeiros contatos.
pub fn sugestoes_de_mencao<'a>(contatos: &'a [Contato], termo: &str) -> Vec<&'a Contato> {
    let busca = termo.trim().to_lowercase();
    contatos
        .iter()
        .filter(|c| {
            busca.is_empty() || c.nome.to_lowercase().contains(&busca) || c.login.to_lowercase().contains(&busca)
        })
        .take(MAXIMO_DE_SUGESTOES)
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn ana() -> MencaoInserida {
        MencaoInserida::new("Ana", 7)
    }

    fn ana_paula() -> MencaoInserida {
        MencaoInserida::new("Ana Paula", 9)
    }

    fn contato(id: i64, nome: &str, login: &str) -> Contato {
        Contato {
            id,
            nome: nome.into(),
            login: login.into(),
            email: None,
            telefone: None,
            avatar_url: None,
            bot: false,
            criado_em: None,
        }
    }

    // K `envio troca cada arroba Nome inserido pelo formato do servidor`; W "no envio, volta ao
    // formato @[Nome](id)".
    #[test]
    fn o_envio_troca_cada_arroba_nome_inserido_pelo_formato_do_servidor() {
        assert_eq!(
            texto_para_envio("oi @Ana, tudo bem?", &[ana()]),
            "oi @[Ana](7), tudo bem?"
        );
        assert_eq!(
            texto_para_envio("oi @Ana", &[MencaoInserida::new("Ana", 2)]),
            "oi @[Ana](2)"
        );
        assert_eq!(texto_para_envio("sem menção", &[]), "sem menção");
    }

    // K `arroba Ana nao casa com arroba Anabela nem com Ana_1`; W "@Ana não marca @Anabela".
    #[test]
    fn arroba_ana_nao_casa_com_anabela_nem_com_ana_1() {
        assert_eq!(
            texto_para_envio("@Anabela e @Ana_1 e @Ana", &[ana()]),
            "@Anabela e @Ana_1 e @[Ana](7)"
        );
        assert_eq!(texto_para_envio("@Anaé", &[ana()]), "@Anaé");
        assert_eq!(texto_para_envio("@Ana2", &[ana()]), "@Ana2");
        assert_eq!(
            dividir_mencoes("@Anabela", &[ana()]),
            vec![TrechoDoCampo::comum("@Anabela")]
        );
    }

    // K `o nome maior e tentado antes`; W "divide o texto com o nome maior antes".
    #[test]
    fn o_nome_maior_e_tentado_antes() {
        assert_eq!(
            texto_para_envio("@Ana Paula e @Ana", &[ana(), ana_paula()]),
            "@[Ana Paula](9) e @[Ana](7)"
        );
        assert_eq!(
            dividir_mencoes("oi @Ana Paula e @Ana!", &[ana(), ana_paula()]),
            vec![
                TrechoDoCampo::comum("oi "),
                TrechoDoCampo {
                    texto: "@Ana Paula".into(),
                    mencao: Some(ana_paula())
                },
                TrechoDoCampo::comum(" e "),
                TrechoDoCampo {
                    texto: "@Ana".into(),
                    mencao: Some(ana())
                },
                TrechoDoCampo::comum("!"),
            ]
        );
    }

    // K `dividir marca os trechos das mencoes`.
    #[test]
    fn dividir_marca_os_trechos_das_mencoes() {
        assert_eq!(
            dividir_mencoes("a @Ana b", &[ana()]),
            vec![
                TrechoDoCampo::comum("a "),
                TrechoDoCampo {
                    texto: "@Ana".into(),
                    mencao: Some(ana())
                },
                TrechoDoCampo::comum(" b"),
            ]
        );
        // Acentos e emojis antes e depois não quebram as posições.
        assert_eq!(texto_para_envio("ação 😀 @Ana é", &[ana()]), "ação 😀 @[Ana](7) é");
        assert_eq!(dividir_mencoes("", &[ana()]), Vec::new());
        // A menção sem nome não marca nada.
        assert_eq!(texto_para_envio("@ x", &[MencaoInserida::new("", 3)]), "@ x");
    }

    // K `texto cru volta a mostrar arroba Nome e devolve as mencoes`; W "texto colado com o
    // formato cru".
    #[test]
    fn o_texto_cru_volta_a_mostrar_arroba_nome_e_devolve_as_mencoes() {
        assert_eq!(
            extrair_mencoes_cruas("oi @[Ana Paula](9) e @[Bruno](8)! @[sem id]() @x"),
            (
                "oi @Ana Paula e @Bruno! @[sem id]() @x".to_owned(),
                vec![ana_paula(), MencaoInserida::new("Bruno", 8)]
            )
        );
        assert_eq!(
            extrair_mencoes_cruas("fala @[Ana](2) e @[Bruno](5)"),
            (
                "fala @Ana e @Bruno".to_owned(),
                vec![MencaoInserida::new("Ana", 2), MencaoInserida::new("Bruno", 5)]
            )
        );
        // Ida e volta: o envio do texto extraído é o cru.
        let cru = "oi @[Ana Paula](9), veja https://a.com e @[Bruno](8)";
        let (texto, mencoes) = extrair_mencoes_cruas(cru);
        assert_eq!(texto_para_envio(&texto, &mencoes), cru);
    }

    #[test]
    fn as_mencoes_apagadas_do_campo_saem() {
        let bruno = MencaoInserida::new("Bruno", 8);
        let todas = [ana(), bruno.clone(), ana_paula()];
        assert_eq!(
            mencoes_no_texto("@Bruno e @Ana e @Ana", &todas),
            vec![bruno.clone(), ana()]
        );
        assert_eq!(mencoes_no_texto("@Brun e @Anabela", &todas), Vec::new());
        assert_eq!(palavras_destacadas(&[ana(), bruno, ana()]), "@Ana;@Bruno");
        assert_eq!(palavras_destacadas(&[MencaoInserida::new("a;b", 1)]), "");
        assert_eq!(palavras_destacadas(&[]), "");
    }

    // K `sugestoes por nome ou login, no maximo 6`.
    #[test]
    fn as_sugestoes_vao_por_nome_ou_login_no_maximo_6() {
        let mut contatos: Vec<Contato> = (1..=8)
            .map(|i| contato(i, &format!("Pessoa {i}"), &format!("login{i}")))
            .collect();
        contatos.push(contato(20, "Bruno", "bmartins"));
        assert_eq!(sugestoes_de_mencao(&contatos, "").len(), 6);
        assert_eq!(sugestoes_de_mencao(&contatos, "  ").len(), 6);
        let ids = |termo: &str| {
            sugestoes_de_mencao(&contatos, termo)
                .iter()
                .map(|c| c.id)
                .collect::<Vec<_>>()
        };
        assert_eq!(ids("MART"), vec![20]);
        assert_eq!(ids("bru"), vec![20]);
        assert_eq!(ids("pessoa 8"), vec![8]);
        assert_eq!(ids("ninguém"), Vec::<i64>::new());
        assert_eq!(termo_do_pedido("@an"), "an");
        assert_eq!(termo_do_pedido("@"), "");
        assert_eq!(termo_do_pedido("an"), "an");
    }
}
