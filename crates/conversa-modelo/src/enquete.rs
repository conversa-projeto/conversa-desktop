//! A enquete (votação em grupo; ≈ K `core/model` `Outros.kt` e `Enquetes.kt`; doc 01 §10.13) e as
//! regras de votar, do prazo e de criar (TODO 7.15 e 7.16, FC-516 e FC-517; W `BolhaEnquete.vue`,
//! `EnqueteModal.vue`, `utils/prazoEnquete.ts`):
//!
//! - o id da enquete vem do conteúdo tipo 8 da mensagem ([`id_da_enquete`]);
//! - votar manda a lista inteira ([`Enquete::votos_ao_tocar`]: na única, tocar em outra troca e
//!   tocar na marcada tira; na múltipla, marca e desmarca);
//! - a porcentagem é sobre quem votou ([`porcentagem_da_opcao`]: na múltipla, as barras somam mais
//!   de 100%, como no WhatsApp);
//! - encerrada, as mais votadas ganham 🏆 ([`Enquete::vencedoras`]);
//! - a data final segue as regras do servidor ([`validar_prazo_enquete`]: pelo menos 1 minuto no
//!   futuro e no máximo 1 ano), com a sugestão de amanhã na próxima hora cheia
//!   ([`sugestao_prazo_enquete`]);
//! - criar pede a pergunta, 2 opções preenchidas e o prazo válido, se pedido
//!   ([`pode_criar_enquete`]).

use time::{Date, Duration, OffsetDateTime, PrimitiveDateTime, Time, UtcOffset};

use crate::mensagem::{Mensagem, TipoConteudo};

/// As regras do servidor (doc 01 §10.13): de 2 a 12 opções, a pergunta até 300 caracteres e cada
/// opção até 200.
pub const MAXIMO_OPCOES_ENQUETE: usize = 12;
pub const MINIMO_OPCOES_ENQUETE: usize = 2;
pub const LIMITE_PERGUNTA_ENQUETE: usize = 300;
pub const LIMITE_OPCAO_ENQUETE: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Enquete {
    pub id: i64,
    pub conversa_id: i64,
    pub mensagem_id: Option<i64>,
    pub pergunta: String,
    pub multipla: bool,
    pub criado_por: Option<i64>,
    pub opcoes: Vec<OpcaoEnquete>,
    /// Pessoas distintas que votaram (na múltipla, cada uma conta uma vez).
    pub total_votantes: i32,
    /// As opções em que o usuário da sessão votou.
    pub meus_votos: Vec<i64>,
    /// A data final, ou nenhuma.
    pub encerra_em: Option<OffsetDateTime>,
    /// Quando foi encerrada à mão, antes do prazo.
    pub encerrada_em: Option<OffsetDateTime>,
    /// Encerrada na hora da leitura (à mão ou prazo vencido).
    pub encerrada: bool,
    /// Aberta, e eu criei a votação ou o grupo.
    pub pode_encerrar: bool,
    /// Aberta, e eu criei a votação.
    pub pode_alterar_prazo: bool,
}

impl Enquete {
    /// O servidor não avisa quando o prazo passa: com a bolha aberta, `encerra_em <= agora` já é
    /// encerrada.
    pub fn fechada(&self, agora: OffsetDateTime) -> bool {
        self.encerrada || self.encerra_em.is_some_and(|prazo| prazo <= agora)
    }

    /// Eu votei na `opcao`.
    pub fn marcada(&self, opcao: i64) -> bool {
        self.meus_votos.contains(&opcao)
    }

    /// O voto inteiro depois do clique na `opcao` (K `votosAoTocar`; W `alternar`): na escolha
    /// única, outra opção troca e a marcada tira; na múltipla, marca e desmarca. O servidor
    /// substitui o voto pela lista (vazia tira).
    pub fn votos_ao_tocar(&self, opcao: i64) -> Vec<i64> {
        if self.marcada(opcao) {
            self.meus_votos.iter().copied().filter(|&o| o != opcao).collect()
        } else if self.multipla {
            let mut votos = self.meus_votos.clone();
            votos.push(opcao);
            votos
        } else {
            vec![opcao]
        }
    }

    /// Encerrada: as mais votadas (os empates entram; ninguém votou = nenhuma) ganham 🏆 (K
    /// `vencedoras`; W `vencedora`). Aberta, nenhuma.
    pub fn vencedoras(&self, agora: OffsetDateTime) -> Vec<i64> {
        if !self.fechada(agora) {
            return Vec::new();
        }
        let maximo = self.opcoes.iter().map(|o| o.votantes.len()).max().unwrap_or(0);
        if maximo == 0 {
            return Vec::new();
        }
        self.opcoes
            .iter()
            .filter(|o| o.votantes.len() == maximo)
            .map(|o| o.id)
            .collect()
    }

    /// Quando encerrou: à mão (`encerrada_em`) ou o prazo (`encerra_em`) (W
    /// `momentoEncerramento`).
    pub fn momento_do_encerramento(&self) -> Option<OffsetDateTime> {
        self.encerrada_em.or(self.encerra_em)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpcaoEnquete {
    pub id: i64,
    pub texto: String,
    pub votantes: Vec<Votante>,
}

impl OpcaoEnquete {
    /// Os nomes de quem votou, juntos (W `opcao.votantes.map((v) => v.nome).join(', ')`).
    pub fn nomes_dos_votantes(&self) -> String {
        self.votantes
            .iter()
            .map(|v| v.nome.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Votante {
    pub id: i64,
    pub nome: String,
}

/// O id da enquete de uma mensagem tipo 8 (o conteúdo é o id em texto) (K `idDaEnquete`).
pub fn id_da_enquete(mensagem: &Mensagem) -> Option<i64> {
    mensagem
        .conteudos
        .iter()
        .find(|c| c.tipo == TipoConteudo::Enquete)
        .and_then(|c| c.conteudo.trim().parse().ok())
}

/// A porcentagem da opção com `votos`, sobre quem votou, arredondada (K `porcentagemDaOpcao`).
pub fn porcentagem_da_opcao(votos: usize, total_votantes: i32) -> u32 {
    if total_votantes <= 0 {
        return 0;
    }
    let porcento = (votos as f64) * 100.0 / f64::from(total_votantes);
    // Entre 0 e 100 vezes o número de opções: cabe com folga.
    porcento.round().clamp(0.0, f64::from(u32::MAX)) as u32
}

/// Por que a data final não vale (W `erroPrazo`; K `ErroPrazo`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroPrazo {
    /// "Informe a data e a hora".
    SemData,
    /// "A data final precisa estar no futuro".
    NoPassado,
    /// "A data final não pode passar de 1 ano".
    MuitoLonge,
}

/// Um ano depois de `local`, no calendário (o 29/2 vira 28/2).
fn um_ano_depois(local: OffsetDateTime) -> OffsetDateTime {
    let ano = local.year() + 1;
    local
        .replace_year(ano)
        .or_else(|_| local.replace_day(28).and_then(|d| d.replace_year(ano)))
        .unwrap_or(local + Duration::days(365))
}

/// As regras do servidor para a data final `quando` (no fuso `fuso`): pelo menos 1 minuto no
/// futuro e no máximo 1 ano (K `validarPrazoEnquete`). Sem a data, [`ErroPrazo::SemData`].
pub fn validar_prazo_enquete(
    quando: Option<PrimitiveDateTime>,
    agora: OffsetDateTime,
    fuso: UtcOffset,
) -> Option<ErroPrazo> {
    let Some(quando) = quando else {
        return Some(ErroPrazo::SemData);
    };
    let quando = quando.assume_offset(fuso);
    if quando < agora + Duration::minutes(1) {
        Some(ErroPrazo::NoPassado)
    } else if quando > um_ano_depois(agora.to_offset(fuso)) {
        Some(ErroPrazo::MuitoLonge)
    } else {
        None
    }
}

/// A sugestão da data final: amanhã, na próxima hora cheia (K `sugestaoPrazoEnquete`; W o
/// `encerraEm` do `EnqueteModal.vue`).
pub fn sugestao_prazo_enquete(agora: OffsetDateTime, fuso: UtcOffset) -> PrimitiveDateTime {
    let depois = agora.to_offset(fuso) + Duration::days(1) + Duration::hours(1);
    PrimitiveDateTime::new(
        depois.date(),
        Time::from_hms(depois.hour(), 0, 0).unwrap_or(Time::MIDNIGHT),
    )
}

/// As opções preenchidas, sem espaços nas pontas: só elas vão ao servidor (K `opcoesPreenchidas`).
pub fn opcoes_preenchidas(opcoes: &[String]) -> Vec<String> {
    opcoes
        .iter()
        .map(|o| o.trim())
        .filter(|o| !o.is_empty())
        .map(str::to_owned)
        .collect()
}

/// O "Criar votação" habilitado: a pergunta, pelo menos 2 opções preenchidas e a data final
/// válida, se pedida (K `podeCriarEnquete`; W `valida`).
pub fn pode_criar_enquete(pergunta: &str, opcoes: &[String], erro_prazo: Option<ErroPrazo>) -> bool {
    !pergunta.trim().is_empty() && opcoes_preenchidas(opcoes).len() >= MINIMO_OPCOES_ENQUETE && erro_prazo.is_none()
}

/// O dia da data final na bolha (W `formatarPrazo`): "hoje", "amanhã" ou a data ("12/10", com o
/// ano se for outro: "12/10/2027").
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiaDoPrazo {
    Hoje,
    Amanha,
    Data(String),
}

/// O dia e a hora ("18:00") da data final `data` no fuso `fuso`, com o `hoje` de lá.
pub fn dia_do_prazo(data: OffsetDateTime, fuso: UtcOffset, hoje: Date) -> (DiaDoPrazo, String) {
    let local = data.to_offset(fuso);
    let hora = format!("{:02}:{:02}", local.hour(), local.minute());
    let dia = if local.date() == hoje {
        DiaDoPrazo::Hoje
    } else if hoje.next_day() == Some(local.date()) {
        DiaDoPrazo::Amanha
    } else if local.year() == hoje.year() {
        DiaDoPrazo::Data(format!("{:02}/{:02}", local.day(), u8::from(local.month())))
    } else {
        DiaDoPrazo::Data(format!(
            "{:02}/{:02}/{}",
            local.day(),
            u8::from(local.month()),
            local.year()
        ))
    };
    (dia, hora)
}

/// A data e a hora locais do campo (`2026-10-09T13:00`, ou com espaço no lugar do `T`), sem os
/// segundos; `None` se não for uma data.
pub fn ler_data_hora_local(texto: &str) -> Option<PrimitiveDateTime> {
    let texto = texto.trim();
    let (data, hora) = texto.split_once(['T', ' '])?;
    let mut partes = data.split('-');
    let ano: i32 = partes.next()?.parse().ok()?;
    let mes: u8 = partes.next()?.parse().ok()?;
    let dia: u8 = partes.next()?.parse().ok()?;
    if partes.next().is_some() {
        return None;
    }
    let mut partes = hora.split(':');
    let horas: u8 = partes.next()?.parse().ok()?;
    let minutos: u8 = partes.next()?.parse().ok()?;
    let data = Date::from_calendar_date(ano, time::Month::try_from(mes).ok()?, dia).ok()?;
    Some(PrimitiveDateTime::new(data, Time::from_hms(horas, minutos, 0).ok()?))
}

/// O texto do campo da data e hora local (`2026-10-09T13:00`), o contrário de
/// [`ler_data_hora_local`].
pub fn escrever_data_hora_local(quando: PrimitiveDateTime) -> String {
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}",
        quando.year(),
        u8::from(quando.month()),
        quando.day(),
        quando.hour(),
        quando.minute()
    )
}

#[cfg(test)]
mod testes {
    use time::macros::{date, datetime, offset};

    use super::*;
    use crate::mensagem::Conteudo;

    /// 12:30 em São Paulo.
    const AGORA: OffsetDateTime = datetime!(2026-10-08 15:30 UTC);
    const SAO_PAULO: UtcOffset = offset!(-3);

    fn enquete(
        multipla: bool,
        meus: &[i64],
        votos: &[usize],
        encerrada: bool,
        encerra_em: Option<OffsetDateTime>,
    ) -> Enquete {
        Enquete {
            id: 1,
            conversa_id: 2,
            mensagem_id: Some(3),
            pergunta: "Onde?".into(),
            multipla,
            criado_por: Some(7),
            opcoes: votos
                .iter()
                .zip(1..)
                .map(|(&n, id)| OpcaoEnquete {
                    id,
                    texto: format!("o{id}"),
                    votantes: (1..=n)
                        .map(|v| Votante {
                            id: v as i64,
                            nome: format!("p{v}"),
                        })
                        .collect(),
                })
                .collect(),
            total_votantes: votos.iter().copied().max().unwrap_or(0) as i32,
            meus_votos: meus.to_vec(),
            encerra_em,
            encerrada_em: None,
            encerrada,
            pode_encerrar: false,
            pode_alterar_prazo: false,
        }
    }

    fn aberta(multipla: bool, meus: &[i64]) -> Enquete {
        enquete(multipla, meus, &[0, 0], false, None)
    }

    #[test]
    fn porcentagem_sobre_quem_votou_arredondada() {
        assert_eq!(porcentagem_da_opcao(1, 3), 33);
        assert_eq!(porcentagem_da_opcao(2, 3), 67);
        assert_eq!(porcentagem_da_opcao(1, 2), 50);
        assert_eq!(porcentagem_da_opcao(0, 0), 0);
        // Na múltipla, a opção pode ter todos os votantes: 100%.
        assert_eq!(porcentagem_da_opcao(3, 3), 100);
    }

    #[test]
    fn a_unica_troca_ou_tira_e_a_multipla_marca_e_desmarca() {
        assert_eq!(aberta(false, &[1]).votos_ao_tocar(2), vec![2]);
        assert_eq!(aberta(false, &[1]).votos_ao_tocar(1), Vec::<i64>::new());
        assert_eq!(aberta(false, &[]).votos_ao_tocar(1), vec![1]);
        assert_eq!(aberta(true, &[1]).votos_ao_tocar(2), vec![1, 2]);
        assert_eq!(aberta(true, &[1, 2]).votos_ao_tocar(1), vec![2]);
    }

    #[test]
    fn as_vencedoras_so_na_encerrada_com_empate_e_sem_ninguem_votar() {
        assert!(enquete(false, &[], &[2, 1], false, None).vencedoras(AGORA).is_empty());
        assert_eq!(enquete(false, &[], &[2, 1], true, None).vencedoras(AGORA), vec![1]);
        assert_eq!(enquete(false, &[], &[2, 2], true, None).vencedoras(AGORA), vec![1, 2]);
        assert!(enquete(false, &[], &[0, 0], true, None).vencedoras(AGORA).is_empty());
        // O prazo vencido com a bolha aberta também encerra.
        assert_eq!(
            enquete(false, &[], &[1, 0], false, Some(AGORA)).vencedoras(AGORA),
            vec![1]
        );
        assert!(
            enquete(false, &[], &[1, 0], false, Some(AGORA + Duration::seconds(1)))
                .vencedoras(AGORA)
                .is_empty()
        );
    }

    #[test]
    fn o_encerramento_e_a_mao_ou_o_prazo() {
        let mut e = enquete(false, &[], &[1], false, Some(AGORA));
        assert_eq!(e.momento_do_encerramento(), Some(AGORA));
        let antes = AGORA - Duration::hours(2);
        e.encerrada_em = Some(antes);
        assert_eq!(e.momento_do_encerramento(), Some(antes));
    }

    #[test]
    fn a_data_final_tem_pelo_menos_1_minuto_e_no_maximo_1_ano() {
        assert_eq!(validar_prazo_enquete(None, AGORA, SAO_PAULO), Some(ErroPrazo::SemData));
        assert_eq!(
            validar_prazo_enquete(Some(datetime!(2026-10-08 12:30)), AGORA, SAO_PAULO),
            Some(ErroPrazo::NoPassado)
        );
        assert_eq!(
            validar_prazo_enquete(Some(datetime!(2026-10-08 12:31)), AGORA, SAO_PAULO),
            None
        );
        assert_eq!(
            validar_prazo_enquete(Some(datetime!(2027-10-08 12:30)), AGORA, SAO_PAULO),
            None
        );
        assert_eq!(
            validar_prazo_enquete(Some(datetime!(2027-10-08 12:31)), AGORA, SAO_PAULO),
            Some(ErroPrazo::MuitoLonge)
        );
    }

    #[test]
    fn a_sugestao_e_amanha_na_proxima_hora_cheia() {
        assert_eq!(sugestao_prazo_enquete(AGORA, SAO_PAULO), datetime!(2026-10-09 13:00));
        // Já na hora cheia: a próxima.
        assert_eq!(
            sugestao_prazo_enquete(datetime!(2026-10-08 15:00 UTC), SAO_PAULO),
            datetime!(2026-10-09 13:00)
        );
    }

    #[test]
    fn criar_pede_a_pergunta_duas_opcoes_preenchidas_e_o_prazo_valido() {
        let lista = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        assert_eq!(opcoes_preenchidas(&lista(&[" a ", "", "b"])), lista(&["a", "b"]));
        assert!(pode_criar_enquete("Onde?", &lista(&["a", "b"]), None));
        assert!(!pode_criar_enquete(" ", &lista(&["a", "b"]), None));
        assert!(!pode_criar_enquete("Onde?", &lista(&["a", " "]), None));
        assert!(!pode_criar_enquete(
            "Onde?",
            &lista(&["a", "b"]),
            Some(ErroPrazo::NoPassado)
        ));
    }

    #[test]
    fn o_id_da_enquete_vem_do_conteudo_tipo_8() {
        let conteudo = |tipo, texto: &str| Conteudo {
            id: Some(1),
            ordem: 1,
            tipo,
            conteudo: texto.into(),
            nome: String::new(),
            extensao: String::new(),
            transcricao_status: Default::default(),
            transcricao: String::new(),
            chat_chamada_id: None,
            duracao: None,
            intensidade: None,
        };
        let mensagem = Mensagem {
            id: 1,
            remetente_id: 1,
            remetente: "Ana".into(),
            conversa_id: 2,
            inserida: AGORA,
            visivel_em: None,
            excluida_em: None,
            referencia: None,
            recebida: false,
            visualizada: false,
            reproduzida: false,
            conteudos: vec![conteudo(TipoConteudo::Enquete, "42")],
            reacoes: Vec::new(),
            enviando: false,
            falhou: false,
            postagem: None,
            confirmacao: None,
            postagem_id: None,
            pastas: Vec::new(),
        };
        assert_eq!(id_da_enquete(&mensagem), Some(42));
        let texto = Mensagem {
            conteudos: vec![conteudo(TipoConteudo::Texto, "42")],
            ..mensagem.clone()
        };
        assert_eq!(id_da_enquete(&texto), None);
        let estragada = Mensagem {
            conteudos: vec![conteudo(TipoConteudo::Enquete, "x")],
            ..mensagem
        };
        assert_eq!(id_da_enquete(&estragada), None);
    }

    #[test]
    fn o_prazo_na_bolha_diz_hoje_amanha_ou_a_data() {
        let hoje = date!(2026 - 10 - 08);
        assert_eq!(
            dia_do_prazo(datetime!(2026-10-08 21:00 UTC), SAO_PAULO, hoje),
            (DiaDoPrazo::Hoje, "18:00".into())
        );
        assert_eq!(
            dia_do_prazo(datetime!(2026-10-09 11:30 UTC), SAO_PAULO, hoje),
            (DiaDoPrazo::Amanha, "08:30".into())
        );
        assert_eq!(
            dia_do_prazo(datetime!(2026-10-12 21:00 UTC), SAO_PAULO, hoje),
            (DiaDoPrazo::Data("12/10".into()), "18:00".into())
        );
        assert_eq!(
            dia_do_prazo(datetime!(2027-01-12 21:00 UTC), SAO_PAULO, hoje),
            (DiaDoPrazo::Data("12/01/2027".into()), "18:00".into())
        );
    }

    #[test]
    fn o_campo_da_data_e_hora_vai_e_volta() {
        let quando = datetime!(2026-10-09 13:05);
        assert_eq!(escrever_data_hora_local(quando), "2026-10-09T13:05");
        assert_eq!(ler_data_hora_local("2026-10-09T13:05"), Some(quando));
        assert_eq!(ler_data_hora_local(" 2026-10-09 13:05 "), Some(quando));
        assert_eq!(ler_data_hora_local(""), None);
        assert_eq!(ler_data_hora_local("2026-02-30T10:00"), None);
        assert_eq!(ler_data_hora_local("2026-10-09T25:00"), None);
    }

    #[test]
    fn os_nomes_dos_votantes_vao_juntos_com_virgula() {
        let e = enquete(false, &[], &[2, 0], false, None);
        assert_eq!(e.opcoes[0].nomes_dos_votantes(), "p1, p2");
        assert_eq!(e.opcoes[1].nomes_dos_votantes(), "");
    }
}
