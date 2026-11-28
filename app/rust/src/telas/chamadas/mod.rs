//! O histórico de chamadas na seção Chamadas da barra (TODO 6.16, FC-715, CHA-22; W
//! `components/ChamadaHistorico.vue`; K `feature/chamada` `HistoricoChamadas.kt`): "Todas" e
//! "Perdidas", a busca por contato, o período ("De" e "Até"), os grupos "Hoje", "Ontem" e a data, e
//! em cada linha o avatar, a seta, o nome, a hora, o tipo com a duração ou a situação e o "Ligar
//! novamente". Quem embute e mostra é o [`ligacao`]; as regras puras ficam no
//! `conversa_modelo::historico_chamadas`.
//!
//! A lista vem do `GET /chamadas` (o `HistoricoChamadasRepositorio`) a cada vez que a seção
//! aparece (o web monta o histórico de novo a cada abertura), a cada troca do período e, como no
//! Kotlin, 1,5 s depois de cada chamada que acaba ([`HistoricoViewModel::seguir_as_chamadas`]).
//! "Perdidas" e a busca filtram na tela o que veio, como o web e o Kotlin.
//!
//! O "Ligar novamente" fica à mostra para quem pode ligar daquele tipo (o `auth.pode` do web) e
//! **desligado** até a 6.6, que faz a chamada. O "Ver chat da chamada" é da 6.29: expande o chat
//! da ligação dentro da linha, que cresce a altura dele (`tamanhos_com_os_chats`).

pub mod ligacao;

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use conversa_chamada::{EstadoChamada, FaseChamada};
use conversa_dados::{Estado, HistoricoChamadasRepositorio, Nucleo};
use conversa_modelo::chamada::{ChamadaHistorico, TipoChamada};
use conversa_modelo::chat::{RotuloDia, formatar_duracao, hora_no_fuso};
use conversa_modelo::historico_chamadas::{
    ChamadaNaLinha, CorDaSeta, DetalheDoHistorico, NomeNoHistorico, PeriodoDoHistorico, SetaDaChamada,
    agrupar_historico, filtrar_historico, linha_do_historico,
};
use conversa_modelo::permissoes::{PermissoesDeUso, codigo};
use time::{Date, Month, OffsetDateTime, UtcOffset};
use tokio::sync::watch;

use crate::mensagens;
use crate::telas::login::nome_do_servidor;

/// A altura da linha do dia ("Hoje", "Ontem", a data).
pub const ALTURA_DO_DIA: f32 = 28.0;
/// A altura da linha de uma chamada.
pub const ALTURA_DA_CHAMADA: f32 = 64.0;

/// A leitura do histórico.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum CargaDoHistorico {
    /// A primeira leitura, ou a de um período novo: a lista de antes não vale.
    #[default]
    Carregando,
    /// O texto para a pessoa e o "Tentar de novo".
    Erro(String),
    Pronta,
}

/// O que a tela mostra.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EstadoDoHistorico {
    pub carga: CargaDoHistorico,
    /// Como o servidor mandou (a mais recente primeiro), já sem o que passa do período.
    pub chamadas: Vec<ChamadaHistorico>,
    pub so_perdidas: bool,
    pub busca: String,
    pub periodo: PeriodoDoHistorico,
}

/// Uma linha da lista: o rótulo do dia ou uma chamada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinhaDoHistorico {
    Dia(RotuloDia),
    Chamada(ChamadaNaLinha),
}

/// A espera entre o fim de uma chamada e a nova leitura do histórico (K `HistoricoChamadas.kt`, o
/// `delay(1500)`): o servidor grava a duração e a situação da que acabou logo depois do fim.
pub const ESPERA_DEPOIS_DA_CHAMADA: Duration = Duration::from_millis(1_500);

/// O seguimento das chamadas do [`HistoricoViewModel::seguir_as_chamadas`]: para quando cai.
pub struct Seguindo(tokio::task::AbortHandle);

impl Drop for Seguindo {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// O ViewModel do histórico: um por seção aberta (cai com o form, no fim da sessão).
#[derive(Clone)]
pub struct HistoricoViewModel {
    nucleo: Nucleo,
    repositorio: HistoricoChamadasRepositorio,
    estado: Arc<Estado<EstadoDoHistorico>>,
    /// A leitura mais nova: a resposta de uma mais velha (o período de antes) não entra.
    geracao: Arc<AtomicU64>,
}

impl HistoricoViewModel {
    pub fn new(nucleo: Nucleo) -> Self {
        let repositorio = HistoricoChamadasRepositorio::new(nucleo.api().clone());
        Self {
            nucleo,
            repositorio,
            estado: Arc::new(Estado::new(EstadoDoHistorico::default())),
            geracao: Arc::new(AtomicU64::new(0)),
        }
    }

    pub fn estado(&self) -> watch::Receiver<EstadoDoHistorico> {
        self.estado.assinar()
    }

    /// Lê de novo (a seção apareceu, o "Tentar de novo"). A lista pronta fica até a nova chegar.
    pub fn carregar(&self) {
        self.estado.alterar(|e| {
            if matches!(e.carga, CargaDoHistorico::Erro(_)) {
                e.carga = CargaDoHistorico::Carregando;
            }
        });
        self.ler();
    }

    /// "Todas" (`false`) ou "Perdidas" (`true`).
    pub fn so_perdidas(&self, sim: bool) {
        self.estado.alterar(|e| e.so_perdidas = sim);
    }

    /// O texto do "Buscar contato".
    pub fn buscar(&self, texto: &str) {
        let texto = texto.to_owned();
        self.estado.alterar(move |e| e.busca = texto);
    }

    /// O período mudou: a lista de antes sai, e o servidor manda a do novo.
    pub fn definir_periodo(&self, periodo: PeriodoDoHistorico) {
        if self.estado.atual().periodo == periodo {
            return;
        }
        self.estado.alterar(|e| {
            e.periodo = periodo;
            e.carga = CargaDoHistorico::Carregando;
            e.chamadas.clear();
        });
        self.ler();
    }

    /// Lê de novo cada vez que uma chamada acaba (a fase de `chamada` volta ao `Inativo`), depois
    /// da [`ESPERA_DEPOIS_DA_CHAMADA`], como o Kotlin (`HistoricoChamadas.kt`: o `distinctUntilChanged`
    /// do `INATIVO`, sem o primeiro valor): a que acabou, a recusada e a que ninguém atendeu entram
    /// na lista sem a pessoa sair da seção. A chamada que acaba com a sessão (o "Sair da conta")
    /// não lê nada. Segue até o [`Seguindo`] cair (com a seção, no fim da sessão).
    pub fn seguir_as_chamadas(&self, mut chamada: watch::Receiver<EstadoChamada>) -> Seguindo {
        let vm = self.clone();
        let tarefa = self.nucleo.rt().spawn(async move {
            let mut inativa = chamada.borrow_and_update().fase == FaseChamada::Inativo;
            while chamada.changed().await.is_ok() {
                let agora = chamada.borrow_and_update().fase == FaseChamada::Inativo;
                let acabou = agora && !inativa;
                inativa = agora;
                if acabou {
                    tokio::time::sleep(ESPERA_DEPOIS_DA_CHAMADA).await;
                    if vm.nucleo.sessao().atual().is_some() {
                        tracing::debug!("uma chamada acabou: o histórico lê de novo");
                        vm.carregar();
                    }
                }
            }
        });
        Seguindo(tarefa.abort_handle())
    }

    fn ler(&self) {
        let geracao = self.geracao.fetch_add(1, Ordering::AcqRel) + 1;
        let (repositorio, estado, mais_nova) = (
            self.repositorio.clone(),
            Arc::clone(&self.estado),
            Arc::clone(&self.geracao),
        );
        let periodo = self.estado.atual().periodo;
        let servidor = nome_do_servidor(&self.nucleo);
        self.nucleo.rt().spawn(async move {
            let resposta = repositorio.ler(periodo, conversa_registro::fuso_local).await;
            if mais_nova.load(Ordering::Acquire) != geracao {
                return;
            }
            match resposta {
                Ok(chamadas) => {
                    tracing::info!(quantas = chamadas.len(), "o histórico de chamadas chegou");
                    estado.alterar(move |e| {
                        e.chamadas = chamadas;
                        e.carga = CargaDoHistorico::Pronta;
                    });
                }
                Err(erro) => {
                    tracing::warn!(%erro, "o histórico de chamadas não veio");
                    let texto = mensagens::erro_api(&erro, &servidor);
                    estado.alterar(move |e| e.carga = CargaDoHistorico::Erro(texto));
                }
            }
        });
    }
}

/// As linhas da lista, vistas por `eu`: o filtro e a busca sobre o que veio, e o rótulo do dia
/// antes da primeira chamada de cada dia (no `fuso`, com `hoje` local).
pub fn linhas_do_historico(
    estado: &EstadoDoHistorico,
    eu: i64,
    hoje: Date,
    fuso: impl Fn(OffsetDateTime) -> UtcOffset,
) -> Vec<LinhaDoHistorico> {
    let filtradas = filtrar_historico(&estado.chamadas, eu, estado.so_perdidas, &estado.busca);
    agrupar_historico(&filtradas, hoje, fuso)
        .into_iter()
        .flat_map(|grupo| {
            std::iter::once(LinhaDoHistorico::Dia(grupo.dia)).chain(
                grupo
                    .chamadas
                    .into_iter()
                    .map(move |chamada| LinhaDoHistorico::Chamada(linha_do_historico(&chamada, eu))),
            )
        })
        .collect()
}

/// O `sizes` da lista: a altura de cada linha, na ordem (`[28, 64, 64]`).
pub fn tamanhos_das_linhas(linhas: &[LinhaDoHistorico]) -> Vec<f64> {
    tamanhos_com_os_chats(linhas, &HashMap::new())
}

/// O `sizes` com o chat da ligação expandido (6.29, CHA-26): a chamada com o chat aberto cresce a
/// altura medida dele (`extras`, pelo id da chamada).
pub fn tamanhos_com_os_chats(linhas: &[LinhaDoHistorico], extras: &HashMap<i64, f32>) -> Vec<f64> {
    linhas
        .iter()
        .map(|linha| match linha {
            LinhaDoHistorico::Dia(_) => f64::from(ALTURA_DO_DIA),
            LinhaDoHistorico::Chamada(c) => f64::from(ALTURA_DA_CHAMADA + extras.get(&c.id).copied().unwrap_or(0.0)),
        })
        .collect()
}

/// "Hoje", "Ontem" ou a data `dd/mm/aaaa` (o `toLocaleDateString` do web, com o dia, o mês e o
/// ano em dois e quatro dígitos).
pub fn texto_do_dia(dia: RotuloDia) -> String {
    match dia {
        RotuloDia::Hoje => aylis::tr("Hoje"),
        RotuloDia::Ontem => aylis::tr("Ontem"),
        RotuloDia::Data(data) => format!("{:02}/{:02}/{:04}", data.day(), u8::from(data.month()), data.year()),
    }
}

/// O nome da linha: "Grupo (N)", o da outra pessoa ou "Desconhecido".
pub fn texto_do_nome(nome: &NomeNoHistorico) -> String {
    match nome {
        NomeNoHistorico::Grupo(quantos) => aylis::tr_with("Grupo ({0})", &[quantos]),
        NomeNoHistorico::Pessoa(nome) => nome.clone(),
        NomeNoHistorico::Desconhecido => aylis::tr("Desconhecido"),
    }
}

/// A segunda linha: o tipo e, depois do "·", a duração ou a situação (sem nada, só o tipo).
pub fn texto_do_detalhe(tipo: TipoChamada, detalhe: DetalheDoHistorico) -> String {
    let tipo = match tipo {
        TipoChamada::Video => aylis::tr("Vídeo"),
        TipoChamada::Audio => aylis::tr("Áudio"),
    };
    let depois = match detalhe {
        DetalheDoHistorico::Duracao(segundos) => formatar_duracao(Some(segundos)),
        DetalheDoHistorico::Perdida => aylis::tr("Perdida"),
        DetalheDoHistorico::Recusada => aylis::tr("Recusada"),
        DetalheDoHistorico::Cancelada => aylis::tr("Cancelada"),
        DetalheDoHistorico::Nenhum => return tipo,
    };
    format!("{tipo} · {depois}")
}

/// A hora `HH:mm` da chamada, no fuso local (vazia sem a data).
pub fn texto_da_hora(criado_em: Option<OffsetDateTime>, fuso: impl Fn(OffsetDateTime) -> UtcOffset) -> String {
    criado_em.map_or_else(String::new, |momento| hora_no_fuso(momento, fuso(momento)))
}

/// O ícone da seta, o do web (`ChamadaHistorico.vue`): para fora na efetuada, para dentro
/// na recebida e na perdida (a perdida se distingue pela cor).
pub fn icone_da_seta(seta: SetaDaChamada) -> &'static str {
    match seta {
        SetaDaChamada::Efetuada => "heroicons-mini:seta-efetuada",
        SetaDaChamada::Perdida | SetaDaChamada::Recebida => "heroicons-mini:seta-recebida",
    }
}

/// A cor da seta, da paleta (`docs/design/cores.md`).
pub fn cor_da_seta(cor: CorDaSeta) -> &'static str {
    match cor {
        CorDaSeta::Perdida => "chamada_perdida",
        CorDaSeta::Cancelada => "texto_terciario",
        CorDaSeta::Efetuada => "chamada_realizada",
        CorDaSeta::Recebida => "chamada_recebida",
    }
}

/// O texto da lista vazia (o do web).
pub fn texto_do_vazio(so_perdidas: bool) -> String {
    if so_perdidas {
        aylis::tr("Nenhuma chamada perdida")
    } else {
        aylis::tr("Nenhuma chamada")
    }
}

/// O "Ligar novamente" aparece para quem pode ligar daquele tipo (o `auth.pode` do web: tudo pode
/// antes de as permissões chegarem).
pub fn pode_ligar(permissoes: &PermissoesDeUso, tipo: TipoChamada) -> bool {
    permissoes.pode(match tipo {
        TipoChamada::Video => codigo::CHAMADA_VIDEO,
        TipoChamada::Audio => codigo::CHAMADA_AUDIO,
    })
}

/// O dia do `date` do `DateEdit` (a data do Aylis); sem data, nenhum.
pub fn dia_do_date_edit(data: Option<aylis::prelude::Date>) -> Option<Date> {
    let data = data?;
    Date::from_calendar_date(data.year(), Month::try_from(data.month()).ok()?, data.day()).ok()
}

#[cfg(test)]
mod testes {
    use conversa_modelo::chamada::{ParticipanteHistorico, StatusChamada, StatusParticipante};
    use time::macros::{date, datetime, offset};

    use super::*;

    fn sao_paulo(_: OffsetDateTime) -> UtcOffset {
        offset!(-3)
    }

    fn chamada(id: i64, criado_em: OffsetDateTime, outro: &str, meu: StatusParticipante) -> ChamadaHistorico {
        ChamadaHistorico {
            id,
            tipo: TipoChamada::Audio,
            status: StatusChamada::Encerrada,
            criado_em: Some(criado_em),
            criado_por: Some(8),
            conversa_id: Some(42),
            duracao: None,
            participantes: vec![
                ParticipanteHistorico {
                    usuario_id: 8,
                    nome: outro.to_owned(),
                    status: StatusParticipante::Entrou,
                    avatar_url: None,
                },
                ParticipanteHistorico {
                    usuario_id: 7,
                    nome: "Ana".to_owned(),
                    status: meu,
                    avatar_url: None,
                },
            ],
            conversa_chat_id: None,
        }
    }

    #[test]
    fn as_linhas_poem_o_dia_antes_de_cada_grupo_e_seguem_o_filtro() {
        let estado = EstadoDoHistorico {
            carga: CargaDoHistorico::Pronta,
            chamadas: vec![
                chamada(
                    1,
                    datetime!(2026-10-08 20:00 UTC),
                    "Bruno",
                    StatusParticipante::Pendente,
                ),
                chamada(2, datetime!(2026-10-08 13:00 UTC), "Carla", StatusParticipante::Saiu),
                chamada(3, datetime!(2026-10-01 12:00 UTC), "Bruno", StatusParticipante::Saiu),
            ],
            ..EstadoDoHistorico::default()
        };
        let hoje = date!(2026 - 10 - 08);
        let ids = |linhas: &[LinhaDoHistorico]| {
            linhas
                .iter()
                .map(|l| match l {
                    LinhaDoHistorico::Dia(RotuloDia::Hoje) => "Hoje".to_owned(),
                    LinhaDoHistorico::Dia(RotuloDia::Ontem) => "Ontem".to_owned(),
                    LinhaDoHistorico::Dia(RotuloDia::Data(d)) => d.to_string(),
                    LinhaDoHistorico::Chamada(c) => c.id.to_string(),
                })
                .collect::<Vec<_>>()
        };
        let linhas = linhas_do_historico(&estado, 7, hoje, sao_paulo);
        assert_eq!(ids(&linhas), ["Hoje", "1", "2", "2026-10-01", "3"]);
        assert_eq!(tamanhos_das_linhas(&linhas), [28.0, 64.0, 64.0, 28.0, 64.0]);

        let perdidas = EstadoDoHistorico {
            so_perdidas: true,
            ..estado.clone()
        };
        assert_eq!(ids(&linhas_do_historico(&perdidas, 7, hoje, sao_paulo)), ["Hoje", "1"]);
        let busca = EstadoDoHistorico {
            busca: "bru".into(),
            ..estado
        };
        assert_eq!(
            ids(&linhas_do_historico(&busca, 7, hoje, sao_paulo)),
            ["Hoje", "1", "2026-10-01", "3"]
        );
        assert!(tamanhos_das_linhas(&[]).is_empty());
        // O chat expandido da chamada 2 soma a altura dele só à linha dela.
        let extras = HashMap::from([(2, 90.0)]);
        assert_eq!(tamanhos_com_os_chats(&linhas, &extras), [28.0, 64.0, 154.0, 28.0, 64.0]);
    }

    #[test]
    fn os_textos_da_linha() {
        assert_eq!(texto_do_dia(RotuloDia::Data(date!(2026 - 03 - 05))), "05/03/2026");
        assert_eq!(texto_do_dia(RotuloDia::Hoje), "Hoje");
        assert_eq!(texto_do_nome(&NomeNoHistorico::Grupo(4)), "Grupo (4)");
        assert_eq!(texto_do_nome(&NomeNoHistorico::Desconhecido), "Desconhecido");
        assert_eq!(
            texto_do_detalhe(TipoChamada::Video, DetalheDoHistorico::Duracao(125)),
            "Vídeo · 02:05"
        );
        assert_eq!(
            texto_do_detalhe(TipoChamada::Audio, DetalheDoHistorico::Cancelada),
            "Áudio · Cancelada"
        );
        assert_eq!(
            texto_do_detalhe(TipoChamada::Audio, DetalheDoHistorico::Nenhum),
            "Áudio"
        );
        assert_eq!(texto_da_hora(Some(datetime!(2026-10-08 02:05 UTC)), sao_paulo), "23:05");
        assert_eq!(texto_da_hora(None, sao_paulo), "");
        assert_eq!(texto_do_vazio(true), "Nenhuma chamada perdida");
        assert_eq!(texto_do_vazio(false), "Nenhuma chamada");
        assert_eq!(icone_da_seta(SetaDaChamada::Recebida), "heroicons-mini:seta-recebida");
        assert_eq!(cor_da_seta(CorDaSeta::Cancelada), "texto_terciario");
    }

    #[test]
    fn o_dia_do_date_edit_e_quem_pode_ligar() {
        assert_eq!(
            dia_do_date_edit(aylis::prelude::Date::new(2026, 10, 24)),
            Some(date!(2026 - 10 - 24))
        );
        assert_eq!(dia_do_date_edit(None), None);
        let tudo = PermissoesDeUso::default();
        assert!(pode_ligar(&tudo, TipoChamada::Video), "antes de chegarem, tudo pode");
        let so_audio = PermissoesDeUso::carregadas(vec![codigo::CHAMADA_AUDIO.to_owned()]);
        assert!(pode_ligar(&so_audio, TipoChamada::Audio));
        assert!(!pode_ligar(&so_audio, TipoChamada::Video));
    }
}
