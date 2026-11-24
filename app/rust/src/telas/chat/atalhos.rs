//! Os atalhos de emoji no campo de mensagem (TODO 7.29, FC-515, ENV-02; W
//! `utils/emojiAtalhos.ts` e o `MessageInput.vue`; K `transformacaoDoCampo`): o `:)` seguido de um
//! espaço ou de uma quebra vira 🙂 na hora, fora de código; no envio, o que ficou no fim também
//! (`ligacao::enviar`). As regras estão em `conversa_modelo::atalhos_de_emoji`.
//!
//! Como no Kotlin, só quando o texto cresce (o digitado e o colado): apagar até um `:) ` antigo
//! não o troca.

use std::collections::HashMap;

use aylis::controls::Memo;
use aylis::prelude::*;
use conversa_modelo::atalhos_de_emoji::substituir_atalho_antes_do_cursor;

use crate::generated::FrmChatComponents;

/// O tamanho do texto de cada campo na última mudança (em caracteres): o texto que cresceu é o
/// digitado (ou o colado).
#[derive(Default)]
struct TamanhoDosCampos(HashMap<ComponentId, usize>);

/// O texto do campo do chat `c` acabou de mudar: o atalho fechado logo antes do cursor (sem
/// seleção) vira o emoji, sem disparar outro `on_change`, e o cursor fica depois do espaço.
/// `true` se trocou.
pub(crate) fn trocar_no_campo(ui: &mut Ui, c: &FrmChatComponents) -> bool {
    let campo = c.memMensagem;
    let Some((texto, cursor, selecionado)) = ui
        .get::<Memo>(campo.id)
        .map(|m| (m.text.clone(), m.sel_start(), m.sel_length() > 0))
    else {
        return false;
    };
    let tamanho = texto.chars().count();
    let antes = ui
        .extension::<TamanhoDosCampos>()
        .0
        .insert(campo.id, tamanho)
        .unwrap_or(0);
    if selecionado || tamanho <= antes {
        return false;
    }
    let Some(troca) = substituir_atalho_antes_do_cursor(&texto, cursor) else {
        return false;
    };
    ui.without_change_events(|ui| campo.set_text(ui, troca.texto.as_str()));
    if let Some(memo) = ui.get_mut::<Memo>(campo.id) {
        memo.select(troca.cursor, troca.cursor);
    }
    let novo = troca.texto.chars().count();
    ui.extension::<TamanhoDosCampos>().0.insert(campo.id, novo);
    true
}
