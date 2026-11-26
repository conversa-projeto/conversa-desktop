//! A velocidade dos áudios das mensagens com o tom preservado (TODO 9.8, FC-422, ANX-18; W
//! `useAudioPlayer.ts`, o `playbackRate` do navegador, que preserva o tom): o contorno da IR-09,
//! enquanto o `AudioPlayer` do Aylis não tem velocidade.
//!
//! A [`FonteAcelerada`] fica entre a fonte do arquivo e o `AudioPlayer` e estica o tempo pelo
//! WSOLA (*waveform similarity overlap-add*): janelas de 30 ms (Hann, metade sobreposta) tiradas
//! da fonte a cada `passo × velocidade` e somadas a cada `passo` na saída; cada janela é a que mais
//! se parece, até 10 ms para um lado ou para o outro, com a continuação natural da anterior, para
//! as ondas se emendarem sem o "tom de esquilo" de tocar mais depressa. Em 1x, a fonte passa direto
//! (o som é o mesmo de antes).
//!
//! A posição do `AudioPlayer` conta o que saiu no alto-falante; quem a converte para o tempo do
//! arquivo é o tocador do sistema ([`crate::player`]), que recomeça a conta (uma busca) a cada
//! troca de velocidade.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use aylis_media::AudioSource;

/// A janela da análise, em segundos (o passo é a metade).
const JANELA_S: f64 = 0.030;
/// Até quanto a janela pode andar para cada lado atrás da emenda, em segundos (mais que meio
/// período da voz mais grave).
const BUSCA_S: f64 = 0.010;
/// Os passos de cada leitura (o player lê de novo até ter ~250 ms na fila).
const PASSOS_POR_LEITURA: usize = 4;

/// A velocidade que o tocador e a fonte dividem (a fonte vive na thread do áudio).
#[derive(Debug, Clone)]
pub struct VelocidadeCompartilhada(Arc<AtomicU64>);

impl VelocidadeCompartilhada {
    pub fn nova(velocidade: f64) -> Self {
        Self(Arc::new(AtomicU64::new(normalizar(velocidade).to_bits())))
    }

    pub fn ler(&self) -> f64 {
        f64::from_bits(self.0.load(Ordering::Relaxed))
    }

    pub fn definir(&self, velocidade: f64) {
        self.0.store(normalizar(velocidade).to_bits(), Ordering::Relaxed);
    }
}

/// A velocidade que a fonte aceita: de 0,25x a 4x; a que não é número positivo, 1x.
fn normalizar(velocidade: f64) -> f64 {
    if velocidade.is_finite() && velocidade > 0.0 {
        velocidade.clamp(0.25, 4.0)
    } else {
        1.0
    }
}

/// A fonte que toca a outra na velocidade de [`VelocidadeCompartilhada`], com o tom preservado
/// (ver o módulo).
pub struct FonteAcelerada {
    fonte: Box<dyn AudioSource>,
    velocidade: VelocidadeCompartilhada,
    canais: usize,
    janela: usize,
    passo: usize,
    busca: usize,
    hann: Vec<f32>,
    /// As amostras da fonte ainda úteis, intercaladas; o quadro 0 é o mais antigo guardado.
    entrada: Vec<f32>,
    /// Os quadros de verdade da entrada (depois deles, o silêncio posto no fim da fonte).
    reais: usize,
    /// Onde começa a próxima janela, sem a busca (em quadros da entrada).
    analise: f64,
    /// A continuação natural da janela anterior (o começo dela mais o passo), em quadros da entrada.
    natural: Option<usize>,
    /// A metade de baixo da janela anterior, já com o peso, que se soma à próxima.
    cauda: Vec<f32>,
    /// A fonte acabou (até a próxima busca).
    acabou: bool,
    /// Fora de 1x (a fonte não passa direto).
    esticando: bool,
    lido: Vec<f32>,
}

impl FonteAcelerada {
    pub fn nova(fonte: Box<dyn AudioSource>, velocidade: VelocidadeCompartilhada) -> Self {
        let canais = usize::from(fonte.channels().max(1));
        let taxa = f64::from(fonte.sample_rate().max(1));
        let passo = ((taxa * JANELA_S / 2.0).round() as usize).max(16);
        let janela = passo * 2;
        let busca = ((taxa * BUSCA_S).round() as usize).max(1);
        // A Hann periódica: a metade de baixo de uma janela mais a de cima da seguinte dá 1.
        let hann = (0..janela)
            .map(|i| (0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / janela as f64).cos()) as f32)
            .collect();
        Self {
            fonte,
            velocidade,
            canais,
            janela,
            passo,
            busca,
            hann,
            entrada: Vec::new(),
            reais: 0,
            analise: 0.0,
            natural: None,
            cauda: Vec::new(),
            acabou: false,
            esticando: false,
            lido: Vec::new(),
        }
    }

    fn quadros(&self) -> usize {
        self.entrada.len() / self.canais
    }

    /// Esquece o que estava esticando (a busca, a volta a 1x, a saída de 1x).
    fn recomecar(&mut self) {
        self.entrada.clear();
        self.reais = 0;
        self.analise = 0.0;
        self.natural = None;
        self.cauda.clear();
    }

    /// Lê da fonte até a entrada ter `quadros` (ou a fonte acabar).
    fn encher(&mut self, quadros: usize) {
        while self.reais < quadros && !self.acabou {
            self.lido.clear();
            if self.fonte.read(&mut self.lido) {
                self.entrada.extend_from_slice(&self.lido);
                self.reais = self.quadros();
            } else {
                self.acabou = true;
            }
        }
    }

    fn amostra(&self, quadro: usize, canal: usize) -> f32 {
        self.entrada.get(quadro * self.canais + canal).copied().unwrap_or(0.0)
    }

    /// O quadro em mono (a média dos canais), para comparar as ondas.
    fn mono(&self, quadro: usize) -> f32 {
        (0..self.canais).map(|canal| self.amostra(quadro, canal)).sum::<f32>() / self.canais as f32
    }

    /// O começo da próxima janela: perto de `nominal`, a que mais se parece com a continuação
    /// natural da anterior (a primeira fica no `nominal`).
    fn escolher(&self, nominal: usize) -> usize {
        let Some(natural) = self.natural else {
            return nominal;
        };
        let menor = nominal.saturating_sub(self.busca);
        let maior = (nominal + self.busca).min(self.quadros().saturating_sub(self.janela));
        let mut melhor = (f32::NEG_INFINITY, nominal.min(maior));
        for inicio in menor..=maior {
            // Um quadro sim, um não: a metade da conta, e a emenda continua boa.
            let soma: f32 = (0..self.passo)
                .step_by(2)
                .map(|k| self.mono(natural + k) * self.mono(inicio + k))
                .sum();
            if soma > melhor.0 {
                melhor = (soma, inicio);
            }
        }
        melhor.1
    }

    /// Um passo esticado: põe `passo` quadros em `saida`. `false`: a fonte acabou (a cauda já
    /// saiu).
    fn passo_esticado(&mut self, saida: &mut Vec<f32>, velocidade: f64) -> bool {
        let nominal = self.analise.round().max(0.0) as usize;
        let limite = nominal + self.busca + self.janela;
        self.encher(limite);
        if self.acabou && self.reais < limite {
            if nominal >= self.reais {
                // A metade de baixo da última janela termina descendo até o silêncio.
                saida.extend_from_slice(&self.cauda);
                self.cauda.clear();
                return false;
            }
            self.entrada.resize(limite * self.canais, 0.0);
        }
        let inicio = self.escolher(nominal);
        let primeira = self.natural.is_none();
        let mut cauda = Vec::with_capacity(self.passo * self.canais);
        for i in 0..self.janela {
            let peso = self.hann.get(i).copied().unwrap_or(0.0);
            for canal in 0..self.canais {
                let amostra = self.amostra(inicio + i, canal);
                if i < self.passo {
                    // A primeira janela entra sem o peso de subida (não há nada antes para somar).
                    let antes = self.cauda.get(i * self.canais + canal).copied().unwrap_or(0.0);
                    saida.push(if primeira { amostra } else { antes + amostra * peso });
                } else {
                    cauda.push(amostra * peso);
                }
            }
        }
        self.cauda = cauda;
        let natural = inicio + self.passo;
        self.analise += self.passo as f64 * velocidade;
        // O que vem antes da próxima busca e da emenda não é lido de novo.
        let descartar = (self.analise.round().max(0.0) as usize)
            .saturating_sub(self.busca)
            .min(natural);
        if descartar > 0 {
            self.entrada.drain(..descartar * self.canais);
            self.reais = self.reais.saturating_sub(descartar);
            self.analise = (self.analise - descartar as f64).max(0.0);
        }
        self.natural = Some(natural - descartar);
        true
    }
}

impl AudioSource for FonteAcelerada {
    fn sample_rate(&self) -> u32 {
        self.fonte.sample_rate()
    }

    fn channels(&self) -> u16 {
        self.fonte.channels()
    }

    fn read(&mut self, out: &mut Vec<f32>) -> bool {
        let velocidade = self.velocidade.ler();
        if (velocidade - 1.0).abs() < 1e-9 {
            if self.esticando {
                // De volta a 1x: o que já foi lido sai a partir da emenda (a cauda da última
                // janela mais a subida que faltava dão a própria amostra), e a fonte segue direto.
                self.esticando = false;
                let inicio = self.natural.unwrap_or_else(|| self.analise.round().max(0.0) as usize);
                if inicio < self.reais {
                    out.extend_from_slice(&self.entrada[inicio * self.canais..self.reais * self.canais]);
                }
                self.recomecar();
                if !out.is_empty() {
                    return true;
                }
                if self.acabou {
                    return false;
                }
            }
            return self.fonte.read(out);
        }
        if !self.esticando {
            self.esticando = true;
            self.recomecar();
        }
        let antes = out.len();
        for _ in 0..PASSOS_POR_LEITURA {
            if !self.passo_esticado(out, velocidade) {
                break;
            }
        }
        out.len() > antes
    }

    fn seek(&mut self, seconds: f64) {
        self.fonte.seek(seconds);
        self.acabou = false;
        self.recomecar();
    }

    fn duration(&self) -> Option<f64> {
        self.fonte.duration()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Um seno de `frequencia` Hz por `segundos`, lido aos pedaços de 1000 quadros (como um
    /// decodificador), com a busca.
    struct Seno {
        taxa: u32,
        canais: u16,
        frequencia: f64,
        total: usize,
        posicao: usize,
    }

    impl Seno {
        fn novo(taxa: u32, canais: u16, frequencia: f64, segundos: f64) -> Box<dyn AudioSource> {
            Box::new(Self {
                taxa,
                canais,
                frequencia,
                total: (f64::from(taxa) * segundos) as usize,
                posicao: 0,
            })
        }
    }

    impl AudioSource for Seno {
        fn sample_rate(&self) -> u32 {
            self.taxa
        }

        fn channels(&self) -> u16 {
            self.canais
        }

        fn read(&mut self, out: &mut Vec<f32>) -> bool {
            if self.posicao >= self.total {
                return false;
            }
            let fim = (self.posicao + 1000).min(self.total);
            for quadro in self.posicao..fim {
                let t = quadro as f64 / f64::from(self.taxa);
                let valor = (0.5 * (std::f64::consts::TAU * self.frequencia * t).sin()) as f32;
                out.extend(std::iter::repeat_n(valor, usize::from(self.canais)));
            }
            self.posicao = fim;
            true
        }

        fn seek(&mut self, seconds: f64) {
            self.posicao = ((seconds * f64::from(self.taxa)) as usize).min(self.total);
        }

        fn duration(&self) -> Option<f64> {
            Some(self.total as f64 / f64::from(self.taxa))
        }
    }

    /// Tudo o que a fonte dá até acabar (com um limite, para o teste não rodar para sempre).
    fn ler_tudo(fonte: &mut FonteAcelerada) -> Vec<f32> {
        let mut tudo = Vec::new();
        for _ in 0..100_000 {
            let mut pedaco = Vec::new();
            if !fonte.read(&mut pedaco) {
                return tudo;
            }
            assert!(!pedaco.is_empty(), "a leitura que continua traz amostras");
            tudo.extend(pedaco);
        }
        panic!("a fonte não acabou");
    }

    /// A frequência de um canal de `amostras` (intercaladas em `canais`) pelas passagens por zero,
    /// sem as pontas.
    fn frequencia(amostras: &[f32], canais: usize, taxa: u32) -> f64 {
        let canal: Vec<f32> = amostras.iter().step_by(canais).copied().collect();
        let margem = taxa as usize / 20;
        let meio = &canal[margem..canal.len() - margem];
        let passagens = meio.windows(2).filter(|par| (par[0] < 0.0) != (par[1] < 0.0)).count();
        passagens as f64 / 2.0 / (meio.len() as f64 / f64::from(taxa))
    }

    #[test]
    fn em_1x_a_fonte_passa_direto() {
        let mut direto = Seno::novo(16_000, 2, 440.0, 0.5);
        let mut esperado = Vec::new();
        let mut pedaco = Vec::new();
        while direto.read(&mut pedaco) {
            esperado.append(&mut pedaco);
        }
        let mut fonte = FonteAcelerada::nova(Seno::novo(16_000, 2, 440.0, 0.5), VelocidadeCompartilhada::nova(1.0));
        assert_eq!(ler_tudo(&mut fonte), esperado);
        assert_eq!(fonte.duration(), Some(0.5), "a duração é a do arquivo");
    }

    #[test]
    fn em_2x_o_som_dura_a_metade_com_o_mesmo_tom() {
        let taxa = 16_000;
        let mut fonte = FonteAcelerada::nova(Seno::novo(taxa, 1, 440.0, 2.0), VelocidadeCompartilhada::nova(2.0));
        let saida = ler_tudo(&mut fonte);
        let segundos = saida.len() as f64 / f64::from(taxa);
        assert!((segundos - 1.0).abs() < 0.05, "2 s em 2x duram ~1 s: {segundos}");
        let tom = frequencia(&saida, 1, taxa);
        assert!(
            (tom - 440.0).abs() < 440.0 * 0.03,
            "o tom continua 440 Hz (não 880): {tom}"
        );
    }

    #[test]
    fn em_1_5x_e_3x_dura_o_que_deve_em_estereo() {
        for (velocidade, esperado) in [(1.5, 2.0 / 1.5), (3.0, 2.0 / 3.0)] {
            let taxa = 16_000;
            let mut fonte = FonteAcelerada::nova(
                Seno::novo(taxa, 2, 300.0, 2.0),
                VelocidadeCompartilhada::nova(velocidade),
            );
            let saida = ler_tudo(&mut fonte);
            assert_eq!(saida.len() % 2, 0, "quadros inteiros");
            let segundos = saida.len() as f64 / 2.0 / f64::from(taxa);
            assert!((segundos - esperado).abs() < 0.05, "{velocidade}x: {segundos} s");
            let tom = frequencia(&saida, 2, taxa);
            assert!((tom - 300.0).abs() < 300.0 * 0.03, "{velocidade}x: o tom {tom}");
        }
    }

    #[test]
    fn a_busca_recomeca_e_a_troca_de_velocidade_vale_na_proxima_leitura() {
        let taxa = 16_000;
        let velocidade = VelocidadeCompartilhada::nova(2.0);
        let mut fonte = FonteAcelerada::nova(Seno::novo(taxa, 1, 440.0, 2.0), velocidade.clone());
        let mut pedaco = Vec::new();
        assert!(fonte.read(&mut pedaco));
        // A busca para 1 s: em 2x, falta ~0,5 s.
        fonte.seek(1.0);
        let resto = ler_tudo(&mut fonte);
        let segundos = resto.len() as f64 / f64::from(taxa);
        assert!((segundos - 0.5).abs() < 0.05, "1 s em 2x: {segundos}");
        // De volta ao começo, em 1x no meio: o total fica entre o de 2x e o de 1x.
        fonte.seek(0.0);
        let mut saida = Vec::new();
        while saida.len() < taxa as usize / 2 {
            let mut pedaco = Vec::new();
            assert!(fonte.read(&mut pedaco));
            saida.extend(pedaco);
        }
        velocidade.definir(1.0);
        saida.extend(ler_tudo(&mut fonte));
        let segundos = saida.len() as f64 / f64::from(taxa);
        assert!(
            segundos > 1.0 + 0.2 && segundos < 2.0 - 0.2,
            "metade em 2x, o resto em 1x: {segundos}"
        );
    }

    #[test]
    fn a_velocidade_estranha_vira_1x_e_a_grande_fica_em_4x() {
        assert_eq!(VelocidadeCompartilhada::nova(f64::NAN).ler(), 1.0);
        assert_eq!(VelocidadeCompartilhada::nova(-2.0).ler(), 1.0);
        assert_eq!(VelocidadeCompartilhada::nova(10.0).ler(), 4.0);
        let v = VelocidadeCompartilhada::nova(1.0);
        v.definir(1.5);
        assert_eq!(v.ler(), 1.5);
    }
}
