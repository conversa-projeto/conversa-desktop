//! A bolha da votação (TODO 7.15, FC-516, MSG-20; W `components/BolhaEnquete.vue`,
//! `EnqueteResumo.vue` e `utils/prazoEnquete.ts`; K `feature/chat` `BolhaEnquete`). As regras ficam
//! no [`conversa_modelo::enquete`], e a votação vem do [`conversa_dados::EnquetesRepositorio`] (o
//! `GET /enquete?id=`, com as leituras juntadas, e o WS 62 relendo a que já foi lida).
//!
//! - **A bolha** (`pnlEnqueteOutro` e `pnlEnquetePropria` do `frmChat`, no lugar do marcador da
//!   3.14) mostra "📊 pergunta", "Escolha uma opção" (ou "Escolha uma ou mais opções") com o
//!   "· encerra hoje 18:00" da data final, uma linha por opção (o marcador redondo na única e
//!   quadrado na múltipla, o texto, a contagem, a barra sobre quem votou e os nomes), "N pessoas
//!   votaram" e a hora. Até a votação chegar, "Carregando votação..."; a que não abre, o erro do
//!   servidor.
//! - **Votar** é o clique (ou o Enter e o Espaço) na opção: vai a lista inteira
//!   ([`Enquete::votos_ao_tocar`]); na única, outra opção troca e a marcada tira. O voto só aparece
//!   quando o servidor responde (a votação que volta substitui a guardada).
//! - **Encerrada** (à mão ou com o prazo vencido com a bolha à mostra: o `tmrPrazoEnquete` refaz a
//!   bolha na hora), "🔒 Votação encerrada" com o momento, as mais votadas com o 🏆, e nada de votar.
//! - **Quem criou** muda a data final ("Definir data final"/"Alterar data final": a janela
//!   `frmPrazoVotacao`, com "Tirar data"); quem criou e o dono do grupo encerram ("Encerrar
//!   votação", com a confirmação de perigo do web). O erro do servidor fica na bolha.
//! - **A oculta revelada** (3.6) mostra o resumo, só para leitura (W `EnqueteResumo.vue`).
//!
//! A cópia das linhas das opções segue o jeito das respostas da postagem (3.18): o modelo
//! escondido no form e as cópias feitas pelo código ([`ligacao::copias_das_respostas`]).

use std::collections::{HashMap, HashSet};

use aylis::controls::VirtualList;
use aylis::core::TextStyle;
use aylis::prelude::*;
use conversa_dados::{EnquetesPorId, Nucleo};
use conversa_modelo::chat::{TipoExibicao, classificar_mensagem};
use conversa_modelo::enquete::{
    DiaDoPrazo, Enquete, ErroPrazo, dia_do_prazo, escrever_data_hora_local, id_da_enquete, ler_data_hora_local,
    porcentagem_da_opcao, sugestao_prazo_enquete, validar_prazo_enquete,
};
use conversa_modelo::mensagem::Mensagem;
use time::{Date as Dia, OffsetDateTime, UtcOffset};

use super::ParteDaBolha;
use super::ligacao::{self, copias_das_respostas, peca_da_copia};
use crate::componentes::dialogos::{self, Confirmacao};
use crate::generated::{
    Button, FrmChatComponents, FrmPrazoVotacao, FrmPrazoVotacaoComponents, Icon, Label, Layout, Panel, PanelStyle,
    ProgressBar,
};
use crate::telas::{self, Ponte};

/// A largura da bolha (o `w-72` do web), até a máxima da linha.
pub const LARGURA_DA_BOLHA_DA_ENQUETE: f32 = 288.0;

/// O que a linha de uma opção ocupa além do texto: o padding da bolha (12 + 12) e o da opção
/// (8 + 8), o marcador com o vão (16 + 8) e a contagem com o vão (24 + 8), como no form.
const FORA_DO_TEXTO_DA_OPCAO: f32 = 96.0;

/// A altura mínima da primeira linha da opção (a do marcador com as margens, no form).
const ALTURA_DA_LINHA_DA_OPCAO: f32 = 20.0;

/// A folga depois do prazo, para a bolha virar encerrada já passada a hora.
const FOLGA_DO_PRAZO_MS: f64 = 50.0;

/// A espera mais longa do temporizador (um dia): o prazo de daqui a meses arma de novo.
const ESPERA_MAXIMA_MS: f64 = 86_400_000.0;

// ---------------------------------------------------------------------------------------------
// Os textos e o que a bolha mostra (as regras da tela, com teste)
// ---------------------------------------------------------------------------------------------

/// "hoje 18:00", "amanhã 08:30" ou "12/10 18:00" (W `formatarPrazo`), no fuso `fuso`, com o `hoje`
/// de lá.
pub fn texto_do_prazo(data: OffsetDateTime, fuso: UtcOffset, hoje: Dia) -> String {
    match dia_do_prazo(data, fuso, hoje) {
        (DiaDoPrazo::Hoje, hora) => aylis::tr_with("hoje {0}", &[&hora]),
        (DiaDoPrazo::Amanha, hora) => aylis::tr_with("amanhã {0}", &[&hora]),
        (DiaDoPrazo::Data(dia), hora) => format!("{dia} {hora}"),
    }
}

/// "1 pessoa votou" / "N pessoas votaram" (W).
pub fn texto_do_total(total: i32) -> String {
    if total == 1 {
        aylis::tr("1 pessoa votou")
    } else {
        aylis::tr_with("{0} pessoas votaram", &[&total])
    }
}

/// O erro da data final (W `erroPrazo`).
pub fn texto_do_erro_do_prazo(erro: ErroPrazo) -> String {
    match erro {
        ErroPrazo::SemData => aylis::tr("Informe a data e a hora"),
        ErroPrazo::NoPassado => aylis::tr("A data final precisa estar no futuro"),
        ErroPrazo::MuitoLonge => aylis::tr("A data final não pode passar de 1 ano"),
    }
}

/// Uma opção como a bolha a mostra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpcaoNaBolha {
    pub id: i64,
    /// O texto, com o 🏆 na mais votada da encerrada.
    pub texto: String,
    pub votos: usize,
    /// A barra, sobre quem votou ([`porcentagem_da_opcao`]).
    pub porcentagem: u32,
    /// Os nomes de quem votou, embaixo da barra (vazio: a linha some).
    pub votantes: String,
    /// A dica da opção: os nomes, ou "Ninguém votou ainda" (W `title`).
    pub dica: String,
    pub marcada: bool,
    pub vencedora: bool,
}

/// A bolha da votação, pronta para o form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BolhaDaEnquete {
    /// "📊 pergunta".
    pub pergunta: String,
    /// "Escolha uma opção · encerra hoje 18:00" ou "🔒 Votação encerrada hoje 18:00".
    pub situacao: String,
    /// Encerrada agora (à mão ou o prazo vencido): ninguém vota, e as opções não reagem.
    pub fechada: bool,
    /// O marcador quadrado (a múltipla) ou redondo.
    pub multipla: bool,
    pub opcoes: Vec<OpcaoNaBolha>,
    /// "N pessoas votaram".
    pub total: String,
    /// O botão da data final ("Definir data final"/"Alterar data final"), para quem criou.
    pub prazo: Option<String>,
    /// O "Encerrar votação", para quem criou e o dono do grupo.
    pub encerrar: bool,
}

/// O que a bolha de `enquete` mostra `agora`, no fuso `fuso` (W `BolhaEnquete.vue`).
pub fn bolha_da_enquete(enquete: &Enquete, agora: OffsetDateTime, fuso: UtcOffset) -> BolhaDaEnquete {
    let hoje = agora.to_offset(fuso).date();
    let fechada = enquete.fechada(agora);
    let situacao = if fechada {
        match enquete.momento_do_encerramento() {
            Some(momento) => aylis::tr_with("🔒 Votação encerrada {0}", &[&texto_do_prazo(momento, fuso, hoje)]),
            None => aylis::tr("🔒 Votação encerrada"),
        }
    } else {
        match (enquete.multipla, enquete.encerra_em) {
            (false, None) => aylis::tr("Escolha uma opção"),
            (true, None) => aylis::tr("Escolha uma ou mais opções"),
            (false, Some(prazo)) => {
                aylis::tr_with("Escolha uma opção · encerra {0}", &[&texto_do_prazo(prazo, fuso, hoje)])
            }
            (true, Some(prazo)) => aylis::tr_with(
                "Escolha uma ou mais opções · encerra {0}",
                &[&texto_do_prazo(prazo, fuso, hoje)],
            ),
        }
    };
    let vencedoras = enquete.vencedoras(agora);
    let opcoes = enquete
        .opcoes
        .iter()
        .map(|opcao| {
            let vencedora = vencedoras.contains(&opcao.id);
            let votantes = opcao.nomes_dos_votantes();
            OpcaoNaBolha {
                id: opcao.id,
                texto: if vencedora {
                    format!("🏆 {}", opcao.texto)
                } else {
                    opcao.texto.clone()
                },
                votos: opcao.votantes.len(),
                porcentagem: porcentagem_da_opcao(opcao.votantes.len(), enquete.total_votantes),
                dica: if votantes.is_empty() {
                    aylis::tr("Ninguém votou ainda")
                } else {
                    votantes.clone()
                },
                votantes,
                marcada: enquete.marcada(opcao.id),
                vencedora,
            }
        })
        .collect();
    let prazo = (!fechada && enquete.pode_alterar_prazo).then(|| {
        if enquete.encerra_em.is_some() {
            aylis::tr("Alterar data final")
        } else {
            aylis::tr("Definir data final")
        }
    });
    BolhaDaEnquete {
        pergunta: format!("📊 {}", enquete.pergunta),
        situacao,
        fechada,
        multipla: enquete.multipla,
        opcoes,
        total: texto_do_total(enquete.total_votantes),
        prazo,
        encerrar: !fechada && enquete.pode_encerrar,
    }
}

/// O estilo do marcador da opção: redondo na única e quadrado na múltipla, cheio na marcada.
pub fn estilo_do_marcador(multipla: bool, marcada: bool) -> PanelStyle {
    match (multipla, marcada) {
        (false, false) => PanelStyle::MarcaEnquete,
        (false, true) => PanelStyle::MarcaEnqueteMarcada,
        (true, false) => PanelStyle::MarcaEnqueteMultipla,
        (true, true) => PanelStyle::MarcaEnqueteMultiplaMarcada,
    }
}

/// O resumo da votação da oculta revelada (W `EnqueteResumo.vue`), uma linha por parte: "📊
/// pergunta", "Votação encerrada" (se for), e cada opção com a contagem. Antes de a votação chegar,
/// "Carregando votação..." (ou o erro dela).
pub fn resumo_da_enquete(enquete: Option<&Enquete>, erro: Option<&str>) -> Vec<ParteDaBolha> {
    let Some(enquete) = enquete else {
        return vec![ParteDaBolha::Texto(
            erro.map_or_else(|| aylis::tr("Carregando votação..."), str::to_owned),
        )];
    };
    let mut partes = vec![ParteDaBolha::Texto(format!("📊 {}", enquete.pergunta))];
    if enquete.encerrada {
        partes.push(ParteDaBolha::Texto(aylis::tr("Votação encerrada")));
    }
    partes.extend(
        enquete
            .opcoes
            .iter()
            .map(|o| ParteDaBolha::Texto(format!("{} — {}", o.texto, o.votantes.len()))),
    );
    partes
}

/// O próximo prazo, depois de `agora`, das votações `ids` ainda abertas: quando a bolha vira
/// encerrada sozinha.
pub fn proximo_prazo<'a>(
    enquetes: impl IntoIterator<Item = &'a Enquete>,
    agora: OffsetDateTime,
) -> Option<OffsetDateTime> {
    enquetes
        .into_iter()
        .filter(|e| !e.encerrada)
        .filter_map(|e| e.encerra_em)
        .filter(|&prazo| prazo > agora)
        .min()
}

// ---------------------------------------------------------------------------------------------
// O que o chat sabe das votações (no `Ui`: um chat de cada vez)
// ---------------------------------------------------------------------------------------------

#[derive(Default)]
struct EnquetesDoChat {
    form: Option<ComponentId>,
    /// As votações da última mudança do repositório (para achar as que mudaram).
    vistas: EnquetesPorId,
    /// As que já foram pedidas ao servidor por este chat (a bolha pede uma vez).
    pedidas: HashSet<i64>,
    /// O erro de cada votação: a que não abriu, ou o voto, o encerrar e a data que falharam.
    erros: HashMap<i64, String>,
    /// As que estão votando, encerrando ou mudando a data: o clique espera.
    ocupadas: HashSet<i64>,
    /// A janela da data final aberta, se houver.
    prazo: Option<ComponentId>,
}

fn do_chat(ui: &mut Ui, form: ComponentId) -> &mut EnquetesDoChat {
    let estado = ui.extension::<EnquetesDoChat>();
    if estado.form != Some(form) {
        *estado = EnquetesDoChat {
            form: Some(form),
            ..EnquetesDoChat::default()
        };
    }
    ui.extension::<EnquetesDoChat>()
}

/// O chat `c` abriu: as bolhas acompanham as votações do repositório (a ponte é a do chat e cai
/// com ele), e o temporizador do prazo refaz a bolha na hora da data final.
pub(crate) fn acompanhar(ui: &mut Ui, ponte: &mut Ponte, nucleo: &Nucleo, c: FrmChatComponents) {
    let form = c.form.id;
    let _ = do_chat(ui, form);
    ui.on(c.tmrPrazoEnquete.id, "on_timer", move |ui, _, _| {
        if let Some((c, _)) = ligacao::aberto(ui).filter(|(c, _)| c.form.id == form) {
            refazer_as_bolhas(ui, &c, None);
        }
    });
    let Some(sync) = nucleo.sincronizacao() else {
        return;
    };
    ponte.estado(
        sync.enquetes().enquetes().assinar(),
        move |ui, enquetes: EnquetesPorId| {
            if !ui.contains(form) {
                return;
            }
            let estado = do_chat(ui, form);
            let mudaram: HashSet<i64> = enquetes
                .iter()
                .filter(|(id, e)| estado.vistas.get(id) != Some(e))
                .map(|(id, _)| *id)
                .chain(estado.vistas.keys().filter(|id| !enquetes.contains_key(id)).copied())
                .collect();
            estado.vistas = enquetes;
            if mudaram.is_empty() {
                return;
            }
            // A votação que voltou apaga o erro de antes (W `erro.value = ''` antes de cada pedido).
            for id in &mudaram {
                estado.erros.remove(id);
            }
            refazer_as_bolhas(ui, &c, Some(&mudaram));
        },
    );
}

/// As linhas das votações à mostra são preenchidas de novo (as `ids`; `None`: todas), e o
/// temporizador do prazo arma para a próxima data final.
fn refazer_as_bolhas(ui: &mut Ui, c: &FrmChatComponents, ids: Option<&HashSet<i64>>) {
    let lista = c.lstMensagens.id;
    if !ui.contains(lista) {
        return;
    }
    let ids = ids.cloned();
    let indices = ligacao::com_o_chat(ui, c.form.id, move |frm| {
        frm.data
            .mensagens
            .iter()
            .enumerate()
            .filter(|(_, m)| classificar_mensagem(m) == TipoExibicao::Enquete || m.oculta())
            .filter_map(|(i, m)| id_da_enquete(m).map(|id| (i, id)))
            .filter(|(_, id)| ids.as_ref().is_none_or(|ids| ids.contains(id)))
            .map(|(i, _)| i)
            .collect::<Vec<_>>()
    })
    .unwrap_or_default();
    if !indices.is_empty() {
        VirtualList::refresh(ui, lista);
        for i in indices {
            VirtualList::invalidate_sizes(ui, lista, i, 1);
        }
        ui.invalidate();
    }
    armar_o_prazo(ui, c);
}

/// O `tmrPrazoEnquete` espera até a próxima data final das votações lidas (o servidor não avisa
/// quando o prazo passa; W `useAgora`).
fn armar_o_prazo(ui: &mut Ui, c: &FrmChatComponents) {
    let agora = super::virada::agora(ui);
    let estado = do_chat(ui, c.form.id);
    let proximo = proximo_prazo(estado.vistas.values(), agora);
    let Some(proximo) = proximo else {
        c.tmrPrazoEnquete.set_enabled(ui, false);
        return;
    };
    let espera = ((proximo - agora).whole_milliseconds() as f64 + FOLGA_DO_PRAZO_MS).clamp(1.0, ESPERA_MAXIMA_MS);
    c.tmrPrazoEnquete.set_interval(ui, espera);
    if let Err(erro) = c.tmrPrazoEnquete.restart(ui) {
        tracing::warn!("o temporizador do prazo da votação não armou: {erro}");
    }
}

/// A votação `id` como está no repositório, ou `None` antes de ela chegar: o pedido vai uma vez
/// (a falha vira o erro da bolha).
fn a_votacao(ui: &mut Ui, form: ComponentId, id: i64) -> Option<Enquete> {
    let nucleo = telas::nucleo(ui)?;
    let sync = nucleo.sincronizacao()?;
    if let Some(enquete) = sync.enquetes().enquete(id) {
        return Some(enquete);
    }
    let estado = do_chat(ui, form);
    if estado.pedidas.insert(id) {
        let poster = ui.poster();
        let servidor = telas::login::nome_do_servidor(&nucleo);
        let leitura = nucleo.clone();
        nucleo.rt().spawn(async move {
            let Some(sync) = leitura.sincronizacao() else {
                return;
            };
            if let Err(erro) = sync.enquetes().abrir(id).await {
                let texto = crate::mensagens::erro_api(&erro, &servidor);
                poster.post_to(form, move |ui| mostrar_o_erro(ui, form, id, texto));
            }
        });
    }
    None
}

/// O erro da votação `id` na bolha (W `erro`), e as linhas dela de novo.
fn mostrar_o_erro(ui: &mut Ui, form: ComponentId, id: i64, texto: String) {
    let estado = do_chat(ui, form);
    estado.ocupadas.remove(&id);
    estado.erros.insert(id, texto);
    if let Some((c, _)) = ligacao::aberto(ui).filter(|(c, _)| c.form.id == form) {
        refazer_as_bolhas(ui, &c, Some(&HashSet::from([id])));
    }
}

// ---------------------------------------------------------------------------------------------
// A bolha
// ---------------------------------------------------------------------------------------------

/// As peças da bolha da votação de um lado, na linha de um item da `lstMensagens`.
pub(crate) struct PecasDaEnquete {
    carregando: Label,
    pergunta: Label,
    situacao: Label,
    opcoes: Layout,
    /// A linha de opção escondida do form, na linha da lista (o modelo das cópias).
    modelo: ComponentId,
    erro: Label,
    total: Label,
    acoes: Layout,
    prazo: Button,
    encerrar: Button,
    hora: Label,
}

impl PecasDaEnquete {
    pub(crate) fn da_linha(ui: &Ui, c: &FrmChatComponents, indice: usize, minha: bool) -> Option<Self> {
        let lista = c.lstMensagens.id;
        let parte = |modelo: ComponentId| VirtualList::part(ui, lista, indice, modelo);
        let modelos = if minha {
            [
                c.lblCarregandoEnquetePropria.id,
                c.lblPerguntaEnquetePropria.id,
                c.lblSituacaoEnquetePropria.id,
                c.lytOpcoesEnquetePropria.id,
                c.pnlOpcaoEnquetePropria.id,
                c.lblErroEnquetePropria.id,
                c.lblTotalEnquetePropria.id,
                c.lytAcoesEnquetePropria.id,
                c.btnPrazoEnquetePropria.id,
                c.btnEncerrarEnquetePropria.id,
                c.lblHoraEnquetePropria.id,
            ]
        } else {
            [
                c.lblCarregandoEnqueteOutro.id,
                c.lblPerguntaEnqueteOutro.id,
                c.lblSituacaoEnqueteOutro.id,
                c.lytOpcoesEnqueteOutro.id,
                c.pnlOpcaoEnqueteOutro.id,
                c.lblErroEnqueteOutro.id,
                c.lblTotalEnqueteOutro.id,
                c.lytAcoesEnqueteOutro.id,
                c.btnPrazoEnqueteOutro.id,
                c.btnEncerrarEnqueteOutro.id,
                c.lblHoraEnqueteOutro.id,
            ]
        };
        let [
            carregando,
            pergunta,
            situacao,
            opcoes,
            modelo,
            erro,
            total,
            acoes,
            prazo,
            encerrar,
            hora,
        ] = modelos.map(parte);
        Some(Self {
            carregando: Label { id: carregando? },
            pergunta: Label { id: pergunta? },
            situacao: Label { id: situacao? },
            opcoes: Layout { id: opcoes? },
            modelo: modelo?,
            erro: Label { id: erro? },
            total: Label { id: total? },
            acoes: Layout { id: acoes? },
            prazo: Button { id: prazo? },
            encerrar: Button { id: encerrar? },
            hora: Label { id: hora? },
        })
    }
}

/// As peças de uma linha de opção (uma cópia do modelo), pelo caminho no modelo do form.
struct PecasDaOpcao {
    painel: Panel,
    linha: Layout,
    marcador: Panel,
    visto: Icon,
    votos: Label,
    texto: Label,
    barra: ProgressBar,
    votantes: Label,
}

impl PecasDaOpcao {
    fn da_copia(ui: &Ui, c: &FrmChatComponents, minha: bool, copia: ComponentId) -> Option<Self> {
        let (modelo, pecas) = if minha {
            (
                c.pnlOpcaoEnquetePropria.id,
                [
                    c.lytLinhaOpcaoPropria.id,
                    c.pnlMarcaOpcaoPropria.id,
                    c.icoMarcaOpcaoPropria.id,
                    c.lblVotosOpcaoPropria.id,
                    c.lblTextoOpcaoPropria.id,
                    c.prgOpcaoPropria.id,
                    c.lblVotantesOpcaoPropria.id,
                ],
            )
        } else {
            (
                c.pnlOpcaoEnqueteOutro.id,
                [
                    c.lytLinhaOpcaoOutro.id,
                    c.pnlMarcaOpcaoOutro.id,
                    c.icoMarcaOpcaoOutro.id,
                    c.lblVotosOpcaoOutro.id,
                    c.lblTextoOpcaoOutro.id,
                    c.prgOpcaoOutro.id,
                    c.lblVotantesOpcaoOutro.id,
                ],
            )
        };
        let [linha, marcador, visto, votos, texto, barra, votantes] =
            pecas.map(|peca| peca_da_copia(ui, modelo, peca, copia));
        Some(Self {
            painel: Panel { id: copia },
            linha: Layout { id: linha? },
            marcador: Panel { id: marcador? },
            visto: Icon { id: visto? },
            votos: Label { id: votos? },
            texto: Label { id: texto? },
            barra: ProgressBar { id: barra? },
            votantes: Label { id: votantes? },
        })
    }
}

/// A bolha da votação de `mensagem` na linha `indice` (W `BolhaEnquete.vue`), com a `hora` embaixo.
/// Devolve a largura da bolha (a do web, até a `maxima` da linha).
pub(crate) fn preencher_a_bolha(
    ui: &mut Ui,
    c: &FrmChatComponents,
    indice: usize,
    mensagem: &Mensagem,
    minha: bool,
    hora: &str,
    maxima: f32,
) -> Option<f32> {
    let p = PecasDaEnquete::da_linha(ui, c, indice, minha)?;
    let largura = LARGURA_DA_BOLHA_DA_ENQUETE.min(maxima);
    p.hora.set_text(ui, hora);
    let form = c.form.id;
    let id = id_da_enquete(mensagem);
    let enquete = id.and_then(|id| a_votacao(ui, form, id));
    let erro = id.and_then(|id| do_chat(ui, form).erros.get(&id).cloned());
    let Some((id, enquete)) = id.zip(enquete) else {
        // Antes de chegar (ou sem o id): "Carregando votação...", ou o erro do servidor.
        p.carregando.set_visible(ui, true);
        p.carregando
            .set_text(ui, erro.unwrap_or_else(|| aylis::tr("Carregando votação...")));
        for peca in [p.pergunta, p.situacao, p.erro, p.total] {
            peca.set_visible(ui, false);
        }
        p.opcoes.set_visible(ui, false);
        p.acoes.set_visible(ui, false);
        return Some(largura);
    };
    p.carregando.set_visible(ui, false);
    let agora = super::virada::agora(ui);
    let bolha = bolha_da_enquete(&enquete, agora, conversa_registro::fuso_local(agora));
    for (peca, texto) in [
        (p.pergunta, &bolha.pergunta),
        (p.situacao, &bolha.situacao),
        (p.total, &bolha.total),
    ] {
        peca.set_visible(ui, true);
        peca.set_text(ui, texto.as_str());
    }
    p.erro.set_visible(ui, erro.is_some());
    p.erro.set_text(ui, erro.unwrap_or_default());
    p.opcoes.set_visible(ui, true);
    let copias = copias_das_respostas(ui, p.opcoes.id, p.modelo, bolha.opcoes.len());
    let largura_do_texto = (largura - FORA_DO_TEXTO_DA_OPCAO).max(1.0);
    for (copia, opcao) in copias.into_iter().zip(&bolha.opcoes) {
        if let Some(o) = PecasDaOpcao::da_copia(ui, c, minha, copia) {
            preencher_a_opcao(ui, form, id, &o, opcao, &bolha, largura_do_texto);
        }
    }
    // As ações de quem criou e do dono do grupo, só na aberta (W `v-else-if`).
    p.acoes.set_visible(ui, bolha.prazo.is_some() || bolha.encerrar);
    p.prazo.set_visible(ui, bolha.prazo.is_some());
    if let Some(texto) = &bolha.prazo {
        p.prazo.set_text(ui, texto.as_str());
    }
    p.encerrar.set_visible(ui, bolha.encerrar);
    ui.on(p.prazo.id, "on_click", move |ui, _, _| abrir_o_prazo(ui, form, id));
    ui.on(p.encerrar.id, "on_click", move |ui, _, _| encerrar(ui, form, id));
    Some(largura)
}

/// Uma opção na cópia `o` (W o `button` de cada opção): o marcador, o texto (o 🏆 e o negrito na
/// vencedora), a contagem, a barra, os nomes e o clique que vota (nada na encerrada).
fn preencher_a_opcao(
    ui: &mut Ui,
    form: ComponentId,
    enquete_id: i64,
    o: &PecasDaOpcao,
    opcao: &OpcaoNaBolha,
    bolha: &BolhaDaEnquete,
    largura_do_texto: f32,
) {
    o.marcador
        .set_style(ui, estilo_do_marcador(bolha.multipla, opcao.marcada));
    o.visto.set_visible(ui, opcao.marcada);
    o.texto.set_text(ui, opcao.texto.as_str());
    o.texto.set_font_weight(
        ui,
        if opcao.vencedora {
            Some(aylis::core::FontWeight::SemiBold)
        } else {
            None
        },
    );
    // O texto quebra: a primeira linha da opção cresce com ele (o marcador e a contagem ficam no
    // alto, como no web).
    let estilo = TextStyle {
        font: ui.font_of(o.texto.id),
        wrap: true,
        ..TextStyle::default()
    };
    let altura = ui
        .measure_text_wrapped(&opcao.texto, &estilo, largura_do_texto)
        .height
        .ceil()
        .max(ALTURA_DA_LINHA_DA_OPCAO);
    o.linha.set_height(ui, f64::from(altura));
    o.votos.set_text(ui, opcao.votos.to_string());
    o.barra.set_value(ui, f64::from(opcao.porcentagem));
    o.votantes.set_visible(ui, !opcao.votantes.is_empty());
    o.votantes.set_text(ui, opcao.votantes.as_str());
    o.painel.set_hint(ui, opcao.dica.as_str());
    o.painel
        .set_accessible_name(ui, format!("{} · {}", opcao.texto, opcao.votos));
    o.painel.set_style(
        ui,
        if bolha.fechada {
            PanelStyle::OpcaoEnqueteEncerrada
        } else {
            PanelStyle::OpcaoEnquete
        },
    );
    o.painel.set_cursor(
        ui,
        if bolha.fechada {
            CursorShape::Default
        } else {
            CursorShape::Pointer
        },
    );
    // A linha passa a outra mensagem: o clique e a tecla trocam a cada preenchimento.
    let opcao_id = opcao.id;
    ui.on(o.painel.id, "on_click", move |ui, _, _| {
        votar(ui, form, enquete_id, opcao_id)
    });
    ui.on(o.painel.id, "on_key_down", move |ui, _, args| {
        if let EventArgs::Key(tecla) = args
            && matches!(tecla.key, Key::Enter | Key::Space)
            && !tecla.repeat
        {
            ui.reply("handled", true);
            votar(ui, form, enquete_id, opcao_id);
        }
    });
}

/// A votação `id` mudou do lado de cá: a resposta do servidor (o repositório guarda e a ponte
/// refaz a bolha) ou o erro dela, na bolha.
fn depois_do_pedido(
    ui: &mut Ui,
    form: ComponentId,
    id: i64,
    pedido: impl FnOnce(Nucleo) -> futures_pedido::Pedido + 'static,
    erro_padrao: String,
) {
    let Some(nucleo) = telas::nucleo(ui) else {
        return;
    };
    let estado = do_chat(ui, form);
    if !estado.ocupadas.insert(id) {
        return;
    }
    let apagou = estado.erros.remove(&id).is_some();
    if apagou && let Some((c, _)) = ligacao::aberto(ui).filter(|(c, _)| c.form.id == form) {
        refazer_as_bolhas(ui, &c, Some(&HashSet::from([id])));
    }
    let poster = ui.poster();
    let servidor = telas::login::nome_do_servidor(&nucleo);
    let futuro = pedido(nucleo.clone());
    nucleo.rt().spawn(async move {
        let resultado = futuro.await;
        poster.post_to(form, move |ui| match resultado {
            Ok(()) => {
                do_chat(ui, form).ocupadas.remove(&id);
            }
            Err(Some(erro)) => mostrar_o_erro(ui, form, id, crate::mensagens::erro_api(&erro, &servidor)),
            Err(None) => mostrar_o_erro(ui, form, id, erro_padrao),
        });
    });
}

/// Os pedidos ao repositório, fora da thread da tela.
mod futures_pedido {
    use std::future::Future;
    use std::pin::Pin;

    use conversa_rede::ErroApi;

    /// O pedido: `Err(None)` sem o repositório (a sessão acabou).
    pub(super) type Pedido = Pin<Box<dyn Future<Output = Result<(), Option<ErroApi>>> + Send>>;
}

/// O clique na opção `opcao` (W `alternar`): o voto inteiro vai ao servidor; na encerrada, ou com
/// outro pedido no ar, nada.
fn votar(ui: &mut Ui, form: ComponentId, id: i64, opcao: i64) {
    let Some(enquete) = telas::nucleo(ui).and_then(|n| n.sincronizacao().and_then(|s| s.enquetes().enquete(id))) else {
        return;
    };
    if enquete.fechada(super::virada::agora(ui)) {
        return;
    }
    let votos = enquete.votos_ao_tocar(opcao);
    depois_do_pedido(
        ui,
        form,
        id,
        move |nucleo| {
            Box::pin(async move {
                let sync = nucleo.sincronizacao().ok_or(None)?;
                sync.enquetes().votar(id, &votos).await.map(|_| ()).map_err(Some)
            })
        },
        aylis::tr("Não foi possível votar"),
    );
}

/// "Encerrar votação" (W `encerrar`): a confirmação de perigo e o `POST /enquete/encerrar`.
fn encerrar(ui: &mut Ui, form: ComponentId, id: i64) {
    let confirmacao = Confirmacao::new(
        aylis::tr("Encerrar votação"),
        aylis::tr("Depois de encerrada, ninguém vota mais e o resultado fica como está."),
    )
    .confirmar_com(aylis::tr("Encerrar"))
    .perigosa();
    let aberto = dialogos::confirmar(ui, confirmacao, move |ui, sim| {
        if sim {
            depois_do_pedido(
                ui,
                form,
                id,
                move |nucleo| {
                    Box::pin(async move {
                        let sync = nucleo.sincronizacao().ok_or(None)?;
                        sync.enquetes().encerrar(id).await.map(|_| ()).map_err(Some)
                    })
                },
                aylis::tr("Não foi possível encerrar a votação"),
            );
        }
    });
    if let Err(erro) = aberto {
        tracing::warn!("a confirmação de encerrar a votação não abriu: {erro}");
    }
}

/// A data final de `id` mudou (`None`: sem data).
fn mudar_o_prazo(ui: &mut Ui, form: ComponentId, id: i64, prazo: Option<OffsetDateTime>) {
    depois_do_pedido(
        ui,
        form,
        id,
        move |nucleo| {
            Box::pin(async move {
                let sync = nucleo.sincronizacao().ok_or(None)?;
                sync.enquetes().alterar_prazo(id, prazo).await.map(|_| ()).map_err(Some)
            })
        },
        aylis::tr("Não foi possível mudar a data final"),
    );
}

// ---------------------------------------------------------------------------------------------
// A janela da data final
// ---------------------------------------------------------------------------------------------

/// A janela "Data final" aberta (para os testes e para não abrir duas).
pub fn janela_do_prazo(ui: &Ui) -> Option<FrmPrazoVotacaoComponents> {
    let form = ui.extension_ref::<EnquetesDoChat>()?.prazo?;
    FrmPrazoVotacao::components_of(ui, form)
}

/// Fecha a janela da data final sem mudar nada (o chat dela fechou).
pub fn fechar(ui: &mut Ui) {
    if let Some(p) = janela_do_prazo(ui) {
        ui.set_modal_result(p.form.id, ModalResult::Cancel);
    }
}

/// Põe `quando` (a data e a hora locais) nos campos da janela.
fn por_nos_campos(ui: &mut Ui, p: &FrmPrazoVotacaoComponents, quando: time::PrimitiveDateTime) {
    let texto = escrever_data_hora_local(quando);
    let (data, hora) = texto.split_once('T').unwrap_or((texto.as_str(), ""));
    p.dteNovoPrazo.set_date(ui, aylis::prelude::Date::parse_iso(data));
    p.tmeNovoPrazo.set_time(ui, aylis::prelude::Time::parse_iso(hora));
}

/// "Definir data final"/"Alterar data final" (W `abrirPrazo`): a janela com a data de agora ou,
/// sem ela, amanhã na próxima hora cheia; "Tirar data" só com a data.
fn abrir_o_prazo(ui: &mut Ui, chat: ComponentId, id: i64) {
    if janela_do_prazo(ui).is_some() {
        return;
    }
    let Some(enquete) = telas::nucleo(ui).and_then(|n| n.sincronizacao().and_then(|s| s.enquetes().enquete(id))) else {
        return;
    };
    let agora = super::virada::agora(ui);
    let fuso = conversa_registro::fuso_local(agora);
    let inicial = match enquete.encerra_em {
        Some(prazo) => {
            let local = prazo.to_offset(fuso);
            time::PrimitiveDateTime::new(local.date(), local.time())
        }
        None => sugestao_prazo_enquete(agora, fuso),
    };
    let form = match ui.create_form_instance("frmPrazoVotacao") {
        Ok(form) => form,
        Err(erro) => {
            tracing::warn!("a janela da data final não abriu: {erro}");
            return;
        }
    };
    let Some(p) = FrmPrazoVotacao::components_of(ui, form) else {
        ui.free(form);
        return;
    };
    por_nos_campos(ui, &p, inicial);
    p.btnTirarPrazo.set_visible(ui, enquete.encerra_em.is_some());
    conferir_o_prazo(ui, &p);
    let aberta = ui.show_modal(form, move |ui, resultado| {
        do_chat(ui, chat).prazo = None;
        let escolha = ui
            .form_instance_mut::<FrmPrazoVotacao>(form)
            .and_then(|frm| frm.data.escolha.take());
        ui.free(form);
        if let Some(prazo) = escolha.filter(|_| matches!(resultado, ModalResult::Ok)) {
            mudar_o_prazo(ui, chat, id, prazo);
        }
    });
    match aberta {
        Ok(()) => {
            do_chat(ui, chat).prazo = Some(form);
            ui.set_focus(p.btnSalvarPrazo.id);
        }
        Err(erro) => tracing::warn!("a janela da data final não abriu: {erro}"),
    }
}

/// Confere a data e a hora da janela `p` com o relógio de agora (W `erroNovoPrazo`): o erro embaixo
/// dos campos e o "Salvar" desligado enquanto não vale. Devolve o instante, quando vale.
pub(crate) fn conferir_o_prazo(ui: &mut Ui, p: &FrmPrazoVotacaoComponents) -> Option<OffsetDateTime> {
    let quando = ler_os_campos(p.dteNovoPrazo.date(ui), p.tmeNovoPrazo.time(ui));
    let agora = super::virada::agora(ui);
    let fuso = conversa_registro::fuso_local(agora);
    let erro = validar_prazo_enquete(quando, agora, fuso);
    let texto = erro.map(texto_do_erro_do_prazo).unwrap_or_default();
    p.lblErroNovoPrazo.set_visible(ui, !texto.is_empty());
    p.lblErroNovoPrazo.set_text(ui, texto);
    p.btnSalvarPrazo.set_enabled(ui, erro.is_none());
    quando
        .filter(|_| erro.is_none())
        .map(|q| q.assume_offset(fuso).to_offset(UtcOffset::UTC))
}

/// A data e a hora locais dos campos (`None` com um deles vazio).
pub fn ler_os_campos(
    data: Option<aylis::prelude::Date>,
    hora: Option<aylis::prelude::Time>,
) -> Option<time::PrimitiveDateTime> {
    let (data, hora) = (data?, hora?);
    ler_data_hora_local(&format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}",
        data.year(),
        data.month(),
        data.day(),
        hora.hour(),
        hora.minute()
    ))
}

/// Uma opção como está na tela (para os testes).
#[derive(Debug, Clone, PartialEq)]
pub struct OpcaoNaTela {
    /// A linha da opção (o clique vota).
    pub painel: ComponentId,
    pub texto: String,
    pub votos: String,
    pub barra: f64,
    pub votantes: String,
    pub dica: String,
    pub marcador: PanelStyle,
    /// O ✓ dentro do marcador.
    pub visto: bool,
}

/// As opções à mostra da bolha da votação na linha `indice` (para os testes).
pub fn opcoes_na_linha(ui: &Ui, c: &FrmChatComponents, indice: usize, minha: bool) -> Vec<OpcaoNaTela> {
    let Some(p) = PecasDaEnquete::da_linha(ui, c, indice, minha) else {
        return Vec::new();
    };
    if !p.opcoes.visible(ui) {
        return Vec::new();
    }
    ui.children(p.opcoes.id)
        .iter()
        .copied()
        .filter(|&f| f != p.modelo && ui.control(f).is_some_and(|cb| cb.visible()))
        .filter_map(|copia| PecasDaOpcao::da_copia(ui, c, minha, copia))
        .map(|o| OpcaoNaTela {
            painel: o.painel.id,
            texto: o.texto.text(ui),
            votos: o.votos.text(ui),
            barra: o.barra.value(ui),
            votantes: if o.votantes.visible(ui) {
                o.votantes.text(ui)
            } else {
                String::new()
            },
            dica: o.painel.hint(ui),
            marcador: o.marcador.style(ui),
            visto: o.visto.visible(ui),
        })
        .collect()
}

/// As partes da oculta revelada de `mensagem` quando ela é uma votação (o resumo; a votação é
/// pedida se ainda não veio). `None` nas outras.
pub(crate) fn partes_da_oculta(ui: &mut Ui, form: ComponentId, mensagem: &Mensagem) -> Option<Vec<ParteDaBolha>> {
    let id = id_da_enquete(mensagem)?;
    let enquete = a_votacao(ui, form, id);
    let erro = do_chat(ui, form).erros.get(&id).cloned();
    Some(resumo_da_enquete(enquete.as_ref(), erro.as_deref()))
}

#[cfg(test)]
mod testes {
    use conversa_modelo::enquete::{OpcaoEnquete, Votante};
    use time::macros::{date, datetime, offset};

    use super::*;

    const AGORA: OffsetDateTime = datetime!(2026-10-08 15:30 UTC);
    const SAO_PAULO: UtcOffset = offset!(-3);

    fn enquete(multipla: bool, votos: &[&[(i64, &str)]], meus: &[i64]) -> Enquete {
        let mut pessoas: Vec<i64> = votos.iter().flat_map(|v| v.iter().map(|(id, _)| *id)).collect();
        pessoas.sort_unstable();
        pessoas.dedup();
        Enquete {
            id: 5,
            conversa_id: 44,
            mensagem_id: Some(100),
            pergunta: "Onde vamos almoçar?".into(),
            multipla,
            criado_por: Some(7),
            opcoes: votos
                .iter()
                .zip(1..)
                .map(|(v, id)| OpcaoEnquete {
                    id,
                    texto: ["Centro", "Shopping", "Praia"][(id - 1) as usize].into(),
                    votantes: v
                        .iter()
                        .map(|(id, nome)| Votante {
                            id: *id,
                            nome: (*nome).into(),
                        })
                        .collect(),
                })
                .collect(),
            total_votantes: pessoas.len() as i32,
            meus_votos: meus.to_vec(),
            encerra_em: None,
            encerrada_em: None,
            encerrada: false,
            pode_encerrar: true,
            pode_alterar_prazo: true,
        }
    }

    #[test]
    fn a_aberta_pede_a_escolha_e_mostra_a_contagem_a_barra_e_os_nomes() {
        let e = enquete(false, &[&[(8, "Bruno"), (9, "Carla")], &[(7, "Ana")], &[]], &[2]);
        let b = bolha_da_enquete(&e, AGORA, SAO_PAULO);
        assert_eq!(b.pergunta, "📊 Onde vamos almoçar?");
        assert_eq!(b.situacao, "Escolha uma opção");
        assert!(!b.fechada && !b.multipla);
        assert_eq!(b.total, "3 pessoas votaram");
        let [centro, shopping, praia] = [&b.opcoes[0], &b.opcoes[1], &b.opcoes[2]];
        assert_eq!((centro.votos, centro.porcentagem), (2, 67));
        assert_eq!(centro.votantes, "Bruno, Carla");
        assert_eq!(centro.dica, "Bruno, Carla");
        assert!(!centro.marcada && shopping.marcada);
        assert_eq!((shopping.votos, shopping.porcentagem), (1, 33));
        assert_eq!((praia.votos, praia.porcentagem, praia.votantes.as_str()), (0, 0, ""));
        assert_eq!(praia.dica, "Ninguém votou ainda");
        // Aberta: ninguém ganha o 🏆.
        assert!(b.opcoes.iter().all(|o| !o.vencedora && !o.texto.starts_with('🏆')));
        assert_eq!(b.prazo.as_deref(), Some("Definir data final"));
        assert!(b.encerrar);
    }

    #[test]
    fn a_multipla_e_a_data_final_mudam_o_subtitulo() {
        let mut e = enquete(true, &[&[(7, "Ana")], &[(7, "Ana")]], &[1, 2]);
        assert_eq!(
            bolha_da_enquete(&e, AGORA, SAO_PAULO).situacao,
            "Escolha uma ou mais opções"
        );
        assert_eq!(bolha_da_enquete(&e, AGORA, SAO_PAULO).total, "1 pessoa votou");
        // Hoje às 18:00 em São Paulo.
        e.encerra_em = Some(datetime!(2026-10-08 21:00 UTC));
        let b = bolha_da_enquete(&e, AGORA, SAO_PAULO);
        assert_eq!(b.situacao, "Escolha uma ou mais opções · encerra hoje 18:00");
        assert_eq!(b.prazo.as_deref(), Some("Alterar data final"));
        e.multipla = false;
        e.encerra_em = Some(datetime!(2026-10-09 11:30 UTC));
        assert_eq!(
            bolha_da_enquete(&e, AGORA, SAO_PAULO).situacao,
            "Escolha uma opção · encerra amanhã 08:30"
        );
        e.encerra_em = Some(datetime!(2026-10-12 21:00 UTC));
        assert_eq!(
            bolha_da_enquete(&e, AGORA, SAO_PAULO).situacao,
            "Escolha uma opção · encerra 12/10 18:00"
        );
        // Sem a permissão do servidor, nada de mudar a data nem encerrar.
        e.pode_alterar_prazo = false;
        e.pode_encerrar = false;
        let b = bolha_da_enquete(&e, AGORA, SAO_PAULO);
        assert_eq!((b.prazo, b.encerrar), (None, false));
    }

    #[test]
    fn a_encerrada_tem_o_cadeado_o_momento_o_trofeu_e_nenhuma_acao() {
        let mut e = enquete(false, &[&[(8, "Bruno"), (9, "Carla")], &[(7, "Ana")], &[]], &[2]);
        e.encerrada = true;
        e.encerrada_em = Some(datetime!(2026-10-08 14:00 UTC));
        let b = bolha_da_enquete(&e, AGORA, SAO_PAULO);
        assert!(b.fechada);
        assert_eq!(b.situacao, "🔒 Votação encerrada hoje 11:00");
        assert!(b.opcoes[0].vencedora);
        assert_eq!(b.opcoes[0].texto, "🏆 Centro");
        assert!(!b.opcoes[1].vencedora && b.opcoes[1].texto == "Shopping");
        assert_eq!((b.prazo, b.encerrar), (None, false));
        // Sem o momento: só o cadeado.
        e.encerrada_em = None;
        assert_eq!(bolha_da_enquete(&e, AGORA, SAO_PAULO).situacao, "🔒 Votação encerrada");
    }

    #[test]
    fn o_prazo_vencido_com_a_bolha_aberta_encerra_e_o_empate_divide_o_trofeu() {
        let mut e = enquete(false, &[&[(8, "Bruno")], &[(9, "Carla")], &[]], &[]);
        e.encerra_em = Some(AGORA);
        let b = bolha_da_enquete(&e, AGORA, SAO_PAULO);
        assert!(b.fechada);
        assert_eq!(b.situacao, "🔒 Votação encerrada hoje 12:30");
        assert!(b.opcoes[0].vencedora && b.opcoes[1].vencedora && !b.opcoes[2].vencedora);
        // O servidor ainda diz que pode encerrar e mudar a data (ele não sabe que o prazo passou):
        // a bolha não mostra os botões.
        assert!(e.pode_encerrar && e.pode_alterar_prazo);
        assert_eq!((b.prazo, b.encerrar), (None, false));
        // Um segundo antes, ainda aberta.
        let antes = bolha_da_enquete(&e, AGORA - time::Duration::seconds(1), SAO_PAULO);
        assert!(!antes.fechada);
        assert!(antes.opcoes.iter().all(|o| !o.vencedora));
    }

    #[test]
    fn o_marcador_e_redondo_na_unica_e_quadrado_na_multipla() {
        assert_eq!(estilo_do_marcador(false, false), PanelStyle::MarcaEnquete);
        assert_eq!(estilo_do_marcador(false, true), PanelStyle::MarcaEnqueteMarcada);
        assert_eq!(estilo_do_marcador(true, false), PanelStyle::MarcaEnqueteMultipla);
        assert_eq!(estilo_do_marcador(true, true), PanelStyle::MarcaEnqueteMultiplaMarcada);
    }

    #[test]
    fn o_resumo_da_oculta_tem_a_pergunta_e_as_contagens() {
        let texto = |partes: Vec<ParteDaBolha>| {
            partes
                .into_iter()
                .map(|p| match p {
                    ParteDaBolha::Texto(t) => t,
                    ParteDaBolha::Marcador(_) => "?".into(),
                })
                .collect::<Vec<_>>()
        };
        let mut e = enquete(false, &[&[(8, "Bruno")], &[]], &[]);
        assert_eq!(
            texto(resumo_da_enquete(Some(&e), None)),
            ["📊 Onde vamos almoçar?", "Centro — 1", "Shopping — 0"]
        );
        e.encerrada = true;
        assert_eq!(
            texto(resumo_da_enquete(Some(&e), None)),
            [
                "📊 Onde vamos almoçar?",
                "Votação encerrada",
                "Centro — 1",
                "Shopping — 0"
            ]
        );
        assert_eq!(texto(resumo_da_enquete(None, None)), ["Carregando votação..."]);
        assert_eq!(
            texto(resumo_da_enquete(None, Some("Votação não encontrada!"))),
            ["Votação não encontrada!"]
        );
    }

    #[test]
    fn o_proximo_prazo_e_o_mais_cedo_das_abertas_no_futuro() {
        let mut a = enquete(false, &[&[]], &[]);
        let mut b = a.clone();
        let mut c = a.clone();
        a.encerra_em = Some(AGORA + time::Duration::hours(2));
        b.encerra_em = Some(AGORA + time::Duration::hours(1));
        c.encerra_em = Some(AGORA + time::Duration::minutes(5));
        c.encerrada = true;
        assert_eq!(proximo_prazo([&a, &b, &c], AGORA), b.encerra_em);
        // O que já passou não arma.
        b.encerra_em = Some(AGORA - time::Duration::minutes(1));
        assert_eq!(proximo_prazo([&a, &b], AGORA), a.encerra_em);
        assert_eq!(proximo_prazo([&b], AGORA), None);
    }

    #[test]
    fn os_textos_do_prazo_e_do_erro_sao_os_do_web() {
        let hoje = date!(2026 - 10 - 08);
        assert_eq!(
            texto_do_prazo(datetime!(2027-01-12 21:00 UTC), SAO_PAULO, hoje),
            "12/01/2027 18:00"
        );
        assert_eq!(texto_do_erro_do_prazo(ErroPrazo::SemData), "Informe a data e a hora");
        assert_eq!(
            texto_do_erro_do_prazo(ErroPrazo::NoPassado),
            "A data final precisa estar no futuro"
        );
        assert_eq!(
            texto_do_erro_do_prazo(ErroPrazo::MuitoLonge),
            "A data final não pode passar de 1 ano"
        );
        assert_eq!(texto_do_total(0), "0 pessoas votaram");
    }
}
