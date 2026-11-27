//! Os eventos do form frmChamando: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A janela da chamada (6.6, 6.15): quem mostra, preenche e fecha é o `telas::chamada::chamando`,
//! pelo estado do gerenciador; aqui, as pílulas, o botão vermelho, os atalhos, o relógio da
//! duração e o "×". Cada um vai para fora do handler: o que ele faz mexe neste form (ou o solta).

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmChamando;
use crate::telas::chamada::chamando;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmChamando {
    /// O "×" (e o Alt+F4): a chamada continua, e a janela vai para a barra de tarefas. Só o botão
    /// vermelho (ou o fim da chamada) a fecha.
    pub fn form_close_query(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ui.cancel_close();
        let form = self.form.id;
        ui.poster().post(move |ui| chamando::minimizar(ui, form));
    }

    /// As teclas da janela antes do controle com foco: o Ctrl+Shift+O (a câmera) e o Ctrl+Shift+H
    /// (sair) são engolidos e feitos pelo `poster` (o IR-46).
    pub fn form_key_down(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        if let EventArgs::Key(tecla) = args
            && chamando::tratar_a_tecla(ui, tecla)
        {
            ui.reply("handled", true);
        }
    }

    /// O botão vermelho: "Cancelar" enquanto chama, "Sair da chamada" nela (o comando único).
    pub fn btnDesligar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ui.poster().post(crate::telas::chamada::desligar);
    }

    pub fn btnMicrofone_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ui.poster().post(chamando::alternar_o_microfone);
    }

    pub fn btnCamera_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ui.poster().post(chamando::alternar_a_camera);
    }

    pub fn btnSom_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ui.poster().post(chamando::alternar_o_som);
    }

    /// A cada segundo, na ativa: a duração do cabeçalho.
    pub fn tmrDuracaoChamada_timer(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let form = self.form.id;
        ui.poster().post(move |ui| chamando::ao_passar_um_segundo(ui, form));
    }

    /// Um botão da miniatura da barra de tarefas (6.12, 6.17): o microfone, a câmera e sair, os
    /// mesmos comandos da janela. Até a IR-80 (o ícone do botão vem só de um arquivo no disco), o
    /// `buttons` do `tskChamando` fica vazio e nenhum botão aparece.
    pub fn tskChamando_button(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        if let EventArgs::Value(aylis::core::PropValue::Int(indice)) = args {
            let indice = *indice;
            ui.poster().post(move |ui| chamando::na_miniatura(ui, indice));
        }
    }

    /// O botão apertado no cabeçalho: arrasta a janela (ela não tem a barra do sistema).
    pub fn pnlCabecalhoChamada_pointer_down(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        if let EventArgs::Pointer(evento) = args {
            chamando::no_cabecalho(ui, self.form.id, evento);
        }
    }

    pub fn btnMinimizarChamada_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let form = self.form.id;
        ui.poster().post(move |ui| chamando::minimizar(ui, form));
    }

    pub fn btnExpandirChamada_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let form = self.form.id;
        ui.poster().post(move |ui| chamando::expandir(ui, form));
    }

    pub fn btnFixarChamada_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let form = self.form.id;
        ui.poster().post(move |ui| chamando::alternar_por_cima(ui, form));
    }

    /// Expandida ou de volta: o botão do cabeçalho diz o que faz agora.
    pub fn form_resize(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let form = self.form.id;
        ui.poster().post(move |ui| chamando::ao_redimensionar(ui, form));
    }
}
