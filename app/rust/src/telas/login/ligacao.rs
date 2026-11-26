//! O login no form (`forms/login/login.json`): embutir o `frmLogin` na janela principal e mostrar
//! nele o estado e os eventos do [`super::LoginViewModel`]. Os handlers ficam no
//! `src/forms/login.rs` (o arquivo que a IDE liga ao form).

use aylis::prelude::*;
use conversa_dados::Nucleo;

use super::{EstadoDoLogin, EventoDoLogin, LoginViewModel};
use crate::generated::{FrmLogin, FrmLoginComponents};
use crate::mensagens;
use crate::telas::Ponte;

/// Põe um `frmLogin` dentro de `pai`, ocupando tudo, com o ViewModel e a ponte no `Data` dele. O
/// foco vai ao usuário ou, com o último login já no campo, à senha. Com `conta_criada` (o login
/// da conta que o cadastro acabou de criar, 2.5), ele vai no campo, com o aviso de sucesso.
pub fn embutir(
    ui: &mut Ui,
    pai: ComponentId,
    nucleo: &Nucleo,
    conta_criada: Option<&str>,
) -> Result<FrmLoginComponents, aylis::Error> {
    let c = FrmLogin::create_in(ui, pai)?;
    c.form.set_align(ui, aylis::prelude::Align::Client);
    let vm = LoginViewModel::new(nucleo.clone());
    if let Some(usuario) = conta_criada {
        vm.veio_do_cadastro(usuario);
    }
    let usuario = vm.estado().borrow().usuario.clone();
    let foco = if usuario.is_empty() {
        c.edtUsuario.id
    } else {
        c.edtSenha.id
    };
    c.edtUsuario.set_text(ui, usuario);
    let mut ponte = Ponte::new(ui, c.form.id, nucleo.rt().clone());
    ponte.estado_no_form(vm.estado(), FrmLogin::mostrar);
    ponte.eventos_no_form(vm.eventos(), FrmLogin::ao_evento);
    ui.with_form::<FrmLogin>(c.form.id, move |frm, _| frm.data.tela = Some((vm, ponte)));
    ui.set_focus(foco);
    Ok(c)
}

/// O servidor mudou (o assistente salvou): o login aberto em `login` mostra o novo.
pub fn atualizar_servidor(ui: &mut Ui, login: ComponentId) {
    ui.with_form::<FrmLogin>(login, |frm, _| {
        if let Some((vm, _)) = &frm.data.tela {
            vm.atualizar_servidor();
        }
    });
}

impl FrmLogin {
    /// O estado do ViewModel na tela (a ponte chama, na thread da tela).
    pub(crate) fn mostrar(&mut self, ui: &mut Ui, estado: EstadoDoLogin) {
        let livre = !estado.entrando;
        self.edtUsuario.set_enabled(ui, livre);
        self.edtSenha.set_enabled(ui, livre);
        self.btnEntrar.set_enabled(ui, livre);
        self.btnTrocarServidor.set_enabled(ui, livre);
        self.btnCriarConta.set_visible(ui, estado.cadastro_aberto);
        self.btnCriarConta.set_enabled(ui, livre);
        self.pnlSucesso.set_visible(ui, estado.conta_criada);
        let entrar = if estado.entrando {
            ui.tr("Entrando...")
        } else {
            ui.tr("Entrar")
        };
        self.btnEntrar.set_text(ui, entrar);

        match &estado.erro {
            Some(erro) => {
                self.lblErro
                    .set_text(ui, mensagens::erro_do_login(erro, &estado.servidor));
                self.pnlErro.set_visible(ui, true);
            }
            None => {
                self.lblErro.set_text(ui, "");
                self.pnlErro.set_visible(ui, false);
            }
        }

        let servidor = if estado.servidor.is_empty() {
            String::new()
        } else {
            aylis::tr_with("Servidor: {0}", &[&estado.servidor])
        };
        self.lblServidor.set_text(ui, servidor);
    }

    /// Entrou: a janela mostra a conta, e o login cai, com o campo da senha (limpá-lo antes
    /// dispararia o `on_change` dele com o form ocupado).
    pub(crate) fn ao_evento(&mut self, ui: &mut Ui, evento: EventoDoLogin) {
        match evento {
            EventoDoLogin::Entrou => crate::telas::principal::ligacao::mostrar_conta(ui),
        }
    }
}
