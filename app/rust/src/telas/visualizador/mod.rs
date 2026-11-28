//! O visualizador de imagens (4.7, FC-404, ANX-04; W `composables/useImageViewer.ts` e
//! `components/ImageViewerModal.vue`; K `Anexos.kt`, o `VisualizadorImagens`; doc 03 §7.1): as
//! regras, sem os componentes (a ligação ao form está no [`ligacao`]).
//!
//! O Aylis não tem um visualizador pronto (a IR-12 do doc 09, que pediria um), e o contorno do
//! doc 09 era abrir a imagem no programa do sistema. Aqui ficou um form do app, como o web:
//! por cima da janela, no fundo escuro, com a imagem no meio, a legenda, os controles e a galeria
//! embaixo. O zoom é o tamanho e o lugar da imagem no palco ([`retangulo_da_imagem`]), sem
//! pintura própria.
//!
//! - **A galeria:** as imagens das mensagens carregadas da conversa, sem as ocultas
//!   ([`crate::telas::chat::midia::galeria_da_conversa`]); ← e → andam por ela e param nas pontas
//!   (sem dar a volta), e só com duas ou mais.
//! - **O zoom** (W `ajustarZoomImagem`): o passo é 0,1 abaixo de 100%, 0,2 até 300%, 0,5 até
//!   800% e 1 daí em diante ([`passo_do_zoom`]), de 10% a 3000%, arredondado em duas casas. A
//!   roda aproxima no ponto do ponteiro (o ponto sob ele fica parado); o + e o − e os botões, no
//!   meio do que está à vista. Até 100%, a imagem volta ao meio. O duplo clique volta a 100%.
//! - **A pinça** (IR-12): a da tela de toque e a do touchpad do macOS chegam como gesto (o
//!   `on_gesture`, com o `delta_scale`); a do touchpad do Windows, como Ctrl+roda aos pedaços de
//!   dente ([`fator_da_pinca`]). As duas multiplicam o zoom ([`Visualizador::escalar_o_zoom`]),
//!   sem os passos da roda, com o ponto entre os dedos parado.
//! - **Arrastar** só com o zoom fora de 100% (W `iniciarArrasto`).
//! - **Trocar de imagem** volta o zoom a 100% (W `abrirImagemTelaCheia`, o `resetarZoom`).

pub mod ligacao;

use crate::telas::chat::midia::ImagemDaConversa;

/// O menor e o maior zoom (W: 0,1 e 30).
pub const ZOOM_MINIMO: f32 = 0.1;
pub const ZOOM_MAXIMO: f32 = 30.0;
/// A folga entre a imagem sem zoom e a borda do palco (o `p-4` do web).
pub const MARGEM_DO_PALCO: f32 = 16.0;

/// O passo do zoom a partir de `zoom` (W `calcularPassoZoom`).
pub fn passo_do_zoom(zoom: f32) -> f32 {
    if zoom < 1.0 {
        0.1
    } else if zoom < 3.0 {
        0.2
    } else if zoom < 8.0 {
        0.5
    } else {
        1.0
    }
}

/// O zoom depois de um passo para cima (`aproximar`) ou para baixo, dentro dos limites e em duas
/// casas.
pub fn zoom_seguinte(zoom: f32, aproximar: bool) -> f32 {
    let passo = passo_do_zoom(zoom);
    let novo = if aproximar { zoom + passo } else { zoom - passo };
    (novo.clamp(ZOOM_MINIMO, ZOOM_MAXIMO) * 100.0).round() / 100.0
}

/// Quanto um dente do Ctrl+roda aproxima (a pinça do touchpad no Windows chega assim, aos pedaços
/// de dente): 20%, o passo do zoom a partir de 100%.
pub const FATOR_POR_DENTE: f32 = 1.2;

/// O fator de zoom de `dentes` do Ctrl+roda (positivo: aproxima): [`FATOR_POR_DENTE`] elevado a
/// eles, então meio dente da pinça faz metade (em escala) de um dente da roda.
pub fn fator_da_pinca(dentes: f32) -> f32 {
    if dentes.is_finite() {
        FATOR_POR_DENTE.powf(dentes.clamp(-10.0, 10.0))
    } else {
        1.0
    }
}

/// O estado do visualizador aberto: a galeria, a imagem à mostra, o zoom e o deslocamento (do meio
/// do palco, em pontos da tela).
#[derive(Debug, Clone, PartialEq)]
pub struct Visualizador {
    galeria: Vec<ImagemDaConversa>,
    atual: usize,
    zoom: f32,
    deslocamento: (f32, f32),
}

impl Visualizador {
    /// Aberto na imagem `atual` da `galeria` (a que passa do fim fica na última).
    pub fn novo(galeria: Vec<ImagemDaConversa>, atual: usize) -> Self {
        let atual = atual.min(galeria.len().saturating_sub(1));
        Self {
            galeria,
            atual,
            zoom: 1.0,
            deslocamento: (0.0, 0.0),
        }
    }

    pub fn galeria(&self) -> &[ImagemDaConversa] {
        &self.galeria
    }

    pub fn atual(&self) -> usize {
        self.atual
    }

    /// A imagem à mostra.
    pub fn imagem(&self) -> Option<&ImagemDaConversa> {
        self.galeria.get(self.atual)
    }

    pub fn zoom(&self) -> f32 {
        self.zoom
    }

    pub fn deslocamento(&self) -> (f32, f32) {
        self.deslocamento
    }

    /// O zoom em por cento, como o web mostra (`Math.round(zoom * 100)`).
    pub fn por_cento(&self) -> i32 {
        (self.zoom * 100.0).round() as i32
    }

    /// A imagem anterior (`-1`) ou a seguinte (`1`), sem dar a volta e só com duas ou mais (W
    /// `navegarGaleria`). `false`: ficou onde estava.
    pub fn andar(&mut self, direcao: i32) -> bool {
        if self.galeria.len() < 2 {
            return false;
        }
        let Some(destino) = self.atual.checked_add_signed(direcao as isize) else {
            return false;
        };
        self.ir_para(destino)
    }

    /// A imagem `indice` da galeria (o clique na miniatura), com o zoom de volta a 100%. `false`:
    /// fora da galeria, ou já era ela.
    pub fn ir_para(&mut self, indice: usize) -> bool {
        if indice >= self.galeria.len() || indice == self.atual {
            return false;
        }
        self.atual = indice;
        self.voltar_ao_tamanho();
        true
    }

    /// Um passo de zoom para cima (`aproximar`) ou para baixo, com o `foco` parado: a distância do
    /// ponto ao meio da imagem sem zoom (W `ajustarZoomImagem`). Até 100%, a imagem volta ao meio.
    pub fn ajustar_o_zoom(&mut self, aproximar: bool, foco: (f32, f32)) {
        let novo = zoom_seguinte(self.zoom, aproximar);
        self.zoom_para(novo, foco);
    }

    /// O zoom vezes o `fator` (a pinça: o `delta_scale` do gesto, ou o Ctrl+roda do touchpad
    /// convertido por [`fator_da_pinca`]), com o `foco` parado, dentro dos limites e sem o
    /// arredondamento dos passos (a pinça anda aos pouquinhos). `false`: o zoom não mudou.
    pub fn escalar_o_zoom(&mut self, fator: f32, foco: (f32, f32)) -> bool {
        if !fator.is_finite() || fator <= 0.0 {
            return false;
        }
        let novo = (self.zoom * fator).clamp(ZOOM_MINIMO, ZOOM_MAXIMO);
        if (novo - self.zoom).abs() <= f32::EPSILON {
            return false;
        }
        self.zoom_para(novo, foco);
        true
    }

    /// O zoom `novo` com o `foco` parado; até 100%, a imagem volta ao meio.
    fn zoom_para(&mut self, novo: f32, foco: (f32, f32)) {
        let antigo = self.zoom;
        self.zoom = novo;
        if self.zoom <= 1.0 {
            self.deslocamento = (0.0, 0.0);
        } else {
            let proporcao = self.zoom / antigo;
            let (x, y) = self.deslocamento;
            self.deslocamento = (foco.0 - (foco.0 - x) * proporcao, foco.1 - (foco.1 - y) * proporcao);
        }
    }

    /// O zoom de volta a 100%, no meio (o duplo clique).
    pub fn voltar_ao_tamanho(&mut self) {
        self.zoom = 1.0;
        self.deslocamento = (0.0, 0.0);
    }

    /// Dá para arrastar: o zoom fora de 100%.
    pub fn arrastavel(&self) -> bool {
        (self.zoom - 1.0).abs() > f32::EPSILON
    }

    /// O deslocamento novo (o arrasto), se dá para arrastar.
    pub fn deslocar_para(&mut self, deslocamento: (f32, f32)) {
        if self.arrastavel() {
            self.deslocamento = deslocamento;
        }
    }
}

/// O tamanho da imagem sem zoom no `palco`: a `imagem` inteira, na proporção dela, dentro do palco
/// menos a [`MARGEM_DO_PALCO`] de cada lado, sem passar do tamanho dela (o `max-w`/`max-h` com o
/// `object-contain` do web).
pub fn tamanho_base(palco: (f32, f32), imagem: (f32, f32)) -> (f32, f32) {
    let (largura, altura) = imagem;
    if largura <= 0.0 || altura <= 0.0 {
        return (0.0, 0.0);
    }
    let cabe = (
        (palco.0 - 2.0 * MARGEM_DO_PALCO).max(1.0),
        (palco.1 - 2.0 * MARGEM_DO_PALCO).max(1.0),
    );
    let escala = 1.0_f32.min(cabe.0 / largura).min(cabe.1 / altura);
    (largura * escala, altura * escala)
}

/// O retângulo da imagem no `palco` (x, y, largura, altura): o [`tamanho_base`] vezes o `zoom`, com
/// o meio no meio do palco mais o `deslocamento` (o `scale` e o `translate` do web).
pub fn retangulo_da_imagem(
    palco: (f32, f32),
    imagem: (f32, f32),
    zoom: f32,
    deslocamento: (f32, f32),
) -> (f32, f32, f32, f32) {
    let (base_l, base_a) = tamanho_base(palco, imagem);
    let (largura, altura) = (base_l * zoom, base_a * zoom);
    let meio = (palco.0 / 2.0 + deslocamento.0, palco.1 / 2.0 + deslocamento.1);
    (meio.0 - largura / 2.0, meio.1 - altura / 2.0, largura, altura)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn galeria(quantas: usize) -> Vec<ImagemDaConversa> {
        (0..quantas)
            .map(|i| ImagemDaConversa {
                mensagem_id: i as i64 + 1,
                ordem: 1,
                origem: None,
                nome: format!("foto-{i}.jpg"),
                legenda: String::new(),
            })
            .collect()
    }

    #[test]
    fn o_passo_e_o_zoom_seguem_o_web() {
        assert_eq!(passo_do_zoom(0.5), 0.1);
        assert_eq!(passo_do_zoom(1.0), 0.2);
        assert_eq!(passo_do_zoom(2.8), 0.2);
        assert_eq!(passo_do_zoom(3.0), 0.5);
        assert_eq!(passo_do_zoom(8.0), 1.0);
        assert_eq!(zoom_seguinte(1.0, true), 1.2);
        assert_eq!(zoom_seguinte(1.0, false), 0.8);
        assert_eq!(zoom_seguinte(0.1, false), 0.1, "o mínimo");
        assert_eq!(zoom_seguinte(30.0, true), 30.0, "o máximo");
        assert_eq!(zoom_seguinte(2.9, true), 3.1);
        // Sem o acúmulo de arredondamento: dez passos de 1 a 3 dão 3.
        let mut zoom = 1.0;
        for _ in 0..10 {
            zoom = zoom_seguinte(zoom, true);
        }
        assert_eq!(zoom, 3.0);
    }

    #[test]
    fn as_setas_andam_pela_galeria_e_param_nas_pontas() {
        let mut v = Visualizador::novo(galeria(3), 1);
        assert!(v.andar(-1));
        assert_eq!(v.atual(), 0);
        assert!(!v.andar(-1), "sem dar a volta");
        assert_eq!(v.atual(), 0);
        assert!(v.andar(1) && v.andar(1));
        assert_eq!(v.atual(), 2);
        assert!(!v.andar(1));
        let mut sozinha = Visualizador::novo(galeria(1), 0);
        assert!(!sozinha.andar(1) && !sozinha.andar(-1));
        assert_eq!(
            Visualizador::novo(galeria(2), 9).atual(),
            1,
            "a que passa do fim fica na última"
        );
    }

    #[test]
    fn trocar_de_imagem_volta_o_zoom() {
        let mut v = Visualizador::novo(galeria(2), 0);
        v.ajustar_o_zoom(true, (10.0, 0.0));
        assert!(v.arrastavel());
        assert!(v.ir_para(1));
        assert_eq!((v.zoom(), v.deslocamento()), (1.0, (0.0, 0.0)));
        assert!(!v.ir_para(1), "já é ela");
        assert!(!v.ir_para(5));
    }

    #[test]
    fn o_zoom_no_ponto_deixa_o_ponto_parado() {
        let mut v = Visualizador::novo(galeria(1), 0);
        // O ponto a 100 à direita do meio: com 120%, o meio vai 20 para a esquerda.
        v.ajustar_o_zoom(true, (100.0, 0.0));
        assert_eq!(v.zoom(), 1.2);
        let (x, y) = v.deslocamento();
        assert!((x - -20.0).abs() < 0.01 && y.abs() < 0.01, "{x} {y}");
        assert_eq!(v.por_cento(), 120);
        // O ponto da imagem sob o ponteiro continua sob ele.
        let palco = (800.0, 600.0);
        let antes = retangulo_da_imagem(palco, (400.0, 300.0), 1.2, v.deslocamento());
        v.ajustar_o_zoom(true, (100.0, 0.0));
        let depois = retangulo_da_imagem(palco, (400.0, 300.0), v.zoom(), v.deslocamento());
        let ponteiro = 400.0 + 100.0;
        let relativo = |r: (f32, f32, f32, f32)| (ponteiro - r.0) / r.2;
        assert!((relativo(antes) - relativo(depois)).abs() < 0.001);
        // Até 100%, de volta ao meio.
        v.ajustar_o_zoom(false, (100.0, 0.0));
        v.ajustar_o_zoom(false, (100.0, 0.0));
        assert_eq!(v.zoom(), 1.0);
        assert_eq!(v.deslocamento(), (0.0, 0.0));
        assert!(!v.arrastavel());
    }

    /// Onde o ponto `p` da imagem sem zoom (em relação ao meio dela) aparece no palco, em relação ao
    /// meio dele: o `naTela` do `ZoomImagemTest.kt` (lá a origem é o meio da tela).
    fn na_tela(v: &Visualizador, p: (f32, f32)) -> (f32, f32) {
        let (dx, dy) = v.deslocamento();
        (p.0 * v.zoom() + dx, p.1 * v.zoom() + dy)
    }

    /// O ponto da imagem sem zoom que está sob o `foco` do palco agora.
    fn sob_o_foco(v: &Visualizador, foco: (f32, f32)) -> (f32, f32) {
        let (dx, dy) = v.deslocamento();
        ((foco.0 - dx) / v.zoom(), (foco.1 - dy) / v.zoom())
    }

    fn perto(a: (f32, f32), b: (f32, f32)) -> bool {
        (a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01
    }

    /// K `ZoomImagemTest.kt`, "pinça no centro amplia sem deslocar": a roda no meio do palco.
    #[test]
    fn a_roda_no_meio_amplia_sem_deslocar() {
        let mut v = Visualizador::novo(galeria(1), 0);
        for _ in 0..6 {
            v.ajustar_o_zoom(true, (0.0, 0.0));
        }
        assert_eq!(v.zoom(), 2.2);
        assert_eq!(v.deslocamento(), (0.0, 0.0));
    }

    /// K "pinça fora do centro mantém sob os dedos o ponto que estava lá", e de novo noutro ponto,
    /// já ampliado: aqui com a roda, passo a passo, pelos passos do web (0,2, 0,5 e 1).
    #[test]
    fn a_roda_fora_do_meio_mantem_o_ponto_e_de_novo_noutro_ponto_ja_ampliado() {
        let mut v = Visualizador::novo(galeria(1), 0);
        let foco = (-250.0, -500.0);
        let ponto = sob_o_foco(&v, foco);
        for _ in 0..10 {
            v.ajustar_o_zoom(true, foco);
            assert!(
                perto(na_tela(&v, ponto), foco),
                "{:?} em {}",
                na_tela(&v, ponto),
                v.zoom()
            );
        }
        assert_eq!(v.zoom(), 3.0);
        // Noutro ponto, já ampliado: o ponto da imagem que está sob ele agora fica sob ele,
        // passando dos 300% (passo 0,5) e dos 800% (passo 1).
        let outro = (200.0, 200.0);
        let ponto = sob_o_foco(&v, outro);
        for _ in 0..12 {
            v.ajustar_o_zoom(true, outro);
            assert!(
                perto(na_tela(&v, ponto), outro),
                "{:?} em {}",
                na_tela(&v, ponto),
                v.zoom()
            );
        }
        assert_eq!(v.zoom(), 10.0);
        // Afastar também mantém o ponto, até os 100%.
        v.ajustar_o_zoom(false, outro);
        assert_eq!(v.zoom(), 9.0);
        assert!(perto(na_tela(&v, ponto), outro));
    }

    /// K "voltar a 1x volta ao centro e o zoom para em 5x": aqui, abaixo de 100% fica no meio e o
    /// zoom para em 3000% (o do web), sem mexer o ponto quando não sobe mais.
    #[test]
    fn ate_cem_por_cento_volta_ao_meio_e_o_zoom_para_no_maximo() {
        let mut v = Visualizador::novo(galeria(1), 0);
        let foco = (-300.0, -300.0);
        for _ in 0..5 {
            v.ajustar_o_zoom(true, foco);
        }
        assert!(v.deslocamento() != (0.0, 0.0));
        for _ in 0..5 {
            v.ajustar_o_zoom(false, foco);
        }
        assert_eq!((v.zoom(), v.deslocamento()), (1.0, (0.0, 0.0)));
        v.ajustar_o_zoom(false, foco);
        assert_eq!(
            (v.zoom(), v.deslocamento()),
            (0.8, (0.0, 0.0)),
            "abaixo de 100%, no meio"
        );

        let mut v = Visualizador::novo(galeria(1), 0);
        for _ in 0..200 {
            v.ajustar_o_zoom(true, foco);
        }
        assert_eq!(v.zoom(), ZOOM_MAXIMO);
        assert_eq!(v.por_cento(), 3000);
        let parado = v.deslocamento();
        v.ajustar_o_zoom(true, (500.0, 500.0));
        assert_eq!(v.zoom(), ZOOM_MAXIMO);
        assert!(perto(v.deslocamento(), parado), "no máximo, nada anda");
    }

    /// A pinça (IR-12): o zoom vezes o fator, com o ponto entre os dedos parado, sem os passos.
    #[test]
    fn a_pinca_escala_o_zoom_no_ponto_e_para_nos_limites() {
        let mut v = Visualizador::novo(galeria(1), 0);
        let foco = (120.0, -40.0);
        let ponto = sob_o_foco(&v, foco);
        assert!(v.escalar_o_zoom(1.05, foco));
        assert!(v.escalar_o_zoom(1.05, foco));
        assert!((v.zoom() - 1.1025).abs() < 0.0001, "sem o arredondamento: {}", v.zoom());
        assert_eq!(v.por_cento(), 110);
        assert!(perto(na_tela(&v, ponto), foco), "o ponto fica entre os dedos");
        assert!(!v.escalar_o_zoom(0.0, foco) && !v.escalar_o_zoom(f32::NAN, foco));
        assert!(v.escalar_o_zoom(1000.0, foco));
        assert_eq!(v.zoom(), ZOOM_MAXIMO);
        assert!(!v.escalar_o_zoom(2.0, foco), "no máximo, nada muda");
        assert!(v.escalar_o_zoom(0.0001, foco));
        assert_eq!((v.zoom(), v.deslocamento()), (ZOOM_MINIMO, (0.0, 0.0)));
        // O Ctrl+roda: um dente é 20%, meio dente a raiz disso, e os dois sentidos se desfazem.
        assert!((fator_da_pinca(1.0) - 1.2).abs() < 0.0001);
        assert!((fator_da_pinca(0.5) * fator_da_pinca(0.5) - 1.2).abs() < 0.0001);
        assert!((fator_da_pinca(1.0) * fator_da_pinca(-1.0) - 1.0).abs() < 0.0001);
        assert_eq!(fator_da_pinca(f32::INFINITY), 1.0);
    }

    #[test]
    fn so_arrasta_fora_dos_cem_por_cento() {
        let mut v = Visualizador::novo(galeria(1), 0);
        v.deslocar_para((50.0, 50.0));
        assert_eq!(v.deslocamento(), (0.0, 0.0));
        v.ajustar_o_zoom(false, (0.0, 0.0));
        v.deslocar_para((50.0, 20.0));
        assert_eq!(
            v.deslocamento(),
            (50.0, 20.0),
            "abaixo de 100% também arrasta (como o web)"
        );
        v.voltar_ao_tamanho();
        assert_eq!((v.zoom(), v.deslocamento()), (1.0, (0.0, 0.0)));
    }

    #[test]
    fn a_imagem_cabe_no_palco_sem_crescer() {
        // A grande cabe no palco menos a margem, na proporção.
        assert_eq!(tamanho_base((832.0, 632.0), (1600.0, 1200.0)), (800.0, 600.0));
        // A pequena fica do tamanho dela.
        assert_eq!(tamanho_base((832.0, 632.0), (200.0, 100.0)), (200.0, 100.0));
        // No meio do palco; com zoom, maior e deslocada.
        assert_eq!(
            retangulo_da_imagem((832.0, 632.0), (200.0, 100.0), 1.0, (0.0, 0.0)),
            (316.0, 266.0, 200.0, 100.0)
        );
        assert_eq!(
            retangulo_da_imagem((832.0, 632.0), (200.0, 100.0), 2.0, (10.0, -5.0)),
            (226.0, 211.0, 400.0, 200.0)
        );
        assert_eq!(tamanho_base((800.0, 600.0), (0.0, 0.0)), (0.0, 0.0));
    }
}
