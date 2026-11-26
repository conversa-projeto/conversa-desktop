//! A janela "Resumo da conversa" (TODO 7.21, FC-811, CON-14; W `components/ResumoConversaModal.vue`;
//! K `feature/chat` `ResumoConversa.kt`), no form `forms/chat/resumo_conversa.json`.
//!
//! - **Quem abre:** o "Resumir conversa" do cabeçalho do chat (o `btnResumirConversa`), à mostra
//!   só com a IA do servidor ligada (`recursos.ia`, 4.12; W `v-if="recursos.ia"`);
//! - **os períodos** são as pílulas do web ("Últimas 24 horas", "7 dias", "30 dias", "Últimas 400
//!   mensagens"); o "Resumir" pede (`POST /conversa/resumo`) e, enquanto a IA resume, a janela
//!   consulta a cada 2 s ([`INTERVALO_CONSULTA_RESUMO`]), com "Resumindo N mensagens..." e as
//!   pílulas e o botão desligados;
//! - **o resultado** são os assuntos, cada um com o título, o resumo, as pendências (com o
//!   marcador) e o "Ver na conversa (N mensagens)", que fecha a janela e vai à primeira mensagem
//!   do assunto (o salto da 7.8); em cima, "Resumo de dd/MM às HH:MM · período · N mensagens" e,
//!   embaixo, o aviso de que foi gerado por IA;
//! - **o último resumo da conversa** fica no banco local, por conta (o `ResumosRepositorio`): a
//!   janela que abre de novo o mostra, com o período dele, e o que estava em andamento volta a ser
//!   acompanhado (W `onMounted`);
//! - o ×, o Esc e o fechar da janela largam a consulta (o servidor guarda o resumo por 30 min).

use aylis::controls::VirtualList;
use aylis::prelude::*;
use conversa_dados::Nucleo;
use conversa_modelo::resumo::{
    AssuntoResumo, INTERVALO_CONSULTA_RESUMO, PeriodoResumo, ResumoConversa, ResumoSalvo, StatusResumo,
};
use conversa_rede::ErroApi;
use time::{OffsetDateTime, UtcOffset};
use tokio::task::AbortHandle;

use super::salto;
use crate::generated::{Button, FrmChatComponents, FrmResumoConversa, FrmResumoConversaComponents, Label, Layout};
use crate::telas::ponte::Ponte;

/// O que a janela mostra entre as pílulas e o fim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CorpoDoResumo {
    /// Nada pedido ainda: o convite do web.
    Convite,
    /// A IA resume: "Resumindo N mensagens...".
    Resumindo { mensagens: i32 },
    /// O pedido não foi, ou o resumo deu erro: o motivo.
    Erro(String),
    /// Pronto, sem assunto: "Nenhuma mensagem nesse período."
    Vazio,
    /// Os assuntos, na lista.
    Assuntos,
}

/// O estado da janela aberta (no `Data` do form).
#[derive(Debug, Default)]
pub struct JanelaDoResumo {
    pub(crate) conversa_id: i64,
    /// O período escolhido (`None`: o primeiro, 24 h).
    pub(crate) periodo: Option<PeriodoResumo>,
    /// O resumo à mostra (o pedido agora ou o guardado).
    pub(crate) salvo: Option<ResumoSalvo>,
    /// O pedido que não foi: o motivo (o resumo de antes sai da tela, como no web).
    pub(crate) erro: Option<String>,
    /// O acompanhamento em andamento: largado ao fechar e ao pedir de novo.
    pub(crate) consulta: Option<AbortHandle>,
    /// O "Ver na conversa" escolhido: a mensagem aonde ir depois de a janela fechar.
    pub(crate) ir_para: Option<i64>,
}

impl JanelaDoResumo {
    pub fn nova(conversa_id: i64) -> Self {
        Self {
            conversa_id,
            ..Self::default()
        }
    }

    pub fn periodo(&self) -> PeriodoResumo {
        self.periodo.unwrap_or(PeriodoResumo::Horas24)
    }

    /// A IA ainda resume (W `processando`): as pílulas e o "Resumir" ficam desligados.
    pub fn processando(&self) -> bool {
        self.erro.is_none() && self.salvo.as_ref().is_some_and(|s| s.resumo.processando())
    }

    /// O que vai no meio da janela (a ordem do `v-if` do web).
    pub fn corpo(&self) -> CorpoDoResumo {
        if let Some(erro) = &self.erro {
            return CorpoDoResumo::Erro(erro.clone());
        }
        let Some(salvo) = &self.salvo else {
            return CorpoDoResumo::Convite;
        };
        let resumo = &salvo.resumo;
        match resumo.status {
            StatusResumo::Processando => CorpoDoResumo::Resumindo {
                mensagens: resumo.mensagens,
            },
            StatusResumo::Erro if resumo.erro.trim().is_empty() => {
                CorpoDoResumo::Erro(aylis::tr("Não foi possível resumir a conversa."))
            }
            StatusResumo::Erro => CorpoDoResumo::Erro(resumo.erro.clone()),
            StatusResumo::Concluido if resumo.assuntos.is_empty() => CorpoDoResumo::Vazio,
            StatusResumo::Concluido => CorpoDoResumo::Assuntos,
        }
    }

    /// Os assuntos à mostra (só do resumo pronto).
    pub fn assuntos(&self) -> &[AssuntoResumo] {
        match (&self.erro, &self.salvo) {
            (None, Some(salvo)) if salvo.resumo.status == StatusResumo::Concluido => &salvo.resumo.assuntos,
            _ => &[],
        }
    }

    /// Larga o acompanhamento em andamento, se houver.
    pub(crate) fn largar_a_consulta(&mut self) {
        if let Some(consulta) = self.consulta.take() {
            consulta.abort();
        }
    }
}

/// O nome da pílula do período (W `PERIODOS`).
pub fn texto_do_periodo(periodo: PeriodoResumo) -> String {
    match periodo {
        PeriodoResumo::Horas24 => aylis::tr("Últimas 24 horas"),
        PeriodoResumo::Dias7 => aylis::tr("7 dias"),
        PeriodoResumo::Dias30 => aylis::tr("30 dias"),
        PeriodoResumo::Recentes => aylis::tr("Últimas 400 mensagens"),
    }
}

/// "1 mensagem" ou "N mensagens".
fn quantas_mensagens(quantas: i32) -> String {
    if quantas == 1 {
        aylis::tr("1 mensagem")
    } else {
        aylis::tr_with("{0} mensagens", &[&quantas])
    }
}

/// O texto do botão: "Resumir de novo" com um resumo à mostra que já terminou (W).
pub fn texto_do_botao(janela: &JanelaDoResumo) -> String {
    if janela.erro.is_none() && janela.salvo.is_some() && !janela.processando() {
        aylis::tr("Resumir de novo")
    } else {
        aylis::tr("Resumir")
    }
}

/// "Resumindo N mensagens..." (W: o singular com 1).
pub fn texto_resumindo(mensagens: i32) -> String {
    if mensagens == 1 {
        aylis::tr("Resumindo 1 mensagem...")
    } else {
        aylis::tr_with("Resumindo {0} mensagens...", &[&mensagens])
    }
}

/// "Resumo de dd/MM às HH:MM · período · N mensagens", na hora do `fuso` (W `descricaoGerado`).
pub fn texto_do_gerado(salvo: &ResumoSalvo, fuso: UtcOffset) -> String {
    let local = salvo.gerado_em.to_offset(fuso);
    let dia = format!("{:02}/{:02}", local.day(), u8::from(local.month()));
    let hora = format!("{:02}:{:02}", local.hour(), local.minute());
    aylis::tr_with(
        "Resumo de {0} às {1} · {2} · {3}",
        &[
            &dia,
            &hora,
            &texto_do_periodo(salvo.resumo.periodo),
            &quantas_mensagens(salvo.resumo.mensagens),
        ],
    )
}

/// O aviso do fim da lista (W).
pub fn texto_do_aviso(resumo: &ResumoConversa) -> String {
    aylis::tr_with(
        "Gerado por IA a partir de {0} mensagens. Confira na conversa antes de agir.",
        &[&resumo.mensagens],
    )
}

/// As pendências, uma por linha, com o marcador (o ponto laranja do web).
pub fn texto_das_pendencias(pendencias: &[String]) -> String {
    pendencias
        .iter()
        .map(|p| format!("• {p}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// "Ver na conversa (N mensagens)" (W: o singular com 1).
pub fn texto_do_ver(mensagens: usize) -> String {
    if mensagens == 1 {
        aylis::tr("Ver na conversa (1 mensagem)")
    } else {
        aylis::tr_with("Ver na conversa ({0} mensagens)", &[&mensagens])
    }
}

/// A janela aberta agora, no `Ui` (uma por vez: ela é modal).
#[derive(Default)]
struct JanelaAberta(Option<ComponentId>);

/// A janela do resumo aberta (para os testes e para não abrir duas).
pub fn aberta(ui: &Ui) -> Option<FrmResumoConversaComponents> {
    let form = ui.extension_ref::<JanelaAberta>()?.0?;
    FrmResumoConversa::components_of(ui, form)
}

/// O "Resumir conversa" do cabeçalho segue a IA do servidor (4.12): só à mostra com ela ligada.
pub(crate) fn ligar_o_botao(ponte: &mut Ponte, nucleo: &Nucleo, c: FrmChatComponents) {
    ponte.estado(nucleo.recursos().recursos().assinar(), move |ui, recursos| {
        let ligada = recursos.is_some_and(|r| r.ia);
        if c.btnResumirConversa.visible(ui) != ligada {
            c.btnResumirConversa.set_visible(ui, ligada);
            ui.invalidate();
        }
    });
}

/// Abre a janela do resumo da conversa `conversa_id`, por cima da janela (modal), com o último
/// resumo guardado, se houver. Devolve o form aberto.
pub fn abrir(ui: &mut Ui, nucleo: &Nucleo, conversa_id: i64) -> Result<ComponentId, aylis::Error> {
    if let Some(c) = aberta(ui) {
        return Ok(c.form.id);
    }
    let Some(resumos) = nucleo.resumos().cloned() else {
        return Err(aylis::tr("O resumo da conversa não abriu.").into());
    };
    let form = ui.create_form_instance("frmResumoConversa")?;
    let Some(c) = FrmResumoConversa::components_of(ui, form) else {
        ui.free(form);
        return Err(aylis::tr("O resumo da conversa não abriu.").into());
    };
    ui.with_form::<FrmResumoConversa>(form, move |frm, ui| {
        frm.data.janela = JanelaDoResumo::nova(conversa_id);
        mostrar(ui, form, &frm.data.janela);
    });
    ui.show_modal(form, move |ui, _| {
        ui.extension::<JanelaAberta>().0 = None;
        let ir_para = ui.form_instance_mut::<FrmResumoConversa>(form).and_then(|frm| {
            frm.data.janela.largar_a_consulta();
            frm.data.janela.ir_para.take()
        });
        ui.free(form);
        // O "Ver na conversa": a janela fechou, e o chat vai à mensagem (7.8).
        if let Some(mensagem_id) = ir_para {
            salto::ir_para_a_mensagem(ui, mensagem_id);
        }
    })?;
    ui.extension::<JanelaAberta>().0 = Some(form);
    ui.set_focus(c.btnResumir.id);
    // O guardado volta (W `onMounted`): o em andamento continua a ser acompanhado.
    let poster = ui.poster();
    nucleo.rt().spawn(async move {
        if let Some(salvo) = resumos.ler(conversa_id).await {
            poster.post_to(form, move |ui| {
                com_a_janela(ui, form, move |ui, janela| restaurar(ui, form, janela, salvo));
            });
        }
    });
    Ok(form)
}

/// Roda `f` com a janela do form `form`, se ele ainda existe.
fn com_a_janela(ui: &mut Ui, form: ComponentId, f: impl FnOnce(&mut Ui, &mut JanelaDoResumo) + 'static) {
    if ui.contains(form) {
        ui.with_form::<FrmResumoConversa>(form, move |frm, ui| f(ui, &mut frm.data.janela));
    }
}

/// O resumo guardado chegou do banco: entra, com o período dele, se nada foi pedido antes.
fn restaurar(ui: &mut Ui, form: ComponentId, janela: &mut JanelaDoResumo, salvo: ResumoSalvo) {
    if janela.salvo.is_some() || janela.erro.is_some() || janela.consulta.is_some() {
        return;
    }
    janela.periodo = Some(salvo.resumo.periodo);
    janela.salvo = Some(salvo);
    mostrar(ui, form, janela);
    acompanhar(ui, form, janela);
}

/// A pílula `periodo` foi escolhida (desligada enquanto a IA resume).
pub(crate) fn escolher(ui: &mut Ui, form: ComponentId, janela: &mut JanelaDoResumo, periodo: PeriodoResumo) {
    if !janela.processando() {
        janela.periodo = Some(periodo);
    }
    mostrar(ui, form, janela);
}

/// "Resumir" / "Resumir de novo" (W `resumir`): larga a consulta de antes e pede, fora da tela.
pub(crate) fn resumir(ui: &mut Ui, form: ComponentId, janela: &mut JanelaDoResumo) {
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    let Some(resumos) = nucleo.resumos().cloned() else {
        return;
    };
    if janela.processando() {
        return;
    }
    janela.largar_a_consulta();
    janela.erro = None;
    let (conversa_id, periodo) = (janela.conversa_id, janela.periodo());
    let poster = ui.poster();
    let leitura = nucleo.clone();
    nucleo.rt().spawn(async move {
        let resposta = resumos
            .pedir(conversa_id, periodo)
            .await
            .map_err(|erro| texto_do_erro(&erro, &leitura));
        poster.post_to(form, move |ui| {
            com_a_janela(ui, form, move |ui, janela| pediu(ui, form, janela, resposta));
        });
    });
}

/// O "Resumir" voltou: o resumo novo (e, se em andamento, a consulta) ou o motivo.
fn pediu(ui: &mut Ui, form: ComponentId, janela: &mut JanelaDoResumo, resposta: Result<ResumoSalvo, String>) {
    match resposta {
        Ok(salvo) => {
            janela.erro = None;
            janela.salvo = Some(salvo);
            mostrar(ui, form, janela);
            acompanhar(ui, form, janela);
        }
        Err(erro) => {
            janela.salvo = None;
            janela.erro = Some(erro);
            mostrar(ui, form, janela);
        }
    }
}

/// Consulta o resumo em andamento até ele terminar, fora da tela; cada resposta volta à janela.
/// Sem rede, a consulta continua sem mudar a tela (K); outra falha vira o erro (W).
fn acompanhar(ui: &mut Ui, form: ComponentId, janela: &mut JanelaDoResumo) {
    let Some(salvo) = janela.salvo.clone().filter(|s| s.resumo.processando()) else {
        return;
    };
    let Some(nucleo) = crate::telas::nucleo(ui) else {
        return;
    };
    let Some(resumos) = nucleo.resumos().cloned() else {
        return;
    };
    janela.largar_a_consulta();
    let poster = ui.poster();
    let leitura = nucleo.clone();
    let tarefa = nucleo.rt().spawn(async move {
        resumos
            .acompanhar(salvo, INTERVALO_CONSULTA_RESUMO, move |resposta| {
                let resposta = match resposta {
                    Err(ErroApi::SemConexao { .. }) => return,
                    outra => outra.map_err(|erro| texto_do_erro(&erro, &leitura)),
                };
                poster.post_to(form, move |ui| {
                    com_a_janela(ui, form, move |ui, janela| consultou(ui, form, janela, resposta));
                });
            })
            .await;
    });
    janela.consulta = Some(tarefa.abort_handle());
}

/// Uma consulta voltou: o resumo como está agora, ou o erro (o resumo perdido, W).
fn consultou(ui: &mut Ui, form: ComponentId, janela: &mut JanelaDoResumo, resposta: Result<ResumoSalvo, String>) {
    match resposta {
        Ok(novo) => janela.salvo = Some(novo),
        Err(erro) => {
            if let Some(salvo) = &mut janela.salvo {
                salvo.resumo.status = StatusResumo::Erro;
                salvo.resumo.erro = erro;
            }
        }
    }
    if !janela.processando() {
        janela.consulta = None;
    }
    mostrar(ui, form, janela);
}

/// O texto do erro da API, como o resto do app (o do servidor, ou o da falha).
fn texto_do_erro(erro: &ErroApi, nucleo: &Nucleo) -> String {
    crate::mensagens::erro_api(erro, &crate::telas::login::nome_do_servidor(nucleo))
}

/// As pílulas, com o período de cada uma.
fn pilulas(c: &FrmResumoConversaComponents) -> [(Button, PeriodoResumo); 4] {
    [
        (c.btnPeriodo24h, PeriodoResumo::Horas24),
        (c.btnPeriodo7d, PeriodoResumo::Dias7),
        (c.btnPeriodo30d, PeriodoResumo::Dias30),
        (c.btnPeriodoRecentes, PeriodoResumo::Recentes),
    ]
}

/// Mostra a `janela` no form `form`: as pílulas, o botão, o meio e a lista dos assuntos.
pub(crate) fn mostrar(ui: &mut Ui, form: ComponentId, janela: &JanelaDoResumo) {
    let Some(c) = FrmResumoConversa::components_of(ui, form) else {
        return;
    };
    let (periodo, processando) = (janela.periodo(), janela.processando());
    for (pilula, dela) in pilulas(&c) {
        pilula.set_checked(ui, dela == periodo);
        pilula.set_enabled(ui, !processando);
    }
    c.btnResumir.set_enabled(ui, !processando);
    c.btnResumir.set_text(ui, texto_do_botao(janela));

    let corpo = janela.corpo();
    c.lytResumindo
        .set_visible(ui, matches!(corpo, CorpoDoResumo::Resumindo { .. }));
    if let CorpoDoResumo::Resumindo { mensagens } = corpo {
        c.lblResumindo.set_text(ui, texto_resumindo(mensagens));
    }
    match &corpo {
        CorpoDoResumo::Erro(erro) => c.lblErroResumo.set_text(ui, erro.as_str()),
        _ => c.lblErroResumo.set_text(ui, ""),
    }
    c.lblErroResumo.set_visible(ui, matches!(corpo, CorpoDoResumo::Erro(_)));
    let vazio = match corpo {
        CorpoDoResumo::Convite => Some(aylis::tr(
            "Escolha o período e clique em Resumir. As mensagens são separadas por assunto.",
        )),
        CorpoDoResumo::Vazio => Some(aylis::tr("Nenhuma mensagem nesse período.")),
        _ => None,
    };
    c.lblVazioResumo.set_visible(ui, vazio.is_some());
    if let Some(texto) = vazio {
        c.lblVazioResumo.set_text(ui, texto);
    }

    let com_assuntos = corpo == CorpoDoResumo::Assuntos;
    c.lblGeradoEm.set_visible(ui, com_assuntos);
    c.lblAvisoIa.set_visible(ui, com_assuntos);
    if let (true, Some(salvo)) = (com_assuntos, &janela.salvo) {
        let fuso = conversa_registro::fuso_local(OffsetDateTime::now_utc());
        c.lblGeradoEm.set_text(ui, texto_do_gerado(salvo, fuso));
        c.lblAvisoIa.set_text(ui, texto_do_aviso(&salvo.resumo));
    }
    let quantos = janela.assuntos().len();
    c.lstAssuntos.set_visible(ui, com_assuntos);
    c.lstAssuntos
        .set_item_count(ui, i64::try_from(quantos).unwrap_or(i64::MAX));
    let lista = c.lstAssuntos.id;
    ui.poster().post(move |ui| {
        if ui.contains(lista) {
            VirtualList::refresh(ui, lista);
        }
    });
    ui.invalidate();
}

/// Os componentes de uma linha da lista (uma cópia do modelo).
struct ComponentesDoAssunto {
    titulo: Label,
    resumo: Label,
    pendencias: Label,
    lugar_do_ver: Layout,
    ver: Button,
}

impl ComponentesDoAssunto {
    fn de(ui: &Ui, linha: ComponentId) -> Option<Self> {
        let achar = |nome: &str| ui.find_in(linha, nome);
        Some(Self {
            titulo: Label {
                id: achar("lblTituloAssunto")?,
            },
            resumo: Label {
                id: achar("lblResumoAssunto")?,
            },
            pendencias: Label {
                id: achar("lblPendenciasAssunto")?,
            },
            lugar_do_ver: Layout {
                id: achar("lytVerNaConversa")?,
            },
            ver: Button {
                id: achar("btnVerNaConversa")?,
            },
        })
    }
}

/// Preenche a linha `linha` com o `assunto` (o `on_bind`). O clique do "Ver na conversa" é ligado
/// a cada preenchimento: a cópia não leva as closures do modelo, e o novo substitui o anterior.
pub(crate) fn preencher(ui: &mut Ui, form: ComponentId, linha: ComponentId, assunto: &AssuntoResumo) {
    let Some(l) = ComponentesDoAssunto::de(ui, linha) else {
        tracing::warn!("a linha do resumo não tem os componentes do modelo");
        return;
    };
    l.titulo.set_text(ui, assunto.titulo.as_str());
    l.resumo.set_text(ui, assunto.resumo.as_str());
    l.pendencias.set_visible(ui, !assunto.pendencias.is_empty());
    l.pendencias.set_text(ui, texto_das_pendencias(&assunto.pendencias));
    let primeira = assunto.mensagens.first().copied();
    l.lugar_do_ver.set_visible(ui, primeira.is_some());
    l.ver.set_text(ui, texto_do_ver(assunto.mensagens.len()));
    if let Some(mensagem_id) = primeira {
        ui.on(l.ver.id, "on_click", move |ui, _, _| {
            ver_na_conversa(ui, form, mensagem_id)
        });
    }
    ui.invalidate();
}

/// "Ver na conversa": a janela fecha, e o chat vai à primeira mensagem do assunto (no fechar).
fn ver_na_conversa(ui: &mut Ui, form: ComponentId, mensagem_id: i64) {
    let marcou = ui
        .form_instance_mut::<FrmResumoConversa>(form)
        .map(|frm| frm.data.janela.ir_para = Some(mensagem_id))
        .is_some();
    if marcou {
        ui.set_modal_result(form, ModalResult::Ok);
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use time::macros::{datetime, offset};

    fn salvo(status: StatusResumo, mensagens: i32, assuntos: Vec<AssuntoResumo>, erro: &str) -> ResumoSalvo {
        ResumoSalvo {
            resumo: ResumoConversa {
                id: "r1".into(),
                conversa_id: 42,
                periodo: PeriodoResumo::Dias7,
                status,
                mensagens,
                assuntos,
                erro: erro.into(),
            },
            gerado_em: datetime!(2026-11-24 13:05 UTC),
        }
    }

    fn assunto(mensagens: Vec<i64>) -> AssuntoResumo {
        AssuntoResumo {
            titulo: "Orçamento".into(),
            resumo: "Bruno fecha até quinta.".into(),
            pendencias: vec!["Fechar orçamento".into()],
            mensagens,
        }
    }

    #[test]
    fn o_corpo_segue_a_ordem_do_web() {
        let mut janela = JanelaDoResumo::nova(42);
        assert_eq!(janela.corpo(), CorpoDoResumo::Convite);
        assert_eq!(janela.periodo(), PeriodoResumo::Horas24);
        assert_eq!(texto_do_botao(&janela), "Resumir");

        janela.salvo = Some(salvo(StatusResumo::Processando, 37, Vec::new(), ""));
        assert_eq!(janela.corpo(), CorpoDoResumo::Resumindo { mensagens: 37 });
        assert!(janela.processando());
        assert_eq!(texto_do_botao(&janela), "Resumir");

        janela.salvo = Some(salvo(StatusResumo::Concluido, 0, Vec::new(), ""));
        assert_eq!(janela.corpo(), CorpoDoResumo::Vazio);
        assert_eq!(texto_do_botao(&janela), "Resumir de novo");

        janela.salvo = Some(salvo(StatusResumo::Concluido, 37, vec![assunto(vec![101])], ""));
        assert_eq!(janela.corpo(), CorpoDoResumo::Assuntos);
        assert_eq!(janela.assuntos().len(), 1);

        janela.salvo = Some(salvo(
            StatusResumo::Erro,
            37,
            Vec::new(),
            "A IA não encontrou assuntos para resumir.",
        ));
        assert_eq!(
            janela.corpo(),
            CorpoDoResumo::Erro("A IA não encontrou assuntos para resumir.".into())
        );
        assert!(janela.assuntos().is_empty());

        janela.salvo = Some(salvo(StatusResumo::Erro, 37, Vec::new(), " "));
        assert_eq!(
            janela.corpo(),
            CorpoDoResumo::Erro("Não foi possível resumir a conversa.".into())
        );

        // O pedido que não foi passa na frente do resumo de antes, e o botão volta a "Resumir".
        janela.salvo = Some(salvo(StatusResumo::Processando, 37, Vec::new(), ""));
        janela.erro = Some("A IA não está configurada.".into());
        assert_eq!(janela.corpo(), CorpoDoResumo::Erro("A IA não está configurada.".into()));
        assert!(!janela.processando());
        assert_eq!(texto_do_botao(&janela), "Resumir");
    }

    #[test]
    fn os_textos_sao_os_do_web() {
        let pilulas: Vec<String> = PeriodoResumo::TODOS.into_iter().map(texto_do_periodo).collect();
        assert_eq!(
            pilulas,
            ["Últimas 24 horas", "7 dias", "30 dias", "Últimas 400 mensagens"]
        );
        assert_eq!(texto_resumindo(37), "Resumindo 37 mensagens...");
        assert_eq!(texto_resumindo(1), "Resumindo 1 mensagem...");
        assert_eq!(texto_do_ver(2), "Ver na conversa (2 mensagens)");
        assert_eq!(texto_do_ver(1), "Ver na conversa (1 mensagem)");
        assert_eq!(
            texto_das_pendencias(&["Fechar orçamento".into(), "Ligar para o Bruno".into()]),
            "• Fechar orçamento\n• Ligar para o Bruno"
        );
        let pronto = salvo(StatusResumo::Concluido, 37, vec![assunto(vec![101])], "");
        assert_eq!(
            texto_do_aviso(&pronto.resumo),
            "Gerado por IA a partir de 37 mensagens. Confira na conversa antes de agir."
        );
    }

    #[test]
    fn a_linha_do_gerado_vai_na_hora_local() {
        let mut pronto = salvo(StatusResumo::Concluido, 37, vec![assunto(vec![101])], "");
        assert_eq!(
            texto_do_gerado(&pronto, offset!(-3)),
            "Resumo de 24/11 às 10:05 · 7 dias · 37 mensagens"
        );
        pronto.resumo.mensagens = 1;
        pronto.resumo.periodo = PeriodoResumo::Recentes;
        assert_eq!(
            texto_do_gerado(&pronto, offset!(-3)),
            "Resumo de 24/11 às 10:05 · Últimas 400 mensagens · 1 mensagem"
        );
    }
}
