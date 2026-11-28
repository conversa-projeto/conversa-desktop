//! Os eventos do form frmDadosDoGrupo: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! O painel "Dados do grupo" (2.14, FC-212, CON-08), à direita da janela. Quem abre e fecha é o
//! `telas::dados_do_grupo::ligacao` (o "Dados do grupo" do menu da linha, até o cabeçalho do chat
//! da Etapa 3); as regras estão em `crate::telas::dados_do_grupo`.

#[allow(unused_imports)]
use aylis::prelude::*;

use aylis::controls::VirtualList;

use crate::generated::FrmDadosDoGrupo;
use crate::telas::dados_do_grupo::ligacao::{self, Tela};
use crate::telas::dados_do_grupo::{CandidatoNaTela, MembroNaTela};

/// O estado do form: cada painel aberto tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O ViewModel e a ponte, postos pelo `abrir`. Caem com o form.
    pub(crate) tela: Option<Tela>,
    /// Os participantes à mostra, na ordem da lista (o `on_bind` preenche a linha `i` com o `i`).
    pub(crate) membros: Vec<MembroNaTela>,
    /// Os contatos do "Adicionar pessoas", do mesmo jeito.
    pub(crate) candidatos: Vec<CandidatoNaTela>,
    /// Alguém entrando: o clique nos outros não faz nada.
    pub(crate) adicionando: bool,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmDadosDoGrupo {
    /// O X, e o Esc que ninguém usou (o X é o `cancel_button` do form; 3.19): o painel fecha,
    /// depois do clique (não se libera o form no meio do handler dele), e o foco vai para o campo
    /// de mensagem do chat aberto.
    pub fn btnFechar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ui.poster().post(|ui| {
            ligacao::fechar(ui);
            crate::telas::chat::ligacao::focar_o_campo(ui);
        });
    }

    /// O nome mudou: o "Renomear" acompanha.
    pub fn edtNome_change(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let nome = self.edtNome.text(ui);
        if let Some(tela) = &self.data.tela {
            tela.vm.alterar_nome(&nome);
        }
    }

    /// O Enter no nome é o "Renomear" (o web só tem o botão; no desktop, o Enter confirma o
    /// campo).
    pub fn edtNome_key_down(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        if let EventArgs::Key(tecla) = args
            && tecla.key == Key::Enter
            && !tecla.repeat
        {
            if let Some(tela) = &self.data.tela {
                tela.vm.renomear();
            }
            ui.reply("handled", true);
        }
    }

    /// "Renomear".
    pub fn btnRenomear_click(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(tela) = &self.data.tela {
            tela.vm.renomear();
        }
    }

    /// "Imagem" (2.23, FC-217): o diálogo do sistema, só com as imagens que o Conversa lê.
    pub fn btnImagem_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(c) = FrmDadosDoGrupo::components_of(ui, self.form.id) {
            aylis::controls::OpenDialog::execute(ui, c.dlgImagem.id);
        }
    }

    /// A imagem escolhida: recortada e enviada, ela vai ao grupo.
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

    /// "Remover": tira a imagem e o emoji do grupo.
    pub fn btnRemoverAvatar_click(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(tela) = &self.data.tela {
            tela.vm.remover_avatar();
        }
    }

    /// O emoji escolhido no seletor: vai ao servidor na hora e entra nos "Recentes"; a bandeira
    /// não vale (7.28, IR-13).
    pub fn pkrEmoji_select(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        if let (EventArgs::Text(emoji), Some(tela)) = (args, &self.data.tela)
            && crate::componentes::seletor_de_emojis::usou(ui, self.pkrEmoji, emoji)
        {
            tela.vm.escolher_emoji(emoji);
        }
    }

    /// "Adicionar pessoas": abre ou fecha a lista dos contatos, com a busca vazia e o foco nela.
    pub fn btnAdicionar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let (Some(c), Some(tela)) = (FrmDadosDoGrupo::components_of(ui, self.form.id), &self.data.tela) {
            ligacao::alternar_adicionar(ui, &c, &tela.vm);
        }
    }

    /// A busca do "Adicionar pessoas" mudou: a lista filtra a cada letra.
    pub fn edtBuscaContato_change(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let termo = self.edtBuscaContato.text(ui);
        if let Some(tela) = &self.data.tela {
            tela.vm.alterar_termo(&termo);
        }
    }

    /// "Sair do grupo": a confirmação, e só então o pedido.
    pub fn btnSairDoGrupo_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) -> Result<(), String> {
        ligacao::confirmar_a_saida(ui, self.form.id).map_err(|erro| erro.to_string())
    }

    /// "Ver anexos" (8.15, a parte "Anexos do grupo" da 2.14): a seção Anexos, já escolhida neste
    /// grupo. Depois do clique: a troca de seção mexe na janela inteira.
    pub fn btnVerAnexos_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let Some((c, conversa_id)) = ligacao::aberto(ui) else {
            return;
        };
        if c.form.id != self.form.id {
            return;
        }
        ui.poster()
            .post(move |ui| crate::telas::anexos::ligacao::mostrar_da_conversa(ui, conversa_id));
    }

    /// A lista dos participantes pôs a linha `i` à vista (ou a reaproveitou para ela).
    pub fn lstMembros_bind(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(indice)) = args else {
            return;
        };
        let Ok(indice) = usize::try_from(*indice) else {
            return;
        };
        let (Some(membro), Some(linha)) = (
            self.data.membros.get(indice),
            VirtualList::item(ui, self.lstMembros.id, indice),
        ) else {
            return;
        };
        ligacao::preencher_participante(ui, self.form.id, linha, membro);
    }

    /// A lista do "Adicionar pessoas" pôs a linha `i` à vista.
    pub fn lstCandidatos_bind(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(indice)) = args else {
            return;
        };
        let Ok(indice) = usize::try_from(*indice) else {
            return;
        };
        let (Some(candidato), Some(linha)) = (
            self.data.candidatos.get(indice),
            VirtualList::item(ui, self.lstCandidatos.id, indice),
        ) else {
            return;
        };
        ligacao::preencher_candidato(ui, self.form.id, linha, candidato);
    }
}
