//! Colar no campo de mensagem (4.15, FC-412, ENV-11, ENV-09; W `aoColarNoChat`, no
//! `MessageInput.vue`): o Ctrl+V, o Shift+Insert e o "Colar" do menu do campo.
//!
//! Na ordem do web, com o que a área de transferência do Windows tem (o
//! [`AreaDeTransferencia`] do `conversa-sistema`, o contorno da IR-04: o `ClipboardService` do
//! Aylis só lê texto):
//! 1. **os arquivos** copiados no Explorer vão para a faixa do campo, na ordem, pelo mesmo caminho
//!    dos escolhidos no "Anexar" e dos soltos (o campo é o simplificado, FC-416);
//! 2. **o texto**: com cara de código, cercado com a linguagem provável numa linha própria
//!    ([`colagem_de_texto`]); senão, como veio, sem formatação. O `@[Nome](id)` entra no campo
//!    como `@Nome`, já escolhido (a menção da 7.11), e sai como menção no envio. O texto com mais
//!    de 10 linhas abre a janela "Inserir código" já preenchida, com a linguagem provável (7.29;
//!    `telas::chat::codigo`), e o "Cancelar" dela o cola como veio;
//! 3. **a imagem** (a captura de tela, a imagem copiada de um programa) vira
//!    `print-<ms>.png` no cache (o nome do web) e vai para a faixa.
//!
//! A tabela copiada do Excel, do Sheets ou de um CSV (7.32, MSG-26) entra cercada com o ` ```tsv `
//! ou o ` ```csv `, como o código e antes dele ([`colagem_de_texto`], com o `parece_tabela` do
//! `conversa-modelo`). A leitura é fora da tela (o Windows pode esperar o programa que copiou); o
//! colado entra quando ela volta. O texto entra pelo caminho do digitado (`Ui::text_input`):
//! o desfazer, a altura do campo e o `on_change` vêm junto (IR-60).
//!
//! Sem a área do sistema (os testes que não a põem, fora do Windows), o campo fica com o colar do
//! Aylis (só o texto).

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use aylis::controls::Memo;
use aylis::prelude::*;
use conversa_modelo::parece_codigo::{Colagem, colagem_de_texto};
use conversa_sistema::area_de_transferencia::{AreaDeTransferencia, Colado};

use super::{ligacao, mencoes};
use crate::componentes::faixa;
use crate::generated::FrmChat;
use crate::telas;

/// A área de transferência do app (no `Ui`, como o player dos áudios).
#[derive(Default)]
struct AreaDoApp(Option<Arc<dyn AreaDeTransferencia>>);

/// A área de transferência que o colar lê e o "Copiar imagem" do visualizador (4.7) escreve: a do
/// Windows no `main`, a falsa nos testes.
pub fn usar_a_area(ui: &mut Ui, area: Arc<dyn AreaDeTransferencia>) {
    ui.extension::<AreaDoApp>().0 = Some(area);
}

/// A área posta pelo [`usar_a_area`] (`None`: os testes que não a põem, fora do Windows).
pub(crate) fn area(ui: &mut Ui) -> Option<Arc<dyn AreaDeTransferencia>> {
    ui.extension::<AreaDoApp>().0.clone()
}

/// A tecla é o colar: Ctrl+V (com ou sem Shift, que no navegador também cola) e Shift+Insert. O
/// Ctrl+Alt+V é o AltGr+V de alguns teclados: fica com o campo.
pub fn e_o_colar(tecla: &KeyEvent) -> bool {
    let m = tecla.modifiers;
    match tecla.key {
        Key::Char(c) if c.eq_ignore_ascii_case(&'v') => m.ctrl && !m.alt && !m.meta,
        Key::Insert => m.shift && !m.ctrl && !m.alt && !m.meta,
        _ => false,
    }
}

/// Há algo para colar (o "Colar" do menu habilitado): sem a área do sistema, o que o colar do
/// Aylis cola.
pub fn tem_o_que_colar(ui: &mut Ui) -> bool {
    match area(ui) {
        Some(area) => area.tem_algo(),
        None => ui
            .services_mut()
            .clipboard
            .as_mut()
            .and_then(|c| c.get_text())
            .is_some_and(|t| !t.is_empty()),
    }
}

/// O colar no campo do chat `form`: lê a área fora da tela e põe o que veio no campo (o texto) ou
/// na faixa (os arquivos e a imagem). `false`: sem a área do sistema, o campo cola sozinho.
pub fn colar(ui: &mut Ui, form: ComponentId) -> bool {
    let (Some(area), Some(nucleo)) = (area(ui), telas::nucleo(ui)) else {
        return false;
    };
    let poster = ui.poster();
    let cache = nucleo.downloads().cache().cloned();
    nucleo.rt().spawn_blocking(move || match area.ler() {
        Colado::Arquivos(caminhos) => poster.post(move |ui| anexar(ui, form, caminhos)),
        Colado::Texto(texto) => poster.post(move |ui| inserir_o_texto(ui, form, &texto)),
        Colado::Imagem(imagem) => {
            let agora_ms = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX));
            let gravada = cache
                .ok_or_else(|| std::io::Error::other("sem o cache de anexos"))
                .and_then(|cache| cache.guardar_colada(&imagem, agora_ms));
            match gravada {
                Ok(png) => poster.post(move |ui| anexar(ui, form, vec![png])),
                Err(erro) => {
                    tracing::warn!(%erro, "a imagem colada não foi guardada");
                    poster.post(move |ui| {
                        if let Some(c) = FrmChat::components_of(ui, form) {
                            faixa::mostrar_erro(
                                ui,
                                c.bnrErroCampo,
                                &aylis::tr("A imagem colada não pôde ser guardada."),
                            );
                        }
                    });
                }
            }
        }
        Colado::Nada => {}
    });
    true
}

/// Os arquivos (ou a imagem gravada) para a faixa do campo do chat `form`, se ele ainda está
/// aberto.
fn anexar(ui: &mut Ui, form: ComponentId, caminhos: Vec<PathBuf>) {
    ligacao::com_o_vm(ui, form, move |vm| vm.anexar_colados(caminhos));
}

/// O texto colado no cursor do campo do chat `form` (trocando a seleção), como se fosse digitado:
/// o código cercado, o resto como veio.
fn inserir_o_texto(ui: &mut Ui, form: ComponentId, texto: &str) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let campo = c.memMensagem.id;
    if !c.memMensagem.enabled(ui) || !ui.set_focus(campo) {
        return;
    }
    let vazio = ui.get::<Memo>(campo).is_none_or(|m| m.text.is_empty());
    let colagem = colagem_de_texto(texto, vazio);
    let root = ui.root_of(campo);
    match &colagem {
        Colagem::Codigo { linguagem, .. } => {
            tracing::debug!(linguagem, "o texto colado parece código");
            ui.text_input(root, colagem.texto());
        }
        // O `@[Nome](id)` entra como `@Nome`, já escolhido (7.11).
        Colagem::Texto(texto) => {
            let (limpo, escolhidas) = mencoes::texto_colado(texto);
            ui.text_input(root, &limpo);
            mencoes::colou(ui, form, escolhidas);
        }
        // O longo abre a janela "Inserir código" já preenchida (7.29, W `sugerirCodigo`); o
        // "Cancelar" dela o cola como estava ([`inserir_como_veio`]).
        Colagem::Longo { linguagem, codigo } => {
            tracing::debug!(linguagem, "o texto colado é longo: a janela de código");
            super::codigo_no_campo::colou_texto_longo(ui, form, linguagem, codigo);
        }
    }
}

/// O `texto` no cursor do campo do chat `form`, como veio (o "Cancelar" da janela "Inserir código"
/// aberta pelo texto longo; W `fecharCodigo`, o `inserirTexto(colado.codigo)`): o `@[Nome](id)`
/// entra como `@Nome`, como no colar do texto comum.
pub(crate) fn inserir_como_veio(ui: &mut Ui, form: ComponentId, texto: &str) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let campo = c.memMensagem.id;
    if !c.memMensagem.enabled(ui) || !ui.set_focus(campo) {
        return;
    }
    let root = ui.root_of(campo);
    let (limpo, escolhidas) = mencoes::texto_colado(texto);
    ui.text_input(root, &limpo);
    mencoes::colou(ui, form, escolhidas);
}

/// Um atalho do campo pelo caminho da tecla (o "Recortar", o "Copiar" e o "Selecionar tudo" do
/// menu: o `Memo` do Aylis não os tem como métodos, IR-60): o foco vai para o campo, e o Ctrl+letra
/// chega como se fosse teclado.
pub fn teclar_no_campo(ui: &mut Ui, form: ComponentId, letra: char) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let campo = c.memMensagem.id;
    if !ui.set_focus(campo) {
        return;
    }
    let root = ui.root_of(campo);
    let tecla = KeyEvent {
        key: Key::Char(letra),
        modifiers: Modifiers {
            ctrl: true,
            ..Modifiers::default()
        },
        repeat: false,
        ..KeyEvent::default()
    };
    ui.key_down(root, tecla);
    ui.key_up(root, tecla);
}

#[cfg(test)]
mod testes {
    use super::*;

    fn tecla(key: Key, ctrl: bool, shift: bool, alt: bool) -> KeyEvent {
        KeyEvent {
            key,
            modifiers: Modifiers {
                ctrl,
                shift,
                alt,
                meta: false,
                ..Modifiers::default()
            },
            repeat: false,
            ..KeyEvent::default()
        }
    }

    #[test]
    fn o_colar_e_o_ctrl_v_e_o_shift_insert() {
        assert!(e_o_colar(&tecla(Key::Char('v'), true, false, false)));
        assert!(e_o_colar(&tecla(Key::Char('V'), true, true, false)), "Ctrl+Shift+V");
        assert!(e_o_colar(&tecla(Key::Insert, false, true, false)));
        assert!(!e_o_colar(&tecla(Key::Char('v'), false, false, false)), "o v digitado");
        assert!(!e_o_colar(&tecla(Key::Char('v'), true, false, true)), "o AltGr+V");
        assert!(!e_o_colar(&tecla(Key::Insert, false, false, false)), "o Insert sozinho");
        assert!(
            !e_o_colar(&tecla(Key::Insert, true, false, false)),
            "o Ctrl+Insert copia"
        );
        assert!(!e_o_colar(&tecla(Key::Char('c'), true, false, false)));
    }
}
