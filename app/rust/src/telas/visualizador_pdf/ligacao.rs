//! O visualizador de PDF no form (`forms/visualizador_pdf/visualizador_pdf.json`): o
//! `frmVisualizadorPdf` embutido na janela principal, por cima de tudo (o `fixed inset-0` do web),
//! um de cada vez. As regras estão no [`super`]; os handlers, no
//! `src/forms/visualizador_pdf/visualizador_pdf.rs`.
//!
//! - **A entrada** é o [`abrir`], com o arquivo do cache (`<cache>\<identificador>`, o que o
//!   `DownloadsRepositorio::baixar` devolve) e o nome do anexo. Longe da thread da tela, o cache
//!   faz a cópia com o nome ([`copia_para_abrir`](crate::telas::arquivos::copia_para_abrir), em
//!   `cache\abertos`, terminada em `.pdf` e com a marca da internet do "Baixar"), que o `DocViewer`
//!   lê e o "Abrir" entrega ao programa do sistema.
//! - **Enquanto isso**, "Carregando PDF..." numa pílula; o PDF que não abre (o arquivo estragado,
//!   protegido, o que saiu do cache) mostra o texto do web, "Não foi possível abrir o PDF. Tente
//!   baixar o arquivo.", no lugar do erro do `DocViewer` (que traz o caminho: IR-53).
//! - **O zoom** é o do web ([`super::Zoom`]): 100% é a página na largura da área, entre 240 e 900
//!   px; o `DocViewer` recebe o equivalente dele.
//! - **A barra** segue o `DocViewer` por um `Timer` ([`INTERVALO_DA_BARRA`]): ele não avisa quando a
//!   página do meio muda (a rolagem) nem quando o zoom muda pela roda com o Ctrl (IR-49).
//! - **As teclas:** as setas, o PageUp/PageDown, o espaço, o Home e o End rolam (as do próprio
//!   `DocViewer`, com o foco nele); o Esc fecha; as letras ficam aqui (o campo do chat, por baixo,
//!   não as recebe).

use std::io;
use std::path::PathBuf;

use aylis::controls::AppLink;
use aylis::prelude::*;
use conversa_dados::Nucleo;

use super::{Zoom, nome_do_aberto, pode_aumentar, pode_diminuir, texto_das_paginas, texto_do_zoom};
use crate::componentes::dialogos;
use crate::generated::{FrmPrincipal, FrmVisualizadorPdf, FrmVisualizadorPdfComponents};
use crate::telas::chat::ligacao::{folga_horizontal, largura_do_rotulo};

/// O "Baixar" de quem abriu (o download da 4.10): sem ele, o botão não aparece.
pub type AoBaixar = Box<dyn Fn(&mut Ui)>;

/// De quanto em quanto a barra (a página e o zoom) olha o `DocViewer`, em milissegundos.
pub const INTERVALO_DA_BARRA: u32 = 200;

/// O texto do web para o PDF que não abre.
fn nao_abriu_o_texto() -> String {
    aylis::tr("Não foi possível abrir o PDF. Tente baixar o arquivo.")
}

/// O visualizador aberto e o controle que tinha o foco antes dele (volta a ter ao fechar).
#[derive(Default)]
struct Aberto(Option<(ComponentId, Option<ComponentId>)>);

/// O visualizador aberto agora, se houver.
pub fn aberto(ui: &Ui) -> Option<FrmVisualizadorPdfComponents> {
    let (form, _) = ui.extension_ref::<Aberto>().and_then(|a| a.0)?;
    FrmVisualizadorPdf::components_of(ui, form)
}

/// Abre o `arquivo` do cache, o anexo com o `nome`, por cima da janela (o outro aberto dá lugar a
/// ele). O "Baixar" aparece com o `ao_baixar`. O foco vai para o "Fechar" e, com o PDF aberto,
/// para as páginas. Devolve o form do visualizador.
pub fn abrir(
    ui: &mut Ui,
    nucleo: &Nucleo,
    arquivo: PathBuf,
    nome: &str,
    ao_baixar: Option<AoBaixar>,
) -> Result<ComponentId, aylis::Error> {
    fechar(ui);
    let Some(principal) = FrmPrincipal::components(ui) else {
        return Err(nao_abriu_o_texto().into());
    };
    let antes = ui.focused(principal.form.id);
    let c = FrmVisualizadorPdf::create_in(ui, principal.form.id)?;
    c.form.set_align(ui, aylis::prelude::Align::Contents);
    c.lblNomePdf.set_text(ui, nome);
    c.lblNomePdf.set_hint(ui, nome);
    c.btnBaixarPdf.set_visible(ui, ao_baixar.is_some());
    c.tmrPdf.set_interval(ui, f64::from(INTERVALO_DA_BARRA));
    mostrar_o_estado(ui, c, &aylis::tr("Carregando PDF..."));
    let form = c.form.id;
    ui.with_form::<FrmVisualizadorPdf>(form, move |frm, _| frm.data.ao_baixar = ao_baixar);
    ui.extension::<Aberto>().0 = Some((form, antes));
    ui.set_focus(c.btnFecharPdf.id);

    // A cópia com o nome, longe da thread da tela.
    let cache = nucleo.downloads().cache().cloned();
    let nome = nome_do_aberto(nome);
    let poster = ui.poster();
    nucleo.rt().spawn_blocking(move || {
        let pronto = match cache {
            Some(cache) => crate::telas::arquivos::copia_para_abrir(&cache, &arquivo, &nome),
            None => Err(io::Error::other("o núcleo está sem o cache de anexos")),
        };
        poster.post_to(form, move |ui| ler_o_pdf(ui, form, pronto));
    });
    Ok(form)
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

/// A cópia com o nome ficou pronta (ou não): o `DocViewer` a lê (o `load` avisa pelo `on_load` ou
/// pelo `on_error`).
fn ler_o_pdf(ui: &mut Ui, form: ComponentId, pronto: io::Result<PathBuf>) {
    let Some(c) = FrmVisualizadorPdf::components_of(ui, form) else {
        return;
    };
    let caminho = match pronto {
        Ok(caminho) => caminho,
        Err(erro) => {
            // Sem o caminho, que traz o nome do anexo.
            tracing::warn!(tipo = ?erro.kind(), "o PDF não ficou pronto para abrir");
            nao_abriu(ui, c);
            return;
        }
    };
    c.docPdf.set_file(ui, caminho.to_string_lossy());
    ui.with_form::<FrmVisualizadorPdf>(form, move |frm, _| frm.data.aberto = Some(caminho));
    c.btnAbrirPdf.set_visible(ui, true);
    // O `load` do PDF ainda lê o arquivo na thread da tela (IR-52): o "Carregando PDF..." já está
    // à mostra.
    aylis::docview::DocViewer::load(ui, c.docPdf.id);
}

/// O `on_load` do `DocViewer`: as páginas à mostra em 100% (a página na largura da área, até 900
/// px, como no web), a barra ligada, o foco nas páginas (as setas rolam).
pub(crate) fn abriu(ui: &mut Ui, c: FrmVisualizadorPdfComponents, zoom: &mut Zoom) {
    c.lytEstadoPdf.set_visible(ui, false);
    c.docPdf.set_visible(ui, true);
    c.lblPaginasPdf.set_visible(ui, true);
    c.btnZoomPdf.set_enabled(ui, true);
    c.tmrPdf.set_enabled(ui, true);
    *zoom = Zoom::na_largura(largura_das_paginas(ui, c));
    c.docPdf.set_zoom(ui, f64::from(zoom.aplicado));
    atualizar_a_barra(ui, c, zoom);
    ui.set_focus(c.docPdf.id);
}

/// O `on_error` do `DocViewer`, ou a cópia que não saiu: o texto do web, sem as páginas e sem o
/// zoom. O "Abrir" fica (o programa do sistema pode ler o que o `DocViewer` não lê), e o foco no
/// "Fechar".
pub(crate) fn nao_abriu(ui: &mut Ui, c: FrmVisualizadorPdfComponents) {
    c.tmrPdf.set_enabled(ui, false);
    c.docPdf.set_visible(ui, false);
    c.lblPaginasPdf.set_visible(ui, false);
    for botao in [c.btnDiminuirPdf, c.btnZoomPdf, c.btnAumentarPdf] {
        botao.set_enabled(ui, false);
    }
    mostrar_o_estado(ui, c, &nao_abriu_o_texto());
    ui.set_focus(c.btnFecharPdf.id);
}

/// A pílula do estado ("Carregando PDF...", o erro), no meio, na largura do texto.
fn mostrar_o_estado(ui: &mut Ui, c: FrmVisualizadorPdfComponents, texto: &str) {
    c.lblEstadoPdf.set_text(ui, texto);
    let largura = largura_do_rotulo(ui, c.lblEstadoPdf) + folga_horizontal(ui, c.pnlEstadoPdf.id) + 2.0;
    c.pnlEstadoPdf.set_width(ui, f64::from(largura.ceil()));
    c.lytEstadoPdf.set_visible(ui, true);
}

/// A largura das páginas: a do form na janela (o `DocViewer` ocupa a largura dele, sem margem).
/// Vale também quando o `DocViewer` acabou de aparecer e ainda não passou pelo layout.
fn largura_das_paginas(ui: &Ui, c: FrmVisualizadorPdfComponents) -> f32 {
    ui.control(c.form.id).map_or(0.0, |cb| cb.bounds().width)
}

/// A página do meio e o zoom do `DocViewer` na barra (o `Timer`, o `on_load` e os botões do zoom).
/// O zoom da roda com o Ctrl passa a ser o pedido; a janela que mudou de largura muda o aplicado.
pub(crate) fn atualizar_a_barra(ui: &mut Ui, c: FrmVisualizadorPdfComponents, zoom: &mut Zoom) {
    let Some((atual, total, no_docviewer)) = ui
        .get::<aylis::docview::DocViewer>(c.docPdf.id)
        .map(|d| (d.current_page() + 1, d.page_count(), d.zoom))
    else {
        return;
    };
    *zoom = zoom.seguir(no_docviewer, largura_das_paginas(ui, c));
    if (zoom.aplicado - no_docviewer).abs() > f32::EPSILON {
        c.docPdf.set_zoom(ui, f64::from(zoom.aplicado));
    }
    let paginas = texto_das_paginas(atual, total);
    if c.lblPaginasPdf.text(ui) != paginas {
        c.lblPaginasPdf.set_text(ui, paginas);
    }
    let numero = texto_do_zoom(zoom.pedido);
    if c.btnZoomPdf.text(ui) != numero {
        c.btnZoomPdf.set_text(ui, numero);
    }
    c.btnDiminuirPdf.set_enabled(ui, pode_diminuir(zoom.pedido));
    c.btnAumentarPdf.set_enabled(ui, pode_aumentar(zoom.pedido));
}

/// O "Diminuir" (`passos` = -1) e o "Aumentar" (1), de 25% em 25%.
pub(crate) fn mudar_o_zoom(ui: &mut Ui, c: FrmVisualizadorPdfComponents, zoom: &mut Zoom, passos: i8) {
    *zoom = zoom.com_o_passo(passos, largura_das_paginas(ui, c));
    c.docPdf.set_zoom(ui, f64::from(zoom.aplicado));
    atualizar_a_barra(ui, c, zoom);
}

/// O clique no número do zoom ("Ajustar à largura"): 100%.
pub(crate) fn ajustar_a_largura(ui: &mut Ui, c: FrmVisualizadorPdfComponents, zoom: &mut Zoom) {
    *zoom = Zoom::na_largura(largura_das_paginas(ui, c));
    c.docPdf.set_zoom(ui, f64::from(zoom.aplicado));
    atualizar_a_barra(ui, c, zoom);
}

/// O "Abrir": a cópia com o nome no programa do sistema que abre PDF (o `AppLink::open_app`, como o
/// "Abrir" do vídeo, do HTML e dos do Office; o nome sempre termina em `.pdf`). Sem programa para
/// PDF, o aviso com o texto do web.
pub(crate) fn abrir_no_sistema(ui: &mut Ui, aberto: &std::path::Path) {
    if AppLink::open_app(ui, &aberto.to_string_lossy()).is_ok() {
        return;
    }
    // Sem o erro, que traz o caminho com o nome do anexo.
    tracing::warn!("o programa do sistema não abriu o PDF");
    let titulo = aylis::tr("Abrir no programa do sistema");
    if let Err(erro) = dialogos::avisar(ui, titulo, nao_abriu_o_texto(), |_| {}) {
        tracing::warn!(%erro, "o aviso do PDF que não abriu no sistema não apareceu");
    }
}
