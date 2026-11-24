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
//! bloco da mensagem citada mostra: o texto resumido, o tipo do anexo ou "Mensagem oculta". A
//! citação recursiva (TODO 7.7 e 7.25) diz os níveis, até 5, e o que cada um mostra, sem repetir
//! o que a encaminhada copiou do nível de baixo ([`niveis_da_citacao`]).

use icu_properties::CodePointSetData;
use icu_properties::props::{EmojiPresentation, ExtendedPictographic};
use time::{Date, OffsetDateTime, UtcOffset, Weekday};

use crate::mensagem::{Conteudo, Mensagem, MensagemResumida, ReferenciaMensagem, TipoConteudo, TipoReferencia};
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

/// O resumo da `mensagem` inteira, como o da citação (W `resumoMensagem`): a linha do resultado
/// da pesquisa sem texto (8.6) diz o tipo do primeiro anexo.
pub fn resumo_da_mensagem(mensagem: &Mensagem) -> ResumoCitacao {
    resumo_dos_conteudos(&mensagem.conteudos, mensagem.oculta())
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

/// Até onde a citação aninhada é desenhada (TODO 7.7, MSG-19; K `MAXIMO_NIVEIS_CITACAO`): o
/// servidor manda a cadeia até 5 níveis, e o web para no mesmo ponto (`profundidade < 5`).
pub const MAXIMO_NIVEIS_CITACAO: usize = 5;

/// O que vai no bloco da citação e o que fica embaixo, como conteúdo da própria mensagem (TODO
/// 7.7, MSG-19; K `ConteudosComCitacao`).
#[derive(Debug, Clone, PartialEq)]
pub struct ConteudosComCitacao {
    pub da_citacao: Vec<Conteudo>,
    pub proprios: Vec<Conteudo>,
}

/// Os conteúdos da `mensagem` separados (W `BolhaReferencia.vue`, o `conteudosRef` e o
/// `conteudosProprios`; K `separarConteudosDaCitacao`): a citação mostra os da citada; na
/// encaminhada, se a citada veio sem conteúdo, os próprios vão para a citação, e cada conteúdo
/// próprio igual (o tipo e o conteúdo) a um da citação não se repete embaixo: fica só o que foi
/// acrescentado. Sem a citada, tudo é próprio.
pub fn separar_conteudos_da_citacao(mensagem: &Mensagem) -> ConteudosComCitacao {
    let Some((tipo, citada)) = mensagem
        .referencia
        .as_ref()
        .and_then(|r| Some((r.tipo, r.mensagem.as_deref().filter(|m| m.id > 0)?)))
    else {
        return ConteudosComCitacao {
            da_citacao: Vec::new(),
            proprios: mensagem.conteudos.clone(),
        };
    };
    if tipo != TipoReferencia::Encaminhamento {
        return ConteudosComCitacao {
            da_citacao: citada.conteudos.clone(),
            proprios: mensagem.conteudos.clone(),
        };
    }
    let da_citacao = if citada.conteudos.is_empty() {
        mensagem.conteudos.clone()
    } else {
        citada.conteudos.clone()
    };
    let proprios = sem_as_copias(&mensagem.conteudos, &da_citacao);
    ConteudosComCitacao { da_citacao, proprios }
}

/// Os `conteudos` sem as cópias da citação de baixo (W `semCopiasDaReferencia`, 🆕 `7322e83`; K
/// `semCopiasDaReferencia`): a encaminhada leva uma cópia dos conteúdos da original, que já
/// aparecem na citação logo abaixo; some uma cópia por conteúdo igual (o tipo e o conteúdo), na
/// mesma quantidade, e fica só o acrescentado. A resposta não copia nada: tudo fica.
pub fn sem_copias_da_referencia(conteudos: &[Conteudo], referencia: Option<&ReferenciaMensagem>) -> Vec<Conteudo> {
    match referencia {
        Some(ReferenciaMensagem {
            tipo: TipoReferencia::Encaminhamento,
            mensagem: Some(citada),
        }) => sem_as_copias(conteudos, &citada.conteudos),
        _ => conteudos.to_vec(),
    }
}

/// Os `conteudos` menos uma cópia de cada um dos `ja_exibidos` (o tipo e o conteúdo iguais).
fn sem_as_copias(conteudos: &[Conteudo], ja_exibidos: &[Conteudo]) -> Vec<Conteudo> {
    let mut restantes: Vec<(TipoConteudo, &str)> = ja_exibidos.iter().map(|c| (c.tipo, c.conteudo.as_str())).collect();
    conteudos
        .iter()
        .filter(|c| {
            match restantes
                .iter()
                .position(|&(tipo, conteudo)| tipo == c.tipo && conteudo == c.conteudo)
            {
                Some(indice) => {
                    restantes.remove(indice);
                    false
                }
                None => true,
            }
        })
        .cloned()
        .collect()
}

/// Um nível da citação na bolha (TODO 7.7 e 7.25, MSG-19; W `BolhaReferencia.vue` e
/// `ReferenciaRecursiva.vue`; K `BlocoCitacao`): de quem é a citada, se ela está oculta e o que o
/// bloco mostra dela. O nível de baixo, quando há, fica dentro deste, entre o título e os
/// conteúdos.
#[derive(Debug, Clone, PartialEq)]
pub struct NivelDaCitacao {
    pub tipo: TipoReferencia,
    pub id: i64,
    pub conversa_id: i64,
    pub remetente: String,
    pub inserida: Option<OffsetDateTime>,
    /// A citada foi ocultada pelo autor: "Mensagem oculta", sem o conteúdo nem o nível de baixo.
    pub oculta: bool,
    /// O que o bloco mostra: os conteúdos da citada, sem as cópias do nível de baixo (7.25).
    pub conteudos: Vec<Conteudo>,
}

/// Os níveis da citação da `mensagem`, de cima (a citada por ela) para baixo, até
/// [`MAXIMO_NIVEIS_CITACAO`] (vazio sem a citada). A cadeia para na oculta (o web não mostra nada
/// dela) e na citada que não existe mais. Em cada nível com o de baixo à mostra, a cópia que a
/// encaminhada leva dele não se repete ([`sem_copias_da_referencia`]); no primeiro, quando a
/// encaminhada veio sem conteúdo e o bloco mostra os próprios, eles ficam inteiros (W
/// `conteudosRefExibidos`; K `conteudos == citada.conteudos`). A citada com o id ≤ 0 (a marca do
/// id local, que o servidor não manda; o mapeador já a deixa de fora) também para a cadeia: o
/// `local:` só abre pela minha otimista, nunca por uma citação.
pub fn niveis_da_citacao(mensagem: &Mensagem) -> Vec<NivelDaCitacao> {
    let mut niveis = Vec::new();
    let Some(referencia) = mensagem.referencia.as_ref() else {
        return niveis;
    };
    let mut atual = referencia.mensagem.as_deref().filter(|c| c.id > 0).map(|citada| {
        let da_citacao = separar_conteudos_da_citacao(mensagem).da_citacao;
        let sao_os_da_citada = da_citacao == citada.conteudos;
        (referencia.tipo, citada, da_citacao, sao_os_da_citada)
    });
    while let Some((tipo, citada, conteudos, sao_os_da_citada)) = atual.take() {
        let oculta = citada.oculta();
        let de_baixo = citada.referencia.as_ref().filter(|r| {
            !oculta && r.mensagem.as_ref().is_some_and(|m| m.id > 0) && niveis.len() + 1 < MAXIMO_NIVEIS_CITACAO
        });
        let conteudos = if oculta {
            Vec::new()
        } else if de_baixo.is_some() && sao_os_da_citada {
            sem_copias_da_referencia(&conteudos, de_baixo)
        } else {
            conteudos
        };
        niveis.push(NivelDaCitacao {
            tipo,
            id: citada.id,
            conversa_id: citada.conversa_id,
            remetente: citada.remetente.clone(),
            inserida: citada.inserida,
            oculta,
            conteudos,
        });
        atual = de_baixo.and_then(|r| {
            let abaixo = r.mensagem.as_deref()?;
            Some((r.tipo, abaixo, abaixo.conteudos.clone(), true))
        });
    }
    niveis
}

#[cfg(test)]
mod testes {
    use time::macros::{date, datetime, offset};

    use super::*;
    use crate::mensagem::{Conteudo, MensagemResumida, Postagem, StatusTranscricao};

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

    // --- A citação recursiva (7.7 e 7.25): os testes do `ChatTest.kt` e os níveis. ---

    fn resumida(
        id: i64,
        remetente: &str,
        conteudos: Vec<Conteudo>,
        referencia: Option<ReferenciaMensagem>,
    ) -> MensagemResumida {
        MensagemResumida {
            id,
            conversa_id: 7,
            remetente: remetente.into(),
            inserida: Some(AGORA),
            excluida_em: None,
            conteudos,
            referencia,
        }
    }

    fn encaminhando(conteudos: Vec<Conteudo>) -> ReferenciaMensagem {
        ReferenciaMensagem {
            tipo: TipoReferencia::Encaminhamento,
            mensagem: Some(Box::new(resumida(9, "Ana", conteudos, None))),
        }
    }

    fn com(m: Mensagem, referencia: ReferenciaMensagem) -> Mensagem {
        Mensagem {
            referencia: Some(referencia),
            ..m
        }
    }

    fn textos(conteudos: &[Conteudo]) -> Vec<&str> {
        conteudos.iter().map(|c| c.conteudo.as_str()).collect()
    }

    #[test]
    fn resposta_a_citacao_mostra_a_citada_e_embaixo_vai_tudo_o_que_e_meu() {
        let m = citando(mensagem(vec![texto("sim")]), vec![texto("vamos?")]);
        let separados = separar_conteudos_da_citacao(&m);
        assert_eq!(textos(&separados.da_citacao), ["vamos?"]);
        assert_eq!(textos(&separados.proprios), ["sim"]);
    }

    #[test]
    fn encaminhada_nao_repete_embaixo_o_que_ja_esta_na_citacao_so_o_acrescentado() {
        let foto = conteudo(TipoConteudo::Imagem, "img-1", 1);
        let legenda = conteudo(TipoConteudo::Texto, "olha", 2);
        let comentario = conteudo(TipoConteudo::Texto, "que tal?", 3);
        let m = com(
            mensagem(vec![foto.clone(), legenda.clone(), comentario]),
            encaminhando(vec![foto, legenda]),
        );
        let separados = separar_conteudos_da_citacao(&m);
        assert_eq!(textos(&separados.da_citacao), ["img-1", "olha"]);
        assert_eq!(textos(&separados.proprios), ["que tal?"]);
    }

    #[test]
    fn encaminhada_de_encaminhada_na_citacao_a_copia_da_citacao_de_baixo_nao_se_repete() {
        let foto = conteudo(TipoConteudo::Imagem, "img-1", 1);
        let nota = conteudo(TipoConteudo::Texto, "veja", 2);
        // A de baixo (a original) tem a foto; a do meio a encaminhou e acrescentou "veja".
        let original = ReferenciaMensagem {
            tipo: TipoReferencia::Encaminhamento,
            mensagem: Some(Box::new(resumida(1, "Bia", vec![foto.clone()], None))),
        };
        assert_eq!(
            textos(&sem_copias_da_referencia(&[foto.clone(), nota], Some(&original))),
            ["veja"]
        );
        // Duas cópias iguais: só uma sai por conteúdo da citação.
        assert_eq!(
            textos(&sem_copias_da_referencia(
                &[foto.clone(), foto.clone()],
                Some(&original)
            )),
            ["img-1"]
        );
        // O mesmo conteúdo com outro tipo não é cópia.
        let mesmo_texto = conteudo(TipoConteudo::Texto, "img-1", 1);
        assert_eq!(sem_copias_da_referencia(&[mesmo_texto], Some(&original)).len(), 1);
        // Resposta não copia nada: tudo fica; sem referência também.
        let resposta = ReferenciaMensagem {
            tipo: TipoReferencia::Resposta,
            ..original
        };
        assert_eq!(
            sem_copias_da_referencia(std::slice::from_ref(&foto), Some(&resposta)).len(),
            1
        );
        assert_eq!(sem_copias_da_referencia(&[foto], None).len(), 1);
    }

    #[test]
    fn encaminhada_com_a_citada_sem_conteudo_usa_os_proprios_na_citacao() {
        let m = com(mensagem(vec![texto("repasse")]), encaminhando(Vec::new()));
        let separados = separar_conteudos_da_citacao(&m);
        assert_eq!(textos(&separados.da_citacao), ["repasse"]);
        assert!(separados.proprios.is_empty());
    }

    #[test]
    fn sem_citacao_tudo_e_proprio() {
        let separados = separar_conteudos_da_citacao(&mensagem(vec![texto("oi")]));
        assert!(separados.da_citacao.is_empty());
        assert_eq!(textos(&separados.proprios), ["oi"]);
        // A citada que não existe mais também: nada vai para a citação.
        let sumiu = com(
            mensagem(vec![texto("oi")]),
            ReferenciaMensagem {
                tipo: TipoReferencia::Encaminhamento,
                mensagem: None,
            },
        );
        assert_eq!(textos(&separar_conteudos_da_citacao(&sumiu).proprios), ["oi"]);
        assert!(niveis_da_citacao(&sumiu).is_empty());
    }

    /// Uma cadeia de `n` respostas: a do nível 1 é a 101, que cita a 102, e assim por diante.
    fn cadeia(n: i64) -> Option<ReferenciaMensagem> {
        (1..=n).rev().fold(None, |abaixo, i| {
            Some(ReferenciaMensagem {
                tipo: TipoReferencia::Resposta,
                mensagem: Some(Box::new(resumida(
                    100 + i,
                    "Ana",
                    vec![texto(&format!("nível {i}"))],
                    abaixo,
                ))),
            })
        })
    }

    #[test]
    fn a_citacao_vai_ate_5_niveis_de_cima_para_baixo() {
        let dois = Mensagem {
            referencia: cadeia(2),
            ..mensagem(vec![texto("oi")])
        };
        let niveis = niveis_da_citacao(&dois);
        assert_eq!(niveis.iter().map(|n| n.id).collect::<Vec<_>>(), [101, 102]);
        assert_eq!(textos(&niveis[1].conteudos), ["nível 2"]);
        assert!(niveis_da_citacao(&mensagem(vec![texto("oi")])).is_empty());
        // O servidor manda até 5; com mais, o 6º não aparece.
        for (n, esperados) in [(5, 5), (6, 5), (8, 5)] {
            let m = Mensagem {
                referencia: cadeia(n),
                ..mensagem(vec![texto("oi")])
            };
            let niveis = niveis_da_citacao(&m);
            assert_eq!(niveis.len(), esperados, "a cadeia de {n}");
            assert_eq!(textos(&niveis[4].conteudos), ["nível 5"], "a cadeia de {n}");
        }
    }

    #[test]
    fn a_citada_oculta_mostra_so_a_marca_sem_o_conteudo_nem_o_nivel_de_baixo() {
        let mut referencia = cadeia(3).expect("a cadeia");
        let do_meio = referencia
            .mensagem
            .as_mut()
            .and_then(|m| m.referencia.as_mut())
            .and_then(|r| r.mensagem.as_mut())
            .expect("o nível 2");
        do_meio.excluida_em = Some(AGORA);
        let m = Mensagem {
            referencia: Some(referencia),
            ..mensagem(vec![texto("oi")])
        };
        let niveis = niveis_da_citacao(&m);
        assert_eq!(niveis.len(), 2, "o nível 3 fica de fora: está abaixo da oculta");
        assert!(!niveis[0].oculta && niveis[1].oculta);
        assert!(niveis[1].conteudos.is_empty(), "a oculta não mostra o conteúdo");
        assert_eq!(textos(&niveis[0].conteudos), ["nível 1"]);
    }

    #[test]
    fn na_citacao_aninhada_a_encaminhada_nao_repete_o_que_o_nivel_de_baixo_mostra() {
        // A original da Bia (a foto e a legenda), encaminhada pelo Bruno com um comentário, e essa
        // encaminhada de novo para mim: o nível 1 é a do Bruno, o 2 é a da Bia.
        let foto = conteudo(TipoConteudo::Imagem, "img-1", 1);
        let legenda = conteudo(TipoConteudo::Texto, "olha", 2);
        let comentario = conteudo(TipoConteudo::Texto, "repassando", 3);
        let original = resumida(1, "Bia", vec![foto.clone(), legenda.clone()], None);
        let do_bruno = resumida(
            2,
            "Bruno",
            vec![foto.clone(), legenda.clone(), comentario.clone()],
            Some(ReferenciaMensagem {
                tipo: TipoReferencia::Encaminhamento,
                mensagem: Some(Box::new(original)),
            }),
        );
        let m = com(
            mensagem(vec![foto, legenda, comentario]),
            ReferenciaMensagem {
                tipo: TipoReferencia::Encaminhamento,
                mensagem: Some(Box::new(do_bruno)),
            },
        );
        let niveis = niveis_da_citacao(&m);
        assert_eq!(
            niveis
                .iter()
                .map(|n| (n.tipo, n.remetente.as_str()))
                .collect::<Vec<_>>(),
            [
                (TipoReferencia::Encaminhamento, "Bruno"),
                (TipoReferencia::Encaminhamento, "Bia")
            ]
        );
        assert_eq!(
            textos(&niveis[0].conteudos),
            ["repassando"],
            "só o que o Bruno acrescentou"
        );
        assert_eq!(textos(&niveis[1].conteudos), ["img-1", "olha"]);
        assert!(
            separar_conteudos_da_citacao(&m).proprios.is_empty(),
            "embaixo, nada repete"
        );
        // Numa resposta à encaminhada do Bruno, o nível 1 também não repete o de baixo.
        let resposta = Mensagem {
            referencia: m.referencia.clone().map(|r| ReferenciaMensagem {
                tipo: TipoReferencia::Resposta,
                ..r
            }),
            ..mensagem(vec![texto("vi!")])
        };
        assert_eq!(textos(&niveis_da_citacao(&resposta)[0].conteudos), ["repassando"]);
    }

    #[test]
    fn a_encaminhada_sem_conteudo_na_citada_mostra_os_proprios_inteiros_no_nivel_1() {
        // W `conteudosRefExibidos`: com os próprios no bloco, a cópia do nível de baixo fica.
        let foto = conteudo(TipoConteudo::Imagem, "img-1", 1);
        let citada = resumida(
            2,
            "Bruno",
            Vec::new(),
            Some(ReferenciaMensagem {
                tipo: TipoReferencia::Encaminhamento,
                mensagem: Some(Box::new(resumida(1, "Bia", vec![foto.clone()], None))),
            }),
        );
        let m = com(
            mensagem(vec![foto]),
            ReferenciaMensagem {
                tipo: TipoReferencia::Encaminhamento,
                mensagem: Some(Box::new(citada)),
            },
        );
        let niveis = niveis_da_citacao(&m);
        assert_eq!(textos(&niveis[0].conteudos), ["img-1"]);
        assert_eq!(textos(&niveis[1].conteudos), ["img-1"]);
    }

    #[test]
    fn a_cadeia_para_na_citada_com_o_id_local_e_ela_nao_separa_nada() {
        // O mapeador já deixa de fora a citada com o id ≤ 0; o modelo confere de novo.
        let local = conteudo(TipoConteudo::Imagem, "local:C:/fotos/praia.jpg", 1);
        let mut referencia = cadeia(3).expect("a cadeia");
        let nivel_2 = referencia
            .mensagem
            .as_mut()
            .and_then(|m| m.referencia.as_mut())
            .and_then(|r| r.mensagem.as_mut())
            .expect("o nível 2");
        nivel_2.id = 0;
        nivel_2.conteudos = vec![local.clone()];
        let m = Mensagem {
            referencia: Some(referencia),
            ..mensagem(vec![texto("oi")])
        };
        assert_eq!(niveis_da_citacao(&m).iter().map(|n| n.id).collect::<Vec<_>>(), [101]);
        for id in [0, -4] {
            let m = com(
                mensagem(vec![local.clone()]),
                ReferenciaMensagem {
                    tipo: TipoReferencia::Encaminhamento,
                    mensagem: Some(Box::new(resumida(id, "Ana", vec![local.clone()], None))),
                },
            );
            assert!(niveis_da_citacao(&m).is_empty(), "o id {id} não vira nível");
            let separados = separar_conteudos_da_citacao(&m);
            assert!(separados.da_citacao.is_empty(), "o id {id}");
            assert_eq!(separados.proprios, m.conteudos, "o id {id}: tudo fica próprio");
        }
    }
}
