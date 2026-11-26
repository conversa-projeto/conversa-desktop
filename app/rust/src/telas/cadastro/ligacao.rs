//! O cadastro no form (`forms/cadastro/cadastro.json`): embutir o `frmCadastro` na janela
//! principal, no lugar do login, e mostrar nele o estado e os eventos do
//! [`super::CadastroViewModel`]. Os handlers ficam no `src/forms/cadastro.rs` (o arquivo que a IDE
//! liga ao form).

use aylis::prelude::*;
use conversa_dados::Nucleo;

use super::{CadastroViewModel, EstadoDoCadastro, EventoDoCadastro};
use crate::generated::{FrmCadastro, FrmCadastroComponents};
use crate::mensagens;
use crate::telas::Ponte;
use crate::telas::principal::ligacao::voltar_ao_login;

/// Põe um `frmCadastro` dentro de `pai`, ocupando tudo, com o ViewModel e a ponte no `Data` dele,
/// e o foco no nome.
pub fn embutir(ui: &mut Ui, pai: ComponentId, nucleo: &Nucleo) -> Result<FrmCadastroComponents, aylis::Error> {
    let c = FrmCadastro::create_in(ui, pai)?;
    c.form.set_align(ui, aylis::prelude::Align::Client);
    let vm = CadastroViewModel::new(nucleo.clone());
    let mut ponte = Ponte::new(ui, c.form.id, nucleo.rt().clone());
    ponte.estado_no_form(vm.estado(), FrmCadastro::mostrar);
    ponte.eventos_no_form(vm.eventos(), FrmCadastro::ao_evento);
    ui.with_form::<FrmCadastro>(c.form.id, move |frm, _| frm.data.tela = Some((vm, ponte)));
    ui.set_focus(c.edtNome.id);
    Ok(c)
}

impl FrmCadastro {
    /// O estado do ViewModel na tela (a ponte chama, na thread da tela).
    pub(crate) fn mostrar(&mut self, ui: &mut Ui, estado: EstadoDoCadastro) {
        let livre = !estado.cadastrando;
        for campo in [self.edtNome, self.edtUsuario, self.edtEmail, self.edtSenha] {
            campo.set_enabled(ui, livre);
        }
        self.btnCadastrar.set_enabled(ui, livre);
        self.btnJaTenhoConta.set_enabled(ui, livre);
        let cadastrar = if estado.cadastrando {
            ui.tr("Cadastrando...")
        } else {
            ui.tr("Cadastrar")
        };
        self.btnCadastrar.set_text(ui, cadastrar);

        match &estado.erro {
            Some(erro) => {
                self.lblErro
                    .set_text(ui, mensagens::erro_do_cadastro(erro, &estado.servidor));
                self.pnlErro.set_visible(ui, true);
            }
            None => {
                self.lblErro.set_text(ui, "");
                self.pnlErro.set_visible(ui, false);
            }
        }
    }

    /// A conta criada (com o usuário dela) ou o "Já tem conta? Entrar": o login no lugar do
    /// cadastro, que cai com o ViewModel e a ponte.
    pub(crate) fn ao_evento(&mut self, ui: &mut Ui, evento: EventoDoCadastro) {
        let Some(nucleo) = crate::telas::nucleo(ui) else {
            return;
        };
        match evento {
            EventoDoCadastro::Criada { usuario } => voltar_ao_login(ui, &nucleo, Some(&usuario)),
            EventoDoCadastro::Voltar => voltar_ao_login(ui, &nucleo, None),
        }
    }
}
