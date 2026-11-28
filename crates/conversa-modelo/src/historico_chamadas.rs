//! O histórico de chamadas (TODO 6.16, FC-715, CHA-22; ≈ K `core/model` `HistoricoChamadas.kt`;
//! W `components/ChamadaHistorico.vue`; doc 01 §9.7): o filtro "Todas"/"Perdidas" com a busca por
//! contato, o período pedido ao servidor e os grupos "Hoje"/"Ontem"/data, e o que cada linha
//! mostra.
//!
//! A chamada perdida é a do [`ChamadaHistorico::perdida`]: recebida, e eu não entrei. O web
//! filtra pelo status 5, que o servidor nunca grava (doc 01 §9.1), e a aba "Perdidas" dele fica
//! sempre vazia; aqui vale o que aconteceu comigo, como no Kotlin.
//!
//! As datas chegam em UTC; o fuso é de quem chama (`fuso`, o `conversa_registro::fuso_local` na
//! tela, um fixo nos testes), como no [`crate::chat`].

use time::{Date, Duration, OffsetDateTime, PrimitiveDateTime, Time, UtcOffset};

use crate::chamada::{ChamadaHistorico, StatusChamada, TipoChamada};
use crate::chat::{RotuloDia, rotulo_dia};
use crate::lista::normalizar_busca;

/// As chamadas de um dia, na ordem que vieram (a mais recente primeiro).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrupoHistorico {
    /// "Hoje", "Ontem" ou a data (a tela traduz os dois).
    pub dia: RotuloDia,
    pub chamadas: Vec<ChamadaHistorico>,
}

/// "Perdidas" e "Buscar contato" (K `filtrarHistorico`): com `so_perdidas`, só as perdidas; com a
/// busca, só as que têm outro participante (eu não conto) com o texto no nome, sem diferenciar
/// maiúsculas nem acentos (como as outras buscas do app). A ordem não muda.
pub fn filtrar_historico(lista: &[ChamadaHistorico], eu: i64, so_perdidas: bool, busca: &str) -> Vec<ChamadaHistorico> {
    let termo = normalizar_busca(busca);
    lista
        .iter()
        .filter(|chamada| {
            (!so_perdidas || chamada.perdida(eu))
                && (termo.is_empty()
                    || chamada
                        .participantes
                        .iter()
                        .any(|p| p.usuario_id != eu && normalizar_busca(&p.nome).contains(&termo)))
        })
        .cloned()
        .collect()
}

/// Agrupa na ordem que veio por dia local (K `agruparHistorico`, como o web): a chamada de um dia
/// igual ao da anterior entra no grupo dela. Sem a data, vale hoje.
pub fn agrupar_historico(
    lista: &[ChamadaHistorico],
    hoje: Date,
    fuso: impl Fn(OffsetDateTime) -> UtcOffset,
) -> Vec<GrupoHistorico> {
    let mut grupos: Vec<GrupoHistorico> = Vec::new();
    for chamada in lista {
        let dia = chamada
            .criado_em
            .map_or(hoje, |momento| momento.to_offset(fuso(momento)).date());
        let rotulo = rotulo_dia(dia, hoje);
        match grupos.last_mut() {
            Some(ultimo) if ultimo.dia == rotulo => ultimo.chamadas.push(chamada.clone()),
            _ => grupos.push(GrupoHistorico {
                dia: rotulo,
                chamadas: vec![chamada.clone()],
            }),
        }
    }
    grupos
}

/// O período escolhido ("De" e "Até", dias locais, cada um opcional).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PeriodoDoHistorico {
    pub de: Option<Date>,
    pub ate: Option<Date>,
}

impl PeriodoDoHistorico {
    /// Sem "De" nem "Até": as 25 mais recentes do servidor (com o período, até 250).
    pub fn vazio(&self) -> bool {
        self.de.is_none() && self.ate.is_none()
    }

    /// O `de` e o `ate` do `GET /chamadas` (doc 01 §9.7), vazios sem o dia. O servidor compara o
    /// `de` com o `criado_em` em UTC (ele aceita data e hora) e o `ate` como dia em UTC, inteiro
    /// (`< ate + 1`). O web e o Kotlin mandam os dias como a pessoa escolheu, e o fim do período
    /// local escapa (S65). Aqui o `de` vai como o começo do dia local, em UTC, e o `ate` como o dia
    /// UTC em que o dia local acaba; o que passar do fim local sai na tela ([`Self::contem`]).
    pub fn consulta(&self, fuso: impl Fn(OffsetDateTime) -> UtcOffset) -> (String, String) {
        let de = self.de.map_or_else(String::new, |dia| {
            let comeco = comeco_do_dia(dia, &fuso).to_offset(UtcOffset::UTC);
            format!(
                "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
                comeco.year(),
                u8::from(comeco.month()),
                comeco.day(),
                comeco.hour(),
                comeco.minute(),
                comeco.second()
            )
        });
        let ate = self.ate.map_or_else(String::new, |dia| {
            let fim = dia
                .next_day()
                .map_or(comeco_do_dia(dia, &fuso), |seguinte| comeco_do_dia(seguinte, &fuso))
                - Duration::SECOND;
            let fim = fim.to_offset(UtcOffset::UTC).date();
            format!("{:04}-{:02}-{:02}", fim.year(), u8::from(fim.month()), fim.day())
        });
        (de, ate)
    }

    /// A chamada criada em `momento` está no período (pelos dias locais). Sem a data, está.
    pub fn contem(&self, momento: Option<OffsetDateTime>, fuso: impl Fn(OffsetDateTime) -> UtcOffset) -> bool {
        let Some(momento) = momento else {
            return true;
        };
        let dia = momento.to_offset(fuso(momento)).date();
        self.de.is_none_or(|de| dia >= de) && self.ate.is_none_or(|ate| dia <= ate)
    }
}

/// A meia-noite local de `dia` (o fuso de perto dela: a troca de horário de verão é de madrugada).
fn comeco_do_dia(dia: Date, fuso: &impl Fn(OffsetDateTime) -> UtcOffset) -> OffsetDateTime {
    let meia_noite = PrimitiveDateTime::new(dia, Time::MIDNIGHT);
    let offset = fuso(meia_noite.assume_utc());
    meia_noite.assume_offset(offset)
}

/// O nome da linha (W `nomeOutro`): "Grupo (N)" com mais de duas pessoas, senão o da outra pessoa,
/// e "Desconhecido" sem nome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NomeNoHistorico {
    Grupo(usize),
    Pessoa(String),
    Desconhecido,
}

/// A seta antes do nome (K `LinhaChamada`): a perdida, a que eu fiz e a que recebi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetaDaChamada {
    Perdida,
    Efetuada,
    Recebida,
}

/// A cor da seta (K `corSeta`; W `corStatus`): a da perdida também na recusada, a apagada na
/// cancelada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CorDaSeta {
    Perdida,
    Cancelada,
    Efetuada,
    Recebida,
}

/// O que vem depois do tipo na segunda linha: a duração ou a situação (K `detalhe`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetalheDoHistorico {
    /// Segundos.
    Duracao(i64),
    Perdida,
    Recusada,
    Cancelada,
    Nenhum,
}

/// O que a linha de uma chamada mostra (W `ChamadaHistorico.vue`, K `LinhaChamada`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChamadaNaLinha {
    pub id: i64,
    pub nome: NomeNoHistorico,
    pub seta: SetaDaChamada,
    pub cor_da_seta: CorDaSeta,
    /// O nome em vermelho.
    pub perdida: bool,
    pub tipo: TipoChamada,
    pub detalhe: DetalheDoHistorico,
    pub criado_em: Option<OffsetDateTime>,
    /// O clique na linha abre a conversa de origem (W `abrirConversa`).
    pub conversa_id: Option<i64>,
    /// Quem entra no "Ligar novamente" (todos, eu também, como o web).
    pub participantes: Vec<i64>,
    /// O chat da ligação (6.29, CHA-26): o "Ver chat da chamada", só para quem é membro dele.
    pub conversa_chat_id: Option<i64>,
}

/// A linha da `chamada`, vista por `eu`.
pub fn linha_do_historico(chamada: &ChamadaHistorico, eu: i64) -> ChamadaNaLinha {
    let perdida = chamada.perdida(eu);
    let outro = chamada.outro(eu);
    let nome = if chamada.grupo() {
        NomeNoHistorico::Grupo(chamada.participantes.len())
    } else {
        match outro.map(|p| p.nome.trim()).filter(|nome| !nome.is_empty()) {
            Some(nome) => NomeNoHistorico::Pessoa(nome.to_owned()),
            None => NomeNoHistorico::Desconhecido,
        }
    };
    let seta = if perdida {
        SetaDaChamada::Perdida
    } else if chamada.efetuada(eu) {
        SetaDaChamada::Efetuada
    } else {
        SetaDaChamada::Recebida
    };
    let cor_da_seta = if perdida || chamada.status == StatusChamada::Recusada {
        CorDaSeta::Perdida
    } else if chamada.status == StatusChamada::Cancelada {
        CorDaSeta::Cancelada
    } else if chamada.efetuada(eu) {
        CorDaSeta::Efetuada
    } else {
        CorDaSeta::Recebida
    };
    let detalhe = match chamada.duracao {
        Some(segundos) => DetalheDoHistorico::Duracao(segundos),
        None if perdida => DetalheDoHistorico::Perdida,
        None if chamada.status == StatusChamada::Recusada => DetalheDoHistorico::Recusada,
        None if chamada.status == StatusChamada::Cancelada => DetalheDoHistorico::Cancelada,
        None => DetalheDoHistorico::Nenhum,
    };
    ChamadaNaLinha {
        id: chamada.id,
        nome,
        seta,
        cor_da_seta,
        perdida,
        tipo: chamada.tipo,
        detalhe,
        criado_em: chamada.criado_em,
        conversa_id: chamada.conversa_id,
        participantes: chamada.participantes.iter().map(|p| p.usuario_id).collect(),
        conversa_chat_id: chamada.conversa_chat_id.filter(|id| *id > 0),
    }
}

#[cfg(test)]
mod testes {
    use time::macros::{date, datetime, offset};

    use super::*;
    use crate::chamada::{ParticipanteHistorico, StatusParticipante};

    const EU: i64 = 7;

    /// São Paulo sem horário de verão (desde 2019), como o `ZoneId` do teste do Kotlin.
    fn sao_paulo(_: OffsetDateTime) -> UtcOffset {
        offset!(-3)
    }

    fn p(id: i64, nome: &str, status: StatusParticipante) -> ParticipanteHistorico {
        ParticipanteHistorico {
            usuario_id: id,
            nome: nome.to_owned(),
            status,
            avatar_url: None,
        }
    }

    fn chamada(id: i64, criado_por: i64, participantes: Vec<ParticipanteHistorico>) -> ChamadaHistorico {
        ChamadaHistorico {
            id,
            tipo: TipoChamada::Audio,
            status: StatusChamada::Encerrada,
            criado_em: Some(datetime!(2026-10-08 15:00 UTC)),
            criado_por: Some(criado_por),
            conversa_id: Some(42),
            duracao: None,
            participantes,
            conversa_chat_id: None,
        }
    }

    #[test]
    fn a_linha_leva_o_chat_da_ligacao_so_com_o_identificador_valido() {
        let mut com_chat = chamada(3, EU, vec![p(EU, "Ana", StatusParticipante::Entrou)]);
        assert_eq!(linha_do_historico(&com_chat, EU).conversa_chat_id, None);
        com_chat.conversa_chat_id = Some(15);
        assert_eq!(linha_do_historico(&com_chat, EU).conversa_chat_id, Some(15));
        com_chat.conversa_chat_id = Some(0);
        assert_eq!(linha_do_historico(&com_chat, EU).conversa_chat_id, None);
    }

    fn com_status(mut chamada: ChamadaHistorico, status: StatusChamada) -> ChamadaHistorico {
        chamada.status = status;
        chamada
    }

    fn em(mut chamada: ChamadaHistorico, momento: OffsetDateTime) -> ChamadaHistorico {
        chamada.criado_em = Some(momento);
        chamada
    }

    #[test]
    fn efetuada_outro_participante_e_grupo() {
        let direta = chamada(
            1,
            EU,
            vec![
                p(EU, "Ana", StatusParticipante::Entrou),
                p(8, "Bruno", StatusParticipante::Saiu),
            ],
        );
        let grupo = chamada(
            2,
            8,
            vec![
                p(8, "Bruno", StatusParticipante::Entrou),
                p(EU, "Ana", StatusParticipante::Entrou),
                p(9, "Carla", StatusParticipante::Saiu),
            ],
        );

        assert!(direta.efetuada(EU));
        assert_eq!(direta.outro(EU).map(|o| o.nome.as_str()), Some("Bruno"));
        assert!(!direta.grupo());
        assert!(!grupo.efetuada(EU));
        assert!(grupo.grupo());
    }

    #[test]
    fn perdida_recebida_em_que_eu_fiquei_tocando_ou_fui_recusado_sozinho() {
        let tocou = com_status(
            chamada(
                1,
                8,
                vec![
                    p(8, "Bruno", StatusParticipante::Entrou),
                    p(EU, "Ana", StatusParticipante::Pendente),
                ],
            ),
            StatusChamada::Cancelada,
        );
        let nao_atendeu = com_status(
            chamada(
                2,
                8,
                vec![
                    p(8, "Bruno", StatusParticipante::Entrou),
                    p(EU, "Ana", StatusParticipante::Recusou),
                ],
            ),
            StatusChamada::Recusada,
        );
        let atendida = chamada(
            3,
            8,
            vec![
                p(8, "Bruno", StatusParticipante::Saiu),
                p(EU, "Ana", StatusParticipante::Saiu),
            ],
        );
        let minha_sem_resposta = com_status(
            chamada(
                4,
                EU,
                vec![
                    p(EU, "Ana", StatusParticipante::Entrou),
                    p(8, "Bruno", StatusParticipante::Recusou),
                ],
            ),
            StatusChamada::Recusada,
        );
        let desconectada = com_status(
            chamada(5, EU, vec![p(EU, "Ana", StatusParticipante::Entrou)]),
            StatusChamada::Desconectada,
        );

        assert!(tocou.perdida(EU));
        assert!(nao_atendeu.perdida(EU));
        assert!(!atendida.perdida(EU));
        assert!(!minha_sem_resposta.perdida(EU));
        assert!(desconectada.perdida(EU));
    }

    #[test]
    fn filtro_de_perdidas_e_busca_pelo_nome_de_qualquer_outro_participante() {
        let com_bruno = chamada(
            1,
            8,
            vec![
                p(8, "Bruno Lima", StatusParticipante::Entrou),
                p(EU, "Ana", StatusParticipante::Pendente),
            ],
        );
        let grupo = chamada(
            2,
            EU,
            vec![
                p(EU, "Ana", StatusParticipante::Entrou),
                p(9, "Carla", StatusParticipante::Saiu),
                p(10, "Davi", StatusParticipante::Saiu),
            ],
        );
        let lista = vec![com_bruno.clone(), grupo.clone()];

        assert_eq!(filtrar_historico(&lista, EU, true, ""), vec![com_bruno.clone()]);
        assert_eq!(filtrar_historico(&lista, EU, false, " davi "), vec![grupo.clone()]);
        // O meu próprio nome não conta na busca.
        assert!(filtrar_historico(&lista, EU, false, "ana").is_empty());
        assert_eq!(filtrar_historico(&lista, EU, false, ""), vec![com_bruno.clone(), grupo]);
        // Sem diferenciar maiúsculas nem acentos, como as outras buscas do app.
        let com_joao = chamada(
            3,
            11,
            vec![
                p(11, "João Conceição", StatusParticipante::Entrou),
                p(EU, "Ana", StatusParticipante::Saiu),
            ],
        );
        assert_eq!(
            filtrar_historico(&[com_bruno, com_joao.clone()], EU, false, "CONCEICAO"),
            vec![com_joao]
        );
    }

    #[test]
    fn agrupa_por_dia_local_hoje_ontem_e_a_data_na_ordem_que_veio() {
        let hoje = date!(2026 - 10 - 08);
        let hoje_tarde = em(chamada(1, EU, vec![]), datetime!(2026-10-08 20:00 UTC));
        // 02:00 UTC do dia 8 é 23:00 do dia 7 em São Paulo: "Ontem".
        let ontem_noite = em(chamada(2, EU, vec![]), datetime!(2026-10-08 02:00 UTC));
        let ontem_cedo = em(chamada(3, EU, vec![]), datetime!(2026-10-07 12:00 UTC));
        let antes = em(chamada(4, EU, vec![]), datetime!(2026-10-01 12:00 UTC));

        let grupos = agrupar_historico(&[hoje_tarde, ontem_noite, ontem_cedo, antes], hoje, sao_paulo);

        assert_eq!(
            grupos.iter().map(|g| g.dia).collect::<Vec<_>>(),
            vec![
                RotuloDia::Hoje,
                RotuloDia::Ontem,
                RotuloDia::Data(date!(2026 - 10 - 01))
            ]
        );
        assert_eq!(grupos[1].chamadas.iter().map(|c| c.id).collect::<Vec<_>>(), vec![2, 3]);
    }

    #[test]
    fn o_periodo_vai_ao_servidor_pelos_dias_locais_e_a_tela_corta_o_que_passa() {
        let periodo = PeriodoDoHistorico {
            de: Some(date!(2026 - 10 - 08)),
            ate: Some(date!(2026 - 10 - 08)),
        };
        // O começo do dia 8 em São Paulo é 03:00 UTC; o fim dele, 02:59 UTC do dia 9.
        assert_eq!(
            periodo.consulta(sao_paulo),
            ("2026-10-08T03:00:00".to_owned(), "2026-10-09".to_owned())
        );
        // A leste de Greenwich, o começo cai no dia anterior e o fim no próprio dia.
        assert_eq!(
            periodo.consulta(|_| offset!(+5:30)),
            ("2026-10-07T18:30:00".to_owned(), "2026-10-08".to_owned())
        );
        assert_eq!(
            PeriodoDoHistorico::default().consulta(sao_paulo),
            (String::new(), String::new())
        );
        assert!(PeriodoDoHistorico::default().vazio() && !periodo.vazio());
        let so_ate = PeriodoDoHistorico {
            de: None,
            ate: Some(date!(2026 - 10 - 08)),
        };
        assert_eq!(so_ate.consulta(sao_paulo), (String::new(), "2026-10-09".to_owned()));

        // O que o servidor manda a mais (o dia 9 em UTC, que em São Paulo já é dia 9) sai.
        assert!(periodo.contem(Some(datetime!(2026-10-09 02:30 UTC)), sao_paulo));
        assert!(!periodo.contem(Some(datetime!(2026-10-09 03:00 UTC)), sao_paulo));
        assert!(!periodo.contem(Some(datetime!(2026-10-08 02:59 UTC)), sao_paulo));
        assert!(periodo.contem(None, sao_paulo));
        assert!(PeriodoDoHistorico::default().contem(Some(datetime!(2020-01-01 00:00 UTC)), sao_paulo));
    }

    #[test]
    fn a_linha_mostra_o_nome_a_seta_e_o_detalhe_como_o_kotlin() {
        let mut feita = chamada(
            1,
            EU,
            vec![
                p(EU, "Ana", StatusParticipante::Saiu),
                p(8, " Bruno ", StatusParticipante::Saiu),
            ],
        );
        feita.duracao = Some(49);
        feita.tipo = TipoChamada::Video;
        let linha = linha_do_historico(&feita, EU);
        assert_eq!(linha.nome, NomeNoHistorico::Pessoa("Bruno".to_owned()));
        assert_eq!(
            (linha.seta, linha.cor_da_seta, linha.perdida),
            (SetaDaChamada::Efetuada, CorDaSeta::Efetuada, false)
        );
        assert_eq!(
            (linha.tipo, linha.detalhe),
            (TipoChamada::Video, DetalheDoHistorico::Duracao(49))
        );
        assert_eq!((linha.conversa_id, linha.participantes), (Some(42), vec![EU, 8]));

        let perdida = chamada(
            2,
            8,
            vec![
                p(8, "", StatusParticipante::Entrou),
                p(EU, "Ana", StatusParticipante::Pendente),
            ],
        );
        let linha = linha_do_historico(&perdida, EU);
        assert_eq!(linha.nome, NomeNoHistorico::Desconhecido);
        assert_eq!(
            (linha.seta, linha.cor_da_seta, linha.perdida, linha.detalhe),
            (
                SetaDaChamada::Perdida,
                CorDaSeta::Perdida,
                true,
                DetalheDoHistorico::Perdida
            )
        );

        let recusada_por_ele = com_status(
            chamada(
                3,
                EU,
                vec![
                    p(EU, "Ana", StatusParticipante::Entrou),
                    p(8, "Bruno", StatusParticipante::Recusou),
                ],
            ),
            StatusChamada::Recusada,
        );
        let linha = linha_do_historico(&recusada_por_ele, EU);
        assert_eq!(
            (linha.seta, linha.cor_da_seta, linha.perdida, linha.detalhe),
            (
                SetaDaChamada::Efetuada,
                CorDaSeta::Perdida,
                false,
                DetalheDoHistorico::Recusada
            )
        );

        let cancelada = com_status(
            chamada(
                4,
                EU,
                vec![
                    p(EU, "Ana", StatusParticipante::Entrou),
                    p(8, "Bruno", StatusParticipante::Pendente),
                ],
            ),
            StatusChamada::Cancelada,
        );
        let linha = linha_do_historico(&cancelada, EU);
        assert_eq!(
            (linha.cor_da_seta, linha.detalhe),
            (CorDaSeta::Cancelada, DetalheDoHistorico::Cancelada)
        );

        let recebida = chamada(
            5,
            8,
            vec![
                p(8, "Bruno", StatusParticipante::Saiu),
                p(EU, "Ana", StatusParticipante::Saiu),
                p(9, "Carla", StatusParticipante::Saiu),
            ],
        );
        let linha = linha_do_historico(&recebida, EU);
        assert_eq!(linha.nome, NomeNoHistorico::Grupo(3));
        assert_eq!(
            (linha.seta, linha.cor_da_seta, linha.detalhe),
            (SetaDaChamada::Recebida, CorDaSeta::Recebida, DetalheDoHistorico::Nenhum)
        );
    }
}
