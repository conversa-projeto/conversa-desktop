//! A pesquisa em todos os chats (TODO 8.5, FC-801, PES-02; W `components/PesquisaAvancada.vue` e
//! `utils/destacarTermos.ts`; K `core/model` `Pesquisa.kt`): as regras puras, sem a tela.
//!
//! - **o pedido:** o termo aparado; em branco, nada vai ao servidor (o `GET /pesquisar` recusa com
//!   400, doc 01 §10.11);
//! - **os grupos** ([`agrupar_por_conversa`]): os resultados por conversa, na ordem em que cada uma
//!   aparece primeiro (o `Map` do web), com o título da conversa da lista (W `descricao || nome ||
//!   "Conversa #id"`, o [`Conversa::titulo`]). Um resultado pode ser de uma conversa fora da lista
//!   da conta (o chat de uma ligação, pegadinha 69): o título é o "Conversa #id";
//! - **a linha:** quem mandou, o dia e a hora ([`data_hora_curta`], o `formatarDataHoraCurta` do
//!   web) e o trecho: o texto da mensagem numa linha (a menção como `@Nome`, o código como
//!   "Código"), ou, sem texto, a imagem, o áudio ou o arquivo ([`resumo_da_mensagem`], o
//!   `resumoMensagem` do web);
//! - **o destaque** ([`partes_destacadas`]): as palavras da pesquisa com 3 letras ou mais, sem
//!   diferenciar maiúsculas nem acentos ("agua" acha "Água"), como o `partesDestacadas` do web. O
//!   texto da mensagem é sempre **texto**: as partes são pedaços dele, nunca HTML nem marcação (o
//!   `destacarTermo` da `PesquisaAvancada.vue` monta HTML com o texto da mensagem e põe no
//!   `v-html`: o W1 do doc 08).

use time::{OffsetDateTime, UtcOffset};

use crate::conversa::Conversa;
use crate::lista::normalizar_busca;
use crate::mensagem::{Mensagem, TipoConteudo};
use crate::texto::resumir_texto;

/// Quantas letras do texto ficam antes da primeira palavra achada no trecho (o K usa 40 no
/// celular; a lista do desktop tem 290 px, onde cabem umas 45 letras do trecho).
pub const CONTEXTO_DO_TRECHO: usize = 20;

/// O menor tamanho de uma palavra da pesquisa que é destacada ("de", "a", "o"… marcariam tudo).
pub const LETRAS_DO_TERMO: usize = 3;

/// A letra que não cabe numa só depois de normalizada (o emoji, o espaço): nunca faz parte de
/// uma palavra da pesquisa (o `'￿'` do web).
const SEM_LETRA: char = '\u{FFFF}';

/// Um pedaço do texto, destacado ou não (W `ParteTexto`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParteDoTexto {
    pub texto: String,
    pub destaque: bool,
}

/// O termo que vai ao servidor: aparado; `None` em branco (o servidor recusaria).
pub fn termo_da_pesquisa(texto: &str) -> Option<String> {
    let termo = texto.trim();
    (!termo.is_empty()).then(|| termo.to_owned())
}

/// A letra minúscula e sem acento, uma por uma (W `normalizar`): a posição no texto comparado é
/// a mesma da letra no original, para o destaque cair no lugar certo. O que não vira uma letra só
/// (o emoji com modificador, o espaço) vira o [`SEM_LETRA`].
fn letra_normalizada(letra: char) -> char {
    let normalizada = normalizar_busca(letra.encode_utf8(&mut [0; 4]));
    let mut sem = normalizada.chars();
    match (sem.next(), sem.next()) {
        (Some(unica), None) => unica,
        _ => SEM_LETRA,
    }
}

/// As palavras da pesquisa com 3 letras ou mais, normalizadas, sem repetir, da mais comprida para
/// a mais curta (W `termosDaPesquisa`: a mais comprida marca primeiro).
pub fn termos_da_pesquisa(pesquisa: &str) -> Vec<String> {
    let normalizada: String = pesquisa.chars().map(letra_normalizada).collect();
    let mut termos: Vec<String> = Vec::new();
    for palavra in normalizada.split(|c: char| !c.is_alphanumeric()) {
        if palavra.chars().count() >= LETRAS_DO_TERMO && !termos.iter().any(|t| t == palavra) {
            termos.push(palavra.to_owned());
        }
    }
    termos.sort_by_key(|termo| std::cmp::Reverse(termo.chars().count()));
    termos
}

/// Quais letras de `letras` estão numa ocorrência de um dos `termos` (já normalizados).
fn marcar(letras: &[char], termos: &[String]) -> Vec<bool> {
    let comparado: Vec<char> = letras.iter().map(|&letra| letra_normalizada(letra)).collect();
    let mut marcadas = vec![false; letras.len()];
    for termo in termos {
        let termo: Vec<char> = termo.chars().collect();
        if termo.is_empty() {
            continue;
        }
        let mut i = 0;
        while i + termo.len() <= comparado.len() {
            if comparado[i..i + termo.len()] == termo[..] {
                marcadas[i..i + termo.len()].iter_mut().for_each(|m| *m = true);
                i += termo.len();
            } else {
                i += 1;
            }
        }
    }
    marcadas
}

/// O `texto` em partes, com as palavras da `pesquisa` destacadas, sem diferenciar maiúsculas nem
/// acentos (W `partesDestacadas`). Juntas, as partes são o texto como veio, letra por letra: nada
/// é interpretado. O texto vazio não tem partes; sem palavra de 3 letras na pesquisa, o texto
/// inteiro vem numa parte sem destaque.
pub fn partes_destacadas(texto: &str, pesquisa: &str) -> Vec<ParteDoTexto> {
    let letras: Vec<char> = texto.chars().collect();
    let marcadas = marcar(&letras, &termos_da_pesquisa(pesquisa));
    let mut partes: Vec<ParteDoTexto> = Vec::new();
    for (letra, destaque) in letras.into_iter().zip(marcadas) {
        match partes.last_mut() {
            Some(ultima) if ultima.destaque == destaque => ultima.texto.push(letra),
            _ => partes.push(ParteDoTexto {
                texto: letra.to_string(),
                destaque,
            }),
        }
    }
    partes
}

/// O pedaço do `texto` que a linha mostra (K `trechoComTermo`): a partir de até `contexto` letras
/// antes da primeira palavra achada, sem cortar uma palavra ao meio, com "…" na frente quando o
/// começo fica de fora, para a palavra aparecer mesmo numa mensagem comprida. O fim fica inteiro
/// (o rótulo corta com "…" onde não couber). Sem palavra achada, o texto todo.
pub fn trecho_com_termo(texto: &str, pesquisa: &str, contexto: usize) -> String {
    let letras: Vec<char> = texto.chars().collect();
    let marcadas = marcar(&letras, &termos_da_pesquisa(pesquisa));
    let Some(primeira) = marcadas.iter().position(|&m| m) else {
        return texto.to_owned();
    };
    let mut inicio = primeira.saturating_sub(contexto);
    if inicio == 0 {
        return texto.to_owned();
    }
    // No meio de uma palavra, o trecho começa na seguinte (nunca depois da achada).
    while inicio < primeira && !letras[inicio - 1].is_whitespace() {
        inicio += 1;
    }
    while inicio < primeira && letras[inicio].is_whitespace() {
        inicio += 1;
    }
    let mut trecho = String::from("…");
    trecho.extend(&letras[inicio..]);
    trecho
}

/// O que o rótulo do trecho destaca (o `highlight` do `Label` do Aylis, que destaca **um** termo,
/// sem diferenciar maiúsculas nem acentos; IR-110): a palavra da pesquisa mais comprida que aparece
/// no `trecho`; sem nenhuma (a pesquisa só com palavras de menos de 3 letras), a pesquisa inteira,
/// como o `destacarTermo` da `PesquisaAvancada.vue`. Com a pesquisa preenchida, nunca vazio: o
/// rótulo com destaque desenha o texto como veio, sem tirar o `&` do atalho de teclado.
pub fn termo_do_destaque(trecho: &str, pesquisa: &str) -> String {
    let letras: Vec<char> = trecho.chars().collect();
    termos_da_pesquisa(pesquisa)
        .into_iter()
        .find(|termo| marcar(&letras, std::slice::from_ref(termo)).contains(&true))
        .unwrap_or_else(|| pesquisa.trim().to_owned())
}

/// O que a linha do resultado mostra da mensagem (W `resumoMensagem`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResumoDaPesquisa {
    /// O primeiro texto, numa linha (a menção como `@Nome`, o código como "Código").
    Texto(String),
    Imagem,
    Audio,
    Arquivo,
}

/// O resumo da `mensagem` para a lista de resultados: o primeiro texto; sem ele, "Imagem",
/// "Áudio" (a gravação também, como o K) ou "Arquivo".
pub fn resumo_da_mensagem(mensagem: &Mensagem) -> ResumoDaPesquisa {
    let texto = mensagem
        .conteudos
        .iter()
        .find(|c| c.tipo == TipoConteudo::Texto)
        .map(|c| resumir_texto(&c.conteudo))
        .filter(|texto| !texto.trim().is_empty());
    if let Some(texto) = texto {
        return ResumoDaPesquisa::Texto(texto);
    }
    let tem = |tipos: &[TipoConteudo]| mensagem.conteudos.iter().any(|c| tipos.contains(&c.tipo));
    if tem(&[TipoConteudo::Imagem]) {
        ResumoDaPesquisa::Imagem
    } else if tem(&[TipoConteudo::Audio, TipoConteudo::GravacaoAudio]) {
        ResumoDaPesquisa::Audio
    } else {
        ResumoDaPesquisa::Arquivo
    }
}

/// Os resultados de uma conversa.
#[derive(Debug, Clone, PartialEq)]
pub struct GrupoDaPesquisa {
    pub conversa_id: i64,
    pub titulo: String,
    /// Na ordem em que vieram (a mais antiga primeiro: o servidor manda em ordem crescente).
    pub mensagens: Vec<Mensagem>,
}

/// Os `resultados` agrupados por conversa, na ordem em que cada uma aparece primeiro (W
/// `resultadosAgrupados`; K `agruparPorConversa`), com o título da conversa das `conversas` da
/// conta; a que não está nelas fica com o "Conversa #id".
pub fn agrupar_por_conversa(resultados: &[Mensagem], conversas: &[Conversa]) -> Vec<GrupoDaPesquisa> {
    let mut grupos: Vec<GrupoDaPesquisa> = Vec::new();
    for mensagem in resultados {
        if let Some(grupo) = grupos.iter_mut().find(|g| g.conversa_id == mensagem.conversa_id) {
            grupo.mensagens.push(mensagem.clone());
            continue;
        }
        let titulo = conversas
            .iter()
            .find(|c| c.id == mensagem.conversa_id)
            .map_or_else(|| format!("Conversa #{}", mensagem.conversa_id), Conversa::titulo);
        grupos.push(GrupoDaPesquisa {
            conversa_id: mensagem.conversa_id,
            titulo,
            mensagens: vec![mensagem.clone()],
        });
    }
    grupos
}

/// O dia e a hora do resultado, `dd/mm/aa hh:mm` no fuso de `fuso` (W `formatarDataHoraCurta`).
pub fn data_hora_curta(momento: OffsetDateTime, fuso: impl Fn(OffsetDateTime) -> UtcOffset) -> String {
    let local = momento.to_offset(fuso(momento));
    format!(
        "{:02}/{:02}/{:02} {:02}:{:02}",
        local.day(),
        u8::from(local.month()),
        local.year().rem_euclid(100),
        local.hour(),
        local.minute()
    )
}

#[cfg(test)]
mod testes {
    use time::macros::{datetime, offset};

    use super::*;
    use crate::conversa::TipoConversa;
    use crate::mensagem::{Conteudo, StatusTranscricao};

    fn conteudo(tipo: TipoConteudo, texto: &str) -> Conteudo {
        Conteudo {
            id: Some(1),
            ordem: 1,
            tipo,
            conteudo: texto.into(),
            nome: String::new(),
            extensao: String::new(),
            transcricao_status: StatusTranscricao::default(),
            transcricao: String::new(),
            chat_chamada_id: None,
            duracao: None,
            intensidade: None,
        }
    }

    fn mensagem(id: i64, conversa_id: i64, conteudos: Vec<Conteudo>) -> Mensagem {
        Mensagem {
            id,
            remetente_id: 8,
            remetente: "Bruno".into(),
            conversa_id,
            inserida: datetime!(2026-11-14 12:00 UTC),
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

    fn conversa(id: i64, descricao: Option<&str>, nome: Option<&str>) -> Conversa {
        Conversa {
            id,
            tipo: TipoConversa::Grupo,
            descricao: descricao.map(str::to_owned),
            nome: nome.map(str::to_owned),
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

    fn destacadas(partes: &[ParteDoTexto]) -> Vec<&str> {
        partes.iter().filter(|p| p.destaque).map(|p| p.texto.as_str()).collect()
    }

    #[test]
    fn o_termo_em_branco_nao_vai_ao_servidor() {
        assert_eq!(termo_da_pesquisa("   "), None);
        assert_eq!(termo_da_pesquisa(""), None);
        assert_eq!(termo_da_pesquisa("  reunião  ").as_deref(), Some("reunião"));
    }

    #[test]
    fn as_palavras_de_tres_letras_ou_mais_sem_acento_da_mais_comprida() {
        assert_eq!(
            termos_da_pesquisa("Reunião de AMANHÃ, sala 12"),
            ["reuniao", "amanha", "sala"]
        );
        assert_eq!(termos_da_pesquisa("de a o"), Vec::<String>::new());
        assert_eq!(termos_da_pesquisa("água ÁGUA agua"), ["agua"]);
    }

    #[test]
    fn o_destaque_nao_diferencia_maiusculas_nem_acentos_e_cai_no_lugar_certo() {
        let partes = partes_destacadas("Beber Água é bom; a agua acabou", "agua");
        assert_eq!(destacadas(&partes), ["Água", "agua"]);
        let juntas: String = partes.iter().map(|p| p.texto.as_str()).collect();
        assert_eq!(juntas, "Beber Água é bom; a agua acabou");
        // O emoji antes não tira o destaque do lugar.
        let partes = partes_destacadas("👍🏽 reunião amanhã", "REUNIAO");
        assert_eq!(destacadas(&partes), ["reunião"]);
    }

    #[test]
    fn cada_palavra_da_pesquisa_e_destacada_mesmo_longe_uma_da_outra() {
        let partes = partes_destacadas("a reunião de sexta ficou para amanhã", "reunião amanhã");
        assert_eq!(destacadas(&partes), ["reunião", "amanhã"]);
    }

    #[test]
    fn sem_palavra_de_tres_letras_o_texto_vem_inteiro_sem_destaque() {
        let partes = partes_destacadas("de lá pra cá", "de");
        assert_eq!(
            partes,
            [ParteDoTexto {
                texto: "de lá pra cá".into(),
                destaque: false
            }]
        );
        assert!(partes_destacadas("", "reunião").is_empty());
    }

    #[test]
    fn o_html_da_mensagem_fica_como_texto_nas_partes() {
        let texto = "veja <img src=x onerror=alert(1)> e <b>isto</b>";
        let partes = partes_destacadas(texto, "onerror");
        let juntas: String = partes.iter().map(|p| p.texto.as_str()).collect();
        assert_eq!(juntas, texto, "nada some nem vira marcação");
        assert_eq!(destacadas(&partes), ["onerror"]);
        assert_eq!(trecho_com_termo(texto, "onerror", CONTEXTO_DO_TRECHO), texto);
        assert_eq!(termo_do_destaque(texto, "onerror"), "onerror");
    }

    #[test]
    fn o_trecho_comeca_perto_da_primeira_palavra_achada() {
        let texto = "Um texto bem comprido antes de chegar no assunto: a reunião foi adiada";
        // 10 letras antes caem no meio de "assunto:": o trecho começa na palavra seguinte.
        assert_eq!(trecho_com_termo(texto, "reunião", 10), "…a reunião foi adiada");
        // 11 caem no começo de "assunto:", que fica.
        assert_eq!(trecho_com_termo(texto, "reunião", 11), "…assunto: a reunião foi adiada");
        // Perto do começo, ou sem palavra achada, o texto todo.
        assert_eq!(trecho_com_termo("a reunião", "reunião", 10), "a reunião");
        assert_eq!(trecho_com_termo(texto, "xyz", 10), texto);
    }

    #[test]
    fn o_destaque_do_rotulo_e_a_palavra_mais_comprida_que_aparece_no_trecho() {
        assert_eq!(termo_do_destaque("…foi adiada para amanhã", "reunião amanhã"), "amanha");
        assert_eq!(termo_do_destaque("a reunião de amanhã", "reunião amanhã"), "reuniao");
        // Só palavras curtas: a pesquisa inteira, como o web.
        assert_eq!(termo_do_destaque("de lá", " de "), "de");
    }

    #[test]
    fn o_resumo_e_o_texto_numa_linha_ou_o_tipo_do_anexo() {
        let texto = mensagem(
            1,
            42,
            vec![conteudo(TipoConteudo::Texto, "oi @[Ana Souza](7)\n\ntudo bem?")],
        );
        assert_eq!(
            resumo_da_mensagem(&texto),
            ResumoDaPesquisa::Texto("oi @Ana Souza tudo bem?".into())
        );
        let imagem = mensagem(2, 42, vec![conteudo(TipoConteudo::Imagem, "abc")]);
        assert_eq!(resumo_da_mensagem(&imagem), ResumoDaPesquisa::Imagem);
        let gravacao = mensagem(3, 42, vec![conteudo(TipoConteudo::GravacaoAudio, "abc")]);
        assert_eq!(resumo_da_mensagem(&gravacao), ResumoDaPesquisa::Audio);
        let arquivo = mensagem(4, 42, vec![conteudo(TipoConteudo::Arquivo, "abc")]);
        assert_eq!(resumo_da_mensagem(&arquivo), ResumoDaPesquisa::Arquivo);
    }

    #[test]
    fn os_grupos_seguem_a_ordem_em_que_cada_conversa_aparece_primeiro() {
        let texto = |t: &str| vec![conteudo(TipoConteudo::Texto, t)];
        let resultados = [
            mensagem(10, 44, texto("a")),
            mensagem(11, 42, texto("b")),
            mensagem(12, 44, texto("c")),
            mensagem(13, 77, texto("d")),
        ];
        let conversas = [
            conversa(42, None, Some("Bruno Lima")),
            conversa(44, Some("Projeto"), None),
        ];
        let grupos = agrupar_por_conversa(&resultados, &conversas);
        let resumo: Vec<(i64, &str, Vec<i64>)> = grupos
            .iter()
            .map(|g| {
                (
                    g.conversa_id,
                    g.titulo.as_str(),
                    g.mensagens.iter().map(|m| m.id).collect(),
                )
            })
            .collect();
        assert_eq!(
            resumo,
            [
                (44, "Projeto", vec![10, 12]),
                (42, "Bruno Lima", vec![11]),
                // O chat de uma ligação fora da lista da conta.
                (77, "Conversa #77", vec![13]),
            ]
        );
    }

    #[test]
    fn a_data_e_a_hora_curtas_no_fuso_da_tela() {
        let momento = datetime!(2026-01-05 02:07 UTC);
        assert_eq!(data_hora_curta(momento, |_| offset!(-3)), "04/01/26 23:07");
        assert_eq!(data_hora_curta(momento, |_| UtcOffset::UTC), "05/01/26 02:07");
    }
}
