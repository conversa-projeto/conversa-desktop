//! A Privacidade no form das Configurações (o quadro "Status" do `lytAbaPrivacidade`): as três
//! chaves e os avisos. O ViewModel nasce cada vez que a aba aparece e cai quando ela sai (a outra
//! aba, a outra seção da barra, o fim da sessão); a ponte leva o estado dele ao form.
//!
//! As chaves seguem o jeito das Configurações: o `Data` guarda o valor que a tela pôs nelas, e o
//! `on_change` que volta do `set_checked` pelo código (o Aylis faz como a VCL) é ignorado.

use aylis::prelude::*;
use conversa_modelo::permissoes::codigo;
use conversa_modelo::privacidade::{OpcaoPrivacidade, Privacidade};

use super::{EstadoDaPrivacidade, PrivacidadeViewModel};
use crate::generated::{FrmConfiguracoes, FrmConfiguracoesComponents, Switch};
use crate::telas::Ponte;

/// O que fica no `Data` do form enquanto a aba está à mostra.
pub(crate) struct TelaDaPrivacidade {
    pub(crate) vm: PrivacidadeViewModel,
    /// O valor que a tela pôs nas chaves (`None`: carregando).
    pub(crate) nas_chaves: Option<Privacidade>,
    _ponte: Ponte,
}

/// A chave de cada opção.
fn chave(c: &FrmConfiguracoesComponents, opcao: OpcaoPrivacidade) -> Switch {
    match opcao {
        OpcaoPrivacidade::AparecerOffline => c.swtAparecerOffline,
        OpcaoPrivacidade::MostrarVisto => c.swtMostrarVisto,
        OpcaoPrivacidade::MostrarNaConversa => c.swtMostrarNaConversa,
    }
}

/// A opção da chave `sender`, se for uma delas.
pub(crate) fn opcao_da_chave(c: &FrmConfiguracoesComponents, sender: ComponentId) -> Option<OpcaoPrivacidade> {
    OpcaoPrivacidade::TODAS
        .into_iter()
        .find(|&opcao| chave(c, opcao).id == sender)
}

impl FrmConfiguracoes {
    /// A aba Privacidade apareceu: o ViewModel (que lê o servidor) e a ponte, se ainda não há.
    pub(crate) fn abrir_a_privacidade(&mut self, ui: &mut Ui) {
        if self.data.privacidade.is_some() {
            if let Some(tela) = &self.data.privacidade {
                let estado = tela.vm.estado().borrow().clone();
                self.mostrar_a_privacidade(ui, estado);
            }
            return;
        }
        let Some(nucleo) = crate::telas::nucleo(ui) else {
            return;
        };
        let vm = PrivacidadeViewModel::new(nucleo.clone());
        let mut ponte = Ponte::new(ui, self.form.id, nucleo.rt().clone());
        ponte.estado_no_form(vm.estado(), FrmConfiguracoes::mostrar_a_privacidade);
        let estado = vm.estado().borrow().clone();
        self.data.privacidade = Some(TelaDaPrivacidade {
            vm,
            nas_chaves: None,
            _ponte: ponte,
        });
        self.mostrar_a_privacidade(ui, estado);
    }

    /// A aba saiu: o ViewModel e a ponte caem (a volta lê de novo).
    pub(crate) fn fechar_a_privacidade(&mut self) {
        self.data.privacidade = None;
    }

    /// O estado do ViewModel na tela.
    pub(crate) fn mostrar_a_privacidade(&mut self, ui: &mut Ui, estado: EstadoDaPrivacidade) {
        let Some(c) = FrmConfiguracoes::components_of(ui, self.form.id) else {
            return;
        };
        let Some(tela) = self.data.privacidade.as_mut() else {
            return;
        };
        let pode = self.data.permissoes.pode(codigo::PRIVACIDADE);
        c.lblSemPermissaoPrivacidade.set_visible(ui, !pode);
        c.lblCarregandoPrivacidade.set_visible(ui, estado.carregando);
        c.lytChavesPrivacidade.set_visible(ui, !estado.carregando);
        // O valor antes das chaves: o `on_change` do código não volta ao servidor.
        tela.nas_chaves = (!estado.carregando).then_some(estado.privacidade);
        for opcao in OpcaoPrivacidade::TODAS {
            let chave = chave(&c, opcao);
            chave.set_checked(ui, estado.privacidade.valor(opcao));
            chave.set_enabled(
                ui,
                !estado.carregando && estado.privacidade.pode_mudar(opcao, pode, estado.salvando),
            );
        }
        match &estado.erro {
            Some(erro) => {
                c.lblErroPrivacidade.set_text(ui, erro.clone());
                c.lblErroPrivacidade.set_visible(ui, true);
            }
            None => c.lblErroPrivacidade.set_visible(ui, false),
        }
        ui.invalidate();
    }

    /// A pessoa tocou a chave da `opcao`, para `ligar`.
    pub(crate) fn tocar_na_privacidade(&mut self, ui: &mut Ui, opcao: OpcaoPrivacidade, ligar: bool) {
        let pode = self.data.permissoes.pode(codigo::PRIVACIDADE);
        let Some(tela) = self.data.privacidade.as_mut() else {
            return;
        };
        // Só a troca do valor que a tela pôs: o `on_change` do `set_checked` não vai.
        let Some(nas_chaves) = tela.nas_chaves.filter(|p| p.valor(opcao) != ligar) else {
            return;
        };
        let estado = tela.vm.estado().borrow().clone();
        if !estado.privacidade.pode_mudar(opcao, pode, estado.salvando) {
            // A chave travada (o clique pelo código passa por cima do `enabled`): volta.
            self.mostrar_a_privacidade(ui, estado);
            return;
        }
        tela.nas_chaves = Some(nas_chaves.com(opcao, ligar));
        tela.vm.alterar(opcao, ligar);
        // Na hora, sem esperar a ponte: a chave com o valor novo e as três travadas até a resposta.
        let estado = tela.vm.estado().borrow().clone();
        self.mostrar_a_privacidade(ui, estado);
    }
}
