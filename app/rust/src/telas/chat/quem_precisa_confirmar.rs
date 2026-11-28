//! A janela "Quem precisa confirmar" (TODO 7.19 e 7.26, FC-521, FC-525, ENV-24, ENV-27; W
//! `components/ConfirmacaoLeituraModal.vue`; K `QuemPrecisaConfirmar`), no form
//! `forms/chat/quem_precisa_confirmar.json`. Só no grupo:
//!
//! - abre pelo "+" › "Confirmar leitura" e pelo "Escolher" da faixa do campo (com o "Pronto"), e
//!   pelo "Pedir confirmação de leitura" do menu da minha mensagem (com o "Pedir confirmação"), por
//!   cima da janela (modal), com o foco no filtro;
//! - a lista: os membros sem mim e sem os bots (S27), pelo nome, cada um com a caixa, a inicial e o
//!   nome; "Todos (N)" em cima. Sem escolha anterior, todos vêm marcados;
//! - o "Filtrar por nome" esconde quem não bate (sem acento nem maiúsculas), sem desmarcar; sem
//!   ninguém, "Ninguém com “…”"; sem membros ainda, "Carregando participantes";
//! - o botão de confirmar só com alguém marcado; ele fecha a janela e devolve a escolha (`None` com
//!   todos marcados: quem entrar no grupo antes do envio também entra; W `todos ? null : …`);
//! - o ×, o "Cancelar", o Esc e o fechar da janela saem sem escolher.
//!
//! A lógica da escolha é a [`QuemPrecisaConfirmar`] do `conversa-modelo`, com os testes dela.

use aylis::prelude::*;
use conversa_modelo::confirmacao::QuemPrecisaConfirmar;
use conversa_modelo::conversa::MembroConversa;

use crate::generated::{CheckBox, FrmQuemPrecisaConfirmar, FrmQuemPrecisaConfirmarComponents, Label, Panel};

/// O que a janela aberta guarda (no `Data` do form): a escolha e se o botão de confirmar foi o que
/// fechou.
#[derive(Debug, Default)]
pub struct Escolha {
    pub(crate) quem: QuemPrecisaConfirmar,
    pub(crate) confirmada: bool,
}

/// A janela aberta agora, no `Ui` (uma por vez: ela é modal).
#[derive(Default)]
struct JanelaAberta(Option<ComponentId>);

/// A janela aberta (para os testes e para não abrir duas).
pub fn aberta(ui: &Ui) -> Option<FrmQuemPrecisaConfirmarComponents> {
    let form = ui.extension_ref::<JanelaAberta>()?.0?;
    FrmQuemPrecisaConfirmar::components_of(ui, form)
}

/// Fecha a janela aberta sem escolher (o chat que a abriu fechou).
pub fn fechar(ui: &mut Ui) {
    if let Some(c) = aberta(ui) {
        ui.set_modal_result(c.form.id, ModalResult::Cancel);
    }
}

/// Abre a janela com os `membros` ([`conversa_modelo::confirmacao::membros_para_confirmar`]) e a
/// escolha `anterior` (`None`: todos marcados). `texto_confirmar` é o do botão ("Pronto" ou "Pedir
/// confirmação"); `ao_escolher` recebe a escolha quando ele fecha a janela. Devolve o form aberto
/// (o que já estava aberto fica, e `ao_escolher` não vale para ele).
pub fn abrir(
    ui: &mut Ui,
    membros: Vec<MembroConversa>,
    anterior: Option<&[i64]>,
    texto_confirmar: &str,
    ao_escolher: impl FnOnce(&mut Ui, Option<Vec<i64>>) + 'static,
) -> Result<ComponentId, aylis::Error> {
    if let Some(c) = aberta(ui) {
        return Ok(c.form.id);
    }
    let form = ui.create_form_instance("frmQuemPrecisaConfirmar")?;
    let Some(c) = FrmQuemPrecisaConfirmar::components_of(ui, form) else {
        ui.free(form);
        return Err(aylis::tr("A janela \"Quem precisa confirmar\" não abriu.").into());
    };
    c.btnConfirmarEscolha.set_text(ui, texto_confirmar);
    let escolha = Escolha {
        quem: QuemPrecisaConfirmar::new(membros, anterior),
        confirmada: false,
    };
    ui.with_form::<FrmQuemPrecisaConfirmar>(form, move |frm, _| frm.data.escolha = escolha);
    ui.on(c.pnlTodos.id, "on_click", move |ui, _, _| alternar_todos(ui, form));
    ui.on(c.pnlTodos.id, "on_key_down", move |ui, _, args| {
        if let EventArgs::Key(tecla) = args
            && tecla.key == Key::Space
            && !tecla.repeat
        {
            alternar_todos(ui, form);
            ui.reply("handled", true);
        }
    });
    mostrar(ui, form);
    ui.show_modal(form, move |ui, _| {
        ui.extension::<JanelaAberta>().0 = None;
        let escolha = ui
            .form_instance_mut::<FrmQuemPrecisaConfirmar>(form)
            .map(|frm| std::mem::take(&mut frm.data.escolha));
        ui.free(form);
        if let Some(escolha) = escolha.filter(|e| e.confirmada && e.quem.pode_confirmar()) {
            ao_escolher(ui, escolha.quem.escolha());
        }
    })?;
    ui.extension::<JanelaAberta>().0 = Some(form);
    ui.set_focus(c.edtFiltroConfirmacao.id);
    Ok(form)
}

/// Lê a escolha da janela `form` (`None`: a janela já foi, ou está com um handler).
fn com_a_escolha<R: 'static>(ui: &mut Ui, form: ComponentId, f: impl FnOnce(&mut Escolha) -> R + 'static) -> Option<R> {
    let saida = std::rc::Rc::new(std::cell::RefCell::new(None));
    let guarda = std::rc::Rc::clone(&saida);
    ui.with_form::<FrmQuemPrecisaConfirmar>(form, move |frm, _| {
        *guarda.borrow_mut() = Some(f(&mut frm.data.escolha));
    });
    saida.borrow_mut().take()
}

/// O "Todos (N)": marca todos ou desmarca todos.
fn alternar_todos(ui: &mut Ui, form: ComponentId) {
    if com_a_escolha(ui, form, |e| e.quem.alternar_todos()).is_some() {
        mostrar(ui, form);
    }
}

/// Marca ou desmarca o membro `usuario_id`.
fn alternar(ui: &mut Ui, form: ComponentId, usuario_id: i64) {
    if com_a_escolha(ui, form, move |e| e.quem.alternar(usuario_id)).is_some() {
        mostrar(ui, form);
    }
}

/// O que a janela mostra com a escolha de agora: o "Todos (N)", a lista (ou o aviso no lugar dela)
/// e o botão de confirmar. Fora dos handlers do form (lá dentro, o [`com_a_escolha`] não acha a
/// instância): o form chama [`mostrar_com`] com a escolha na mão.
pub(crate) fn mostrar(ui: &mut Ui, form: ComponentId) {
    let Some(escolha) = com_a_escolha(ui, form, |e| e.quem.clone()) else {
        return;
    };
    if let Some(c) = FrmQuemPrecisaConfirmar::components_of(ui, form) {
        mostrar_com(ui, &c, &escolha);
    }
}

/// O [`mostrar`] com a escolha `quem` (de dentro de um handler do form).
pub(crate) fn mostrar_com(ui: &mut Ui, c: &FrmQuemPrecisaConfirmarComponents, quem: &QuemPrecisaConfirmar) {
    c.lblTodos
        .set_text(ui, aylis::tr_with("Todos ({0})", &[&quem.membros().len()]));
    c.chkTodos.set_checked(ui, quem.todos());
    let visiveis = quem.visiveis().len();
    let aviso = if quem.membros().is_empty() {
        Some(aylis::tr("Carregando participantes"))
    } else if visiveis == 0 {
        Some(aylis::tr_with("Ninguém com “{0}”", &[&quem.filtro()]))
    } else {
        None
    };
    c.lblAvisoConfirmacao.set_visible(ui, aviso.is_some());
    if let Some(aviso) = aviso {
        c.lblAvisoConfirmacao.set_text(ui, aviso);
    }
    c.lstQuemConfirma.set_visible(ui, visiveis > 0);
    c.lstQuemConfirma
        .set_item_count(ui, i64::try_from(visiveis).unwrap_or(i64::MAX));
    c.btnConfirmarEscolha.set_enabled(ui, quem.pode_confirmar());
    // As linhas à vista são preenchidas de novo depois do handler (a marca e o filtro mudam as
    // linhas sem mudar a quantidade).
    let lista = c.lstQuemConfirma.id;
    ui.poster().post(move |ui| {
        if ui.contains(lista) {
            aylis::controls::VirtualList::refresh(ui, lista);
        }
    });
}

/// Os componentes de uma linha da lista (uma cópia do modelo).
struct ComponentesDaLinha {
    membro: Panel,
    caixa: CheckBox,
    inicial: Label,
    nome: Label,
}

impl ComponentesDaLinha {
    fn de(ui: &Ui, linha: ComponentId) -> Option<Self> {
        let achar = |nome: &str| ui.find_in(linha, nome);
        Some(Self {
            membro: Panel {
                id: achar("pnlQuemConfirma")?,
            },
            caixa: CheckBox {
                id: achar("chkQuemConfirma")?,
            },
            inicial: Label {
                id: achar("lblInicialQuemConfirma")?,
            },
            nome: Label {
                id: achar("lblNomeQuemConfirma")?,
            },
        })
    }
}

/// A inicial do nome, maiúscula (W `inicialNome`); sem nome, "?".
pub fn inicial(nome: &str) -> String {
    nome.trim()
        .chars()
        .next()
        .map_or_else(|| "?".to_owned(), |c| c.to_uppercase().collect())
}

/// Preenche a linha `linha` com o `membro` (o `on_bind`): a caixa, a inicial e o nome. O clique e
/// o Espaço são ligados a cada preenchimento: a cópia não leva as closures do modelo, e o novo
/// substitui o anterior.
pub(crate) fn preencher(ui: &mut Ui, form: ComponentId, linha: ComponentId, membro: &MembroConversa, marcado: bool) {
    let Some(l) = ComponentesDaLinha::de(ui, linha) else {
        tracing::warn!("a linha do \"Quem precisa confirmar\" não tem os componentes do modelo");
        return;
    };
    l.nome.set_text(ui, membro.nome.as_str());
    l.inicial.set_text(ui, inicial(&membro.nome));
    l.caixa.set_checked(ui, marcado);
    let id = membro.usuario_id;
    ui.on(l.membro.id, "on_click", move |ui, _, _| alternar(ui, form, id));
    ui.on(l.membro.id, "on_key_down", move |ui, _, args| {
        if let EventArgs::Key(tecla) = args
            && tecla.key == Key::Space
            && !tecla.repeat
        {
            alternar(ui, form, id);
            ui.reply("handled", true);
        }
    });
    ui.invalidate();
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_inicial_e_a_primeira_letra_maiuscula() {
        assert_eq!(inicial("  élcio"), "É");
        assert_eq!(inicial("bruno"), "B");
        assert_eq!(inicial("   "), "?");
    }
}
