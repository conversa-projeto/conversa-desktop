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

use aylis::prelude::*;

use super::ligacao;
use crate::generated::{FrmSoltarArquivos, FrmSoltarArquivosComponents};

/// A camada de soltar, criada na primeira conversa aberta (no `Ui`, como o chat aberto).
#[derive(Default)]
struct CamadaDeSoltar(Option<FrmSoltarArquivosComponents>);

/// Põe a camada na `zona`, escondida, se ainda não estiver lá. O chat que entra depois dela vai
/// para baixo dela ([`por_o_chat_embaixo`]).
pub(super) fn preparar(ui: &mut Ui, zona: ComponentId) -> Result<(), aylis::Error> {
    if camada(ui).is_some() {
        return Ok(());
    }
    let c = FrmSoltarArquivos::create_in(ui, zona)?;
    c.form.set_align(ui, aylis::prelude::Align::Client);
    c.form.set_visible(ui, false);
    ui.extension::<CamadaDeSoltar>().0 = Some(c);
    Ok(())
}

/// O chat `form`, recém-criado na zona, fica embaixo da camada (o primeiro dos filhos da zona é
/// pintado primeiro).
pub(super) fn por_o_chat_embaixo(ui: &mut Ui, form: ComponentId) -> Result<(), aylis::Error> {
    ui.set_child_index(form, 0)?;
    Ok(())
}

/// A camada que está na zona, se houver.
fn camada(ui: &Ui) -> Option<FrmSoltarArquivosComponents> {
    ui.extension_ref::<CamadaDeSoltar>()
        .and_then(|c| c.0)
        .filter(|c| ui.contains(c.form.id))
}

/// Mostra (arquivos passando por cima da conversa: o `on_file_enter` da zona) ou esconde (saíram,
/// foram soltos ou o arrasto acabou: o `on_file_leave`) a camada "Solte para enviar o arquivo".
pub fn mostrar_a_camada(ui: &mut Ui, mostrar: bool) {
    if let Some(c) = camada(ui) {
        c.form.set_visible(ui, mostrar);
    }
}

/// À mostra agora (para os testes).
pub fn camada_a_mostra(ui: &Ui) -> bool {
    camada(ui).is_some_and(|c| c.form.visible(ui))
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
