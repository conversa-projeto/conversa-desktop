//! Os eventos do form frmCadastro: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! O cadastro (TODO 2.5, FC-203, AUT-02), embutido na janela principal no lugar do login pelo
//! "Criar conta": o cartão do web (`RegisterForm.vue`: o logo, "Conversa", "Crie sua conta", o
//! nome, o usuário, o e-mail, a senha, o erro e o "Cadastrar") com a ajuda da senha e o "Já tem
//! conta? Entrar" do Kotlin. Quem embute é o `telas::principal::ligacao::mostrar_cadastro`; o
//! resto da tela está em `crate::telas::cadastro`.
//!
//! A senha só sai do campo no "Cadastrar", direto para o ViewModel, que a passa ao núcleo.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmCadastro;
use crate::telas::Ponte;
use crate::telas::cadastro::CadastroViewModel;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O ViewModel e a ponte, postos pelo `embutir`. Caem com o form.
    pub(crate) tela: Option<(CadastroViewModel, Ponte)>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmCadastro {
    pub fn edtNome_change(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let texto = self.edtNome.text(ui);
        if let Some((vm, _)) = &self.data.tela {
            vm.alterar_nome(&texto);
        }
    }

    pub fn edtUsuario_change(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let texto = self.edtUsuario.text(ui);
        if let Some((vm, _)) = &self.data.tela {
            vm.alterar_usuario(&texto);
        }
    }

    pub fn edtEmail_change(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let texto = self.edtEmail.text(ui);
        if let Some((vm, _)) = &self.data.tela {
            vm.alterar_email(&texto);
        }
    }

    pub fn edtSenha_change(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some((vm, _)) = &self.data.tela {
            vm.alterar_senha();
        }
    }

    /// O Enter nos campos: passa ao próximo; na senha, cadastra.
    pub fn edtCampo_key_down(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) -> Result<(), String> {
        if let EventArgs::Key(tecla) = args
            && tecla.key == Key::Enter
        {
            let campos = [self.edtNome.id, self.edtUsuario.id, self.edtEmail.id, self.edtSenha.id];
            match campos.iter().position(|&c| c == sender) {
                Some(i) if i + 1 < campos.len() => {
                    ui.set_focus(campos[i + 1]);
                }
                _ => self.cadastrar(ui),
            }
        }
        Ok(())
    }

    pub fn btnCadastrar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.cadastrar(ui);
    }

    /// "Já tem conta? Entrar": o login no lugar do cadastro.
    pub fn btnJaTenhoConta_click(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some((vm, _)) = &self.data.tela {
            vm.voltar();
        }
    }

    /// Lê a senha do campo e a entrega ao ViewModel (o campo continua com ela até a conta sair).
    fn cadastrar(&mut self, ui: &mut Ui) {
        let senha = self.edtSenha.text(ui);
        if let Some((vm, _)) = &self.data.tela {
            vm.cadastrar(senha);
        }
    }
}
