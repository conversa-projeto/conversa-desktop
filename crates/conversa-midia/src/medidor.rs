//! O medidor dos áudios que saem (TODO 4.19, FC-421, ANX-10; K `MedidorAudio.kt`; W o
//! `medirAudio` do `utils/dadosAudio.ts`): decodifica o arquivo pela [`abrir_fonte`] (o Opus pela
//! [`FonteOpus`](crate::FonteOpus), o resto pelo Symphonia do Aylis) e guarda o pico de cada janela
//! de 10 ms, com todos os canais juntos. Saem a duração com 2 casas e as 48 barras da onda, que o
//! `PUT /anexo` leva: quem recebe vê os dois sem baixar o arquivo.
//!
//! O que não dá para medir (o formato que não abre, o arquivo vazio, mais de 24 h) vai sem os
//! dados, como antes. O áudio é conteúdo de mensagem: o registro leva só o tipo do erro.

use std::path::Path;

use aylis_media::AudioSource;
use conversa_dados::{DadosDoAudio, MedidorDeAudio};
use conversa_modelo::audio::{BARRAS_ONDA, DURACAO_MAXIMA_AUDIO, arredondar_duracao, picos};

use crate::fonte_opus::abrir_fonte;

/// Leituras seguidas sem amostra nenhuma antes de desistir (a fonte que não chega ao fim).
const LEITURAS_VAZIAS: u32 = 1_000;

/// O medidor do app: lê o arquivo do disco e decodifica na thread que chama (o envio chama fora do
/// runtime, no `spawn_blocking`).
#[derive(Debug, Clone, Copy, Default)]
pub struct MedidorDoSistema;

impl MedidorDeAudio for MedidorDoSistema {
    fn medir(&self, caminho: &Path, extensao: &str) -> Option<DadosDoAudio> {
        let bytes = match std::fs::read(caminho) {
            Ok(bytes) => bytes,
            Err(erro) => {
                tracing::info!(erro = ?erro.kind(), "o áudio não abriu para medir");
                return None;
            }
        };
        let mut fonte = match abrir_fonte(bytes, extensao) {
            Ok(fonte) => fonte,
            Err(_) => {
                tracing::info!(
                    extensao,
                    "o áudio não decodificou para medir: vai sem a duração e a onda"
                );
                return None;
            }
        };
        medir_fonte(fonte.as_mut())
    }
}

/// A duração e a onda do que a `fonte` entrega até o fim (K `decodificar`): o pico de cada janela
/// de 10 ms (todos os canais juntos), as [`BARRAS_ONDA`] barras de 0 a 100 e os segundos pelas
/// amostras contadas. `None` sem amostra, sem taxa ou com mais de 24 h.
pub fn medir_fonte(fonte: &mut dyn AudioSource) -> Option<DadosDoAudio> {
    let (taxa, canais) = (u64::from(fonte.sample_rate()), u64::from(fonte.channels()));
    if taxa == 0 || canais == 0 {
        return None;
    }
    let por_segundo = taxa * canais;
    let por_janela = (por_segundo / 100).max(1);
    // Passou disto, o servidor não aceita (24 h): para de ler.
    let limite = (DURACAO_MAXIMA_AUDIO as u64).saturating_mul(por_segundo);
    let mut janelas: Vec<f32> = Vec::new();
    let (mut na_janela, mut maximo, mut amostras) = (0u64, 0.0f32, 0u64);
    let mut pedaco = Vec::new();
    let mut vazias = 0;
    loop {
        pedaco.clear();
        let segue = fonte.read(&mut pedaco);
        vazias = if pedaco.is_empty() { vazias + 1 } else { 0 };
        for valor in &pedaco {
            let valor = valor.abs();
            if valor > maximo {
                maximo = valor;
            }
            amostras += 1;
            na_janela += 1;
            if na_janela >= por_janela {
                janelas.push(maximo.min(1.0));
                (na_janela, maximo) = (0, 0.0);
            }
        }
        if amostras > limite {
            return None;
        }
        if !segue || vazias >= LEITURAS_VAZIAS {
            break;
        }
    }
    if na_janela > 0 {
        janelas.push(maximo.min(1.0));
    }
    let segundos = arredondar_duracao(amostras as f64 / por_segundo as f64);
    if amostras == 0 || segundos <= 0.0 || segundos > DURACAO_MAXIMA_AUDIO {
        return None;
    }
    Some(DadosDoAudio {
        duracao: Some(segundos),
        intensidade: Some(picos(&janelas, BARRAS_ONDA)),
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    /// O `audio-<ts>.webm` que o Chromium grava (o mesmo da `FonteOpus`): Opus estéreo, 2,940 s.
    const WEBM: &[u8] = include_bytes!("../../../ferramentas/prototipo-audio/amostras/web-chromium.webm");

    /// Uma fonte com as `amostras` (intercaladas), entregues em pedaços de `pedaco`.
    struct FonteDeTeste {
        taxa: u32,
        canais: u16,
        amostras: Vec<f32>,
        lidas: usize,
        pedaco: usize,
    }

    impl FonteDeTeste {
        fn nova(taxa: u32, canais: u16, amostras: Vec<f32>) -> Self {
            Self {
                taxa,
                canais,
                amostras,
                lidas: 0,
                pedaco: 333,
            }
        }
    }

    impl AudioSource for FonteDeTeste {
        fn sample_rate(&self) -> u32 {
            self.taxa
        }

        fn channels(&self) -> u16 {
            self.canais
        }

        fn read(&mut self, out: &mut Vec<f32>) -> bool {
            let fim = (self.lidas + self.pedaco).min(self.amostras.len());
            out.extend_from_slice(&self.amostras[self.lidas..fim]);
            self.lidas = fim;
            self.lidas < self.amostras.len()
        }

        fn seek(&mut self, _seconds: f64) {}
    }

    #[test]
    fn a_rampa_estereo_da_a_duracao_e_a_onda_subindo() {
        // 1 kHz, estéreo, 2 s: 200 janelas de 10 ms (20 amostras cada), com o sinal trocando.
        let amostras: Vec<f32> = (0..4_000u16)
            .map(|i| {
                let valor = f32::from(i) / 4_000.0;
                if i % 2 == 0 { valor } else { -valor }
            })
            .collect();
        let medido = medir_fonte(&mut FonteDeTeste::nova(1_000, 2, amostras)).expect("medido");
        assert_eq!(medido.duracao, Some(2.0));
        let barras = medido.intensidade.expect("a onda");
        assert_eq!(barras.len(), BARRAS_ONDA);
        assert_eq!(barras.last(), Some(&100));
        assert!(barras[0] < 5, "o começo quase em silêncio: {barras:?}");
        assert!(barras.windows(2).all(|par| par[0] <= par[1]), "sobe: {barras:?}");
    }

    #[test]
    fn o_silencio_tem_duracao_e_a_onda_zerada_e_o_vazio_nao_mede() {
        let medido = medir_fonte(&mut FonteDeTeste::nova(8_000, 1, vec![0.0; 12_345])).expect("medido");
        // 1,543 s, com 2 casas.
        assert_eq!(medido.duracao, Some(1.54));
        assert_eq!(medido.intensidade, Some(vec![0; BARRAS_ONDA]));
        assert!(medir_fonte(&mut FonteDeTeste::nova(8_000, 1, Vec::new())).is_none());
        assert!(medir_fonte(&mut FonteDeTeste::nova(0, 1, vec![0.5; 10])).is_none());
        assert!(medir_fonte(&mut FonteDeTeste::nova(8_000, 0, vec![0.5; 10])).is_none());
    }

    #[test]
    fn mais_de_24_horas_nao_vai() {
        // 1 Hz, mono: 86.400 amostras são 24 h, e uma a mais passa do que o servidor aceita.
        let mut fonte = FonteDeTeste::nova(1, 1, vec![0.5; 86_401]);
        fonte.pedaco = 10_000;
        assert!(medir_fonte(&mut fonte).is_none());
        let mut fonte = FonteDeTeste::nova(1, 1, vec![0.5; 86_400]);
        fonte.pedaco = 10_000;
        assert_eq!(medir_fonte(&mut fonte).and_then(|m| m.duracao), Some(86_400.0));
        // O muito longo para de ler logo depois das 24 h (não decodifica o resto).
        let mut fonte = FonteDeTeste::nova(1, 1, vec![0.5; 300_000]);
        fonte.pedaco = 10_000;
        assert!(medir_fonte(&mut fonte).is_none());
        assert_eq!(fonte.lidas, 90_000, "parou no primeiro pedaço depois das 24 h");
    }

    #[test]
    fn o_webm_do_navegador_mede_como_o_web() {
        let pasta = std::env::temp_dir().join(format!("conversa-medidor-{}", std::process::id()));
        std::fs::create_dir_all(&pasta).expect("pasta");
        let caminho = pasta.join("audio.webm");
        std::fs::write(&caminho, WEBM).expect("grava");
        let medido = MedidorDoSistema.medir(&caminho, "webm").expect("medido");
        // A duração das amostras decodificadas, com 2 casas (o `audio.duration` do web).
        assert_eq!(medido.duracao, Some(2.94));
        let barras = medido.intensidade.expect("a onda");
        assert_eq!(barras.len(), BARRAS_ONDA);
        assert_eq!(barras.iter().max(), Some(&100));
        // Os três tons têm som do começo ao fim.
        assert!(barras.iter().all(|b| *b > 10), "{barras:?}");
        // O que não é áudio e o arquivo que não existe vão sem os dados.
        let texto = pasta.join("nota.mp3");
        std::fs::write(&texto, b"isto nao e um audio").expect("grava");
        assert!(MedidorDoSistema.medir(&texto, "mp3").is_none());
        assert!(MedidorDoSistema.medir(&pasta.join("sumiu.webm"), "webm").is_none());
        let _ = std::fs::remove_dir_all(&pasta);
    }
}
