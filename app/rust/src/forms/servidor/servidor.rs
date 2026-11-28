//! Os eventos do form frmServidor: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! O assistente do servidor (TODO 1.13, FC-105, DSK-01): na primeira execução, a pessoa informa o
//! endereço do servidor, testa e salva. Quem abre é o `abrir_assistente` (o `frmPrincipal`,
//! quando não há servidor salvo). O resto da tela está em `crate::telas::servidor`: o ViewModel e,
//! no `ligacao` dela, o que mexe nos componentes. A aba "Servidor" das Configurações (FC-804,
//! Etapa 8) usa o mesmo ViewModel.

use aylis::prelude::handles::ColorRef;
#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmServidor;
use crate::telas::servidor::ServidorViewModel;
use crate::telas::{self, Ponte};

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O ViewModel e a ponte, criados no `form_show` (o núcleo vem do `Ui`). Caem com o form.
    tela: Option<(ServidorViewModel, Ponte)>,
}

impl FrmServidor {
    /// O ViewModel desta janela, se o `form_show` já o criou (a resposta das perguntas do
    /// certificado, no `crate::telas::servidor::ligacao`).
    pub(crate) fn vm(&self) -> Option<&ServidorViewModel> {
        self.data.tela.as_ref().map(|(vm, _)| vm)
    }
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmServidor {
    pub fn form_show(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if self.data.tela.is_some() {
            return; // mostrar de novo não assina outra vez
        }
        let Some(nucleo) = telas::nucleo(ui) else {
            let erro = ui.tr("O app abriu sem o núcleo.");
            self.lblAviso.set_text(ui, erro);
            self.lblAviso.set_color(ui, ColorRef::token("erro"));
            return;
        };
        let vm = ServidorViewModel::new(nucleo.clone());
        // O campo começa com o servidor salvo, se houver.
        let inicial = vm.estado().borrow().endereco.clone();
        self.edtEndereco.set_text(ui, inicial);
        let mut ponte = Ponte::new(ui, self.form.id, nucleo.rt().clone());
        ponte.estado_no_form(vm.estado(), FrmServidor::mostrar);
        ponte.eventos_no_form(vm.eventos(), FrmServidor::ao_evento);
        self.data.tela = Some((vm, ponte));
        ui.set_focus(self.edtEndereco.id);
    }

    /// `on_key_down` (com `key_preview`, o form recebe antes do campo): o Esc fecha sem salvar.
    pub fn form_key_down(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) -> Result<(), String> {
        if let EventArgs::Key(tecla) = args
            && tecla.key == Key::Escape
        {
            ui.set_modal_result(self.form.id, ModalResult::Cancel);
        }
        Ok(())
    }

    pub fn edtEndereco_change(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let texto = self.edtEndereco.text(ui);
        if let Some((vm, _)) = &self.data.tela {
            vm.alterar_endereco(&texto);
        }
    }

    /// O Enter no campo salva (que testa antes).
    pub fn edtEndereco_key_down(&mut self, _ui: &mut Ui, _sender: ComponentId, args: &EventArgs) -> Result<(), String> {
        if let EventArgs::Key(tecla) = args
            && tecla.key == Key::Enter
            && let Some((vm, _)) = &self.data.tela
        {
            vm.salvar();
        }
        Ok(())
    }

    pub fn btnSalvar_click(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some((vm, _)) = &self.data.tela {
            vm.salvar();
        }
    }

    pub fn btnTestar_click(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some((vm, _)) = &self.data.tela {
            vm.testar();
        }
    }
}
