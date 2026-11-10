//! A janela principal no form (`forms/principal.json`): o que mexe nos componentes do
//! `frmPrincipal`. Troca o login pela conta (2.2), marca o botão da seção e passa à página dela,
//! põe o número do contador e traz a janela para a frente. As regras ficam no [`super`] (sem o Iron), e os handlers no
//! `src/forms/principal.rs` (o arquivo que a IDE liga ao form).

use conversa_dados::Nucleo;
use iron::prelude::*;

use super::{Secao, texto_do_contador};
use crate::generated::{Button, FrmPrincipal, FrmPrincipalComponents};

/// Os itens do menu da bandeja (`menu_items` do `trayIcone` em `forms/principal.json`).
pub const MENU_ABRIR: &str = "Abrir Conversa";
pub const MENU_SAIR: &str = "Sair do Conversa";

/// Os botões da barra, cada um com a sua seção.
fn botoes(c: &FrmPrincipalComponents) -> [(Secao, Button); 5] {
    [
        (Secao::Configuracoes, c.btnConfiguracoes),
        (Secao::Chat, c.btnChat),
        (Secao::Atividades, c.btnAtividades),
        (Secao::Chamadas, c.btnChamadas),
        (Secao::Anexos, c.btnAnexos),
    ]
}

/// A seção do `botao` da barra (o `sender` do clique), se for um deles.
pub fn secao_do_botao(ui: &Ui, botao: ComponentId) -> Option<Secao> {
    let c = FrmPrincipal::components(ui)?;
    botoes(&c)
        .into_iter()
        .find(|(_, b)| b.id == botao)
        .map(|(secao, _)| secao)
}

/// Mostra a `secao`: marca o botão dela (e só ele) e passa à página dela. Também é a troca pelo
/// código (o clique numa notificação, Etapa 2.20).
pub fn mostrar_secao(ui: &mut Ui, secao: Secao) {
    let Some(c) = FrmPrincipal::components(ui) else {
        return;
    };
    for (outra, botao) in botoes(&c) {
        botao.set_checked(ui, outra == secao);
    }
    c.tabSecoes.set_tab_index(ui, secao.pagina() as i64);
}

/// A seção à mostra (a página do `tabSecoes`).
pub fn secao_atual(ui: &Ui) -> Secao {
    FrmPrincipal::components(ui).map_or(Secao::Chat, |c| Secao::da_pagina(c.tabSecoes.tab_index(ui)))
}

/// Mostra a entrada certa para a sessão de agora (2.2): sem sessão, o login; com ela, a conta. É
/// o que a janela faz ao abrir, depois do assistente do servidor.
pub fn mostrar_entrada(ui: &mut Ui) {
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return; // os testes de tela sem o núcleo: a conta, como no form
    };
    if nucleo.sessao().atual().is_some() {
        mostrar_conta(ui);
    } else {
        mostrar_login(ui, &nucleo);
    }
}

/// O login (o `frmLogin` embutido no `pnlEntrada`) no lugar da barra e das seções. Já aberto, só
/// mostra o servidor de agora (o assistente pode ter acabado de salvar).
pub fn mostrar_login(ui: &mut Ui, nucleo: &Nucleo) {
    let Some(c) = FrmPrincipal::components(ui) else {
        return;
    };
    c.pnlBarra.set_visible(ui, false);
    c.tabSecoes.set_visible(ui, false);
    c.pnlEntrada.set_visible(ui, true);
    match ui.children(c.pnlEntrada.id).first().copied() {
        Some(login) => crate::telas::login::ligacao::atualizar_servidor(ui, login),
        None => {
            if let Err(erro) = crate::telas::login::ligacao::embutir(ui, c.pnlEntrada.id, nucleo) {
                tracing::error!(%erro, "a tela de login não abriu");
            }
        }
    }
}

/// A conta: a barra e as seções, no Chat. O login, se estava aberto, cai (e o ViewModel e a
/// ponte dele com ele).
pub fn mostrar_conta(ui: &mut Ui) {
    let Some(c) = FrmPrincipal::components(ui) else {
        return;
    };
    let login: Vec<ComponentId> = ui.children(c.pnlEntrada.id).to_vec();
    for form in login {
        ui.free(form);
    }
    c.pnlEntrada.set_visible(ui, false);
    c.pnlBarra.set_visible(ui, true);
    c.tabSecoes.set_visible(ui, true);
    mostrar_secao(ui, Secao::Chat);
}

/// O login à mostra (o `pnlEntrada` visível).
pub fn no_login(ui: &Ui) -> bool {
    FrmPrincipal::components(ui).is_some_and(|c| c.pnlEntrada.visible(ui))
}

/// O contador das atividades pendentes na barra (ATV-02): some sem pendentes e para em "99+".
pub fn mostrar_atividades(ui: &mut Ui, pendentes: i64) {
    let Some(c) = FrmPrincipal::components(ui) else {
        return;
    };
    match texto_do_contador(pendentes) {
        Some(numero) => {
            c.bdgAtividades.set_text(ui, numero);
            c.bdgAtividades.set_visible(ui, true);
        }
        None => c.bdgAtividades.set_visible(ui, false),
    }
}

/// Traz a janela principal para a frente: abre se não estiver aberta e mostra a escondida (na
/// bandeja) ou minimizada (`WindowCommand::Show`, que também a passa à frente). É o "Abrir
/// Conversa" da bandeja e o pedido de outra instância (TODO 1.17).
pub fn trazer_para_frente(ui: &mut Ui, principal: ComponentId) {
    // Já aberto, o `show` só sobe o form na pilha do Iron.
    let _ = ui.show(principal);
    ui.window_command(principal, WindowCommand::Show);
}

/// Outra instância do Conversa foi aberta nesta sessão do Windows e repassou os `argumentos`
/// (`conversa_sistema::instancia`): a janela desta vem para a frente. Os argumentos (o
/// `conversa://` da Etapa 5, validado lá) ainda não têm uso; no registro, só quantos são.
pub fn abrir_de_novo(ui: &mut Ui, argumentos: Vec<String>) {
    tracing::info!(argumentos = argumentos.len(), "outra instância pediu a janela");
    let Some(principal) = FrmPrincipal::get(ui).map(|f| f.form.id) else {
        return;
    };
    trazer_para_frente(ui, principal);
}
