//! As regras puras da tela de chat (≈ K `core/model` `Chat.kt`), portadas do web para dar o
//! mesmo resultado.
//!
//! A classificação da bolha (TODO 3.5, MSG-07; W `utils/classificarMensagem.ts`) diz que bolha
//! desenhar, pela prioridade do web: a oculta, a chamada, a postagem, a imagem, a votação, a
//! figurinha, a localização, o código, só emojis, com citação, o texto curto e o padrão.

use icu_properties::CodePointSetData;
use icu_properties::props::{EmojiPresentation, ExtendedPictographic};

use crate::mensagem::{Mensagem, TipoConteudo};
use crate::texto::{SegmentoCodigo, separar_blocos_de_codigo, tem_bloco_de_codigo};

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

#[cfg(test)]
mod testes {
    use time::OffsetDateTime;
    use time::macros::datetime;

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
}
