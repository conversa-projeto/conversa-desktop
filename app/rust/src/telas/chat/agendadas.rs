//! Agendar mensagem e cancelar a agendada (TODO 7.24, FC-514, ENV-13, ENV-14, MSG-17; W
//! `MessageInput.vue`, `AgendarMensagemModal.vue`, `MensagensAgendadasModal.vue` e o
//! `agendadasAtivas` de `stores/chat.ts`; K `feature/chat` `CampoMensagem.kt` e
//! `StatusEAgendamento.kt`). As regras estão no [`conversa_modelo::agendamento`].
//!
//! - **O "Agendar mensagem"** (o relógio à esquerda do "Enviar", o `btnAgendar` do `frmChat`)
//!   aparece com algo no campo e a permissão `agendar` (W `temConteudo &&
//!   auth.pode(CodigoPermissao.Agendar)`), fora da resposta de postagem (o servidor recusa a
//!   agendada). Ele abre a janela "Agendar mensagem" (o `frmAgendar`, `forms/chat/agendar.json`),
//!   com amanhã às 08:00, a "Data", a "Hora" e o erro do web enquanto o horário não vale; o
//!   "Agendar" manda o campo como o "Enviar", com o `visivel_em` ([`ChatViewModel::agendar`]).
//! - **As agendadas que ainda não saíram** ficam fora do chat ([`separar`], na junção das
//!   mensagens do ViewModel) e voltam na hora exata ([`ate_a_saida`]).
//! - **O relógio com o número** (o `btnAgendadas`, no lugar do "Agendar") aparece com o campo vazio
//!   e alguma agendada, e abre "Mensagens agendadas" (o `frmAgendadas`,
//!   `forms/chat/agendadas.json`): o prazo ("hoje 18:00"), o resumo e o "Cancelar", com a
//!   confirmação "Cancelar mensagem agendada" (7.5). A janela acompanha a lista e fecha quando a
//!   última sai (W `watch(agendadasAtivas.length)`).
//! - **O campo** abre espaço para a coluna do relógio quando ela aparece ([`estilo_do_campo`]).

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use aylis::controls::VirtualList;
use aylis::prelude::*;
use conversa_dados::ListaDeMensagens;
use conversa_modelo::agendamento::{
    self, DiaPrazo, ErroAgendamento, data_do_campo, hora_do_campo, instante_local, ler_data_e_hora, quando_prazo,
    separar_agendadas, sugestao_agendamento, validar_agendamento,
};
use conversa_modelo::mensagem::Mensagem;
use time::OffsetDateTime;

use super::acoes::confirmacao_do_ocultar;
use super::ligacao::{self, texto_do_resumo};
use super::{ChatViewModel, resumo_da_mensagem, virada};
use crate::componentes::dialogos;
use crate::generated::{
    FrmAgendadas, FrmAgendadasComponents, FrmAgendar, FrmAgendarComponents, FrmChatComponents, Label, MemoStyle,
};

/// A data do `DateEdit` no formato da regra do agendamento (ISO, `2026-10-24`; vazio sem data).
fn texto_da_data(data: Option<aylis::prelude::Date>) -> String {
    data.map(|d| format!("{:04}-{:02}-{:02}", d.year(), d.month(), d.day()))
        .unwrap_or_default()
}

/// A hora do `TimeEdit` no formato da regra do agendamento (`08:00`; vazio sem hora).
fn texto_da_hora(hora: Option<aylis::prelude::Time>) -> String {
    hora.map(|h| format!("{:02}:{:02}", h.hour(), h.minute()))
        .unwrap_or_default()
}
use crate::telas::Ponte;

/// A folga depois da hora da agendada: o temporizador do sistema pode adiantar um pouco, e na hora
/// exata ela já saiu ([`agendamento::agendada_futura`]).
const FOLGA: Duration = Duration::from_millis(50);

/// O que os botões do relógio e as janelas sabem de um chat.
#[derive(Default)]
struct Agendamento {
    /// A permissão `agendar`, fora da resposta de postagem.
    pode_agendar: bool,
    /// Texto ou arquivo no campo (o último que a tela disse).
    algo_no_campo: bool,
    /// As minhas agendadas que ainda não saíram, na ordem do horário.
    agendadas: Vec<Mensagem>,
    /// O estilo do campo posto por último (`""`: o do form).
    estilo: Option<MemoStyle>,
    /// A janela "Agendar mensagem" aberta.
    agendar: Option<ComponentId>,
    /// A janela "Mensagens agendadas" aberta.
    lista: Option<ComponentId>,
}

/// O [`Agendamento`] de cada chat, pelo form do chat (no `Ui`): o da principal e o de cada janela
/// separada (9.6) têm o seu. O chat sem ele (o embutido na chamada) fica sem o agendar.
#[derive(Default)]
struct AgendamentosDosChats(HashMap<ComponentId, Agendamento>);

/// O agendamento do chat `chat`, se ele tem.
fn de(ui: &mut Ui, chat: ComponentId) -> Option<&mut Agendamento> {
    ui.extension::<AgendamentosDosChats>().0.get_mut(&chat)
}

/// O agendamento do chat `chat`, só para ler.
fn de_ref(ui: &Ui, chat: ComponentId) -> Option<&Agendamento> {
    ui.extension_ref::<AgendamentosDosChats>()?.0.get(&chat)
}

/// O chat `chat` saiu: as janelas dele fecham sem fazer nada e o agendamento dele sai.
pub(crate) fn fechou(ui: &mut Ui, chat: ComponentId) {
    fechar_do_chat(ui, chat);
    ui.extension::<AgendamentosDosChats>().0.remove(&chat);
}

/// A lista do chat sem as agendadas que ainda não saíram em `agora`, as agendadas (na ordem do
/// horário) e a hora da próxima saída. Sem agendada, a mesma lista (nada se copia).
pub(crate) fn separar(
    lista: ListaDeMensagens,
    agora: OffsetDateTime,
) -> (ListaDeMensagens, Vec<Mensagem>, Option<OffsetDateTime>) {
    if !lista.iter().any(|m| agendamento::agendada_futura(m, agora)) {
        return (lista, Vec::new(), None);
    }
    let separadas = separar_agendadas(&lista, agora);
    let proxima = separadas.proxima_saida();
    (Arc::new(separadas.visiveis), separadas.agendadas, proxima)
}

/// Espera a hora `proxima` (mais a folga); sem ela, para sempre (o `select!` da junção das
/// mensagens segue pelas outras mudanças).
pub(crate) async fn ate_a_saida(proxima: Option<OffsetDateTime>) {
    let Some(proxima) = proxima else {
        return std::future::pending().await;
    };
    let falta = Duration::try_from(proxima - OffsetDateTime::now_utc()).unwrap_or_default();
    tokio::time::sleep(falta + FOLGA).await;
}

/// O estilo do campo com o "Anexar" à esquerda (`anexar`) e a coluna do relógio à direita, ao
/// lado do "Enviar" (`relogio`): o texto começa e acaba antes dos botões (`app/themes`).
pub fn estilo_do_campo(anexar: bool, relogio: bool) -> MemoStyle {
    match (anexar, relogio) {
        (true, false) => MemoStyle::CampoMensagem,
        (false, false) => MemoStyle::CampoMensagemSemAnexar,
        (true, true) => MemoStyle::CampoMensagemComAgendar,
        (false, true) => MemoStyle::CampoMensagemSemAnexarComAgendar,
    }
}

/// Acerta o estilo do campo do chat `c` pelos botões à mostra (o "Anexar" e a coluna do relógio).
pub(crate) fn acertar_o_campo(ui: &mut Ui, c: &FrmChatComponents) {
    let anexar = c.btnAnexar.visible(ui);
    let coluna = c.lytColunaAgendar.visible(ui);
    // O chat sem o agendar (o embutido na chamada) fica sem a coluna do relógio.
    let Some(estado) = de(ui, c.form.id) else {
        c.memMensagem.set_style(ui, estilo_do_campo(anexar, false));
        return;
    };
    let estilo = estilo_do_campo(anexar, coluna);
    if estado.estilo == Some(estilo) {
        return;
    }
    estado.estilo = Some(estilo);
    c.memMensagem.set_style(ui, estilo);
}

/// O chat `c` acaba de abrir: o estado dos botões dele começa do zero, e o relógio acompanha as
/// agendadas do `vm` (a janela da lista aberta também).
pub(crate) fn acompanhar(ui: &mut Ui, ponte: &mut Ponte, vm: &ChatViewModel, c: FrmChatComponents) {
    ui.extension::<AgendamentosDosChats>()
        .0
        .insert(c.form.id, Agendamento::default());
    ponte.estado(vm.mensagens(), move |ui, mensagens| {
        mostrar_as_agendadas(ui, &c, mensagens.agendadas);
    });
}

/// A permissão de agendar mudou (o estado do chat): `pode` já sem a resposta de postagem.
pub(crate) fn permitir(ui: &mut Ui, c: &FrmChatComponents, pode: bool, algo_no_campo: bool) {
    if let Some(estado) = de(ui, c.form.id) {
        estado.pode_agendar = pode;
    }
    mostrar_os_botoes(ui, c, algo_no_campo);
}

/// O campo mudou: com algo nele, o "Agendar mensagem" (com a permissão); vazio, o relógio com o
/// número (com alguma agendada). A coluna some sem nenhum dos dois, e o campo acompanha.
pub(crate) fn mostrar_os_botoes(ui: &mut Ui, c: &FrmChatComponents, algo_no_campo: bool) {
    let Some(estado) = de(ui, c.form.id) else {
        // O chat sem o agendar: sem o "Agendar mensagem" e sem o relógio.
        c.btnAgendar.set_visible(ui, false);
        c.btnAgendadas.set_visible(ui, false);
        c.lytColunaAgendar.set_visible(ui, false);
        acertar_o_campo(ui, c);
        return;
    };
    estado.algo_no_campo = algo_no_campo;
    let (agendar, quantas) = (estado.pode_agendar && algo_no_campo, estado.agendadas.len());
    let relogio = !algo_no_campo && quantas > 0;
    if c.btnAgendar.visible(ui) != agendar {
        c.btnAgendar.set_visible(ui, agendar);
    }
    if relogio {
        c.btnAgendadas.set_text(ui, quantas.to_string());
        c.btnAgendadas.set_hint(ui, texto_das_agendadas(quantas));
    }
    if c.btnAgendadas.visible(ui) != relogio {
        c.btnAgendadas.set_visible(ui, relogio);
    }
    let coluna = agendar || relogio;
    if c.lytColunaAgendar.visible(ui) != coluna {
        c.lytColunaAgendar.set_visible(ui, coluna);
    }
    acertar_o_campo(ui, c);
}

/// "1 mensagem agendada" / "N mensagens agendadas" (a dica do relógio; W `title`).
pub fn texto_das_agendadas(quantas: usize) -> String {
    if quantas == 1 {
        aylis::tr("1 mensagem agendada")
    } else {
        aylis::tr_with("{0} mensagens agendadas", &[&quantas])
    }
}

/// O erro da janela "Agendar mensagem" (os textos do web).
pub fn texto_do_erro(erro: ErroAgendamento) -> String {
    match erro {
        ErroAgendamento::MuitoCedo => aylis::tr("O envio deve ser no mínimo 5 minutos no futuro"),
        ErroAgendamento::MuitoLonge => aylis::tr("O envio não pode ser mais de 1 ano no futuro"),
    }
}

/// O prazo da linha da lista (W `formatarPrazo`): "hoje 18:00", "amanhã 08:30", "12/10 18:00".
pub fn texto_do_prazo(instante: OffsetDateTime, agora: OffsetDateTime) -> String {
    match quando_prazo(instante, agora, conversa_registro::fuso_local) {
        (DiaPrazo::Hoje, hora) => aylis::tr_with("hoje {0}", &[&hora]),
        (DiaPrazo::Amanha, hora) => aylis::tr_with("amanhã {0}", &[&hora]),
        (DiaPrazo::Outro, data) => data,
    }
}

/// As agendadas mudaram (uma nova, uma que saiu na hora, uma cancelada): o número do relógio e a
/// janela da lista, se aberta. A janela sem nenhuma fecha.
fn mostrar_as_agendadas(ui: &mut Ui, c: &FrmChatComponents, agendadas: Vec<Mensagem>) {
    let Some(estado) = de(ui, c.form.id) else {
        return;
    };
    if estado.agendadas == agendadas {
        return;
    }
    estado.agendadas = agendadas.clone();
    let algo = estado.algo_no_campo;
    let lista = estado.lista;
    mostrar_os_botoes(ui, c, algo);
    let Some(form) = lista.filter(|&f| ui.contains(f)) else {
        return;
    };
    if agendadas.is_empty() {
        ui.set_modal_result(form, ModalResult::Cancel);
        return;
    }
    let quantas = agendadas.len();
    ui.with_form::<FrmAgendadas>(form, move |frm, _| frm.data.agendadas = agendadas);
    if let Some(l) = FrmAgendadas::components_of(ui, form) {
        mostrar_as_linhas(ui, &l, quantas);
    }
}

/// O form do chat da principal, se houver (o que as funções sem o chat usam).
fn da_principal(ui: &Ui) -> Option<ComponentId> {
    ligacao::aberto(ui).map(|(c, _)| c.form.id)
}

/// A janela "Agendar mensagem" aberta pelo chat da principal (para os testes).
pub fn janela_de_agendar(ui: &Ui) -> Option<FrmAgendarComponents> {
    janela_de_agendar_de(ui, da_principal(ui)?)
}

/// A janela "Agendar mensagem" aberta pelo chat `chat` (para os testes e para não abrir duas).
pub fn janela_de_agendar_de(ui: &Ui, chat: ComponentId) -> Option<FrmAgendarComponents> {
    let form = de_ref(ui, chat)?.agendar?;
    FrmAgendar::components_of(ui, form)
}

/// A janela "Mensagens agendadas" aberta pelo chat da principal (para os testes).
pub fn janela_das_agendadas(ui: &Ui) -> Option<FrmAgendadasComponents> {
    janela_das_agendadas_de(ui, da_principal(ui)?)
}

/// A janela "Mensagens agendadas" aberta pelo chat `chat` (para os testes e para não abrir duas).
pub fn janela_das_agendadas_de(ui: &Ui, chat: ComponentId) -> Option<FrmAgendadasComponents> {
    let form = de_ref(ui, chat)?.lista?;
    FrmAgendadas::components_of(ui, form)
}

/// As agendadas que o relógio do chat `chat` conta agora (para os testes).
pub fn agendadas_de(ui: &Ui, chat: ComponentId) -> Vec<Mensagem> {
    de_ref(ui, chat).map(|e| e.agendadas.clone()).unwrap_or_default()
}

/// Fecha as janelas abertas pelo chat da principal sem fazer nada: o chat delas fechou (são
/// modais e ficariam por cima).
pub fn fechar(ui: &mut Ui) {
    if let Some(chat) = da_principal(ui) {
        fechar_do_chat(ui, chat);
    }
}

/// Fecha as janelas abertas pelo chat `chat` sem fazer nada.
fn fechar_do_chat(ui: &mut Ui, chat: ComponentId) {
    if let Some(a) = janela_de_agendar_de(ui, chat) {
        ui.set_modal_result(a.form.id, ModalResult::Cancel);
    }
    if let Some(l) = janela_das_agendadas_de(ui, chat) {
        ui.set_modal_result(l.form.id, ModalResult::Cancel);
    }
}

/// O "Agendar mensagem" do chat `c`: a janela com amanhã às 08:00 (W `watch(aberta)`). O
/// "Agendar" manda o que estiver no campo nessa hora, com o horário ([`ligacao::agendar`]);
/// fechada sem agendar, o foco volta ao campo.
pub(crate) fn abrir_o_agendar(ui: &mut Ui, c: &FrmChatComponents) -> Result<(), aylis::Error> {
    let chat = c.form.id;
    if janela_de_agendar_de(ui, chat).is_some() || !de_ref(ui, chat).is_some_and(|e| e.pode_agendar) {
        return Ok(());
    }
    let sugestao = sugestao_agendamento(virada::agora(ui), conversa_registro::fuso_local);
    let form = ui.create_form_instance("frmAgendar")?;
    let Some(a) = FrmAgendar::components_of(ui, form) else {
        ui.free(form);
        return Err(aylis::tr("A janela de agendar não abriu.").into());
    };
    a.dteData
        .set_date(ui, aylis::prelude::Date::parse_iso(&data_do_campo(sugestao)));
    a.tmeHora
        .set_time(ui, aylis::prelude::Time::parse_iso(&hora_do_campo(sugestao)));
    conferir(ui, &a);
    let campo = c.memMensagem.id;
    ui.show_modal(form, move |ui, resultado| {
        if let Some(estado) = de(ui, chat) {
            estado.agendar = None;
        }
        let quando = ui
            .form_instance_mut::<FrmAgendar>(form)
            .and_then(|frm| frm.data.quando.take());
        ui.free(form);
        match quando.filter(|_| matches!(resultado, ModalResult::Ok)) {
            Some(quando) => ligacao::agendar(ui, chat, quando),
            None => {
                if ui.contains(campo) {
                    ui.set_focus(campo);
                }
            }
        }
    })?;
    if let Some(estado) = de(ui, chat) {
        estado.agendar = Some(form);
    }
    ui.set_focus(a.btnConfirmarAgendar.id);
    Ok(())
}

/// Confere a "Data" e a "Hora" da janela `a` com o relógio de agora (W `erro`): o erro do web
/// embaixo dos campos e o "Agendar" desligado enquanto não vale; um campo vazio só desliga. Devolve
/// o instante escolhido, quando vale.
pub(crate) fn conferir(ui: &mut Ui, a: &FrmAgendarComponents) -> Option<OffsetDateTime> {
    let (data, hora) = (texto_da_data(a.dteData.date(ui)), texto_da_hora(a.tmeHora.time(ui)));
    let (erro, quando) = if data.trim().is_empty() || hora.trim().is_empty() {
        (String::new(), None)
    } else {
        match ler_data_e_hora(&data, &hora) {
            None => (aylis::tr("Data/hora inválida"), None),
            Some(quando) => match validar_agendamento(quando, virada::agora(ui), conversa_registro::fuso_local) {
                Some(erro) => (texto_do_erro(erro), None),
                None => (
                    String::new(),
                    Some(instante_local(quando, conversa_registro::fuso_local)),
                ),
            },
        }
    };
    a.lblErroAgendar.set_visible(ui, !erro.is_empty());
    a.lblErroAgendar.set_text(ui, erro);
    a.btnConfirmarAgendar.set_enabled(ui, quando.is_some());
    quando
}

/// O relógio com o número do chat `c`: a janela "Mensagens agendadas" com as de agora.
pub(crate) fn abrir_as_agendadas(ui: &mut Ui, c: &FrmChatComponents) -> Result<(), aylis::Error> {
    let chat = c.form.id;
    let agendadas = agendadas_de(ui, chat);
    if janela_das_agendadas_de(ui, chat).is_some() || agendadas.is_empty() {
        return Ok(());
    }
    let form = ui.create_form_instance("frmAgendadas")?;
    let Some(l) = FrmAgendadas::components_of(ui, form) else {
        ui.free(form);
        return Err(aylis::tr("A lista das agendadas não abriu.").into());
    };
    let (campo, quantas) = (c.memMensagem.id, agendadas.len());
    ui.with_form::<FrmAgendadas>(form, move |frm, _| {
        frm.data.chat = Some(chat);
        frm.data.agendadas = agendadas;
    });
    mostrar_as_linhas(ui, &l, quantas);
    ui.show_modal(form, move |ui, _| {
        if let Some(estado) = de(ui, chat) {
            estado.lista = None;
        }
        ui.free(form);
        if ui.contains(campo) {
            ui.set_focus(campo);
        }
    })?;
    if let Some(estado) = de(ui, chat) {
        estado.lista = Some(form);
    }
    Ok(())
}

/// A lista com `quantas` linhas; as linhas à mostra são preenchidas de novo depois do handler.
pub(crate) fn mostrar_as_linhas(ui: &mut Ui, l: &FrmAgendadasComponents, quantas: usize) {
    l.lstAgendadas
        .set_item_count(ui, i64::try_from(quantas).unwrap_or(i64::MAX));
    let lista = l.lstAgendadas.id;
    ui.poster().post(move |ui| {
        if ui.contains(lista) {
            VirtualList::refresh(ui, lista);
        }
    });
}

/// Preenche a `linha` da lista (o `on_bind`) com a agendada `mensagem` do chat `chat`: o prazo, o
/// resumo (o do web: o texto, "Imagem", "Áudio" ou "Arquivo") e o "Cancelar", que pergunta antes
/// (7.5: "Cancelar mensagem agendada", "Cancelar envio" e "Voltar"). O clique é ligado a cada
/// preenchimento: a cópia não leva as closures do modelo.
pub(crate) fn preencher(ui: &mut Ui, chat: ComponentId, linha: ComponentId, mensagem: &Mensagem) {
    let achar = |nome: &str| ui.find_in(linha, nome);
    let (Some(prazo), Some(resumo), Some(cancelar)) = (
        achar("lblPrazoAgendada"),
        achar("lblResumoAgendada"),
        achar("btnCancelarAgendada"),
    ) else {
        tracing::warn!("a linha das agendadas não tem os componentes do modelo");
        return;
    };
    let agora = virada::agora(ui);
    let texto = mensagem
        .visivel_em
        .map(|quando| texto_do_prazo(quando, agora))
        .unwrap_or_default();
    Label { id: prazo }.set_text(ui, texto);
    Label { id: resumo }.set_text(ui, texto_do_resumo(&resumo_da_mensagem(mensagem)));
    let mensagem_id = mensagem.id;
    ui.on(cancelar, "on_click", move |ui, _, _| {
        cancelar_a_agendada(ui, chat, mensagem_id)
    });
    ui.invalidate();
}

/// O "Cancelar" de uma linha: a confirmação de sempre (7.5) e, com o "Cancelar envio", o
/// [`ChatViewModel::cancelar_agendada`].
fn cancelar_a_agendada(ui: &mut Ui, chat: ComponentId, mensagem_id: i64) {
    let aberto = dialogos::confirmar(ui, confirmacao_do_ocultar(true), move |ui, sim| {
        if sim {
            ligacao::com_o_vm(ui, chat, move |vm| vm.cancelar_agendada(mensagem_id));
        }
    });
    if let Err(erro) = aberto {
        tracing::warn!("a confirmação do cancelar não abriu: {erro}");
    }
}

#[cfg(test)]
mod testes {
    use time::macros::datetime;

    use super::*;

    const AGORA: OffsetDateTime = datetime!(2026-11-24 14:00 UTC);

    fn mensagem(id: i64, visivel_em: Option<OffsetDateTime>) -> Mensagem {
        Mensagem {
            id,
            remetente_id: 7,
            remetente: "Ana".into(),
            conversa_id: 42,
            inserida: AGORA,
            visivel_em,
            excluida_em: None,
            referencia: None,
            recebida: false,
            visualizada: false,
            reproduzida: false,
            conteudos: Vec::new(),
            reacoes: Vec::new(),
            enviando: false,
            falhou: false,
            postagem: None,
            confirmacao: None,
            postagem_id: None,
            pastas: Vec::new(),
        }
    }

    #[test]
    fn sem_agendada_a_lista_e_a_mesma_sem_copia() {
        let lista: ListaDeMensagens = Arc::new(vec![mensagem(1, None), mensagem(2, Some(AGORA))]);

        let (visiveis, agendadas, proxima) = separar(Arc::clone(&lista), AGORA);

        assert!(Arc::ptr_eq(&visiveis, &lista));
        assert!(agendadas.is_empty());
        assert_eq!(proxima, None);
    }

    #[test]
    fn a_agendada_sai_do_chat_com_a_hora_da_proxima() {
        let amanha = AGORA + time::Duration::days(1);
        let daqui_a_uma_hora = AGORA + time::Duration::hours(1);
        let lista: ListaDeMensagens = Arc::new(vec![
            mensagem(1, None),
            mensagem(2, Some(amanha)),
            mensagem(3, Some(daqui_a_uma_hora)),
        ]);

        let (visiveis, agendadas, proxima) = separar(lista, AGORA);

        assert_eq!(visiveis.iter().map(|m| m.id).collect::<Vec<_>>(), [1]);
        assert_eq!(agendadas.iter().map(|m| m.id).collect::<Vec<_>>(), [3, 2]);
        assert_eq!(proxima, Some(daqui_a_uma_hora));
    }

    #[test]
    fn o_campo_abre_espaco_para_o_relogio_com_e_sem_o_anexar() {
        assert_eq!(estilo_do_campo(true, false), MemoStyle::CampoMensagem);
        assert_eq!(estilo_do_campo(false, false), MemoStyle::CampoMensagemSemAnexar);
        assert_eq!(estilo_do_campo(true, true), MemoStyle::CampoMensagemComAgendar);
        assert_eq!(
            estilo_do_campo(false, true),
            MemoStyle::CampoMensagemSemAnexarComAgendar
        );
    }
}
