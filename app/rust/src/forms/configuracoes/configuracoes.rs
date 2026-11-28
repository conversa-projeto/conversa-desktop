//! Os eventos do form frmConfiguracoes: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! As Configurações da seção da barra (8.2, FC-804, CFG-01). Quem embute e mostra é o
//! `telas::configuracoes::ligacao`; as regras (os menus, as abas e as permissões) estão em
//! `crate::telas::configuracoes`.

#[allow(unused_imports)]
use aylis::prelude::*;

use conversa_modelo::aparencia::PreferenciaTema;
use conversa_modelo::permissoes::PermissoesDeUso;

use crate::generated::{FrmConfiguracoes, FrmConfiguracoesComponents};
use crate::telas::configuracoes::Aba;
use crate::telas::configuracoes::ligacao::{self, Tela};
use crate::telas::configuracoes::privacidade::ligacao::{TelaDaPrivacidade, opcao_da_chave};
use crate::telas::configuracoes::qualidade;
use crate::telas::configuracoes::sobre;
use crate::telas::configuracoes::tema::tema_do_indice;

/// O estado do form: um por sessão (`self.data`).
#[derive(Default)]
pub struct Data {
    /// A ponte das permissões, posta ao embutir. Cai com o form.
    pub(crate) tela: Option<Tela>,
    /// A aba à mostra.
    pub(crate) aba: Aba,
    /// As permissões de agora (as abas que a pessoa vê).
    pub(crate) permissoes: PermissoesDeUso,
    /// O que o Windows tem no `Run` (5.7), pela última conferência ou mudança; `None` antes de
    /// conferir ou quando não deu.
    pub(crate) iniciar: Option<bool>,
    /// O tema no seletor da aba Tema (8.13), posto pelo código ou escolhido; `None` antes de a
    /// aba aparecer.
    pub(crate) tema: Option<PreferenciaTema>,
    /// A Privacidade (8.16) enquanto a aba está à mostra: o ViewModel, a ponte e o valor que a
    /// tela pôs nas chaves. Cai quando a aba sai.
    pub(crate) privacidade: Option<TelaDaPrivacidade>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmConfiguracoes {
    /// Um menu à esquerda (os dez usam este handler): a primeira aba dele que a pessoa vê.
    pub fn btnGrupo_click(&mut self, ui: &mut Ui, sender: ComponentId, _args: &EventArgs) {
        let Some(c) = self.componentes(ui) else {
            return;
        };
        if let Some(grupo) = ligacao::grupo_do_botao(&c, sender) {
            self.abrir_o_grupo(ui, grupo);
        }
    }

    /// Uma sub-aba (as treze usam este handler).
    pub fn btnAba_click(&mut self, ui: &mut Ui, sender: ComponentId, _args: &EventArgs) {
        let Some(c) = self.componentes(ui) else {
            return;
        };
        if let Some(aba) = ligacao::aba_do_botao(&c, sender) {
            self.mostrar_a_aba(ui, aba);
        }
    }

    /// "Iniciar com o Windows" (5.7): a pessoa ligou ou desligou a chave.
    pub fn swtIniciarComOWindows_change(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let (EventArgs::Value(PropValue::Bool(ligar)), Some(c)) = (args, self.componentes(ui)) else {
            return;
        };
        // O `on_change` também vem do código (a conferência e a volta da recusa põem na chave o
        // que o Windows tem): só a troca do valor conhecido vai ao Windows.
        if self.data.iniciar != Some(!*ligar) {
            return;
        }
        ligacao::definir_o_iniciar(ui, c, *ligar);
    }

    /// O seletor da aba Tema (8.13): "Claro", "Escuro" ou "Seguir o Windows".
    pub fn segTema_change(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(indice)) = args else {
            return;
        };
        // Só a troca do valor conhecido vale (o mesmo de novo não grava nem repinta).
        let Some(tema) = tema_do_indice(*indice).filter(|tema| self.data.tema != Some(*tema)) else {
            return;
        };
        self.data.tema = Some(tema);
        crate::telas::configuracoes::tema::ligacao::escolher(ui, tema);
    }

    /// As chaves da Qualidade das chamadas (8.14; as três usam este handler): "Redução de ruído",
    /// "Cancelamento de eco" e "Ganho automático do microfone".
    pub fn swtQualidade_change(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let (EventArgs::Value(PropValue::Bool(ligada)), Some(c)) = (args, self.componentes(ui)) else {
            return;
        };
        if let Some(opcao) = qualidade::ligacao::chave_do_sender(&c, sender) {
            qualidade::ligacao::tocar_na_chave(ui, c, opcao, *ligada);
        }
    }

    /// Os seletores da Qualidade das chamadas (8.14; os cinco usam este handler): a qualidade do
    /// áudio, a resolução, os quadros, a banda e a prioridade da tela.
    pub fn segQualidade_change(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let (EventArgs::Value(PropValue::Int(indice)), Some(c)) = (args, self.componentes(ui)) else {
            return;
        };
        if let Some(qual) = qualidade::ligacao::seletor_do_sender(&c, sender) {
            qualidade::ligacao::tocar_no_seletor(ui, c, qual, *indice);
        }
    }

    /// "Restaurar padrão" da Qualidade das chamadas (8.14).
    pub fn btnRestaurarQualidade_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(c) = self.componentes(ui) {
            qualidade::ligacao::restaurar_o_padrao(ui, c);
        }
    }

    /// As chaves da Privacidade (8.16; as três usam este handler): "Aparecer offline", "Mostrar o
    /// visto por último" e "Mostrar quando estou na conversa".
    pub fn swtPrivacidade_change(&mut self, ui: &mut Ui, sender: ComponentId, args: &EventArgs) {
        let (EventArgs::Value(PropValue::Bool(ligar)), Some(c)) = (args, self.componentes(ui)) else {
            return;
        };
        // Só a troca do valor que a tela pôs vai ao servidor (o `on_change` do `set_checked` volta).
        if let Some(opcao) = opcao_da_chave(&c, sender) {
            self.tocar_na_privacidade(ui, opcao, *ligar);
        }
    }

    /// A chave "Sugerir a continuação ao digitar" da Privacidade (7.30).
    pub fn swtSugestoesIa_change(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        if let EventArgs::Value(PropValue::Bool(ligar)) = args {
            self.tocar_nas_sugestoes(ui, *ligar);
        }
    }

    /// "Limpar cache" (4.6).
    pub fn btnLimparCache_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(c) = self.componentes(ui) {
            ligacao::limpar_o_cache(ui, c);
        }
    }

    /// A chave "Baixar imagens e vídeos só ao clicar" do Servidor › Dados deste computador
    /// (MSG-18, 4.22).
    pub fn swtMidiaSoAoClicar_change(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        if let EventArgs::Value(PropValue::Bool(ligar)) = args {
            ligacao::tocar_na_midia_so_ao_clicar(ui, *ligar);
        }
    }

    fn componentes(&self, ui: &Ui) -> Option<FrmConfiguracoesComponents> {
        FrmConfiguracoes::components_of(ui, self.form.id)
    }

    /// A lista dos avisos de terceiros do Sobre (9.5) pôs a linha `i` à vista.
    pub fn lstAvisos_bind(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) {
        let EventArgs::Value(PropValue::Int(indice)) = args else {
            return;
        };
        let (Ok(indice), Some(c)) = (usize::try_from(*indice), self.componentes(ui)) else {
            return;
        };
        sobre::preencher(ui, &c, indice);
    }
}
