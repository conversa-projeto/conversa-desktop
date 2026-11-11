//! As regras puras da lista de conversas (CON-01, CON-02, CON-03; ≈ K `core/model`
//! `ListaConversas.kt`), separadas da tela para testar sem janela: a prévia, o rótulo da hora, a
//! ordem, as seções, a busca e a ordem nova das fixadas.

use icu_normalizer::DecomposingNormalizerBorrowed;
use icu_properties::CodePointMapData;
use icu_properties::props::GeneralCategory;
use time::{Date, OffsetDateTime};

use crate::conversa::{Contato, Conversa, TipoConversa};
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
/// seção "Arquivadas (N)". Com termo, a lista é a da [`buscar`], sem as seções.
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

/// O texto para a busca, sem diferenciar maiúsculas nem acentos (K `normalizarBusca`): sem os
/// espaços das pontas, decomposto (NFD) e sem as marcas que não ocupam lugar (a categoria Mn: o
/// acento, o til, a cedilha), em minúsculas. "Conceição" e "CONCEICAO" ficam iguais.
pub fn normalizar_busca(texto: &str) -> String {
    let categoria = CodePointMapData::<GeneralCategory>::new();
    DecomposingNormalizerBorrowed::new_nfd()
        .normalize(texto.trim())
        .chars()
        .filter(|&c| categoria.get(c) != GeneralCategory::NonspacingMark)
        .flat_map(char::to_lowercase)
        .collect()
}

/// A conversa combina com o termo (CON-02; K `conversaCombina`): o título ou a prévia de texto
/// (a que a linha mostra). O termo em branco combina com todas.
pub fn conversa_combina(conversa: &Conversa, termo: &str) -> bool {
    combina_conversa(conversa, &normalizar_busca(termo))
}

/// O contato combina com o termo (CON-02, CON-07; K `contatoCombina`): o nome, o login ou o
/// e-mail. O termo em branco combina com todos.
pub fn contato_combina(contato: &Contato, termo: &str) -> bool {
    combina_contato(contato, &normalizar_busca(termo))
}

fn combina_conversa(conversa: &Conversa, alvo: &str) -> bool {
    if alvo.is_empty() {
        return true;
    }
    let previa = match previa_da_conversa(conversa) {
        PreviaConversa::Texto(texto) => texto,
        _ => String::new(),
    };
    normalizar_busca(&conversa.titulo()).contains(alvo) || normalizar_busca(&previa).contains(alvo)
}

fn combina_contato(contato: &Contato, alvo: &str) -> bool {
    if alvo.is_empty() {
        return true;
    }
    [Some(&contato.nome), Some(&contato.login), contato.email.as_ref()]
        .into_iter()
        .flatten()
        .any(|texto| normalizar_busca(texto).contains(alvo))
}

/// A lista com um termo na busca (CON-02; W `ChatSidebar.vue`, `itensLista` e
/// `contatosSemConversa`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ResultadoDaBusca {
    /// As conversas que combinam, numa lista só e na ordem dela: sem as seções, com as
    /// arquivadas e os chats de ligação junto.
    pub conversas: Vec<Conversa>,
    /// A "Nova conversa": os contatos sem conversa direta que combinam, na ordem recebida.
    pub contatos: Vec<Contato>,
}

/// O que a busca acha. Com o termo em branco, `None`: a lista volta às seções, e a "Nova
/// conversa" some (como no web; no Kotlin, ela fica numa tela própria).
pub fn buscar(conversas: &[Conversa], contatos: &[Contato], termo: &str) -> Option<ResultadoDaBusca> {
    let alvo = normalizar_busca(termo);
    if alvo.is_empty() {
        return None;
    }
    Some(ResultadoDaBusca {
        conversas: ordenar_conversas(conversas)
            .into_iter()
            .filter(|c| combina_conversa(c, &alvo))
            .collect(),
        contatos: contatos
            .iter()
            .filter(|c| direta_com(conversas, c.id).is_none() && combina_contato(c, &alvo))
            .cloned()
            .collect(),
    })
}

/// As fixadas de agora, na ordem da lista (CON-03; K `fixadasAtuais`; W `conversasFixadas`). A
/// arquivada fica de fora: arquivar desfixa (CON-04).
pub fn fixadas(conversas: &[Conversa]) -> Vec<i64> {
    let mut fixadas: Vec<&Conversa> = conversas.iter().filter(|c| c.fixada() && !c.arquivada()).collect();
    fixadas.sort_by(|a, b| a.fixada_ordem.cmp(&b.fixada_ordem).then(b.id.cmp(&a.id)));
    fixadas.into_iter().map(|c| c.id).collect()
}

/// A ordem nova das fixadas ao fixar `id`: ela entra no fim (CON-03; K `fixadasAoFixar`; W
/// `fixarConversa`). A que já é fixada vai para o fim.
pub fn fixadas_ao_fixar(conversas: &[Conversa], id: i64) -> Vec<i64> {
    let mut ordem = fixadas_sem(conversas, id);
    ordem.push(id);
    ordem
}

/// A ordem nova ao desafixar `id`: as de baixo sobem (K `fixadasAoDesafixar`).
pub fn fixadas_ao_desafixar(conversas: &[Conversa], id: i64) -> Vec<i64> {
    fixadas_sem(conversas, id)
}

/// A ordem nova ao soltar a fixada `id` sobre a fixada `alvo` (o arraste, W `moverFixada`):
/// antes dela, ou depois com `depois` (a metade de baixo da linha). Se `id` ou `alvo` não é
/// fixada, ou se é a mesma, a ordem fica como está (e quem salva não chama a API).
pub fn fixadas_ao_mover(conversas: &[Conversa], id: i64, alvo: i64, depois: bool) -> Vec<i64> {
    let atual = fixadas(conversas);
    if !atual.contains(&id) {
        return atual;
    }
    let mut ordem = fixadas_sem(conversas, id);
    let Some(posicao) = ordem.iter().position(|&f| f == alvo) else {
        return atual;
    };
    ordem.insert(posicao + usize::from(depois), id);
    ordem
}

fn fixadas_sem(conversas: &[Conversa], id: i64) -> Vec<i64> {
    fixadas(conversas).into_iter().filter(|&f| f != id).collect()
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

    fn contato(id: i64, nome: &str, login: &str, email: Option<&str>) -> Contato {
        Contato {
            id,
            nome: nome.into(),
            login: login.into(),
            email: email.map(Into::into),
            telefone: None,
            avatar_url: None,
            bot: false,
            criado_em: None,
        }
    }

    #[test]
    fn a_busca_ignora_maiusculas_acentos_e_as_pontas() {
        assert_eq!(normalizar_busca("  Conceição ÁGUA  "), "conceicao agua");
        assert_eq!(normalizar_busca("Pão, maçã e ÜBER"), "pao, maca e uber");
        // O "ñ" e o "ç" já compostos e os decompostos dão o mesmo.
        assert_eq!(normalizar_busca("Espan\u{0303}a"), normalizar_busca("España"));
        // O emoji e o que não tem acento passam como estão.
        assert_eq!(normalizar_busca("📊 Votação"), "📊 votacao");
        assert_eq!(normalizar_busca("   "), "");
    }

    #[test]
    fn filtro_por_titulo_e_previa_sem_acento_e_sem_maiuscula() {
        let c = Conversa {
            descricao: Some("Família".into()),
            ..com_texto(3, Some("Reunião amanhã"))
        };
        assert!(conversa_combina(&c, "familia"));
        assert!(conversa_combina(&c, "REUNIAO"));
        assert!(!conversa_combina(&c, "trabalho"));
        assert!(conversa_combina(&c, "   "));
        // A prévia é a que a linha mostra: a menção resumida, e nada das imagens.
        let mencao = com_texto(3, Some("oi @[Ana Lúcia](7)"));
        assert!(conversa_combina(&mencao, "@ana lucia"));
        assert!(!conversa_combina(&mencao, "(7)"));
        assert!(!conversa_combina(&com_texto(3, Some("imagem")), "imagem"));
    }

    #[test]
    fn filtro_de_contato_por_nome_login_e_email() {
        let c = contato(8, "Bruno Lima", "blima", Some("bruno@x.com"));
        assert!(contato_combina(&c, "lima"));
        assert!(contato_combina(&c, "blim"));
        assert!(contato_combina(&c, "@x.com"));
        assert!(!contato_combina(&c, "ana"));
        assert!(contato_combina(&contato(9, "João Ávila", "joao", None), "avila"));
    }

    #[test]
    fn a_busca_junta_as_secoes_e_traz_os_contatos_sem_direta() {
        let arquivada = Conversa {
            descricao: Some("Equipe antiga".into()),
            arquivada_em: Some(datetime!(2026-10-01 0:00 UTC)),
            ..com_mensagem(1, 90, None)
        };
        let ligacao = Conversa {
            descricao: Some("Equipe da ligação".into()),
            chamada: true,
            ..com_mensagem(2, 80, None)
        };
        let fixada = Conversa {
            descricao: Some("Equipe".into()),
            ..com_mensagem(3, 10, Some(1))
        };
        let direta = Conversa {
            nome: Some("Bruno Lima".into()),
            destinatario_id: Some(8),
            ..com_mensagem(4, 50, None)
        };
        let conversas = [arquivada, ligacao, fixada, direta];
        let contatos = [
            contato(8, "Bruno Lima", "bruno", None),
            contato(9, "Érica Equipe", "erica", None),
            contato(10, "Carla", "carla", Some("carla@equipe.test")),
            contato(11, "Davi", "davi", None),
        ];

        // A fixada primeiro; a arquivada e a da ligação junto, pela última mensagem.
        let achou = buscar(&conversas, &contatos, " EQUIPE ").expect("com termo");
        assert_eq!(ids(&achou.conversas), [3, 1, 2]);
        // O Bruno já tem a direta; os outros combinam pelo nome (sem acento) ou pelo e-mail.
        assert_eq!(achou.contatos.iter().map(|c| c.id).collect::<Vec<_>>(), [9, 10]);

        // O contato com a direta fica de fora mesmo combinando, e a direta aparece.
        let bruno = buscar(&conversas, &contatos, "bruno").expect("com termo");
        assert_eq!(ids(&bruno.conversas), [4]);
        assert!(bruno.contatos.is_empty());

        // Sem termo, nada: a lista volta às seções.
        assert_eq!(buscar(&conversas, &contatos, "  "), None);
    }

    // O caso do `ListaConversasTest.kt` e os do arraste do web (`moverFixada`).

    #[test]
    fn fixar_entra_no_fim_desafixar_tira_e_a_arquivada_fica_de_fora() {
        let arquivada = Conversa {
            arquivada_em: Some(datetime!(2026-10-01 0:00 UTC)),
            ..com_mensagem(4, 0, Some(3))
        };
        let conversas = [
            com_mensagem(2, 0, Some(2)),
            com_mensagem(1, 0, Some(1)),
            com_mensagem(3, 0, None),
            arquivada,
        ];
        assert_eq!(fixadas(&conversas), [1, 2]);
        assert_eq!(fixadas_ao_fixar(&conversas, 3), [1, 2, 3]);
        // A que já é fixada vai para o fim (como o web).
        assert_eq!(fixadas_ao_fixar(&conversas, 1), [2, 1]);
        assert_eq!(fixadas_ao_desafixar(&conversas, 1), [2]);
        // Desafixar a que não é fixada não muda nada.
        assert_eq!(fixadas_ao_desafixar(&conversas, 3), [1, 2]);
    }

    #[test]
    fn soltar_antes_ou_depois_do_alvo_e_sem_mudanca_quando_nao_vale() {
        let conversas = [
            com_mensagem(1, 0, Some(1)),
            com_mensagem(2, 0, Some(2)),
            com_mensagem(3, 0, Some(3)),
            com_mensagem(4, 0, None),
        ];
        // A metade de cima põe antes; a de baixo, depois.
        assert_eq!(fixadas_ao_mover(&conversas, 3, 1, false), [3, 1, 2]);
        assert_eq!(fixadas_ao_mover(&conversas, 1, 3, true), [2, 3, 1]);
        assert_eq!(fixadas_ao_mover(&conversas, 1, 2, true), [2, 1, 3]);
        assert_eq!(fixadas_ao_mover(&conversas, 3, 2, false), [1, 3, 2]);
        // Soltar logo antes da de baixo (ou logo depois da de cima) deixa onde estava.
        assert_eq!(fixadas_ao_mover(&conversas, 1, 2, false), [1, 2, 3]);
        assert_eq!(fixadas_ao_mover(&conversas, 2, 1, true), [1, 2, 3]);
        // Sobre ela mesma, sobre uma que não é fixada, ou arrastando a que não é: nada muda.
        assert_eq!(fixadas_ao_mover(&conversas, 2, 2, true), [1, 2, 3]);
        assert_eq!(fixadas_ao_mover(&conversas, 2, 4, false), [1, 2, 3]);
        assert_eq!(fixadas_ao_mover(&conversas, 4, 1, false), [1, 2, 3]);
    }
}
