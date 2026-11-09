//! Os eventos do form frmExemplo: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A tela de exemplo da Etapa 1 (TODO 1.5): as últimas linhas do registro do app, pelo desenho
//! de toda tela (o ViewModel, a ponte e o `EstadoDaTela`: `crate::telas`). Nenhum menu do app
//! leva a ela; os testes abrem.

#[allow(unused_imports)]
use iron::prelude::*;

use crate::generated::FrmExemplo;
use crate::telas::exemplo::{EstadoDoExemplo, ExemploViewModel};
use crate::telas::{self, EstadoDaTela, Ponte};

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O ViewModel e a ponte, criados no `form_show` (o núcleo vem do `Ui`). Caem com o form.
    tela: Option<(ExemploViewModel, Ponte)>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmExemplo {
    pub fn form_show(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if self.data.tela.is_some() {
            return; // mostrar de novo não assina outra vez
        }
        let Some(nucleo) = telas::nucleo(ui) else {
            let erro = ui.tr("O app abriu sem o núcleo.");
            self.mostrar(ui, EstadoDaTela::Erro(erro));
            return;
        };
        let vm = ExemploViewModel::new(nucleo.clone());
        let mut ponte = Ponte::new(ui, self.form.id, nucleo.rt().clone());
        ponte.estado_no_form(vm.estado(), FrmExemplo::mostrar);
        vm.recarregar();
        self.data.tela = Some((vm, ponte));
    }

    /// Fechar libera o form: o `Data` cai, e com ele a ponte (as tarefas dela param).
    pub fn form_close(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ui.free(self.form.id);
    }

    pub fn btnRecarregar_click(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some((vm, _)) = &self.data.tela {
            vm.recarregar();
        }
    }

    /// O estado do ViewModel na tela (a ponte chama, na thread da tela).
    fn mostrar(&mut self, ui: &mut Ui, estado: EstadoDoExemplo) {
        let (situacao, linhas) = match estado {
            EstadoDaTela::Carregando => (ui.tr("Carregando..."), String::new()),
            EstadoDaTela::Vazio => (ui.tr("O registro está vazio."), String::new()),
            EstadoDaTela::Erro(mensagem) => (mensagem, String::new()),
            EstadoDaTela::Conteudo { dados, atualizando } => {
                let quantas = match dados.len() {
                    1 => ui.tr("1 linha"),
                    n => iron::tr_with("{0} linhas", &[&n]),
                };
                let situacao = if atualizando {
                    iron::tr_with("{0} (atualizando...)", &[&quantas])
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
