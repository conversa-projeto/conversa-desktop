//! O áudio das mensagens (TODO 4.8, FC-405, ANX-10; ≈ K `core/model` `DadosAudio.kt` e o
//! `chaveDoAudio` do `ChatViewModel.kt`; W `composables/useAudioPlayer.ts`): a chave de cada áudio
//! na tela, os áudios à mostra de uma mensagem e o texto do tempo do player. A duração e a onda
//! medidas no envio (TODO 4.19, FC-421, ANX-10; W `utils/dadosAudio.ts`): os segundos com 2 casas,
//! os picos de 0 a 100 e as alturas das barras na bolha. Os áudios em sequência (TODO 4.20,
//! FC-425, ANX-19; K `AudiosEmSequencia.kt`): o que toca quando um termina.

use crate::chat::formatar_duracao;
use crate::mensagem::{Conteudo, Mensagem, TipoConteudo};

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

/// O texto da bolha vai em cima dos áudios (W `BolhaPadrao.vue`, que mostra os conteúdos na
/// `ordem`): algum conteúdo do texto (nem áudio, nem imagem, nem arquivo, que têm o lugar deles)
/// vem antes do primeiro áudio. Sem áudio à mostra, não. A bolha tem um texto só: o primeiro
/// conteúdo dele decide, e o texto que vier depois do áudio vai junto.
pub fn texto_antes_dos_audios(mensagem: &Mensagem) -> bool {
    let Some(primeiro) = audios_da(mensagem).first().map(|c| c.ordem) else {
        return false;
    };
    mensagem.conteudos.iter().any(|c| {
        !c.tipo.eh_audio() && !matches!(c.tipo, TipoConteudo::Imagem | TipoConteudo::Arquivo) && c.ordem < primeiro
    })
}

/// O áudio que toca depois que o da mensagem `mensagem_id` (conteúdo `ordem`) termina (ANX-19; K
/// `proximoAudio`; W o `tocarProximo` do `useAudioPlayer.ts`): o seguinte na mesma mensagem ou, na
/// mensagem logo abaixo (de quem for, as minhas inclusive), o primeiro dela. Sem áudio nessa
/// mensagem, a sequência para. `mensagens` na ordem do chat (a mais antiga primeiro); a oculta não
/// tem áudio à mostra, e a que não está na lista (rolou para fora, foi apagada) não tem próximo.
pub fn proximo_audio(mensagens: &[Mensagem], mensagem_id: i64, ordem: i32) -> Option<(&Mensagem, &Conteudo)> {
    let i = mensagens.iter().position(|m| m.id == mensagem_id)?;
    let atual = &mensagens[i];
    if let Some(conteudo) = audios_da(atual).into_iter().find(|c| c.ordem > ordem) {
        return Some((atual, conteudo));
    }
    let abaixo = mensagens.get(i + 1)?;
    audios_da(abaixo).first().map(|conteudo| (abaixo, *conteudo))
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

/// As velocidades do botão do player, na ordem do clique (9.8, FC-422, ANX-18; W `VELOCIDADES`, em
/// `useAudioPlayer.ts`): a escolhida vale para todos os áudios e fica guardada no computador.
pub const VELOCIDADES_DO_AUDIO: [f64; 4] = [1.0, 1.5, 2.0, 3.0];

/// A velocidade guardada, se é uma das [`VELOCIDADES_DO_AUDIO`]; senão (nenhuma, ou um valor que
/// outra versão gravou), 1x, como o `VELOCIDADES.includes(salva) ? salva : 1` do web.
pub fn velocidade_valida(guardada: Option<f64>) -> f64 {
    guardada.filter(|v| VELOCIDADES_DO_AUDIO.contains(v)).unwrap_or(1.0)
}

/// A próxima do clique: 1x → 1,5x → 2x → 3x → 1x (W `trocarVelocidade`). A que não está na lista
/// volta a 1x.
pub fn proxima_velocidade(atual: f64) -> f64 {
    let indice = VELOCIDADES_DO_AUDIO.iter().position(|v| *v == atual);
    indice.map_or(1.0, |i| VELOCIDADES_DO_AUDIO[(i + 1) % VELOCIDADES_DO_AUDIO.len()])
}

/// O texto do botão (W `rotuloVelocidade`): "1x", "1,5x", "2x", "3x", com a vírgula do pt-BR.
pub fn rotulo_da_velocidade(velocidade: f64) -> String {
    format!("{velocidade}x").replace('.', ",")
}

/// As barras da onda (o `BARRAS_ONDA` do web e do Kotlin; o servidor aceita até 200).
pub const BARRAS_ONDA: usize = 48;

/// A duração máxima que o servidor aceita (24 h).
pub const DURACAO_MAXIMA_AUDIO: f64 = 86_400.0;

/// A altura mínima de uma barra da onda na bolha, de 0 a 1 (o `Math.max(12, nivel)` do
/// `OndaAudio.vue`): o silêncio ainda mostra a barra.
pub const ALTURA_MINIMA_DA_ONDA: f32 = 0.12;

/// Os segundos com 2 casas, como o web (K `arredondarDuracao`).
pub fn arredondar_duracao(segundos: f64) -> f64 {
    (segundos * 100.0).round() / 100.0
}

/// O maior valor de cada trecho, de 0 a 100 relativo ao trecho mais alto (o `picos` do web; K
/// `picos`). `amostras`: os valores ao longo do áudio (o medidor passa o pico de cada janela de
/// 10 ms); o sinal não conta. Com menos amostras que barras, as que sobram ficam em zero (como o
/// web); o silêncio dá tudo zero.
pub fn picos(amostras: &[f32], barras: usize) -> Vec<i32> {
    let tamanho = (amostras.len() / barras.max(1)).max(1);
    let maximos: Vec<f32> = (0..barras)
        .map(|barra| {
            let inicio = (barra * tamanho).min(amostras.len());
            let fim = ((barra + 1) * tamanho).min(amostras.len());
            amostras[inicio..fim]
                .iter()
                .fold(0.0f32, |maximo, amostra| maximo.max(amostra.abs()))
        })
        .collect();
    let topo = maximos.iter().copied().fold(0.0f32, f32::max);
    maximos
        .iter()
        .map(|maximo| {
            if topo > 0.0 {
                // De 0 a 100: cabe folgado no i32.
                (maximo / topo * 100.0).round() as i32
            } else {
                0
            }
        })
        .collect()
}

/// As alturas das barras da onda na bolha, de 0 a 1, a partir da `intensidade` de 0 a 100 que o
/// servidor guardou, com a [`ALTURA_MINIMA_DA_ONDA`]. Vazia sem a intensidade: a bolha fica com a
/// barra fina (o `intensidade?.length` do web).
pub fn alturas_da_onda(intensidade: Option<&[i32]>) -> Vec<f32> {
    intensidade
        .unwrap_or_default()
        .iter()
        .map(|nivel| (*nivel as f32 / 100.0).clamp(ALTURA_MINIMA_DA_ONDA, 1.0))
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::mensagem::TipoConteudo;

    #[test]
    fn a_velocidade_passa_de_1x_a_3x_e_volta_e_o_rotulo_tem_a_virgula() {
        let mut v = velocidade_valida(None);
        let mut rotulos = vec![rotulo_da_velocidade(v)];
        for _ in 0..4 {
            v = proxima_velocidade(v);
            rotulos.push(rotulo_da_velocidade(v));
        }
        assert_eq!(rotulos, ["1x", "1,5x", "2x", "3x", "1x"]);
        // A guardada só vale se é uma das do botão; a estranha volta a 1x.
        assert_eq!(velocidade_valida(Some(2.0)), 2.0);
        assert_eq!(velocidade_valida(Some(1.25)), 1.0);
        assert_eq!(velocidade_valida(Some(f64::NAN)), 1.0);
        assert_eq!(proxima_velocidade(0.5), 1.0);
    }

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
    fn o_texto_vai_em_cima_dos_audios_quando_vem_antes_deles() {
        use TipoConteudo::{Arquivo, Audio, Figurinha, GravacaoAudio, Imagem, Localizacao, Texto};
        let com = |tipos: &[(i32, TipoConteudo)]| {
            mensagem(1, tipos.iter().map(|&(ordem, tipo)| conteudo(ordem, tipo)).collect())
        };
        // O texto antes do áudio (o "Segue o áudio" do teste da bolha), e fora da ordem da lista.
        assert!(texto_antes_dos_audios(&com(&[(1, Texto), (2, GravacaoAudio)])));
        assert!(texto_antes_dos_audios(&com(&[(3, Audio), (2, Texto)])));
        // O áudio antes: o texto embaixo, como sempre foi.
        assert!(!texto_antes_dos_audios(&com(&[(1, GravacaoAudio), (2, Texto)])));
        // Conta o primeiro áudio: o texto entre dois áudios fica embaixo deles.
        assert!(!texto_antes_dos_audios(&com(&[(1, Audio), (2, Texto), (3, Audio)])));
        // Os outros conteúdos do texto (o marcador da localização, da figurinha) contam como texto.
        assert!(texto_antes_dos_audios(&com(&[(1, Localizacao), (2, Audio)])));
        assert!(texto_antes_dos_audios(&com(&[(1, Figurinha), (2, Audio)])));
        // A imagem e o arquivo têm o lugar deles: não puxam o texto para cima.
        assert!(!texto_antes_dos_audios(&com(&[
            (1, Imagem),
            (2, Arquivo),
            (3, Audio),
            (4, Texto)
        ])));
        // Sem áudio, só de áudio ou oculta: nada muda.
        assert!(!texto_antes_dos_audios(&com(&[(1, Texto), (2, Imagem)])));
        assert!(!texto_antes_dos_audios(&com(&[(1, Audio), (2, GravacaoAudio)])));
        let mut oculta = com(&[(1, Texto), (2, Audio)]);
        oculta.excluida_em = Some(time::OffsetDateTime::UNIX_EPOCH);
        assert!(!texto_antes_dos_audios(&oculta));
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

    // Os dois de baixo são o `AudiosEmSequenciaTest.kt` (o `tocarProximo` do web).

    #[test]
    fn o_seguinte_da_mesma_mensagem_vem_antes_da_mensagem_de_baixo() {
        let dois = mensagem(
            1,
            vec![
                conteudo(1, TipoConteudo::Audio),
                conteudo(2, TipoConteudo::Texto),
                conteudo(3, TipoConteudo::GravacaoAudio),
            ],
        );
        let abaixo = mensagem(
            2,
            vec![
                conteudo(1, TipoConteudo::Texto),
                conteudo(2, TipoConteudo::Audio),
                conteudo(3, TipoConteudo::Audio),
            ],
        );
        let lista = [dois.clone(), abaixo.clone()];
        assert_eq!(proximo_audio(&lista, 1, 1), Some((&dois, &dois.conteudos[2])));
        // Acabou a mensagem: o primeiro áudio da de baixo (depois do texto), mesmo sendo minha (a 2
        // é da pessoa 7), e então o seguinte dela.
        assert_eq!(proximo_audio(&lista, 1, 3), Some((&abaixo, &abaixo.conteudos[1])));
        assert_eq!(proximo_audio(&lista, 2, 2), Some((&abaixo, &abaixo.conteudos[2])));
        // Era o último áudio da conversa.
        assert_eq!(proximo_audio(&lista, 2, 3), None);
    }

    #[test]
    fn para_quando_a_mensagem_de_baixo_nao_tem_audio_ou_esta_oculta() {
        let audio = mensagem(1, vec![conteudo(1, TipoConteudo::Audio)]);
        let texto = mensagem(2, vec![conteudo(1, TipoConteudo::Texto)]);
        let depois = mensagem(3, vec![conteudo(1, TipoConteudo::Audio)]);
        assert_eq!(proximo_audio(&[audio.clone(), texto, depois.clone()], 1, 1), None);
        let mut oculta = mensagem(2, vec![conteudo(1, TipoConteudo::Audio)]);
        oculta.excluida_em = Some(time::OffsetDateTime::UNIX_EPOCH);
        assert_eq!(proximo_audio(&[audio.clone(), oculta], 1, 1), None);
        // A mensagem que não está na lista (rolou para fora ou foi apagada).
        assert_eq!(proximo_audio(&[audio, depois], 99, 1), None);
    }

    // Os de baixo são o `DadosAudioTest.kt` (as regras do `utils/dadosAudio.ts` do web).

    #[test]
    fn picos_o_maior_de_cada_trecho_relativo_ao_mais_alto() {
        let amostras = [0.1, 0.2, 0.5, 0.4, 0.05, 0.25];
        assert_eq!(picos(&amostras, 3), [40, 100, 50]);
        // O sinal não conta (o `Math.abs` do web).
        assert_eq!(picos(&[-0.1, 0.2, -0.5, 0.4, 0.05, -0.25], 3), [40, 100, 50]);
        // Silêncio: tudo zero, sem dividir por zero.
        assert_eq!(picos(&[0.0; 10], 4), [0, 0, 0, 0]);
        // Menos amostras que barras: as que sobram ficam em zero (como o web).
        assert_eq!(picos(&[0.5, 1.0], 4), [50, 100, 0, 0]);
        assert_eq!(picos(&[], 3), [0, 0, 0]);
        let rampa: Vec<f32> = (0..1000u16).map(|i| f32::from(i) / 1000.0).collect();
        let barras = picos(&rampa, BARRAS_ONDA);
        assert_eq!(barras.len(), BARRAS_ONDA);
        assert_eq!(barras.last(), Some(&100));
        assert!(
            barras.windows(2).all(|par| par[0] <= par[1]),
            "a rampa sobe: {barras:?}"
        );
    }

    #[test]
    fn duracao_com_2_casas_e_as_alturas_da_onda() {
        assert_eq!(arredondar_duracao(44.954), 44.95);
        assert_eq!(arredondar_duracao(2.9399), 2.94);
        assert_eq!(arredondar_duracao(0.004), 0.0);
        // A intensidade de 0 a 100 vira a altura de 0 a 1, com o mínimo de 12% do web.
        assert_eq!(
            alturas_da_onda(Some(&[0, 12, 50, 100, 140])),
            [0.12, 0.12, 0.5, 1.0, 1.0]
        );
        assert!(alturas_da_onda(Some(&[])).is_empty());
        assert!(alturas_da_onda(None).is_empty());
    }
}
