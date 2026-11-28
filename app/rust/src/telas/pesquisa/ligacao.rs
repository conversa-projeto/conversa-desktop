//! A pesquisa em todos os chats no form (`forms/pesquisa/pesquisa.json`): o `frmPesquisa` embutido
//! no `pnlLista` da janela principal, no lugar da lista de conversas (que fica escondida por baixo,
//! como a `PesquisaAvancada.vue` por cima da barra do web), e o estado do
//! [`super::PesquisaViewModel`] nele. Os handlers ficam no `src/forms/pesquisa/pesquisa.rs`.
//!
//! A lista é como a do histórico de chamadas: as linhas são cópias do modelo desenhado dentro da
//! `VirtualList`, e as peças de uma linha são achadas pelo modelo (`VirtualList::part`). Cada
//! linha é o título de uma conversa ou um resultado, com a altura certa pelo `sizes`. O clique (e
//! o Enter) no resultado é ligado a cada preenchimento: a cópia não leva as closures do modelo.
//!
//! **O texto é texto:** o trecho vai no `Label` sem `markup` e com o `highlight` do Aylis, que
//! desenha o texto como veio (nem o `&` do atalho de teclado some). Os outros rótulos (o título, o
//! remetente) dobram o `&`, como o registro do app.

use std::rc::Rc;

use aylis::controls::VirtualList;
use aylis::prelude::*;
use conversa_dados::Nucleo;

use super::{EstadoDaPesquisa, LinhaDaPesquisa, PesquisaViewModel, linhas_da_pesquisa, tamanhos_das_linhas};
use crate::componentes::estado::{PainelDeEstado, TentarDeNovo};
use crate::generated::{
    Badge, FrmConversas, FrmConversasComponents, FrmPesquisa, FrmPesquisaComponents, FrmPrincipal, Label, Panel,
};
use crate::telas::Ponte;
use crate::telas::chat::ligacao::{folga_horizontal, largura_do_rotulo};

/// O espaço entre o título da conversa e a contagem (a margem esquerda do `bdgQuantasNoGrupo`).
const VAO_DA_CONTAGEM: f32 = 6.0;

/// O que fica no `Data` do form enquanto ele vive (cai com ele).
pub(crate) struct Tela {
    pub(crate) vm: PesquisaViewModel,
    _ponte: Ponte,
}

/// A pesquisa aberta no `pnlLista`, se houver.
pub fn aberta(ui: &Ui) -> Option<FrmPesquisaComponents> {
    let principal = FrmPrincipal::components(ui)?;
    ui.children(principal.pnlLista.id)
        .iter()
        .find_map(|&form| FrmPesquisa::components_of(ui, form))
}

/// A lista de conversas do `pnlLista`, se houver.
fn lista_de_conversas(ui: &Ui) -> Option<FrmConversasComponents> {
    let principal = FrmPrincipal::components(ui)?;
    ui.children(principal.pnlLista.id)
        .iter()
        .find_map(|&form| FrmConversas::components_of(ui, form))
}

/// Abre a pesquisa no lugar da lista de conversas, com o `termo` no campo (o "Pesquisar..." da
/// lista, o `termoInicial` do web): com ele, já pesquisa. A que já está aberta só recebe o foco.
pub fn abrir(ui: &mut Ui, nucleo: &Nucleo, termo: &str) -> Result<ComponentId, aylis::Error> {
    if let Some(c) = aberta(ui) {
        ui.set_focus(c.edtPesquisaTodos.id);
        return Ok(c.form.id);
    }
    let Some(principal) = FrmPrincipal::components(ui) else {
        return Err(aylis::tr("A pesquisa não abriu.").into());
    };
    let c = FrmPesquisa::create_in(ui, principal.pnlLista.id)?;
    c.form.set_align(ui, Align::Client);
    let painel = match PainelDeEstado::embutir(ui, c.pnlEstadoPesquisa.id) {
        Ok(painel) => painel,
        Err(erro) => {
            ui.free(c.form.id);
            return Err(erro);
        }
    };
    let vm = PesquisaViewModel::new(nucleo.clone());
    let form = c.form.id;
    let mut ponte = Ponte::new(ui, form, nucleo.rt().clone());
    ponte.estado(vm.estado(), move |ui, estado| mostrar(ui, c, painel, estado));
    let termo = termo.trim().to_owned();
    if !termo.is_empty() {
        c.edtPesquisaTodos.set_text(ui, termo.as_str());
        vm.pesquisar(&termo);
    }
    ui.with_form::<FrmPesquisa>(form, move |frm, _| {
        frm.data.tela = Some(Tela { vm, _ponte: ponte });
    });
    if let Some(lista) = lista_de_conversas(ui) {
        lista.form.set_visible(ui, false);
    }
    ui.set_focus(c.edtPesquisaTodos.id);
    Ok(form)
}

/// Fecha a pesquisa (o ×, o Esc, o fim da sessão): a lista de conversas volta com o
/// "Pesquisar..." limpo (o `@close` do web limpa o filtro) e o foco nele. Sem a pesquisa aberta,
/// nada muda. Fora de um handler do próprio form: quem está nele fecha pelo [`cancelar`].
pub fn fechar(ui: &mut Ui) {
    let Some(c) = aberta(ui) else {
        return;
    };
    ui.free(c.form.id);
    let Some(lista) = lista_de_conversas(ui) else {
        return;
    };
    lista.form.set_visible(ui, true);
    if !lista.edtBusca.text(ui).is_empty() {
        lista.edtBusca.set_text(ui, "");
        ui.with_form::<FrmConversas>(lista.form.id, |frm, _| {
            if let Some(tela) = &frm.data.tela {
                tela.vm.definir_termo("");
            }
        });
    }
    ui.set_focus(lista.edtBusca.id);
}

/// O × e o Esc: a pesquisa fecha depois do handler.
pub(crate) fn cancelar(ui: &mut Ui) {
    ui.poster().post(fechar);
}

/// Chama `agir` com o ViewModel da pesquisa `form`, se ela ainda está aberta.
pub(crate) fn com_o_vm(ui: &mut Ui, form: ComponentId, agir: impl FnOnce(&PesquisaViewModel) + 'static) {
    ui.with_form::<FrmPesquisa>(form, move |frm, _| {
        if let Some(tela) = &frm.data.tela {
            agir(&tela.vm);
        }
    });
}

/// O estado do ViewModel na tela (a ponte chama, na thread da tela): o painel de estado ou a
/// lista. As linhas vão para o `Data` do form antes de a lista refazer as cópias (o `on_bind` lê
/// de lá).
fn mostrar(ui: &mut Ui, c: FrmPesquisaComponents, painel: PainelDeEstado, estado: EstadoDaPesquisa) {
    let conversas = crate::telas::nucleo(ui)
        .map(|nucleo| nucleo.conversas().atuais())
        .unwrap_or_default();
    let linhas = match &estado.resultados {
        Some(resultados) if !estado.buscando && estado.erro.is_none() => {
            linhas_da_pesquisa(resultados, &conversas, &estado.termo, conversa_registro::fuso_local)
        }
        _ => Vec::new(),
    };
    if estado.buscando {
        painel.carregando(ui, &aylis::tr("Pesquisando..."));
    } else if let Some(erro) = &estado.erro {
        let form = c.form.id;
        let tentar: TentarDeNovo = Rc::new(move |ui: &mut Ui| com_o_vm(ui, form, PesquisaViewModel::tentar_de_novo));
        painel.erro(ui, erro, Some(tentar));
    } else if estado.resultados.is_some() && linhas.is_empty() {
        painel.vazio(ui, &aylis::tr("Nenhum resultado encontrado."), "", "heroicons:lupa");
    } else {
        painel.esconder(ui);
    }
    let com_lista = !linhas.is_empty();
    c.pnlEstadoPesquisa.set_visible(ui, painel.visivel(ui));
    c.lstResultados.set_visible(ui, com_lista);
    c.lstResultados.set_sizes(ui, &tamanhos_das_linhas(&linhas));
    let quantas = i64::try_from(linhas.len()).unwrap_or(i64::MAX);
    ui.with_form::<FrmPesquisa>(c.form.id, move |frm, _| frm.data.linhas = linhas);
    c.lstResultados.set_item_count(ui, quantas);
    VirtualList::refresh(ui, c.lstResultados.id);
    ui.invalidate();
}

/// As peças de uma linha (uma cópia do modelo).
#[derive(Clone, Copy)]
pub(crate) struct Linha {
    pub(crate) grupo: Panel,
    pub(crate) titulo: Label,
    pub(crate) quantas: Badge,
    pub(crate) resultado: Panel,
    pub(crate) remetente: Label,
    pub(crate) quando: Label,
    pub(crate) trecho: Label,
}

impl Linha {
    /// As peças da linha do item `indice`, se ela está à vista.
    pub(crate) fn de(ui: &Ui, c: &FrmPesquisaComponents, indice: usize) -> Option<Self> {
        let lista = c.lstResultados.id;
        let parte = |modelo: ComponentId| VirtualList::part(ui, lista, indice, modelo);
        Some(Self {
            grupo: Panel {
                id: parte(c.pnlGrupoResultado.id)?,
            },
            titulo: Label {
                id: parte(c.lblTituloGrupo.id)?,
            },
            quantas: Badge {
                id: parte(c.bdgQuantasNoGrupo.id)?,
            },
            resultado: Panel {
                id: parte(c.pnlResultado.id)?,
            },
            remetente: Label {
                id: parte(c.lblRemetenteResultado.id)?,
            },
            quando: Label {
                id: parte(c.lblQuandoResultado.id)?,
            },
            trecho: Label {
                id: parte(c.lblTrechoResultado.id)?,
            },
        })
    }
}

/// O texto num rótulo comum: o `&` dobrado (senão vira o atalho de teclado e some).
fn sem_atalho(texto: &str) -> String {
    texto.replace('&', "&&")
}

/// Preenche a linha do item `indice` (o `on_bind` da `lstResultados`) com o título de uma conversa
/// ou com um resultado.
pub(crate) fn preencher_linha(ui: &mut Ui, c: &FrmPesquisaComponents, indice: usize, linha: &LinhaDaPesquisa) {
    let Some(l) = Linha::de(ui, c, indice) else {
        tracing::warn!("a linha da pesquisa não tem as peças do modelo");
        return;
    };
    let resultado = match linha {
        LinhaDaPesquisa::Grupo { titulo, quantas } => {
            l.grupo.set_visible(ui, true);
            l.resultado.set_visible(ui, false);
            l.titulo.set_text(ui, sem_atalho(titulo));
            let contagem = quantas.to_string();
            // A pílula do tamanho do número (W `px-1.5`), logo depois do título (W `gap-2`).
            let largura_da_contagem = 14.0 + 7.0 * contagem.chars().count() as f32;
            l.quantas.set_text(ui, contagem.as_str());
            l.quantas.set_width(ui, f64::from(largura_da_contagem));
            let disponivel = VirtualList::item_extent(ui, c.lstResultados.id)
                - folga_horizontal(ui, l.grupo.id)
                - largura_da_contagem
                - VAO_DA_CONTAGEM;
            let largura = (largura_do_rotulo(ui, l.titulo) + 2.0).ceil().min(disponivel.max(1.0));
            l.titulo.set_width(ui, f64::from(largura));
            ui.invalidate();
            return;
        }
        LinhaDaPesquisa::Resultado(resultado) => resultado,
    };
    l.grupo.set_visible(ui, false);
    l.resultado.set_visible(ui, true);
    l.remetente.set_text(ui, sem_atalho(&resultado.remetente));
    l.quando.set_text(ui, resultado.quando.as_str());
    // Sempre como texto: sem `markup`, e com o destaque (nunca vazio) o Aylis desenha o texto
    // como veio.
    l.trecho.set_markup(ui, false);
    l.trecho.set_highlight(ui, resultado.destaque.as_str());
    l.trecho.set_text(ui, resultado.trecho.as_str());
    let (conversa_id, mensagem_id) = (resultado.conversa_id, resultado.mensagem_id);
    ui.on(l.resultado.id, "on_click", move |ui, _, _| {
        ir_para_a_mensagem(ui, conversa_id, mensagem_id)
    });
    ui.on(l.resultado.id, "on_key_down", move |ui, _, args| {
        let EventArgs::Key(tecla) = args else {
            return;
        };
        let sem_modificador = !tecla.modifiers.shift && !tecla.modifiers.ctrl && !tecla.modifiers.alt;
        if matches!(tecla.key, Key::Enter | Key::Space) && sem_modificador {
            if !tecla.repeat {
                ir_para_a_mensagem(ui, conversa_id, mensagem_id);
            }
            ui.reply("handled", true);
        }
    });
    ui.invalidate();
}

/// O clique (ou o Enter) num resultado: a conversa dele abre na seção Chat, na mensagem, destacada
/// (o "Ver na conversa" da 7.8), também a de outra conversa. A pesquisa fica aberta, como no web
/// (dá para ir a outro resultado). A conversa que não está na lista da conta não abre. Depois do
/// clique: a troca de seção e de conversa mexe na janela inteira.
fn ir_para_a_mensagem(ui: &mut Ui, conversa_id: i64, mensagem_id: i64) {
    ui.poster().post(move |ui| {
        let Some(nucleo) = crate::telas::nucleo(ui) else {
            return;
        };
        match crate::telas::chat::salto::abrir_na_mensagem(ui, &nucleo, conversa_id, mensagem_id) {
            Ok(true) => {}
            Ok(false) => tracing::debug!(conversa_id, "a conversa do resultado não está na lista"),
            Err(erro) => tracing::warn!(conversa_id, "a conversa do resultado não abriu: {erro}"),
        }
    });
}
