//! Quem avisa uma mensagem nova, quando o aviso fecha e o que o contador conta (NOT-01, NOT-02,
//! NOT-03; doc 03 §7.8; W `stores/chat.ts` :1043-1048 e :239; ≈ K `app`
//! `notificacoes/NotificadorMensagens.kt`, `decidirAviso`). O toast e o som são da Etapa 5
//! (FC-603, FC-613) e o contador da barra de tarefas, da 5.6; a regra fica aqui desde a 2.11
//! (CON-04: a arquivada não avisa, não toca e não conta).

use std::collections::BTreeSet;

use crate::conversa::Conversa;
use crate::lista::nao_lidas_na_lista;

/// As conversas do lote que avisam (um aviso cada uma e um som só pelo lote, como o web): não a
/// arquivada, nem a aberta com a janela focada (`em_foco`). As mensagens minhas e as já lidas não
/// chegam aqui: a sincronização só manda as conversas com mensagem nova de outra pessoa ainda não
/// lida. A que não está na lista avisa, como no web (`conversaArquivada` é falso sem a conversa).
pub fn conversas_que_avisam(lote: &BTreeSet<i64>, conversas: &[Conversa], em_foco: Option<i64>) -> Vec<i64> {
    lote.iter()
        .copied()
        .filter(|&id| Some(id) != em_foco && !arquivada(conversas, id))
        .collect()
}

/// Os avisos abertos que fecham: os das conversas arquivadas (o web fecha ao arquivar). Ao zerar o
/// contador e ao abrir a conversa, com a Etapa 5 (5.5).
pub fn avisos_que_fecham(abertos: &BTreeSet<i64>, conversas: &[Conversa]) -> Vec<i64> {
    abertos.iter().copied().filter(|&id| arquivada(conversas, id)).collect()
}

/// O total de não lidas do contador da barra de tarefas e da bandeja (5.6, DSK-11): a arquivada
/// não conta, como o contador do item (`nao_lidas_na_lista`).
pub fn total_de_nao_lidas(conversas: &[Conversa]) -> i64 {
    conversas.iter().map(|c| i64::from(nao_lidas_na_lista(c))).sum()
}

fn arquivada(conversas: &[Conversa], id: i64) -> bool {
    conversas.iter().any(|c| c.id == id && c.arquivada())
}

#[cfg(test)]
mod testes {
    use time::macros::datetime;

    use super::*;
    use crate::conversa::TipoConversa;

    fn conversa(id: i64, nao_lidas: i32, arquivada: bool) -> Conversa {
        Conversa {
            id,
            tipo: TipoConversa::Grupo,
            descricao: None,
            nome: None,
            destinatario_id: None,
            ultima_mensagem_id: 0,
            ultima_mensagem_em: None,
            ultima_mensagem_texto: None,
            nao_lidas,
            fixada_ordem: None,
            arquivada_em: arquivada.then_some(datetime!(2026-11-11 12:00 UTC)),
            avatar_url: None,
            emoji: None,
            chamada: false,
        }
    }

    #[test]
    fn a_arquivada_e_a_aberta_com_a_janela_focada_nao_avisam() {
        let conversas = [conversa(1, 1, false), conversa(2, 1, true), conversa(3, 1, false)];
        // A 9 ainda não está na lista: avisa.
        let lote = BTreeSet::from([1, 2, 3, 9]);
        assert_eq!(conversas_que_avisam(&lote, &conversas, None), [1, 3, 9]);
        assert_eq!(conversas_que_avisam(&lote, &conversas, Some(3)), [1, 9]);
        // Só a arquivada: nenhum aviso (e nenhum som).
        assert!(conversas_que_avisam(&BTreeSet::from([2]), &conversas, None).is_empty());
    }

    #[test]
    fn o_aviso_da_que_foi_arquivada_fecha() {
        let conversas = [conversa(1, 1, false), conversa(2, 1, true), conversa(3, 1, true)];
        // A 3 está arquivada, mas não tinha aviso aberto.
        assert_eq!(avisos_que_fecham(&BTreeSet::from([1, 2]), &conversas), [2]);
        assert!(avisos_que_fecham(&BTreeSet::new(), &conversas).is_empty());
    }

    #[test]
    fn a_arquivada_nao_conta_no_total() {
        let conversas = [conversa(1, 3, false), conversa(2, 5, true), conversa(3, -1, false)];
        assert_eq!(total_de_nao_lidas(&conversas), 3);
    }
}
