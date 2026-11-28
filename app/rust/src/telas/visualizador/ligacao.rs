//! A ligação do visualizador de imagens (4.7) ao form `frmVisualizador`: abre por cima da janela
//! principal (o form embutido, como a pasta aberta sobre o chat), mostra o [`Visualizador`] e
//! fecha. As regras estão no [`super`]; os handlers, no `src/forms/visualizador/visualizador.rs`.
//!
//! - **A imagem** chega pelo mesmo caminho da miniatura (o cache da 4.5 ou o arquivo da otimista),
//!   maior ([`LADO_NO_VISUALIZADOR`]); enquanto não chega, fica a miniatura da bolha, se já havia,
//!   ou o "Carregando imagem". A que não abre mostra "Não foi possível carregar a imagem". Só a
//!   imagem à mostra fica na memória.
//! - **As teclas** (doc 03 §7.1): Esc fecha; ← e → andam pela galeria; +, = e − mudam o zoom; o
//!   Ctrl+C copia a imagem ([`copiar_a_imagem`]). As outras letras ficam aqui: não vão para o campo
//!   de mensagem, por baixo.
//! - **O mouse:** a roda muda o zoom no ponto do ponteiro; o duplo clique volta a 100%; com zoom,
//!   arrastar move a imagem; o clique fora da imagem (no fundo) fecha, como no web. O clique
//!   direito abre o menu "Copiar imagem".
//! - **O "Copiar imagem (Ctrl+C)"** (W `utils/copiarImagem.ts`): o botão dos controles, o item do
//!   menu e o Ctrl+C põem a imagem à mostra, inteira, na área de transferência, pelo
//!   [`AreaDeTransferencia::copiar_imagem`](conversa_sistema::AreaDeTransferencia::copiar_imagem)
//!   (a escrita do contorno da IR-04). Sem aviso, como no web.
//! - **O GIF animado** (IR-11; o web anima pelo `<img>`): os quadros vêm junto com a imagem
//!   ([`conversa_dados::quadros_do_gif`], fora da tela) e trocam no `ImageView` por um
//!   `Ui::set_timeout` com a espera de cada quadro, enquanto aquela imagem está à mostra. Cada
//!   quadro é uma `Image` feita uma vez: o canvas a sobe à placa na primeira volta e a reusa
//!   depois (trocar a imagem do controle é só trocar o id). Fechar, trocar de imagem ou a que
//!   não abre param o relógio.
//! - **A pinça** (IR-12): o `on_gesture` do palco (a tela de toque e o touchpad do macOS) e o
//!   Ctrl+roda (a pinça do touchpad do Windows chega assim). Com o visualizador aberto, o
//!   Ctrl+roda é dele: as teclas e a roda do zoom do app (o `Ui::set_zoom_keys`, 8.21) ficam
//!   desligadas e voltam ao fechar; o Ctrl+=, o Ctrl+− e o Ctrl+0 continuam mudando o zoom do
//!   app, pelo próprio form ([`zoom_do_app`]).

use aylis::controls::{ImageView, ScrollAlign, VirtualList};
use aylis::core::{Image, PointF};
use aylis::prelude::*;
use conversa_dados::{
    GifAnimado, ImagemPronta, LADO_NO_VISUALIZADOR, imagem_para_copiar, preparar_a_imagem, quadros_do_gif,
};

use super::{Visualizador, ZOOM_MAXIMO, ZOOM_MINIMO, fator_da_pinca, retangulo_da_imagem};
use crate::generated::{FrmPrincipal, FrmVisualizador, FrmVisualizadorComponents, Icon, Panel, PanelStyle};
use crate::telas;
use crate::telas::chat::colar;
use crate::telas::chat::ligacao::{folga_horizontal, largura_do_rotulo};
use crate::telas::chat::midia::{ImagemDaConversa, OrigemDoAnexo};
use crate::telas::chat::miniaturas::{self, Miniatura};

/// A largura de uma miniatura da galeria (o `h-14 w-14` do web com o vão).
const LARGURA_DA_MINIATURA: f32 = 60.0;
/// A galeria cabe em até 680 de largura (o `max-width: min(680px, 90vw)` do web).
const LARGURA_MAXIMA_DA_GALERIA: f32 = 680.0;
/// A legenda vai até 672 de largura (o `md:max-w-2xl` do web).
const LARGURA_MAXIMA_DA_LEGENDA: f32 = 672.0;
/// A miniatura que não é a da imagem à mostra fica apagada (o `opacity-60` do web).
const OPACIDADE_DAS_OUTRAS: f64 = 0.6;
/// O arrasto mais curto que isso ainda é um clique (o fundo fecha).
const ARRASTO_MINIMO: f32 = 4.0;

/// O visualizador aberto (no `Ui`): o form, e se as teclas e a roda do zoom do app estavam
/// ligadas antes dele (voltam assim ao fechar).
#[derive(Default)]
struct VisualizadorAberto(Option<ComponentId>, Option<bool>);

/// A imagem à mostra, já carregada: a chave da origem, a imagem e o tamanho original.
#[derive(Debug, Clone)]
pub(crate) struct ImagemCheia {
    chave: String,
    imagem: Image,
    tamanho: (u32, u32),
    /// Os quadros do GIF animado, com a espera de cada um em milissegundos (vazio: parada).
    quadros: Vec<(Image, u32)>,
    /// O quadro à mostra.
    quadro: usize,
}

impl ImagemCheia {
    /// O que vai no palco agora: o quadro à mostra, ou a imagem parada.
    fn a_mostra(&self) -> Image {
        self.quadros
            .get(self.quadro)
            .map_or_else(|| self.imagem.clone(), |(quadro, _)| quadro.clone())
    }
}

/// Como está a imagem à mostra.
#[derive(Debug, Clone, Default)]
pub(crate) enum Carga {
    /// Nenhuma pedida ainda.
    #[default]
    Nenhuma,
    /// Pedida, com a chave.
    Carregando(String),
    Pronta(ImagemCheia),
    /// A que não abriu, com a chave (vazia: a imagem sem origem válida).
    Falhou(String),
}

/// O arrasto em andamento: onde o ponteiro desceu, o deslocamento de então e se já andou.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Arrasto {
    inicio: PointF,
    deslocamento: (f32, f32),
    moveu: bool,
}

/// O que o form guarda (no `Data` dele).
#[derive(Default)]
pub(crate) struct EstadoDoForm {
    pub(crate) visualizador: Option<Visualizador>,
    pub(crate) carga: Carga,
    pub(crate) arrasto: Option<Arrasto>,
    /// O `set_timeout` do próximo quadro do GIF animado.
    relogio: Option<u64>,
}

/// O visualizador aberto agora, se houver.
pub fn aberto(ui: &Ui) -> Option<FrmVisualizadorComponents> {
    let form = ui.extension_ref::<VisualizadorAberto>().and_then(|v| v.0)?;
    FrmVisualizador::components_of(ui, form)
}

/// Abre o visualizador na imagem `atual` da `galeria`, por cima da janela principal (o que estava
/// aberto dá lugar a ele). O foco vai para o palco: as teclas chegam ao form.
pub fn abrir(ui: &mut Ui, galeria: Vec<ImagemDaConversa>, atual: usize) -> Result<ComponentId, aylis::Error> {
    if galeria.is_empty() {
        return Err(aylis::tr("A imagem não abriu.").into());
    }
    fechar(ui);
    let Some(principal) = FrmPrincipal::components(ui) else {
        return Err(aylis::tr("A imagem não abriu.").into());
    };
    let c = FrmVisualizador::create_in(ui, principal.form.id)?;
    c.form.set_align(ui, aylis::prelude::Align::Contents);
    let form = c.form.id;
    let teclas_do_zoom = ui.zoom_keys();
    *ui.extension::<VisualizadorAberto>() = VisualizadorAberto(Some(form), Some(teclas_do_zoom));
    // O Ctrl+roda (a pinça do touchpad do Windows) fica com o palco enquanto ele está aberto.
    ui.set_zoom_keys(false);
    // A pinça da tela de toque e do touchpad do macOS: ligada aqui, como o clique das miniaturas
    // (o form não muda, e o `generated/` também não).
    ui.on(c.lytPalco.id, "on_gesture", move |ui, _, args| {
        if let EventArgs::Gesture(gesto) = args {
            let gesto = *gesto;
            depois(ui, form, move |ui, c, estado| pinca(ui, c, estado, gesto));
        }
    });
    ui.with_form::<FrmVisualizador>(form, move |frm, ui| {
        frm.data.estado.visualizador = Some(Visualizador::novo(galeria, atual));
        mostrar(ui, &c, &mut frm.data.estado);
    });
    ui.set_focus(c.lytPalco.id);
    Ok(form)
}

/// Fecha o visualizador aberto. Fora de um handler do próprio form: quem está nele fecha pelo
/// [`fechar_depois`].
pub fn fechar(ui: &mut Ui) {
    let VisualizadorAberto(form, teclas_do_zoom) = std::mem::take(ui.extension::<VisualizadorAberto>());
    if let Some(ligadas) = teclas_do_zoom {
        ui.set_zoom_keys(ligadas);
    }
    if let Some(form) = form
        && ui.contains(form)
    {
        ui.free(form);
    }
}

/// A pinça do gesto (a tela de toque, o touchpad do macOS): o zoom vezes o `delta_scale`, com o
/// ponto entre os dedos parado (o `center` vem no palco).
pub(crate) fn pinca(ui: &mut Ui, c: &FrmVisualizadorComponents, estado: &mut EstadoDoForm, gesto: GestureEvent) {
    if gesto.phase != GesturePhase::Update {
        return;
    }
    let foco = relativo_ao_meio(ui, c, gesto.center);
    mudar(ui, c, estado, |v| v.escalar_o_zoom(gesto.delta_scale, foco));
}

/// O Ctrl+roda (a pinça do touchpad do Windows, ou a roda do mouse com o Ctrl): o zoom pelo
/// [`fator_da_pinca`] dos dentes, no ponto do ponteiro.
pub(crate) fn pinca_pela_roda(
    ui: &mut Ui,
    c: &FrmVisualizadorComponents,
    estado: &mut EstadoDoForm,
    roda: &WheelEvent,
) {
    let passo = if roda.lines {
        ui.scroll_options().wheel_step
    } else {
        aylis::core::WHEEL_LINE
    };
    let dentes = roda.delta.y / passo.max(1.0);
    let foco = relativo_ao_meio(ui, c, roda.position);
    mudar(ui, c, estado, |v| v.escalar_o_zoom(fator_da_pinca(dentes), foco));
}

/// O Ctrl+=, o Ctrl+− e o Ctrl+0 no visualizador: o zoom do app, como a plataforma faz com as
/// teclas do zoom ligadas (de 10 em 10%; o Ctrl+0 volta a 100%). `false`: não era uma delas.
pub(crate) fn zoom_do_app(ui: &mut Ui, letra: char) -> bool {
    let zoom = ui.zoom();
    match letra {
        '+' | '=' => ui.set_zoom(zoom + 0.1),
        '-' => ui.set_zoom(zoom - 0.1),
        '0' => ui.set_zoom(1.0),
        _ => return false,
    }
    true
}

/// O Esc, o "Fechar" e o clique no fundo: fecha depois do handler, e o foco volta ao campo do chat.
pub(crate) fn fechar_depois(ui: &mut Ui) {
    ui.poster().post(|ui| {
        fechar(ui);
        crate::telas::chat::ligacao::focar_o_campo(ui);
    });
}

/// Roda `f` com os componentes e o estado do form `form` (agora ou, se um handler dele está
/// rodando, logo depois dele).
fn no_form(
    ui: &mut Ui,
    form: ComponentId,
    f: impl FnOnce(&mut Ui, &FrmVisualizadorComponents, &mut EstadoDoForm) + 'static,
) {
    let Some(c) = FrmVisualizador::components_of(ui, form) else {
        return;
    };
    ui.with_form::<FrmVisualizador>(form, move |frm, ui| f(ui, &c, &mut frm.data.estado));
}

/// Roda `f` com os componentes e o estado do form `form` depois do handler em andamento: a tecla
/// responde `handled` e deixa o resto para depois, senão a resposta se perde (IR-46).
pub(crate) fn depois(
    ui: &mut Ui,
    form: ComponentId,
    f: impl FnOnce(&mut Ui, &FrmVisualizadorComponents, &mut EstadoDoForm) + Send + 'static,
) {
    ui.poster().post(move |ui| no_form(ui, form, f));
}

/// Muda o visualizador (dentro de um handler do form) e, se mudou, mostra de novo.
pub(crate) fn mudar(
    ui: &mut Ui,
    c: &FrmVisualizadorComponents,
    estado: &mut EstadoDoForm,
    f: impl FnOnce(&mut Visualizador) -> bool,
) {
    let Some(v) = estado.visualizador.as_mut() else {
        return;
    };
    if f(v) {
        mostrar(ui, c, estado);
    }
}

/// Um passo de zoom pelo meio do que está à vista (o + e o −, das teclas e dos botões).
pub(crate) fn zoom_no_meio(ui: &mut Ui, c: &FrmVisualizadorComponents, estado: &mut EstadoDoForm, aproximar: bool) {
    mudar(ui, c, estado, |v| {
        v.ajustar_o_zoom(aproximar, (0.0, 0.0));
        true
    });
}

/// Mostra o `estado` no form: a legenda, o zoom, a galeria e a imagem.
pub(crate) fn mostrar(ui: &mut Ui, c: &FrmVisualizadorComponents, estado: &mut EstadoDoForm) {
    let Some(v) = estado.visualizador.as_ref() else {
        return;
    };
    // A legenda (W: o texto da mensagem, numa caixa escura acima dos controles).
    let legenda = v.imagem().map(|i| i.legenda.clone()).unwrap_or_default();
    c.lytLegenda.set_visible(ui, !legenda.is_empty());
    c.lblLegenda.set_text(ui, legenda.as_str());
    if !legenda.is_empty() {
        let janela = ui
            .absolute_rect(c.form.id)
            .map_or(LARGURA_MAXIMA_DA_LEGENDA, |r| r.width - 32.0);
        let largura = (largura_do_rotulo(ui, c.lblLegenda) + folga_horizontal(ui, c.pnlLegenda.id) + 2.0)
            .ceil()
            .min(LARGURA_MAXIMA_DA_LEGENDA)
            .min(janela.max(80.0));
        c.pnlLegenda.set_width(ui, f64::from(largura));
    }
    // O zoom e os botões dele.
    c.lblZoom.set_text(ui, format!("{}%", v.por_cento()));
    c.btnAfastar.set_enabled(ui, v.zoom() > ZOOM_MINIMO);
    c.btnAproximar.set_enabled(ui, v.zoom() < ZOOM_MAXIMO);
    // A galeria (W: com uma imagem ou mais; a faixa rola pela roda, no lugar das setas que o web
    // mostra com mais de 10).
    let quantas = v.galeria().len();
    let atual = v.atual();
    let imagem = v.imagem().cloned();
    c.lytGaleria.set_visible(ui, quantas > 0);
    let lista = c.lstGaleria.id;
    let largura = (quantas as f32 * LARGURA_DA_MINIATURA).min(LARGURA_MAXIMA_DA_GALERIA);
    c.lstGaleria.set_width(ui, f64::from(largura));
    let quantas = i64::try_from(quantas).unwrap_or(i64::MAX);
    let galeria = c.lstGaleria;
    // As miniaturas são preenchidas pelo `on_bind`, um handler do form: depois deste (o `mostrar`
    // roda com o form ocupado).
    ui.poster().post(move |ui| {
        if !ui.contains(lista) {
            return;
        }
        if galeria.item_count(ui) != quantas {
            galeria.set_item_count(ui, quantas);
        }
        VirtualList::refresh(ui, lista);
        VirtualList::scroll_to_item(ui, lista, atual, ScrollAlign::Center, 0.0);
    });
    // A imagem.
    pedir_a_imagem(ui, c, estado, imagem.as_ref());
    posicionar(ui, c, estado);
}

/// Pede a imagem à mostra, se ainda não é a pedida.
fn pedir_a_imagem(
    ui: &mut Ui,
    c: &FrmVisualizadorComponents,
    estado: &mut EstadoDoForm,
    imagem: Option<&ImagemDaConversa>,
) {
    let Some(imagem) = imagem else {
        return;
    };
    let Some(origem) = imagem.origem.clone() else {
        parar_o_relogio(ui, estado);
        estado.carga = Carga::Falhou(String::new());
        return;
    };
    let chave = origem.chave();
    let ja = match &estado.carga {
        Carga::Carregando(k) | Carga::Falhou(k) => *k == chave,
        Carga::Pronta(cheia) => cheia.chave == chave,
        Carga::Nenhuma => false,
    };
    if ja {
        return;
    }
    // A anterior sai da memória já (só a à mostra fica).
    parar_o_relogio(ui, estado);
    estado.carga = Carga::Carregando(chave.clone());
    let form = c.form.id;
    let preparar = |caminho: &std::path::Path| {
        let pronta = preparar_a_imagem(caminho, LADO_NO_VISUALIZADOR)?;
        let quadros = quadros_do_gif(caminho, LADO_NO_VISUALIZADOR).unwrap_or_else(|erro| {
            tracing::info!(%erro, "o GIF não anima: fica o primeiro quadro");
            None
        });
        Ok((pronta, quadros))
    };
    miniaturas::preparar_fora_da_tela(ui, origem, preparar, move |ui, pronta| {
        chegou(ui, form, chave, pronta);
    });
}

/// Para o relógio do GIF animado (a imagem que sai do palco).
fn parar_o_relogio(ui: &mut Ui, estado: &mut EstadoDoForm) {
    if let Some(relogio) = estado.relogio.take() {
        ui.clear_timeout(relogio);
    }
}

/// Marca o próximo quadro do GIF à mostra, depois da espera do quadro de agora.
fn agendar_o_quadro(ui: &mut Ui, form: ComponentId, estado: &mut EstadoDoForm) {
    parar_o_relogio(ui, estado);
    let Carga::Pronta(cheia) = &estado.carga else {
        return;
    };
    if cheia.quadros.len() < 2 {
        return;
    }
    let Some(&(_, espera)) = cheia.quadros.get(cheia.quadro) else {
        return;
    };
    let chave = cheia.chave.clone();
    let relogio = ui.set_timeout(u64::from(espera), move |ui| {
        no_form(ui, form, move |ui, c, estado| proximo_quadro(ui, c, estado, &chave));
    });
    estado.relogio = Some(relogio);
}

/// O relógio do GIF venceu: o quadro seguinte (do último, o primeiro) vai ao palco, se a imagem
/// `chave` ainda é a à mostra.
fn proximo_quadro(ui: &mut Ui, c: &FrmVisualizadorComponents, estado: &mut EstadoDoForm, chave: &str) {
    estado.relogio = None;
    let Carga::Pronta(cheia) = &mut estado.carga else {
        return;
    };
    if cheia.chave != chave || cheia.quadros.len() < 2 {
        return;
    }
    cheia.quadro = (cheia.quadro + 1) % cheia.quadros.len();
    let quadro = cheia.a_mostra();
    if let Some(view) = ui.get_mut::<ImageView>(c.imgFoto.id) {
        view.set_picture(Some(quadro));
    }
    ui.invalidate();
    agendar_o_quadro(ui, c.form.id, estado);
}

/// Os quadros do GIF animado como imagens do Aylis (feitas uma vez; o canvas guarda cada uma).
fn imagens_dos_quadros(gif: Option<GifAnimado>) -> Vec<(Image, u32)> {
    let Some(gif) = gif else {
        return Vec::new();
    };
    let (largura, altura) = (gif.largura, gif.altura);
    gif.quadros
        .into_iter()
        .map(|q| (Image::rgba(largura, altura, q.rgba), q.espera_ms))
        .collect()
}

/// A imagem `chave` chegou (ou não abriu): se ainda é a à mostra, ela entra no palco.
fn chegou(ui: &mut Ui, form: ComponentId, chave: String, pronta: Option<(ImagemPronta, Option<GifAnimado>)>) {
    no_form(ui, form, move |ui, c, estado| {
        if !matches!(&estado.carga, Carga::Carregando(k) if *k == chave) {
            return;
        }
        estado.carga = match pronta {
            Some((pronta, gif)) => Carga::Pronta(ImagemCheia {
                chave,
                imagem: Image::encoded(pronta.bytes),
                tamanho: (pronta.largura_original, pronta.altura_original),
                quadros: imagens_dos_quadros(gif),
                quadro: 0,
            }),
            None => Carga::Falhou(chave),
        };
        posicionar(ui, c, estado);
        agendar_o_quadro(ui, form, estado);
    });
}

/// A miniatura `chave` chegou (a das bolhas): a galeria aberta mostra de novo as que a usam, e a
/// imagem à mostra, se ainda carrega, usa a miniatura enquanto isso.
pub fn miniatura_chegou(ui: &mut Ui, chave: &str) {
    let Some(c) = aberto(ui) else {
        return;
    };
    let chave = chave.to_owned();
    no_form(ui, c.form.id, move |ui, c, estado| {
        let Some(v) = estado.visualizador.as_ref() else {
            return;
        };
        let usa = |i: &ImagemDaConversa| i.origem.as_ref().is_some_and(|o| o.chave() == chave);
        if !v.galeria().iter().any(usa) {
            return;
        }
        let lista = c.lstGaleria.id;
        ui.poster().post(move |ui| {
            if ui.contains(lista) {
                VirtualList::refresh(ui, lista);
            }
        });
        if v.imagem().is_some_and(usa) {
            posicionar(ui, c, estado);
        }
    });
}

/// Põe a imagem à mostra no lugar e no tamanho do zoom ([`retangulo_da_imagem`]), ou o
/// "carregando" e o "não abriu".
pub(crate) fn posicionar(ui: &mut Ui, c: &FrmVisualizadorComponents, estado: &EstadoDoForm) {
    let Some(v) = &estado.visualizador else {
        return;
    };
    // O que desenhar: a imagem cheia ou, enquanto ela não vem, a miniatura da bolha.
    let (desenho, falhou) = match &estado.carga {
        Carga::Pronta(cheia) => (Some((cheia.a_mostra(), cheia.tamanho)), false),
        Carga::Falhou(_) => (None, true),
        Carga::Carregando(_) | Carga::Nenhuma => {
            let provisoria = v
                .imagem()
                .and_then(|i| i.origem.as_ref())
                .and_then(|o| miniaturas::miniatura_guardada(ui, o));
            match provisoria {
                Some(Miniatura::Pronta { imagem, original }) => (Some((imagem, original)), false),
                _ => (None, false),
            }
        }
    };
    c.btnCopiar.set_enabled(ui, pode_copiar(estado));
    let foto = c.imgFoto;
    foto.set_visible(ui, desenho.is_some());
    c.lytCarregando.set_visible(ui, desenho.is_none());
    c.atvCarregando.set_visible(ui, !falhou);
    c.lblCarregando.set_text(
        ui,
        if falhou {
            aylis::tr("Não foi possível carregar a imagem")
        } else {
            aylis::tr("Carregando imagem")
        },
    );
    let Some((desenho, (largura, altura))) = desenho else {
        if let Some(view) = ui.get_mut::<ImageView>(foto.id) {
            view.set_picture(None);
        }
        ui.invalidate();
        return;
    };
    if let Some(view) = ui.get_mut::<ImageView>(foto.id) {
        view.set_picture(Some(desenho));
    }
    let palco = ui
        .absolute_rect(c.lytPalco.id)
        .map_or((0.0, 0.0), |r| (r.width, r.height));
    let (x, y, l, a) = retangulo_da_imagem(palco, (largura as f32, altura as f32), v.zoom(), v.deslocamento());
    foto.set_left(ui, f64::from(x));
    foto.set_top(ui, f64::from(y));
    foto.set_width(ui, f64::from(l.max(1.0)));
    foto.set_height(ui, f64::from(a.max(1.0)));
    ui.invalidate();
}

/// De onde vem a imagem à mostra (`None`: nenhuma, ou a que não tem origem válida).
fn origem_a_mostra(estado: &EstadoDoForm) -> Option<OrigemDoAnexo> {
    estado.visualizador.as_ref()?.imagem()?.origem.clone()
}

/// A imagem à mostra pode ser copiada: tem origem e não falhou ao abrir. A que ainda carrega
/// também (como no web, que copia pela URL): a cópia espera o mesmo download.
pub(crate) fn pode_copiar(estado: &EstadoDoForm) -> bool {
    origem_a_mostra(estado).is_some_and(|origem| !matches!(&estado.carga, Carga::Falhou(k) if *k == origem.chave()))
}

/// O "Copiar imagem (Ctrl+C)" (W `copiarImagem.ts`, pelo botão, pelo menu do clique direito e pelo
/// Ctrl+C do `useImageViewer.ts`): a imagem à mostra vai inteira, girada pelo EXIF, para a área de
/// transferência, com o PNG, os pixels e o arquivo original ([`imagem_para_copiar`]). O arquivo
/// vem do cache da 4.5 (o download, se ainda não está lá) ou do computador (a minha otimista); a
/// leitura e a escrita na área ficam fora da tela. Sem aviso, como no web ("silently fail"): o
/// registro diz se copiou, sem o conteúdo.
pub(crate) fn copiar_a_imagem(ui: &mut Ui, estado: &EstadoDoForm) {
    if !pode_copiar(estado) {
        return;
    }
    let Some(origem) = origem_a_mostra(estado) else {
        return;
    };
    copiar_a_origem(ui, origem);
}

/// Põe a imagem de `origem` inteira na área de transferência (o miolo do [`copiar_a_imagem`], o
/// mesmo do "Copiar" do menu da mensagem, 7.10): o arquivo do cache da 4.5 (o download, se ainda
/// não está lá) ou do computador, lido e escrito fora da tela. Sem aviso.
pub(crate) fn copiar_a_origem(ui: &mut Ui, origem: OrigemDoAnexo) {
    let (Some(nucleo), Some(area)) = (telas::nucleo(ui), colar::area(ui)) else {
        tracing::info!("a imagem não copiou: sem a área de transferência");
        return;
    };
    let rt = nucleo.rt().clone();
    rt.spawn(async move {
        let caminho = match origem {
            OrigemDoAnexo::Servidor(identificador) => match nucleo.downloads().baixar(&identificador).await {
                Ok(caminho) => caminho,
                Err(erro) => {
                    tracing::info!(%erro, "a imagem não copiou: o anexo não baixou");
                    return;
                }
            },
            OrigemDoAnexo::Local(caminho) => caminho,
        };
        let feito = tokio::task::spawn_blocking(move || {
            let imagem = imagem_para_copiar(&caminho)?;
            area.copiar_imagem(&imagem)
        })
        .await;
        match feito {
            Ok(Ok(())) => tracing::info!("a imagem foi copiada"),
            Ok(Err(erro)) => tracing::info!(%erro, "a imagem não copiou"),
            Err(erro) => tracing::warn!(%erro, "a cópia da imagem parou"),
        }
    });
}

/// O meio do palco, em relação a ele (o foco do zoom pelo + e pelo −).
pub(crate) fn meio_do_palco(ui: &Ui, c: &FrmVisualizadorComponents) -> (f32, f32) {
    ui.absolute_rect(c.lytPalco.id)
        .map_or((0.0, 0.0), |r| (r.width / 2.0, r.height / 2.0))
}

/// O ponto `posicao` do palco em relação ao meio dele (o foco do zoom pela roda).
pub(crate) fn relativo_ao_meio(ui: &Ui, c: &FrmVisualizadorComponents, posicao: PointF) -> (f32, f32) {
    let (mx, my) = meio_do_palco(ui, c);
    (posicao.x - mx, posicao.y - my)
}

/// O clique em `ponto` do palco caiu fora da imagem à mostra (no fundo)?
pub(crate) fn fora_da_imagem(ui: &Ui, c: &FrmVisualizadorComponents, ponto: PointF) -> bool {
    let foto = c.imgFoto;
    if !foto.visible(ui) {
        return true;
    }
    let (x, y) = (foto.left(ui) as f32, foto.top(ui) as f32);
    let (l, a) = (foto.width(ui) as f32, foto.height(ui) as f32);
    ponto.x < x || ponto.y < y || ponto.x > x + l || ponto.y > y + a
}

/// Preenche a miniatura `indice` da galeria (o `on_bind` dela): a imagem (a das bolhas), a moldura
/// da à mostra e o clique que vai até ela.
pub(crate) fn preencher_a_miniatura(
    ui: &mut Ui,
    c: &FrmVisualizadorComponents,
    indice: usize,
    imagem: &ImagemDaConversa,
    atual: bool,
) {
    let lista = c.lstGaleria.id;
    let parte = |ui: &Ui, modelo: ComponentId| VirtualList::part(ui, lista, indice, modelo);
    let (Some(painel), Some(moldura), Some(foto), Some(icone)) = (
        parte(ui, c.pnlMiniatura.id),
        parte(ui, c.pnlMolduraMiniatura.id),
        parte(ui, c.imgMiniatura.id),
        parte(ui, c.icoMiniatura.id),
    ) else {
        return;
    };
    let miniatura = match &imagem.origem {
        Some(origem) => miniaturas::miniatura(ui, origem),
        None => Miniatura::Falhou,
    };
    let pronta = match &miniatura {
        Miniatura::Pronta { imagem, .. } => Some(imagem.clone()),
        _ => None,
    };
    let icone = Icon { id: icone };
    icone.set_visible(ui, pronta.is_none());
    icone.set_icon(
        ui,
        if matches!(miniatura, Miniatura::Falhou) {
            "material:broken_image"
        } else {
            "material:image"
        },
    );
    if let Some(view) = ui.get_mut::<ImageView>(foto) {
        view.set_picture(pronta);
    }
    let moldura = Panel { id: moldura };
    moldura.set_style(
        ui,
        if atual {
            PanelStyle::MiniaturaAtual
        } else {
            PanelStyle::MiniaturaDaGaleria
        },
    );
    // A apagada é a imagem, sobre o fundo escuro da moldura (o chat, por baixo, não aparece nela).
    let opacidade = if atual { 1.0 } else { OPACIDADE_DAS_OUTRAS };
    crate::generated::Image { id: foto }.set_opacity(ui, opacidade);
    icone.set_opacity(ui, opacidade);
    Panel { id: painel }.set_hint(ui, imagem.nome.as_str());
    let form = c.form.id;
    ui.on(painel, "on_click", move |ui, _, _| {
        no_form(ui, form, move |ui, c, estado| {
            mudar(ui, c, estado, |v| v.ir_para(indice));
        });
    });
}

/// O ponteiro desceu no palco: o arrasto começa (com zoom, a imagem vai junto).
pub(crate) fn comecar_o_arrasto(estado: &mut EstadoDoForm, posicao: PointF) {
    let deslocamento = estado
        .visualizador
        .as_ref()
        .map_or((0.0, 0.0), Visualizador::deslocamento);
    estado.arrasto = Some(Arrasto {
        inicio: posicao,
        deslocamento,
        moveu: false,
    });
}

/// O ponteiro andou com o botão apertado: com zoom, a imagem vai junto. Devolve se ela mudou de
/// lugar.
pub(crate) fn arrastar(estado: &mut EstadoDoForm, posicao: PointF) -> bool {
    let Some(arrasto) = estado.arrasto.as_mut() else {
        return false;
    };
    let (dx, dy) = (posicao.x - arrasto.inicio.x, posicao.y - arrasto.inicio.y);
    if dx.abs().max(dy.abs()) >= ARRASTO_MINIMO {
        arrasto.moveu = true;
    }
    let (moveu, (x, y)) = (arrasto.moveu, arrasto.deslocamento);
    let Some(v) = estado.visualizador.as_mut() else {
        return false;
    };
    if !moveu || !v.arrastavel() {
        return false;
    }
    v.deslocar_para((x + dx, y + dy));
    true
}

/// O ponteiro subiu: `true` se foi um clique (sem arrasto).
pub(crate) fn terminar_o_arrasto(estado: &mut EstadoDoForm) -> bool {
    estado.arrasto.take().is_some_and(|a| !a.moveu)
}

#[cfg(test)]
mod testes {
    use std::path::PathBuf;

    use super::*;

    /// O visualizador aberto numa imagem com a `origem`, com a `carga`.
    fn estado(origem: Option<OrigemDoAnexo>, carga: Carga) -> EstadoDoForm {
        let imagem = ImagemDaConversa {
            mensagem_id: 1,
            ordem: 1,
            origem,
            nome: "foto.png".into(),
            legenda: String::new(),
        };
        EstadoDoForm {
            visualizador: Some(Visualizador::novo(vec![imagem], 0)),
            carga,
            arrasto: None,
            relogio: None,
        }
    }

    #[test]
    fn so_copia_a_imagem_com_origem_que_nao_falhou() {
        let servidor = OrigemDoAnexo::Servidor("ab".repeat(32));
        let chave = servidor.chave();
        assert!(pode_copiar(&estado(Some(servidor.clone()), Carga::Nenhuma)));
        assert!(
            pode_copiar(&estado(Some(servidor.clone()), Carga::Carregando(chave.clone()))),
            "a que ainda carrega: a cópia espera o mesmo download"
        );
        assert!(
            !pode_copiar(&estado(Some(servidor.clone()), Carga::Falhou(chave))),
            "a que não abriu"
        );
        assert!(
            pode_copiar(&estado(Some(servidor), Carga::Falhou("outra".into()))),
            "a falha de outra imagem não conta"
        );
        let local = OrigemDoAnexo::Local(PathBuf::from(r"C:\fotos\nova.png"));
        assert!(pode_copiar(&estado(Some(local), Carga::Nenhuma)), "a minha otimista");
        assert!(
            !pode_copiar(&estado(None, Carga::Falhou(String::new()))),
            "sem origem válida"
        );
        assert!(!pode_copiar(&EstadoDoForm::default()), "nada aberto");
    }
}
