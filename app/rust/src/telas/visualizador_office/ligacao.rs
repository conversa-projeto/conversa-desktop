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
//! - **As teclas:** as setas, o PageUp/PageDown, o espaço, o Home e o End rolam (as do próprio
//!   `DocViewer`, com o foco nele); o Esc fecha; as letras ficam aqui (o campo do chat, por baixo,
//!   não as recebe).

use std::io;
use std::path::{Path, PathBuf};

use aylis::prelude::*;
use conversa_dados::Nucleo;

use super::{texto_de_nao_abriu_o_documento, texto_de_preparando};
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

    // A cópia para abrir, longe da thread da tela.
    let cache = nucleo.downloads().cache().cloned();
    let poster = ui.poster();
    nucleo.rt().spawn_blocking(move || {
        let pronto = match cache {
            Some(cache) => crate::telas::arquivos::copia_para_abrir(&cache, &arquivo, &nome_da_copia),
            None => Err(io::Error::other("o núcleo está sem o cache de anexos")),
        };
        poster.post_to(form, move |ui| ler_o_documento(ui, form, pronto));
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

/// A cópia para abrir ficou pronta (ou não): o `DocViewer` a lê (a planilha e o texto numa thread
/// dele; o fim chega pelo `on_load` ou pelo `on_error`).
fn ler_o_documento(ui: &mut Ui, form: ComponentId, pronto: io::Result<PathBuf>) {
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
