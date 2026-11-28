//! Os eventos do form frmVisualizadorVideo: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! O visualizador de vídeo (4.11, FC-408, ANX-05), por cima da janela. Quem abre e fecha é o
//! `telas::visualizador_video::ligacao`; as regras estão em `crate::telas::visualizador_video`.

#[allow(unused_imports)]
use aylis::prelude::*;

use std::path::PathBuf;

use crate::generated::FrmVisualizadorVideo;
use crate::telas::visualizador_pdf::ligacao::AoBaixar;
use crate::telas::visualizador_video::ligacao;

/// O estado do form (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O "Baixar vídeo" de quem abriu (sem ele, o botão fica escondido).
    pub(crate) ao_baixar: Option<AoBaixar>,
    /// O arquivo que o player toca e o "Abrir" entrega ao sistema (a cópia com o nome), quando
    /// pronto.
    pub(crate) aberto: Option<PathBuf>,
    /// A extensão do vídeo (o formato: o aviso do que não toca).
    pub(crate) extensao: String,
    /// A duração da conferência, até o player saber a dele.
    pub(crate) duracao: Option<f64>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmVisualizadorVideo {
    /// O Esc fecha; o Espaço toca ou pausa (nos botões, é o clique deles). As letras e o Espaço não
    /// seguem para o campo do chat, que está por baixo.
    pub fn form_key_down(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Key(tecla) = args else {
            return;
        };
        match tecla.key {
            Key::Escape => {
                ui.reply("handled", true);
                // Em tela cheia, o Esc sai dela antes (o do navegador); depois, fecha.
                match FrmVisualizadorVideo::components_of(ui, self.form.id) {
                    Some(c) if ligacao::em_tela_cheia(ui, c) => ligacao::mudar_a_tela_cheia(ui, c, false),
                    _ => ligacao::fechar_depois(ui),
                }
            }
            Key::Space => {
                ui.reply("handled", true);
                let Some(c) = FrmVisualizadorVideo::components_of(ui, self.form.id) else {
                    return;
                };
                if !tecla.repeat && !ligacao::foco_num_botao(ui, c) {
                    ligacao::tocar_ou_pausar(ui, c, self.data.duracao);
                }
            }
            Key::Char(_) => ui.reply("handled", true),
            _ => {}
        }
    }

    /// "Fechar (Esc)".
    pub fn btnFecharVideo_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ligacao::fechar_depois(ui);
    }

    /// "Abrir no programa do sistema": a cópia com o nome, terminada na extensão do vídeo.
    pub fn btnAbrirVideo_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(aberto) = &self.data.aberto {
            ligacao::abrir_no_sistema(ui, aberto);
        }
    }

    /// "Baixar vídeo": o de quem abriu.
    pub fn btnBaixarVideo_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(baixar) = &self.data.ao_baixar {
            baixar(ui);
        }
    }

    /// "Pausar"/"Reproduzir".
    pub fn btnTocarVideo_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(c) = FrmVisualizadorVideo::components_of(ui, self.form.id) {
            ligacao::tocar_ou_pausar(ui, c, self.data.duracao);
        }
    }

    /// "Silenciar"/"Ativar som".
    pub fn btnSomVideo_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(c) = FrmVisualizadorVideo::components_of(ui, self.form.id) {
            ligacao::mudar_o_som(ui, c);
        }
    }

    /// A posição: a que a pessoa mudou busca.
    pub fn trkVideo_change(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Float(pedida)) = args else {
            return;
        };
        let pedida = *pedida;
        if let Some(c) = FrmVisualizadorVideo::components_of(ui, self.form.id) {
            ligacao::mudou_a_posicao(ui, c, pedida);
        }
    }

    /// O player abriu o arquivo (a duração que ele achou vai para a barra).
    pub fn vidVideo_ready(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        // O `on_ready` vem antes de o player começar a tocar (o `play` pedido enquanto abria):
        // a barra olha depois dele.
        let (form, duracao) = (self.form.id, self.data.duracao);
        ui.poster().post(move |ui| {
            if let Some(c) = FrmVisualizadorVideo::components_of(ui, form) {
                ligacao::o_player_abriu(ui, c, duracao);
            }
        });
    }

    /// O vídeo chegou ao fim: o "Reproduzir" (o próximo toque começa do início).
    pub fn vidVideo_end(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(c) = FrmVisualizadorVideo::components_of(ui, self.form.id) {
            ligacao::atualizar_a_barra(ui, c, self.data.duracao);
        }
    }

    /// O player não abriu o arquivo (o texto dele traz o caminho: não vai ao registro).
    pub fn vidVideo_error(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        tracing::warn!("o VideoPlayer não tocou o vídeo");
        if let Some(c) = FrmVisualizadorVideo::components_of(ui, self.form.id) {
            ligacao::o_player_falhou(ui, c, &self.data.extensao);
        }
    }

    /// A barra olha o player (o tempo, a posição, o "Pausar").
    pub fn tmrVideo_timer(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(c) = FrmVisualizadorVideo::components_of(ui, self.form.id) {
            ligacao::atualizar_a_barra(ui, c, self.data.duracao);
        }
    }

    /// O clique no vídeo toca ou pausa (W `cliqueNoVideo`).
    pub fn vidVideo_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(c) = FrmVisualizadorVideo::components_of(ui, self.form.id) {
            ligacao::tocar_ou_pausar(ui, c, self.data.duracao);
        }
    }

    /// O duplo clique no vídeo entra ou sai da tela cheia (os dois cliques tocaram e pausaram).
    pub fn vidVideo_dbl_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(c) = FrmVisualizadorVideo::components_of(ui, self.form.id) {
            ligacao::alternar_a_tela_cheia(ui, c);
        }
    }

    /// "Tela cheia"/"Sair da tela cheia".
    pub fn btnTelaCheiaVideo_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(c) = FrmVisualizadorVideo::components_of(ui, self.form.id) {
            ligacao::alternar_a_tela_cheia(ui, c);
        }
    }

    /// "Velocidade": o menu.
    pub fn btnVelocidadeVideo_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(c) = FrmVisualizadorVideo::components_of(ui, self.form.id) {
            ligacao::abrir_o_menu_da_velocidade(ui, c);
        }
    }

    /// Uma velocidade do menu (o mesmo handler nos dez itens).
    pub fn mniVelocidadeVideo_click(&mut self, ui: &mut Ui, sender: ComponentId, _args: &EventArgs) {
        if let Some(c) = FrmVisualizadorVideo::components_of(ui, self.form.id) {
            ligacao::escolheu_a_velocidade(ui, c, sender);
        }
    }

    /// A barra do volume (de 0 a 200%).
    pub fn trkVolumeVideo_change(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Float(valor)) = args else {
            return;
        };
        let valor = *valor;
        if let Some(c) = FrmVisualizadorVideo::components_of(ui, self.form.id) {
            ligacao::mudou_o_volume(ui, c, valor);
        }
    }
}
