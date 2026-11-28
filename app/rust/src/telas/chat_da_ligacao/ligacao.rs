//! O que mexe na janela do chat da ligação (o `frmChatDaLigacao`, 6.29): abrir (ou trazer a que
//! já está aberta para o mesmo chat), montar o chat só de leitura, mostrar o "Ninguém escreveu no
//! chat da chamada.", o "Abrir o chat completo" e fechar. As regras estão no [`super`]; os
//! handlers, no `src/forms/chat_da_ligacao/chat_da_ligacao.rs`.
//!
//! E o chat expandido na bolha da ligação e na linha do histórico (as `Expansoes`): quais linhas
//! estão abertas, as mensagens de cada chat e quem redesenha a linha quando elas chegam.

use std::collections::HashMap;
use std::rc::Rc;

use aylis::core::WindowCommand;
use aylis::prelude::*;

use super::ChatExpandido;
use crate::generated::{FrmChamando, FrmChat, FrmChatDaLigacao, FrmPrincipal};
use crate::telas::chat::ligacao::{self as chat, ChatEmbutido};
use crate::telas::{self, Ponte};

/// Uma janela aberta: o form, o chat dentro dela, a conversa (o grupo da ligação) e a ponte que
/// mostra o vazio (cai com a janela).
struct Aberta {
    janela: ComponentId,
    chat: ComponentId,
    conversa_id: i64,
    _ponte: Ponte,
}

/// As janelas do chat da ligação abertas, uma por chat (no `Ui`).
#[derive(Default)]
struct Abertas(Vec<Aberta>);

/// A janela aberta do chat `conversa_id`, se houver (para os testes): o form e o chat.
pub fn aberta(ui: &Ui, conversa_id: i64) -> Option<(ComponentId, ComponentId)> {
    ui.extension_ref::<Abertas>()?
        .0
        .iter()
        .find(|a| a.conversa_id == conversa_id)
        .map(|a| (a.janela, a.chat))
}

/// O "Ver chat da chamada" da bolha ou do histórico: abre e registra a falha.
pub fn ver(ui: &mut Ui, conversa_id: i64) {
    if let Err(erro) = abrir(ui, conversa_id) {
        tracing::warn!(conversa_id, %erro, "o chat da ligação não abriu");
    }
}

/// Abre o chat `conversa_id` só para ler e devolve o form da janela. A do mesmo chat já aberta vem
/// para a frente.
pub fn abrir(ui: &mut Ui, conversa_id: i64) -> Result<ComponentId, aylis::Error> {
    let Some(conversa_id) = super::tem_chat(Some(conversa_id)) else {
        return Err(aylis::tr("O chat da chamada não abriu.").into());
    };
    if let Some((janela, _)) = aberta(ui, conversa_id) {
        let _ = ui.show(janela);
        ui.window_command(janela, WindowCommand::Show);
        if let Some(j) = FrmChatDaLigacao::components_of(ui, janela)
            && let Err(erro) = j.form.bring_to_front(ui)
        {
            tracing::warn!(%erro, "a janela do chat da ligação não veio para a frente");
        }
        return Ok(janela);
    }
    let Some(nucleo) = telas::nucleo(ui) else {
        return Err(aylis::tr("O chat da chamada não abriu.").into());
    };
    let janela = ui.create_form_instance("frmChatDaLigacao")?;
    let Some(j) = FrmChatDaLigacao::components_of(ui, janela) else {
        ui.free(janela);
        return Err(aylis::tr("O chat da chamada não abriu.").into());
    };
    let chat_id = match chat::montar(ui, &nucleo, conversa_id, j.lytChatDaLigacao.id, false) {
        Ok(chat_id) => chat_id,
        Err(erro) => {
            ui.free(janela);
            return Err(erro);
        }
    };
    chat::registrar_embutido(
        ui,
        ChatEmbutido {
            janela,
            chat: chat_id,
            conversa_id,
        },
    );
    // Só para ler: sem o cabeçalho (o título da janela diz o grupo) e sem o campo.
    if let Some(c) = FrmChat::components_of(ui, chat_id) {
        c.pnlCabecalho.set_visible(ui, false);
        c.pnlDivisorCabecalho.set_visible(ui, false);
        c.pnlCampo.set_visible(ui, false);
    }
    if let Some(titulo) = nucleo
        .conversas()
        .atuais()
        .iter()
        .find(|c| c.id == conversa_id)
        .map(|c| c.titulo())
    {
        j.form
            .set_caption(ui, aylis::tr_with("Chat da chamada · {0}", &[&titulo]));
    }
    // O vazio segue as mensagens do chat.
    let mut ponte = Ponte::new(ui, janela, nucleo.rt().clone());
    let mensagens = chat::com_o_chat(ui, chat_id, |frm| frm.data.tela.as_ref().map(|t| t.vm.mensagens())).flatten();
    if let Some(mensagens) = mensagens {
        ponte.estado(mensagens, move |ui, mensagens| {
            let vazio = super::ninguem_escreveu(&mensagens);
            if let Some(j) = FrmChatDaLigacao::components_of(ui, janela) {
                j.lblVazioChatDaLigacao.set_visible(ui, vazio);
                j.lytChatDaLigacao.set_visible(ui, !vazio);
            }
        });
    }
    ui.extension::<Abertas>().0.push(Aberta {
        janela,
        chat: chat_id,
        conversa_id,
        _ponte: ponte,
    });
    let dona = FrmPrincipal::components(ui).map(|p| p.form.id);
    if let Err(erro) = ui.show_owned(janela, dona) {
        fechar(ui, janela);
        return Err(erro.into());
    }
    tracing::info!(conversa_id, "o chat da ligação abriu só para ler");
    Ok(janela)
}

/// Fecha a janela `janela`: o chat sai (a presença volta à conversa que a pessoa olha) e o form
/// também.
pub fn fechar(ui: &mut Ui, janela: ComponentId) {
    let abertas = &mut ui.extension::<Abertas>().0;
    let Some(indice) = abertas.iter().position(|a| a.janela == janela) else {
        return;
    };
    let aberta = abertas.remove(indice);
    chat::soltar_o_embutido(ui, aberta.chat);
    drop(aberta);
    if ui.contains(janela) {
        ui.free(janela);
    }
}

/// Fecha todas (o fim da sessão: a próxima conta não vê os chats desta).
pub fn fechar_todas(ui: &mut Ui) {
    let janelas: Vec<ComponentId> = ui
        .extension_ref::<Abertas>()
        .map(|a| a.0.iter().map(|a| a.janela).collect())
        .unwrap_or_default();
    for janela in janelas {
        fechar(ui, janela);
    }
}

/// "Abrir o chat completo": o grupo abre na janela principal (na seção Chat), e esta fecha.
pub fn abrir_o_completo(ui: &mut Ui, janela: ComponentId) {
    let Some(conversa_id) = ui
        .extension_ref::<Abertas>()
        .and_then(|a| a.0.iter().find(|a| a.janela == janela).map(|a| a.conversa_id))
    else {
        return;
    };
    fechar(ui, janela);
    abrir_na_principal(ui, conversa_id);
}

/// A conversa `conversa_id` na janela principal (a da lista da conta), que vem para a frente.
pub fn abrir_na_principal(ui: &mut Ui, conversa_id: i64) {
    let Some(nucleo) = telas::nucleo(ui) else {
        return;
    };
    match crate::telas::principal::ligacao::abrir_a_conversa_da_conta(ui, &nucleo, conversa_id) {
        Ok(true) => {
            if let Some(p) = FrmPrincipal::components(ui) {
                ui.window_command(p.form.id, WindowCommand::Show);
                if let Err(erro) = p.form.bring_to_front(ui) {
                    tracing::warn!(%erro, "a janela principal não veio para a frente");
                }
            }
        }
        Ok(false) => tracing::warn!(conversa_id, "o chat da chamada não está na lista da conta"),
        Err(erro) => tracing::warn!(conversa_id, %erro, "o chat completo da chamada não abriu"),
    }
}

/// Quem redesenha uma linha de uma lista com o chat expandido: recebe a chave da linha (o id da
/// mensagem da ligação, no chat; o da chamada, no histórico).
pub type Redesenhar = Rc<dyn Fn(&mut Ui, i64)>;

/// Os chats de ligação expandidos (no `Ui`): as linhas abertas de cada lista, as mensagens de cada
/// chat (lidas uma vez na sessão) e quem redesenha cada lista quando elas chegam.
#[derive(Default)]
struct Expansoes {
    /// (a lista, a chave da linha) → o chat.
    abertas: HashMap<(ComponentId, i64), i64>,
    chats: HashMap<i64, ChatExpandido>,
    redesenhar: HashMap<ComponentId, Redesenhar>,
    /// Sobe no fim da sessão: a leitura que volta depois não entra (é da conta anterior).
    geracao: u64,
}

/// O texto do chat expandido na linha `chave` da `lista`, ou `None` se ela está recolhida.
pub fn texto_expandido(ui: &Ui, lista: ComponentId, chave: i64) -> Option<String> {
    let e = ui.extension_ref::<Expansoes>()?;
    let chat = e.abertas.get(&(lista, chave))?;
    let estado = e.chats.get(chat).unwrap_or(&ChatExpandido::Carregando);
    Some(super::texto_do_chat(estado, conversa_registro::fuso_local))
}

/// O "Ver chat da chamada"/"Esconder o chat da chamada" da linha `chave` da `lista`: expande (e lê
/// o chat `chat`, na primeira vez ou depois de uma falha) ou recolhe, e redesenha a linha.
pub fn alternar(ui: &mut Ui, lista: ComponentId, chave: i64, chat: i64, redesenhar: Redesenhar) {
    let e = ui.extension::<Expansoes>();
    e.redesenhar.insert(lista, Rc::clone(&redesenhar));
    if e.abertas.remove(&(lista, chave)).is_none() {
        e.abertas.insert((lista, chave), chat);
        let ler = !matches!(
            e.chats.get(&chat),
            Some(ChatExpandido::Pronto(_) | ChatExpandido::Carregando)
        );
        if ler {
            e.chats.insert(chat, ChatExpandido::Carregando);
            let geracao = e.geracao;
            ler_o_chat(ui, lista, chat, geracao);
        }
    }
    redesenhar(ui, chave);
}

/// Lê o chat no runtime do núcleo; na volta, as linhas abertas dele são redesenhadas.
fn ler_o_chat(ui: &mut Ui, lista: ComponentId, chat: i64, geracao: u64) {
    let Some(nucleo) = telas::nucleo(ui) else {
        ui.extension::<Expansoes>().chats.insert(chat, ChatExpandido::Erro);
        return;
    };
    let api = nucleo.api().clone();
    let poster = ui.poster();
    nucleo.rt().spawn(async move {
        let lido = super::carregar(api, chat).await;
        poster.post_to(lista, move |ui| chegou(ui, chat, geracao, lido));
    });
}

/// O chat `chat` chegou (ou falhou): guarda e redesenha as linhas abertas dele, em todas as listas.
fn chegou(ui: &mut Ui, chat: i64, geracao: u64, lido: ChatExpandido) {
    let e = ui.extension::<Expansoes>();
    if e.geracao != geracao {
        return;
    }
    e.chats.insert(chat, lido);
    let linhas: Vec<(Redesenhar, i64)> = e
        .abertas
        .iter()
        .filter(|(_, c)| **c == chat)
        .filter_map(|((lista, chave), _)| Some((Rc::clone(e.redesenhar.get(lista)?), *chave)))
        .collect();
    for (redesenhar, chave) in linhas {
        redesenhar(ui, chave);
    }
}

/// O fim da sessão: tudo recolhe e as mensagens lidas saem (a próxima conta não as vê).
pub fn esquecer_as_expansoes(ui: &mut Ui) {
    let e = ui.extension::<Expansoes>();
    let geracao = e.geracao.wrapping_add(1);
    *e = Expansoes {
        geracao,
        ..Expansoes::default()
    };
}

/// O grupo de um chat embutido sumiu da lista (saí dele): no painel da chamada, ele volta ao
/// campo; na janela do chat da ligação, ela fecha.
pub fn sumiu(ui: &mut Ui, embutido: ChatEmbutido) {
    if FrmChamando::components_of(ui, embutido.janela).is_some() {
        crate::telas::chamada::chat::chat_sumiu(ui, embutido);
    } else {
        fechar(ui, embutido.janela);
    }
}
