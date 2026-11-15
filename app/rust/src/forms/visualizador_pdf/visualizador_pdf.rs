//! Os eventos do form frmVisualizadorPdf: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! O visualizador de PDF (4.18, FC-411, ANX-06), por cima da janela. Quem abre e fecha é o
//! `telas::visualizador_pdf::ligacao`; as regras estão em `crate::telas::visualizador_pdf`.

#[allow(unused_imports)]
use aylis::prelude::*;

use std::path::PathBuf;

use crate::generated::FrmVisualizadorPdf;
use crate::telas::visualizador_pdf::Zoom;
use crate::telas::visualizador_pdf::ligacao::{self, AoBaixar};

/// O estado do form (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O "Baixar" de quem abriu (sem ele, o botão fica escondido).
    pub(crate) ao_baixar: Option<AoBaixar>,
    /// A cópia com o nome que o `DocViewer` lê e o "Abrir" entrega ao sistema, quando pronta.
    pub(crate) aberto: Option<PathBuf>,
    /// O zoom da barra (o do web) e o posto no `DocViewer`.
    pub(crate) zoom: Zoom,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmVisualizadorPdf {
    /// O Esc fecha (W `aoTeclar`). As letras e o espaço que o `DocViewer` não usou não seguem para
    /// o campo do chat, que está por baixo (o `levar_a_tecla_ao_campo` da janela). As setas, o
    /// PageUp/PageDown, o espaço, o Home e o End chegam antes ao `DocViewer`, com o foco nele.
    pub fn form_key_down(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Key(tecla) = args else {
            return;
        };
        match tecla.key {
            Key::Escape => {
                ui.reply("handled", true);
                ligacao::fechar_depois(ui);
            }
            Key::Char(_) | Key::Space => ui.reply("handled", true),
            _ => {}
        }
    }

    /// "Fechar (Esc)".
    pub fn btnFecharPdf_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ligacao::fechar_depois(ui);
    }

    /// "Abrir no programa do sistema": a cópia com o nome, terminada em `.pdf`.
    pub fn btnAbrirPdf_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(aberto) = &self.data.aberto {
            ligacao::abrir_no_sistema(ui, aberto);
        }
    }

    /// "Baixar": o de quem abriu.
    pub fn btnBaixarPdf_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(baixar) = &self.data.ao_baixar {
            baixar(ui);
        }
    }

    /// "Aumentar": mais 25%, até 300%.
    pub fn btnAumentarPdf_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(c) = FrmVisualizadorPdf::components_of(ui, self.form.id) {
            ligacao::mudar_o_zoom(ui, c, &mut self.data.zoom, 1);
        }
    }

    /// O número do zoom ("Ajustar à largura"): volta a 100%.
    pub fn btnZoomPdf_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(c) = FrmVisualizadorPdf::components_of(ui, self.form.id) {
            ligacao::ajustar_a_largura(ui, c, &mut self.data.zoom);
        }
    }

    /// "Diminuir": menos 25%, até 50%.
    pub fn btnDiminuirPdf_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(c) = FrmVisualizadorPdf::components_of(ui, self.form.id) {
            ligacao::mudar_o_zoom(ui, c, &mut self.data.zoom, -1);
        }
    }

    /// O `DocViewer` abriu o PDF.
    pub fn docPdf_load(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(c) = FrmVisualizadorPdf::components_of(ui, self.form.id) {
            ligacao::abriu(ui, c, &mut self.data.zoom);
        }
    }

    /// O `DocViewer` não abriu o PDF (estragado, protegido, ilegível). O texto dele traz o caminho,
    /// com o nome do anexo: não vai ao registro.
    pub fn docPdf_error(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        tracing::warn!("o DocViewer não abriu o PDF");
        if let Some(c) = FrmVisualizadorPdf::components_of(ui, self.form.id) {
            ligacao::nao_abriu(ui, c);
        }
    }

    /// A barra olha o `DocViewer` (a página do meio, o zoom da roda com o Ctrl).
    pub fn tmrPdf_timer(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(c) = FrmVisualizadorPdf::components_of(ui, self.form.id) {
            ligacao::atualizar_a_barra(ui, c, &mut self.data.zoom);
        }
    }
}
