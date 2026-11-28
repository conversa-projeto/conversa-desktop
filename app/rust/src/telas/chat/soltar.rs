//! Arrastar e soltar arquivos sobre a conversa (4.14, FC-410, GER-04, DSK-17; W
//! `composables/useDragAndDrop.ts` e a camada do `App.vue`).
//!
//! O chat aberto fica dentro da `zonConversa`, a `FileDropZone` do Aylis que ocupa o lugar dele na
//! janela principal (escondida sem conversa: aí, soltar não faz nada, como o `handleFilesDropped`
//! do web sem a conversa ativa). Arquivos passando por cima mostram a camada "Solte para enviar o
//! arquivo" (o `frmSoltarArquivos`, `forms/chat/soltar_arquivos.json`, por cima do chat); soltos,
//! vão para a faixa do campo, na ordem, pelo mesmo caminho dos escolhidos no diálogo, sem enviar.
//!
//! O Aylis não sabe onde o mouse está durante o arrasto do sistema (IR-55: o winit 0.30 não manda
//! a posição no Windows, e o Aylis usa a última posição que o mouse teve na janela). A camada só
//! aparece quando essa posição cai sobre a conversa; o arquivo solto em outro ponto da seção das
//! conversas chega à zona mesmo assim (a procura de reserva do `Ui::drop_files`). O campo é o
//! simplificado (a faixa de anexos, FC-416): o arquivo não entra "no ponto do mouse".

use std::collections::HashMap;

use aylis::prelude::*;

use super::ligacao;
use crate::generated::{FrmPrincipal, FrmSoltarArquivos, FrmSoltarArquivosComponents};

/// A camada de soltar de cada zona (no `Ui`, pelo id da zona): a da principal, criada na primeira
/// conversa aberta, e a de cada janela separada (9.6), que sai com ela.
#[derive(Default)]
struct CamadasDeSoltar(HashMap<ComponentId, FrmSoltarArquivosComponents>);

/// Põe a camada na `zona`, escondida, se ainda não estiver lá. O chat que entra depois dela vai
/// para baixo dela ([`por_o_chat_embaixo`]).
pub(crate) fn preparar(ui: &mut Ui, zona: ComponentId) -> Result<(), aylis::Error> {
    if camada(ui, zona).is_some() {
        return Ok(());
    }
    // As camadas das zonas que já saíram (as janelas separadas fechadas) saem do registro.
    let mortas: Vec<ComponentId> = ui
        .extension_ref::<CamadasDeSoltar>()
        .map(|c| c.0.keys().copied().filter(|z| !ui.contains(*z)).collect())
        .unwrap_or_default();
    let camadas = &mut ui.extension::<CamadasDeSoltar>().0;
    for zona in mortas {
        camadas.remove(&zona);
    }
    let c = FrmSoltarArquivos::create_in(ui, zona)?;
    c.form.set_align(ui, aylis::prelude::Align::Client);
    c.form.set_visible(ui, false);
    ui.extension::<CamadasDeSoltar>().0.insert(zona, c);
    Ok(())
}

/// O chat `form`, recém-criado na zona, fica embaixo da camada (o primeiro dos filhos da zona é
/// pintado primeiro).
pub(crate) fn por_o_chat_embaixo(ui: &mut Ui, form: ComponentId) -> Result<(), aylis::Error> {
    ui.set_child_index(form, 0)?;
    Ok(())
}

/// A camada que está na `zona`, se houver.
fn camada(ui: &Ui, zona: ComponentId) -> Option<FrmSoltarArquivosComponents> {
    ui.extension_ref::<CamadasDeSoltar>()
        .and_then(|c| c.0.get(&zona).copied())
        .filter(|c| ui.contains(c.form.id))
}

/// A zona da janela principal, se houver.
fn zona_da_principal(ui: &Ui) -> Option<ComponentId> {
    FrmPrincipal::components(ui).map(|p| p.zonConversa.id)
}

/// Mostra (arquivos passando por cima da conversa: o `on_file_enter` da zona) ou esconde (saíram,
/// foram soltos ou o arrasto acabou: o `on_file_leave`) a camada "Solte para enviar o arquivo" da
/// janela principal.
pub fn mostrar_a_camada(ui: &mut Ui, mostrar: bool) {
    if let Some(zona) = zona_da_principal(ui) {
        mostrar_a_camada_em(ui, zona, mostrar);
    }
}

/// O [`mostrar_a_camada`] da `zona` (a da principal ou a de uma janela separada, 9.6).
pub fn mostrar_a_camada_em(ui: &mut Ui, zona: ComponentId, mostrar: bool) {
    if let Some(c) = camada(ui, zona) {
        c.form.set_visible(ui, mostrar);
    }
}

/// A da principal à mostra agora (para os testes).
pub fn camada_a_mostra(ui: &Ui) -> bool {
    zona_da_principal(ui).is_some_and(|zona| camada_a_mostra_em(ui, zona))
}

/// A da `zona` à mostra agora (para os testes).
pub fn camada_a_mostra_em(ui: &Ui, zona: ComponentId) -> bool {
    camada(ui, zona).is_some_and(|c| c.form.visible(ui))
}

/// Os arquivos soltos na `zona` (o `on_change` dela leva os que entraram, juntados com `;`): vão
/// para a faixa do campo do chat aberto, sem enviar. A camada já saiu: a zona avisa o fim da
/// passagem antes de receber o arquivo.
pub fn soltar(ui: &mut Ui, zona: ComponentId, juntos: &str) {
    // A zona guarda em `files` os que já entraram e só avisa quando a lista muda: vazia de novo,
    // o mesmo arquivo solto outra vez também chega (a faixa decide se ele entra).
    if let Err(erro) = ui.set_prop_quiet(zona, "files", "") {
        tracing::warn!(%erro, "a zona de soltar não esvaziou");
    }
    if let Some((c, _)) = ligacao::aberto(ui) {
        let juntos = juntos.to_owned();
        ligacao::com_o_vm(ui, c.form.id, move |vm| vm.anexar_soltos(juntos));
    }
}
