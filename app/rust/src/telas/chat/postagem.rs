//! A postagem nova do grupo (TODO 7.20, FC-522, ENV-26; W `MessageInput.vue`, o
//! `data-postagem-pendente`, e `stores/chat.ts`, a `postagemPendente`; K `ChatViewModel.postar` e
//! `CampoMensagem.kt`, a `BarraPostagem`):
//! - **"+" › "Postagem"** só aparece no grupo e com a permissão `postagem` ([`pode_postar`]; W
//!   `AnexoPopup.vue`, o `comVotacao` e o `permitido.postagem`). O clique abre a faixa acima do
//!   campo e leva o foco ao campo (K `focarCampo`). A faixa "Respondendo à postagem de …" (3.18)
//!   sai: uma ou a outra (K `CampoPostagem`); a citação do "Responder" (7.4) fica, e a postagem
//!   também a cita (o servidor deixa, doc 01 §10.15).
//! - **A faixa** (`pnlPostando` do `frmChat`) mostra "Postagem: as respostas ficam embaixo dela",
//!   o "Título (opcional)" (`edtTituloPostagem`, até 150) e o × "Não postar". O título fica no
//!   ViewModel a cada mudança (a gravação e a foto da câmera também postam, sem passar pelo campo).
//! - **A próxima mensagem** (o texto e os arquivos do campo, a gravação, a foto da câmera) vira a
//!   postagem: o `PUT /mensagem` leva a `postagem {titulo}` (`EnvioMensagens::postar`, com o título
//!   aparado e cortado em 150; o vazio vai `{}`), e a faixa sai. A otimista já é o cartão da 3.18.
//!
//! As respostas embaixo da postagem já existem desde a 3.18 (o cartão, o "Ver todas" e o
//! "Responder à postagem").

use aylis::prelude::*;
use conversa_modelo::conversa::{Conversa, TipoConversa};
use conversa_modelo::permissoes::{PermissoesDeUso, codigo};

use super::ChatViewModel;
use crate::generated::FrmChatComponents;

/// A postagem pode ir na `conversa`: só no grupo (o servidor recusa na direta: "Postagem só existe
/// em grupo.") e com a permissão de uso `postagem` (o 403 do servidor; doc 01 §10.3).
pub fn pode_postar(conversa: Option<&Conversa>, permissoes: &PermissoesDeUso) -> bool {
    conversa.is_some_and(|c| c.tipo == TipoConversa::Grupo) && permissoes.pode(codigo::POSTAGEM)
}

impl ChatViewModel {
    /// "+" › "Postagem" (7.20; W `chat.postagemPendente = { titulo: '' }`, K `postar`): a próxima
    /// mensagem vira uma postagem do grupo, sem título até a pessoa escrever um. A faixa
    /// "Respondendo à postagem de …" sai (K `CampoPostagem(postando = true)`). Fora do grupo ou sem
    /// a permissão, nada muda. Devolve se a faixa está aberta.
    pub fn postar(&self) -> bool {
        if !self.estado.atual().pode_postar {
            return false;
        }
        if self.controle.atual().postando.is_none() {
            self.controle.alterar(|c| {
                c.postando = Some(String::new());
                c.respondendo = None;
            });
        }
        true
    }

    /// O título digitado na faixa (7.20; K `tituloDaPostagem`), como está no campo: o envio
    /// apara e corta. Sem a faixa aberta, nada muda.
    pub fn titulo_da_postagem(&self, titulo: &str) {
        let atual = self.controle.atual().postando;
        if atual.as_deref().is_some_and(|t| t != titulo) {
            let titulo = titulo.to_owned();
            self.controle.alterar(move |c| {
                if let Some(t) = c.postando.as_mut() {
                    *t = titulo;
                }
            });
        }
    }

    /// O × "Não postar" (7.20; W `chat.postagemPendente = null`, K `cancelarPostagem`): a próxima
    /// mensagem volta a ser comum.
    pub fn nao_postar(&self) {
        if self.controle.atual().postando.is_some() {
            self.controle.alterar(|c| c.postando = None);
        }
    }

    /// O título da postagem nova que a próxima mensagem leva (`None`: a faixa fechada).
    pub fn postagem_pendente(&self) -> Option<String> {
        self.controle.atual().postando
    }
}

/// O clique em "+" › "Postagem": a faixa abre, e o foco vai ao campo `campo` depois do clique (o
/// menu que fecha não o devolve).
pub(crate) fn postar(ui: &mut Ui, vm: &ChatViewModel, campo: ComponentId) {
    if vm.postar() {
        ui.poster().post(move |ui| {
            if ui.contains(campo) {
                ui.set_focus(campo);
            }
        });
    }
}

/// A faixa da postagem nova acima do campo (7.20; W `data-postagem-pendente`): à mostra com
/// `postando`. A que abre (e a que fecha) fica sem título: o "+" › "Postagem" começa do zero, como
/// no web e no Kotlin.
pub(crate) fn mostrar_a_faixa(ui: &mut Ui, c: &FrmChatComponents, postando: bool) {
    if c.pnlPostando.visible(ui) == postando {
        return;
    }
    c.edtTituloPostagem.set_text(ui, "");
    c.pnlPostando.set_visible(ui, postando);
}

/// A faixa da postagem nova à mostra agora (para os testes).
pub fn faixa_a_mostra(ui: &Ui, c: &FrmChatComponents) -> bool {
    c.pnlPostando.visible(ui)
}
