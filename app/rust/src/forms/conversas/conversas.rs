//! Os eventos do form frmConversas: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A lista de conversas (TODO 2.6, FC-204, CON-01), com o "Pesquisar..." e a "Nova conversa"
//! (2.9, FC-206, CON-02), o "Fixar"/"Desafixar" no menu da linha (2.10, FC-207, CON-03) e o
//! "Arquivar"/"Desarquivar" (2.11, FC-208, CON-04), embutida no `pnlLista` da janela principal
//! quando a conta aparece.
//! Quem embute é o `telas::principal::ligacao::mostrar_conta`; o resto da tela está em
//! `crate::telas::conversas`.

#[allow(unused_imports)]
use aylis::prelude::*;

use aylis::controls::VirtualList;

use crate::generated::FrmConversas;
use crate::telas::conversas::LinhaDaLista;
use crate::telas::conversas::ligacao::{self, Arraste, ContextoDaLinha, Tela};

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O ViewModel e a ponte, postos pelo `embutir`. Caem com o form.
    pub(crate) tela: Option<Tela>,
    /// As linhas à mostra, na ordem da lista (o `on_bind` preenche a linha `i` com a `i`).
    pub(crate) linhas: Vec<LinhaDaLista>,
    /// O arraste de uma fixada em andamento (2.10).
    pub(crate) arraste: Option<Arraste>,
    /// A conversa do menu aberto (o `on_popup` põe; os itens usam).
    pub(crate) menu: Option<i64>,
    /// A conversa da linha sob o mouse, que mostra o "Mais opções" (2.12).
    pub(crate) sob_o_mouse: Option<i64>,
    /// A conversa aberta no chat, com a linha marcada (3.2).
    pub(crate) aberta: Option<i64>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmConversas {
    /// A lista pôs a linha `i` à vista (ou a reaproveitou para ela).
    pub fn lstConversas_bind(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(indice)) = args else {
            return;
        };
        let Ok(indice) = usize::try_from(*indice) else {
            return;
        };
        let (Some(conteudo), Some(linha)) = (
            self.data.linhas.get(indice),
            VirtualList::item(ui, self.lstConversas.id, indice),
        ) else {
            return;
        };
        let contexto = ContextoDaLinha {
            form: self.form.id,
            menu: self.pmnConversa.id,
            arraste: self.data.arraste,
            sob_o_mouse: self.data.sob_o_mouse,
            aberta: self.data.aberta,
        };
        ligacao::preencher(ui, contexto, linha, conteudo);
    }

    /// O menu da conversa vai abrir (o clique direito na linha, o "Mais opções" ou o Shift+F10;
    /// 2.10, 2.12): "Fixar" ou "Desafixar", conforme ela, e "Arquivar"; na arquivada, só
    /// "Desarquivar" (2.11, CON-04, como o web). A origem é a linha ou o botão dentro dela.
    pub fn pmnConversa_popup(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Component(Some(origem))) = args else {
            return;
        };
        let item = ligacao::indice_da_linha(ui, self.lstConversas.id, *origem)
            .and_then(|i| self.data.linhas.get(i))
            .and_then(|linha| match linha {
                LinhaDaLista::Conversa(item) => Some(item),
                _ => None,
            });
        self.data.menu = item.map(|item| item.id);
        let arquivada = item.is_some_and(|item| item.arquivada);
        let fixada = item.is_some_and(|item| item.fixada);
        let grupo = item.is_some_and(|item| item.grupo);
        self.mniFixar.set_visible(ui, !arquivada && !fixada);
        self.mniDesafixar.set_visible(ui, !arquivada && fixada);
        self.mniArquivar.set_visible(ui, !arquivada);
        self.mniDesarquivar.set_visible(ui, arquivada);
        self.mniDadosDoGrupo.set_visible(ui, grupo);
    }

    /// "Dados do grupo" (só no grupo): o painel à direita (2.14). Na Etapa 3, ele também abre pelo
    /// avatar do grupo no cabeçalho do chat.
    pub fn mniDadosDoGrupo_click(
        &mut self,
        ui: &mut Ui,
        _sender: ComponentId,
        _args: &EventArgs,
    ) -> Result<(), String> {
        let (Some(id), Some(nucleo)) = (self.data.menu, crate::telas::nucleo(ui)) else {
            return Ok(());
        };
        crate::telas::dados_do_grupo::ligacao::abrir(ui, &nucleo, id)
            .map(drop)
            .map_err(|erro| erro.to_string())
    }

    /// "Abrir em nova janela" (9.6, CON-10, DSK-16): a conversa numa janela própria (a mesma, se
    /// já está aberta), depois do clique (o menu fecha antes).
    pub fn mniNovaJanela_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(id) = self.data.menu {
            ui.poster()
                .post(move |ui| crate::telas::janela_conversa::ligacao::abrir_da_lista(ui, id));
        }
    }

    /// "Fixar": a conversa entra no fim das fixadas.
    pub fn mniFixar_click(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let (Some(tela), Some(id)) = (&self.data.tela, self.data.menu) {
            tela.vm.fixar(id);
        }
    }

    /// "Desafixar": as fixadas de baixo sobem.
    pub fn mniDesafixar_click(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let (Some(tela), Some(id)) = (&self.data.tela, self.data.menu) {
            tela.vm.desafixar(id);
        }
    }

    /// "Arquivar": a conversa vai para "Arquivadas (N)", desfixada (2.11).
    pub fn mniArquivar_click(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let (Some(tela), Some(id)) = (&self.data.tela, self.data.menu) {
            tela.vm.arquivar(id, true);
        }
    }

    /// "Desarquivar": a conversa volta para a lista, sem fixar de novo.
    pub fn mniDesarquivar_click(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let (Some(tela), Some(id)) = (&self.data.tela, self.data.menu) {
            tela.vm.arquivar(id, false);
        }
    }

    /// O "Pesquisar..." mudou: a lista filtra a cada letra (2.9, CON-02).
    pub fn edtBusca_change(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let termo = self.edtBusca.text(ui);
        if let Some(tela) = &self.data.tela {
            tela.vm.definir_termo(&termo);
        }
    }

    /// "Pesquisar em todos os chats" (8.5, FC-801, PES-02): a pesquisa abre no lugar da lista, com
    /// o que está no "Pesquisar..." (o `termoInicial` do web). Depois do clique: esta lista fica
    /// escondida.
    pub fn btnPesquisarTodos_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let termo = self.edtBusca.text(ui);
        ui.poster().post(move |ui| {
            let Some(nucleo) = crate::telas::nucleo(ui) else {
                return;
            };
            if let Err(erro) = crate::telas::pesquisa::ligacao::abrir(ui, &nucleo, &termo) {
                tracing::error!(%erro, "a pesquisa em todos os chats não abriu");
            }
        });
    }

    /// "Novo grupo" (2.13, CON-07): o "Criar grupo" por cima da janela.
    pub fn btnNovoGrupo_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) -> Result<(), String> {
        let Some(nucleo) = crate::telas::nucleo(ui) else {
            return Ok(());
        };
        crate::telas::criar_grupo::ligacao::abrir(ui, &nucleo)
            .map(|_| ())
            .map_err(|erro| erro.to_string())
    }
}
