//! Os eventos do form frmServidor: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! O assistente do servidor (TODO 1.13, FC-105, DSK-01): na primeira execução, a pessoa informa o
//! endereço do servidor, testa e salva. Quem abre é o [`abrir_assistente`] (o `frmPrincipal`,
//! quando não há servidor salvo); o ViewModel está em `crate::telas::servidor`. A aba "Servidor"
//! das Configurações (FC-804, Etapa 8) usa o mesmo ViewModel.

#[allow(unused_imports)]
use iron::prelude::*;

use crate::generated::FrmServidor;
use crate::mensagens;
use crate::telas::servidor::{EstadoDoServidor, EventoDoServidor, ServidorViewModel};
use crate::telas::{self, Ponte};

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O ViewModel e a ponte, criados no `form_show` (o núcleo vem do `Ui`). Caem com o form.
    tela: Option<(ServidorViewModel, Ponte)>,
}

/// Abre o assistente, modal. `ao_fechar(ui, salvo)` roda quando ele fecha: `salvo` se o endereço
/// foi gravado; fechar pelo X ou pelo Esc é `false`.
pub fn abrir_assistente(
    ui: &mut Ui,
    ao_fechar: impl FnOnce(&mut Ui, bool) + 'static,
) -> Result<ComponentId, iron::Error> {
    let form = ui.create_form_instance("frmServidor")?;
    ui.show_modal(form, move |ui, resultado| {
        // Liberar o form derruba o `Data` e, com ele, a ponte.
        ui.free(form);
        ao_fechar(ui, resultado == ModalResult::Ok);
    })?;
    Ok(form)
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
            self.lblAviso.set_color(ui, "erro");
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

    /// O estado do ViewModel na tela (a ponte chama, na thread da tela).
    fn mostrar(&mut self, ui: &mut Ui, estado: EstadoDoServidor) {
        let normalizado = match &estado.normalizado {
            Some(base) => iron::tr_with("Será usado: {0}", &[base]),
            None => String::new(),
        };
        self.lblNormalizado.set_text(ui, normalizado);

        let livre = !estado.ocupado();
        self.edtEndereco.set_enabled(ui, livre);
        self.btnTestar.set_enabled(ui, livre);
        self.btnSalvar.set_enabled(ui, livre);
        let testar = if estado.testando {
            ui.tr("Testando...")
        } else {
            ui.tr("Testar conexão")
        };
        self.btnTestar.set_text(ui, testar);
        let salvar = if estado.salvando {
            ui.tr("Salvando...")
        } else {
            ui.tr("Salvar")
        };
        self.btnSalvar.set_text(ui, salvar);

        let (aviso, erro) = match &estado.aviso {
            Some(aviso) => mensagens::aviso_do_servidor(aviso),
            None => (String::new(), false),
        };
        self.lblAviso.set_text(ui, aviso);
        self.lblAviso
            .set_color(ui, if erro { "erro" } else { "texto_primario" });
    }

    /// Salvo: o assistente fecha. Trocar de servidor com uma conta aberta é o "Sair da conta"
    /// (TODO 2.4); no primeiro uso não há conta.
    fn ao_evento(&mut self, ui: &mut Ui, evento: EventoDoServidor) {
        match evento {
            EventoDoServidor::Salvo(_) => ui.set_modal_result(self.form.id, ModalResult::Ok),
        }
    }
}
