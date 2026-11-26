//! O que mexe na janela da chamada recebida (o `frmChamadaRecebida`) e no toast dela (TODO 6.7).
//!
//! - a janela abre quando a chamada **toca de verdade** (os dados chegaram: o
//!   `EstadoChamada::tocando`) e fecha quando deixa de tocar (atendi, recusei, atenderam ou
//!   recusaram noutro aparelho, ela acabou, passaram os 45 s, a pessoa saiu do computador). Uma
//!   chamada nova no lugar da outra troca a janela;
//! - ela abre **sem dona** (`show_owned` com `None`) e **sem roubar o teclado** (o
//!   `activate_on_show` do form desligado), no topo: aparece com a principal minimizada ou só na
//!   bandeja. Fechar é soltar o form (`ui.free`), sem o `close`, que traria a principal para a
//!   frente;
//! - o "×" só esconde (o `close_action` do form é o padrão, esconder): o toque continua, e o toast
//!   a traz de volta, agora com o foco (foi a pessoa quem pediu);
//! - ao abrir, o botão da principal pisca (o `nao_perturbe::chamada_recebida`, que diz também se o
//!   toque sai); o toast só sai junto do toque (no silêncio, só pisca) e com o serviço de
//!   notificações do sistema (sem ele, o Aylis mostraria o texto dentro da janela);
//! - os botões, da janela e do toast, só pedem ao gerenciador: quem fecha é o estado.

use aylis::prelude::*;
use conversa_chamada::EstadoChamada;
use conversa_modelo::chamada::TipoChamada;
use conversa_modelo::nao_perturbe::AvisoDaChamada;

use super::{
    ACAO_ATENDER, ACAO_RECUSAR, ID_DO_TOAST, acoes_do_toast, corpo_do_toast, gerenciador, icone_do_tipo,
    texto_de_quem_liga, texto_do_tipo,
};
use crate::generated::FrmChamadaRecebida;
use crate::telas::principal::barra_de_tarefas::piscar_pela_chamada;
use crate::telas::principal::nao_perturbe;

/// O que a linha do "Atender só assistindo" ocupa (os 32 dela e os 12 da margem de cima): na
/// chamada de áudio ela some, e a janela encolhe isto.
const ALTURA_DO_SO_ASSISTIR: f64 = 44.0;

/// A janela da recebida aberta, no `Ui`.
#[derive(Default)]
struct Recebida {
    /// O form e a chamada dele.
    aberta: Option<(ComponentId, i64)>,
    /// O toast está na central de notificações.
    toast: bool,
}

/// A janela aberta agora e a chamada dela (para os testes e a 6.13).
pub fn aberta(ui: &Ui) -> Option<(ComponentId, i64)> {
    ui.extension_ref::<Recebida>()?.aberta
}

/// O estado do gerenciador mudou (pela ponte da janela principal).
pub fn ao_mudar(ui: &mut Ui, estado: &EstadoChamada) {
    let tocando = estado.chamada_id.filter(|_| estado.tocando());
    match (tocando, aberta(ui)) {
        // Os dados mudaram com ela tocando (um nome que chegou): a janela acompanha.
        (Some(id), Some((form, aberta_id))) if id == aberta_id => preencher(ui, form, estado),
        (Some(id), outra) => {
            if outra.is_some() {
                fechar(ui);
            }
            abrir(ui, id, estado);
        }
        (None, Some(_)) => fechar(ui),
        (None, None) => {}
    }
}

fn abrir(ui: &mut Ui, id: i64, estado: &EstadoChamada) {
    let form = match ui.create_form_instance("frmChamadaRecebida") {
        Ok(form) => form,
        Err(erro) => {
            tracing::warn!(chamada = id, %erro, "a janela da chamada recebida não abriu");
            return;
        }
    };
    preencher(ui, form, estado);
    if let Err(erro) = ui.show_owned(form, None) {
        tracing::warn!(chamada = id, %erro, "a janela da chamada recebida não apareceu");
        ui.free(form);
        return;
    }
    ui.extension::<Recebida>().aberta = Some((form, id));
    // Pisca sempre; o toque e o toast, só fora do silêncio (ou com a escolha de tocar nele).
    let aviso = nao_perturbe::chamada_recebida(ui);
    let toast = aviso == AvisoDaChamada::TocarEPiscar && mostrar_o_toast(ui, form, estado);
    ui.extension::<Recebida>().toast = toast;
    tracing::info!(chamada = id, toast, "a janela da chamada recebida abriu");
}

/// Os textos, o ícone e o "Atender só assistindo" (só na de vídeo) da chamada.
fn preencher(ui: &mut Ui, form: ComponentId, estado: &EstadoChamada) {
    let Some(c) = FrmChamadaRecebida::components_of(ui, form) else {
        return;
    };
    c.icoTipoRecebida.set_icon(ui, icone_do_tipo(estado.tipo));
    // O nome comprido é cortado com as reticências: a dica mostra a frase inteira.
    let quem = texto_de_quem_liga(estado);
    c.lblQuemLiga.set_hint(ui, quem.clone());
    c.lblQuemLiga.set_text(ui, quem);
    c.lblTipoRecebida.set_text(ui, texto_do_tipo(estado.tipo));
    let video = estado.tipo == TipoChamada::Video;
    if c.lytSoAssistir.visible(ui) != video {
        c.lytSoAssistir.set_visible(ui, video);
        let altura = c.form.height(ui);
        let diferenca = if video {
            ALTURA_DO_SO_ASSISTIR
        } else {
            -ALTURA_DO_SO_ASSISTIR
        };
        c.form.set_height(ui, altura + diferenca);
    }
}

/// O toast com "Atender" e "Recusar" (o contorno da IR-19: o Aylis não tem o cenário de chamada
/// do Windows; o `ongoing` o deixa na tela até a pessoa tocar). Só os ids no registro.
fn mostrar_o_toast(ui: &mut Ui, form: ComponentId, estado: &EstadoChamada) -> bool {
    if ui.services().notifications.is_none() {
        tracing::debug!("sem as notificações do sistema: o toast da chamada não sai");
        return false;
    }
    let Some(c) = FrmChamadaRecebida::components_of(ui, form) else {
        return false;
    };
    c.ntfChamada.set_text(ui, corpo_do_toast(estado));
    c.ntfChamada.set_notification_id(ui, ID_DO_TOAST);
    c.ntfChamada.set_actions(ui, &acoes_do_toast());
    match aylis::controls::Notification::show(ui, c.ntfChamada.id) {
        Ok(()) => true,
        Err(erro) => {
            tracing::warn!(chamada = estado.chamada_id, %erro, "o toast da chamada não apareceu");
            false
        }
    }
}

fn cancelar_o_toast(ui: &mut Ui, form: ComponentId) {
    if let Some(c) = FrmChamadaRecebida::components_of(ui, form)
        && let Err(erro) = aylis::controls::Notification::cancel(ui, c.ntfChamada.id)
    {
        tracing::warn!(%erro, "o toast da chamada não saiu da central de notificações");
    }
}

/// O gerenciador fecha os toasts da chamada (no fim dela); a janela fecha logo depois.
pub fn fechar_o_toast(ui: &mut Ui) {
    let recebida = ui.extension::<Recebida>();
    let (Some((form, _)), true) = (recebida.aberta, recebida.toast) else {
        return;
    };
    recebida.toast = false;
    cancelar_o_toast(ui, form);
}

/// O gerenciador fecha a janela da recebida (no fim da chamada).
pub fn fechar_a_janela(ui: &mut Ui) {
    fechar(ui);
}

/// Tira o toast, para o piscar e solta o form (sem o `close`: a principal fica onde está).
fn fechar(ui: &mut Ui) {
    let recebida = std::mem::take(ui.extension::<Recebida>());
    let Some((form, id)) = recebida.aberta else {
        return;
    };
    if recebida.toast {
        cancelar_o_toast(ui, form);
    }
    piscar_pela_chamada(ui, false);
    ui.free(form);
    tracing::info!(chamada = id, "a janela da chamada recebida fechou");
}

/// O "×" da janela (o `on_close` do form): ela já escondeu; o toque continua.
pub fn escondida_pelo_x(ui: &mut Ui) {
    if let Some((_, id)) = aberta(ui) {
        tracing::info!(
            chamada = id,
            "a janela da chamada recebida escondeu pelo ×: o toque continua"
        );
    }
}

/// O clique no corpo do toast: a janela volta, com o foco. O toast sai com o fim do toque (se o
/// Windows já o tirou da central, o cancelar não acha nada).
pub fn ao_clicar_no_toast(ui: &mut Ui) {
    let Some((form, id)) = aberta(ui) else {
        return;
    };
    let Some(c) = FrmChamadaRecebida::components_of(ui, form) else {
        return;
    };
    // A pessoa pediu a janela: desta vez ela vem com o foco. O form continua sem o
    // `activate_on_show` (a próxima volta sem o foco); o `bring_to_front` do Aylis (o
    // `WindowCommand::BringToFront`, o caminho forçado do Windows) traz esta, depois de a
    // plataforma mostrar a janela (era o contorno da IR-75).
    let mostrou = ui
        .show_owned(form, None)
        .map_err(|erro| erro.to_string())
        .and_then(|()| c.form.bring_to_front(ui));
    match mostrou {
        Ok(()) => tracing::info!(chamada = id, "o toast da chamada trouxe a janela"),
        Err(erro) => tracing::warn!(chamada = id, %erro, "a janela da chamada recebida não voltou"),
    }
}

/// Um botão do toast, pelo identificador.
pub fn ao_tocar_no_botao(ui: &mut Ui, acao: &str) {
    match acao {
        ACAO_ATENDER => atender(ui, false),
        ACAO_RECUSAR => recusar(ui),
        _ => tracing::warn!("botão desconhecido no toast da chamada"),
    }
}

/// "Atender" (ou "Atender só assistindo", com a câmera desligada): o gerenciador entra, e a janela
/// fecha com o estado. Até a 6.4, sem a mídia: a chamada fica ativa sem som (6.8).
pub fn atender(ui: &mut Ui, so_assistir: bool) {
    if let Some(gerenciador) = gerenciador(ui) {
        tracing::info!(so_assistir, "atender a chamada recebida");
        gerenciador.atender(so_assistir);
    }
}

/// "Recusar": um `POST /chamada/recusar` (o gerenciador), e a janela fecha com o estado.
pub fn recusar(ui: &mut Ui) {
    if let Some(gerenciador) = gerenciador(ui) {
        tracing::info!("recusar a chamada recebida");
        gerenciador.recusar();
    }
}
