//! As regras puras da lista de conversas (CON-01; ≈ K `core/model` `ListaConversas.kt`),
//! separadas da tela para testar sem janela: a prévia, o rótulo da hora, a ordem e as seções.

use time::{Date, OffsetDateTime};

use crate::conversa::{Conversa, TipoConversa};
use crate::texto::resumir_texto;

/// O que aparece na segunda linha de um item da lista. Os textos fixos ficam no catálogo do app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PreviaConversa {
    /// A conversa sem nenhuma mensagem: "Sem mensagens".
    SemMensagens,
    Imagem,
    Figurinha,
    /// A votação (o servidor manda `"enquete"`): "Votação".
    Votacao,
    /// Arquivo, áudio, gravação ou chamada: o servidor manda `""` (doc 01 §11.2, S16). Nunca o
    /// caminho do arquivo.
    SemTexto,
    Texto(String),
}

/// A prévia a partir do `ultima_mensagem_texto` (doc 01 §11.2): o texto cru do primeiro conteúdo,
/// `"imagem"`, `"figurinha"`, `"enquete"`, `"Mensagem oculta"` ou `""` (K `previaDaConversa`).
/// Diferença do web, como no Kotlin: lá, o `""` de uma conversa com mensagem mostra "Sem
/// mensagens"; aqui é [`PreviaConversa::SemTexto`].
pub fn previa_da_conversa(conversa: &Conversa) -> PreviaConversa {
    let bruto = conversa.ultima_mensagem_texto.as_deref().unwrap_or_default();
    let tem_mensagem = conversa.ultima_mensagem_id > 0;
    match bruto {
        "imagem" => PreviaConversa::Imagem,
        "figurinha" => PreviaConversa::Figurinha,
        "enquete" => PreviaConversa::Votacao,
        _ if bruto.trim().is_empty() => {
            if tem_mensagem {
                PreviaConversa::SemTexto
            } else {
                PreviaConversa::SemMensagens
            }
        }
        _ => match resumir_texto(bruto) {
            resumo if resumo.is_empty() => PreviaConversa::SemTexto,
            resumo => PreviaConversa::Texto(resumo),
        },
    }
}

/// O rótulo da hora do item: hoje, a hora; ontem, "Ontem"; antes, `dd/MM/aa` (K `RotuloData`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RotuloData {
    Hora(String),
    Ontem,
    Data(String),
}

/// O rótulo de `instante`, comparando a **data** com a de `agora` (FMX #82), os dois já no fuso
/// local (quem chama converte: o fuso é do sistema, e o `conversa-modelo` não o lê).
pub fn rotulo_data(instante: OffsetDateTime, agora: OffsetDateTime) -> RotuloData {
    let hoje: Date = agora.date();
    let dia = instante.date();
    if dia == hoje {
        RotuloData::Hora(format!("{:02}:{:02}", instante.hour(), instante.minute()))
    } else if hoje.previous_day() == Some(dia) {
        RotuloData::Ontem
    } else {
        RotuloData::Data(format!(
            "{:02}/{:02}/{:02}",
            dia.day(),
            u8::from(dia.month()),
            dia.year().rem_euclid(100)
        ))
    }
}

/// A ordem da lista: as fixadas pela `fixada_ordem` (1 = a primeira); depois as outras pela última
/// mensagem (`mensagem_id` desc), e as sem mensagem pelo id desc (K `ordenarConversas`).
pub fn ordenar_conversas(conversas: &[Conversa]) -> Vec<Conversa> {
    let (mut fixadas, mut demais): (Vec<Conversa>, Vec<Conversa>) =
        conversas.iter().cloned().partition(Conversa::fixada);
    fixadas.sort_by(|a, b| a.fixada_ordem.cmp(&b.fixada_ordem).then(b.id.cmp(&a.id)));
    demais.sort_by(|a, b| b.ultima_mensagem_id.cmp(&a.ultima_mensagem_id).then(b.id.cmp(&a.id)));
    fixadas.extend(demais);
    fixadas
}

/// As conversas da lista, já em ordem, em três partes (CON-01): a lista principal, a seção
/// "Chamadas (N)" (o chat de uma ligação que não está fixado nem arquivado; 🆕 web `769bd7d`) e a
/// seção "Arquivadas (N)". O filtro com termo (2.9) junta tudo na principal.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SecoesDaLista {
    pub principais: Vec<Conversa>,
    pub chamadas: Vec<Conversa>,
    pub arquivadas: Vec<Conversa>,
}

/// Separa as conversas nas seções, cada uma na ordem da lista (K `ConversasViewModel.montarEstado`
/// sem termo). A fixada fica nas fixadas, mesmo sendo chat de ligação, como no web.
pub fn separar_secoes(conversas: &[Conversa]) -> SecoesDaLista {
    let mut secoes = SecoesDaLista::default();
    for conversa in ordenar_conversas(conversas) {
        if conversa.arquivada() {
            secoes.arquivadas.push(conversa);
        } else if na_secao_chamadas(&conversa) {
            secoes.chamadas.push(conversa);
        } else {
            secoes.principais.push(conversa);
        }
    }
    secoes
}

/// "Chamadas (N)": o chat de uma ligação que não está fixado.
pub fn na_secao_chamadas(conversa: &Conversa) -> bool {
    conversa.chamada && !conversa.fixada()
}

/// O contador de não lidas do item: zerado nas arquivadas, onde não aparece (CON-04).
pub fn nao_lidas_na_lista(conversa: &Conversa) -> i32 {
    if conversa.arquivada() {
        0
    } else {
        conversa.nao_lidas.max(0)
    }
}

/// A conversa direta com o contato, se já existe (K `diretaCom`; CON-06): o servidor não procura
/// a existente ao criar (S8), então o app procura antes. A arquivada também conta: abrir a direta
/// com a pessoa não cria outra.
pub fn direta_com(conversas: &[Conversa], contato_id: i64) -> Option<&Conversa> {
    conversas
        .iter()
        .find(|c| c.tipo == TipoConversa::Direta && c.destinatario_id == Some(contato_id))
}

#[cfg(test)]
mod testes {
    use time::macros::datetime;

    use super::*;

    fn conversa(id: i64) -> Conversa {
        Conversa {
            id,
            tipo: TipoConversa::Direta,
            descricao: None,
            nome: None,
            destinatario_id: None,
            ultima_mensagem_id: 0,
            ultima_mensagem_em: None,
            ultima_mensagem_texto: None,
            nao_lidas: 0,
            fixada_ordem: None,
            arquivada_em: None,
            avatar_url: None,
            emoji: None,
            chamada: false,
        }
    }

    fn com_texto(mensagem: i64, texto: Option<&str>) -> Conversa {
        Conversa {
            ultima_mensagem_id: mensagem,
            ultima_mensagem_texto: texto.map(Into::into),
            ..conversa(1)
        }
    }

    fn com_mensagem(id: i64, mensagem: i64, fixada: Option<i32>) -> Conversa {
        Conversa {
            ultima_mensagem_id: mensagem,
            fixada_ordem: fixada,
            ..conversa(id)
        }
    }

    fn ids(lista: &[Conversa]) -> Vec<i64> {
        lista.iter().map(|c| c.id).collect()
    }

    // Os casos do `ListaConversasTest.kt` do Kotlin.

    #[test]
    fn previa_resume_mencao_e_codigo() {
        assert_eq!(
            previa_da_conversa(&com_texto(5, Some("oi @[Ana](7)"))),
            PreviaConversa::Texto("oi @Ana".into())
        );
        assert_eq!(
            previa_da_conversa(&com_texto(5, Some("```js\nx\n```"))),
            PreviaConversa::Texto("Código (js)".into())
        );
    }

    #[test]
    fn previa_de_imagem_figurinha_votacao_anexo_e_vazia() {
        assert_eq!(
            previa_da_conversa(&com_texto(5, Some("imagem"))),
            PreviaConversa::Imagem
        );
        assert_eq!(
            previa_da_conversa(&com_texto(5, Some("figurinha"))),
            PreviaConversa::Figurinha
        );
        assert_eq!(
            previa_da_conversa(&com_texto(5, Some("enquete"))),
            PreviaConversa::Votacao
        );
        assert_eq!(previa_da_conversa(&com_texto(5, Some(""))), PreviaConversa::SemTexto);
        assert_eq!(previa_da_conversa(&com_texto(0, None)), PreviaConversa::SemMensagens);
    }

    #[test]
    fn mensagem_oculta_aparece_como_o_servidor_manda() {
        assert_eq!(
            previa_da_conversa(&com_texto(5, Some("Mensagem oculta"))),
            PreviaConversa::Texto("Mensagem oculta".into())
        );
    }

    #[test]
    fn fixadas_primeiro_pela_ordem_depois_pela_ultima_mensagem() {
        let lista = [
            com_mensagem(1, 50, None),
            com_mensagem(2, 90, None),
            com_mensagem(3, 10, Some(2)),
            com_mensagem(4, 0, None),
            com_mensagem(5, 5, Some(1)),
        ];
        assert_eq!(ids(&ordenar_conversas(&lista)), [5, 3, 2, 1, 4]);
    }

    #[test]
    fn sem_mensagem_pelo_id_desc() {
        let lista = [
            com_mensagem(1, 0, None),
            com_mensagem(3, 0, None),
            com_mensagem(2, 0, None),
        ];
        assert_eq!(ids(&ordenar_conversas(&lista)), [3, 2, 1]);
    }

    #[test]
    fn rotulo_de_data_hoje_ontem_e_antes() {
        // 11:00 em Manaus (-04): os instantes já no fuso local, como a tela manda.
        let agora = datetime!(2026-10-07 11:00 -4);
        assert_eq!(
            rotulo_data(datetime!(2026-10-07 09:05 -4), agora),
            RotuloData::Hora("09:05".into())
        );
        assert_eq!(rotulo_data(datetime!(2026-10-06 23:00 -4), agora), RotuloData::Ontem);
        assert_eq!(
            rotulo_data(datetime!(2026-10-01 08:00 -4), agora),
            RotuloData::Data("01/10/26".into())
        );
        // Ontem pela data, não por 24 h (FMX #82): 00:30 de hoje e 23:50 de ontem.
        let madrugada = datetime!(2026-10-07 00:30 -4);
        assert_eq!(
            rotulo_data(datetime!(2026-10-06 23:50 -4), madrugada),
            RotuloData::Ontem
        );
        // E ontem cedo, a mais de 24 h de agora, continua "Ontem".
        assert_eq!(rotulo_data(datetime!(2026-10-06 08:00 -4), agora), RotuloData::Ontem);
        // A virada do ano.
        let ano_novo = datetime!(2027-01-01 10:00 -3);
        assert_eq!(rotulo_data(datetime!(2026-12-31 22:00 -3), ano_novo), RotuloData::Ontem);
        assert_eq!(
            rotulo_data(datetime!(2026-12-30 22:00 -3), ano_novo),
            RotuloData::Data("30/12/26".into())
        );
    }

    #[test]
    fn as_secoes_chamadas_e_arquivadas() {
        let arquivada = Conversa {
            arquivada_em: Some(datetime!(2026-10-01 0:00 UTC)),
            nao_lidas: 4,
            ..com_mensagem(1, 80, None)
        };
        let ligacao = Conversa {
            chamada: true,
            ..com_mensagem(2, 70, None)
        };
        let ligacao_fixada = Conversa {
            chamada: true,
            ..com_mensagem(3, 10, Some(1))
        };
        let ligacao_arquivada = Conversa {
            chamada: true,
            arquivada_em: Some(datetime!(2026-10-02 0:00 UTC)),
            ..com_mensagem(4, 60, None)
        };
        let comum = com_mensagem(5, 90, None);
        let secoes = separar_secoes(&[arquivada.clone(), ligacao, ligacao_fixada, ligacao_arquivada, comum]);
        assert_eq!(ids(&secoes.principais), [3, 5]);
        assert_eq!(ids(&secoes.chamadas), [2]);
        assert_eq!(ids(&secoes.arquivadas), [1, 4]);
        // O contador some nas arquivadas.
        assert_eq!(nao_lidas_na_lista(&arquivada), 0);
        assert_eq!(
            nao_lidas_na_lista(&Conversa {
                nao_lidas: 3,
                ..conversa(9)
            }),
            3
        );
    }

    #[test]
    fn a_direta_com_o_contato_e_a_do_destinatario_mesmo_arquivada() {
        let grupo = Conversa {
            tipo: TipoConversa::Grupo,
            destinatario_id: Some(8),
            ..conversa(1)
        };
        let com_outro = Conversa {
            destinatario_id: Some(9),
            ..conversa(2)
        };
        let arquivada = Conversa {
            destinatario_id: Some(8),
            arquivada_em: Some(datetime!(2026-10-07 12:00 UTC)),
            ..conversa(3)
        };
        let lista = [grupo, com_outro, arquivada];
        assert_eq!(direta_com(&lista, 8).map(|c| c.id), Some(3));
        assert_eq!(direta_com(&lista, 9).map(|c| c.id), Some(2));
        assert_eq!(direta_com(&lista, 20), None);
    }
}
