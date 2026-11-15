//! O botão da janela principal piscando na barra de tarefas (5.6, FC-616, DSK-11): algumas vezes
//! na mensagem nova com a janela sem o foco, e sem parar na chamada recebida, até atender ou
//! recusar (a Etapa 6 chama o [`piscar_pela_chamada`]). O contador do botão fica no `ligacao`.
//!
//! O Aylis ainda não pisca (IR-20): o contorno é o `FlashWindowEx` pelo `hwnd` do form, no
//! `conversa-sistema` (`piscar`), atrás do *trait* `PiscarJanela`. O `main` liga o do sistema com
//! o `hwnd` do Aylis ([`usar_o_piscar`]); os testes, o `PiscarFalso` com um `hwnd` de mentira. Sem
//! nada ligado (os outros testes de tela), nada pisca.

use std::sync::Arc;

use aylis::prelude::*;
use conversa_dados::Aviso;
use conversa_sistema::piscar::{Piscada, PiscarJanela};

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
