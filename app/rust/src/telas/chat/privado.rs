//! "Responder no privado" (TODO 7.22, FC-512, ENV-07; W `MensagemAcoes.vue` e `stores/chat.ts`
//! `responderNoPrivado`; K `feature/chat` `ChatViewModel.responderNoPrivado` e `CampoMensagem.kt`
//! `BarraResposta`).
//!
//! - o item fica no menu da mensagem (7.2), depois do "Responder", só no grupo e na mensagem de
//!   outra pessoa, com as permissões `responder` e `encaminhar`
//!   ([`responde_no_privado`](super::acoes::responde_no_privado));
//! - escolhido, o ViewModel do grupo acha (ou cria) a direta com quem mandou, fora da tela
//!   ([`ChatViewModel::responder_no_privado`](super::ChatViewModel::responder_no_privado));
//! - a direta pronta ([`EventoDoChat::NoPrivado`](super::EventoDoChat::NoPrivado)), o chat passa
//!   para ela pelo caminho do clique na lista ([`abrir_a_direta`]), e a mensagem fica pendente
//!   como encaminhada, com a faixa "Encaminhando de <remetente>" acima do campo (a mesma da
//!   citação, 7.4, com o × "Cancelar resposta" e o Esc) e o foco no campo;
//! - o Enter (e o botão de enviar, que aparece mesmo com o campo vazio, W `temConteudo`) manda a
//!   encaminhada com o `tipo: 2`, os conteúdos dela primeiro e depois o comentário; pode ir sem
//!   texto ([`no_campo`]).

use aylis::prelude::*;

use super::RespostaAMensagem;
use super::ligacao;
use crate::generated::{FrmChat, FrmChatComponents};
use crate::telas;

/// Os chats com a encaminhada do "Responder no privado" pendente (no `Ui`: o `Data` do form não
/// se lê com um handler dele rodando, e o campo pergunta no `on_change`).
#[derive(Default)]
struct ComAEncaminhada(Vec<ComponentId>);

/// O título da faixa acima do campo (o texto do web, `MessageInput.vue`; K `encaminhando_de`).
pub fn titulo_da_faixa(remetente: &str) -> String {
    aylis::tr_with("Encaminhando de {0}", &[&remetente])
}

/// O "Responder no privado" escolhido no menu da mensagem `mensagem_id` do chat `form`: o
/// ViewModel acha a direta fora da tela (o menu já fechou).
pub(crate) fn escolhido(ui: &mut Ui, form: ComponentId, mensagem_id: i64) {
    ligacao::com_o_vm(ui, form, move |vm| vm.responder_no_privado(mensagem_id));
}

/// A direta `conversa_id` está pronta para a `mensagem_id` do grupo do chat `form` (o
/// [`EventoDoChat::NoPrivado`](super::EventoDoChat::NoPrivado)): a mensagem é lida do grupo antes
/// de ele fechar, o chat passa para a direta (pelo caminho do clique na lista; a criada agora já
/// está nela) e ela fica pendente lá, com o foco no campo. O grupo que já fechou (a pessoa foi
/// para outra conversa enquanto a direta era criada) não abre nada.
pub(crate) fn abrir_a_direta(ui: &mut Ui, form: ComponentId, conversa_id: i64, mensagem_id: i64) {
    let mensagem = ui
        .form_instance::<FrmChat>(form)
        .and_then(|frm| frm.data.mensagens.iter().find(|m| m.id == mensagem_id).cloned());
    let (Some(mensagem), Some(nucleo)) = (mensagem, telas::nucleo(ui)) else {
        return;
    };
    match telas::principal::ligacao::abrir_a_conversa_da_conta(ui, &nucleo, conversa_id) {
        Ok(true) => {}
        Ok(false) => {
            tracing::debug!(conversa_id, "a direta do responder no privado não está na lista");
            return;
        }
        Err(erro) => {
            tracing::warn!(conversa_id, "a direta do responder no privado não abriu: {erro}");
            return;
        }
    }
    let Some((c, aberta)) = ligacao::aberto(ui) else {
        return;
    };
    if aberta != conversa_id {
        return;
    }
    ligacao::com_o_vm(ui, c.form.id, move |vm| vm.trazer_do_grupo(mensagem));
    ui.set_focus(c.memMensagem.id);
}

/// A faixa da encaminhada acima do campo (W `MessageInput.vue`, "Encaminhando de …" com o resumo):
/// com `encaminhando`, o mesmo painel da citação (7.4) com o título dela; sem, nada muda aqui (a
/// faixa da citação já decidiu). O botão de enviar acompanha: com a encaminhada, ele aparece com o
/// campo vazio (`com_anexos`: a faixa dos arquivos tem algum).
pub(crate) fn mostrar_a_faixa(
    ui: &mut Ui,
    c: &FrmChatComponents,
    encaminhando: Option<&RespostaAMensagem>,
    com_anexos: bool,
) {
    let form = c.form.id;
    let antes = no_campo(ui, form);
    {
        let lista = &mut ui.extension::<ComAEncaminhada>().0;
        lista.retain(|&f| f != form);
        if encaminhando.is_some() {
            lista.push(form);
        }
    }
    if let Some(r) = encaminhando {
        c.pnlRespondendoMensagem.set_visible(ui, true);
        c.lblRespondendoMensagem.set_text(ui, titulo_da_faixa(&r.remetente));
        c.lblResumoRespondendoMensagem
            .set_text(ui, ligacao::texto_do_resumo(&r.resumo));
    }
    if antes != encaminhando.is_some() {
        ligacao::campo_mudou(ui, c, com_anexos);
    }
}

/// O chat `form` tem a encaminhada do "Responder no privado" pendente: o envio vai mesmo com o
/// campo vazio, e o botão de enviar aparece.
pub(crate) fn no_campo(ui: &Ui, form: ComponentId) -> bool {
    ui.extension_ref::<ComAEncaminhada>()
        .is_some_and(|c| c.0.contains(&form))
}

/// O chat `form` fechou: sai da lista.
pub(crate) fn fechou(ui: &mut Ui, form: ComponentId) {
    ui.extension::<ComAEncaminhada>().0.retain(|&f| f != form);
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_titulo_da_faixa_diz_de_quem_e_a_encaminhada() {
        assert_eq!(titulo_da_faixa("Bruno"), "Encaminhando de Bruno");
    }
}
