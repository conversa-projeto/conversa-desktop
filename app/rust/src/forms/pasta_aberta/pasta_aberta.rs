//! Os eventos do form frmPastaAberta: o código é seu. A IDE só acrescenta, no fim do `impl`, os
//! handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A pasta aberta (3.22, FC-318, MSG-24), por cima das mensagens e do campo do chat. Quem abre e
//! fecha é o `telas::pasta_aberta::ligacao` (a pasta do painel e a bolinha da bolha); as regras
//! estão em `crate::telas::pasta_aberta`.

#[allow(unused_imports)]
use aylis::prelude::*;

use std::sync::Arc;

use conversa_modelo::mensagem::Mensagem;

use crate::generated::FrmPastaAberta;
use crate::telas::pasta_aberta::ligacao::{self, Tela};

/// O estado do form (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O ViewModel e a ponte, postos pelo `abrir`. Caem com o form.
    pub(crate) tela: Option<Tela>,
    /// As mensagens à mostra, na ordem da lista (o `on_bind` preenche a linha `i` com a `i`).
    pub(crate) mensagens: Arc<Vec<Mensagem>>,
    /// As selecionadas (a linha com o fundo da seleção).
    pub(crate) selecionadas: Vec<i64>,
    /// A conta da sessão (as minhas ficam à direita).
    pub(crate) eu: i64,
    /// A mensagem do menu aberto (o `on_popup` põe; os itens usam).
    pub(crate) menu: Option<i64>,
    /// A largura das linhas quando as bolhas foram preenchidas (a da bolha é calculada nela).
    pub(crate) largura_das_linhas: f32,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmPastaAberta {
    /// O Esc: com seleção, limpa a seleção; sem, volta ao chat. As letras não seguem para o campo
    /// do chat, que está por baixo (o `levar_a_tecla_ao_campo` da janela). O resto vai depois do
    /// handler (IR-46).
    pub fn form_key_down(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Key(tecla) = args else {
            return;
        };
        match tecla.key {
            Key::Escape => {
                ui.reply("handled", true);
                if self.data.selecionadas.is_empty() {
                    ligacao::voltar_ao_chat(ui);
                } else if let Some(tela) = &self.data.tela {
                    tela.vm.limpar_selecao();
                }
            }
            Key::Char(_) | Key::Space => ui.reply("handled", true),
            _ => {}
        }
    }

    /// "Voltar ao chat": a pasta fecha, e o foco volta ao campo de mensagem.
    pub fn btnVoltarAoChat_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ligacao::voltar_ao_chat(ui);
    }

    /// O × da pílula: a seleção sai.
    pub fn btnLimparSelecao_click(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(tela) = &self.data.tela {
            tela.vm.limpar_selecao();
        }
    }

    /// "Tirar da pasta" da pílula: as selecionadas saem de uma vez.
    pub fn btnTirarSelecionadas_click(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(tela) = &self.data.tela {
            tela.vm.tirar(None);
        }
    }

    /// A lista pôs a linha `i` à vista (ou a reaproveitou para ela).
    pub fn lstPasta_bind(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(indice)) = args else {
            return;
        };
        let Ok(indice) = usize::try_from(*indice) else {
            return;
        };
        let Some(c) = FrmPastaAberta::components_of(ui, self.form.id) else {
            return;
        };
        ligacao::preencher_a_linha(
            ui,
            &c,
            indice,
            &self.data.mensagens,
            self.data.eu,
            &self.data.selecionadas,
        );
    }

    /// Perto do topo: as anteriores.
    pub fn lstPasta_load_previous(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(tela) = &self.data.tela {
            tela.vm.carregar_anteriores();
        }
    }

    /// A lista mudou de largura: as linhas são preenchidas de novo (a largura da bolha vem do
    /// `on_bind`), depois deste handler (como o do chat).
    pub fn lstPasta_resize(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let lista = self.lstPasta.id;
        let largura = aylis::controls::VirtualList::item_extent(ui, lista);
        if (largura - self.data.largura_das_linhas).abs() < 0.5 {
            return;
        }
        self.data.largura_das_linhas = largura;
        ui.poster().post(move |ui| {
            if ui.contains(lista) {
                aylis::controls::VirtualList::refresh(ui, lista);
            }
        });
    }

    /// O clique num *link* da bolha de outra pessoa: só `http`/`https` abrem, no navegador.
    pub fn mdTextoOutraPasta_link(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        crate::telas::chat::ligacao::abrir_o_link(ui, args);
    }

    /// O clique num *link* da minha bolha: o mesmo.
    pub fn mdTextoPropriaPasta_link(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        crate::telas::chat::ligacao::abrir_o_link(ui, args);
    }

    /// O menu da mensagem vai abrir (o clique direito na linha): o "Selecionar" só na que não está
    /// selecionada. A origem é a linha ou algo dentro dela.
    pub fn pmnMensagemPasta_popup(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Component(Some(origem))) = args else {
            return;
        };
        let mensagem = crate::telas::conversas::ligacao::indice_da_linha(ui, self.lstPasta.id, *origem)
            .and_then(|i| self.data.mensagens.get(i))
            .map(|m| m.id);
        self.data.menu = mensagem;
        let selecionada = mensagem.is_some_and(|id| self.data.selecionadas.contains(&id));
        self.mniSelecionar.set_visible(ui, !selecionada);
    }

    /// "Ver na conversa": a pasta fecha, e o chat mostra a mensagem.
    pub fn mniVerNaConversa_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(id) = self.data.menu {
            ligacao::ver_na_conversa(ui, id);
        }
    }

    /// "Selecionar": a mensagem entra na seleção.
    pub fn mniSelecionar_click(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let (Some(tela), Some(id)) = (&self.data.tela, self.data.menu) {
            tela.vm.alternar_selecao(id);
        }
    }

    /// "Tirar da pasta": só a mensagem do menu.
    pub fn mniTirarDaPasta_click(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let (Some(tela), Some(id)) = (&self.data.tela, self.data.menu) {
            tela.vm.tirar(Some(id));
        }
    }
}
