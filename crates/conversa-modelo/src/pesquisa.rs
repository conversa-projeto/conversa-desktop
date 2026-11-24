//! As regras puras da pesquisa nas mensagens (TODO 8.6, FC-524, PES-01; W `partesDoTrecho`,
//! `quandoFoi` e `resultadosBusca` do `components/ChatHeader.vue`; K `core/model` `Pesquisa.kt`):
//! o trecho de cada resultado, com o termo perto do começo, e o "quando" dele. Os textos fixos
//! ("Você", "no chat da ligação", a contagem) ficam no catálogo do app.
//!
//! O servidor acha o termo sem diferenciar maiúsculas **nem acentos** (`unaccent ilike`, doc 01
//! §10.11); o web procura o lugar do termo no trecho só sem as maiúsculas (`toLowerCase`), e o
//! "reuniao" de uma mensagem com "reunião" não acha o lugar. Aqui o lugar vem sem os dois, como o
//! servidor e como o destaque do `Label` do Aylis (o `highlight`, que também ignora os acentos).

use icu_normalizer::DecomposingNormalizerBorrowed;
use icu_properties::CodePointMapData;
use icu_properties::props::GeneralCategory;
use time::{OffsetDateTime, UtcOffset};

use crate::mensagem::{Mensagem, TipoConteudo};
use crate::texto::resumir_texto;

/// Quantos caracteres antes do termo o trecho começa (W `ESPACO_ANTES_DO_TERMO`): o termo aparece
/// mesmo numa mensagem comprida, com um pouco do que vem antes dele.
pub const ANTES_DO_TERMO: usize = 30;

/// O texto da mensagem para a linha do resultado (W `partesDoTrecho`; K `textoParaPesquisa`): o
/// primeiro conteúdo de texto numa linha só, com a menção como `@Nome` e o bloco de código como
/// "Código". `None` se ela não tem texto (a tela mostra o tipo, como o resumo da citação). O
/// servidor só pesquisa o texto (tipo 1): na prática, todo resultado tem.
pub fn texto_para_pesquisa(mensagem: &Mensagem) -> Option<String> {
    mensagem
        .conteudos
        .iter()
        .find(|c| c.tipo == TipoConteudo::Texto && !c.conteudo.trim().is_empty())
        .map(|c| resumir_texto(&c.conteudo))
        .filter(|t| !t.is_empty())
}

/// Onde o `termo` (sem os espaços das pontas) começa no `texto`, em caracteres, sem diferenciar
/// maiúsculas nem acentos. `None` sem o termo ou com o termo em branco.
pub fn posicao_do_termo(texto: &str, termo: &str) -> Option<usize> {
    let termo: Vec<char> = dobrar(termo.trim()).into_iter().map(|(c, _)| c).collect();
    if termo.is_empty() {
        return None;
    }
    let dobrado = dobrar(texto);
    dobrado
        .windows(termo.len())
        .find(|janela| janela.iter().map(|(c, _)| *c).eq(termo.iter().copied()))
        .and_then(|janela| janela.first())
        .map(|(_, origem)| *origem)
}

/// O trecho da linha do resultado (W `partesDoTrecho`): o `texto` a partir de
/// [`ANTES_DO_TERMO`] caracteres antes do `termo`, com "…" quando corta o começo. O termo perto do
/// começo (ou ausente) deixa o texto inteiro. O fim fica para a tela (a linha corta com "…").
pub fn trecho_com_termo(texto: &str, termo: &str) -> String {
    match posicao_do_termo(texto, termo) {
        Some(posicao) if posicao > ANTES_DO_TERMO => {
            let resto: String = texto.chars().skip(posicao - ANTES_DO_TERMO).collect();
            format!("…{resto}")
        }
        _ => texto.to_owned(),
    }
}

/// Quando foi a mensagem, na linha do resultado (W `quandoFoi`): hoje, só a hora `HH:MM`; outro
/// dia, `dd/MM HH:MM`, com o ano de dois dígitos (`dd/MM/aa HH:MM`) se for de outro ano. O dia e
/// a hora no fuso local (`fuso`: o do momento; o `conversa_registro::fuso_local` na tela).
pub fn quando_foi(
    momento: OffsetDateTime,
    agora: OffsetDateTime,
    fuso: impl Fn(OffsetDateTime) -> UtcOffset,
) -> String {
    let local = momento.to_offset(fuso(momento));
    let hoje = agora.to_offset(fuso(agora)).date();
    let hora = format!("{:02}:{:02}", local.hour(), local.minute());
    if local.date() == hoje {
        return hora;
    }
    let dia = format!("{:02}/{:02}", local.day(), u8::from(local.month()));
    if local.year() == hoje.year() {
        format!("{dia} {hora}")
    } else {
        format!("{dia}/{:02} {hora}", local.year().rem_euclid(100))
    }
}

/// O texto sem maiúsculas e sem acentos, caractere a caractere, com o lugar (em caracteres) de
/// onde cada um veio no original: a NFD de cada caractere, sem as marcas que não ocupam lugar (a
/// categoria Mn: o acento, o til, a cedilha), em minúsculas, como o `normalizar_busca` da lista.
fn dobrar(texto: &str) -> Vec<(char, usize)> {
    let categoria = CodePointMapData::<GeneralCategory>::new();
    let nfd = DecomposingNormalizerBorrowed::new_nfd();
    let mut saida = Vec::with_capacity(texto.len());
    let mut um = [0u8; 4];
    for (origem, c) in texto.chars().enumerate() {
        for d in nfd.normalize(c.encode_utf8(&mut um)).chars() {
            if categoria.get(d) == GeneralCategory::NonspacingMark {
                continue;
            }
            saida.extend(d.to_lowercase().map(|m| (m, origem)));
        }
    }
    saida
}

#[cfg(test)]
mod testes {
    use time::macros::{datetime, offset};

    use super::*;
    use crate::mensagem::{Conteudo, StatusTranscricao};

    fn conteudo(tipo: TipoConteudo, texto: &str) -> Conteudo {
        Conteudo {
            id: Some(1),
            ordem: 1,
            tipo,
            conteudo: texto.to_owned(),
            nome: String::new(),
            extensao: String::new(),
            transcricao_status: StatusTranscricao::de(0),
            transcricao: String::new(),
            chat_chamada_id: None,
            duracao: None,
            intensidade: None,
        }
    }

    fn mensagem(conteudos: Vec<Conteudo>) -> Mensagem {
        Mensagem {
            id: 10,
            remetente_id: 8,
            remetente: "Bruno".into(),
            conversa_id: 42,
            inserida: datetime!(2026-11-24 12:00 UTC),
            visivel_em: None,
            excluida_em: None,
            referencia: None,
            recebida: true,
            visualizada: true,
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

    #[test]
    fn o_lugar_do_termo_ignora_maiusculas_e_acentos() {
        assert_eq!(posicao_do_termo("Amanhã tem REUNIÃO às 10", "reuniao"), Some(11));
        assert_eq!(posicao_do_termo("Amanhã tem reunião", "  Amanha "), Some(0));
        assert_eq!(posicao_do_termo("Conceição", "ÇÃO"), Some(6));
        assert_eq!(posicao_do_termo("nada aqui", "reunião"), None);
        assert_eq!(posicao_do_termo("qualquer", "   "), None, "o termo em branco não acha");
        assert_eq!(posicao_do_termo("", "a"), None);
    }

    #[test]
    fn o_trecho_comeca_30_caracteres_antes_do_termo() {
        let antes = "a".repeat(40);
        let texto = format!("{antes} o termo está aqui");
        let trecho = trecho_com_termo(&texto, "TERMO");
        // O termo está no caractere 43; o trecho começa 30 antes, no 13.
        assert_eq!(trecho, format!("…{}", &texto[13..]));
        assert!(trecho.starts_with('…'));
        assert_eq!(trecho.chars().skip(1).position(|c| c == 't'), Some(ANTES_DO_TERMO));
    }

    #[test]
    fn o_termo_perto_do_comeco_ou_ausente_deixa_o_texto_inteiro() {
        let perto = format!("{} termo", "b".repeat(29));
        assert_eq!(trecho_com_termo(&perto, "termo"), perto, "no 30: não corta");
        let no_limite = format!("{} termo", "b".repeat(30));
        assert!(trecho_com_termo(&no_limite, "termo").starts_with('…'), "no 31: corta");
        assert_eq!(trecho_com_termo("sem nada", "termo"), "sem nada");
    }

    #[test]
    fn o_trecho_conta_caracteres_e_nao_bytes() {
        let texto = format!("{} reunião de áudio", "ã".repeat(35));
        let trecho = trecho_com_termo(&texto, "reuniao");
        assert_eq!(trecho, format!("…{} reunião de áudio", "ã".repeat(29)));
    }

    #[test]
    fn o_texto_do_resultado_e_o_primeiro_texto_numa_linha() {
        let m = mensagem(vec![
            conteudo(TipoConteudo::Imagem, "abc"),
            conteudo(TipoConteudo::Texto, "Oi @[Ana Souza](7),\n\n  tudo   bem?"),
        ]);
        assert_eq!(texto_para_pesquisa(&m).as_deref(), Some("Oi @Ana Souza, tudo bem?"));
        let sem_texto = mensagem(vec![
            conteudo(TipoConteudo::Imagem, "abc"),
            conteudo(TipoConteudo::Texto, "  "),
        ]);
        assert_eq!(texto_para_pesquisa(&sem_texto), None);
    }

    #[test]
    fn quando_foi_mostra_a_hora_hoje_e_a_data_nos_outros_dias() {
        let fuso = |_: OffsetDateTime| offset!(-3);
        let agora = datetime!(2026-11-24 18:00 UTC);
        assert_eq!(
            quando_foi(datetime!(2026-11-24 13:05 UTC), agora, fuso),
            "10:05",
            "hoje"
        );
        // 02:30 UTC do dia 24 ainda é dia 23 em Brasília.
        assert_eq!(quando_foi(datetime!(2026-11-24 02:30 UTC), agora, fuso), "23/11 23:30");
        assert_eq!(
            quando_foi(datetime!(2025-12-31 15:00 UTC), agora, fuso),
            "31/12/25 12:00",
            "outro ano"
        );
        assert_eq!(
            quando_foi(datetime!(2009-01-02 15:00 UTC), agora, fuso),
            "02/01/09 12:00"
        );
    }
}
