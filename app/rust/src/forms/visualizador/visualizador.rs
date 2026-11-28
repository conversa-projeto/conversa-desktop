//! Os eventos do form frmVisualizador: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! O visualizador de imagens (4.7, FC-404, ANX-04; W `ImageViewerModal.vue` e `useImageViewer.ts`,
//! doc 03 §7.1), por cima da janela principal. Quem abre e fecha é o `telas::visualizador::ligacao`
//! (o clique na imagem da bolha); as regras estão em `crate::telas::visualizador`.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmVisualizador;
use crate::telas::visualizador::ligacao::{self, EstadoDoForm};

/// O estado do form (`self.data`).
#[derive(Default)]
pub struct Data {
    /// A galeria, a imagem à mostra, o zoom, a carga e o arrasto (postos pelo `abrir`).
    pub(crate) estado: EstadoDoForm,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmVisualizador {
    /// As teclas do visualizador (doc 03 §7.1; W `useImageViewer.ts`): Esc fecha; ← e → andam pela
    /// galeria; +, = e − mudam o zoom; o Ctrl+C copia a imagem à mostra (o `key === 'c'` do web: com
    /// o Shift, não; o Ctrl+Alt é o AltGr). As outras letras, o Espaço, o Tab, o Enter e as setas de
    /// cima e de baixo também ficam: não vão para o chat, por baixo (nem o Ctrl+C para o "Copiar"
    /// do campo). A tecla só responde, e o resto vai depois do handler (IR-46: a miniatura da
    /// galeria que muda é um evento do form); o copiar não mexe no form e vai já.
    pub fn form_key_down(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) -> Result<(), String> {
        let EventArgs::Key(tecla) = args else {
            return Ok(());
        };
        let m = tecla.modifiers;
        let atalho = m.ctrl || m.alt || m.meta;
        let form = self.form.id;
        match tecla.key {
            Key::Escape => {
                ui.reply("handled", true);
                ligacao::fechar_depois(ui);
            }
            Key::Char(letra) if letra.eq_ignore_ascii_case(&'c') && m.ctrl && !m.shift && !m.alt && !m.meta => {
                ui.reply("handled", true);
                ligacao::copiar_a_imagem(ui, &self.data.estado);
            }
            Key::Left | Key::Right if !atalho => {
                ui.reply("handled", true);
                let direcao = if tecla.key == Key::Left { -1 } else { 1 };
                ligacao::depois(ui, form, move |ui, c, estado| {
                    ligacao::mudar(ui, c, estado, |v| v.andar(direcao));
                });
            }
            Key::Char('+' | '=') if !atalho => {
                ui.reply("handled", true);
                ligacao::depois(ui, form, |ui, c, estado| ligacao::zoom_no_meio(ui, c, estado, true));
            }
            Key::Char('-') if !atalho => {
                ui.reply("handled", true);
                ligacao::depois(ui, form, |ui, c, estado| ligacao::zoom_no_meio(ui, c, estado, false));
            }
            // O zoom do app (o Ctrl+roda é do palco: as teclas do zoom ficam desligadas aqui).
            Key::Char(letra) if (m.ctrl || m.meta) && !m.alt && ligacao::zoom_do_app(ui, letra) => {
                ui.reply("handled", true);
            }
            Key::Char(_) | Key::Space | Key::Tab | Key::Enter | Key::Up | Key::Down => ui.reply("handled", true),
            _ => {}
        }
        Ok(())
    }

    /// O + e o − dos botões.
    fn zoom(&mut self, ui: &mut Ui, aproximar: bool) {
        if let Some(c) = FrmVisualizador::components_of(ui, self.form.id) {
            ligacao::zoom_no_meio(ui, &c, &mut self.data.estado, aproximar);
        }
    }

    /// A galeria pôs a miniatura `i` à vista.
    pub fn lstGaleria_bind(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(indice)) = args else {
            return;
        };
        let Ok(indice) = usize::try_from(*indice) else {
            return;
        };
        let Some(c) = FrmVisualizador::components_of(ui, self.form.id) else {
            return;
        };
        let Some(v) = &self.data.estado.visualizador else {
            return;
        };
        let Some(imagem) = v.galeria().get(indice).cloned() else {
            return;
        };
        let atual = v.atual() == indice;
        ligacao::preencher_a_miniatura(ui, &c, indice, &imagem, atual);
    }

    /// "−": menos zoom.
    pub fn btnAfastar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.zoom(ui, false);
    }

    /// "+": mais zoom.
    pub fn btnAproximar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.zoom(ui, true);
    }

    /// "Fechar".
    pub fn btnFechar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ligacao::fechar_depois(ui);
    }

    /// O botão "Copiar imagem (Ctrl+C)" dos controles (W: depois do divisor, antes do "Fechar").
    pub fn btnCopiar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ligacao::copiar_a_imagem(ui, &self.data.estado);
    }

    /// O menu do clique direito no palco: o "Copiar imagem" só com a imagem que pode ser copiada.
    pub fn pmnImagem_popup(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.mniCopiarImagem
            .set_enabled(ui, ligacao::pode_copiar(&self.data.estado));
    }

    /// "Copiar imagem", do menu (W: o menu de contexto da imagem).
    pub fn mniCopiarImagem_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ligacao::copiar_a_imagem(ui, &self.data.estado);
    }

    /// O menu fechou (pelo item, pelo Esc ou pelo clique fora): o foco volta ao palco, senão as
    /// teclas do visualizador param (o menu fechado deixa o foco em ninguém: o contorno da IR-66).
    pub fn pmnImagem_close(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ui.set_focus(self.lytPalco.id);
    }

    /// A roda: o zoom no ponto do ponteiro (para cima, mais; para baixo, menos). Com o Ctrl (a
    /// pinça do touchpad do Windows), o zoom acompanha os dentes, aos pedaços (IR-12).
    pub fn lytPalco_wheel(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Wheel(roda) = args else {
            return;
        };
        if roda.delta.y == 0.0 {
            return;
        }
        let Some(c) = FrmVisualizador::components_of(ui, self.form.id) else {
            return;
        };
        if roda.modifiers.ctrl {
            ligacao::pinca_pela_roda(ui, &c, &mut self.data.estado, roda);
            return;
        }
        let foco = ligacao::relativo_ao_meio(ui, &c, roda.position);
        let aproximar = roda.delta.y > 0.0;
        ligacao::mudar(ui, &c, &mut self.data.estado, |v| {
            v.ajustar_o_zoom(aproximar, foco);
            true
        });
    }

    /// O botão desceu no palco: o arrasto começa (o foco fica no palco, para as teclas).
    pub fn lytPalco_pointer_down(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Pointer(ponteiro) = args else {
            return;
        };
        if ponteiro.button != PointerButton::Primary {
            return;
        }
        ui.set_focus(self.lytPalco.id);
        ligacao::comecar_o_arrasto(&mut self.data.estado, ponteiro.position);
    }

    /// O ponteiro andou: com zoom e o botão apertado, a imagem vai junto.
    pub fn lytPalco_pointer_move(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Pointer(ponteiro) = args else {
            return;
        };
        if !ligacao::arrastar(&mut self.data.estado, ponteiro.position) {
            return;
        }
        if let Some(c) = FrmVisualizador::components_of(ui, self.form.id) {
            ligacao::posicionar(ui, &c, &self.data.estado);
        }
    }

    /// O botão subiu: o clique no fundo (fora da imagem, sem arrasto) fecha, como no web.
    pub fn lytPalco_pointer_up(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Pointer(ponteiro) = args else {
            return;
        };
        if !ligacao::terminar_o_arrasto(&mut self.data.estado) {
            return;
        }
        if let Some(c) = FrmVisualizador::components_of(ui, self.form.id)
            && ligacao::fora_da_imagem(ui, &c, ponteiro.position)
        {
            ligacao::fechar_depois(ui);
        }
    }

    /// O duplo clique: de volta a 100%.
    pub fn lytPalco_dbl_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let Some(c) = FrmVisualizador::components_of(ui, self.form.id) else {
            return;
        };
        ligacao::mudar(ui, &c, &mut self.data.estado, |v| {
            v.voltar_ao_tamanho();
            true
        });
    }

    /// A janela mudou de tamanho: a imagem e a legenda acompanham.
    pub fn lytPalco_resize(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(c) = FrmVisualizador::components_of(ui, self.form.id) {
            ligacao::mostrar(ui, &c, &mut self.data.estado);
        }
    }
}
