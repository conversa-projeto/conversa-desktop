//! A janela de quem liga, e da chamada enquanto ela não tem a janela própria (TODO 6.6, FC-705; o
//! mínimo que o web mostra, o cabeçalho do `CallWindow.vue`): "Chamando...", para quem, o tipo e o
//! botão vermelho, "Cancelar" (o `POST /chamada/cancelar`). Atendida (ou atendi), "Em chamada" e
//! "Sair da chamada" (o `sair`); no fim, "Encerrando..." com o botão travado. A janela da chamada
//! ativa, com os controles, é da 6.13 e da 6.15.
//!
//! - **abre** quando a fase passa a `Chamando`, `Conectando` ou `Ativa` (a recebida atendida
//!   também: sem ela não haveria como sair) e **fecha** no `Inativo` (o `ui.free` direto, sem o
//!   `close`, que traria a principal para a frente: IR-74). O `Encerrando` só muda os textos da que
//!   já está aberta: recusar uma recebida não a abre;
//! - **sem dona** (`show_owned` com `None`): tem o botão próprio na barra de tarefas e aparece com a
//!   principal minimizada ou só na bandeja;
//! - **o "×"** não desliga: a janela vai para a barra de tarefas, e a chamada continua;
//! - **o botão vermelho** é o comando único ([`super::desligar`]): quem fecha é o estado.
//!
//! **A bandeja e a miniatura (6.12, FC-711)** chamam o mesmo comando:
//! - **a bandeja:** enquanto a janela está aberta, o item dela ("Cancelar a chamada" ou "Sair da
//!   chamada") e a divisória vão para o alto do menu da bandeja da principal. O `principal.json` não
//!   muda, e os dois saem com a janela. O clique é ligado aqui (`ui.on`): o handler do JSON
//!   procuraria a instância pelo form de agora, a principal (como na IR-73);
//! - **a miniatura:** o `tskChamando` da janela, com o `on_button` no comando. Sem o ícone do app na
//!   miniatura (IR-80), nenhum botão aparece.
//!
//! O `chamando.mp3` em laço é do gerenciador (o toque segue o estado, 6.7), não desta janela.

use aylis::core::WindowCommand;
use aylis::prelude::*;
use conversa_chamada::{EstadoChamada, FaseChamada};

use super::{icone_do_tipo, texto_do_tipo};
use crate::generated::{FrmChamando, FrmPrincipal};

/// A janela aberta e os itens dela no menu da bandeja, no `Ui`.
#[derive(Default)]
struct Chamando {
    aberta: Option<ComponentId>,
    /// O item do botão vermelho e a divisória, no menu da bandeja da principal (fora do form).
    na_bandeja: Vec<ComponentId>,
}

/// A janela aberta agora (para os testes e a 6.13).
pub fn aberta(ui: &Ui) -> Option<ComponentId> {
    ui.extension_ref::<Chamando>()?.aberta
}

/// O estado do gerenciador mudou (pela ponte da janela principal).
pub fn ao_mudar(ui: &mut Ui, estado: &EstadoChamada) {
    let abrir = matches!(
        estado.fase,
        FaseChamada::Chamando | FaseChamada::Conectando | FaseChamada::Ativa
    );
    let manter = abrir || estado.fase == FaseChamada::Encerrando;
    match aberta(ui) {
        Some(form) if manter => preencher(ui, form, estado),
        Some(_) => fechar(ui),
        None if abrir => abrir_a_janela(ui, estado),
        None => {}
    }
}

fn abrir_a_janela(ui: &mut Ui, estado: &EstadoChamada) {
    let form = match ui.create_form_instance("frmChamando") {
        Ok(form) => form,
        Err(erro) => {
            tracing::warn!(chamada = estado.chamada_id, %erro, "a janela de chamando não abriu");
            return;
        }
    };
    preencher(ui, form, estado);
    if let Err(erro) = ui.show_owned(form, None) {
        tracing::warn!(chamada = estado.chamada_id, %erro, "a janela de chamando não apareceu");
        ui.free(form);
        return;
    }
    ui.extension::<Chamando>().aberta = Some(form);
    por_na_bandeja(ui, form);
    tracing::info!(chamada = estado.chamada_id, fase = ?estado.fase, "a janela de chamando abriu");
}

/// O item do botão vermelho e a divisória vão para o alto do menu da bandeja da principal.
fn por_na_bandeja(ui: &mut Ui, form: ComponentId) {
    let (Some(c), Some(p)) = (FrmChamando::components_of(ui, form), FrmPrincipal::components(ui)) else {
        return;
    };
    let itens = [c.mniDesligarNaBandeja.id, c.mniSeparadorDaChamada.id];
    for (posicao, item) in itens.into_iter().enumerate() {
        let movido = ui
            .set_parent(item, Some(p.pmnBandeja.id))
            .and_then(|()| ui.set_child_index(item, posicao));
        if let Err(erro) = movido {
            tracing::warn!(%erro, "o item da chamada não foi para a bandeja");
            return;
        }
        ui.extension::<Chamando>().na_bandeja.push(item);
    }
    ui.on(c.mniDesligarNaBandeja.id, "on_click", |ui, _, _| super::desligar(ui));
}

/// Os textos, o ícone e o botão da fase de agora.
fn preencher(ui: &mut Ui, form: ComponentId, estado: &EstadoChamada) {
    let Some(c) = FrmChamando::components_of(ui, form) else {
        return;
    };
    c.icoTipoChamando.set_icon(ui, icone_do_tipo(estado.tipo));
    c.lblEstadoChamando.set_text(ui, texto_da_fase(estado.fase));
    // Os nomes compridos são cortados com as reticências: a dica mostra todos.
    let eu = crate::telas::nucleo(ui).and_then(|nucleo| *nucleo.usuario().borrow());
    let para_quem = texto_de_para_quem(estado, eu);
    c.lblParaQuem.set_hint(ui, para_quem.clone());
    c.lblParaQuem.set_text(ui, para_quem);
    c.lblTipoChamando.set_text(ui, texto_do_tipo(estado.tipo));
    let acao = texto_do_botao(estado.fase);
    c.lblDesligar.set_text(ui, acao.clone());
    c.btnDesligar.set_hint(ui, acao);
    let pode = estado.fase != FaseChamada::Encerrando;
    c.btnDesligar.set_enabled(ui, pode);
    // O mesmo botão no menu da bandeja (mesmo fora do form, o id é o mesmo).
    c.mniDesligarNaBandeja.set_text(ui, texto_na_bandeja(estado.fase));
    c.mniDesligarNaBandeja.set_enabled(ui, pode);
}

/// "Chamando...", "Em chamada" ou "Encerrando..." (os textos do web).
pub fn texto_da_fase(fase: FaseChamada) -> String {
    match fase {
        FaseChamada::Chamando => aylis::tr("Chamando..."),
        FaseChamada::Encerrando => aylis::tr("Encerrando..."),
        _ => aylis::tr("Em chamada"),
    }
}

/// O que o botão vermelho faz: "Cancelar" enquanto chama, "Sair da chamada" depois.
pub fn texto_do_botao(fase: FaseChamada) -> String {
    match fase {
        FaseChamada::Chamando => aylis::tr("Cancelar"),
        _ => aylis::tr("Sair da chamada"),
    }
}

/// O item da bandeja, fora da janela: "Cancelar a chamada" enquanto chama, "Sair da chamada" depois.
pub fn texto_na_bandeja(fase: FaseChamada) -> String {
    match fase {
        FaseChamada::Chamando => aylis::tr("Cancelar a chamada"),
        _ => aylis::tr("Sair da chamada"),
    }
}

/// Os outros da chamada (sem `eu`), pelos nomes dos dados, na ordem do servidor. Antes de os
/// dados chegarem, nada.
pub fn texto_de_para_quem(estado: &EstadoChamada, eu: Option<i64>) -> String {
    let Some(dados) = &estado.dados else {
        return String::new();
    };
    let nomes: Vec<&str> = dados
        .participantes
        .iter()
        .filter(|p| Some(p.usuario_id) != eu)
        .map(|p| p.nome.trim())
        .filter(|nome| !nome.is_empty())
        .collect();
    nomes.join(", ")
}

/// O "×": a janela vai para a barra de tarefas (o `on_close_query` já recusou o fechar).
pub fn minimizar(ui: &mut Ui, form: ComponentId) {
    if aberta(ui) == Some(form) {
        ui.window_command(form, WindowCommand::Minimize);
        tracing::info!("a janela de chamando foi para a barra de tarefas pelo ×: a chamada continua");
    }
}

/// Solta o form (sem o `close`: a principal fica onde está) e os itens dele que estão na bandeja.
fn fechar(ui: &mut Ui) {
    let Chamando { aberta, na_bandeja } = std::mem::take(ui.extension::<Chamando>());
    let Some(form) = aberta else {
        return;
    };
    let mut soltar = na_bandeja;
    soltar.push(form);
    ui.free_many(&soltar);
    tracing::info!("a janela de chamando fechou");
}
