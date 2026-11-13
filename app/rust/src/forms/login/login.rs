//! Os eventos do form frmLogin: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! O login (TODO 2.2, FC-200, AUT-01), embutido na janela principal enquanto não há sessão: o
//! cartão do web (`LoginForm.vue`: o logo, "Conversa", o usuário, a senha, o erro e o "Entrar") com
//! o servidor atual e o "Trocar" do Kotlin. Quem embute é o `telas::login::ligacao::embutir` (o
//! `frmPrincipal`, sem sessão guardada); o resto da tela está em `crate::telas::login`.
//!
//! A senha só sai do campo no "Entrar", direto para o ViewModel, que a passa ao núcleo. O "Criar
//! conta" leva ao cadastro (2.5, `crate::telas::cadastro`).

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmLogin;
use crate::telas::login::{LoginViewModel, ligacao};
use crate::telas::servidor::ligacao::abrir_assistente;
use crate::telas::{self, Ponte};

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O ViewModel e a ponte, postos pelo `embutir`. Caem com o form.
    pub(crate) tela: Option<(LoginViewModel, Ponte)>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmLogin {
    pub fn edtUsuario_change(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let texto = self.edtUsuario.text(ui);
        if let Some((vm, _)) = &self.data.tela {
            vm.alterar_usuario(&texto);
        }
    }

    pub fn edtSenha_change(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some((vm, _)) = &self.data.tela {
            vm.alterar_senha();
        }
    }

    /// O Enter nos campos: no usuário, com a senha em branco, passa à senha; senão, entra.
    pub fn edtCampo_key_down(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) -> Result<(), String> {
        if let EventArgs::Key(tecla) = args
            && tecla.key == Key::Enter
        {
            if sender == self.edtUsuario.id && self.edtSenha.text(ui).is_empty() {
                ui.set_focus(self.edtSenha.id);
            } else {
                self.entrar(ui);
            }
        }
        Ok(())
    }

    pub fn btnEntrar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.entrar(ui);
    }

    /// "Não tem conta? Criar conta" (2.5): o cadastro no lugar do login.
    pub fn btnCriarConta_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(nucleo) = telas::nucleo(ui) {
            telas::principal::ligacao::mostrar_cadastro(ui, &nucleo);
        }
    }

    /// "Trocar": o assistente do servidor, com o atual no campo. Salvo, o login mostra o novo.
    pub fn btnTrocarServidor_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let login = self.form.id;
        let aberto = abrir_assistente(ui, move |ui, salvo| {
            if salvo {
                ligacao::atualizar_servidor(ui, login);
            }
        });
        if let Err(erro) = aberto {
            tracing::error!(%erro, "o assistente do servidor não abriu");
        }
    }

    /// Lê a senha do campo e a entrega ao ViewModel (o campo continua com ela até entrar).
    fn entrar(&mut self, ui: &mut Ui) {
        let senha = self.edtSenha.text(ui);
        if let Some((vm, _)) = &self.data.tela {
            vm.entrar(senha);
        }
    }
}
