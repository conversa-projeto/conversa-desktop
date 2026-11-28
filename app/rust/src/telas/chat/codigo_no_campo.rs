//! O código no campo de mensagem e o botão "Emoji" (TODO 7.29, 7.31, 7.28 e 4.15; FC-515, FC-526,
//! FC-418, FC-412; ENV-10, ENV-28, ENV-03, ENV-09; W `CodigoModal.vue`, `editor/PecaCodigo.vue`, o
//! `onEnviarCodigo`, o `onInserirCodigo`, o `sugerirCodigo` e o `inserirEmoji` do
//! `MessageInput.vue`; K `InserirCodigo.kt`):
//!
//! - **"+" › "Código"** (sem permissão própria, como no web) abre a janela "Inserir código"
//!   (`frmInserirCodigo`): a linguagem (a lista do web) e o editor (o `Memo` com o realce e os
//!   números das linhas; o CodeMirror do web). "Enviar" manda o bloco ``` sozinho, na hora
//!   ([`ChatViewModel::enviar_codigo`](super::ChatViewModel::enviar_codigo)); "Inserir na
//!   mensagem" (e o Ctrl+Enter) põe a peça no campo; o Esc, o × e o "Cancelar" fecham sem nada;
//! - **a peça no campo:** o campo rico (ENV-28, a IR-30; [`super::pecas`]): a peça entra no cursor,
//!   no meio do texto, como no web. Ela mostra a linguagem, o total de linhas e as quatro
//!   primeiras, com "Editar código" (a mesma janela, com "Salvar") e "Remover código"; o Backspace
//!   também a tira, e o Ctrl+Z a devolve. No envio, cada peça vai como um texto ``` só dela, na
//!   ordem do campo (W `blocosDoDocumento`). O botão de enviar aparece com uma peça, mesmo com o
//!   campo vazio;
//! - **o texto colado com mais de 10 linhas** abre a janela já preenchida, com a linguagem provável
//!   ([`colou_texto_longo`]); o "Cancelar" cola o texto como estava (a janela é só uma sugestão);
//! - **"Emoji"** abre o seletor do Aylis (o mesmo das reações, com os "Recentes" da conta) acima do
//!   botão; o escolhido entra no cursor do campo, como digitado. A bandeira não entra (IR-13: o
//!   grupo ainda aparece; pedido 11 ao Aylis). Sem a permissão `emoji`, o botão some.

use aylis::controls::Popover;
use aylis::prelude::*;
use conversa_modelo::codigo_no_campo::{
    CodigoNoCampo, bloco_de_codigo, linguagem_inicial, linguagens_da_janela, realce_do_editor, tem_codigo,
};
use conversa_modelo::permissoes::codigo as permissao;

use super::{colar, ligacao, pecas};
use crate::componentes::seletor_de_emojis;
use crate::generated::chat_inserir_codigo::Data;
use crate::generated::{FrmChat, FrmChatComponents, FrmInserirCodigo, FrmInserirCodigoComponents};
use crate::telas;

/// De onde veio o código da janela.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Origem {
    /// O "+" › "Código": a janela vazia.
    #[default]
    Novo,
    /// O texto longo colado (4.15, W `codigoColado`): o "Cancelar" cola o `texto` como estava.
    Colado(String),
    /// O "Editar código" da peça `chave` do campo (W `codigoEditando`): só o "Salvar".
    Editando(String),
}

/// O botão que fechou a janela.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Escolha {
    /// "Enviar": o bloco vai sozinho, na hora.
    Enviar,
    /// "Inserir na mensagem" (e o Ctrl+Enter): a peça no campo.
    Inserir,
    /// "Salvar" (editando): a peça troca.
    Salvar,
}

/// A janela aberta agora, no `Ui` (uma por vez: ela é modal).
#[derive(Default)]
struct JanelaAberta(Option<ComponentId>);

/// A janela "Inserir código" aberta (para os testes e para não abrir duas).
pub fn janela(ui: &Ui) -> Option<FrmInserirCodigoComponents> {
    let form = ui.extension_ref::<JanelaAberta>()?.0?;
    FrmInserirCodigo::components_of(ui, form)
}

/// As peças de código no campo do chat `form`, na ordem do texto.
pub fn pecas(ui: &Ui, form: ComponentId) -> Vec<CodigoNoCampo> {
    pecas::no_campo(ui, form)
        .into_iter()
        .filter_map(|p| match p.tipo {
            pecas::TipoDaPeca::Codigo(codigo) => Some(codigo),
            _ => None,
        })
        .collect()
}

/// Liga o que o form do chat `c` não liga sozinho: o "+" › "Código", o botão "Emoji" e o seletor
/// dele (os eventos dos popovers vão pelo código: IR-73).
pub(crate) fn ligar(ui: &mut Ui, c: &FrmChatComponents) {
    let form = c.form.id;
    pecas::esvaziar(ui, form);
    ui.on(c.mniCodigo.id, "on_click", move |ui, _, _| {
        // Depois do clique: o menu fecha, e a janela modal abre fora do evento dele.
        ui.poster().post(move |ui| {
            if ui.contains(form)
                && let Err(erro) = abrir(ui, form, Origem::Novo, "", "")
            {
                tracing::warn!(%erro, "a janela de código não abriu");
            }
        });
    });
    ui.on(c.btnEmojiDoCampo.id, "on_click", move |ui, _, _| {
        abrir_os_emojis(ui, form)
    });
    let seletor = c.pkrEmojiDoCampo;
    ui.on(c.pkrEmojiDoCampo.id, "on_select", move |ui, _, args| {
        if let EventArgs::Text(emoji) = args
            && seletor_de_emojis::usou(ui, seletor, emoji)
        {
            inserir_o_emoji(ui, form, emoji);
        }
    });
    let lista = c.popEmojiDoCampo.id;
    ui.on(c.pkrEmojiDoCampo.id, "on_key_down", move |ui, _, args| {
        if let EventArgs::Key(tecla) = args
            && tecla.key == Key::Escape
        {
            ui.reply("handled", true);
            Popover::close(ui, lista);
            focar_o_campo(ui, form);
        }
    });
    mostrar_o_emoji(ui, c);
}

/// O chat `form` fechou: as peças saem, o seletor de emoji fecha (fica na raiz da janela, IR-73),
/// e a janela de código aberta por ele fecha sem nada.
pub(crate) fn fechou(ui: &mut Ui, form: ComponentId) {
    pecas::fechou(ui, form);
    if let Some(c) = FrmChat::components_of(ui, form)
        && Popover::is_open(ui, c.popEmojiDoCampo.id)
    {
        Popover::close(ui, c.popEmojiDoCampo.id);
    }
    if let Some(v) = janela(ui) {
        let do_chat = ui
            .form_instance_mut::<FrmInserirCodigo>(v.form.id)
            .is_some_and(|frm| frm.data.chat == Some(form));
        if do_chat {
            // Sem o chat, o texto colado não tem para onde voltar.
            ui.with_form::<FrmInserirCodigo>(v.form.id, |frm, _| frm.data.origem = Origem::Novo);
            ui.set_modal_result(v.form.id, ModalResult::Cancel);
        }
    }
}

/// O texto longo colado no campo do chat `form` (4.15, ENV-09; W `sugerirCodigo`): a janela abre
/// já preenchida, com a `linguagem` provável; o "Cancelar" cola o `codigo` como estava.
pub(crate) fn colou_texto_longo(ui: &mut Ui, form: ComponentId, linguagem: &str, codigo: &str) {
    if let Err(erro) = abrir(ui, form, Origem::Colado(codigo.to_owned()), linguagem, codigo) {
        tracing::warn!(%erro, "a janela de código não abriu: o texto colado entra como veio");
        colar::inserir_como_veio(ui, form, codigo);
    }
}

/// Abre a janela para o chat `chat`, com o `codigo` e a `linguagem` (vazia: "texto"). Com outra
/// janela aberta, nada.
pub(crate) fn abrir(
    ui: &mut Ui,
    chat: ComponentId,
    origem: Origem,
    linguagem: &str,
    codigo: &str,
) -> Result<(), aylis::Error> {
    if janela(ui).is_some() {
        return Ok(());
    }
    let form = ui.create_form_instance("frmInserirCodigo")?;
    let Some(v) = FrmInserirCodigo::components_of(ui, form) else {
        ui.free(form);
        return Err(aylis::tr("A janela de código não abriu.").into());
    };
    let editando = matches!(origem, Origem::Editando(_));
    ui.with_form::<FrmInserirCodigo>(form, move |frm, _| {
        frm.data.chat = Some(chat);
        frm.data.origem = origem;
        frm.data.escolha = None;
    });
    // W `editando ? 'Editar código' : 'Inserir código'` e o `editando ? 'Salvar' : 'Enviar'`.
    if editando {
        v.lblTituloCodigo.set_text(ui, aylis::tr("Editar código"));
        v.btnEnviarCodigo.set_text(ui, aylis::tr("Salvar"));
        v.btnInserirCodigo.set_visible(ui, false);
    }
    let inicial = linguagem_inicial(linguagem).to_owned();
    let linguagens = linguagens_da_janela(&inicial);
    let indice = linguagens.iter().position(|l| *l == inicial).unwrap_or(0);
    v.cbxLinguagemCodigo.set_items(ui, linguagens.as_slice());
    v.cbxLinguagemCodigo
        .set_item_index(ui, i64::try_from(indice).unwrap_or(0));
    ui.without_change_events(|ui| v.memCodigo.set_text(ui, codigo));
    v.memCodigo.set_syntax(ui, realce_do_editor(&inicial));
    conferir(ui, &v);
    ui.show_modal(form, move |ui, resultado| {
        ui.extension::<JanelaAberta>().0 = None;
        let pedido =
            FrmInserirCodigo::components_of(ui, form).map(|v| (linguagem_escolhida(ui, &v), v.memCodigo.text(ui)));
        let estado = ui.form_instance_mut::<FrmInserirCodigo>(form).and_then(|frm| {
            Some((
                frm.data.chat?,
                std::mem::take(&mut frm.data.origem),
                frm.data.escolha.take(),
            ))
        });
        ui.free(form);
        let Some((chat, origem, escolha)) = estado else {
            return;
        };
        let escolha = escolha.filter(|_| matches!(resultado, ModalResult::Ok));
        depois_de_fechar(ui, chat, origem, escolha, pedido);
    })?;
    ui.extension::<JanelaAberta>().0 = Some(form);
    ui.set_focus(v.memCodigo.id);
    Ok(())
}

/// A linguagem escolhida na janela `v` (a do índice; sem escolha, "texto").
fn linguagem_escolhida(ui: &Ui, v: &FrmInserirCodigoComponents) -> String {
    let itens = v.cbxLinguagemCodigo.items(ui);
    usize::try_from(v.cbxLinguagemCodigo.item_index(ui))
        .ok()
        .and_then(|i| itens.get(i).cloned())
        .unwrap_or_else(|| linguagem_inicial("").to_owned())
}

/// A janela do chat `chat` fechou com a `escolha` (`None`: o Esc, o × ou o "Cancelar") e o
/// `pedido` (a linguagem e o código).
fn depois_de_fechar(
    ui: &mut Ui,
    chat: ComponentId,
    origem: Origem,
    escolha: Option<Escolha>,
    pedido: Option<(String, String)>,
) {
    if !ui.contains(chat) {
        return;
    }
    let pedido = pedido.filter(|(_, codigo)| tem_codigo(codigo));
    match (escolha, pedido) {
        (Some(Escolha::Enviar), Some((linguagem, codigo))) => {
            let bloco = bloco_de_codigo(&linguagem, &codigo);
            ligacao::com_o_vm(ui, chat, move |vm| vm.enviar_codigo(bloco));
            focar_o_campo(ui, chat);
        }
        (Some(Escolha::Inserir | Escolha::Salvar), Some((linguagem, codigo))) => {
            let peca = CodigoNoCampo::new(linguagem, codigo);
            // Editando, a peça troca no lugar dela; a nova entra no cursor.
            match origem {
                Origem::Editando(chave) => pecas::trocar_codigo(ui, chat, &chave, peca),
                Origem::Novo | Origem::Colado(_) => pecas::inserir_codigo(ui, chat, peca),
            }
            focar_o_campo(ui, chat);
        }
        // O "Cancelar" do texto colado: ele entra como estava (W `fecharCodigo`).
        _ => match origem {
            Origem::Colado(texto) => colar::inserir_como_veio(ui, chat, &texto),
            Origem::Novo | Origem::Editando(_) => focar_o_campo(ui, chat),
        },
    }
}

/// O botão `escolha` da janela `form` (o `data` dela): só com código (W `temCodigo`); a janela
/// fecha depois do handler, e quem abriu faz o resto.
pub(crate) fn escolher(ui: &mut Ui, data: &mut Data, form: ComponentId, escolha: Escolha) {
    let Some(v) = FrmInserirCodigo::components_of(ui, form) else {
        return;
    };
    if !tem_codigo(&v.memCodigo.text(ui)) {
        return;
    }
    data.escolha = Some(escolha);
    ui.poster().post(move |ui| {
        if ui.contains(form) {
            ui.set_modal_result(form, ModalResult::Ok);
        }
    });
}

/// Os botões da janela `v` só com código (W `:disabled="!temCodigo"`).
pub(crate) fn conferir(ui: &mut Ui, v: &FrmInserirCodigoComponents) {
    let pode = tem_codigo(&v.memCodigo.text(ui));
    v.btnEnviarCodigo.set_enabled(ui, pode);
    v.btnInserirCodigo.set_enabled(ui, pode);
}

/// A linguagem da janela `v` mudou: o realce do editor acompanha.
pub(crate) fn trocou_a_linguagem(ui: &mut Ui, v: &FrmInserirCodigoComponents) {
    let linguagem = linguagem_escolhida(ui, v);
    v.memCodigo.set_syntax(ui, realce_do_editor(&linguagem));
}

/// O texto do cabeçalho da peça (W `{{ linguagem }} · {{ totalLinhas }} linhas`).
pub fn rotulo_da_peca(peca: &CodigoNoCampo) -> String {
    let linhas = peca.total_de_linhas();
    if linhas == 1 {
        aylis::tr_with("{0} · 1 linha", &[&peca.linguagem_a_mostra()])
    } else {
        aylis::tr_with("{0} · {1} linhas", &[&peca.linguagem_a_mostra(), &linhas])
    }
}

/// "Editar código" da peça `chave` do campo do chat `form` (W `editarCodigoDoCampo`): a mesma janela,
/// com a linguagem e o código dela e só o "Salvar".
pub(crate) fn editar_a_peca(ui: &mut Ui, form: ComponentId, chave: &str) {
    let Some(pecas::TipoDaPeca::Codigo(peca)) = pecas::peca(ui, form, chave).map(|p| p.tipo) else {
        return;
    };
    if let Err(erro) = abrir(
        ui,
        form,
        Origem::Editando(chave.to_owned()),
        &peca.linguagem,
        &peca.codigo,
    ) {
        tracing::warn!(%erro, "a janela de código não abriu");
    }
}

/// O foco de volta no campo do chat `form`, se ele está à mostra.
fn focar_o_campo(ui: &mut Ui, form: ComponentId) {
    if let Some(c) = FrmChat::components_of(ui, form)
        && c.memMensagem.visible(ui)
        && c.memMensagem.enabled(ui)
    {
        ui.set_focus(c.memMensagem.id);
    }
}

/// A permissão `emoji` (W `podeEmoji`): sem o núcleo (os testes que não o põem), pode.
fn pode_o_emoji(ui: &Ui) -> bool {
    telas::nucleo(ui).is_none_or(|nucleo| nucleo.permissoes().de_uso().atual().pode(permissao::EMOJI))
}

/// O botão "Emoji" do chat `c` só com a permissão `emoji` (o estado do chat mudou). Fica a coluna,
/// para o campo não mudar de estilo.
pub(crate) fn mostrar_o_emoji(ui: &mut Ui, c: &FrmChatComponents) {
    let pode = pode_o_emoji(ui);
    if c.btnEmojiDoCampo.visible(ui) != pode {
        c.btnEmojiDoCampo.set_visible(ui, pode);
    }
}

/// "Emoji" do campo do chat `form` (W `mostrarEmoji = !mostrarEmoji`): o seletor abre acima do
/// botão, com os "Recentes" da conta; aberto, fecha.
pub(crate) fn abrir_os_emojis(ui: &mut Ui, form: ComponentId) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    let lista = c.popEmojiDoCampo.id;
    if Popover::is_open(ui, lista) {
        Popover::close(ui, lista);
        focar_o_campo(ui, form);
        return;
    }
    if !pode_o_emoji(ui) {
        return;
    }
    seletor_de_emojis::preparar(ui, c.pkrEmojiDoCampo);
    if let Err(erro) = Popover::popup(ui, lista, c.btnEmojiDoCampo.id) {
        tracing::warn!("o seletor de emoji não abriu: {erro}");
        return;
    }
    if let Some(&filho) = ui.children(lista).first() {
        ui.follow(lista, filho);
    }
    ui.set_focus(c.pkrEmojiDoCampo.id);
}

/// O `emoji` escolhido no seletor do campo do chat `form` (W `inserirEmoji`): o seletor fecha, e o
/// emoji entra no cursor do campo (trocando a seleção), como digitado (IR-60: o desfazer, a
/// altura e o `on_change` vêm junto).
pub(crate) fn inserir_o_emoji(ui: &mut Ui, form: ComponentId, emoji: &str) {
    let Some(c) = FrmChat::components_of(ui, form) else {
        return;
    };
    Popover::close(ui, c.popEmojiDoCampo.id);
    let campo = c.memMensagem.id;
    if !c.memMensagem.visible(ui) || !c.memMensagem.enabled(ui) || !ui.set_focus(campo) {
        return;
    }
    let root = ui.root_of(campo);
    ui.text_input(root, emoji);
}
