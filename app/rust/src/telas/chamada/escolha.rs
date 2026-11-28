//! A escolha da tela ou da janela (o `frmEscolherTela`; TODO 6.31, CHA-02, CHA-15): o seletor do
//! `getDisplayMedia` do web, feito pelo app. Abre e fecha seguindo o
//! [`EstadoChamada::escolha_de_tela`], que só o clique no "Compartilhar tela" abre (o do cabeçalho
//! do chat, antes de ligar, e o da janela da chamada); nada é capturado enquanto ela está aberta.
//!
//! - **as linhas:** o monitor ou a janela, com o ícone e "Tela inteira"/"Janela" embaixo; o clique,
//!   o Enter e o Espaço escolhem, e a janela fecha (o gerenciador começa a captura);
//! - **o som do computador** (CHA-15): a caixa só aparece quando a captura o leva
//!   ([`GerenciadorChamadas::pode_compartilhar_o_som`]);
//! - **o "Cancelar", o × e o Esc** fecham sem compartilhar (o gerenciador desfaz o `escolhendo`);
//! - a escolha fechada pelo gerenciador (a chamada acabou) fecha a janela também.
//!
//! [`GerenciadorChamadas::pode_compartilhar_o_som`]: conversa_chamada::GerenciadorChamadas::pode_compartilhar_o_som

use aylis::prelude::*;
use conversa_chamada::{EscolhaDeTela, EstadoChamada, FonteDeTela, TipoDeFonte};

use crate::generated::{FrmEscolherTela, FrmEscolherTelaComponents, Icon, Label, Panel};

/// A janela aberta, no `Ui`.
#[derive(Default)]
struct JanelaDaEscolha {
    aberta: Option<ComponentId>,
    /// A pessoa já respondeu a esta escolha (escolheu ou cancelou): até o gerenciador fechá-la,
    /// outro estado com ela aberta não reabre a janela.
    respondida: bool,
}

/// As fontes mostradas e a escolhida (o `Data` do form).
#[derive(Debug, Default)]
pub struct FontesNaTela {
    fontes: Vec<FonteDeTela>,
    escolhida: Option<FonteDeTela>,
}

impl FontesNaTela {
    pub fn linha(&self, indice: usize) -> Option<&FonteDeTela> {
        self.fontes.get(indice)
    }

    pub fn quantas(&self) -> usize {
        self.fontes.len()
    }

    fn escolher(&mut self, indice: usize) -> bool {
        self.escolhida = self.fontes.get(indice).cloned();
        self.escolhida.is_some()
    }
}

/// A janela da escolha aberta agora (para os testes).
pub fn aberta(ui: &Ui) -> Option<ComponentId> {
    ui.extension_ref::<JanelaDaEscolha>()?.aberta
}

/// O estado do gerenciador mudou (pela ponte da janela principal).
pub fn ao_mudar(ui: &mut Ui, estado: &EstadoChamada) {
    match (&estado.escolha_de_tela, aberta(ui)) {
        (Some(escolha), Some(form)) => preencher_a_janela(ui, form, escolha),
        (Some(escolha), None) => {
            if !ui.extension::<JanelaDaEscolha>().respondida {
                abrir(ui, escolha);
            }
        }
        (None, Some(form)) => {
            // O gerenciador fechou a escolha (a chamada acabou, tocou outra): fecha como "Cancelar".
            ui.extension::<JanelaDaEscolha>().respondida = true;
            if ui.contains(form) {
                ui.set_modal_result(form, ModalResult::Cancel);
            }
        }
        (None, None) => ui.extension::<JanelaDaEscolha>().respondida = false,
    }
}

/// "Tela inteira" ou "Janela", embaixo do nome.
pub fn texto_do_tipo(tipo: TipoDeFonte) -> String {
    match tipo {
        TipoDeFonte::Monitor => aylis::tr("Tela inteira"),
        TipoDeFonte::Janela => aylis::tr("Janela"),
    }
}

/// O ícone da linha.
pub fn icone_do_tipo(tipo: TipoDeFonte) -> &'static str {
    match tipo {
        TipoDeFonte::Monitor => "material:screen_share",
        TipoDeFonte::Janela => "material:open_in_new",
    }
}

/// O nome da fonte na linha: o da captura ou, vazio, o do tipo.
pub fn titulo_da_fonte(fonte: &FonteDeTela) -> String {
    let titulo = fonte.titulo.trim();
    if titulo.is_empty() {
        texto_do_tipo(fonte.tipo)
    } else {
        titulo.to_owned()
    }
}

fn abrir(ui: &mut Ui, escolha: &EscolhaDeTela) {
    let form = match ui.create_form_instance("frmEscolherTela") {
        Ok(form) => form,
        Err(erro) => {
            tracing::warn!(%erro, "a escolha da tela não abriu");
            cancelar_no_gerenciador(ui);
            return;
        }
    };
    let Some(c) = FrmEscolherTela::components_of(ui, form) else {
        ui.free(form);
        cancelar_no_gerenciador(ui);
        return;
    };
    let com_som = super::gerenciador(ui).is_some_and(|g| g.pode_compartilhar_o_som());
    c.chkSomDaTela.set_visible(ui, com_som);
    c.chkSomDaTela.set_checked(ui, false);
    c.lblDicaEscolha.set_text(
        ui,
        if escolha.ao_ligar {
            aylis::tr("A chamada de vídeo começa com a tela ou a janela que você escolher.")
        } else {
            aylis::tr("Os participantes vão ver a tela ou a janela que você escolher.")
        },
    );
    preencher_a_janela(ui, form, escolha);
    let aberta = ui.show_modal(form, move |ui, resultado| ao_fechar(ui, form, resultado));
    match aberta {
        Ok(()) => {
            let janela = ui.extension::<JanelaDaEscolha>();
            janela.aberta = Some(form);
            janela.respondida = false;
            ui.set_focus(c.btnCancelarEscolha.id);
            tracing::info!(ao_ligar = escolha.ao_ligar, "a escolha da tela abriu");
        }
        Err(erro) => {
            tracing::warn!(%erro, "a escolha da tela não apareceu");
            ui.free(form);
            cancelar_no_gerenciador(ui);
        }
    }
}

/// A janela fechou: com uma linha escolhida (o `Ok`), a captura começa; senão, a escolha é
/// cancelada.
fn ao_fechar(ui: &mut Ui, form: ComponentId, resultado: ModalResult) {
    let escolhida = ui
        .form_instance_mut::<FrmEscolherTela>(form)
        .and_then(|frm| frm.data.fontes.escolhida.take());
    let com_som = FrmEscolherTela::components_of(ui, form)
        .is_some_and(|c| c.chkSomDaTela.visible(ui) && c.chkSomDaTela.checked(ui));
    ui.free(form);
    let gerenciador = super::gerenciador(ui);
    // Respondida enquanto o gerenciador ainda a tem aberta: o próximo estado (com ela fechada)
    // limpa a marca. Fechada por ele, não há o que esperar.
    let ainda_aberta = gerenciador
        .as_ref()
        .is_some_and(|g| g.atual().escolha_de_tela.is_some());
    let janela = ui.extension::<JanelaDaEscolha>();
    janela.aberta = None;
    janela.respondida = ainda_aberta;
    let Some(gerenciador) = gerenciador else {
        return;
    };
    match escolhida.filter(|_| matches!(resultado, ModalResult::Ok)) {
        Some(fonte) => gerenciador.escolher_tela(fonte, com_som),
        None => gerenciador.cancelar_escolha_de_tela(),
    }
}

fn cancelar_no_gerenciador(ui: &mut Ui) {
    ui.extension::<JanelaDaEscolha>().respondida = true;
    if let Some(gerenciador) = super::gerenciador(ui) {
        gerenciador.cancelar_escolha_de_tela();
    }
}

/// As fontes da escolha na janela: "Procurando…" enquanto a captura procura; sem nenhuma, o
/// "Nenhuma tela ou janela para compartilhar.".
fn preencher_a_janela(ui: &mut Ui, form: ComponentId, escolha: &EscolhaDeTela) {
    let Some(c) = FrmEscolherTela::components_of(ui, form) else {
        return;
    };
    let mudou = ui
        .form_instance_mut::<FrmEscolherTela>(form)
        .is_some_and(|frm| {
            let mudou = frm.data.fontes.fontes != escolha.fontes;
            if mudou {
                frm.data.fontes.fontes = escolha.fontes.clone();
            }
            mudou
        });
    mostrar_as_linhas(ui, &c, escolha.procurando, escolha.fontes.len(), mudou);
}

fn mostrar_as_linhas(ui: &mut Ui, c: &FrmEscolherTelaComponents, procurando: bool, quantas: usize, mudou: bool) {
    c.lblProcurandoFontes.set_visible(ui, procurando);
    c.lblNenhumaFonte.set_visible(ui, !procurando && quantas == 0);
    c.lstFontes.set_visible(ui, quantas > 0);
    if !mudou {
        return;
    }
    c.lstFontes
        .set_item_count(ui, i64::try_from(quantas).unwrap_or(i64::MAX));
    let lista = c.lstFontes.id;
    ui.poster().post(move |ui| {
        if ui.contains(lista) {
            aylis::controls::VirtualList::refresh(ui, lista);
        }
    });
}

/// Os componentes de uma linha da lista (uma cópia do modelo).
struct ComponentesDaLinha {
    fonte: Panel,
    icone: Icon,
    titulo: Label,
    tipo: Label,
}

impl ComponentesDaLinha {
    fn de(ui: &Ui, linha: ComponentId) -> Option<Self> {
        let achar = |nome: &str| ui.find_in(linha, nome);
        Some(Self {
            fonte: Panel { id: achar("pnlFonte")? },
            icone: Icon { id: achar("icoFonte")? },
            titulo: Label {
                id: achar("lblTituloFonte")?,
            },
            tipo: Label { id: achar("lblTipoFonte")? },
        })
    }
}

/// Preenche a linha `linha` (a `indice` à mostra) com a `fonte` (o `on_bind`). O clique, o Enter
/// e o Espaço são ligados a cada preenchimento: a cópia não leva as closures do modelo.
pub(crate) fn preencher(ui: &mut Ui, form: ComponentId, linha: ComponentId, indice: usize, fonte: &FonteDeTela) {
    let Some(l) = ComponentesDaLinha::de(ui, linha) else {
        tracing::warn!("a linha da escolha da tela não tem os componentes do modelo");
        return;
    };
    let titulo = titulo_da_fonte(fonte);
    l.titulo.set_hint(ui, titulo.clone());
    l.titulo.set_text(ui, titulo.clone());
    l.tipo.set_text(ui, texto_do_tipo(fonte.tipo));
    l.icone.set_icon(ui, icone_do_tipo(fonte.tipo));
    l.fonte
        .set_accessible_name(ui, format!("{titulo}, {}", texto_do_tipo(fonte.tipo)));
    ui.on(l.fonte.id, "on_click", move |ui, _, _| escolher(ui, form, indice));
    ui.on(l.fonte.id, "on_key_down", move |ui, _, args| {
        if let EventArgs::Key(tecla) = args
            && matches!(tecla.key, Key::Enter | Key::Space)
            && !tecla.repeat
        {
            ui.reply("handled", true);
            escolher(ui, form, indice);
        }
    });
    ui.invalidate();
}

/// A linha `indice` foi escolhida: a janela fecha, e o gerenciador começa a captura (no fechar).
pub fn escolher(ui: &mut Ui, form: ComponentId, indice: usize) {
    let escolheu = ui
        .form_instance_mut::<FrmEscolherTela>(form)
        .is_some_and(|frm| frm.data.fontes.escolher(indice));
    if escolheu {
        ui.set_modal_result(form, ModalResult::Ok);
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_janela_sem_titulo_mostra_o_tipo() {
        let fonte = FonteDeTela {
            tipo: TipoDeFonte::Monitor,
            id: 1,
            titulo: "  ".into(),
        };
        assert_eq!(titulo_da_fonte(&fonte), "Tela inteira");
        let janela = FonteDeTela {
            tipo: TipoDeFonte::Janela,
            id: 2,
            titulo: " Bloco de Notas ".into(),
        };
        assert_eq!(titulo_da_fonte(&janela), "Bloco de Notas");
        assert_eq!(icone_do_tipo(TipoDeFonte::Janela), "material:open_in_new");
    }
}
