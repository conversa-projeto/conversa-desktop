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

    /// A tela (6.31): abre a escolha ou, compartilhando, para.
    pub fn btnTela_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ui.poster().post(chamando::alternar_a_tela);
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

    /// A janela ganhou o foco (6.24): o chat do painel vê o que está à mostra (3.10), e a mensagem
    /// nova nele não dá toast.
    pub fn form_activate(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        crate::telas::chamada::chat::ativou(ui, self.form.id, true);
    }

    pub fn form_deactivate(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        crate::telas::chamada::chat::ativou(ui, self.form.id, false);
    }

    /// A pílula do chat (6.21, CHA-18): abre ou fecha o painel do chat ao lado.
    pub fn btnChatDaChamada_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let form = self.form.id;
        ui.poster()
            .post(move |ui| crate::telas::chamada::chat::alternar(ui, form));
    }

    /// O "×" do painel do chat.
    pub fn btnFecharChatDaChamada_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let form = self.form.id;
        ui.poster()
            .post(move |ui| crate::telas::chamada::chat::fechar_o_painel(ui, form));
    }

    /// O Enter no campo do painel sem o grupo (6.21; o Shift+Enter quebra a linha): o primeiro
    /// envio cria o grupo (`PUT /chamada/chat`) e a mensagem vai pelo chat completo (6.24).
    pub fn memPrimeiraDaChamada_submit(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        if let EventArgs::Text(texto) = args {
            let (form, texto) = (self.form.id, texto.clone());
            ui.poster()
                .post(move |ui| crate::telas::chamada::chat::primeiro_envio(ui, form, texto));
        }
    }

    /// Os modos de exibição do cabeçalho (6.18, CHA-12): a grade, o destaque e a tela única.
    pub fn btnModoGrade_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ui.poster()
            .post(|ui| crate::telas::chamada::quadros::exibir(ui, conversa_chamada::ModoExibicao::Grade));
    }

    pub fn btnModoDestaque_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ui.poster()
            .post(|ui| crate::telas::chamada::quadros::exibir(ui, conversa_chamada::ModoExibicao::Destaque));
    }

    pub fn btnModoUnica_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ui.poster()
            .post(|ui| crate::telas::chamada::quadros::exibir(ui, conversa_chamada::ModoExibicao::Unica));
    }

    /// As setas da tela única: o participante anterior e o próximo.
    pub fn btnAnteriorNaChamada_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ui.poster().post(|ui| crate::telas::chamada::quadros::passar(ui, -1));
    }

    pub fn btnProximoNaChamada_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ui.poster().post(|ui| crate::telas::chamada::quadros::passar(ui, 1));
    }

    /// O pedido de vídeo (WS 56, CHA-16): "Transmitir também" ou "Apenas assistir".
    pub fn btnTransmitirTambem_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ui.poster()
            .post(|ui| crate::telas::chamada::quadros::responder_video(ui, true));
    }

    pub fn btnApenasAssistir_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ui.poster()
            .post(|ui| crate::telas::chamada::quadros::responder_video(ui, false));
    }

    /// "Adicionar usuário" (6.19, CHA-14): a janela com os contatos fora da chamada.
    pub fn btnAdicionarAChamada_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ui.poster().post(crate::telas::chamada::adicionar::abrir);
    }
}
