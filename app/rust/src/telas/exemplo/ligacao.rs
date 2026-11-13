//! A tela de exemplo no form (`forms/exemplo/exemplo.json`): mostrar no `frmExemplo` o estado do
//! [`super::ExemploViewModel`]. Os handlers ficam no `src/forms/exemplo.rs` (o arquivo que a IDE
//! liga ao form).

use aylis::prelude::*;

use super::EstadoDoExemplo;
use crate::generated::FrmExemplo;
use crate::telas::EstadoDaTela;

impl FrmExemplo {
    /// O estado do ViewModel na tela (a ponte chama, na thread da tela).
    pub(crate) fn mostrar(&mut self, ui: &mut Ui, estado: EstadoDoExemplo) {
        let (situacao, linhas) = match estado {
            EstadoDaTela::Carregando => (ui.tr("Carregando..."), String::new()),
            EstadoDaTela::Vazio => (ui.tr("O registro está vazio."), String::new()),
            EstadoDaTela::Erro(mensagem) => (mensagem, String::new()),
            EstadoDaTela::Conteudo { dados, atualizando } => {
                let quantas = match dados.len() {
                    1 => ui.tr("1 linha"),
                    n => aylis::tr_with("{0} linhas", &[&n]),
                };
                let situacao = if atualizando {
                    aylis::tr_with("{0} (atualizando...)", &[&quantas])
                } else {
                    quantas
                };
                (situacao, dados.join("\n"))
            }
        };
        self.lblEstado.set_text(ui, situacao);
        self.memLinhas.set_text(ui, linhas);
    }
}
