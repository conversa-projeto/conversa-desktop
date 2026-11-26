//! A sugestão de texto da IA ao digitar (ENV-25, TODO 7.30; doc 01 §13.6; W
//! `composables/useSugestaoIa.ts`; K `core/model` `Sugestao.kt`). As posições são em caracteres
//! (as do `Memo` do Aylis), não em bytes.

use std::time::Duration;

/// A pausa na digitação antes de pedir (W `PAUSA_MS`).
pub const ESPERA_SUGESTAO: Duration = Duration::from_millis(600);

/// Caracteres antes do cursor (sem os espaços das pontas) para valer pedir (W `MINIMO_CARACTERES`).
pub const MINIMO_SUGESTAO: usize = 3;

/// O servidor recusa texto maior (400).
pub const MAXIMO_TEXTO_SUGESTAO: usize = 4_000;

/// Pede só sem seleção, com o cursor no fim (depois dele, só espaço) e com pelo menos
/// [`MINIMO_SUGESTAO`] caracteres antes dele, como o web (K `podePedirSugestao`). `inicio` e `fim`
/// são a seleção, em caracteres.
pub fn pode_pedir_sugestao(texto: &str, inicio: usize, fim: usize) -> bool {
    let total = texto.chars().count();
    if inicio != fim || fim > total {
        return false;
    }
    let (antes, depois) = partir(texto, fim);
    depois.trim().is_empty() && antes.trim().chars().count() >= MINIMO_SUGESTAO
}

/// O que vai ao servidor: o texto até o `cursor` (em caracteres), cortado no limite; fica o fim,
/// que é o que a IA continua (K `textoParaSugestao`).
pub fn texto_para_sugestao(texto: &str, cursor: usize) -> String {
    let (antes, _) = partir(texto, cursor.min(texto.chars().count()));
    let sobra = antes.chars().count().saturating_sub(MAXIMO_TEXTO_SUGESTAO);
    antes.chars().skip(sobra).collect()
}

/// O texto antes e depois do caractere `posicao` (que já cabe no texto).
fn partir(texto: &str, posicao: usize) -> (&str, &str) {
    let byte = texto.char_indices().nth(posicao).map_or(texto.len(), |(i, _)| i);
    texto.split_at(byte)
}

#[cfg(test)]
mod testes {
    use super::*;

    // Os casos do `SugestaoTest.kt` do Kotlin.
    #[test]
    fn pede_so_com_o_cursor_no_fim_sem_selecao_e_com_o_minimo() {
        assert!(pode_pedir_sugestao("Oi, tudo", 8, 8));
        assert!(pode_pedir_sugestao("Oi, tudo  ", 8, 8), "depois do cursor, só espaço");
        assert!(!pode_pedir_sugestao("Oi, tudo", 3, 3), "o cursor no meio");
        assert!(!pode_pedir_sugestao("Oi, tudo", 0, 8), "com seleção");
        assert!(!pode_pedir_sugestao("Oi", 2, 2), "menos de 3");
        assert!(!pode_pedir_sugestao("  Oi  ", 6, 6), "os espaços não contam");
        assert!(pode_pedir_sugestao("Olá", 3, 3));
        assert!(!pode_pedir_sugestao("Olá", 4, 4), "o cursor fora do texto");
        assert!(!pode_pedir_sugestao("", 0, 0));
    }

    #[test]
    fn as_posicoes_sao_em_caracteres() {
        // "ção" tem 3 caracteres e 5 bytes: o cursor 6 é o fim de "canção".
        assert!(pode_pedir_sugestao("canção", 6, 6));
        assert_eq!(texto_para_sugestao("canção nova", 6), "canção");
        assert_eq!(texto_para_sugestao("😀 ok", 4), "😀 ok");
    }

    #[test]
    fn o_texto_vai_ate_o_cursor_e_fica_o_fim_no_limite() {
        assert_eq!(texto_para_sugestao("Oi, tudo bem", 8), "Oi, tudo");
        assert_eq!(texto_para_sugestao("Oi", 99), "Oi");
        let longo = format!("{}fim", "a".repeat(MAXIMO_TEXTO_SUGESTAO));
        let total = longo.chars().count();
        let enviado = texto_para_sugestao(&longo, total);
        assert_eq!(enviado.chars().count(), MAXIMO_TEXTO_SUGESTAO);
        assert!(enviado.ends_with("fim"));
    }
}
