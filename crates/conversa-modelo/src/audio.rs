//! O áudio das mensagens (TODO 4.8, FC-405, ANX-10; ≈ K `core/model` `DadosAudio.kt` e o
//! `chaveDoAudio` do `ChatViewModel.kt`; W `composables/useAudioPlayer.ts`): a chave de cada áudio
//! na tela, os áudios à mostra de uma mensagem e o texto do tempo do player.

use crate::chat::formatar_duracao;
use crate::mensagem::{Conteudo, Mensagem};

/// Identifica um áudio na tela (K `chaveDoAudio`): a conversa, a mensagem e a ordem do conteúdo. A
/// mesma gravação pode estar em duas mensagens (a encaminhada): o identificador não serve.
pub fn chave_do_audio(conversa_id: i64, mensagem_id: i64, ordem: i32) -> String {
    format!("{conversa_id}:{mensagem_id}:{ordem}")
}

/// O contrário de [`chave_do_audio`]: a conversa, a mensagem e a ordem.
pub fn partes_da_chave(chave: &str) -> Option<(i64, i64, i32)> {
    let mut partes = chave.split(':');
    let conversa = partes.next()?.parse().ok()?;
    let mensagem = partes.next()?.parse().ok()?;
    let ordem = partes.next()?.parse().ok()?;
    partes.next().is_none().then_some((conversa, mensagem, ordem))
}

/// Os áudios à mostra da `mensagem` (os arquivos de áudio, tipo 4, e as gravações, tipo 5), na
/// ordem dos conteúdos. A oculta não mostra nenhum.
pub fn audios_da(mensagem: &Mensagem) -> Vec<&Conteudo> {
    if mensagem.oculta() {
        return Vec::new();
    }
    let mut audios: Vec<&Conteudo> = mensagem.conteudos.iter().filter(|c| c.tipo.eh_audio()).collect();
    audios.sort_by_key(|c| c.ordem);
    audios
}

/// Os segundos inteiros que o player mostra (o `Math.floor` do `formatarDuracao` do web).
fn inteiros(segundos: f64) -> i64 {
    if segundos.is_finite() {
        // A duração de um áudio cabe folgada num i64 (o servidor aceita até 24 h).
        segundos.max(0.0).floor() as i64
    } else {
        0
    }
}

/// O texto do tempo no player (W `AudioPlayerGravacao.vue`; K `textoDoTempoDoAudio`): tocando ou
/// parado no meio (`posicao`), "atual / total", ou só o atual sem o total; senão, o total, e
/// "--:--" sem ele. O total zero não conta (o `duracaoTotal ?` do web).
pub fn texto_do_tempo_do_audio(posicao: Option<f64>, total: Option<f64>) -> String {
    let total = total.filter(|t| t.is_finite() && *t > 0.0).map(inteiros);
    match (posicao, total) {
        (None, total) => formatar_duracao(total),
        (Some(posicao), None) => formatar_duracao(Some(inteiros(posicao))),
        (Some(posicao), Some(total)) => format!(
            "{} / {}",
            formatar_duracao(Some(inteiros(posicao))),
            formatar_duracao(Some(total))
        ),
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::mensagem::TipoConteudo;

    fn conteudo(ordem: i32, tipo: TipoConteudo) -> Conteudo {
        Conteudo {
            id: None,
            ordem,
            tipo,
            conteudo: format!("id{ordem}"),
            nome: String::new(),
            extensao: String::new(),
            transcricao_status: Default::default(),
            transcricao: String::new(),
            chat_chamada_id: None,
            duracao: None,
            intensidade: None,
        }
    }

    /// Uma mensagem da conversa 5 com os `conteudos` (as de id par são minhas, como no teste do
    /// Kotlin).
    pub(super) fn mensagem(id: i64, conteudos: Vec<Conteudo>) -> Mensagem {
        Mensagem {
            id,
            remetente_id: if id % 2 == 0 { 7 } else { 8 },
            remetente: "Ana".into(),
            conversa_id: 5,
            inserida: time::OffsetDateTime::UNIX_EPOCH,
            visivel_em: None,
            excluida_em: None,
            referencia: None,
            recebida: true,
            visualizada: true,
            reproduzida: false,
            conteudos,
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
    fn a_chave_vai_e_volta() {
        let chave = chave_do_audio(42, 1001, 3);
        assert_eq!(chave, "42:1001:3");
        assert_eq!(partes_da_chave(&chave), Some((42, 1001, 3)));
        // A otimista tem id negativo.
        assert_eq!(partes_da_chave(&chave_do_audio(42, -7, 1)), Some((42, -7, 1)));
        assert_eq!(partes_da_chave("42:1001"), None);
        assert_eq!(partes_da_chave("42:1001:3:9"), None);
        assert_eq!(partes_da_chave("a:b:c"), None);
    }

    #[test]
    fn os_audios_da_mensagem_na_ordem_e_nenhum_na_oculta() {
        let mut mensagem = mensagem(
            1,
            vec![
                conteudo(3, TipoConteudo::GravacaoAudio),
                conteudo(1, TipoConteudo::Audio),
                conteudo(2, TipoConteudo::Texto),
                conteudo(4, TipoConteudo::Arquivo),
            ],
        );
        let ordens: Vec<i32> = audios_da(&mensagem).iter().map(|c| c.ordem).collect();
        assert_eq!(ordens, [1, 3]);
        mensagem.excluida_em = Some(time::OffsetDateTime::UNIX_EPOCH);
        assert!(audios_da(&mensagem).is_empty());
    }

    #[test]
    fn tempo_do_player_atual_sobre_total_como_o_web() {
        assert_eq!(texto_do_tempo_do_audio(None, Some(12.0)), "00:12");
        assert_eq!(texto_do_tempo_do_audio(Some(5.0), Some(12.0)), "00:05 / 00:12");
        assert_eq!(texto_do_tempo_do_audio(Some(5.0), None), "00:05");
        assert_eq!(texto_do_tempo_do_audio(None, None), "--:--");
        // Os segundos inteiros, para baixo (o `Math.floor` do web): 44,95 s é 00:44.
        assert_eq!(texto_do_tempo_do_audio(Some(61.9), Some(44.95)), "01:01 / 00:44");
        // O total zero (ou estranho) não conta.
        assert_eq!(texto_do_tempo_do_audio(Some(3.0), Some(0.0)), "00:03");
        assert_eq!(texto_do_tempo_do_audio(None, Some(f64::NAN)), "--:--");
        assert_eq!(texto_do_tempo_do_audio(Some(-1.0), Some(f64::INFINITY)), "00:00");
    }
}
