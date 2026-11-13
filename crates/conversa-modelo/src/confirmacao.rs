//! A confirmação de leitura (≈ K `core/model` `Confirmacao.kt`; MSG-21, ENV-24). Por enquanto, só
//! quem precisa confirmar sem os bots (2.27, CON-16, S27); o resto (o resumo "Confirmada por N de
//! T", o "Falta confirmar", o prazo para pedir depois) entra com a 7.19 (FC-521).

use std::collections::HashSet;

/// O `confirmacao_usuarios` que vai ao servidor (CON-16). Sem a lista, o servidor pede a todos os
/// outros membros, inclusive aos bots, que nunca confirmam: o "N de T" não fecharia (S27). Com bot
/// no grupo, o "todos" (`escolhidos` `None`) vira a lista dos `outros` sem os `bots`; sem bot, fica
/// `None` (o servidor pede a todos). A lista escolhida perde os bots.
pub fn lista_de_confirmacao(escolhidos: Option<&[i64]>, outros: &[i64], bots: &HashSet<i64>) -> Option<Vec<i64>> {
    let sem_os_bots = |ids: &[i64]| ids.iter().copied().filter(|id| !bots.contains(id)).collect();
    match escolhidos {
        Some(escolhidos) => Some(sem_os_bots(escolhidos)),
        None if outros.iter().any(|id| bots.contains(id)) => Some(sem_os_bots(outros)),
        None => None,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn sem_bot_o_todos_fica_sem_lista_e_com_bot_vira_a_lista_sem_ele() {
        // Os casos do `ConfirmacaoTest.kt`.
        assert_eq!(lista_de_confirmacao(None, &[2, 3], &HashSet::new()), None);
        assert_eq!(
            lista_de_confirmacao(None, &[2, 3, 9], &HashSet::from([9])),
            Some(vec![2, 3])
        );
        assert_eq!(
            lista_de_confirmacao(Some(&[3, 9]), &[2, 3, 9], &HashSet::from([9])),
            Some(vec![3])
        );
    }

    #[test]
    fn a_lista_escolhida_fica_na_ordem_e_mesmo_vazia_vai_como_lista() {
        let bots = HashSet::from([9]);
        assert_eq!(
            lista_de_confirmacao(Some(&[5, 2, 4]), &[2, 4, 5], &bots),
            Some(vec![5, 2, 4])
        );
        assert_eq!(lista_de_confirmacao(Some(&[9]), &[2, 9], &bots), Some(vec![]));
        // Um bot fora do grupo não muda o "todos".
        assert_eq!(lista_de_confirmacao(None, &[2, 3], &bots), None);
    }
}
