//! As regras puras da tela de chat (≈ K `core/model` `Chat.kt`), portadas do web para dar o
//! mesmo resultado.
//!
//! A classificação da bolha (TODO 3.5, MSG-07; W `utils/classificarMensagem.ts`) diz que bolha
//! desenhar, pela prioridade do web: a oculta, a chamada, a postagem, a imagem, a votação, a
//! figurinha, a localização, o código, só emojis, com citação, o texto curto e o padrão.
//!
//! O arranjo da linha (TODO 3.8, MSG-02) diz o que vai antes da bolha: o separador de dia
//! ("Hoje", "Ontem" ou `seg., 05/10/2026`, sempre no formato do pt-BR) e o nome de quem mandou no
//! grupo. As datas chegam já no fuso local: quem chama converte (o fuso é do sistema, e este crate
//! não o lê).
//!
//! A citação (TODO 7.4, MSG-19; W `utils/messageReferences.ts`, K `resumoCitacao`) diz o que o
//! bloco da mensagem citada mostra: o texto resumido, o tipo do anexo ou "Mensagem oculta".

use icu_properties::CodePointSetData;
use icu_properties::props::{EmojiPresentation, ExtendedPictographic};
use time::{Date, OffsetDateTime, UtcOffset, Weekday};

use crate::mensagem::{Conteudo, Mensagem, MensagemResumida, TipoConteudo};
use crate::texto::{SegmentoCodigo, resumir_texto, separar_blocos_de_codigo, tem_bloco_de_codigo};

/// Que bolha desenhar. A ordem de [`classificar_mensagem`] é a prioridade.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TipoExibicao {
    /// A oculta: o conteúdo só aparece se a pessoa pedir (3.6).
    Oculta,
    /// O resumo da ligação, o conteúdo tipo 6 sozinho (3.7).
    Chamada,
    /// A postagem do grupo, com qualquer conteúdo: o cartão na largura do chat (3.18).
    Postagem,
    /// Uma imagem sozinha, sem citação.
    Imagem,
    /// A votação, mesmo com citação (só o servidor cria, e não se encaminha).
    Enquete,
    /// Uma figurinha sozinha, sem citação.
    Figurinha,
    /// Uma localização sozinha, sem citação (W; o Kotlin não separa).
    Localizacao,
    /// Um texto só com blocos de código.
    Codigo,
    /// Um texto só com emojis: fonte grande, sem fundo (3.20).
    Emoji,
    /// Cita outra mensagem (a resposta ou o encaminhamento, com a citada à mostra).
    ComReferencia,
    /// Um texto de uma linha, até [`LIMITE_TEXTO_CURTO`]: a hora ao lado.
    TextoCurto,
    Padrao,
}

/// O limite da bolha curta (uma linha, a hora ao lado): igual ao web, em unidades UTF-16 (o
/// `length` do JavaScript; o Kotlin conta igual).
pub const LIMITE_TEXTO_CURTO: usize = 60;

/// A bolha de `mensagem` (W `classificarMensagem`; K `classificarMensagem`).
pub fn classificar_mensagem(mensagem: &Mensagem) -> TipoExibicao {
    let unico = match mensagem.conteudos.as_slice() {
        [conteudo] => Some(conteudo),
        _ => None,
    };
    let tipo_unico = unico.map(|c| c.tipo);
    let tem_referencia = mensagem.referencia.is_some();
    let sozinho = |tipo: TipoConteudo| tipo_unico == Some(tipo) && !tem_referencia;
    // O texto sozinho e sem citação: o código, os emojis e o texto curto.
    let texto_unico = unico
        .filter(|c| c.tipo == TipoConteudo::Texto && !tem_referencia)
        .map(|c| c.conteudo.as_str());
    if mensagem.oculta() {
        TipoExibicao::Oculta
    } else if tipo_unico == Some(TipoConteudo::Chamada) {
        TipoExibicao::Chamada
    } else if mensagem.postagem.is_some() {
        TipoExibicao::Postagem
    } else if sozinho(TipoConteudo::Imagem) {
        TipoExibicao::Imagem
    } else if tipo_unico == Some(TipoConteudo::Enquete) {
        TipoExibicao::Enquete
    } else if sozinho(TipoConteudo::Figurinha) {
        TipoExibicao::Figurinha
    } else if sozinho(TipoConteudo::Localizacao) {
        TipoExibicao::Localizacao
    } else if texto_unico.is_some_and(so_codigo) {
        TipoExibicao::Codigo
    } else if texto_unico.is_some_and(eh_so_emoji) {
        TipoExibicao::Emoji
    } else if mensagem.referencia.as_ref().is_some_and(|r| r.mensagem.is_some()) {
        // A citada que não existe mais não vira bolha de citação (W `obterReferenciaPrincipal`).
        TipoExibicao::ComReferencia
    } else if texto_unico.is_some_and(|t| !t.contains('\n') && t.encode_utf16().count() <= LIMITE_TEXTO_CURTO) {
        TipoExibicao::TextoCurto
    } else {
        TipoExibicao::Padrao
    }
}

/// Só blocos de código, sem texto em volta (os espaços não contam).
fn so_codigo(texto: &str) -> bool {
    tem_bloco_de_codigo(texto)
        && separar_blocos_de_codigo(texto).iter().all(|segmento| match segmento {
            SegmentoCodigo::Texto(texto) => texto.trim().is_empty(),
            SegmentoCodigo::Codigo { .. } => true,
        })
}

/// Mensagem só de emojis (MSG-14), como o web (`isMensagemSoEmoji`): cada caractere é um
/// pictograma (`Extended_Pictographic`) ou um emoji de apresentação (`Emoji_Presentation`, as
/// bandeiras e os tons de pele inclusive), o seletor de variação (U+FE0F), o ZWJ (U+200D), um tom
/// de pele ou um espaço; e há ao menos um emoji. O Kotlin usa faixas de código equivalentes
/// porque o regex do Android não aceita essas propriedades; aqui elas vêm do ICU.
pub fn eh_so_emoji(texto: &str) -> bool {
    let valor = texto.trim();
    if valor.is_empty() {
        return false;
    }
    let pictograma = CodePointSetData::new::<ExtendedPictographic>();
    let apresentacao = CodePointSetData::new::<EmojiPresentation>();
    let mut tem_emoji = false;
    for c in valor.chars() {
        if pictograma.contains(c) || apresentacao.contains(c) {
            tem_emoji = true;
        } else if !(matches!(c, '\u{FE0F}' | '\u{200D}' | '\u{1F3FB}'..='\u{1F3FF}') || c.is_whitespace()) {
            return false;
        }
    }
    tem_emoji
}

/// A duração `mm:ss` (os minutos passam de 59, como no web e no Kotlin `formatarDuracao`); sem a
/// duração, `--:--`. A negativa conta como zero.
pub fn formatar_duracao(segundos: Option<i64>) -> String {
    let Some(segundos) = segundos else {
        return "--:--".to_owned();
    };
    let total = segundos.max(0);
    format!("{:02}:{:02}", total / 60, total % 60)
}

/// O que vai antes da bolha na linha (TODO 3.8, MSG-02; K `montarItensChat`, W `MessageList.vue`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ArranjoDaLinha {
    /// O dia (local) quando a mensagem é a primeira dele na lista: o separador vem antes dela.
    pub dia: Option<Date>,
    /// O nome de quem mandou, acima da bolha: no grupo, só nas dos outros, quando o remetente
    /// muda (e na primeira do dia).
    pub remetente: bool,
    /// O remetente mudou em relação à mensagem de antes, no mesmo dia (o `mudouRemetente` do
    /// web): a linha ganha mais espaço em cima.
    pub mudou_remetente: bool,
}

/// O arranjo da mensagem `atual`, `(remetente, dia local)`, depois da `anterior` na lista. O dia
/// é o da data efetiva (`visivel_em` ou `inserida`) no fuso local: a mesma data da ordem, como no
/// Kotlin (o web separa pela `inserida`). Um dia novo recomeça a conta do remetente.
pub fn arranjar_a_linha(anterior: Option<(i64, Date)>, atual: (i64, Date), eu: i64, grupo: bool) -> ArranjoDaLinha {
    let (remetente, dia) = atual;
    let mesmo_dia = anterior.filter(|(_, d)| *d == dia);
    let remetente_de_antes = mesmo_dia.map(|(r, _)| r);
    ArranjoDaLinha {
        dia: mesmo_dia.is_none().then_some(dia),
        remetente: grupo && remetente != eu && remetente_de_antes != Some(remetente),
        mudou_remetente: remetente_de_antes.is_some_and(|r| r != remetente),
    }
}

/// O texto do separador de dia (K `RotuloDia`): "Hoje", "Ontem" ou a data (a tela traduz os dois).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RotuloDia {
    Hoje,
    Ontem,
    Data(Date),
}

/// O rótulo de `dia` pela **data** de hoje (`hoje`, no fuso local), não por 24 h.
pub fn rotulo_dia(dia: Date, hoje: Date) -> RotuloDia {
    if dia == hoje {
        RotuloDia::Hoje
    } else if hoje.previous_day() == Some(dia) {
        RotuloDia::Ontem
    } else {
        RotuloDia::Data(dia)
    }
}

/// A data do separador no formato fixo do pt-BR, `seg., 05/10/2026` (o `toLocaleDateString` do
/// web com `weekday: 'short'` e o `EEE, dd/MM/yyyy` do Kotlin), nunca o da localidade do Windows.
pub fn formatar_dia(dia: Date) -> String {
    let semana = match dia.weekday() {
        Weekday::Sunday => "dom.",
        Weekday::Monday => "seg.",
        Weekday::Tuesday => "ter.",
        Weekday::Wednesday => "qua.",
        Weekday::Thursday => "qui.",
        Weekday::Friday => "sex.",
        Weekday::Saturday => "sáb.",
    };
    format!(
        "{semana}, {:02}/{:02}/{:04}",
        dia.day(),
        u8::from(dia.month()),
        dia.year()
    )
}

/// A hora `HH:mm` de `momento` no `fuso` (K `horaDa`): a conversão só na tela.
pub fn hora_no_fuso(momento: OffsetDateTime, fuso: UtcOffset) -> String {
    let local = momento.to_offset(fuso);
    format!("{:02}:{:02}", local.hour(), local.minute())
}

/// O status de entrega de uma minha (TODO 3.11, MSG-08; K `StatusEntrega`; W `MessageBubble.vue`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StatusEntrega {
    /// Ainda saindo: a otimista na fila (o relógio).
    Enviando,
    /// O envio desistiu ("Não enviada"; o Kotlin; o web não tem).
    Falhou,
    /// No servidor, sem ninguém ter recebido (✓).
    Enviada,
    /// Recebida por todos (✓✓ cinza).
    Entregue,
    /// Vista por todos (✓✓ na cor primária).
    Lida,
}

/// O status de entrega da `mensagem`, na ordem do Kotlin (`statusEntrega`): a que falhou, a que
/// ainda sai (o `enviando` ou o id negativo, que o web não mostra), a vista, a recebida e a
/// enviada. A vista vence a recebida: o servidor manda as duas, e a vista pode vir sem a outra.
/// Os campos de uma minha são o agregado de todos (doc 01 §10.5); só vale nas minhas.
pub fn status_entrega(mensagem: &Mensagem) -> StatusEntrega {
    if mensagem.falhou {
        StatusEntrega::Falhou
    } else if mensagem.enviando || mensagem.id < 0 {
        StatusEntrega::Enviando
    } else if mensagem.visualizada {
        StatusEntrega::Lida
    } else if mensagem.recebida {
        StatusEntrega::Entregue
    } else {
        StatusEntrega::Enviada
    }
}

/// O que a citação mostra (K `ResumoCitacao`): a tela põe os textos fixos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResumoCitacao {
    /// A citada foi ocultada pelo autor: "Mensagem oculta", sem o conteúdo (W `excluida_em`).
    Oculta,
    /// O primeiro texto, numa linha (a menção vira `@Nome`, o código vira "Código").
    Texto(String),
    /// Sem texto, o tipo do primeiro anexo que aparece, na ordem do web.
    Tipo(TipoConteudo),
}

/// O resumo da `citada` (W `resumoConteudos`; K `resumoCitacao`): o texto; sem ele, a imagem, a
/// gravação, o áudio, a figurinha, a votação, a localização ou o arquivo.
pub fn resumo_da_citacao(citada: &MensagemResumida) -> ResumoCitacao {
    resumo_dos_conteudos(&citada.conteudos, citada.oculta())
}

fn resumo_dos_conteudos(conteudos: &[Conteudo], oculta: bool) -> ResumoCitacao {
    if oculta {
        return ResumoCitacao::Oculta;
    }
    if let Some(texto) = conteudos
        .iter()
        .find(|c| c.tipo == TipoConteudo::Texto && !c.conteudo.is_empty())
    {
        return ResumoCitacao::Texto(resumir_texto(&texto.conteudo));
    }
    let ordem = [
        TipoConteudo::Imagem,
        TipoConteudo::GravacaoAudio,
        TipoConteudo::Audio,
        TipoConteudo::Figurinha,
        TipoConteudo::Enquete,
        TipoConteudo::Localizacao,
    ];
    let tipo = ordem
        .into_iter()
        .find(|tipo| conteudos.iter().any(|c| c.tipo == *tipo))
        .unwrap_or(TipoConteudo::Arquivo);
    ResumoCitacao::Tipo(tipo)
}

#[cfg(test)]
mod testes {
    use time::macros::{date, datetime, offset};

    use super::*;
    use crate::mensagem::{
        Conteudo, MensagemResumida, Postagem, ReferenciaMensagem, StatusTranscricao, TipoReferencia,
    };

    // Casos dos testes do Kotlin (`ChatTest.kt`, que copia os do web) e os do web que o Kotlin
    // não tem (a localização; o tamanho em UTF-16).

    const AGORA: OffsetDateTime = datetime!(2026-10-07 15:00 UTC);

    fn conteudo(tipo: TipoConteudo, texto: &str, ordem: i32) -> Conteudo {
        Conteudo {
            id: Some(i64::from(ordem)),
            ordem,
            tipo,
            conteudo: texto.into(),
            nome: String::new(),
            extensao: String::new(),
            transcricao_status: StatusTranscricao::Nenhuma,
            transcricao: String::new(),
            chat_chamada_id: None,
            duracao: None,
            intensidade: None,
        }
    }

    fn de(tipo: TipoConteudo) -> Conteudo {
        conteudo(tipo, "", 1)
    }

    fn texto(t: &str) -> Conteudo {
        conteudo(TipoConteudo::Texto, t, 1)
    }

    fn mensagem(conteudos: Vec<Conteudo>) -> Mensagem {
        Mensagem {
            id: 1,
            remetente_id: 8,
            remetente: "Bruno".into(),
            conversa_id: 42,
            inserida: AGORA,
            visivel_em: None,
            excluida_em: None,
            referencia: None,
            recebida: false,
            visualizada: false,
            reproduzida: false,
            conteudos,
            reacoes: Vec::new(),
            enviando: false,
            falhou: false,
            postagem: None,
            confirmacao: None,
            postagem_id: None,
            pastas: Vec::new(),
        }
    }

    fn uma(c: Conteudo) -> Mensagem {
        mensagem(vec![c])
    }

    fn oculta(c: Conteudo) -> Mensagem {
        Mensagem {
            excluida_em: Some(AGORA),
            ..uma(c)
        }
    }

    fn citando(m: Mensagem, citada: Vec<Conteudo>) -> Mensagem {
        Mensagem {
            referencia: Some(ReferenciaMensagem {
                tipo: TipoReferencia::Resposta,
                mensagem: Some(Box::new(MensagemResumida {
                    id: 9,
                    conversa_id: 42,
                    remetente: "Ana".into(),
                    inserida: Some(AGORA),
                    excluida_em: None,
                    conteudos: citada,
                    referencia: None,
                })),
            }),
            ..m
        }
    }

    fn com_postagem(m: Mensagem) -> Mensagem {
        Mensagem {
            postagem: Some(Postagem {
                titulo: Some("Aviso".into()),
                respostas: 0,
                nao_lidas: 0,
                ultimas: Vec::new(),
            }),
            ..m
        }
    }

    fn tipo(m: &Mensagem) -> TipoExibicao {
        classificar_mensagem(m)
    }

    #[test]
    fn oculta_vem_antes_de_qualquer_outro_tipo() {
        for c in [
            de(TipoConteudo::Chamada),
            de(TipoConteudo::Imagem),
            texto("```ts\nx\n```"),
            texto("oi"),
        ] {
            assert_eq!(tipo(&oculta(c.clone())), TipoExibicao::Oculta, "{c:?}");
        }
        assert_eq!(tipo(&uma(texto("oi"))), TipoExibicao::TextoCurto);
    }

    #[test]
    fn chamada_imagem_figurinha_enquete_e_localizacao() {
        assert_eq!(tipo(&uma(de(TipoConteudo::Chamada))), TipoExibicao::Chamada);
        assert_eq!(tipo(&uma(de(TipoConteudo::Imagem))), TipoExibicao::Imagem);
        assert_eq!(
            tipo(&uma(conteudo(TipoConteudo::Figurinha, "basico/coracao", 1))),
            TipoExibicao::Figurinha
        );
        assert_eq!(
            tipo(&uma(conteudo(TipoConteudo::Enquete, "5", 1))),
            TipoExibicao::Enquete
        );
        assert_eq!(tipo(&uma(de(TipoConteudo::Localizacao))), TipoExibicao::Localizacao);
    }

    #[test]
    fn com_referencia_figurinha_imagem_e_localizacao_viram_citacao_mas_enquete_nao() {
        let citada = || vec![texto("oi")];
        for c in [
            conteudo(TipoConteudo::Figurinha, "a/b", 1),
            de(TipoConteudo::Imagem),
            de(TipoConteudo::Localizacao),
            texto("concordo"),
        ] {
            assert_eq!(
                tipo(&citando(uma(c.clone()), citada())),
                TipoExibicao::ComReferencia,
                "{c:?}"
            );
        }
        assert_eq!(
            tipo(&citando(uma(conteudo(TipoConteudo::Enquete, "5", 1)), citada())),
            TipoExibicao::Enquete
        );
        // A citada que não existe mais: não há citação a mostrar.
        let sem_a_citada = Mensagem {
            referencia: Some(ReferenciaMensagem {
                tipo: TipoReferencia::Resposta,
                mensagem: None,
            }),
            ..uma(texto("concordo"))
        };
        assert_eq!(tipo(&sem_a_citada), TipoExibicao::Padrao);
    }

    #[test]
    fn postagem_vem_depois_de_oculta_e_chamada_e_antes_de_imagem_com_qualquer_conteudo() {
        for c in [
            de(TipoConteudo::Imagem),
            texto("oi"),
            texto("```ts\nx\n```"),
            conteudo(TipoConteudo::Figurinha, "a/b", 1),
        ] {
            assert_eq!(tipo(&com_postagem(uma(c.clone()))), TipoExibicao::Postagem, "{c:?}");
        }
        assert_eq!(tipo(&com_postagem(oculta(texto("oi")))), TipoExibicao::Oculta);
        assert_eq!(
            tipo(&com_postagem(uma(de(TipoConteudo::Chamada)))),
            TipoExibicao::Chamada
        );
    }

    #[test]
    fn codigo_sozinho_e_codigo_com_texto_em_volta() {
        assert_eq!(tipo(&uma(texto("```js\nconst a = 1\n```"))), TipoExibicao::Codigo);
        assert_eq!(
            tipo(&uma(texto("  ```js\nconst a = 1\n```\n"))),
            TipoExibicao::Codigo,
            "os espaços em volta não contam"
        );
        assert_eq!(
            tipo(&uma(texto("veja:\n```js\nconst a = 1\n```"))),
            TipoExibicao::Padrao
        );
    }

    #[test]
    fn so_emojis() {
        assert_eq!(tipo(&uma(texto("😀 👍"))), TipoExibicao::Emoji);
        for sim in ["👍🏽", "👨‍👩‍👧", "❤️", "🇧🇷", " 🎉\n🎉 "] {
            assert!(eh_so_emoji(sim), "{sim}");
        }
        // Só o seletor de variação e o ZWJ, sem emoji nenhum: não é a bolha grande.
        for nao in ["oi 😀", "123", "   ", "", "#", "1️⃣", "\u{FE0F}\u{200D}"] {
            assert!(!eh_so_emoji(nao), "{nao:?}");
        }
        // Com citação, não é a bolha grande.
        assert_eq!(
            tipo(&citando(uma(texto("😀")), vec![texto("oi")])),
            TipoExibicao::ComReferencia
        );
    }

    #[test]
    fn texto_curto_ate_60_61_ou_quebra_de_linha_e_padrao_imagem_com_texto_e_padrao() {
        assert_eq!(tipo(&uma(texto(&"a".repeat(60)))), TipoExibicao::TextoCurto);
        assert_eq!(tipo(&uma(texto(&"a".repeat(61)))), TipoExibicao::Padrao);
        assert_eq!(tipo(&uma(texto("oi\ntudo bem?"))), TipoExibicao::Padrao);
        assert_eq!(
            tipo(&mensagem(vec![
                de(TipoConteudo::Imagem),
                conteudo(TipoConteudo::Texto, "legenda", 2)
            ])),
            TipoExibicao::Padrao
        );
        // O limite conta como o `length` do JavaScript: o 𝔸 (fora do plano básico) vale 2.
        assert_eq!(tipo(&uma(texto(&"𝔸".repeat(30)))), TipoExibicao::TextoCurto);
        assert_eq!(tipo(&uma(texto(&"𝔸".repeat(31)))), TipoExibicao::Padrao);
        // Sem conteúdo, ou um tipo desconhecido sozinho: o padrão.
        assert_eq!(tipo(&mensagem(Vec::new())), TipoExibicao::Padrao);
        assert_eq!(tipo(&uma(de(TipoConteudo::Desconhecido))), TipoExibicao::Padrao);
    }

    #[test]
    fn a_duracao_em_minutos_e_segundos_como_o_web() {
        assert_eq!(formatar_duracao(Some(0)), "00:00");
        assert_eq!(formatar_duracao(Some(65)), "01:05");
        assert_eq!(formatar_duracao(Some(125)), "02:05");
        // Os minutos passam de 59 (sem as horas), e a negativa conta como zero.
        assert_eq!(formatar_duracao(Some(3_725)), "62:05");
        assert_eq!(formatar_duracao(Some(-3)), "00:00");
        assert_eq!(formatar_duracao(None), "--:--");
    }

    /// Os arranjos de uma lista `(remetente, instante)` com as datas no `fuso` (K `ChatTest`
    /// `montarItensChat`).
    fn arranjos(lista: &[(i64, OffsetDateTime)], fuso: UtcOffset, grupo: bool) -> Vec<ArranjoDaLinha> {
        let dias: Vec<(i64, Date)> = lista.iter().map(|(r, m)| (*r, m.to_offset(fuso).date())).collect();
        dias.iter()
            .enumerate()
            .map(|(i, atual)| arranjar_a_linha(i.checked_sub(1).map(|a| dias[a]), *atual, 7, grupo))
            .collect()
    }

    #[test]
    fn o_separador_vem_na_primeira_de_cada_dia_no_fuso_local() {
        // 23:30 e 02:30 do UTC: em Brasília (-3), o mesmo dia 12; no UTC, os dias 12 e 13.
        let lista = [
            (8, datetime!(2026-11-12 13:00 UTC)),
            (8, datetime!(2026-11-12 23:30 UTC)),
            (8, datetime!(2026-11-13 02:30 UTC)),
            (8, datetime!(2026-11-13 03:30 UTC)),
        ];
        let dias = |fuso| arranjos(&lista, fuso, false).iter().map(|a| a.dia).collect::<Vec<_>>();
        assert_eq!(
            dias(offset!(-3)),
            [Some(date!(2026 - 11 - 12)), None, None, Some(date!(2026 - 11 - 13))]
        );
        assert_eq!(
            dias(UtcOffset::UTC),
            [Some(date!(2026 - 11 - 12)), None, Some(date!(2026 - 11 - 13)), None]
        );
        // Do outro lado do UTC (+9), as 23:30 já são do dia 13.
        assert_eq!(
            dias(offset!(+9)),
            [Some(date!(2026 - 11 - 12)), Some(date!(2026 - 11 - 13)), None, None]
        );
    }

    #[test]
    fn o_nome_so_nas_dos_outros_no_grupo_quando_o_remetente_muda() {
        let dia = |h: u8| datetime!(2026-11-12 00:00 UTC).replace_hour(h).unwrap_or(AGORA);
        let lista = [
            (8, dia(10)),                         // Bruno: o primeiro do dia
            (8, dia(11)),                         // Bruno de novo
            (7, dia(12)),                         // eu
            (8, dia(13)),                         // Bruno depois de mim
            (9, dia(14)),                         // Caio
            (9, datetime!(2026-11-13 10:00 UTC)), // Caio, no dia seguinte
        ];
        let grupo = arranjos(&lista, UtcOffset::UTC, true);
        let nomes: Vec<_> = grupo.iter().map(|a| a.remetente).collect();
        assert_eq!(nomes, [true, false, false, true, true, true]);
        // O espaço a mais quando muda, no mesmo dia; o dia novo recomeça (como o web).
        let mudou: Vec<_> = grupo.iter().map(|a| a.mudou_remetente).collect();
        assert_eq!(mudou, [false, false, true, true, true, false]);
        // Na direta, nunca o nome; o espaço continua.
        let direta = arranjos(&lista, UtcOffset::UTC, false);
        assert!(direta.iter().all(|a| !a.remetente));
        assert_eq!(direta.iter().map(|a| a.mudou_remetente).collect::<Vec<_>>(), mudou);
    }

    #[test]
    fn hoje_ontem_e_a_data_pela_data_de_hoje() {
        let hoje = date!(2026 - 11 - 13);
        assert_eq!(rotulo_dia(hoje, hoje), RotuloDia::Hoje);
        assert_eq!(rotulo_dia(date!(2026 - 11 - 12), hoje), RotuloDia::Ontem);
        assert_eq!(
            rotulo_dia(date!(2026 - 11 - 11), hoje),
            RotuloDia::Data(date!(2026 - 11 - 11))
        );
        // A virada do ano e a do mês.
        assert_eq!(
            rotulo_dia(date!(2026 - 12 - 31), date!(2027 - 01 - 01)),
            RotuloDia::Ontem
        );
        assert_eq!(
            rotulo_dia(date!(2026 - 10 - 31), date!(2026 - 11 - 01)),
            RotuloDia::Ontem
        );
        // Um dia depois de hoje (o relógio de quem mandou adiantado) é a data.
        assert_eq!(
            rotulo_dia(date!(2026 - 11 - 14), hoje),
            RotuloDia::Data(date!(2026 - 11 - 14))
        );
    }

    #[test]
    fn a_data_e_a_hora_no_formato_do_pt_br() {
        // Uma semana inteira, de domingo a sábado.
        let semana: Vec<_> = (8..=14)
            .map(|d| formatar_dia(date!(2026 - 11 - 01).replace_day(d).unwrap_or(date!(2026 - 11 - 01))))
            .collect();
        assert_eq!(
            semana,
            [
                "dom., 08/11/2026",
                "seg., 09/11/2026",
                "ter., 10/11/2026",
                "qua., 11/11/2026",
                "qui., 12/11/2026",
                "sex., 13/11/2026",
                "sáb., 14/11/2026",
            ]
        );
        assert_eq!(formatar_dia(date!(2026 - 10 - 05)), "seg., 05/10/2026");
        // A hora no fuso, com dois dígitos; a virada do dia não muda a conta.
        let momento = datetime!(2026-11-13 02:05 UTC);
        assert_eq!(hora_no_fuso(momento, offset!(-3)), "23:05");
        assert_eq!(hora_no_fuso(momento, UtcOffset::UTC), "02:05");
        assert_eq!(hora_no_fuso(momento, offset!(+5:30)), "07:35");
    }

    /// Os casos do Kotlin (`ChatTest.kt`) e a ordem entre os campos.
    #[test]
    fn o_status_de_entrega_na_ordem_do_kotlin() {
        let com = |id: i64, recebida: bool, visualizada: bool| Mensagem {
            id,
            recebida,
            visualizada,
            ..uma(texto("a"))
        };
        assert_eq!(status_entrega(&com(1, false, false)), StatusEntrega::Enviada);
        assert_eq!(status_entrega(&com(1, true, false)), StatusEntrega::Entregue);
        assert_eq!(status_entrega(&com(1, true, true)), StatusEntrega::Lida);
        // A vista vence a recebida.
        assert_eq!(status_entrega(&com(1, false, true)), StatusEntrega::Lida);
        // A otimista: pelo id negativo ou pelo `enviando`, antes do que o servidor diria.
        assert_eq!(status_entrega(&com(-3, true, true)), StatusEntrega::Enviando);
        let saindo = Mensagem {
            enviando: true,
            ..com(5, true, true)
        };
        assert_eq!(status_entrega(&saindo), StatusEntrega::Enviando);
        // A que falhou vence todas.
        let falhou = Mensagem {
            falhou: true,
            enviando: true,
            ..com(-3, false, false)
        };
        assert_eq!(status_entrega(&falhou), StatusEntrega::Falhou);
    }

    #[test]
    fn o_resumo_da_citacao_e_o_texto_o_tipo_ou_a_oculta() {
        // K `ChatTest.kt`: a menção vira `@Nome`; a oculta não mostra o conteúdo; sem texto, o tipo.
        let resumo = |conteudos: Vec<Conteudo>, oculta: bool| {
            let m = citando(mensagem(vec![texto("ok")]), conteudos);
            let mut citada = *m.referencia.and_then(|r| r.mensagem).expect("a citada");
            if oculta {
                citada.excluida_em = Some(AGORA);
            }
            resumo_da_citacao(&citada)
        };
        assert_eq!(
            resumo(vec![texto("oi @[Ana](7)")], false),
            ResumoCitacao::Texto("oi @Ana".into())
        );
        assert_eq!(resumo(vec![texto("oi")], true), ResumoCitacao::Oculta);
        assert_eq!(
            resumo(vec![de(TipoConteudo::Imagem)], false),
            ResumoCitacao::Tipo(TipoConteudo::Imagem)
        );
        assert_eq!(
            resumo(vec![de(TipoConteudo::GravacaoAudio)], false),
            ResumoCitacao::Tipo(TipoConteudo::GravacaoAudio)
        );
        assert_eq!(
            resumo(vec![de(TipoConteudo::Arquivo)], false),
            ResumoCitacao::Tipo(TipoConteudo::Arquivo)
        );
        // O texto vem antes do anexo, mesmo depois dele; o texto vazio não conta.
        let foto_e_texto = vec![de(TipoConteudo::Imagem), conteudo(TipoConteudo::Texto, "a foto", 2)];
        assert_eq!(resumo(foto_e_texto, false), ResumoCitacao::Texto("a foto".into()));
        let vazio_e_audio = vec![texto(""), conteudo(TipoConteudo::Audio, "", 2)];
        assert_eq!(resumo(vazio_e_audio, false), ResumoCitacao::Tipo(TipoConteudo::Audio));
        // A ordem do web: a imagem antes da gravação, a gravação antes do áudio.
        let tudo = vec![
            conteudo(TipoConteudo::Audio, "", 1),
            conteudo(TipoConteudo::GravacaoAudio, "", 2),
            conteudo(TipoConteudo::Imagem, "", 3),
        ];
        assert_eq!(resumo(tudo, false), ResumoCitacao::Tipo(TipoConteudo::Imagem));
        assert_eq!(resumo(Vec::new(), false), ResumoCitacao::Tipo(TipoConteudo::Arquivo));
    }
}
