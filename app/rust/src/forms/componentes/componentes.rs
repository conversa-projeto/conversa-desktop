//! Os eventos do form frmComponentes: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! A vitrine dos componentes base (TODO 1.6): os avatares, os diálogos, a faixa de aviso e os
//! estados Carregando/Vazio/Erro. Nenhum menu leva a ela. Abre pelo teste
//! (`tests/componentes.rs`) e pelo exemplo `vitrine`, que faz a captura.
//!
//! Os textos dos diálogos e dos estados são do web (doc 03 §6.1 e §6.2).

use std::rc::Rc;

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::componentes::avatar::{AvatarConversa, CLASSE};
use crate::componentes::dialogos::{self, Confirmacao};
use crate::componentes::estado::{PainelDeEstado, TentarDeNovo};
use crate::componentes::faixa;
use crate::generated::FrmComponentes;

/// O ícone do app, a foto que carrega.
const ICONE: &[u8] = include_bytes!("../../../../assets/images/icone.png");

/// A foto de um avatar da vitrine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FotoDeExemplo {
    Nenhuma,
    /// O ícone do app: uma imagem que se lê.
    Icone,
    /// Bytes que não são imagem: o avatar volta para a inicial.
    Estragada,
}

/// Os avatares da vitrine: o nome, o emoji do grupo, a presença e a foto.
pub const AVATARES: [(&str, &str, Presence, FotoDeExemplo); 7] = [
    ("Ana Souza", "", Presence::Online, FotoDeExemplo::Nenhuma),
    ("élcio", "", Presence::Away, FotoDeExemplo::Nenhuma),
    ("👍🏽 Time", "", Presence::None, FotoDeExemplo::Nenhuma),
    ("Família", "👨‍👩‍👧", Presence::None, FotoDeExemplo::Nenhuma),
    ("Bruno", "", Presence::Online, FotoDeExemplo::Icone),
    ("Carla", "", Presence::None, FotoDeExemplo::Estragada),
    ("", "", Presence::Offline, FotoDeExemplo::Nenhuma),
];

/// O lado de cada avatar da vitrine.
const LADO_DO_AVATAR: f32 = 48.0;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O painel de estado embutido no `pnlEstado` (criado no primeiro `form_show`).
    pub painel: Option<PainelDeEstado>,
    /// Os avatares criados no `lytAvatares`, na ordem de [`AVATARES`].
    pub avatares: Vec<ComponentId>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmComponentes {
    /// Cria os avatares e o painel de estado (uma vez por janela).
    pub fn form_show(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if self.data.painel.is_some() {
            return;
        }
        for (nome, emoji, presenca, foto) in AVATARES {
            match self.criar_avatar(ui, nome, emoji, presenca, foto) {
                Ok(id) => self.data.avatares.push(id),
                Err(erro) => tracing::error!(erro = %erro, "o avatar da vitrine não foi criado"),
            }
        }
        match PainelDeEstado::embutir(ui, self.pnlEstado.id) {
            Ok(painel) => self.data.painel = Some(painel),
            Err(erro) => tracing::error!(erro = %erro, "o painel de estado não foi embutido"),
        }
    }

    /// Fechar libera o form (o `close` só esconde).
    pub fn form_close(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        ui.free(self.form.id);
    }

    pub fn bnrAviso_close(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let texto = ui.tr("Fechou a faixa.");
        self.lblResposta.set_text(ui, texto);
    }

    /// A confirmação comum, com os dois textos trocados (a agendada do web).
    pub fn btnConfirmar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let confirmacao = Confirmacao::new(ui.tr("Cancelar mensagem agendada"), ui.tr("Ela não será enviada."))
            .confirmar_com(ui.tr("Cancelar envio"))
            .cancelar_com(ui.tr("Voltar"));
        self.perguntar(ui, confirmacao);
    }

    /// A variante perigo (ocultar mensagem).
    pub fn btnPerigo_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let confirmacao = Confirmacao::new(
            ui.tr("Ocultar mensagem"),
            ui.tr("Ela continua na conversa, marcada como oculta."),
        )
        .confirmar_com(ui.tr("Ocultar"))
        .perigosa();
        self.perguntar(ui, confirmacao);
    }

    /// O aviso só com "OK".
    pub fn btnAviso_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let resposta = self.lblResposta;
        let (titulo, mensagem) = (ui.tr("Não foi possível ocultar"), ui.tr("Sem conexão com o servidor."));
        let aberto = dialogos::avisar(ui, titulo, mensagem, move |ui| {
            let texto = ui.tr("Fechou o aviso.");
            resposta.set_text(ui, texto);
        });
        if let Err(erro) = aberto {
            tracing::error!(erro = %erro, "o aviso não abriu");
        }
    }

    /// A faixa de erro (GER-01).
    pub fn btnFaixa_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let mensagem = ui.tr("Não foi possível baixar");
        faixa::mostrar_erro(ui, self.bnrAviso, &mensagem);
    }

    pub fn btnCarregando_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let Some(painel) = self.data.painel else { return };
        let texto = ui.tr("Carregando mensagens");
        painel.carregando(ui, &texto);
        self.lblConteudo.set_visible(ui, false);
    }

    pub fn btnVazio_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let Some(painel) = self.data.painel else { return };
        let titulo = ui.tr("Nenhuma chamada");
        painel.vazio(ui, &titulo, "", "phone");
        self.lblConteudo.set_visible(ui, false);
    }

    /// O erro com o "Tentar de novo", que volta para o Carregando.
    pub fn btnErro_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let Some(painel) = self.data.painel else { return };
        let tentar: TentarDeNovo = Rc::new(move |ui: &mut Ui| {
            let texto = ui.tr("Carregando mensagens");
            painel.carregando(ui, &texto);
        });
        let mensagem = ui.tr("Sem conexão com o servidor.");
        painel.erro(ui, &mensagem, Some(tentar));
        self.lblConteudo.set_visible(ui, false);
    }

    /// O conteúdo: o painel some e a tela mostra o dela.
    pub fn btnConteudo_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let Some(painel) = self.data.painel else { return };
        painel.esconder(ui);
        let texto = ui.tr("O conteúdo da tela aparece aqui.");
        self.lblConteudo.set_text(ui, texto);
        self.lblConteudo.set_visible(ui, true);
    }

    /// Abre a confirmação e escreve a resposta no `lblResposta`.
    fn perguntar(&self, ui: &mut Ui, confirmacao: Confirmacao) {
        let resposta = self.lblResposta;
        let aberto = dialogos::confirmar(ui, confirmacao, move |ui, sim| {
            let texto = if sim { ui.tr("Confirmou.") } else { ui.tr("Cancelou.") };
            resposta.set_text(ui, texto);
        });
        if let Err(erro) = aberto {
            tracing::error!(erro = %erro, "a confirmação não abriu");
        }
    }

    fn criar_avatar(
        &self,
        ui: &mut Ui,
        nome: &str,
        emoji: &str,
        presenca: Presence,
        foto: FotoDeExemplo,
    ) -> Result<ComponentId, aylis::Error> {
        let id = ui.create(CLASSE, Some(self.lytAvatares.id))?;
        if let Some(base) = ui.control_mut(id) {
            base.set_align(Align::Left)
                .set_width(LADO_DO_AVATAR)
                .set_margins([0.0, 0.0, 12.0, 0.0]);
        }
        let avatar = ui
            .get_mut::<AvatarConversa>(id)
            .ok_or("o avatar criado não é um AvatarConversa")?;
        avatar.display_name = nome.into();
        avatar.emoji = emoji.into();
        avatar.presence = presenca;
        avatar.set_foto(match foto {
            FotoDeExemplo::Nenhuma => None,
            FotoDeExemplo::Icone => Some(Image::encoded(ICONE.to_vec())),
            FotoDeExemplo::Estragada => Some(Image::encoded(b"isto nao e uma imagem".to_vec())),
        });
        Ok(id)
    }
}
