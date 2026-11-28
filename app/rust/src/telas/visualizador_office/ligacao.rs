//! O visualizador do Office no form (`forms/visualizador_office/visualizador_office.json`): o
//! `frmVisualizadorOffice` embutido na janela principal, por cima de tudo (o `fixed inset-0` do
//! web), um de cada vez, como o de PDF (4.18). As regras estão no [`super`]; os handlers, no
//! `src/forms/visualizador_office/visualizador_office.rs`.
//!
//! - **A entrada** é o [`abrir`], com o arquivo do cache (`<cache>\<identificador>`, o que o
//!   `DownloadsRepositorio::baixar` devolve), o nome do anexo e o nome da cópia. Longe da thread
//!   da tela, o cache faz a cópia para abrir
//!   ([`copia_para_abrir`](crate::telas::arquivos::copia_para_abrir), em `cache\abertos`, com a
//!   extensão do tipo e a marca da internet do "Baixar"), que o `DocViewer` lê (ele escolhe o
//!   formato pela extensão) e o "Abrir" entrega ao programa do sistema.
//! - **Enquanto isso**, "Preparando o documento..." numa pílula (o `etapa` do web); o documento
//!   que não abre (o arquivo estragado, o que saiu do cache) mostra o texto do web, "Não foi
//!   possível abrir o arquivo. Tente baixar.", no lugar do erro do `DocViewer` (que traz o
//!   caminho: IR-53). O "Abrir" fica quando a cópia existe: o programa do sistema pode ler o que o
//!   `DocViewer` não lê.
//! - **A planilha** tem as abas do `DocViewer`, embaixo; **o texto** rola. O zoom é a roda com o
//!   Ctrl do próprio `DocViewer` (o web, com o `@silurus/ooxml`, tem os botões do zoom e pagina o
//!   Word; o `DocViewer` não pagina o texto: IR-59).
//! - **A apresentação** (ANX-16) não passa pelo `DocViewer`: a thread do disco já a lê
//!   ([`pptx::ler`]) e a tela monta os slides no `sbxSlidesOffice`, um embaixo do outro, na largura
//!   da área (o [`mostrar_os_slides`]); sem os botões de slide e de zoom do web.
//! - **As teclas:** as setas, o PageUp/PageDown, o espaço, o Home e o End rolam (as do próprio
//!   `DocViewer`, com o foco nele; nos slides, o [`rolar_os_slides`]); o Esc fecha; as letras ficam
//!   aqui (o campo do chat, por baixo, não as recebe).

use std::io;
use std::path::{Path, PathBuf};

use aylis::prelude::*;
use conversa_dados::Nucleo;

use super::pptx::{self, Apresentacao};
use super::{e_apresentacao, marcacao, texto_de_nao_abriu_o_documento, texto_de_preparando, uniforme};
use crate::generated::{FrmPrincipal, FrmVisualizadorOffice, FrmVisualizadorOfficeComponents};
use crate::telas::arquivos::ligacao::abrir_a_copia;
use crate::telas::chat::ligacao::{folga_horizontal, largura_do_rotulo};
use crate::telas::chat::midia::TipoDoArquivo;
pub use crate::telas::visualizador_pdf::ligacao::AoBaixar;

/// O visualizador aberto e o controle que tinha o foco antes dele (volta a ter ao fechar).
#[derive(Default)]
struct Aberto(Option<(ComponentId, Option<ComponentId>)>);

/// O visualizador aberto agora, se houver.
pub fn aberto(ui: &Ui) -> Option<FrmVisualizadorOfficeComponents> {
    let (form, _) = ui.extension_ref::<Aberto>().and_then(|a| a.0)?;
    FrmVisualizadorOffice::components_of(ui, form)
}

/// Abre o `arquivo` do cache, o anexo com o `nome`, por cima da janela (o outro aberto dá lugar a
/// ele), lido da cópia para abrir com o `nome_da_copia` (o [`nome_para_abrir`]: termina na
/// extensão do tipo). O "Baixar" aparece com o `ao_baixar`. O foco vai para o "Fechar" e, com o
/// documento aberto, para ele. Devolve o form do visualizador.
///
/// [`nome_para_abrir`]: crate::telas::arquivos::nome_para_abrir
pub fn abrir(
    ui: &mut Ui,
    nucleo: &Nucleo,
    arquivo: PathBuf,
    nome: &str,
    nome_da_copia: String,
    ao_baixar: Option<AoBaixar>,
) -> Result<ComponentId, aylis::Error> {
    fechar(ui);
    let Some(principal) = FrmPrincipal::components(ui) else {
        return Err(texto_de_nao_abriu_o_documento().into());
    };
    let antes = ui.focused(principal.form.id);
    let c = FrmVisualizadorOffice::create_in(ui, principal.form.id)?;
    c.form.set_align(ui, aylis::prelude::Align::Contents);
    c.lblNomeOffice.set_text(ui, nome);
    c.lblNomeOffice.set_hint(ui, nome);
    c.btnBaixarOffice.set_visible(ui, ao_baixar.is_some());
    mostrar_o_estado(ui, c, &texto_de_preparando());
    let form = c.form.id;
    ui.with_form::<FrmVisualizadorOffice>(form, move |frm, _| frm.data.ao_baixar = ao_baixar);
    ui.extension::<Aberto>().0 = Some((form, antes));
    ui.set_focus(c.btnFecharOffice.id);

    // A cópia para abrir, longe da thread da tela; a apresentação já sai lida.
    let cache = nucleo.downloads().cache().cloned();
    let poster = ui.poster();
    let apresentacao = e_apresentacao(&nome_da_copia);
    nucleo.rt().spawn_blocking(move || {
        let pronto = match cache {
            Some(cache) => crate::telas::arquivos::copia_para_abrir(&cache, &arquivo, &nome_da_copia),
            None => Err(io::Error::other("o núcleo está sem o cache de anexos")),
        };
        let slides = match &pronto {
            Ok(caminho) if apresentacao => Some(ler_a_apresentacao(caminho)),
            _ => None,
        };
        poster.post_to(form, move |ui| ler_o_documento(ui, form, pronto, slides));
    });
    Ok(form)
}

/// O `.pptx` em `caminho`, lido (na thread do disco). O erro não traz nada do documento.
fn ler_a_apresentacao(caminho: &Path) -> Result<Apresentacao, String> {
    let bytes = std::fs::read(caminho).map_err(|e| format!("a cópia não lê: {:?}", e.kind()))?;
    pptx::ler(&bytes).map_err(|e| e.to_string())
}

/// Fecha o visualizador aberto (o "Fechar", o Esc, o fim da sessão), e o foco volta para onde
/// estava. Fora de um handler do próprio form: quem está nele fecha pelo [`fechar_depois`].
pub fn fechar(ui: &mut Ui) {
    let Some((form, antes)) = ui.extension::<Aberto>().0.take() else {
        return;
    };
    if ui.contains(form) {
        ui.free(form);
    }
    if let Some(antes) = antes.filter(|&id| ui.contains(id)) {
        ui.set_focus(antes);
    }
}

/// O "Fechar" e o Esc: o visualizador fecha depois do handler.
pub(crate) fn fechar_depois(ui: &mut Ui) {
    ui.poster().post(fechar);
}

/// A cópia para abrir ficou pronta (ou não): o `DocViewer` a lê (a planilha e o texto numa thread
/// dele; o fim chega pelo `on_load` ou pelo `on_error`); a apresentação, já lida, vira os slides.
fn ler_o_documento(
    ui: &mut Ui,
    form: ComponentId,
    pronto: io::Result<PathBuf>,
    slides: Option<Result<Apresentacao, String>>,
) {
    let Some(c) = FrmVisualizadorOffice::components_of(ui, form) else {
        return;
    };
    let caminho = match pronto {
        Ok(caminho) => caminho,
        Err(erro) => {
            // Sem o caminho, que traz o nome do anexo.
            tracing::warn!(tipo = ?erro.kind(), "o documento não ficou pronto para abrir");
            nao_abriu(ui, c);
            return;
        }
    };
    if let Some(slides) = slides {
        ui.with_form::<FrmVisualizadorOffice>(form, move |frm, _| frm.data.aberto = Some(caminho));
        c.btnAbrirOffice.set_visible(ui, true);
        match slides.map(|a| mostrar_os_slides(ui, c, &a)) {
            Ok(Ok(())) => {}
            Ok(Err(erro)) => {
                tracing::warn!(%erro, "os slides não montaram");
                nao_abriu(ui, c);
            }
            Err(erro) => {
                tracing::warn!(%erro, "a apresentação não abriu");
                nao_abriu(ui, c);
            }
        }
        return;
    }
    c.docOffice.set_file(ui, caminho.to_string_lossy());
    ui.with_form::<FrmVisualizadorOffice>(form, move |frm, _| frm.data.aberto = Some(caminho));
    c.btnAbrirOffice.set_visible(ui, true);
    // O `load` lê os bytes na thread da tela (IR-52) e o resto numa thread do `DocViewer`: a pílula
    // já está à mostra.
    aylis::docview::DocViewer::load(ui, c.docOffice.id);
}

/// O `on_load` do `DocViewer`: o documento à mostra e o foco nele (as setas rolam).
pub(crate) fn abriu(ui: &mut Ui, c: FrmVisualizadorOfficeComponents) {
    c.lytEstadoOffice.set_visible(ui, false);
    c.docOffice.set_visible(ui, true);
    ui.set_focus(c.docOffice.id);
}

/// O `on_error` do `DocViewer`, ou a cópia que não saiu: o texto do web, sem o documento. O
/// "Abrir" fica, se a cópia existe, e o foco vai para o "Fechar".
pub(crate) fn nao_abriu(ui: &mut Ui, c: FrmVisualizadorOfficeComponents) {
    c.docOffice.set_visible(ui, false);
    c.sbxSlidesOffice.set_visible(ui, false);
    mostrar_o_estado(ui, c, &texto_de_nao_abriu_o_documento());
    ui.set_focus(c.btnFecharOffice.id);
}

/// A pílula do estado ("Preparando o documento...", o erro), no meio, na largura do texto.
fn mostrar_o_estado(ui: &mut Ui, c: FrmVisualizadorOfficeComponents, texto: &str) {
    c.lblEstadoOffice.set_text(ui, texto);
    let largura = largura_do_rotulo(ui, c.lblEstadoOffice) + folga_horizontal(ui, c.pnlEstadoOffice.id) + 2.0;
    c.pnlEstadoOffice.set_width(ui, f64::from(largura.ceil()));
    c.lytEstadoOffice.set_visible(ui, true);
}

/// O "Abrir": a cópia para abrir no programa do sistema (o `AppLink::open_app`, como o "Abrir" do
/// HTML da 4.21); a recusa é o aviso com o texto do web.
pub(crate) fn abrir_no_sistema(ui: &mut Ui, aberto: &Path) {
    abrir_a_copia(ui, aberto, TipoDoArquivo::Office);
}

/// O espaço em volta de cada slide, em pixels da tela.
const MARGEM_DO_SLIDE: f32 = 24.0;
/// O espaço entre um slide e o próximo.
const ENTRE_OS_SLIDES: f32 = 16.0;
/// O slide não passa desta largura (a janela grande não deixa a letra enorme).
const LARGURA_MAXIMA_DO_SLIDE: f32 = 1280.0;
/// Quanto as setas rolam.
const PASSO_DA_SETA: f32 = 48.0;

/// Os slides, um embaixo do outro, no `sbxSlidesOffice` (o `PptxScrollViewer` do web).
///
/// O conteúdo do documento não cabe no JSON do form (cada slide traz as formas dele), e por isso
/// cada slide e cada forma são criados aqui (`ui.create`, registro 2026-11-28-21): o slide é um
/// `Rectangle` com a proporção do documento, desenhado em pontos (o `scale` dele é a largura na
/// tela pela do slide, refeito a cada `on_resize`), e as formas são as classes do Aylis dentro dele
/// (`Rectangle`, `Ellipse`, `Image` e `Label` com as marcas). As cores são as do documento.
fn mostrar_os_slides(ui: &mut Ui, c: FrmVisualizadorOfficeComponents, a: &Apresentacao) -> Result<(), aylis::Error> {
    let lugar = c.sbxSlidesOffice.id;
    for filho in ui.children(lugar).to_vec() {
        ui.free(filho);
    }
    let quantos = a.slides.len();
    let (largura, altura) = (a.largura, a.altura);
    for (i, slide) in a.slides.iter().enumerate() {
        let id = ui.create("Rectangle", Some(lugar))?;
        let em_cima = if i == 0 { MARGEM_DO_SLIDE } else { ENTRE_OS_SLIDES };
        let embaixo = if i + 1 == quantos { MARGEM_DO_SLIDE } else { 0.0 };
        ui.set_prop(id, "align", Align::Top)?;
        ui.set_prop(
            id,
            "margins",
            Bounds::new(MARGEM_DO_SLIDE, em_cima, MARGEM_DO_SLIDE, embaixo),
        )?;
        ui.set_prop(id, "aspect_ratio", largura / altura)?;
        ui.set_prop(id, "max_width", LARGURA_MAXIMA_DO_SLIDE)?;
        ui.set_prop(id, "clip_children", true)?;
        ui.set_prop(id, "hit_test", false)?;
        retangulo(ui, id, Some(slide.cor_do_fundo()), None, 0.0);
        ui.on(id, "on_resize", move |ui, slide, _| {
            ajustar_a_escala(ui, slide, largura)
        });
        for forma in &slide.formas {
            desenhar(ui, id, forma)?;
        }
    }
    c.lytEstadoOffice.set_visible(ui, false);
    c.sbxSlidesOffice.set_visible(ui, true);
    c.sbxSlidesOffice.set_scroll_position(ui, 0.0);
    ui.set_focus(lugar);
    Ok(())
}

/// O `scale` do slide: a largura dele na tela pela largura do documento (em pontos).
fn ajustar_a_escala(ui: &mut Ui, slide: ComponentId, largura_do_documento: f32) {
    let Some(na_tela) = ui.control(slide).map(|b| b.bounds().width) else {
        return;
    };
    if na_tela > 0.0 && largura_do_documento > 0.0 {
        let _ = ui.set_prop(slide, "scale", na_tela / largura_do_documento);
    }
}

/// A cor do documento na tela: é conteúdo do arquivo, como os pixels de uma imagem, e não entra na
/// paleta (registro `2026-11-28-21`).
fn cor(c: pptx::Cor) -> Color {
    Color::rgba(c.r, c.g, c.b, c.a) // cor do documento
}

/// O `Rectangle` com o fundo e a borda do documento (sem eles, nada: não vale o do tema).
fn retangulo(ui: &mut Ui, id: ComponentId, fundo: Option<pptx::Cor>, borda: Option<(pptx::Cor, f32)>, raio: f32) {
    if let Some(r) = ui.get_mut::<aylis::controls::Rectangle>(id) {
        r.fill = Some(fundo.map_or(Color::TRANSPARENT, cor));
        r.stroke = Some(borda.map_or(Color::TRANSPARENT, |(c, _)| cor(c)));
        r.stroke_width = Some(borda.map_or(0.0, |(_, w)| w));
        r.radius = Some(Bounds::all(raio));
    }
}

/// O lugar e o giro da forma, em pontos do slide.
fn posicionar(ui: &mut Ui, id: ComponentId, caixa: pptx::Caixa, giro: f32) -> Result<(), aylis::Error> {
    ui.set_prop(id, "align", Align::None)?;
    ui.set_prop(id, "left", caixa.x)?;
    ui.set_prop(id, "top", caixa.y)?;
    ui.set_prop(id, "width", caixa.largura.max(0.0))?;
    ui.set_prop(id, "height", caixa.altura.max(0.0))?;
    if giro != 0.0 {
        ui.set_prop(id, "rotation", giro)?;
    }
    ui.set_prop(id, "hit_test", false)?;
    Ok(())
}

/// Uma forma do slide: a figura (ou a imagem) e, por cima, o texto.
fn desenhar(ui: &mut Ui, slide: ComponentId, forma: &pptx::Forma) -> Result<(), aylis::Error> {
    let (figura, fundo, borda, texto) = match &forma.conteudo {
        pptx::Conteudo::Imagem(bytes) => {
            let id = ui.create("Image", Some(slide))?;
            posicionar(ui, id, forma.caixa, forma.giro)?;
            ui.set_prop(id, "fit", "stretch")?;
            aylis::controls::ImageView::set_image_bytes(ui, id, bytes.as_ref().clone());
            return Ok(());
        }
        pptx::Conteudo::Forma {
            figura,
            preenchimento,
            borda,
            texto,
        } => (*figura, *preenchimento, *borda, texto.as_ref()),
    };
    if fundo.is_some() || borda.is_some() {
        match figura {
            Some(pptx::Figura::Elipse) => {
                let id = ui.create("Ellipse", Some(slide))?;
                posicionar(ui, id, forma.caixa, forma.giro)?;
                if let Some(e) = ui.get_mut::<aylis::controls::shapes::Ellipse>(id) {
                    e.fill = fundo.map(cor);
                    e.stroke = borda.map(|(c, _)| cor(c));
                    e.stroke_width = borda.map_or(0.0, |(_, w)| w);
                }
            }
            Some(pptx::Figura::Arredondado(raio)) => {
                let id = ui.create("Rectangle", Some(slide))?;
                posicionar(ui, id, forma.caixa, forma.giro)?;
                retangulo(ui, id, fundo, borda, raio);
            }
            Some(pptx::Figura::Retangulo) | None => {
                let id = ui.create("Rectangle", Some(slide))?;
                posicionar(ui, id, forma.caixa, forma.giro)?;
                retangulo(ui, id, fundo, borda, 0.0);
            }
        }
    }
    let Some(texto) = texto else {
        return Ok(());
    };
    let [esquerda, cima, direita, baixo] = texto.margens;
    let dentro = pptx::Caixa {
        x: forma.caixa.x + esquerda,
        y: forma.caixa.y + cima,
        largura: (forma.caixa.largura - esquerda - direita).max(1.0),
        altura: (forma.caixa.altura - cima - baixo).max(1.0),
    };
    let id = ui.create("Label", Some(slide))?;
    posicionar(ui, id, dentro, forma.giro)?;
    let primeiro = texto.paragrafos.iter().find(|p| !p.texto().trim().is_empty());
    if let Some(p) = primeiro {
        ui.set_prop(id, "font_size", p.tamanho)?;
    }
    // Um jeito só: sem as marcas, para o alinhamento valer; senão, com elas (à esquerda).
    let simples = uniforme(texto);
    if let Some(u) = &simples {
        ui.set_prop(id, "font_size", u.tamanho)?;
    }
    if let Some(l) = ui.get_mut::<aylis::controls::Label>(id) {
        match simples {
            Some(u) => {
                l.text = u.texto;
                l.markup = false;
                l.bold = u.negrito;
            }
            None => {
                l.text = marcacao(texto);
                l.markup = true;
            }
        }
        l.wrap = texto.quebra;
        l.trimming = Trimming::None;
        l.color = primeiro.map(|p| cor(p.cor));
        l.h_align = match primeiro.map(|p| p.alinhamento) {
            Some(pptx::Alinhamento::Centro) => TextAlign::Center,
            Some(pptx::Alinhamento::Direita) => TextAlign::Trailing,
            Some(pptx::Alinhamento::Justificado) => TextAlign::Justify,
            _ => TextAlign::Leading,
        };
        l.v_align = match texto.ancora {
            pptx::Ancora::Topo => TextAlign::Leading,
            pptx::Ancora::Meio => TextAlign::Center,
            pptx::Ancora::Base => TextAlign::Trailing,
        };
    }
    Ok(())
}

/// As teclas que rolam os slides (as do `DocViewer`): as setas, o PageUp/PageDown, o espaço (com
/// o Shift, para cima), o Home e o End. `false`: não é uma delas, ou os slides não estão à mostra.
pub(crate) fn rolar_os_slides(ui: &mut Ui, c: FrmVisualizadorOfficeComponents, tecla: Key, shift: bool) -> bool {
    if !c.sbxSlidesOffice.visible(ui) {
        return false;
    }
    let altura = ui.control(c.sbxSlidesOffice.id).map_or(0.0, |b| b.bounds().height);
    let pagina = (altura - PASSO_DA_SETA).max(PASSO_DA_SETA);
    #[allow(clippy::cast_possible_truncation, reason = "a rolagem cabe num f32")]
    let agora = c.sbxSlidesOffice.scroll_position(ui) as f32;
    let destino = match tecla {
        Key::Up => agora - PASSO_DA_SETA,
        Key::Down => agora + PASSO_DA_SETA,
        Key::PageUp => agora - pagina,
        Key::Space if shift => agora - pagina,
        Key::PageDown | Key::Space => agora + pagina,
        Key::Home => 0.0,
        Key::End => f32::MAX,
        _ => return false,
    };
    let maximo = ui
        .get::<aylis::controls::ScrollBox>(c.sbxSlidesOffice.id)
        .map_or(0.0, aylis::controls::ScrollBox::max_scroll);
    c.sbxSlidesOffice
        .set_scroll_position(ui, f64::from(destino.clamp(0.0, maximo)));
    true
}
