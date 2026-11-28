//! O botão da janela principal piscando na barra de tarefas (5.6, FC-616, DSK-11): algumas vezes
//! na mensagem nova com a janela sem o foco, e sem parar na chamada recebida, até atender ou
//! recusar (a Etapa 6 chama o [`piscar_pela_chamada`]). O contador do botão fica no `ligacao`.
//!
//! O Aylis ainda não pisca (IR-20): o contorno é o `FlashWindowEx` pelo `hwnd` do form, no
//! `conversa-sistema` (`piscar`), atrás do *trait* `PiscarJanela`. O `main` liga o do sistema com
//! o `hwnd` do Aylis ([`usar_o_piscar`]); os testes, o `PiscarFalso` com um `hwnd` de mentira. Sem
//! nada ligado (os outros testes de tela), nada pisca.
//!
//! O selo do contador com a descrição acessível (DSK-15; o contorno da IR-61): o Aylis põe o selo
//! do `badge` do `tskBarra` com o próprio número como descrição, e o Narrador lê "3". O app põe o
//! mesmo ícone por cima, pelo `SetOverlayIcon` do `conversa-sistema` (`selo`), com a frase ("3
//! mensagens não lidas", [`descricao_do_selo`]), um pouco depois de o Aylis pôr o dele
//! ([`ESPERA_DO_SELO_MS`]): quando o número muda e quando um botão nasce na barra (o Aylis refaz
//! então os selos). O `main` liga o do sistema ([`usar_o_selo`]); os testes, um falso.

use std::sync::Arc;

use aylis::prelude::*;
use conversa_dados::Aviso;
use conversa_sistema::piscar::{Piscada, PiscarJanela};
use conversa_sistema::selo::SeloDaBarra;

use crate::generated::FrmPrincipal;

/// O `HWND` (como número) da janela de um form: no app, o `aylis::platform::win::hwnd`; `None`
/// antes de a janela existir.
pub type HwndDoForm = fn(ComponentId) -> Option<isize>;

/// O piscar ligado pelo `main` (ou pelo teste), na extensão do `Ui`.
#[derive(Default)]
struct PiscarDoApp(Option<(Arc<dyn PiscarJanela>, HwndDoForm)>);

/// Liga o piscar: quem pisca e como achar o `hwnd` da janela.
pub fn usar_o_piscar(ui: &mut Ui, piscar: Arc<dyn PiscarJanela>, hwnd: HwndDoForm) {
    ui.extension::<PiscarDoApp>().0 = Some((piscar, hwnd));
}

/// O piscar ligado e o `hwnd` da janela principal, se os dois existem.
fn da_principal(ui: &Ui) -> Option<(Arc<dyn PiscarJanela>, isize)> {
    let (piscar, hwnd) = ui.extension_ref::<PiscarDoApp>()?.0.clone()?;
    let principal = FrmPrincipal::components(ui)?.form.id;
    Some((piscar, hwnd(principal)?))
}

/// O aviso do núcleo (2.11): o lote que avisa pisca o botão algumas vezes, se a pessoa não está
/// olhando a janela (sem o foco, minimizada ou na bandeja). O botão fica aceso até a janela vir
/// para a frente (o Windows apaga sozinho). A conversa aberta com a janela focada nem avisa; outra
/// conversa, com a janela focada, avisa e não pisca.
pub fn ao_avisar(ui: &mut Ui, aviso: &Aviso) {
    let Aviso::Mostrar(conversas) = aviso else {
        return;
    };
    if conversas.is_empty() {
        return;
    }
    let olhando = FrmPrincipal::components(ui).is_some_and(|c| crate::telas::olhando_para(ui, c.form.id));
    if olhando {
        return;
    }
    if let Some((piscar, hwnd)) = da_principal(ui) {
        piscar.piscar(hwnd, Piscada::Algumas);
    }
}

/// A chamada recebida (Etapa 6): `tocando` pisca sem parar, mesmo com a janela focada; ao atender,
/// recusar ou perder a chamada, para e apaga o botão.
pub fn piscar_pela_chamada(ui: &mut Ui, tocando: bool) {
    let Some((piscar, hwnd)) = da_principal(ui) else {
        return;
    };
    if tocando {
        piscar.piscar(hwnd, Piscada::Continua);
    } else {
        piscar.parar(hwnd);
    }
}

/// Quanto o selo daqui espera depois de o contador mudar ou de um botão nascer na barra: o Aylis
/// refaz o dele (com o número como descrição) no fim da volta do laço, e o daqui vai por cima.
pub const ESPERA_DO_SELO_MS: u64 = 150;

/// Como ouvir a mensagem `TaskbarButtonCreated` da janela principal (no app, o
/// [`gancho_do_windows`]): liga e devolve o número do gancho.
pub type OuvirOBotaoCriado = fn(ComponentId, Poster) -> u64;

/// O selo com a descrição (DSK-15; o contorno da IR-61), na extensão do `Ui`.
#[derive(Default)]
struct SeloDoApp {
    ligado: Option<(Arc<dyn SeloDaBarra>, HwndDoForm, Option<OuvirOBotaoCriado>)>,
    /// O form em que o gancho do botão criado já entrou.
    gancho: Option<ComponentId>,
    /// As não lidas de agora (o total do núcleo, sem as arquivadas).
    nao_lidas: i64,
    /// O `set_timeout` que ainda vai pôr o selo.
    espera: Option<u64>,
}

/// Liga o selo com a descrição: quem o põe, como achar o `hwnd` da janela e como ouvir o botão da
/// janela nascer na barra (`None` nos testes, que chamam o [`aplicar_o_selo`]).
pub fn usar_o_selo(ui: &mut Ui, selo: Arc<dyn SeloDaBarra>, hwnd: HwndDoForm, gancho: Option<OuvirOBotaoCriado>) {
    ui.extension::<SeloDoApp>().ligado = Some((selo, hwnd, gancho));
    ligar_o_gancho(ui);
}

/// O que o Narrador lê no selo (o texto é regra, sem o Windows): "1 mensagem não lida" e "N
/// mensagens não lidas", com o mesmo número do selo ("99+ mensagens não lidas" acima de 99); sem
/// não lidas, nada (o selo some).
pub fn descricao_do_selo(nao_lidas: i64) -> Option<String> {
    let contador = super::texto_do_contador(nao_lidas)?;
    Some(if nao_lidas == 1 {
        aylis::tr("1 mensagem não lida")
    } else {
        aylis::tr_with("{0} mensagens não lidas", &[&contador])
    })
}

/// As não lidas mudaram (o [`super::ligacao`], junto do `badge` do `tskBarra`): o selo com a
/// descrição vai depois do do Aylis.
pub fn mostrar_o_selo(ui: &mut Ui, nao_lidas: i64) {
    ui.extension::<SeloDoApp>().nao_lidas = nao_lidas;
    ligar_o_gancho(ui);
    agendar_o_selo(ui);
}

/// O Aylis refez o selo dele, com o número (um botão nasceu na barra: o `TaskbarButtonCreated` da
/// principal ou da chamada; ou as cores mudaram): o daqui vai de novo, por cima.
pub fn refazer_o_selo(ui: &mut Ui) {
    agendar_o_selo(ui);
}

fn ligar_o_gancho(ui: &mut Ui) {
    let Some(principal) = FrmPrincipal::components(ui).map(|c| c.form.id) else {
        return;
    };
    let Some(SeloDoApp {
        ligado: Some((_, _, Some(ouvir))),
        gancho,
        ..
    }) = ui.extension_ref::<SeloDoApp>()
    else {
        return;
    };
    if *gancho == Some(principal) {
        return;
    }
    let ouvir = *ouvir;
    let _numero = ouvir(principal, ui.poster());
    ui.extension::<SeloDoApp>().gancho = Some(principal);
}

fn agendar_o_selo(ui: &mut Ui) {
    if ui.extension_ref::<SeloDoApp>().is_none_or(|s| s.ligado.is_none()) {
        return;
    }
    if let Some(antes) = ui.extension::<SeloDoApp>().espera.take() {
        ui.clear_timeout(antes);
    }
    let espera = ui.set_timeout(ESPERA_DO_SELO_MS, aplicar_o_selo);
    ui.extension::<SeloDoApp>().espera = Some(espera);
}

/// Põe o selo de agora no botão da janela principal: o mesmo ícone do Aylis (o número na cor do
/// `badge_color` do `tskBarra`) com a [`descricao_do_selo`]; sem não lidas, tira. Sem o selo ligado
/// ou sem a janela, nada.
pub fn aplicar_o_selo(ui: &mut Ui) {
    let Some(guardado) = ui.extension_ref::<SeloDoApp>() else {
        return;
    };
    let (Some((selo, hwnd, _)), nao_lidas) = (guardado.ligado.clone(), guardado.nao_lidas) else {
        return;
    };
    ui.extension::<SeloDoApp>().espera = None;
    let Some(c) = FrmPrincipal::components(ui) else {
        return;
    };
    let Some(janela) = hwnd(c.form.id) else {
        return;
    };
    let (Some(contador), Some(descricao)) = (super::texto_do_contador(nao_lidas), descricao_do_selo(nao_lidas)) else {
        selo.definir(janela, None);
        return;
    };
    let cor = c.tskBarra.badge_color(ui);
    let icone =
        conversa_sistema::selo::desenhar(&contador, [cor.r, cor.g, cor.b], conversa_sistema::selo::LADO_DO_SELO);
    if !selo.definir(janela, Some((&icone, &descricao))) {
        tracing::debug!("o selo com a descrição não foi: fica o do Aylis, com o número");
    }
}

/// O gancho do Windows: a mensagem `TaskbarButtonCreated` da janela principal, pelo `on_message` do
/// Aylis, chama o [`refazer_o_selo`] na tela (o gancho não recebe o `Ui`).
#[cfg(windows)]
pub fn gancho_do_windows() -> OuvirOBotaoCriado {
    fn ouvir(form: ComponentId, poster: Poster) -> u64 {
        aylis::platform::win::on_message(form, move |m| {
            if conversa_sistema::miniatura::e_o_botao_criado(m.message) {
                poster.post(refazer_o_selo);
            }
            aylis::platform::win::MessageReply::Default
        })
    }
    ouvir
}

#[cfg(test)]
mod testes {
    use super::descricao_do_selo;

    #[test]
    fn a_descricao_do_selo_diz_quantas_nao_lidas() {
        assert_eq!(descricao_do_selo(0), None);
        assert_eq!(descricao_do_selo(-2), None);
        assert_eq!(descricao_do_selo(1).as_deref(), Some("1 mensagem não lida"));
        assert_eq!(descricao_do_selo(3).as_deref(), Some("3 mensagens não lidas"));
        assert_eq!(descricao_do_selo(99).as_deref(), Some("99 mensagens não lidas"));
        assert_eq!(descricao_do_selo(100).as_deref(), Some("99+ mensagens não lidas"));
        assert_eq!(descricao_do_selo(1500).as_deref(), Some("99+ mensagens não lidas"));
    }
}
