//! A lista de conversas no form (`forms/conversas/conversas.json`): embutir o `frmConversas` no
//! `pnlLista` da janela principal e mostrar nele o estado do [`super::ConversasViewModel`]. Os
//! handlers ficam no `src/forms/conversas.rs` (o arquivo que a IDE liga ao form).
//!
//! As linhas são cópias do modelo desenhado dentro da `lstConversas` (o `pnlLinha`): a lista
//! cria só as que estão à vista e as reaproveita ao rolar. Cada cópia é um escopo de nomes
//! próprio, então os componentes de uma linha são achados pelo nome dentro dela
//! ([`ComponentesDaLinha`]). Uma linha mostra uma conversa (`pnlItem`) ou o cabeçalho de uma
//! seção (`pnlSecao`); a altura de cada uma vem do form.

use std::rc::Rc;

use conversa_dados::Nucleo;
use conversa_modelo::lista::{PreviaConversa, RotuloData};
use iron::controls::{Presence, VirtualList};
use iron::prelude::*;

use super::{ConversasViewModel, EstadoDaLista, ItemConversa, LinhaDaLista, Presenca, SecaoDaLista, SinaisDaLista};
use crate::componentes::avatar;
use crate::componentes::estado::{PainelDeEstado, TentarDeNovo, TextosDoEstado};
use crate::generated::{ActivityIndicator, Badge, FrmConversas, FrmConversasComponents, Icon, Label, Panel};
use crate::telas::principal::texto_do_contador;
use crate::telas::{EstadoDaTela, Ponte};

/// O nome do avatar no modelo da linha (e nas cópias): o `AvatarConversa` do app, que o form não
/// cria (a IDE só conhece as classes do Iron).
const AVATAR: &str = "avtConversa";

/// O que fica no `Data` do form enquanto ele vive (cai com ele).
pub(crate) struct Tela {
    pub(crate) vm: ConversasViewModel,
    _ponte: Ponte,
}

/// Põe um `frmConversas` dentro de `pai`, ocupando tudo, com o ViewModel e a ponte no `Data` dele,
/// e começa a carga (a cópia local e o `GET /conversas`).
pub fn embutir(ui: &mut Ui, pai: ComponentId, nucleo: &Nucleo) -> Result<FrmConversasComponents, iron::Error> {
    let c = FrmConversas::create_in(ui, pai)?;
    c.form.set_align(ui, "client");
    por_o_avatar_no_modelo(ui, &c)?;
    let painel = PainelDeEstado::embutir(ui, c.pnlEstadoLista.id)?;
    let vm = ConversasViewModel::new(nucleo.clone());
    let mut ponte = Ponte::new(ui, c.form.id, nucleo.rt().clone());
    ponte.estado(vm.estado(), move |ui, estado| mostrar(ui, c, painel, estado));
    vm.iniciar();
    ui.with_form::<FrmConversas>(c.form.id, move |frm, _| {
        frm.data.tela = Some(Tela { vm, _ponte: ponte });
    });
    Ok(c)
}

/// Os sinais de agora (a presença, o digitando, o gravando) na lista aberta. Quem os manda chega
/// na 2.7 (o socket) e na 2.15 (a presença); até lá, só o exemplo da captura.
pub fn definir_sinais(ui: &mut Ui, sinais: SinaisDaLista) {
    let Some(form) = FrmConversas::components(ui).map(|c| c.form.id) else {
        return;
    };
    ui.with_form::<FrmConversas>(form, move |frm, _| {
        if let Some(tela) = &frm.data.tela {
            tela.vm.definir_sinais(sinais);
        }
    });
}

/// O avatar do app no lugar dele no modelo (o `lytAvatar`), antes de a lista fazer as cópias.
fn por_o_avatar_no_modelo(ui: &mut Ui, c: &FrmConversasComponents) -> Result<(), iron::Error> {
    let id = ui.create(avatar::CLASSE, Some(c.lytAvatar.id))?;
    ui.set_name(id, AVATAR)?;
    if let Some(base) = ui.control_mut(id) {
        base.set_align(Align::Client);
        base.set_hit_test(false);
    }
    Ok(())
}

/// Os textos do painel de estado da lista.
fn textos() -> TextosDoEstado {
    TextosDoEstado {
        vazio: iron::tr("Nenhuma conversa ainda"),
        // A lista tem 290 px: a mensagem vai embaixo, onde quebra linha.
        erro: iron::tr("Erro ao carregar"),
        ..TextosDoEstado::default()
    }
}

/// O estado do ViewModel na tela (a ponte chama, na thread da tela): o painel de estado ou a
/// lista. As linhas vão para o `Data` do form antes de a lista refazer as cópias (o `on_bind` lê
/// de lá).
fn mostrar(ui: &mut Ui, c: FrmConversasComponents, painel: PainelDeEstado, estado: EstadoDaLista) {
    let form = c.form.id;
    let tentar: TentarDeNovo = Rc::new(move |ui: &mut Ui| {
        ui.with_form::<FrmConversas>(form, |frm, _| {
            if let Some(tela) = &frm.data.tela {
                tela.vm.atualizar();
            }
        });
    });
    let com_conteudo = painel.mostrar(ui, &estado, &textos(), Some(tentar));
    c.pnlEstadoLista.set_visible(ui, !com_conteudo);
    c.lstConversas.set_visible(ui, com_conteudo);
    let linhas = match estado {
        EstadoDaTela::Conteudo { dados, .. } => dados,
        _ => Vec::new(),
    };
    let (do_item, da_secao) = alturas(ui, &c);
    let alturas: Vec<f32> = linhas
        .iter()
        .map(|linha| match linha {
            LinhaDaLista::Conversa(_) => do_item,
            LinhaDaLista::Secao { .. } => da_secao,
        })
        .collect();
    let quantas = i64::try_from(linhas.len()).unwrap_or(i64::MAX);
    ui.with_form::<FrmConversas>(form, move |frm, _| frm.data.linhas = linhas);
    c.lstConversas.set_item_count(ui, quantas);
    VirtualList::set_sizer(ui, c.lstConversas.id, move |i| {
        alturas.get(i).copied().unwrap_or(do_item)
    });
}

/// A altura da linha de uma conversa (o `item_height` da lista) e a do cabeçalho de uma seção (o
/// `pnlSecao` e o divisor), como desenhadas no form.
fn alturas(ui: &Ui, c: &FrmConversasComponents) -> (f32, f32) {
    let do_item = c.lstConversas.item_height(ui) as f32;
    let da_secao = (c.pnlSecao.height(ui) + c.pnlDivisorLinha.height(ui)) as f32;
    (do_item, da_secao)
}

/// Os componentes de uma linha (uma cópia do modelo), achados pelo nome dentro dela.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ComponentesDaLinha {
    pub(crate) pnl_secao: Panel,
    pub(crate) ico_secao_fechada: Icon,
    pub(crate) ico_secao_aberta: Icon,
    pub(crate) lbl_secao: Label,
    pub(crate) pnl_item: Panel,
    pub(crate) avatar: ComponentId,
    pub(crate) lbl_titulo: Label,
    pub(crate) lbl_hora: Label,
    pub(crate) ico_fixada: Icon,
    pub(crate) ico_grupo: Icon,
    pub(crate) lbl_previa: Label,
    pub(crate) bdg_nao_lidas: Badge,
    pub(crate) act_digitando: ActivityIndicator,
    pub(crate) act_gravando: ActivityIndicator,
}

impl ComponentesDaLinha {
    /// Os componentes da linha `linha`; `None` se falta algum (o form mudou sem o código).
    pub(crate) fn de(ui: &Ui, linha: ComponentId) -> Option<Self> {
        let achar = |nome: &str| ui.find_in(linha, nome);
        Some(Self {
            pnl_secao: Panel { id: achar("pnlSecao")? },
            ico_secao_fechada: Icon {
                id: achar("icoSecaoFechada")?,
            },
            ico_secao_aberta: Icon {
                id: achar("icoSecaoAberta")?,
            },
            lbl_secao: Label { id: achar("lblSecao")? },
            pnl_item: Panel { id: achar("pnlItem")? },
            avatar: achar(AVATAR)?,
            lbl_titulo: Label {
                id: achar("lblTitulo")?,
            },
            lbl_hora: Label { id: achar("lblHora")? },
            ico_fixada: Icon {
                id: achar("icoFixada")?,
            },
            ico_grupo: Icon { id: achar("icoGrupo")? },
            lbl_previa: Label {
                id: achar("lblPrevia")?,
            },
            bdg_nao_lidas: Badge {
                id: achar("bdgNaoLidas")?,
            },
            act_digitando: ActivityIndicator {
                id: achar("actDigitando")?,
            },
            act_gravando: ActivityIndicator {
                id: achar("actGravando")?,
            },
        })
    }
}

/// Preenche a linha `linha` da lista com `conteudo` (o `on_bind`). O clique do cabeçalho abre e
/// fecha a seção: a cópia não leva as closures do modelo, então o clique é ligado a cada
/// preenchimento (o novo substitui o anterior).
pub(crate) fn preencher(ui: &mut Ui, form: ComponentId, linha: ComponentId, conteudo: &LinhaDaLista) {
    let Some(l) = ComponentesDaLinha::de(ui, linha) else {
        tracing::warn!("a linha da lista de conversas não tem os componentes do modelo");
        return;
    };
    match conteudo {
        LinhaDaLista::Secao { secao, quantas, aberta } => {
            l.pnl_item.set_visible(ui, false);
            l.pnl_secao.set_visible(ui, true);
            l.ico_secao_fechada.set_visible(ui, !aberta);
            l.ico_secao_aberta.set_visible(ui, *aberta);
            l.lbl_secao.set_text(ui, texto_da_secao(*secao, *quantas));
            let secao = *secao;
            ui.on(l.pnl_secao.id, "on_click", move |ui, _, _| {
                ui.with_form::<FrmConversas>(form, move |frm, _| {
                    if let Some(tela) = &frm.data.tela {
                        tela.vm.alternar(secao);
                    }
                });
            });
        }
        LinhaDaLista::Conversa(item) => {
            l.pnl_secao.set_visible(ui, false);
            l.pnl_item.set_visible(ui, true);
            preencher_item(ui, &l, item);
        }
    }
}

fn preencher_item(ui: &mut Ui, l: &ComponentesDaLinha, item: &ItemConversa) {
    l.lbl_titulo.set_text(ui, item.titulo.as_str());
    l.lbl_titulo.set_bold(ui, item.nao_lidas > 0);
    l.lbl_hora
        .set_text(ui, item.rotulo.as_ref().map(texto_do_rotulo).unwrap_or_default());
    l.ico_grupo.set_visible(ui, item.grupo);
    l.ico_fixada.set_visible(ui, item.fixada);
    l.lbl_previa.set_text(ui, texto_da_previa(&item.previa));
    match texto_do_contador(i64::from(item.nao_lidas)) {
        Some(numero) => {
            l.bdg_nao_lidas.set_text(ui, numero);
            l.bdg_nao_lidas.set_visible(ui, true);
        }
        None => l.bdg_nao_lidas.set_visible(ui, false),
    }
    l.act_gravando.set_visible(ui, item.gravando);
    l.act_gravando.set_active(ui, item.gravando);
    l.act_digitando.set_visible(ui, item.digitando);
    l.act_digitando.set_active(ui, item.digitando);
    // O avatar: a inicial (ou o emoji do grupo) e a bolinha. A foto chega na Etapa 4.
    let presenca = match item.presenca {
        Presenca::Nenhuma => Presence::None,
        Presenca::Ativo => Presence::Online,
        Presenca::Ausente => Presence::Away,
    };
    if let Some(a) = ui.get_mut::<avatar::AvatarConversa>(l.avatar) {
        a.display_name = item.titulo.clone();
        a.emoji = item.emoji.clone().unwrap_or_default();
        a.presence = presenca;
    }
    ui.invalidate();
}

/// "Chamadas (N)" ou "Arquivadas (N)" (o form põe em maiúsculas, como o web).
pub fn texto_da_secao(secao: SecaoDaLista, quantas: usize) -> String {
    match secao {
        SecaoDaLista::Chamadas => iron::tr_with("Chamadas ({0})", &[&quantas]),
        SecaoDaLista::Arquivadas => iron::tr_with("Arquivadas ({0})", &[&quantas]),
    }
}

/// A segunda linha do item (os textos do Kotlin).
pub fn texto_da_previa(previa: &PreviaConversa) -> String {
    match previa {
        PreviaConversa::SemMensagens => iron::tr("Sem mensagens"),
        PreviaConversa::Imagem => iron::tr("Imagem"),
        PreviaConversa::Figurinha => iron::tr("Figurinha"),
        PreviaConversa::Votacao => iron::tr("📊 Votação"),
        PreviaConversa::SemTexto => iron::tr("Anexo ou chamada"),
        PreviaConversa::Texto(texto) => texto.clone(),
    }
}

/// O rótulo da hora do item.
pub fn texto_do_rotulo(rotulo: &RotuloData) -> String {
    match rotulo {
        RotuloData::Hora(hora) => hora.clone(),
        RotuloData::Ontem => iron::tr("Ontem"),
        RotuloData::Data(data) => data.clone(),
    }
}
