//! Os eventos do form frmDispositivos: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! Chamadas e dispositivos › Sessão e periféricos (8.20) e › Permissões do Windows (8.9). Quem
//! embute, lê e mostra é o `telas::configuracoes::dispositivos::ligacao`.

#[allow(unused_imports)]
use aylis::prelude::*;

use conversa_modelo::perifericos::{LinhaDePeriferico, Periferico};

use crate::generated::FrmDispositivos;
use crate::telas::configuracoes::dispositivos::{ParteDosDispositivos, ligacao};

/// O estado do form (`self.data`).
#[derive(Default)]
pub struct Data {
    /// A parte à mostra (a aba que embutiu).
    pub(crate) parte: ParteDosDispositivos,
    /// Os periféricos da última leitura.
    pub(crate) perifericos: Vec<Periferico>,
    /// As linhas da lista, na ordem (o `on_bind` preenche a linha `i` com a `i`).
    pub(crate) linhas: Vec<LinhaDePeriferico>,
    /// A leitura de agora: a que voltar de uma leitura anterior não entra.
    pub(crate) geracao: u64,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmDispositivos {
    /// "Atualizar lista": lê os periféricos de novo.
    pub fn btnAtualizarLista_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.atualizar_a_lista(ui);
    }

    /// A lista pôs a linha `i` à vista (ou a reaproveitou para ela).
    pub fn lstPerifericos_bind(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(indice)) = args else {
            return;
        };
        let Ok(indice) = usize::try_from(*indice) else {
            return;
        };
        ligacao::preencher_linha(ui, self, indice);
    }

    /// "Conferir de novo": lê as permissões do Windows de novo.
    pub fn btnConferirPermissoes_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.conferir_as_permissoes(ui);
    }

    /// "Abrir no Windows" do microfone.
    pub fn btnAbrirMicrofone_click(&mut self, ui: &mut Ui, sender: ComponentId, _args: &EventArgs) {
        self.abrir_no_windows(ui, sender);
    }

    /// "Abrir no Windows" da câmera.
    pub fn btnAbrirCamera_click(&mut self, ui: &mut Ui, sender: ComponentId, _args: &EventArgs) {
        self.abrir_no_windows(ui, sender);
    }

    /// "Abrir no Windows" das notificações.
    pub fn btnAbrirNotificacoes_click(&mut self, ui: &mut Ui, sender: ComponentId, _args: &EventArgs) {
        self.abrir_no_windows(ui, sender);
    }
}
