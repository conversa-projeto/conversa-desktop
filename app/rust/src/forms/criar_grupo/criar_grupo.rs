//! Os eventos do form frmCriarGrupo: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! O "Criar grupo" (2.13, FC-211, CON-07). Quem abre é o `telas::criar_grupo::ligacao::abrir`
//! (o "Novo grupo" da lista); as regras estão em `crate::telas::criar_grupo`. O "Cancelar" fecha
//! pelo `modal_result`, e aqui fica o Esc.

#[allow(unused_imports)]
use aylis::prelude::*;

use aylis::controls::VirtualList;

use crate::generated::FrmCriarGrupo;
use crate::telas::criar_grupo::ContatoParaMarcar;
use crate::telas::criar_grupo::ligacao::{self, Tela};

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O ViewModel e a ponte, postos pelo `abrir`. Caem com o form.
    pub(crate) tela: Option<Tela>,
    /// Os contatos à mostra, na ordem da lista (o `on_bind` preenche a linha `i` com o `i`).
    pub(crate) contatos: Vec<ContatoParaMarcar>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmCriarGrupo {
    /// `on_key_down` (com `key_preview`, o form recebe antes dos campos): o Esc cancela, como o
    /// web; com o seletor de emoji aberto, o Esc só fecha o seletor (o `close` do seletor do web).
    pub fn form_key_down(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) -> Result<(), String> {
        if let EventArgs::Key(tecla) = args
            && tecla.key == Key::Escape
        {
            match &self.data.tela {
                Some(tela) if tela.vm.formulario().escolhendo_emoji => tela.vm.alternar_emoji(),
                _ => ui.set_modal_result(self.form.id, ModalResult::Cancel),
            }
        }
        Ok(())
    }

    /// "Imagem" (2.23, FC-217): o diálogo do sistema, só com as imagens que o Conversa lê.
    pub fn btnImagem_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        aylis::controls::OpenDialog::execute(ui, self.dlgImagem.id);
    }

    /// A imagem escolhida: a prévia no avatar; ela sobe ao criar.
    pub fn dlgImagem_select(&mut self, _ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        if let (EventArgs::Text(caminho), Some(tela)) = (args, &self.data.tela) {
            tela.vm.escolher_imagem(caminho.into());
        }
    }

    /// "Emoji": abre ou fecha o seletor (2.23).
    pub fn btnEmoji_click(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(tela) = &self.data.tela {
            tela.vm.alternar_emoji();
        }
    }

    /// "Remover": volta a inicial do nome.
    pub fn btnRemoverAvatar_click(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(tela) = &self.data.tela {
            tela.vm.remover_avatar();
        }
    }

    /// O emoji escolhido no seletor: entra nos "Recentes"; a bandeira não vale (7.28, IR-13).
    pub fn pkrEmoji_select(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        if let (EventArgs::Text(emoji), Some(tela)) = (args, &self.data.tela)
            && crate::componentes::seletor_de_emojis::usou(ui, self.pkrEmoji, emoji)
        {
            tela.vm.escolher_emoji(emoji);
        }
    }

    /// O "Nome do grupo" mudou.
    pub fn edtNome_change(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let nome = self.edtNome.text(ui);
        if let Some(tela) = &self.data.tela {
            tela.vm.alterar_nome(&nome);
        }
    }

    /// O "Filtrar contatos" mudou: a lista filtra a cada letra.
    pub fn edtFiltro_change(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let termo = self.edtFiltro.text(ui);
        if let Some(tela) = &self.data.tela {
            tela.vm.alterar_termo(&termo);
        }
    }

    /// "Criar" (ou "Tentar de novo", com o grupo criado sem todos).
    pub fn btnCriar_click(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(tela) = &self.data.tela {
            tela.vm.criar();
        }
    }

    /// A lista pôs a linha `i` à vista (ou a reaproveitou para ela).
    pub fn lstMembros_bind(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(indice)) = args else {
            return;
        };
        let Ok(indice) = usize::try_from(*indice) else {
            return;
        };
        let (Some(contato), Some(linha)) = (
            self.data.contatos.get(indice),
            VirtualList::item(ui, self.lstMembros.id, indice),
        ) else {
            return;
        };
        ligacao::preencher(ui, self.form.id, linha, contato);
    }
}
