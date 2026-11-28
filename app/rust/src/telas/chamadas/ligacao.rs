//! O histórico de chamadas no form (`forms/chamadas/chamadas.json`): embutir o `frmChamadas` na
//! página da seção Chamadas (`tabChamadas` da janela principal) na primeira vez que ela aparece,
//! ler de novo a cada volta, e mostrar o estado do [`super::HistoricoViewModel`]. Os handlers
//! ficam no `src/forms/chamadas/chamadas.rs`.
//!
//! A lista é como as outras do app: as linhas são cópias do modelo desenhado dentro da
//! `VirtualList`, e as peças de uma linha são achadas pelo nome dentro dela. Cada linha é o rótulo
//! de um dia ou uma chamada, com a altura certa pelo `sizes`. O clique (e o Enter) na chamada abre
//! a conversa de origem (W `abrirConversa`), ligado a cada preenchimento: a cópia não leva as
//! closures do modelo.

use std::cell::RefCell;
use std::rc::Rc;

use aylis::controls::VirtualList;
use aylis::prelude::handles::ColorRef;
use aylis::prelude::*;
use conversa_dados::Nucleo;
use conversa_modelo::historico_chamadas::ChamadaNaLinha;
use conversa_modelo::permissoes::PermissoesDeUso;
use time::OffsetDateTime;

use super::{
    CargaDoHistorico, EstadoDoHistorico, HistoricoViewModel, LinhaDoHistorico, Seguindo, cor_da_seta, icone_da_seta,
    linhas_do_historico, pode_ligar, tamanhos_com_os_chats, texto_da_hora, texto_do_detalhe, texto_do_dia,
    texto_do_nome, texto_do_vazio,
};
use crate::componentes::avatar;
use crate::componentes::estado::{PainelDeEstado, TentarDeNovo};
use crate::generated::{Button, FrmChamadas, FrmChamadasComponents, FrmPrincipal, Icon, Label, Panel};
use crate::telas::Ponte;

/// O nome do avatar no modelo da linha (e nas cópias): o `AvatarConversa` do app, que o form não
/// conhece (o gerador só sabe das classes do Aylis), posto pelo código no `lytAvatarHistorico`.
const AVATAR: &str = "avtHistorico";

/// O que fica no `Data` do form enquanto ele vive (cai com ele).
pub(crate) struct Tela {
    pub(crate) vm: HistoricoViewModel,
    _ponte: Ponte,
    /// O fim de cada chamada lê de novo (a 6.16 com a 6.11). Sem o gerenciador (os testes de tela
    /// sem ele), `None`.
    _chamadas: Option<Seguindo>,
}

/// O histórico embutido na seção Chamadas, se já foi aberto nesta sessão.
pub fn aberto(ui: &Ui) -> Option<FrmChamadasComponents> {
    let principal = FrmPrincipal::components(ui)?;
    ui.children(principal.tabChamadas.id)
        .iter()
        .find_map(|&form| FrmChamadas::components_of(ui, form))
}

/// A seção Chamadas apareceu: o histórico entra na página dela (na primeira vez da sessão) e lê de
/// novo. Sem o núcleo (os testes de tela que não precisam dele), a página fica vazia.
pub fn mostrar(ui: &mut Ui) {
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    let form = match aberto(ui) {
        Some(c) => c.form.id,
        None => match embutir(ui, &nucleo) {
            Ok(form) => form,
            Err(erro) => {
                tracing::error!(%erro, "o histórico de chamadas não abriu");
                return;
            }
        },
    };
    com_o_vm(ui, form, HistoricoViewModel::carregar);
}

/// O fim da sessão: o histórico sai (o ViewModel e a ponte caem junto); a próxima conta abre o
/// dela.
pub fn fechar(ui: &mut Ui) {
    if let Some(c) = aberto(ui) {
        ui.free(c.form.id);
    }
}

fn embutir(ui: &mut Ui, nucleo: &Nucleo) -> Result<ComponentId, aylis::Error> {
    let Some(principal) = FrmPrincipal::components(ui) else {
        return Err(aylis::tr("O histórico de chamadas não abriu.").into());
    };
    let c = FrmChamadas::create_in(ui, principal.tabChamadas.id)?;
    c.form.set_align(ui, aylis::prelude::Align::Client);
    let preparado = por_o_avatar_no_modelo(ui, &c).and_then(|()| PainelDeEstado::embutir(ui, c.pnlEstadoHistorico.id));
    let painel = match preparado {
        Ok(painel) => painel,
        Err(erro) => {
            ui.free(c.form.id);
            return Err(erro);
        }
    };
    let vm = HistoricoViewModel::new(nucleo.clone());
    let form = c.form.id;
    let mut ponte = Ponte::new(ui, form, nucleo.rt().clone());
    ponte.estado(vm.estado(), move |ui, estado| mostrar_o_estado(ui, c, painel, estado));
    // Quem pode ligar de cada tipo muda o "Ligar novamente" das linhas à vista.
    ponte.estado(nucleo.permissoes().de_uso().assinar(), move |ui, permissoes| {
        ui.with_form::<FrmChamadas>(form, move |frm, _| frm.data.permissoes = permissoes);
        VirtualList::refresh(ui, c.lstHistorico.id);
    });
    let chamadas = crate::telas::chamada::gerenciador(ui).map(|g| vm.seguir_as_chamadas(g.estado()));
    ui.with_form::<FrmChamadas>(form, move |frm, _| {
        frm.data.tela = Some(Tela {
            vm,
            _ponte: ponte,
            _chamadas: chamadas,
        });
    });
    Ok(form)
}

/// O avatar do app no lugar dele no modelo da linha, antes de a lista fazer as cópias.
fn por_o_avatar_no_modelo(ui: &mut Ui, c: &FrmChamadasComponents) -> Result<(), aylis::Error> {
    let id = ui.create(avatar::CLASSE, Some(c.lytAvatarHistorico.id))?;
    ui.set_name(id, AVATAR)?;
    if let Some(base) = ui.control_mut(id) {
        base.set_align(Align::Client);
        base.set_hit_test(false);
    }
    Ok(())
}

/// Chama `agir` com o ViewModel do histórico `form`, se ele ainda está aberto.
pub(crate) fn com_o_vm(ui: &mut Ui, form: ComponentId, agir: impl FnOnce(&HistoricoViewModel) + 'static) {
    ui.with_form::<FrmChamadas>(form, move |frm, _| {
        if let Some(tela) = &frm.data.tela {
            agir(&tela.vm);
        }
    });
}

/// O estado do ViewModel na tela (a ponte chama, na thread da tela).
fn mostrar_o_estado(ui: &mut Ui, c: FrmChamadasComponents, painel: PainelDeEstado, estado: EstadoDoHistorico) {
    c.btnTodas.set_checked(ui, !estado.so_perdidas);
    c.btnPerdidas.set_checked(ui, estado.so_perdidas);
    let eu = crate::telas::nucleo(ui)
        .and_then(|nucleo| *nucleo.usuario().borrow())
        .unwrap_or_default();
    let agora = OffsetDateTime::now_utc();
    let hoje = agora.to_offset(conversa_registro::fuso_local(agora)).date();
    let linhas = match &estado.carga {
        CargaDoHistorico::Pronta => linhas_do_historico(&estado, eu, hoje, conversa_registro::fuso_local),
        _ => Vec::new(),
    };
    match &estado.carga {
        CargaDoHistorico::Carregando => painel.carregando(ui, &aylis::tr("Carregando...")),
        CargaDoHistorico::Erro(texto) => {
            let form = c.form.id;
            let tentar: TentarDeNovo =
                std::rc::Rc::new(move |ui: &mut Ui| com_o_vm(ui, form, HistoricoViewModel::carregar));
            painel.erro(ui, texto, Some(tentar));
        }
        CargaDoHistorico::Pronta if linhas.is_empty() => {
            painel.vazio(ui, &texto_do_vazio(estado.so_perdidas), "", "heroicons:telefone");
        }
        CargaDoHistorico::Pronta => painel.esconder(ui),
    }
    let com_lista = !linhas.is_empty();
    c.pnlEstadoHistorico.set_visible(ui, !com_lista);
    c.lstHistorico.set_visible(ui, com_lista);
    let quantas = i64::try_from(linhas.len()).unwrap_or(i64::MAX);
    // As chamadas com o chat expandido continuam maiores (a altura medida dele).
    let tamanhos = Rc::new(RefCell::new(Vec::new()));
    let saida = Rc::clone(&tamanhos);
    ui.with_form::<FrmChamadas>(c.form.id, move |frm, _| {
        *saida.borrow_mut() = tamanhos_com_os_chats(&linhas, &frm.data.extras);
        frm.data.linhas = linhas;
    });
    c.lstHistorico.set_sizes(ui, &tamanhos.take());
    c.lstHistorico.set_item_count(ui, quantas);
    VirtualList::refresh(ui, c.lstHistorico.id);
    ui.invalidate();
}

/// As peças de uma linha (uma cópia do modelo).
#[derive(Clone, Copy)]
pub(crate) struct Linha {
    pub(crate) dia: Panel,
    pub(crate) rotulo_do_dia: Label,
    pub(crate) chamada: Panel,
    pub(crate) avatar: ComponentId,
    pub(crate) seta: Icon,
    pub(crate) nome: Label,
    pub(crate) hora: Label,
    pub(crate) detalhe: Label,
    pub(crate) ligar: Button,
    /// O "Ver chat da chamada" (6.29), só com o chat da ligação.
    pub(crate) ver_chat: Button,
    /// O chat da ligação expandido embaixo da chamada (6.29, CHA-26) e o "Abrir o chat completo".
    pub(crate) painel_do_chat: Panel,
    pub(crate) texto_do_chat: Label,
    pub(crate) abrir_completo: Label,
}

impl Linha {
    pub(crate) fn de(ui: &Ui, linha: ComponentId) -> Option<Self> {
        Some(Self {
            dia: Panel {
                id: ui.find_in(linha, "pnlDiaHistorico")?,
            },
            rotulo_do_dia: Label {
                id: ui.find_in(linha, "lblDiaHistorico")?,
            },
            chamada: Panel {
                id: ui.find_in(linha, "pnlChamadaHistorico")?,
            },
            avatar: ui.find_in(linha, AVATAR)?,
            seta: Icon {
                id: ui.find_in(linha, "icnSetaHistorico")?,
            },
            nome: Label {
                id: ui.find_in(linha, "lblNomeHistorico")?,
            },
            hora: Label {
                id: ui.find_in(linha, "lblHoraHistorico")?,
            },
            detalhe: Label {
                id: ui.find_in(linha, "lblDetalheHistorico")?,
            },
            ligar: Button {
                id: ui.find_in(linha, "btnLigarNovamente")?,
            },
            ver_chat: Button {
                id: ui.find_in(linha, "btnVerChatHistorico")?,
            },
            painel_do_chat: Panel {
                id: ui.find_in(linha, "pnlChatHistorico")?,
            },
            texto_do_chat: Label {
                id: ui.find_in(linha, "lblChatHistorico")?,
            },
            abrir_completo: Label {
                id: ui.find_in(linha, "lblAbrirChatCompletoHistorico")?,
            },
        })
    }
}

/// Preenche a `linha` da lista com o dia ou a chamada.
pub(crate) fn preencher_linha(
    ui: &mut Ui,
    form: ComponentId,
    linha: ComponentId,
    item: &LinhaDoHistorico,
    permissoes: &PermissoesDeUso,
) {
    let Some(l) = Linha::de(ui, linha) else {
        tracing::warn!("a linha do histórico não tem as peças do modelo");
        return;
    };
    let chamada = match item {
        LinhaDoHistorico::Dia(dia) => {
            l.dia.set_visible(ui, true);
            l.chamada.set_visible(ui, false);
            l.painel_do_chat.set_visible(ui, false);
            l.rotulo_do_dia.set_text(ui, texto_do_dia(*dia));
            return;
        }
        LinhaDoHistorico::Chamada(chamada) => chamada,
    };
    l.dia.set_visible(ui, false);
    l.chamada.set_visible(ui, true);
    let nome = texto_do_nome(&chamada.nome);
    l.nome.set_text(ui, nome.as_str());
    l.nome.set_text_color(
        ui,
        if chamada.perdida {
            ColorRef::token("chamada_perdida")
        } else {
            ColorRef::token("texto_titulo")
        },
    );
    l.seta.set_icon(ui, icone_da_seta(chamada.seta));
    l.seta.set_color(ui, ColorRef::token(cor_da_seta(chamada.cor_da_seta)));
    l.hora
        .set_text(ui, texto_da_hora(chamada.criado_em, conversa_registro::fuso_local));
    l.detalhe.set_text(ui, texto_do_detalhe(chamada.tipo, chamada.detalhe));
    // "Ligar novamente" (6.6; W `religar`): o mesmo tipo e as mesmas pessoas, só para quem pode
    // ligar daquele tipo. O clique não abre a conversa (o `@click.stop` do web).
    l.ligar.set_visible(ui, pode_ligar(permissoes, chamada.tipo));
    let (tipo, participantes, conversa_id) = (chamada.tipo, chamada.participantes.clone(), chamada.conversa_id);
    ui.on(l.ligar.id, "on_click", move |ui, _, _| {
        let participantes = participantes.clone();
        ui.poster()
            .post(move |ui| crate::telas::chamada::ligar_para(ui, tipo, participantes, conversa_id));
    });
    preencher_o_chat(ui, form, &l, chamada);
    if let Some(a) = ui.get_mut::<avatar::AvatarConversa>(l.avatar) {
        a.display_name = nome;
        a.emoji.clear();
    }
    let conversa = chamada.conversa_id;
    ui.on(l.chamada.id, "on_click", move |ui, _, _| {
        abrir_a_conversa(ui, form, conversa)
    });
    ui.on(l.chamada.id, "on_key_down", move |ui, _, args| {
        let EventArgs::Key(tecla) = args else {
            return;
        };
        let sem_modificador = !tecla.modifiers.shift && !tecla.modifiers.ctrl && !tecla.modifiers.alt;
        if matches!(tecla.key, Key::Enter | Key::Space) && sem_modificador {
            if !tecla.repeat {
                abrir_a_conversa(ui, form, conversa);
            }
            ui.reply("handled", true);
        }
    });
    ui.invalidate();
}

/// "Ver chat da chamada" (6.29, CHA-26; W `ChamadaHistorico`, o `alternarChat`): só para quem é
/// membro do chat (o servidor só manda o `conversa_chat_id` a ele). O clique expande o chat da
/// ligação embaixo da chamada, só para ler, e a linha cresce a altura dele; de novo, recolhe. Com
/// ele aberto, "Abrir o chat completo" abre o grupo na principal. Os cliques não abrem a conversa
/// de origem (ficam fora do `pnlChamadaHistorico`).
fn preencher_o_chat(ui: &mut Ui, form: ComponentId, l: &Linha, chamada: &ChamadaNaLinha) {
    use crate::telas::chat_da_ligacao::{self as chat_da_ligacao, ligacao as expansoes};
    let Some(lista) = FrmChamadas::components_of(ui, form).map(|c| c.lstHistorico.id) else {
        return;
    };
    let chat = chat_da_ligacao::tem_chat(chamada.conversa_chat_id);
    let texto = chat.and_then(|_| expansoes::texto_expandido(ui, lista, chamada.id));
    let expandido = texto.is_some();
    l.ver_chat.set_visible(ui, chat.is_some());
    let rotulo = chat_da_ligacao::texto_do_alternar(expandido);
    l.ver_chat.set_hint(ui, rotulo.clone());
    l.ver_chat.set_accessible_name(ui, rotulo);
    l.painel_do_chat.set_visible(ui, expandido);
    l.texto_do_chat.set_text(ui, texto.unwrap_or_default());
    let chamada_id = chamada.id;
    ui.on(l.ver_chat.id, "on_click", move |ui, _, _| {
        if let Some(chat) = chat {
            ui.poster().post(move |ui| {
                let redesenhar: expansoes::Redesenhar =
                    Rc::new(move |ui: &mut Ui, chamada_id: i64| redesenhar_a_linha(ui, form, chamada_id));
                expansoes::alternar(ui, lista, chamada_id, chat, redesenhar);
            });
        }
    });
    ui.on(l.abrir_completo.id, "on_click", move |ui, _, _| {
        if let Some(chat) = chat {
            ui.poster().post(move |ui| expansoes::abrir_na_principal(ui, chat));
        }
    });
    // A altura a mais: a do chat na largura da linha (o texto quebra nela).
    let extra = if expandido {
        let largura = VirtualList::item_extent(ui, lista);
        ui.content_height(l.painel_do_chat.id, largura).unwrap_or(0.0)
    } else {
        0.0
    };
    acertar_a_altura(ui, form, chamada_id, extra);
}

/// A chamada `chamada_id` passou a ter `extra` de altura a mais: o `sizes` da lista muda (depois
/// do `on_bind` que mediu, que roda com o form ocupado).
fn acertar_a_altura(ui: &mut Ui, form: ComponentId, chamada_id: i64, extra: f32) {
    ui.with_form::<FrmChamadas>(form, move |frm, ui| {
        let antes = frm.data.extras.get(&chamada_id).copied().unwrap_or(0.0);
        if (antes - extra).abs() < 0.5 {
            return;
        }
        if extra > 0.0 {
            frm.data.extras.insert(chamada_id, extra);
        } else {
            frm.data.extras.remove(&chamada_id);
        }
        let tamanhos = tamanhos_com_os_chats(&frm.data.linhas, &frm.data.extras);
        let lista = frm.lstHistorico;
        ui.poster().post(move |ui| {
            lista.set_sizes(ui, &tamanhos);
            ui.invalidate();
        });
    });
}

/// A linha da chamada `chamada_id` preenchida de novo (o chat abriu, fechou ou chegou), se está à
/// vista; a medida no fim do preenchimento acerta a altura.
fn redesenhar_a_linha(ui: &mut Ui, form: ComponentId, chamada_id: i64) {
    let achada = Rc::new(RefCell::new(None));
    let saida = Rc::clone(&achada);
    ui.with_form::<FrmChamadas>(form, move |frm, _| {
        let indice = frm
            .data
            .linhas
            .iter()
            .position(|l| matches!(l, LinhaDoHistorico::Chamada(c) if c.id == chamada_id));
        *saida.borrow_mut() = indice.map(|i| {
            (
                i,
                frm.lstHistorico.id,
                frm.data.linhas[i].clone(),
                frm.data.permissoes.clone(),
            )
        });
    });
    let Some((indice, lista, item, permissoes)) = achada.take() else {
        return;
    };
    if let Some(linha) = VirtualList::item(ui, lista, indice) {
        preencher_linha(ui, form, linha, &item, &permissoes);
    }
}

/// O clique na chamada: a conversa de origem abre na seção Chat, se for da lista da conta. A
/// chamada sem conversa (ou de uma que saiu da lista) não abre nada. Depois do clique: a troca de
/// seção mexe na janela inteira.
fn abrir_a_conversa(ui: &mut Ui, _form: ComponentId, conversa: Option<i64>) {
    let Some(conversa_id) = conversa else {
        return;
    };
    ui.poster().post(move |ui| {
        let Some(nucleo) = crate::telas::nucleo(ui) else {
            return;
        };
        if let Err(erro) = crate::telas::principal::ligacao::abrir_a_conversa_da_conta(ui, &nucleo, conversa_id) {
            tracing::warn!(%erro, "a conversa da chamada não abriu");
        }
    });
}
