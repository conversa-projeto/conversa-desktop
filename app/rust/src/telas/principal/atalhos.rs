//! Os atalhos de teclado (TODO 8.10, FC-819, DSK-12; doc 03 §7.1): a regra de que tecla é qual
//! atalho é o `conversa_modelo::atalhos`; aqui, a tecla do Aylis vira a do modelo e o atalho vira
//! a ação na tela. A tabela do "Sobre" fica no form das Configurações (`lytAbaSobre`).
//!
//! **Por onde a tecla chega.** O `appAtalhos` (um `ApplicationEvents` no `principal.json`) recebe
//! as teclas de todas as janelas do app **antes** do controle com foco: sem isso, o Alt+↑ e o
//! Alt+↓ andariam com o cursor do campo de mensagem, e a lista os usaria para mudar a linha. Só o
//! que é atalho é engolido; o resto segue o caminho de sempre. O Ctrl+, continua no
//! `form_key_down` da janela (8.2: a tecla que ninguém usou), e o Esc também fica no caminho de
//! sempre: cada menu, painel e janela fecha com ele (o `cancel_button` ou o `on_key_down` dele).
//!
//! **De que janela.** O `ApplicationEvents` não diz de que janela veio a tecla. Os atalhos da
//! janela principal só valem com ela em foco (o app guarda isso pelo `on_activate`; num
//! visualizador por cima, o Ctrl+N não mexe na janela de trás) e fora do login; o mudo
//! (Ctrl+Shift+M) vale de qualquer janela, com chamada.
//!
//! **O IR-46.** O `on_key_down` é uma pergunta: o handler responde "engoli" na hora e a ação vai
//! pelo `poster` (sem isso, mexer num form ocupado adiaria a pergunta e a resposta se perderia).

use std::cell::Cell;
use std::rc::Rc;

use aylis::prelude::*;
use conversa_modelo::atalhos::{Atalho, Combinacao, Modificadores, Tecla, conversa_vizinha};

use super::Secao;
use super::ligacao::{mostrar_secao, no_login};
use crate::generated::{FrmConversas, FrmPrincipal};
use crate::telas::conversas::LinhaDaLista;

/// A combinação do modelo para a tecla do Aylis.
pub fn combinacao_da_tecla(tecla: &KeyEvent) -> Combinacao {
    let m = tecla.modifiers;
    Combinacao {
        tecla: match tecla.key {
            Key::Char(c) => Tecla::Caractere(c),
            Key::Tab => Tecla::Tab,
            Key::Up => Tecla::Cima,
            Key::Down => Tecla::Baixo,
            _ => Tecla::Outra,
        },
        modificadores: Modificadores {
            ctrl: m.ctrl,
            shift: m.shift,
            alt: m.alt,
            meta: m.meta,
        },
    }
}

/// A tecla que chegou ao `appAtalhos` (antes de todos). `true`: é um atalho que vale agora, e o
/// handler a engole; a ação vai pelo `poster`. A repetição da tecla mantida apertada só troca de
/// conversa de novo (as outras ações valem uma vez por toque).
pub fn tratar(ui: &mut Ui, tecla: &KeyEvent) -> bool {
    let Some(atalho) = Atalho::da_combinacao(combinacao_da_tecla(tecla)) else {
        return false;
    };
    if !vale_agora(ui, atalho) {
        return false;
    }
    let repete = matches!(atalho, Atalho::ConversaAnterior | Atalho::ProximaConversa);
    if !tecla.repeat || repete {
        ui.poster().post(move |ui| executar(ui, atalho));
    }
    true
}

/// O atalho vale agora: a janela principal em foco e na conta (o mudo, com chamada, de qualquer
/// janela) e o que ele abre existe.
fn vale_agora(ui: &Ui, atalho: Atalho) -> bool {
    if atalho == Atalho::MudoNaChamada {
        return crate::telas::chamada::gerenciador(ui).is_some_and(|g| g.atual().em_chamada());
    }
    let Some(principal) = FrmPrincipal::components(ui) else {
        return false;
    };
    if !atalho.de_qualquer_janela() && !crate::telas::janela_ativa(ui, principal.form.id) {
        return false;
    }
    if no_login(ui) {
        return false;
    }
    match atalho {
        // A pesquisa na conversa é o botão do cabeçalho do chat (8.6): sem conversa aberta, ou com
        // o botão desligado, a tecla segue.
        Atalho::PesquisarNaConversa => crate::telas::chat::ligacao::aberto(ui)
            .is_some_and(|(c, _)| c.btnPesquisar.visible(ui) && c.btnPesquisar.enabled(ui)),
        // A pesquisa em todos os chats é o botão ao lado da busca da lista (8.5): sem ele, a tecla
        // segue.
        Atalho::PesquisarEmTodos => FrmConversas::components(ui)
            .is_some_and(|c| c.btnPesquisarTodos.visible(ui) && c.btnPesquisarTodos.enabled(ui)),
        Atalho::NovaConversa | Atalho::ConversaAnterior | Atalho::ProximaConversa => {
            FrmConversas::components(ui).is_some()
        }
        // O "Novo grupo" da lista, que some sem a permissão `grupo` (2.20).
        Atalho::NovoGrupo => {
            FrmConversas::components(ui).is_some_and(|c| c.btnNovoGrupo.visible(ui) && c.btnNovoGrupo.enabled(ui))
        }
        // O Ctrl+, fica no `form_key_down` da janela (8.2).
        Atalho::Configuracoes => false,
        Atalho::MudoNaChamada => false,
    }
}

/// Faz o atalho (fora da pergunta da tecla, pelo `poster`). O que sumiu entre a tecla e aqui (a
/// conversa fechou, a lista saiu com a sessão) não faz nada.
pub fn executar(ui: &mut Ui, atalho: Atalho) {
    match atalho {
        Atalho::PesquisarNaConversa => {
            if let Some((c, _)) = crate::telas::chat::ligacao::aberto(ui)
                && c.btnPesquisar.visible(ui)
                && c.btnPesquisar.enabled(ui)
            {
                mostrar_secao(ui, Secao::Chat);
                ui.click(c.btnPesquisar.id);
            }
        }
        Atalho::NovaConversa => nova_conversa(ui),
        Atalho::NovoGrupo => {
            if let Some(c) = FrmConversas::components(ui)
                && c.btnNovoGrupo.visible(ui)
                && c.btnNovoGrupo.enabled(ui)
            {
                ui.click(c.btnNovoGrupo.id);
            }
        }
        Atalho::ConversaAnterior => trocar_de_conversa(ui, false),
        Atalho::ProximaConversa => trocar_de_conversa(ui, true),
        Atalho::Configuracoes => mostrar_secao(ui, Secao::Configuracoes),
        Atalho::MudoNaChamada => {
            if let Some(gerenciador) = crate::telas::chamada::gerenciador(ui) {
                gerenciador.alternar_microfone();
            }
        }
        // O mesmo que o botão da lista (8.5): a janela da pesquisa, com o que estiver na busca.
        Atalho::PesquisarEmTodos => {
            if let Some(c) = FrmConversas::components(ui)
                && c.btnPesquisarTodos.visible(ui)
                && c.btnPesquisarTodos.enabled(ui)
            {
                mostrar_secao(ui, Secao::Chat);
                ui.click(c.btnPesquisarTodos.id);
            }
        }
    }
}

/// A "Nova conversa" (CON-02): no web e aqui, é o "Pesquisar..." da lista, que mostra os contatos
/// em "Nova conversa" ao digitar. A seção Chat aparece, e o foco vai ao campo.
fn nova_conversa(ui: &mut Ui) {
    let Some(c) = FrmConversas::components(ui) else {
        return;
    };
    mostrar_secao(ui, Secao::Chat);
    ui.set_focus(c.edtBusca.id);
}

/// A conversa de baixo (`para_baixo`) ou a de cima da que está aberta, na ordem da lista à mostra
/// (com a busca, só as achadas), dando a volta nas pontas; a seção Chat aparece com ela.
fn trocar_de_conversa(ui: &mut Ui, para_baixo: bool) {
    let Some(lista) = FrmConversas::components(ui) else {
        return;
    };
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    // O `Data` da lista só pelo `with_form` (que roda já: aqui ninguém usa o form da lista).
    let alvo: Rc<Cell<Option<i64>>> = Rc::new(Cell::new(None));
    let saida = Rc::clone(&alvo);
    ui.with_form::<FrmConversas>(lista.form.id, move |frm, _ui| {
        let ids: Vec<i64> = frm
            .data
            .linhas
            .iter()
            .filter_map(|linha| match linha {
                LinhaDaLista::Conversa(item) => Some(item.id),
                _ => None,
            })
            .collect();
        saida.set(conversa_vizinha(&ids, frm.data.aberta, para_baixo));
    });
    let Some(id) = alvo.get() else {
        return;
    };
    mostrar_secao(ui, Secao::Chat);
    if let Err(erro) = crate::telas::chat::ligacao::abrir(ui, &nucleo, id) {
        tracing::error!(%erro, "a conversa do atalho não abriu");
    }
}
