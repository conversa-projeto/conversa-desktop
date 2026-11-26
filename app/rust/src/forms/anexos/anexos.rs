//! Os eventos do form frmAnexos: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! Os anexos das conversas na seção Anexos (8.15 e 8.26, FC-809, FC-424, ANX-13). Quem embute e
//! mostra é o `telas::anexos::ligacao`; as regras estão em `crate::telas::anexos`. Os cliques do
//! item e das células da grade são ligados pelo código a cada linha (as linhas são cópias do
//! modelo).

#[allow(unused_imports)]
use aylis::prelude::*;

use aylis::controls::VirtualList;
use conversa_modelo::anexos_da_conversa::{DirecaoAnexos, FiltroAnexos};

use crate::generated::FrmAnexos;
use crate::telas::anexos::ligacao::{self, Galeria, Tela};

/// O estado do form: um por sessão (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O ViewModel e a ponte, postos ao embutir. Caem com o form.
    pub(crate) tela: Option<Tela>,
    /// O que a lista mostra (o `on_bind` preenche a linha `i` com isto) e as miniaturas.
    pub(crate) galeria: Galeria,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmAnexos {
    /// O "×" do chip da conversa ("Limpar seleção" no web): de volta aos anexos de todas.
    pub fn btnLimparConversa_click(&mut self, _ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(tela) = &self.data.tela {
            tela.vm.escolher_conversa(0);
        }
    }

    /// "Todos" da direção.
    pub fn btnDirecaoTodos_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.direcao(ui, DirecaoAnexos::Todos);
    }

    /// "Enviados": só os que eu mandei.
    pub fn btnEnviados_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.direcao(ui, DirecaoAnexos::Enviados);
    }

    /// "Recebidos": só os dos outros.
    pub fn btnRecebidos_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.direcao(ui, DirecaoAnexos::Recebidos);
    }

    /// "Todos" do tipo.
    pub fn btnTiposTodos_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.tipo(ui, FiltroAnexos::Todos);
    }

    /// "Imagens": a grade.
    pub fn btnImagens_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.tipo(ui, FiltroAnexos::Imagens);
    }

    /// "Arquivos" (o vídeo é arquivo).
    pub fn btnArquivos_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.tipo(ui, FiltroAnexos::Arquivos);
    }

    /// "Áudios".
    pub fn btnAudios_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.tipo(ui, FiltroAnexos::Audios);
    }

    /// "Gravações".
    pub fn btnGravacoes_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.tipo(ui, FiltroAnexos::Gravacoes);
    }

    /// A lista pôs a linha `i` à vista (ou a reaproveitou para ela). Perto do fim, a próxima página.
    pub fn lstAnexos_bind(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(indice)) = args else {
            return;
        };
        let Ok(indice) = usize::try_from(*indice) else {
            return;
        };
        let Some(linha) = VirtualList::item(ui, self.lstAnexos.id, indice) else {
            return;
        };
        ligacao::preencher_linha(ui, self.form.id, linha, &mut self.data.galeria, indice);
        if ligacao::perto_do_fim(&self.data.galeria, indice)
            && let Some(tela) = &self.data.tela
        {
            tela.vm.carregar_mais();
        }
    }

    /// Os botões da direção ficam marcados pelo filtro escolhido (o clique do Aylis troca o
    /// `checked` do botão `checkable`; o estado põe de volta).
    fn direcao(&mut self, ui: &mut Ui, direcao: DirecaoAnexos) {
        let Some(tela) = &self.data.tela else {
            return;
        };
        let filtro = tela.vm.atual().filtro;
        if let Some(c) = FrmAnexos::components_of(ui, self.form.id) {
            ligacao::marcar_os_filtros(ui, &c, direcao, filtro);
        }
        tela.vm.mudar_direcao(direcao);
    }

    /// Os botões do tipo, do mesmo jeito.
    fn tipo(&mut self, ui: &mut Ui, filtro: FiltroAnexos) {
        let Some(tela) = &self.data.tela else {
            return;
        };
        let direcao = tela.vm.atual().direcao;
        if let Some(c) = FrmAnexos::components_of(ui, self.form.id) {
            ligacao::marcar_os_filtros(ui, &c, direcao, filtro);
        }
        tela.vm.mudar_filtro(filtro);
    }
}
