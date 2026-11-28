//! Os eventos do form frmChamadas: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! O histórico de chamadas da seção Chamadas (6.16, FC-715, CHA-22). Quem embute e mostra é o
//! `telas::chamadas::ligacao`; as regras estão em `crate::telas::chamadas`. O clique na chamada é
//! ligado pelo código a cada linha (as linhas são cópias do modelo).

#[allow(unused_imports)]
use aylis::prelude::*;

use aylis::controls::VirtualList;
use conversa_modelo::historico_chamadas::PeriodoDoHistorico;
use conversa_modelo::permissoes::PermissoesDeUso;

use crate::generated::FrmChamadas;
use crate::telas::chamadas::ligacao::{self, Tela};
use crate::telas::chamadas::{LinhaDoHistorico, dia_do_date_edit};

/// O estado do form: um por sessão (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O ViewModel e a ponte, postos ao embutir. Caem com o form.
    pub(crate) tela: Option<Tela>,
    /// As linhas à mostra, na ordem da lista (o `on_bind` preenche a linha `i` com a `i`).
    pub(crate) linhas: Vec<LinhaDoHistorico>,
    /// Quem pode ligar de cada tipo (o "Ligar novamente").
    pub(crate) permissoes: PermissoesDeUso,
    /// A altura a mais de cada chamada com o chat da ligação expandido (6.29), pelo id dela.
    pub(crate) extras: std::collections::HashMap<i64, f32>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmChamadas {
    /// "Todas": sai o filtro das perdidas.
    pub fn btnTodas_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.filtrar(ui, false);
    }

    /// "Perdidas": só as recebidas em que eu não entrei.
    pub fn btnPerdidas_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.filtrar(ui, true);
    }

    /// "Buscar contato": filtra pelo nome de quem participou, a cada letra.
    pub fn edtBuscaHistorico_change(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let texto = self.edtBuscaHistorico.text(ui);
        if let Some(tela) = &self.data.tela {
            tela.vm.buscar(&texto);
        }
    }

    /// O "De" mudou (vazio ao apagar): a lista vem de novo do servidor.
    pub fn dteDe_change(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.mudar_o_periodo(ui);
    }

    /// O "Até" mudou (vazio ao apagar): a lista vem de novo do servidor.
    pub fn dteAte_change(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.mudar_o_periodo(ui);
    }

    /// A lista pôs a linha `i` à vista (ou a reaproveitou para ela).
    pub fn lstHistorico_bind(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(indice)) = args else {
            return;
        };
        let Ok(indice) = usize::try_from(*indice) else {
            return;
        };
        let (Some(item), Some(linha)) = (
            self.data.linhas.get(indice),
            VirtualList::item(ui, self.lstHistorico.id, indice),
        ) else {
            return;
        };
        ligacao::preencher_linha(ui, self.form.id, linha, item, &self.data.permissoes);
    }

    /// Os dois botões do filtro ficam marcados pelo estado (o clique do Aylis troca o `checked` do
    /// botão `checkable`; o estado põe de volta).
    fn filtrar(&mut self, ui: &mut Ui, so_perdidas: bool) {
        self.btnTodas.set_checked(ui, !so_perdidas);
        self.btnPerdidas.set_checked(ui, so_perdidas);
        if let Some(tela) = &self.data.tela {
            tela.vm.so_perdidas(so_perdidas);
        }
    }

    fn mudar_o_periodo(&mut self, ui: &mut Ui) {
        let periodo = PeriodoDoHistorico {
            de: dia_do_date_edit(self.dteDe.date(ui)),
            ate: dia_do_date_edit(self.dteAte.date(ui)),
        };
        if let Some(tela) = &self.data.tela {
            tela.vm.definir_periodo(periodo);
        }
    }
}
