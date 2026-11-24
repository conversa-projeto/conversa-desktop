//! O zoom da interface (TODO 8.21, FC-820, DSK-27): Ctrl+=, Ctrl+−, Ctrl+0 e Ctrl+roda deixam
//! tudo maior ou menor em todas as janelas do app, sem mudar o tamanho delas (o layout se refaz no
//! espaço que a janela já tem), e o zoom escolhido volta na próxima abertura.
//!
//! Quem faz é o Aylis: o `Ui::set_zoom_keys` liga as teclas e a roda (de 10 em 10%, de 25% a 500%;
//! o Ctrl+0 volta a 100%) na plataforma, para todas as janelas, e o `Ui::set_zoom` muda o zoom do
//! app inteiro. O app põe o zoom guardado antes da primeira janela ([`preparar`]) e guarda o novo
//! quando ele muda ([`conferir`]), dentro dos limites do app (`conversa_modelo::zoom`: de 50% a
//! 300%).
//!
//! **IR-116:** a plataforma muda o zoom sem avisar o app (a tecla e a roda não chegam a ele, e o
//! `take_zoom_changed` é da plataforma). O contorno é o `tmrZoom` do `principal.json`, de 1 em 1
//! s, que confere o zoom de agora e guarda o que mudou (ler um número; nada vai ao disco sem
//! mudança).

use aylis::prelude::*;
use conversa_modelo::zoom::{fator_do_percentual, fora_dos_limites, percentual_do_fator};

/// Antes da primeira janela (o `montar` do app): liga as teclas e a roda do zoom e põe o zoom
/// guardado (sem o núcleo, o normal).
pub fn preparar(ui: &mut Ui) {
    ui.set_zoom_keys(true);
    if let Some(nucleo) = crate::telas::nucleo(ui) {
        ui.set_zoom(fator_do_percentual(nucleo.zoom().percentual()));
    }
}

/// O tique do `tmrZoom` (o contorno da IR-116): o zoom fora dos limites do app volta ao limite, e
/// o de agora vai às preferências se mudou (o núcleo não grava o mesmo de novo).
pub fn conferir(ui: &mut Ui) {
    let fator = ui.zoom();
    let percentual = percentual_do_fator(fator);
    if fora_dos_limites(fator) {
        ui.set_zoom(fator_do_percentual(percentual));
    }
    if let Some(nucleo) = crate::telas::nucleo(ui) {
        nucleo.zoom().definir(percentual);
    }
}
