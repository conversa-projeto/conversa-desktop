//! A pasta aberta no form (`forms/pasta_aberta/pasta_aberta.json`): o `frmPastaAberta` embutido
//! no form do chat aberto, por cima das mensagens e do campo (o cabeçalho do chat fica à mostra,
//! como no web), uma pasta de cada vez. Mostra o estado do [`super::PastaAbertaViewModel`]; os
//! handlers ficam no `src/forms/pasta_aberta/pasta_aberta.rs`.
//!
//! A lista é como a do chat: as linhas são cópias do modelo desenhado dentro da `VirtualList`, e as
//! peças de uma linha são achadas pelo modelo (`VirtualList::part`). A bolha usa o texto do chat
//! (o mesmo `Markdown` escapado e a mesma hora ao lado, `chat::ligacao`), sem o status, as
//! reações e os anexos, que ainda não estão no chat.

use std::sync::{Arc, Mutex, PoisonError};

use aylis::controls::{ScrollAlign, VirtualList};
use aylis::prelude::handles::ColorRef;
use aylis::prelude::*;
use conversa_dados::Nucleo;
use conversa_modelo::chat::{RotuloDia, TipoExibicao, classificar_mensagem, formatar_dia, rotulo_dia};
use conversa_modelo::mensagem::Mensagem;
use time::OffsetDateTime;

use super::{
    EstadoDaPastaAberta, EventoDaPastaAberta, PastaAbertaViewModel, texto_da_contagem, texto_das_selecionadas,
};
use crate::componentes::dialogos;
use crate::componentes::estado::{PainelDeEstado, TentarDeNovo};
use crate::generated::{FrmPastaAberta, FrmPastaAbertaComponents, Label, Layout, Markdown, Panel, PanelStyle};
use crate::telas::chat::ligacao::{
    LARGURA_DA_BOLHA, folga_horizontal, largura_do_rotulo, por_a_hora, preencher_o_texto, titulo_da_chamada,
};
use crate::telas::chat::{
    MudancaNaLista, ParteDaBolha, arranjo_da_linha, bolha_de_chamada, comparar_listas, hora_da_mensagem,
    partes_da_bolha,
};
use crate::telas::{Ponte, chat, pastas};

/// O que fica no `Data` do form enquanto ele vive (cai com ele).
pub(crate) struct Tela {
    pub(crate) vm: PastaAbertaViewModel,
    _ponte: Ponte,
}

/// A pasta aberta: o form, a conversa e a pasta (no `Ui`, como o painel das pastas).
#[derive(Default)]
struct PastaAberta(Option<(ComponentId, i64, i64)>);

/// A pasta aberta agora, se houver: o form, a conversa e a pasta. O form sai com o chat (a outra
/// conversa, o fim da sessão): o que sobrou no `Ui` não conta.
pub fn aberta(ui: &Ui) -> Option<(FrmPastaAbertaComponents, i64, i64)> {
    let (form, conversa_id, pasta_id) = ui.extension_ref::<PastaAberta>().and_then(|p| p.0)?;
    let c = FrmPastaAberta::components_of(ui, form)?;
    Some((c, conversa_id, pasta_id))
}

/// A pasta aberta da conversa `conversa_id`, se houver (o painel marca a linha dela).
pub fn aberta_na_conversa(ui: &Ui, conversa_id: i64) -> Option<i64> {
    aberta(ui).and_then(|(_, conversa, pasta)| (conversa == conversa_id).then_some(pasta))
}

/// Abre a pasta `pasta_id` por cima do chat aberto da direta `conversa_id`. A mesma já aberta
/// fica; outra dá lugar a ela. O foco vai para o "Voltar ao chat" (o campo do chat fica por baixo).
pub fn abrir(ui: &mut Ui, nucleo: &Nucleo, conversa_id: i64, pasta_id: i64) -> Result<ComponentId, aylis::Error> {
    if let Some((c, conversa, pasta)) = aberta(ui) {
        if (conversa, pasta) == (conversa_id, pasta_id) {
            return Ok(c.form.id);
        }
        fechar(ui);
    }
    let Some((chat, _)) = chat::ligacao::aberto(ui).filter(|(_, aberto)| *aberto == conversa_id) else {
        return Err(aylis::tr("A pasta não abriu.").into());
    };
    // A seleção do chat para pôr na pasta acaba (7.27; W `abrirPasta`).
    chat::selecao::limpar(ui, chat.form.id);
    let c = FrmPastaAberta::create_in(ui, chat.form.id)?;
    // Por cima de tudo abaixo do cabeçalho do chat (as mensagens e o campo).
    let topo: f32 = [chat.pnlCabecalho.id, chat.pnlDivisorCabecalho.id]
        .into_iter()
        .filter_map(|id| ui.control(id).map(|cb| cb.height() + cb.margins().vertical()))
        .sum();
    c.form.set_align(ui, aylis::prelude::Align::Contents);
    c.form.set_margins(ui, [0.0, topo, 0.0, 0.0].into());
    let estado_da_lista = match PainelDeEstado::embutir(ui, c.pnlEstadoPasta.id) {
        Ok(painel) => painel,
        Err(erro) => {
            ui.free(c.form.id);
            return Err(erro);
        }
    };
    let vm = PastaAbertaViewModel::new(nucleo.clone(), conversa_id, pasta_id);
    let form = c.form.id;
    let mut ponte = Ponte::new(ui, form, nucleo.rt().clone());
    let na_tela = Mutex::new(Arc::new(Vec::new()));
    ponte.estado(vm.estado(), move |ui, estado| {
        mostrar(ui, c, estado_da_lista, &na_tela, estado)
    });
    ponte.eventos(vm.eventos(), ao_evento);
    ui.with_form::<FrmPastaAberta>(form, move |frm, _| {
        frm.data.tela = Some(Tela { vm, _ponte: ponte });
    });
    ui.extension::<PastaAberta>().0 = Some((form, conversa_id, pasta_id));
    pastas::ligacao::marcar_a_aberta(ui);
    // O foco na lista: o Esc e as letras chegam ao form (o clique numa mensagem também o põe lá),
    // sem o anel do botão.
    ui.set_focus(c.lstPasta.id);
    Ok(form)
}

/// Fecha a pasta aberta (o "Voltar ao chat", o Esc, a pasta que sumiu, o "Ver na conversa").
/// Fora de um handler do próprio form: quem está nele fecha pelo [`voltar_ao_chat`].
pub fn fechar(ui: &mut Ui) {
    if let Some((form, _, _)) = ui.extension::<PastaAberta>().0.take()
        && ui.contains(form)
    {
        ui.free(form);
    }
    pastas::ligacao::marcar_a_aberta(ui);
}

/// O "Voltar ao chat" e o Esc: a pasta fecha depois do handler, e o foco volta ao campo.
pub(crate) fn voltar_ao_chat(ui: &mut Ui) {
    ui.poster().post(|ui| {
        fechar(ui);
        chat::ligacao::focar_o_campo(ui);
    });
}

/// "Ver na conversa": a pasta fecha, e a mensagem vai ao meio da lista do chat, destacada; a que o
/// chat ainda não carregou vem pelo "Ir para a mensagem" (7.8, o mesmo salto da citação).
pub(crate) fn ver_na_conversa(ui: &mut Ui, mensagem_id: i64) {
    ui.poster().post(move |ui| {
        fechar(ui);
        chat::ligacao::focar_o_campo(ui);
        chat::salto::ir_para_a_mensagem(ui, mensagem_id);
    });
}

/// O estado do ViewModel na tela (a ponte chama, na thread da tela).
fn mostrar(
    ui: &mut Ui,
    c: FrmPastaAbertaComponents,
    painel: PainelDeEstado,
    na_tela: &Mutex<Arc<Vec<Mensagem>>>,
    estado: EstadoDaPastaAberta,
) {
    if estado.sumiu {
        // A pasta saiu da lista (o web fecha): depois desta entrega, que é do form.
        ui.poster().post(move |ui| {
            if aberta(ui).is_some_and(|(aberta, _, _)| aberta.form.id == c.form.id) {
                fechar(ui);
                chat::ligacao::focar_o_campo(ui);
            }
        });
        return;
    }
    mostrar_o_topo(ui, &c, &estado);
    let vazia = estado.mensagens.is_empty();
    match (&estado.falha, estado.carregando || !estado.carregou) {
        (Some(falha), _) if vazia => {
            let form = c.form.id;
            let tentar: TentarDeNovo = std::rc::Rc::new(move |ui: &mut Ui| {
                ui.with_form::<FrmPastaAberta>(form, |frm, _| {
                    if let Some(tela) = &frm.data.tela {
                        tela.vm.recarregar();
                    }
                });
            });
            painel.erro(ui, falha, Some(tentar));
        }
        (_, true) if vazia => painel.carregando(ui, &aylis::tr("Carregando mensagens")),
        _ if vazia => painel.vazio(
            ui,
            &aylis::tr("Nenhuma mensagem nesta pasta."),
            &aylis::tr("No chat, arraste ao lado das mensagens para selecioná-las e solte-as aqui no painel."),
            "fluent:folder",
        ),
        _ => painel.esconder(ui),
    }
    c.pnlEstadoPasta.set_visible(ui, painel.visivel(ui));
    c.lytSelecaoPasta.set_visible(ui, !estado.selecionadas.is_empty());
    c.lblSelecionadas
        .set_text(ui, texto_das_selecionadas(estado.selecionadas.len()));

    let antiga = {
        let mut guarda = na_tela.lock().unwrap_or_else(PoisonError::into_inner);
        (!Arc::ptr_eq(&guarda, &estado.mensagens))
            .then(|| std::mem::replace(&mut *guarda, Arc::clone(&estado.mensagens)))
    };
    let (lista, selecionadas, eu) = (Arc::clone(&estado.mensagens), estado.selecionadas.clone(), estado.eu);
    ui.with_form::<FrmPastaAberta>(c.form.id, move |frm, _| {
        frm.data.mensagens = lista;
        frm.data.selecionadas = selecionadas;
        frm.data.eu = eu;
    });
    match antiga {
        Some(antiga) => aplicar_a_lista(ui, &c, &antiga, &estado.mensagens, eu, &estado.selecionadas),
        // Só a seleção (ou o topo) mudou: as linhas à vista de novo.
        None => VirtualList::refresh(ui, c.lstPasta.id),
    }
    ui.invalidate();
}

/// O nome, o ícone na cor da pasta e a contagem.
fn mostrar_o_topo(ui: &mut Ui, c: &FrmPastaAbertaComponents, estado: &EstadoDaPastaAberta) {
    let topo = &estado.cabecalho;
    // A cor é dado do servidor; a que não for `#rrggbb` vale a do tema (doc 01 §10.17).
    let cor = if conversa_modelo::pasta::rgb_da_cor(&topo.cor).is_some() {
        topo.cor.clone()
    } else {
        "primaria".to_owned()
    };
    c.icnPastaAberta.set_color(ui, ColorRef::token(&cor));
    c.lblNomePastaAberta.set_text(ui, topo.nome.as_str());
    c.lblContagemPastaAberta.set_text(ui, texto_da_contagem(topo));
}

/// A lista nova na `lstPasta`: as anteriores entram no topo sem a tela pular (a que estava à
/// mostra fica no lugar); outra lista entra inteira, e a primeira vai ao fim (as mais recentes,
/// embaixo).
fn aplicar_a_lista(
    ui: &mut Ui,
    c: &FrmPastaAbertaComponents,
    antiga: &[Mensagem],
    nova: &[Mensagem],
    eu: i64,
    selecionadas: &[i64],
) {
    let id = c.lstPasta.id;
    match comparar_listas(antiga, nova) {
        MudancaNaLista::Pontas {
            antes,
            depois: 0,
            conteudo,
        } => {
            if antes > 0 {
                let de_cima =
                    VirtualList::item_span(ui, id, 0).map(|(inicio, _)| inicio - VirtualList::scroll_offset(ui, id));
                VirtualList::insert_items(ui, id, 0, antes);
                // A que era a primeira pode perder o separador de dia: preenchida e medida de novo.
                preencher_a_linha(ui, c, antes, nova, eu, selecionadas);
                VirtualList::invalidate_sizes(ui, id, antes, 1);
                if let Some(distancia) = de_cima {
                    VirtualList::scroll_to_item(ui, id, antes, ScrollAlign::Start, distancia);
                }
            }
            if conteudo {
                VirtualList::refresh(ui, id);
            }
        }
        _ => {
            c.lstPasta
                .set_item_count(ui, i64::try_from(nova.len()).unwrap_or(i64::MAX));
            VirtualList::refresh(ui, id);
            if antiga.is_empty()
                && let Some(ultima) = nova.len().checked_sub(1)
            {
                VirtualList::scroll_to_item(ui, id, ultima, ScrollAlign::End, 0.0);
            }
        }
    }
}

/// O que acontece uma vez: a recusa vira o aviso com o título da ação e o texto do servidor.
fn ao_evento(ui: &mut Ui, evento: EventoDaPastaAberta) {
    let EventoDaPastaAberta::Erro { titulo, mensagem } = evento;
    if let Err(erro) = dialogos::avisar(ui, titulo, mensagem, |_| {}) {
        tracing::warn!("o aviso da pasta não abriu: {erro}");
    }
}

/// As peças de uma linha, de um lado (a minha à direita).
struct PecasDaLinha {
    /// A linha toda (com o separador de dia): o menu.
    linha: Panel,
    /// A mensagem, sem o separador: o fundo da seleção (como o web).
    mensagem: Panel,
    dia: Layout,
    pilula: Panel,
    rotulo_do_dia: Label,
    vao: Layout,
    bolha: Panel,
    outra_bolha: Panel,
    texto: Markdown,
    hora: Label,
}

impl PecasDaLinha {
    fn da_linha(ui: &Ui, c: &FrmPastaAbertaComponents, indice: usize, minha: bool) -> Option<Self> {
        let lista = c.lstPasta.id;
        let parte = |modelo: ComponentId| VirtualList::part(ui, lista, indice, modelo);
        let (bolha, outra_bolha, texto, hora) = if minha {
            (
                c.pnlBolhaPropriaPasta.id,
                c.pnlBolhaOutraPasta.id,
                c.mdTextoPropriaPasta.id,
                c.lblHoraPropriaPasta.id,
            )
        } else {
            (
                c.pnlBolhaOutraPasta.id,
                c.pnlBolhaPropriaPasta.id,
                c.mdTextoOutraPasta.id,
                c.lblHoraOutraPasta.id,
            )
        };
        Some(Self {
            linha: Panel {
                id: VirtualList::item(ui, lista, indice)?,
            },
            mensagem: Panel {
                id: parte(c.pnlMensagemPasta.id)?,
            },
            dia: Layout {
                id: parte(c.lytDiaPasta.id)?,
            },
            pilula: Panel {
                id: parte(c.pnlDiaPasta.id)?,
            },
            rotulo_do_dia: Label {
                id: parte(c.lblDiaPasta.id)?,
            },
            vao: Layout {
                id: parte(c.lytVaoPasta.id)?,
            },
            bolha: Panel { id: parte(bolha)? },
            outra_bolha: Panel {
                id: parte(outra_bolha)?,
            },
            texto: Markdown { id: parte(texto)? },
            hora: Label { id: parte(hora)? },
        })
    }
}

/// Preenche a linha do item `indice` (o `on_bind` da `lstPasta`): o separador de dia, o espaço
/// quando muda quem mandou, a bolha do lado de quem mandou (a chamada com o título dela, a oculta
/// com o "Mensagem oculta") e o fundo da seleção. O clique direito abre o menu da mensagem, e o
/// Ctrl + clique seleciona.
pub(crate) fn preencher_a_linha(
    ui: &mut Ui,
    c: &FrmPastaAbertaComponents,
    indice: usize,
    lista: &[Mensagem],
    eu: i64,
    selecionadas: &[i64],
) {
    let (Some(mensagem), Some(arranjo)) = (
        lista.get(indice),
        arranjo_da_linha(lista, indice, eu, false, conversa_registro::fuso_local),
    ) else {
        return;
    };
    let minha = mensagem.remetente_id == eu;
    let Some(p) = PecasDaLinha::da_linha(ui, c, indice, minha) else {
        return;
    };
    p.dia.set_visible(ui, arranjo.dia.is_some());
    if let Some(data) = arranjo.dia {
        let agora = OffsetDateTime::now_utc();
        let hoje = agora.to_offset(conversa_registro::fuso_local(agora)).date();
        p.rotulo_do_dia.set_text(
            ui,
            match rotulo_dia(data, hoje) {
                RotuloDia::Hoje => aylis::tr("Hoje"),
                RotuloDia::Ontem => aylis::tr("Ontem"),
                RotuloDia::Data(data) => formatar_dia(data),
            },
        );
        let largura = largura_do_rotulo(ui, p.rotulo_do_dia) + folga_horizontal(ui, p.pilula.id) + 2.0;
        p.pilula.set_width(ui, f64::from(largura.ceil()));
    }
    p.vao.set_visible(ui, arranjo.mudou_remetente);
    p.outra_bolha.set_visible(ui, false);
    p.bolha.set_visible(ui, true);

    // O conteúdo: o texto da bolha do chat; a chamada, com o título dela (a bolha de chamada do
    // chat fica para quando a pasta mostrar tudo o que o chat mostra).
    let partes = match bolha_de_chamada(mensagem) {
        Some(chamada) if !mensagem.oculta() => vec![ParteDaBolha::Texto(titulo_da_chamada(&chamada))],
        _ => partes_da_bolha(mensagem),
    };
    let disponivel = VirtualList::item_extent(ui, c.lstPasta.id) - folga_horizontal(ui, c.pnlItemPasta.id);
    let maxima = (disponivel * LARGURA_DA_BOLHA).floor().max(1.0);
    let cabe = maxima - folga_horizontal(ui, p.bolha.id) - 2.0;
    let conteudo = preencher_o_texto(ui, p.texto, &partes);
    // O conteúdo de uma linha leva a hora ao lado, como no chat (W `BolhaTextoCurto`).
    let curta = bolha_de_chamada(mensagem).is_some()
        || mensagem.oculta()
        || classificar_mensagem(mensagem) == TipoExibicao::TextoCurto;
    let hora = hora_da_mensagem(mensagem, conversa_registro::fuso_local);
    let com_a_hora = por_a_hora(ui, p.hora, &hora, conteudo, curta, cabe);
    let largura = (com_a_hora + folga_horizontal(ui, p.bolha.id) + 2.0).ceil().min(maxima);
    p.bolha.set_width(ui, f64::from(largura));

    let selecionada = selecionadas.contains(&mensagem.id);
    p.mensagem.set_style(
        ui,
        if selecionada {
            PanelStyle::MensagemDaPastaSelecionada
        } else {
            PanelStyle::MensagemDaPasta
        },
    );
    ligar_a_linha(ui, c, &p, mensagem.id);
}

/// O menu da mensagem (o clique direito em qualquer lugar da linha) e o Ctrl + clique. A linha
/// passa a outra mensagem: o que ela faz troca a cada preenchimento.
fn ligar_a_linha(ui: &mut Ui, c: &FrmPastaAbertaComponents, p: &PecasDaLinha, mensagem_id: i64) {
    // Pelo id: o nome do menu não está no escopo da cópia da linha.
    if let Some(base) = ui.control_mut(p.linha.id) {
        base.set_popup_menu(Some(c.pmnMensagemPasta.id));
    }
    let form = c.form.id;
    // O ponteiro vai só ao controle sob ele: a linha, a mensagem, a bolha e o texto (que recebe o
    // mouse).
    for alvo in [p.linha.id, p.mensagem.id, p.bolha.id, p.texto.id] {
        ui.on(alvo, "on_pointer_down", move |ui, _, args| {
            let EventArgs::Pointer(ponteiro) = args else {
                return;
            };
            let m = ponteiro.modifiers;
            if ponteiro.button == PointerButton::Primary && (m.ctrl || m.meta) && !m.alt {
                ui.with_form::<FrmPastaAberta>(form, move |frm, _| {
                    if let Some(tela) = &frm.data.tela {
                        tela.vm.alternar_selecao(mensagem_id);
                    }
                });
            }
        });
    }
}
