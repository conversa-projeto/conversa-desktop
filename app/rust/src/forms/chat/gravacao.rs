//! Os eventos do form frmGravacao: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A barra da gravação de voz (4.9, FC-406, ANX-11; W `BarraGravacao.vue`), no lugar do campo do
//! chat enquanto a gravação está aberta. As regras estão em `crate::telas::chat::gravacao`, e o que
//! mexe nos componentes, em `crate::telas::chat::barra_de_gravacao`.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmGravacao;
use crate::telas::chat::barra_de_gravacao;
use crate::telas::chat::gravacao::ControleGravacao;

/// O estado do form: cada chat aberto tem a sua barra (`self.data`).
#[derive(Default)]
pub struct Data {
    /// A gravação da conversa, posta quando o chat abre. Cai com o form (o microfone fecha).
    pub(crate) controle: Option<ControleGravacao>,
    /// O `ui.time()` de quando o "Gravar áudio" foi apertado, enquanto ele segue apertado (a regra
    /// dos 300 ms).
    pub(crate) segurando: Option<f64>,
    /// A largura e a altura do "Gravar áudio" no apertar: sair delas segurando trava a barra.
    pub(crate) tamanho_do_botao: (f32, f32),
    /// O ponto vermelho está pulsando.
    pub(crate) pulsando: bool,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmGravacao {
    /// "Descartar": nada vai, e o campo volta.
    pub fn btnDescartarGravacao_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        barra_de_gravacao::descartar(ui, self);
    }

    /// "Ouvir gravação" / "Parar preview" (pausada).
    pub fn btnOuvirGravacao_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        barra_de_gravacao::ouvir(ui, self);
    }

    /// "Pausar gravação" / "Continuar gravação".
    pub fn btnPausarGravacao_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        barra_de_gravacao::pausar_ou_continuar(ui, self);
    }

    /// "Enviar áudio".
    pub fn btnEnviarGravacao_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        barra_de_gravacao::enviar(ui, self);
    }

    /// A onda clicada (pausada): a prévia vai até o ponto.
    pub fn wavGravacao_seek(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        if let EventArgs::Value(PropValue::Float(segundos)) = args {
            barra_de_gravacao::buscar(ui, self, *segundos);
        }
    }

    /// O tique da barra (100 ms): o tempo, o nível do microfone e a prévia.
    pub fn tmrGravacao_timer(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        barra_de_gravacao::tique(ui, self);
    }
}
