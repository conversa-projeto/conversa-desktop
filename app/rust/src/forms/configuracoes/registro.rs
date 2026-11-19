//! Os eventos do form frmRegistroDoApp: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! O "Registro do app" da aba Registro das Configurações (8.3, FC-953). Quem embute, lê e mostra
//! é o `telas::configuracoes::registro::ligacao`; as regras estão em
//! `crate::telas::configuracoes::registro`.

#[allow(unused_imports)]
use aylis::prelude::*;

use aylis::controls::VirtualList;
use conversa_registro::EntradaDoRegistro;

use crate::generated::FrmRegistroDoApp;
use crate::telas::configuracoes::registro::ligacao;
use crate::telas::configuracoes::registro::{CabecalhoDoDiagnostico, LeituraDoRegistro};

/// O estado do form (`self.data`).
#[derive(Default)]
pub struct Data {
    /// A última leitura do registro (a mais nova primeiro).
    pub(crate) leitura: LeituraDoRegistro,
    /// O começo do diagnóstico (o app, o sistema, o servidor), lido com o registro.
    pub(crate) cabecalho: CabecalhoDoDiagnostico,
    /// As entradas à mostra, na ordem da lista (o `on_bind` preenche a linha `i` com a `i`).
    pub(crate) visiveis: Vec<EntradaDoRegistro>,
    /// O "Só avisos e erros" ligado.
    pub(crate) so_problemas: bool,
    /// A leitura de agora: a que voltar de uma leitura anterior não entra.
    pub(crate) geracao: u64,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmRegistroDoApp {
    /// "Só avisos e erros": liga e desliga o filtro.
    pub fn btnSoProblemas_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let so_problemas = !self.data.so_problemas;
        self.filtrar(ui, so_problemas);
    }

    /// "Atualizar": lê o registro de novo.
    pub fn btnAtualizarRegistro_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.carregar(ui);
    }

    /// "Abrir pasta": a pasta do registro no Explorer.
    pub fn btnAbrirPastaRegistro_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.abrir_a_pasta(ui);
    }

    /// "Copiar diagnóstico": o diagnóstico, sem os segredos, na área de transferência.
    pub fn btnCopiarDiagnostico_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.copiar_o_diagnostico(ui);
    }

    /// "Apagar o registro": confirma e apaga.
    pub fn btnApagarRegistro_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.apagar(ui);
    }

    /// A lista pôs a linha `i` à vista (ou a reaproveitou para ela).
    pub fn lstRegistro_bind(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(indice)) = args else {
            return;
        };
        let Ok(indice) = usize::try_from(*indice) else {
            return;
        };
        let (Some(entrada), Some(linha)) = (
            self.data.visiveis.get(indice),
            VirtualList::item(ui, self.lstRegistro.id, indice),
        ) else {
            return;
        };
        ligacao::preencher_linha(ui, linha, entrada);
    }
}
