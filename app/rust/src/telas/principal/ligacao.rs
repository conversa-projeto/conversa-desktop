//! A janela principal no form (`forms/principal.json`): o que mexe nos componentes do
//! `frmPrincipal`. Marca o botão da seção e passa à página dela, põe o número do contador e traz a
//! janela para a frente. As regras ficam no [`super`] (sem o Iron), e os handlers no
//! `src/forms/principal.rs` (o arquivo que a IDE liga ao form).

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
