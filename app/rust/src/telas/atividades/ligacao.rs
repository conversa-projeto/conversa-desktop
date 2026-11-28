//! As atividades no form (`forms/atividades/atividades.json`): embutir o `frmAtividades` na página
//! da seção Atividades (`tabAtividades` da janela principal) na primeira vez que ela aparece, abrir
//! a lista no repositório a cada volta (e fechar ao sair), e mostrar a lista. Os handlers ficam no
//! `src/forms/atividades/atividades.rs`.
//!
//! A lista é como a do histórico de chamadas (6.16): as linhas são cópias do modelo desenhado
//! dentro da `VirtualList`, e as peças de uma linha são achadas pelo nome dentro dela. Cada linha é
//! o rótulo de um dia ou uma atividade, com a altura certa pelo `sizes`. O clique (e o Enter) na
//! atividade e o ✓ são ligados a cada preenchimento: a cópia não leva as closures do modelo.

use aylis::controls::VirtualList;
use aylis::prelude::handles::ColorRef;
use aylis::prelude::*;
use conversa_dados::{ListaDeAtividades, Nucleo, SyncManager};
use conversa_modelo::atividade::{Atividade, DestinoDaAtividade};
use time::OffsetDateTime;

use super::{
    ESTILO_CONCLUIDA, ESTILO_PENDENTE, LinhaDasAtividades, cores_do_selo, dica_do_concluir, linhas_das_atividades,
    tamanhos_das_linhas, texto_da_previa, texto_do_vazio, texto_onde_foi, titulo_com_marcas, titulo_do_vazio,
};
use crate::componentes::avatar;
use crate::componentes::estado::{PainelDeEstado, TentarDeNovo};
use crate::generated::{Button, FrmAtividades, FrmAtividadesComponents, FrmPrincipal, Label, Panel};
use crate::mensagens;
use crate::telas::Ponte;
use crate::telas::chamadas::{texto_da_hora, texto_do_dia};
use crate::telas::login::nome_do_servidor;

/// O nome do avatar no modelo da linha (e nas cópias): o `AvatarConversa` do app, que o form não
/// conhece (o gerador só sabe das classes do Aylis), posto pelo código no `lytFotoAtividade`.
const AVATAR: &str = "avtAtividade";

/// O que fica no `Data` do form enquanto ele vive (cai com ele).
pub(crate) struct Tela {
    _ponte: Ponte,
}

/// As atividades embutidas na seção, se já foram abertas nesta sessão.
pub fn aberto(ui: &Ui) -> Option<FrmAtividadesComponents> {
    let principal = FrmPrincipal::components(ui)?;
    ui.children(principal.tabAtividades.id)
        .iter()
        .find_map(|&form| FrmAtividades::components_of(ui, form))
}

/// A seção Atividades apareceu: a lista entra na página (na primeira vez da sessão), e o
/// repositório relê a primeira página e o contador (W `onMounted` → `abrir`). Sem a sincronização
/// (os testes de tela que não precisam dela), a página fica vazia.
pub fn mostrar(ui: &mut Ui) {
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    let Some(sync) = nucleo.sincronizacao().cloned() else {
        return;
    };
    if aberto(ui).is_none()
        && let Err(erro) = embutir(ui, &nucleo, &sync)
    {
        tracing::error!(%erro, "as atividades não abriram");
        return;
    }
    if let Some(c) = aberto(ui) {
        ui.with_form::<FrmAtividades>(c.form.id, |frm, _| frm.data.pediu_mais_depois_de = None);
    }
    abrir_a_lista(&nucleo, &sync);
}

/// A seção saiu de vista (W `onUnmounted` → `fechar`): o WS 61 volta a reler só o contador (e a
/// lista já lida).
pub fn sair_da_secao(ui: &mut Ui) {
    if let Some(sync) = crate::telas::nucleo(ui).and_then(|nucleo| nucleo.sincronizacao().cloned()) {
        sync.atividades().fechar();
    }
}

/// O fim da sessão: a lista sai (a ponte cai junto); a próxima conta abre a dela.
pub fn fechar(ui: &mut Ui) {
    if let Some(c) = aberto(ui) {
        ui.free(c.form.id);
    }
}

/// Lê a primeira página e o contador, fora da thread da tela.
fn abrir_a_lista(nucleo: &Nucleo, sync: &SyncManager) {
    let sync = sync.clone();
    nucleo.rt().spawn(async move {
        sync.atividades().abrir().await;
    });
}

fn embutir(ui: &mut Ui, nucleo: &Nucleo, sync: &SyncManager) -> Result<ComponentId, aylis::Error> {
    let Some(principal) = FrmPrincipal::components(ui) else {
        return Err(aylis::tr("As atividades não abriram.").into());
    };
    let c = FrmAtividades::create_in(ui, principal.tabAtividades.id)?;
    c.form.set_align(ui, Align::Client);
    let preparado = por_o_avatar_no_modelo(ui, &c).and_then(|()| PainelDeEstado::embutir(ui, c.pnlEstadoAtividades.id));
    let painel = match preparado {
        Ok(painel) => painel,
        Err(erro) => {
            ui.free(c.form.id);
            return Err(erro);
        }
    };
    let form = c.form.id;
    let mut ponte = Ponte::new(ui, form, nucleo.rt().clone());
    ponte.estado(sync.atividades().lista().assinar(), move |ui, lista| {
        mostrar_a_lista(ui, c, painel, lista)
    });
    ui.with_form::<FrmAtividades>(form, move |frm, _| {
        frm.data.tela = Some(Tela { _ponte: ponte });
    });
    Ok(form)
}

/// O avatar do app no lugar dele no modelo da linha, antes de a lista fazer as cópias.
fn por_o_avatar_no_modelo(ui: &mut Ui, c: &FrmAtividadesComponents) -> Result<(), aylis::Error> {
    let id = ui.create(avatar::CLASSE, Some(c.lytFotoAtividade.id))?;
    ui.set_name(id, AVATAR)?;
    if let Some(base) = ui.control_mut(id) {
        base.set_align(Align::Client);
        base.set_hit_test(false);
    }
    Ok(())
}

/// A lista do repositório na tela (a ponte chama, na thread da tela): o "Carregando...", o erro
/// com o "Tentar de novo", o vazio do web ou as linhas.
fn mostrar_a_lista(ui: &mut Ui, c: FrmAtividadesComponents, painel: PainelDeEstado, lista: ListaDeAtividades) {
    let agora = OffsetDateTime::now_utc();
    let hoje = agora.to_offset(conversa_registro::fuso_local(agora)).date();
    let linhas = linhas_das_atividades(&lista.itens, hoje, conversa_registro::fuso_local);
    let com_lista = !linhas.is_empty();
    if com_lista {
        painel.esconder(ui);
    } else if let Some(erro) = &lista.erro {
        let servidor = crate::telas::nucleo(ui)
            .map(|nucleo| nome_do_servidor(&nucleo))
            .unwrap_or_default();
        let tentar: TentarDeNovo = std::rc::Rc::new(|ui: &mut Ui| {
            if let Some(nucleo) = crate::telas::nucleo(ui)
                && let Some(sync) = nucleo.sincronizacao()
            {
                abrir_a_lista(&nucleo, sync);
            }
        });
        painel.erro(ui, &mensagens::erro_api(erro, &servidor), Some(tentar));
    } else if lista.carregando || !lista.lida {
        painel.carregando(ui, &aylis::tr("Carregando..."));
    } else {
        painel.vazio(ui, &titulo_do_vazio(), &texto_do_vazio(), "heroicons:sino");
    }
    c.pnlEstadoAtividades.set_visible(ui, !com_lista);
    c.lstAtividades.set_visible(ui, com_lista);
    let quantas = i64::try_from(linhas.len()).unwrap_or(i64::MAX);
    c.lstAtividades.set_sizes(ui, &tamanhos_das_linhas(&linhas));
    ui.with_form::<FrmAtividades>(c.form.id, move |frm, _| frm.data.linhas = linhas);
    c.lstAtividades.set_item_count(ui, quantas);
    VirtualList::refresh(ui, c.lstAtividades.id);
    ui.invalidate();
}

/// Perto do fim da lista: as anteriores (W `aoRolar` → `carregarMais`). O repositório não pede
/// de novo no fim, sem lista ou já lendo.
pub(crate) fn pedir_mais(ui: &mut Ui) {
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    let Some(sync) = nucleo.sincronizacao().cloned() else {
        return;
    };
    nucleo.rt().spawn(async move {
        sync.atividades().carregar_mais().await;
    });
}

/// As peças de uma linha (uma cópia do modelo).
#[derive(Clone, Copy)]
pub(crate) struct Linha {
    pub(crate) dia: Panel,
    pub(crate) rotulo_do_dia: Label,
    pub(crate) atividade: Panel,
    pub(crate) avatar: ComponentId,
    pub(crate) selo: Panel,
    pub(crate) texto_do_selo: Label,
    pub(crate) titulo: Label,
    pub(crate) onde: Label,
    pub(crate) previa: Label,
    pub(crate) hora: Label,
    pub(crate) pendente: Panel,
    pub(crate) concluir: Button,
}

impl Linha {
    pub(crate) fn de(ui: &Ui, linha: ComponentId) -> Option<Self> {
        let painel = |nome: &str| ui.find_in(linha, nome).map(|id| Panel { id });
        let rotulo = |nome: &str| ui.find_in(linha, nome).map(|id| Label { id });
        Some(Self {
            dia: painel("pnlDiaAtividade")?,
            rotulo_do_dia: rotulo("lblDiaAtividade")?,
            atividade: painel("pnlAtividade")?,
            avatar: ui.find_in(linha, AVATAR)?,
            selo: painel("pnlSeloAtividade")?,
            texto_do_selo: rotulo("lblSeloAtividade")?,
            titulo: rotulo("lblTituloAtividade")?,
            onde: rotulo("lblOndeAtividade")?,
            previa: rotulo("lblPreviaAtividade")?,
            hora: rotulo("lblHoraAtividade")?,
            pendente: painel("pnlPendenteAtividade")?,
            concluir: Button {
                id: ui.find_in(linha, "btnConcluirAtividade")?,
            },
        })
    }
}

/// Preenche a `linha` da lista com o dia ou a atividade.
pub(crate) fn preencher_linha(ui: &mut Ui, linha: ComponentId, item: &LinhaDasAtividades) {
    let Some(l) = Linha::de(ui, linha) else {
        tracing::warn!("a linha das atividades não tem as peças do modelo");
        return;
    };
    let atividade = match item {
        LinhaDasAtividades::Dia(dia) => {
            l.dia.set_visible(ui, true);
            l.atividade.set_visible(ui, false);
            l.rotulo_do_dia.set_text(ui, texto_do_dia(*dia));
            return;
        }
        LinhaDasAtividades::Atividade(atividade) => atividade,
    };
    l.dia.set_visible(ui, false);
    l.atividade.set_visible(ui, true);
    let estilo = if atividade.pendente {
        ESTILO_PENDENTE
    } else {
        ESTILO_CONCLUIDA
    };
    if l.atividade.style(ui) != estilo {
        l.atividade.set_style(ui, estilo);
    }
    if let Some(a) = ui.get_mut::<avatar::AvatarConversa>(l.avatar) {
        a.display_name = atividade.autor_nome.clone().unwrap_or_default();
        a.emoji.clear();
    }
    let (fundo, cor) = cores_do_selo(atividade.tipo);
    l.selo.set_fill(ui, ColorRef::token(fundo));
    l.texto_do_selo.set_text_color(ui, ColorRef::token(cor));
    l.texto_do_selo.set_text(ui, atividade.texto_do_selo());
    l.titulo.set_text(ui, titulo_com_marcas(atividade));
    let onde = texto_onde_foi(atividade);
    l.onde.set_visible(ui, onde.is_some());
    l.onde.set_text(ui, onde.unwrap_or_default());
    let previa = texto_da_previa(atividade);
    l.previa.set_visible(ui, previa.is_some());
    l.previa.set_text(ui, previa.unwrap_or_default());
    l.hora
        .set_text(ui, texto_da_hora(atividade.criado_em, conversa_registro::fuso_local));
    l.pendente.set_visible(ui, atividade.pendente);
    // O ✓ (ATV-04): só na pendente. O clique não abre a atividade (o `@click` separado do web).
    l.concluir.set_visible(ui, atividade.pendente);
    l.concluir.set_hint(ui, dica_do_concluir(atividade.tipo));
    let id = atividade.id;
    ui.on(l.concluir.id, "on_click", move |ui, _, _| {
        ui.poster().post(move |ui| concluir(ui, id));
    });
    let clicada = atividade.clone();
    ui.on(l.atividade.id, "on_click", move |ui, _, _| {
        abrir(ui, (*clicada).clone())
    });
    let teclada = atividade.clone();
    ui.on(l.atividade.id, "on_key_down", move |ui, _, args| {
        let EventArgs::Key(tecla) = args else {
            return;
        };
        let sem_modificador = !tecla.modifiers.shift && !tecla.modifiers.ctrl && !tecla.modifiers.alt;
        if matches!(tecla.key, Key::Enter | Key::Space) && sem_modificador {
            if !tecla.repeat {
                abrir(ui, (*teclada).clone());
            }
            ui.reply("handled", true);
        }
    });
    ui.invalidate();
}

/// Conclui à mão (o ✓), fora da thread da tela; a lista e o contador mudam pelo repositório.
fn concluir(ui: &mut Ui, atividade_id: i64) {
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    let Some(sync) = nucleo.sincronizacao().cloned() else {
        return;
    };
    nucleo.rt().spawn(async move {
        if let Err(erro) = sync.atividades().concluir(atividade_id).await {
            tracing::info!("a atividade não foi concluída: {}", erro.para_registro());
        }
    });
}

/// O clique na atividade (W `abrir`): a chamada perdida pendente conclui (ATV-04), e a mensagem
/// abre na conversa dela (7.8), ou só a conversa. A que não é da lista da conta não abre nada.
/// Depois do clique: a troca de seção mexe na janela inteira.
fn abrir(ui: &mut Ui, atividade: Atividade) {
    ui.poster().post(move |ui| {
        if atividade.conclui_ao_abrir() {
            concluir(ui, atividade.id);
        }
        let Some(nucleo) = crate::telas::nucleo(ui) else {
            return;
        };
        let abriu = match atividade.destino() {
            Some(DestinoDaAtividade::Mensagem {
                conversa_id,
                mensagem_id,
            }) => crate::telas::chat::salto::abrir_na_mensagem(ui, &nucleo, conversa_id, mensagem_id),
            Some(DestinoDaAtividade::Conversa(conversa_id)) => {
                crate::telas::principal::ligacao::abrir_a_conversa_da_conta(ui, &nucleo, conversa_id)
            }
            None => Ok(false),
        };
        match abriu {
            Ok(true) => {}
            Ok(false) => tracing::debug!("a conversa da atividade não está na lista"),
            Err(erro) => tracing::warn!(%erro, "a conversa da atividade não abriu"),
        }
    });
}
