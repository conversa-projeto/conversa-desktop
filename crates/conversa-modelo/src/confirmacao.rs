//! A confirmação de leitura (≈ K `core/model` `Confirmacao.kt`; MSG-21, ENV-24, ENV-27; W
//! `MessageBubble.vue` e `MensagemAcoes.vue`): quem precisa confirmar sem os bots (2.27, CON-16,
//! S27), o chip embaixo da bolha e o resumo de quem enviou (7.19, FC-521), quem falta confirmar e o
//! prazo para pedir depois do envio (7.26, FC-525).

use std::collections::HashSet;

use time::{Duration, OffsetDateTime};

use crate::conversa::MembroConversa;
use crate::lista::normalizar_busca;
use crate::mensagem::{ConfirmacaoLeitura, DestinatarioConfirmacao, Mensagem};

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

/// O que quem enviou (ou quem não está na lista) vê no chip (W `textoConfirmacoes`; K
/// `ResumoConfirmacao`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResumoConfirmacao {
    /// "Aguardando confirmação": ninguém confirmou ainda.
    Aguardando,
    /// "Confirmada por N de T".
    PorDe { quantos: usize, total: usize },
    /// "Confirmada por N": a recém-enviada ainda não tem o total do servidor.
    Por(usize),
}

/// O resumo de `confirmacao` (W `textoConfirmacoes`; K `resumoConfirmacao`).
pub fn resumo_confirmacao(confirmacao: &ConfirmacaoLeitura) -> ResumoConfirmacao {
    let quantos = confirmacao.usuarios.len();
    let total = usize::try_from(confirmacao.total).unwrap_or(0);
    match (quantos, total) {
        (0, _) => ResumoConfirmacao::Aguardando,
        (quantos, 0) => ResumoConfirmacao::Por(quantos),
        (quantos, total) => ResumoConfirmacao::PorDe { quantos, total },
    }
}

/// O chip da confirmação embaixo da bolha (W `MessageBubble.vue`; K `ConfirmacaoNaBolha`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChipDaConfirmacao {
    /// Estou na lista e ainda não confirmei: "Confirmar leitura" (a caixa vazia; o clique confirma).
    Confirmar,
    /// Já confirmei: "Leitura confirmada" (a caixa marcada; o clique não faz nada).
    Confirmada,
    /// Quem enviou, e quem não está na lista: o resumo (sem clique).
    Resumo(ResumoConfirmacao),
}

/// O chip de `confirmacao` para quem olha: o `pode_confirmar` e o `confirmou` vêm calculados pelo
/// servidor para a conta do token (doc 01 §10.2; para o autor, sempre `false`).
pub fn chip_da_confirmacao(confirmacao: &ConfirmacaoLeitura) -> ChipDaConfirmacao {
    if confirmacao.confirmou {
        ChipDaConfirmacao::Confirmada
    } else if confirmacao.pode_confirmar {
        ChipDaConfirmacao::Confirmar
    } else {
        ChipDaConfirmacao::Resumo(resumo_confirmacao(confirmacao))
    }
}

/// Quem está na lista e ainda não confirmou, na ordem da lista ("Falta confirmar"; W
/// `pendentesConfirmacao`; K `faltaConfirmar`).
pub fn falta_confirmar(confirmacao: &ConfirmacaoLeitura) -> Vec<&DestinatarioConfirmacao> {
    confirmacao
        .destinatarios
        .iter()
        .filter(|d| !confirmacao.usuarios.iter().any(|u| u.usuario_id == d.usuario_id))
        .collect()
}

/// Até quando quem enviou pode pedir a confirmação depois do envio (servidor
/// `PRAZO_PEDIR_CONFIRMACAO_HORAS`; W `PRAZO_PEDIR_CONFIRMACAO_MS`).
pub const PRAZO_PEDIR_CONFIRMACAO: Duration = Duration::hours(24);

/// "Pedir confirmação de leitura" no menu (FC-525; W `podePedirConfirmacao`; K
/// `podePedirConfirmacao`): a minha (`eu`), já salva (id do servidor), não oculta, que ainda não
/// pede confirmação, de `coalesce(visivel_em, inserida)` até 24 h depois (a agendada que ainda não
/// saiu, não). A permissão `confirmacao` e a direta com bot ficam com quem chama.
pub fn pode_pedir_confirmacao(mensagem: &Mensagem, eu: i64, agora: OffsetDateTime) -> bool {
    if mensagem.remetente_id != eu || mensagem.confirmacao.is_some() || mensagem.oculta() || mensagem.id <= 0 {
        return false;
    }
    let enviada = mensagem.data_efetiva();
    enviada <= agora && agora - enviada < PRAZO_PEDIR_CONFIRMACAO
}

/// Os membros do "Quem precisa confirmar" que batem com o filtro, sem acento nem maiúsculas (W
/// `filtrados`; K `filtrarMembros`). O filtro só de espaços mostra todos.
pub fn filtrar_membros<'a>(membros: &'a [MembroConversa], termo: &str) -> Vec<&'a MembroConversa> {
    let busca = normalizar_busca(termo.trim());
    membros
        .iter()
        .filter(|m| busca.is_empty() || normalizar_busca(&m.nome).contains(&busca))
        .collect()
}

#[cfg(test)]
mod testes {
    use time::macros::datetime;

    use super::*;
    use crate::mensagem::ConfirmacaoUsuario;

    const AGORA: OffsetDateTime = datetime!(2026-10-15 12:00 UTC);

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

    fn confirmacao(total: i32, confirmaram: &[i64], destinatarios: &[i64]) -> ConfirmacaoLeitura {
        ConfirmacaoLeitura {
            total,
            confirmou: false,
            pode_confirmar: false,
            destinatarios: destinatarios
                .iter()
                .map(|&usuario_id| DestinatarioConfirmacao {
                    usuario_id,
                    nome: format!("u{usuario_id}"),
                })
                .collect(),
            usuarios: confirmaram
                .iter()
                .map(|&usuario_id| ConfirmacaoUsuario {
                    usuario_id,
                    nome: format!("u{usuario_id}"),
                    avatar_url: None,
                    confirmada_em: Some(AGORA),
                })
                .collect(),
        }
    }

    fn mensagem(id: i64, remetente_id: i64, inserida: OffsetDateTime) -> Mensagem {
        Mensagem {
            id,
            remetente_id,
            remetente: "Ana".into(),
            conversa_id: 42,
            inserida,
            visivel_em: None,
            excluida_em: None,
            referencia: None,
            recebida: true,
            visualizada: true,
            reproduzida: false,
            conteudos: Vec::new(),
            reacoes: Vec::new(),
            enviando: false,
            falhou: false,
            postagem: None,
            confirmacao: None,
            postagem_id: None,
            pastas: Vec::new(),
        }
    }

    #[test]
    fn o_resumo_de_quem_enviou_e_aguardando_n_de_t_ou_so_n_sem_o_total() {
        assert_eq!(
            resumo_confirmacao(&confirmacao(3, &[], &[])),
            ResumoConfirmacao::Aguardando
        );
        assert_eq!(
            resumo_confirmacao(&confirmacao(3, &[8, 9], &[])),
            ResumoConfirmacao::PorDe { quantos: 2, total: 3 }
        );
        assert_eq!(
            resumo_confirmacao(&confirmacao(0, &[8], &[])),
            ResumoConfirmacao::Por(1)
        );
        // O total negativo (não vem do servidor) conta como sem o total.
        assert_eq!(
            resumo_confirmacao(&confirmacao(-1, &[8], &[])),
            ResumoConfirmacao::Por(1)
        );
    }

    #[test]
    fn o_chip_e_confirmar_para_quem_esta_na_lista_e_confirmada_depois() {
        let mut minha_vez = confirmacao(2, &[], &[7, 8]);
        minha_vez.pode_confirmar = true;
        assert_eq!(chip_da_confirmacao(&minha_vez), ChipDaConfirmacao::Confirmar);

        let mut confirmei = confirmacao(2, &[7], &[7, 8]);
        confirmei.confirmou = true;
        assert_eq!(chip_da_confirmacao(&confirmei), ChipDaConfirmacao::Confirmada);

        // Quem enviou (e quem não está na lista) vê o resumo.
        assert_eq!(
            chip_da_confirmacao(&confirmacao(2, &[7], &[7, 8])),
            ChipDaConfirmacao::Resumo(ResumoConfirmacao::PorDe { quantos: 1, total: 2 })
        );
        assert_eq!(
            chip_da_confirmacao(&confirmacao(2, &[], &[7, 8])),
            ChipDaConfirmacao::Resumo(ResumoConfirmacao::Aguardando)
        );
    }

    #[test]
    fn falta_confirmar_sao_os_da_lista_que_ainda_nao_confirmaram() {
        let c = confirmacao(3, &[9], &[8, 9, 35]);
        let falta: Vec<i64> = falta_confirmar(&c).iter().map(|d| d.usuario_id).collect();
        assert_eq!(falta, [8, 35]);
        assert!(falta_confirmar(&confirmacao(1, &[8], &[8])).is_empty());
    }

    #[test]
    fn pedir_depois_so_na_minha_salva_visivel_nao_oculta_sem_pedido_e_ate_24_h() {
        let minha = mensagem(10, 7, AGORA - Duration::minutes(1));
        assert!(pode_pedir_confirmacao(&minha, 7, AGORA));
        // De outra pessoa, ainda saindo, oculta ou que já pede: não.
        assert!(!pode_pedir_confirmacao(&mensagem(10, 8, minha.inserida), 7, AGORA));
        assert!(!pode_pedir_confirmacao(&mensagem(-1, 7, minha.inserida), 7, AGORA));
        let oculta = Mensagem {
            excluida_em: Some(AGORA),
            ..minha.clone()
        };
        assert!(!pode_pedir_confirmacao(&oculta, 7, AGORA));
        let ja_pede = Mensagem {
            confirmacao: Some(confirmacao(1, &[], &[8])),
            ..minha.clone()
        };
        assert!(!pode_pedir_confirmacao(&ja_pede, 7, AGORA));
        // O prazo conta de coalesce(visivel_em, inserida): a agendada que não saiu não; 24 h depois
        // não; um segundo antes, sim.
        let agendada = Mensagem {
            visivel_em: Some(AGORA + Duration::minutes(10)),
            ..minha.clone()
        };
        assert!(!pode_pedir_confirmacao(&agendada, 7, AGORA));
        assert!(!pode_pedir_confirmacao(
            &mensagem(10, 7, AGORA - Duration::hours(24)),
            7,
            AGORA
        ));
        assert!(pode_pedir_confirmacao(
            &mensagem(10, 7, AGORA - Duration::hours(24) + Duration::seconds(1)),
            7,
            AGORA
        ));
        // A agendada que saiu há pouco conta da saída, e não de quando foi escrita.
        let saiu = Mensagem {
            inserida: AGORA - Duration::days(3),
            visivel_em: Some(AGORA - Duration::hours(1)),
            ..minha
        };
        assert!(pode_pedir_confirmacao(&saiu, 7, AGORA));
    }

    #[test]
    fn o_filtro_de_quem_precisa_confirmar_ignora_acento_e_maiusculas() {
        let membro = |vinculo_id: i64, usuario_id: i64, nome: &str| MembroConversa {
            vinculo_id,
            usuario_id,
            nome: nome.into(),
            avatar_url: None,
        };
        let membros = [membro(1, 8, "Bruno"), membro(2, 9, "Élcio"), membro(3, 35, "Ana")];
        let ids =
            |filtro: &str| -> Vec<i64> { filtrar_membros(&membros, filtro).iter().map(|m| m.usuario_id).collect() };

        assert_eq!(ids("elc"), [9]);
        assert_eq!(ids("  "), [8, 9, 35]);
        assert!(ids("zé").is_empty());
    }
}
