//! O que mexe na janela de conversa separada (o `frmJanelaConversa`, 9.6): abrir (ou trazer a que
//! já está aberta), pôr no lugar, acompanhar o foco e fechar guardando o lugar. As regras estão no
//! [`super`] e no [`conversa_modelo::janela_de_conversa`]; os handlers, no
//! `src/forms/janela_conversa/janela_conversa.rs`.

use aylis::core::{WindowCommand, WindowPlacement};
use aylis::prelude::*;
use conversa_dados::Nucleo;
use conversa_modelo::janela_de_conversa::{self as regras, LugarDaJanela};

use crate::generated::{FrmJanelaConversa, FrmPrincipal};
use crate::telas::chat::ligacao::{self as chat, ChatSeparado};
use crate::telas::chat::{barra_de_gravacao, soltar};
use crate::telas::{self, janela_escondida};

/// A última janela do app que teve o foco (a principal ou uma separada): sem nenhuma ativa, a
/// presença leva a conversa dela, se ela está à mostra.
#[derive(Default)]
struct UltimaUsada(Option<ComponentId>);

/// O "Abrir em nova janela" da lista (o menu e o botão da linha): abre e registra a falha.
pub fn abrir_da_lista(ui: &mut Ui, conversa_id: i64) {
    let Some(nucleo) = telas::nucleo(ui) else {
        return;
    };
    if let Err(erro) = abrir(ui, &nucleo, conversa_id) {
        tracing::warn!(conversa_id, %erro, "a janela da conversa não abriu");
    }
}

/// Abre a conversa `conversa_id` (da lista da conta) numa janela própria e devolve o form da
/// janela. A que já está aberta vem para a frente, sem outra.
pub fn abrir(ui: &mut Ui, nucleo: &Nucleo, conversa_id: i64) -> Result<ComponentId, aylis::Error> {
    let Some(titulo) = nucleo
        .conversas()
        .atuais()
        .iter()
        .find(|c| c.id == conversa_id)
        .map(|c| c.titulo())
    else {
        return Err(aylis::tr("A conversa não abriu.").into());
    };
    if let Some(aberta) = chat::separado_da_conversa(ui, conversa_id) {
        trazer_para_frente(ui, aberta.janela);
        return Ok(aberta.janela);
    }
    let janela = ui.create_form_instance("frmJanelaConversa")?;
    let Some(j) = FrmJanelaConversa::components_of(ui, janela) else {
        ui.free(janela);
        return Err(aylis::tr("A conversa não abriu.").into());
    };
    // A camada "Solte para enviar o arquivo" (4.14) da janela, por cima do chat.
    if let Err(erro) = soltar::preparar(ui, j.zonJanelaConversa.id) {
        tracing::warn!(%erro, "a camada de soltar da janela da conversa não entrou");
    }
    let chat_id = match chat::montar_separado(ui, nucleo, conversa_id, j.zonJanelaConversa.id) {
        Ok(chat_id) => chat_id,
        Err(erro) => {
            ui.free(janela);
            return Err(erro);
        }
    };
    if let Err(erro) = soltar::por_o_chat_embaixo(ui, chat_id) {
        tracing::warn!(%erro, "o chat da janela da conversa não foi para baixo da camada de soltar");
    }
    chat::registrar_separado(
        ui,
        ChatSeparado {
            janela,
            chat: chat_id,
            conversa_id,
        },
    );
    j.form.set_caption(ui, titulo);
    posicionar(ui, nucleo, janela, conversa_id);
    if let Err(erro) = ui.show_owned(janela, None) {
        chat::tirar_separado(ui, janela);
        chat::soltar_o_chat(ui, chat_id, conversa_id);
        ui.free(janela);
        return Err(erro.into());
    }
    tracing::info!(conversa_id, "a conversa abriu numa janela própria");
    ui.poster().post(move |ui| focar_o_campo(ui, janela));
    Ok(janela)
}

/// O cabeçalho do chat `chat` mostrou o título `titulo` (a conversa renomeada também): a janela
/// separada dele, se é de uma, fica com o mesmo título.
pub fn titulo_mudou(ui: &mut Ui, chat: ComponentId, titulo: &str) {
    let Some(s) = chat::separados(ui).into_iter().find(|s| s.chat == chat) else {
        return;
    };
    if let Some(j) = FrmJanelaConversa::components_of(ui, s.janela)
        && j.form.caption(ui) != titulo
    {
        j.form.set_caption(ui, titulo);
    }
}

/// A janela `janela` vem para a frente (já aberta, ou escondida pelo ×), com o foco.
fn trazer_para_frente(ui: &mut Ui, janela: ComponentId) {
    // Já aberto, o `show` só sobe o form na pilha do Aylis.
    let _ = ui.show(janela);
    ui.window_command(janela, WindowCommand::Show);
    if let Some(j) = FrmJanelaConversa::components_of(ui, janela)
        && let Err(erro) = j.form.bring_to_front(ui)
    {
        tracing::warn!(%erro, "a janela da conversa não veio para a frente");
    }
    ui.poster().post(move |ui| focar_o_campo(ui, janela));
}

/// O foco no campo de mensagem do chat da janela `janela`.
fn focar_o_campo(ui: &mut Ui, janela: ComponentId) {
    if let Some((c, _)) = chat::chat_da_janela(ui, janela) {
        ui.set_focus(c.memMensagem.id);
    }
}

/// O lugar da janela antes de ela aparecer: o guardado da conversa, se ainda cai num monitor
/// ligado; senão, 900×700 no meio da principal (na escala do monitor dela). Sem o lugar da
/// principal (os testes sem janela), fica o `screen_center` do form.
fn posicionar(ui: &mut Ui, nucleo: &Nucleo, janela: ComponentId, conversa_id: i64) {
    let areas: Vec<regras::AreaUtil> = ui.monitors().iter().map(|m| m.work_area()).collect();
    if let Some(lugar) = nucleo
        .lugar_da_janela_de_conversa(conversa_id)
        .filter(|lugar| regras::lugar_serve(lugar, &areas))
    {
        ui.set_window_placement(janela, para_o_aylis(lugar));
        return;
    }
    let Some(principal) = FrmPrincipal::components(ui).map(|c| c.form.id) else {
        return;
    };
    let Some(dona) = ui.window_placement(principal).filter(|p| p.width > 0 && p.height > 0) else {
        return;
    };
    let escala = ui
        .form_monitor(principal)
        .and_then(|i| ui.monitors().get(i))
        .map_or(1.0, |m| m.scale);
    let lugar = regras::centrada_sobre(do_aylis(dona), escala);
    ui.set_window_placement(janela, para_o_aylis(lugar));
}

fn para_o_aylis(lugar: LugarDaJanela) -> WindowPlacement {
    WindowPlacement {
        x: lugar.x,
        y: lugar.y,
        width: lugar.largura,
        height: lugar.altura,
        maximized: lugar.maximizada,
        full_screen: false,
    }
}

fn do_aylis(p: WindowPlacement) -> LugarDaJanela {
    LugarDaJanela {
        x: p.x,
        y: p.y,
        largura: p.width,
        altura: p.height,
        maximizada: p.maximized,
    }
}

/// Fecha a janela `janela` (o ×, a conversa que sumiu, o fim da sessão): o lugar dela fica
/// guardado para a próxima, o chat sai (o áudio dela para, se a conversa não está aberta na
/// principal) e a conversa da presença e do foco é refeita.
pub fn fechar(ui: &mut Ui, janela: ComponentId) {
    let Some(s) = chat::tirar_separado(ui, janela) else {
        return;
    };
    if let (Some(nucleo), Some(lugar)) = (telas::nucleo(ui), ui.window_placement(janela))
        && lugar.width > 0
        && lugar.height > 0
    {
        nucleo.guardar_lugar_da_janela_de_conversa(s.conversa_id, do_aylis(lugar));
    }
    telas::definir_janela_ativa(ui, janela, false);
    chat::soltar_o_chat(ui, s.chat, s.conversa_id);
    if ui.contains(janela) {
        ui.free(janela);
    }
    let ultima = &mut ui.extension::<UltimaUsada>().0;
    if *ultima == Some(janela) {
        *ultima = None;
    }
    tracing::info!(conversa_id = s.conversa_id, "a janela da conversa fechou");
    acertar_o_foco(ui);
    acertar_a_visibilidade(ui, None);
}

/// Fecha todas as janelas separadas (o fim da sessão: a próxima conta não vê as conversas desta).
pub fn fechar_todas(ui: &mut Ui) {
    for s in chat::separados(ui) {
        fechar(ui, s.janela);
    }
}

/// A janela separada `janela` ganhou (`ativa`) ou perdeu o foco.
pub fn ativou(ui: &mut Ui, janela: ComponentId, ativa: bool) {
    telas::definir_janela_ativa(ui, janela, ativa);
    if ativa {
        ui.extension::<UltimaUsada>().0 = Some(janela);
    }
    let Some(s) = chat::separado_da_janela(ui, janela) else {
        return;
    };
    if ativa {
        if let Some(nucleo) = telas::nucleo(ui) {
            // A lista volta do servidor, como no foco da principal (2.7), e o app está à mostra.
            nucleo.janela_focada();
            nucleo.definir_janela_visivel(true);
        }
        // O que está à mostra pode ser visto agora (3.10).
        chat::agendar_a_olhada(ui, s.chat);
    } else {
        // A linha "Últimas" vai para a próxima de outra pessoa (3.15).
        chat::com_o_chat(ui, s.chat, |frm| frm.data.ultimas.perdeu_o_foco());
    }
    acertar_o_foco(ui);
}

/// A janela separada `janela` minimizou (`minimizada`) ou voltou.
pub fn minimizou(ui: &mut Ui, janela: ComponentId, minimizada: bool) {
    let Some(s) = chat::separado_da_janela(ui, janela) else {
        return;
    };
    if minimizada {
        chat::com_o_chat(ui, s.chat, |frm| frm.data.ultimas.perdeu_o_foco());
        // A gravação aberta nesta janela pausa, como na principal escondida (Q.5).
        barra_de_gravacao::chat_escondido(ui, s.chat);
        acertar_a_visibilidade(ui, Some(janela));
    } else {
        chat::agendar_a_olhada(ui, s.chat);
        barra_de_gravacao::chat_voltou(ui, s.chat);
        acertar_a_visibilidade(ui, None);
    }
    acertar_o_foco(ui);
}

/// A janela principal ganhou o foco: ela passa a ser a última usada, e a conversa aberta volta a
/// ser a do chat dela (com alguma janela separada aberta, a da separada podia estar no lugar).
pub fn principal_ativou(ui: &mut Ui, principal: ComponentId) {
    ui.extension::<UltimaUsada>().0 = Some(principal);
    if !chat::separados(ui).is_empty()
        && let Some(nucleo) = telas::nucleo(ui)
    {
        nucleo.definir_conversa_aberta(conversa_da_presenca(ui));
    }
}

/// Alguma janela separada está à mostra (não minimizada), fora a `menos`: com ela, o app continua
/// à mostra para a presença (2.16) mesmo com a principal minimizada ou na bandeja.
pub fn alguma_separada_a_mostra(ui: &Ui, menos: Option<ComponentId>) -> bool {
    chat::separados(ui)
        .iter()
        .any(|s| Some(s.janela) != menos && !ui.is_minimized(s.janela))
}

/// O app à mostra para a presença: a principal (nem minimizada nem na bandeja) ou alguma janela
/// separada, fora a `menos` (a que acaba de minimizar).
fn acertar_a_visibilidade(ui: &mut Ui, menos: Option<ComponentId>) {
    let Some(nucleo) = telas::nucleo(ui) else {
        return;
    };
    let principal =
        FrmPrincipal::components(ui).is_some_and(|c| !ui.is_minimized(c.form.id) && !janela_escondida::escondida(ui));
    nucleo.definir_janela_visivel(principal || alguma_separada_a_mostra(ui, menos));
}

/// A conversa aberta do núcleo (a da presença, o WS 63; doc 03 §7.5, E4): a da janela separada com
/// o foco; com a principal ativa, a do chat dela; sem nenhuma ativa, a da última janela usada, se
/// ela é uma separada à mostra; senão, a do chat da principal.
pub fn conversa_da_presenca(ui: &Ui) -> Option<i64> {
    let separados = chat::separados(ui);
    if let Some(s) = separados
        .iter()
        .find(|s| telas::janela_ativa(ui, s.janela) && !ui.is_minimized(s.janela))
    {
        return Some(s.conversa_id);
    }
    let da_principal = chat::aberto(ui).map(|(_, id)| id);
    if FrmPrincipal::components(ui).is_some_and(|c| telas::janela_ativa(ui, c.form.id)) {
        return da_principal;
    }
    let ultima = ui.extension_ref::<UltimaUsada>().and_then(|u| u.0);
    if let Some(s) = ultima.and_then(|u| separados.iter().find(|s| s.janela == u))
        && !ui.is_minimized(s.janela)
    {
        return Some(s.conversa_id);
    }
    da_principal
}

/// A conversa de uma janela separada que a pessoa está olhando (a janela com o foco, não
/// minimizada): a mensagem nova nela não dá toast nem som (5.2, 5.3).
pub fn conversa_separada_em_foco(ui: &Ui) -> Option<i64> {
    chat::separados(ui)
        .into_iter()
        .find(|s| telas::olhando_para(ui, s.chat))
        .map(|s| s.conversa_id)
        // O chat do painel da chamada à vista, com a janela dela no foco (6.24), também.
        .or_else(|| {
            chat::embutidos(ui)
                .into_iter()
                .find(|e| telas::olhando_para(ui, e.chat))
                .map(|e| e.conversa_id)
        })
}

/// A conversa aberta do núcleo e a em foco dos avisos acompanham as janelas.
fn acertar_o_foco(ui: &mut Ui) {
    let Some(nucleo) = telas::nucleo(ui) else {
        return;
    };
    nucleo.definir_conversa_aberta(conversa_da_presenca(ui));
    telas::principal::ligacao::avisar_o_foco(ui, &nucleo);
}

/// Uma tecla que nenhum controle da janela `janela` usou (3.19): a letra vai ao campo do chat dela.
pub fn levar_a_tecla_ao_campo(ui: &mut Ui, janela: ComponentId, tecla: &KeyEvent) {
    chat::levar_a_tecla_ao_campo(ui, janela, tecla);
}

/// Os arquivos soltos na zona `zona` da janela `janela` (4.14): vão para a faixa do campo do chat
/// dela, sem enviar. A zona esvazia, para o mesmo arquivo solto de novo também chegar.
pub fn soltar(ui: &mut Ui, janela: ComponentId, zona: ComponentId, juntos: &str) {
    if let Err(erro) = ui.set_prop_quiet(zona, "files", "") {
        tracing::warn!(%erro, "a zona de soltar da janela da conversa não esvaziou");
    }
    let Some(s) = chat::separado_da_janela(ui, janela) else {
        return;
    };
    let juntos = juntos.to_owned();
    chat::com_o_vm(ui, s.chat, move |vm| vm.anexar_soltos(juntos));
}
