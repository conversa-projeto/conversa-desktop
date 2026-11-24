//! Os atalhos de texto que viram emoji ao digitar, como `:)` e `\o/` (TODO 7.29, FC-515, ENV-02;
//! W `utils/emojiAtalhos.ts`; K `core/model` `Atalhos.kt`, que o portou sem regex, como aqui).
//!
//! Só valem como palavra solta: precedidos do começo ou de um espaço e seguidos de um espaço ou de
//! uma quebra (ou do envio), para não mexer em URLs; e nunca dentro de código (entre crases).
//!
//! O cursor é contado em caracteres (o do `Memo` do Aylis); o web conta em unidades UTF-16 (o
//! 🙂 vale 2 lá e 1 aqui).

/// A tabela do web, com os mais longos primeiro: o `:-)` vence o `)` do `:)`... e o `:-(`.
const ATALHOS: [(&str, &str); 20] = [
    (":-)", "🙂"),
    (":-D", "😃"),
    (";-)", "😉"),
    (":-(", "🙁"),
    (":'(", "😢"),
    ("\\o/", "🙌"),
    (":)", "🙂"),
    (":D", "😃"),
    ("xD", "😆"),
    ("XD", "😆"),
    (";)", "😉"),
    (":(", "🙁"),
    (":P", "😛"),
    (":p", "😛"),
    (":O", "😮"),
    (":o", "😮"),
    (":|", "😐"),
    (":/", "😕"),
    (":*", "😘"),
    ("<3", "❤️"),
];

/// A troca feita: o texto novo e o cursor novo (em caracteres).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrocaDeAtalho {
    pub texto: String,
    pub cursor: usize,
}

/// O atalho que termina no byte `fim` de `texto`, precedido do começo ou de um espaço: (o atalho,
/// o emoji).
fn atalho_antes(texto: &str, fim: usize) -> Option<(&'static str, &'static str)> {
    let antes = texto.get(..fim)?;
    ATALHOS.iter().copied().find(|(atalho, _)| {
        antes
            .strip_suffix(atalho)
            .is_some_and(|resto| resto.chars().next_back().is_none_or(char::is_whitespace))
    })
}

/// O fim de `antes` está dentro de um bloco (```) ou de um trecho (`) de código.
fn dentro_de_codigo(antes: &str) -> bool {
    let partes: Vec<&str> = antes.split("```").collect();
    if (partes.len() - 1) % 2 == 1 {
        return true;
    }
    let crases: usize = partes.iter().step_by(2).map(|parte| parte.matches('`').count()).sum();
    crases % 2 == 1
}

/// Troca o atalho que acabou de ser fechado por um espaço (ou uma quebra) logo antes do `cursor`
/// (em caracteres) pelo emoji dele (W `substituirAtalhoAntesDoCursor`). `None`: não há o que
/// trocar.
pub fn substituir_atalho_antes_do_cursor(texto: &str, cursor: usize) -> Option<TrocaDeAtalho> {
    let corte = texto.char_indices().nth(cursor).map_or(texto.len(), |(i, _)| i);
    let (antes, depois) = texto.split_at(corte);
    let espaco = antes.chars().next_back().filter(|c| c.is_whitespace())?;
    let sem_o_espaco = antes.len() - espaco.len_utf8();
    let (atalho, emoji) = atalho_antes(antes, sem_o_espaco)?;
    if dentro_de_codigo(antes) {
        return None;
    }
    let novo_antes = format!("{}{emoji}{espaco}", &antes[..sem_o_espaco - atalho.len()]);
    let cursor = novo_antes.chars().count();
    Some(TrocaDeAtalho {
        texto: format!("{novo_antes}{depois}"),
        cursor,
    })
}

/// No envio, troca o atalho que ficou no fim da mensagem, sem espaço depois (W
/// `substituirAtalhoNoFim`).
pub fn substituir_atalho_no_fim(texto: &str) -> String {
    let Some((atalho, emoji)) = atalho_antes(texto, texto.len()) else {
        return texto.to_owned();
    };
    if dentro_de_codigo(texto) {
        return texto.to_owned();
    }
    format!("{}{emoji}", &texto[..texto.len() - atalho.len()])
}

#[cfg(test)]
mod testes {
    use super::*;

    fn troca(texto: &str, cursor: usize) -> TrocaDeAtalho {
        TrocaDeAtalho {
            texto: texto.to_owned(),
            cursor,
        }
    }

    // Os casos do web (`utilsTexto.test.ts`, "atalhos de emoji") e do Kotlin (`AtalhosTest.kt`),
    // com o cursor em caracteres.

    #[test]
    fn troca_o_atalho_logo_antes_do_espaco_e_ajusta_o_cursor() {
        assert_eq!(substituir_atalho_antes_do_cursor("oi :) ", 6), Some(troca("oi 🙂 ", 5)));
        assert_eq!(
            substituir_atalho_antes_do_cursor(":D\nlinha", 3),
            Some(troca("😃\nlinha", 2))
        );
    }

    #[test]
    fn o_atalho_mais_longo_vence() {
        assert_eq!(
            substituir_atalho_antes_do_cursor(":-) ", 4).map(|t| t.texto),
            Some("🙂 ".to_owned())
        );
        assert_eq!(
            substituir_atalho_antes_do_cursor(":'( ", 4).map(|t| t.texto),
            Some("😢 ".to_owned())
        );
    }

    #[test]
    fn nao_troca_dentro_de_palavra_url_ou_codigo() {
        assert_eq!(substituir_atalho_antes_do_cursor("http:/ ", 7), None);
        assert_eq!(substituir_atalho_antes_do_cursor("`:) ", 4), None);
        assert_eq!(substituir_atalho_antes_do_cursor("```\n:) ", 7), None);
        assert_eq!(substituir_atalho_antes_do_cursor("sem atalho ", 11), None);
        assert_eq!(substituir_atalho_antes_do_cursor("oi:) ", 5), None, "colado na palavra");
    }

    #[test]
    fn so_troca_com_o_espaco_logo_antes_do_cursor() {
        assert_eq!(substituir_atalho_antes_do_cursor("oi :)", 5), None, "sem o espaço");
        assert_eq!(
            substituir_atalho_antes_do_cursor("oi :) ", 5),
            None,
            "o cursor antes do espaço"
        );
        assert_eq!(substituir_atalho_antes_do_cursor("", 0), None);
        // O cursor no meio: o resto fica depois do emoji.
        assert_eq!(substituir_atalho_antes_do_cursor("a :) b", 5), Some(troca("a 🙂 b", 4)));
        // Depois de um emoji (contado como um caractere) e com o cursor além do fim.
        assert_eq!(
            substituir_atalho_antes_do_cursor("😀 <3 ", 99),
            Some(troca("😀 ❤️ ", 5))
        );
    }

    #[test]
    fn fora_do_codigo_fechado_troca() {
        assert_eq!(
            substituir_atalho_antes_do_cursor("`x` :) ", 7).map(|t| t.texto),
            Some("`x` 🙂 ".to_owned())
        );
        assert_eq!(
            substituir_atalho_antes_do_cursor("```\nx\n```\n;) ", 13).map(|t| t.texto),
            Some("```\nx\n```\n😉 ".to_owned())
        );
    }

    #[test]
    fn no_envio_troca_o_atalho_que_ficou_no_fim() {
        assert_eq!(substituir_atalho_no_fim("valeu <3"), "valeu ❤️");
        assert_eq!(substituir_atalho_no_fim("\\o/"), "🙌");
        assert_eq!(substituir_atalho_no_fim("código `x :)"), "código `x :)");
        assert_eq!(substituir_atalho_no_fim("nada aqui"), "nada aqui");
        assert_eq!(substituir_atalho_no_fim("XD"), "😆");
        assert_eq!(substituir_atalho_no_fim("oi:)"), "oi:)", "colado na palavra");
        assert_eq!(substituir_atalho_no_fim(""), "");
    }

    #[test]
    fn toda_a_tabela_do_web_troca() {
        assert_eq!(ATALHOS.len(), 20);
        for (atalho, emoji) in ATALHOS {
            assert_eq!(substituir_atalho_no_fim(&format!("oi {atalho}")), format!("oi {emoji}"));
        }
    }
}
