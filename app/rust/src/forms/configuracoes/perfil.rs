//! Os eventos do form frmPerfil: o código é seu. A IDE só acrescenta, no fim do `impl`, os
//! handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! O Perfil da aba Conta › Perfil das Configurações (8.7, FC-802; 8.25, FC-423). Quem embute e
//! mostra é o `telas::configuracoes::perfil::ligacao`; as regras estão em
//! `crate::telas::configuracoes::perfil`.

#[allow(unused_imports)]
use aylis::prelude::*;

use conversa_modelo::permissoes::PermissoesDeUso;

use crate::generated::FrmPerfil;
use crate::telas::configuracoes::perfil::FotoDoPerfil;
use crate::telas::configuracoes::perfil::ligacao::Tela;

/// O estado do form (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O ViewModel e a ponte, postos ao embutir. Caem com o form.
    pub(crate) tela: Option<Tela>,
    /// As permissões de uso de agora (o que a pessoa pode mudar).
    pub(crate) permissoes: PermissoesDeUso,
    /// A foto à mostra no avatar (só troca quando muda).
    pub(crate) foto: Option<FotoDoPerfil>,
    /// As trocas de senha que já limparam os campos.
    pub(crate) senhas_limpas: u32,
}

/// O Enter (sem repetição) num campo.
fn e_o_enter(args: &EventArgs) -> bool {
    matches!(args, EventArgs::Key(tecla) if tecla.key == Key::Enter && !tecla.repeat)
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmPerfil {
    /// "Alterar foto": a caixa do sistema, só com as imagens que o Conversa lê.
    pub fn btnAlterarFoto_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        aylis::controls::OpenDialog::execute(ui, self.dlgFotoPerfil.id);
    }

    /// A imagem escolhida: recortada, enviada e posta no perfil.
    pub fn dlgFotoPerfil_select(&mut self, _ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        if let (EventArgs::Text(caminho), Some(tela)) = (args, &self.data.tela) {
            tela.vm.trocar_foto(caminho.into());
        }
    }

    /// "Remover": o perfil fica sem a foto.
    pub fn btnRemoverFoto_click(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(tela) = &self.data.tela {
            tela.vm.remover_foto();
        }
    }

    /// "Salvar dados".
    pub fn btnSalvarDados_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.salvar_os_dados(ui);
    }

    /// O Enter no nome ou no e-mail é o "Salvar dados" (o `submit` do formulário do web).
    pub fn edtDadosPerfil_key_down(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        if e_o_enter(args) {
            self.salvar_os_dados(ui);
            ui.reply("handled", true);
        }
    }

    /// "Salvar senha".
    pub fn btnSalvarSenha_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.salvar_a_senha(ui);
    }

    /// O Enter num dos três campos da senha é o "Salvar senha".
    pub fn edtSenhaPerfil_key_down(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        if e_o_enter(args) {
            self.salvar_a_senha(ui);
            ui.reply("handled", true);
        }
    }
}
