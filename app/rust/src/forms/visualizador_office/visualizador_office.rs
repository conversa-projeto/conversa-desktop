//! Os eventos do form frmVisualizadorOffice: o código é seu. A IDE só acrescenta, no fim do
//! `impl`, os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! O visualizador do Office (4.25, FC-427, ANX-16), por cima da janela. Quem abre e fecha é o
//! `telas::visualizador_office::ligacao`; as regras estão em `crate::telas::visualizador_office`.

#[allow(unused_imports)]
use aylis::prelude::*;

use std::path::PathBuf;

use crate::generated::FrmVisualizadorOffice;
use crate::telas::visualizador_office::ligacao::{self, AoBaixar};

/// O estado do form (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O "Baixar" de quem abriu (sem ele, o botão fica escondido).
    pub(crate) ao_baixar: Option<AoBaixar>,
    /// A cópia para abrir que o `DocViewer` lê e o "Abrir" entrega ao sistema, quando pronta.
    pub(crate) aberto: Option<PathBuf>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmVisualizadorOffice {
    /// O Esc fecha (W `aoTeclar`). As letras e o espaço que o `DocViewer` não usou não seguem para
    /// o campo do chat, que está por baixo (o `levar_a_tecla_ao_campo` da janela). As setas, o
    /// PageUp/PageDown, o espaço, o Home e o End chegam antes ao `DocViewer`, com o foco nele; nos
    /// slides do `.pptx`, rolam por aqui.
    pub fn form_key_down(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Key(tecla) = args else {
            return;
        };
        if let Some(c) = FrmVisualizadorOffice::components_of(ui, self.form.id)
            && ligacao::rolar_os_slides(ui, c, tecla.key, tecla.modifiers.shift)
        {
            ui.reply("handled", true);
            return;
        }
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
    pub fn btnFecharOffice_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ligacao::fechar_depois(ui);
    }

    /// "Abrir no programa do sistema": a cópia para abrir, com a extensão do tipo.
    pub fn btnAbrirOffice_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(aberto) = &self.data.aberto {
            ligacao::abrir_no_sistema(ui, aberto);
        }
    }

    /// "Baixar": o de quem abriu.
    pub fn btnBaixarOffice_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(baixar) = &self.data.ao_baixar {
            baixar(ui);
        }
    }

    /// O `DocViewer` abriu o documento.
    pub fn docOffice_load(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(c) = FrmVisualizadorOffice::components_of(ui, self.form.id) {
            ligacao::abriu(ui, c);
        }
    }

    /// O `DocViewer` não abriu o documento (estragado, de outro formato, grande demais). O texto
    /// dele traz o caminho, com o nome do anexo: não vai ao registro.
    pub fn docOffice_error(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        tracing::warn!("o DocViewer não abriu o documento");
        if let Some(c) = FrmVisualizadorOffice::components_of(ui, self.form.id) {
            ligacao::nao_abriu(ui, c);
        }
    }
}
