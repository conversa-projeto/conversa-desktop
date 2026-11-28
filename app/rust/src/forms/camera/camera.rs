//! Os eventos do form frmCamera: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A câmera do "+" (4.24, FC-426, ANX-20, ENV-21), por cima da janela. Quem abre e fecha é o
//! `telas::camera::ligacao`; as regras estão em `crate::telas::camera`.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::{FrmCamera, FrmCameraComponents};
use crate::telas::camera::ligacao::{self, Sessao};

/// O estado do form (`self.data`).
#[derive(Default)]
pub struct Data {
    /// A câmera, o envio e o que está na tela, postos pelo `abrir`. Caem com o form (a foto não
    /// enviada sai do disco).
    pub(crate) sessao: Option<Sessao>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmCamera {
    /// Roda `f` com os componentes e a sessão (sem a sessão, o form já está fechando).
    fn com_a_sessao(&mut self, ui: &mut Ui, f: impl FnOnce(&mut Ui, FrmCameraComponents, &mut Sessao)) {
        if let (Some(c), Some(sessao)) = (FrmCamera::components_of(ui, self.form.id), self.data.sessao.as_mut()) {
            f(ui, c, sessao);
        }
    }

    /// O Esc fecha (W `aoTeclar`). As letras e o espaço que ninguém usou não seguem para o campo do
    /// chat, que está por baixo (o `levar_a_tecla_ao_campo` da janela).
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

    /// "Fechar".
    pub fn btnFecharCamera_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ligacao::fechar_depois(ui);
    }

    /// A primeira imagem da câmera.
    pub fn camVisor_ready(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.com_a_sessao(ui, ligacao::pronta);
    }

    /// A câmera não abriu.
    pub fn camVisor_error(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.com_a_sessao(ui, ligacao::nao_abriu);
    }

    /// O botão redondo pelo teclado: tira a foto (ou, só com o vídeo, liga e desliga a gravação).
    /// O do mouse vem pelo apertar e pelo soltar.
    pub fn btnTirarFoto_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.com_a_sessao(ui, ligacao::clicou);
    }

    /// Apertou o botão redondo: segurar grava o vídeo (ANX-20).
    pub fn btnTirarFoto_pointer_down(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        self.com_a_sessao(ui, |ui, c, sessao| ligacao::apertou(ui, c, sessao, args));
    }

    /// O ponteiro andou com o botão apertado: fora dele, a gravação trava.
    pub fn btnTirarFoto_pointer_move(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        self.com_a_sessao(ui, |ui, c, sessao| ligacao::moveu(ui, c, sessao, args));
    }

    /// Soltou o botão redondo: o clique curto tira a foto; gravando, para.
    pub fn btnTirarFoto_pointer_up(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.com_a_sessao(ui, ligacao::soltou);
    }

    /// O relógio da gravação: o segurar, os quadros do vídeo e o tempo.
    pub fn tmrGravacao_timer(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.com_a_sessao(ui, ligacao::tique);
    }

    /// O clique no vídeo da prévia: pausa e continua.
    pub fn vidPrevia_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(c) = FrmCamera::components_of(ui, self.form.id) {
            ligacao::tocar_ou_pausar_a_previa(ui, c);
        }
    }

    /// O vídeo da prévia chegou ao fim.
    pub fn vidPrevia_end(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(c) = FrmCamera::components_of(ui, self.form.id) {
            ligacao::a_previa_terminou(ui, c);
        }
    }

    /// "Trocar de câmera".
    pub fn btnTrocarCamera_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.com_a_sessao(ui, ligacao::trocar);
    }

    /// "Refazer".
    pub fn btnRefazer_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.com_a_sessao(ui, ligacao::refazer);
    }

    /// "Enviar".
    pub fn btnEnviarFoto_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.com_a_sessao(ui, ligacao::enviar);
    }

    /// O Enter na legenda é o "Enviar" (W `@keydown.enter.prevent="enviar"`).
    pub fn edtLegenda_key_down(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        if let EventArgs::Key(tecla) = args
            && tecla.key == Key::Enter
            && !tecla.repeat
        {
            ui.reply("handled", true);
            self.com_a_sessao(ui, ligacao::enviar);
        }
    }
}
