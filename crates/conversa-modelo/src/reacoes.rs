//! As reações (7.2 e 7.3, FC-500 e FC-501, ENV-17; K `core/model` `Reacoes.kt`; W
//! `components/MensagemAcoes.vue`, `MessageBubble.vue`, `stores/chat.ts`).

use time::{Date, OffsetDateTime, UtcOffset};

use crate::mensagem::{Reacao, UsuarioReacao};

/// Os emojis rápidos do menu da mensagem e da barra do Ctrl + clique direito, na ordem do web (W
/// `emojisLinha1` e `emojisLinha2`; K `REACOES_RAPIDAS`).
pub const REACOES_RAPIDAS: [&str; 7] = ["👍", "❤️", "😂", "😮", "😢", "👏", "🔥"];

/// O servidor recusa o emoji com mais de 10 *code points* (doc 01 §10.12, com um 500; K
/// `MAXIMO_CODE_POINTS_EMOJI`).
pub const MAXIMO_CODE_POINTS_EMOJI: usize = 10;

/// Os emojis diferentes que cada pessoa pode deixar na mesma mensagem (servidor `d4435db`; W
/// `LIMITE_REACOES_POR_PESSOA`).
pub const LIMITE_REACOES_POR_PESSOA: usize = 5;

/// Os chips à mostra embaixo da bolha; os outros ficam no "+N" (W `REACOES_A_MOSTRA`, `eaa8bac`).
pub const REACOES_A_MOSTRA: usize = 5;

/// O emoji pode ir ao servidor: não vazio e com até [`MAXIMO_CODE_POINTS_EMOJI`] *code points* (K
/// `emojiAceito`).
pub fn emoji_aceito(emoji: &str) -> bool {
    !emoji.trim().is_empty() && emoji.chars().count() <= MAXIMO_CODE_POINTS_EMOJI
}

/// Tirar a minha reação sempre pode; pôr um emoji novo, só abaixo do
/// [`LIMITE_REACOES_POR_PESSOA`] (o web confere antes da otimista; K `podeReagir`).
pub fn pode_reagir(reacoes: &[Reacao], emoji: &str) -> bool {
    let minhas = || reacoes.iter().filter(|r| r.reagiu);
    minhas().any(|r| r.emoji == emoji) || minhas().count() < LIMITE_REACOES_POR_PESSOA
}

/// Alterna a minha reação `emoji` (como o `PUT /mensagem/reacao`): se eu já reagi com ele, tira;
/// senão, põe, comigo (`eu`, `meu_nome`, reagindo `agora`) no fim de quem reagiu. A reação que
/// fica sem ninguém sai. É o que a tela mostra antes da resposta do servidor (ENV-17; K
/// `alternarReacao`). A mesma pessoa pode ter vários emojis na mesma mensagem.
pub fn alternar_reacao(reacoes: &[Reacao], emoji: &str, eu: i64, meu_nome: &str, agora: OffsetDateTime) -> Vec<Reacao> {
    let eu_reagindo = || UsuarioReacao {
        usuario_id: eu,
        nome: meu_nome.to_owned(),
        reagido_em: Some(agora),
        avatar_url: None,
    };
    let Some(existente) = reacoes.iter().position(|r| r.emoji == emoji) else {
        let mut lista = reacoes.to_vec();
        lista.push(Reacao {
            emoji: emoji.to_owned(),
            quantidade: 1,
            reagiu: true,
            usuarios: vec![eu_reagindo()],
        });
        return lista;
    };
    let mut lista = reacoes.to_vec();
    let reacao = &mut lista[existente];
    if reacao.reagiu {
        let restante = reacao.quantidade - 1;
        if restante <= 0 {
            lista.remove(existente);
        } else {
            reacao.quantidade = restante;
            reacao.reagiu = false;
            reacao.usuarios.retain(|u| u.usuario_id != eu);
        }
    } else {
        reacao.quantidade += 1;
        reacao.reagiu = true;
        reacao.usuarios.push(eu_reagindo());
    }
    lista
}

/// Os chips à mostra e os que vão para o "+N" (W `reacoesVisiveis` e `reacoesExtras`), na ordem do
/// servidor (a primeira reação de cada emoji antes).
pub fn dividir_reacoes(reacoes: &[Reacao]) -> (&[Reacao], &[Reacao]) {
    reacoes.split_at(reacoes.len().min(REACOES_A_MOSTRA))
}

/// A hora da reação na dica de quem reagiu (W `formatarHoraReacao`; K `horaDaReacao`): só a hora
/// hoje (`hoje`, a data no fuso local), senão o dia e a hora (`dd/MM HH:mm`), no `fuso`.
pub fn hora_da_reacao(em: OffsetDateTime, fuso: UtcOffset, hoje: Date) -> String {
    let local = em.to_offset(fuso);
    let hora = format!("{:02}:{:02}", local.hour(), local.minute());
    if local.date() == hoje {
        hora
    } else {
        format!("{:02}/{:02} {hora}", local.day(), u8::from(local.month()))
    }
}

#[cfg(test)]
mod testes {
    use time::macros::{date, datetime, offset};

    use super::*;

    const AGORA: OffsetDateTime = datetime!(2026-10-08 12:00 UTC);

    fn bruno() -> UsuarioReacao {
        UsuarioReacao {
            usuario_id: 8,
            nome: "Bruno".into(),
            reagido_em: Some(AGORA),
            avatar_url: None,
        }
    }

    fn ana() -> UsuarioReacao {
        UsuarioReacao {
            usuario_id: 7,
            nome: "Ana".into(),
            reagido_em: Some(AGORA),
            avatar_url: None,
        }
    }

    fn reacao(emoji: &str, quantidade: i32, reagiu: bool, usuarios: Vec<UsuarioReacao>) -> Reacao {
        Reacao {
            emoji: emoji.into(),
            quantidade,
            reagiu,
            usuarios,
        }
    }

    #[test]
    fn limite_de_5_emojis_meus_tirar_sempre_pode_o_sexto_nao() {
        let cinco: Vec<Reacao> = ["👍", "❤️", "😂", "😮", "😢"]
            .into_iter()
            .map(|e| reacao(e, 1, true, Vec::new()))
            .collect();
        let de_outro = reacao("🔥", 1, false, vec![bruno()]);

        let mut com_o_de_outro = cinco.clone();
        com_o_de_outro.push(de_outro.clone());
        assert!(!pode_reagir(&com_o_de_outro, "🔥"));
        assert!(pode_reagir(&cinco, "👍"));
        let mut quatro = cinco[1..].to_vec();
        quatro.push(de_outro);
        assert!(pode_reagir(&quatro, "🔥"));
    }

    #[test]
    fn reagir_com_emoji_novo_cria_a_reacao_com_1_e_marcada() {
        let lista = alternar_reacao(&[], "👍", 7, "Ana", AGORA);

        assert_eq!(lista, [reacao("👍", 1, true, vec![ana()])]);
    }

    #[test]
    fn reagir_num_emoji_de_outro_soma_e_marca() {
        let lista = alternar_reacao(&[reacao("❤️", 1, false, vec![bruno()])], "❤️", 7, "Ana", AGORA);

        assert_eq!(lista.len(), 1);
        assert_eq!(lista[0].quantidade, 2);
        assert!(lista[0].reagiu);
        assert_eq!(
            lista[0].usuarios.iter().map(|u| u.usuario_id).collect::<Vec<_>>(),
            [8, 7]
        );
    }

    #[test]
    fn tirar_a_minha_reacao_subtrai_e_some_quando_chega_a_zero() {
        let minha_so = reacao("😂", 1, true, vec![ana()]);
        let com_bruno = reacao("👍", 2, true, vec![bruno(), ana()]);

        let lista = alternar_reacao(&[minha_so, com_bruno.clone()], "😂", 7, "Ana", AGORA);
        assert_eq!(lista, [com_bruno]);

        let depois = alternar_reacao(&lista, "👍", 7, "Ana", AGORA);
        assert_eq!(depois.len(), 1);
        assert_eq!(depois[0].quantidade, 1);
        assert!(!depois[0].reagiu);
        assert_eq!(depois[0].usuarios, [bruno()]);
    }

    #[test]
    fn emoji_aceito_ate_10_code_points() {
        assert!(emoji_aceito("👍"));
        // A família com os modificadores: 7 code points.
        assert!(emoji_aceito("👨‍👩‍👧‍👦"));
        // No limite: o beijo com os dois tons de pele tem 10 code points e ainda vai.
        assert_eq!("👨🏻‍❤️‍💋‍👨🏼".chars().count(), 10);
        assert!(emoji_aceito("👨🏻‍❤️‍💋‍👨🏼"));
        assert!(emoji_aceito(&"👍".repeat(10)));
        assert!(!emoji_aceito(""));
        assert!(!emoji_aceito(&"👍".repeat(11)));
    }

    #[test]
    fn cinco_chips_a_mostra_e_o_resto_no_mais() {
        let sete: Vec<Reacao> = REACOES_RAPIDAS
            .into_iter()
            .map(|e| reacao(e, 1, false, Vec::new()))
            .collect();
        let (a_mostra, extras) = dividir_reacoes(&sete);
        assert_eq!(a_mostra.len(), 5);
        assert_eq!(
            extras.iter().map(|r| r.emoji.as_str()).collect::<Vec<_>>(),
            ["👏", "🔥"]
        );
        let (a_mostra, extras) = dividir_reacoes(&sete[..2]);
        assert_eq!((a_mostra.len(), extras.len()), (2, 0));
    }

    #[test]
    fn a_hora_da_reacao_e_so_a_hora_hoje_e_o_dia_e_a_hora_antes() {
        let fuso = offset!(-3);
        let hoje = date!(2026 - 10 - 08);
        let em = datetime!(2026-10-08 15:00 UTC);
        assert_eq!(hora_da_reacao(em, fuso, hoje), "12:00");
        assert_eq!(hora_da_reacao(em - time::Duration::days(1), fuso, hoje), "07/10 12:00");
        // A data é a do fuso: 01:30 UTC ainda é ontem em São Paulo.
        assert_eq!(
            hora_da_reacao(datetime!(2026-10-08 01:30 UTC), fuso, hoje),
            "07/10 22:30"
        );
    }
}
