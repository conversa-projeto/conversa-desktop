//! O texto colado no campo de mensagem (TODO 4.15, FC-412, ENV-11; W `utils/codeBlocks.ts`, o
//! `pareceCodigo`, o `textoLongo`, o `cercaCodigo` e o `ehDesenhoAscii`, e
//! `composables/useCodeHighlight.ts`, o `detectarLinguagem`; K `core/model` `PareceCodigo.kt`):
//! - o texto com cara de código vai cercado de crases, com a linguagem provável numa linha própria
//!   (W `colarComoCodigo`);
//! - o texto com mais de 10 linhas abre a janela "Inserir código" já preenchida no web, e
//!   "Cancelar" cola o texto como estava ([`Colagem::Longo`]; a janela é a do FC-515, 7.29);
//! - o resto entra como texto sem formatação.
//!
//! Os padrões são os do web, um a um, com o `regex` (são muitos, e a leitura à mão erraria). O
//! `\w` e o `\b` do JavaScript são só ASCII: aqui, `[A-Za-z0-9_]` e `(?-u:\b)`. O web acha a
//! linguagem pelas marcas e, sem nenhuma, pelo `highlightAuto` do highlight.js; aqui, só pelas
//! marcas e pelo JSON: sem nenhuma, "texto" (o mesmo que o web dá quando o highlight.js não tem
//! confiança).

use std::sync::LazyLock;

use regex::Regex;

use crate::tabela_csv::parece_tabela;

/// A linguagem do bloco quando nenhuma marca decide (o "texto puro" do seletor do web).
pub const SEM_LINGUAGEM: &str = "texto";

/// O texto com mais linhas que isto é "longo" (W `textoLongo`).
const LINHAS_DO_TEXTO_LONGO: usize = 10;

/// Compila um padrão constante.
#[allow(
    clippy::expect_used,
    reason = "invariante: padrão constante, compilado pelos testes do módulo"
)]
fn padrao(texto: &str) -> Regex {
    Regex::new(texto).expect("padrão constante do texto colado")
}

/// Desenho com caracteres de caixa (├── │ ┌─┐) ou bordas ASCII (+---+, | x |).
static DESENHO_ASCII: LazyLock<Regex> = LazyLock::new(|| padrao(r"[─│┌┐└┘├┤┬┴┼═║╔╗╚╝]|^\s*[+|].*[+|]\s*$"));

/// Linha com cara de código: termina em `;` `{` `}` `)`, tem `=>`, começa com palavra reservada
/// comum, tag HTML, indentação ou fechamento.
static LINHA_CODIGO: LazyLock<Regex> = LazyLock::new(|| {
    padrao(concat!(
        r"(?i)[;{}]\s*$|\)\s*$|=>|^\s*[}\])]",
        r"|^\s*(import|export|from|const|let|var|function|return|class|def|public|private|protected|static|if|else|elif",
        r"|for|foreach|while|switch|case|try|catch|using|namespace|package|#include|select|insert|update|delete|create",
        r"|alter|begin|end|procedure|with)(?-u:\b)",
        r"|^\s*</?[a-zA-Z][A-Za-z0-9_-]*|^( {2,}|\t)",
    ))
});

/// Sinal que texto comum quase não tem, para uma lista indentada não virar código.
static SINAL_FORTE: LazyLock<Regex> = LazyLock::new(|| {
    padrao(concat!(
        r"(?im)[{};]|=>|[A-Za-z0-9_]\([^)]*\)|</[a-zA-Z][A-Za-z0-9_-]*>",
        r"|^\s*(def|function|class|import|select|from)(?-u:\b)",
    ))
});

/// Comando de terminal no começo da linha (cd, npm, docker, git...).
static COMANDO_TERMINAL: LazyLock<Regex> =
    LazyLock::new(|| padrao(r"^\s*(\$\s+)?(cd|ls|npm|npx|node|docker|git|sudo|apt|curl|chmod|mkdir|rm|cp|mv|psql)\s"));

/// Uma linha que começa com três crases: o texto já está formatado.
static JA_FORMATADO: LazyLock<Regex> = LazyLock::new(|| padrao(r"(?m)^`{3}"));

/// O começo de um JSON de objeto ou lista.
static COMECO_DE_JSON: LazyLock<Regex> = LazyLock::new(|| padrao(r"^\s*[{\[]"));

/// As marcas que decidem a linguagem antes do highlight.js no web (em trechos curtos ele erra
/// muito), na ordem.
static MARCAS_DE_LINGUAGEM: LazyLock<Vec<(&'static str, Regex)>> = LazyLock::new(|| {
    [
        ("html", r"^\s*<[!a-zA-Z]"),
        (
            "sql",
            r"(?i)^\s*(select|insert|update|delete|create|alter|with)(?-u:\b)[\s\S]*(?-u:\b)(from|into|set|table|view|where|values|as)(?-u:\b)",
        ),
        (
            "pascal",
            r"(?i)^\s*(procedure|function)\s+[A-Za-z0-9_.]+[\s\S]*(?-u:\b)begin(?-u:\b)|(?-u:\b)begin(?-u:\b)[\s\S]*(?-u:\b)end;",
        ),
        (
            "csharp",
            r"(?m)(?-u:\b)(public|private|protected|internal)\s+(static\s+)?(class|void|string|int|bool|async|override)(?-u:\b)|^\s*using\s+System",
        ),
        (
            "typescript",
            r"(?m)(?-u:\b)interface\s+[A-Za-z0-9_]+\s*\{|:\s*(string|number|boolean)(\[\])?\s*[;,)=]?\s*$",
        ),
        (
            "python",
            r"(?m)^\s*(def|class)\s+[A-Za-z0-9_]+.*:\s*$|^\s*(elif|except|from\s+[A-Za-z0-9_]+\s+import)(?-u:\b)|(?-u:\b)print\(",
        ),
        (
            "javascript",
            r"(?-u:\b)(function|const|let|var|return|console\.|require\(|import\s+.+\s+from)(?-u:\b)|=>",
        ),
        ("css", r"(?m)^\s*[.#]?[A-Za-z0-9_-]+[^{\n]*\{[^}]*:[^;]+;"),
        (
            "bash",
            r"(?m)^\s*(\$\s+)?(cd|ls|npm|npx|docker|git|sudo|apt|curl|echo|export|chmod)\s",
        ),
    ]
    .into_iter()
    .map(|(linguagem, marca)| (linguagem, padrao(marca)))
    .collect()
});

/// As linhas com algo além de espaços.
fn linhas_cheias(texto: &str) -> Vec<&str> {
    texto.split('\n').filter(|linha| !linha.trim().is_empty()).collect()
}

/// Pelo menos metade das `linhas` casa com `algum`.
fn metade(linhas: &[&str], algum: impl Fn(&str) -> bool) -> bool {
    2 * linhas.iter().filter(|linha| algum(linha)).count() >= linhas.len()
}

/// Texto colado que parece código (W `pareceCodigo`): duas ou mais linhas, metade delas com cara
/// de código e algum sinal forte; ou metade desenho ASCII; ou metade comandos de terminal. Já com
/// uma linha de três crases, não (o texto já está formatado).
pub fn parece_codigo(texto: &str) -> bool {
    if JA_FORMATADO.is_match(texto) {
        return false;
    }
    let linhas = linhas_cheias(texto);
    if linhas.len() < 2 {
        return false;
    }
    if metade(&linhas, |linha| DESENHO_ASCII.is_match(linha))
        || metade(&linhas, |linha| COMANDO_TERMINAL.is_match(linha))
    {
        return true;
    }
    let com_cara = |linha: &str| LINHA_CODIGO.is_match(linha) || COMANDO_TERMINAL.is_match(linha);
    linhas.iter().filter(|linha| com_cara(linha)).count() >= 2
        && metade(&linhas, com_cara)
        && SINAL_FORTE.is_match(texto)
}

/// Texto colado longo demais para uma mensagem comum: mais de 10 linhas, sem contar as vazias das
/// pontas (W `textoLongo`; vale também com blocos de crases dentro).
pub fn texto_longo(texto: &str) -> bool {
    texto.trim().split('\n').count() > LINHAS_DO_TEXTO_LONGO
}

/// Alguma linha é parte de um desenho ASCII (W `ehDesenhoAscii`).
pub fn e_desenho_ascii(texto: &str) -> bool {
    texto.split('\n').any(|linha| DESENHO_ASCII.is_match(linha))
}

/// A cerca para envolver um código: uma crase a mais que a maior sequência de crases dentro dele,
/// com no mínimo três (W `cercaCodigo`).
pub fn cerca_de_codigo(codigo: &str) -> String {
    let mut maior = 0;
    let mut seguidas = 0;
    for c in codigo.chars() {
        seguidas = if c == '`' { seguidas + 1 } else { 0 };
        maior = maior.max(seguidas);
    }
    "`".repeat((maior + 1).max(3))
}

/// A linguagem provável de um código, com os nomes do seletor do web (W `detectarLinguagem`): o
/// JSON de objeto ou lista; senão, a primeira marca que casa; senão, [`SEM_LINGUAGEM`].
pub fn linguagem_provavel(codigo: &str) -> &'static str {
    if COMECO_DE_JSON.is_match(codigo) && serde_json::from_str::<serde_json::Value>(codigo).is_ok() {
        return "json";
    }
    MARCAS_DE_LINGUAGEM
        .iter()
        .find(|(_, marca)| marca.is_match(codigo))
        .map_or(SEM_LINGUAGEM, |(linguagem, _)| linguagem)
}

/// O que o colar de um texto põe no campo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Colagem {
    /// O código cercado de crases, com a linguagem, numa linha própria (W `colarComoCodigo`).
    Codigo { linguagem: String, bloco: String },
    /// O texto como estava, sem formatação.
    Texto(String),
    /// O texto longo ([`texto_longo`]): abre a janela "Inserir código" já preenchida, com a
    /// linguagem provável (W `sugerirCodigo`: o `markdown` com blocos de crases dentro, o `texto`
    /// no desenho ASCII). O `codigo` vai sem as quebras do fim; o "Cancelar" da janela o cola como
    /// estava.
    Longo { linguagem: String, codigo: String },
}

impl Colagem {
    /// O texto que entra no campo, no cursor (o do longo: o "Cancelar" da janela).
    pub fn texto(&self) -> &str {
        match self {
            Self::Codigo { bloco, .. } => bloco,
            Self::Texto(texto) => texto,
            Self::Longo { codigo, .. } => codigo,
        }
    }
}

/// A linha só de crases que abre um bloco (W `/^`{3}/m`): o texto com ela é Markdown.
fn tem_bloco_de_crases(texto: &str) -> bool {
    texto.split('\n').any(|linha| linha.starts_with("```"))
}

/// O que colar `texto` põe no campo (W `aoColarNoChat`, a parte do texto), com o campo vazio ou
/// não (`campo_vazio`): o código vai cercado ([`parece_codigo`]), numa linha própria (depois de
/// uma quebra, se o campo já tem algo) e com uma quebra no fim; o longo ([`texto_longo`], que no
/// web abre a janela "Inserir código") e o resto vão como estavam. As quebras do Windows (`\r\n`)
/// viram `\n`, como o campo faz com o digitado. A tabela (do Excel, do Sheets, um CSV; MSG-26,
/// 7.32) vem antes de tudo, como no web, e entra do mesmo jeito do código, cercada com o `tsv` ou
/// o `csv` ([`parece_tabela`]), mesmo longa: a bolha a mostra como tabela.
pub fn colagem_de_texto(texto: &str, campo_vazio: bool) -> Colagem {
    let texto = texto.replace("\r\n", "\n");
    if let Some(colada) = parece_tabela(&texto) {
        let cerca = cerca_de_codigo(&colada.tabela);
        let antes = if campo_vazio { "" } else { "\n" };
        let bloco = format!("{antes}{cerca}{}\n{}\n{cerca}\n", colada.linguagem, colada.tabela);
        return Colagem::Codigo {
            linguagem: colada.linguagem,
            bloco,
        };
    }
    if texto_longo(&texto) {
        // W `sugerirCodigo`.
        let codigo = texto.trim_end_matches('\n').to_owned();
        let linguagem = if tem_bloco_de_crases(&codigo) {
            "markdown"
        } else if e_desenho_ascii(&codigo) {
            SEM_LINGUAGEM
        } else {
            linguagem_provavel(&codigo)
        };
        return Colagem::Longo {
            linguagem: linguagem.to_owned(),
            codigo,
        };
    }
    if !parece_codigo(&texto) {
        return Colagem::Texto(texto);
    }
    let linguagem = if e_desenho_ascii(&texto) {
        SEM_LINGUAGEM
    } else {
        linguagem_provavel(&texto)
    };
    let cerca = cerca_de_codigo(&texto);
    let antes = if campo_vazio { "" } else { "\n" };
    let bloco = format!("{antes}{cerca}{linguagem}\n{}\n{cerca}\n", texto.trim_end_matches('\n'));
    Colagem::Codigo {
        linguagem: linguagem.to_string(),
        bloco,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// `n` linhas de texto comum (W `linhas`, no teste do `codeBlocks`).
    fn linhas(n: usize) -> String {
        (1..=n)
            .map(|i| format!("Linha {i} do texto."))
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn os_padroes_constantes_compilam() {
        for padrao in [
            &DESENHO_ASCII,
            &LINHA_CODIGO,
            &SINAL_FORTE,
            &COMANDO_TERMINAL,
            &JA_FORMATADO,
            &COMECO_DE_JSON,
        ] {
            LazyLock::force(padrao);
        }
        assert_eq!(MARCAS_DE_LINGUAGEM.len(), 9);
    }

    // Os testes do `pareceCodigo` do web (`tests/unit/codeBlocks.test.ts`), um a um.

    #[test]
    fn codigo_colado() {
        assert!(parece_codigo("function soma(a, b) {\n  return a + b;\n}"));
    }

    #[test]
    fn comandos_de_terminal() {
        assert!(parece_codigo("cd projeto\nnpm install"));
    }

    #[test]
    fn texto_comum_em_varias_linhas() {
        assert!(!parece_codigo("Oi, tudo bem?\nAmanhã a gente conversa."));
    }

    #[test]
    fn texto_longo_mais_de_10_linhas_sem_contar_as_vazias_do_fim_com_ou_sem_blocos_dentro() {
        assert!(texto_longo(&linhas(11)));
        assert!(!texto_longo(&(linhas(10) + "\n\n")));
        assert!(texto_longo(
            &("Exemplo:\n```js\nconst a = 1\n```\n".to_string() + &linhas(160))
        ));
        let com_cr = linhas(5).replace('\n', "\r\n") + "\r\n" + &linhas(8).replace('\n', "\r\n");
        assert!(texto_longo(&com_cr));
        // Texto comum longo não é tratado como código direto: só a sugestão.
        assert!(!parece_codigo(&linhas(11)));
    }

    #[test]
    fn uma_linha_so_nunca_e_codigo() {
        assert!(!parece_codigo("const a = 1;"));
    }

    #[test]
    fn ja_formatado_com_crases_nao_e_tratado_de_novo() {
        assert!(!parece_codigo("```\nconst a = 1;\n```"));
        // A crase no meio da linha não conta como formatado.
        assert!(parece_codigo("const a = '```';\nconst b = 2;"));
    }

    #[test]
    fn desenho_de_arvore() {
        assert!(parece_codigo("src\n├── main.ts\n└── App.vue"));
        assert!(e_desenho_ascii("└── App.vue"));
        assert!(e_desenho_ascii("+---+---+\n| a | b |"));
        assert!(!e_desenho_ascii("a + b = c"));
    }

    #[test]
    fn a_cerca_tem_no_minimo_tres_crases_e_uma_a_mais_que_a_maior_de_dentro() {
        assert_eq!(cerca_de_codigo("sem crases"), "```");
        assert_eq!(cerca_de_codigo("tem ```` quatro"), "`````");
        assert_eq!(cerca_de_codigo("`a` e ``b``"), "```");
    }

    // O resto das regras, além dos testes do web.

    #[test]
    fn a_lista_indentada_sem_sinal_forte_nao_e_codigo() {
        // Metade das linhas com cara (a indentação), mas nenhum sinal forte.
        assert!(!parece_codigo("Compras:\n  arroz\n  feijão\n  café"));
        // Com o sinal forte (a chamada de função), é.
        assert!(parece_codigo("Compras:\n  arroz()\n  feijão\n  café"));
    }

    #[test]
    fn so_uma_linha_com_cara_nao_basta_nem_menos_da_metade() {
        // Uma linha com cara de duas: precisa de duas.
        assert!(!parece_codigo("Veja isto:\nconst a = 1;"));
        // Duas de cinco com cara: menos da metade.
        assert!(!parece_codigo("um\ndois\ntrês\nconst a = 1;\nconst b = 2;"));
        // Duas de quatro: a metade basta.
        assert!(parece_codigo("um\ndois\nconst a = 1;\nconst b = 2;"));
    }

    #[test]
    fn as_linhas_em_branco_nao_contam() {
        assert!(parece_codigo("const a = 1;\n\n\n   \nconst b = 2;"));
    }

    #[test]
    fn as_palavras_reservadas_so_no_comeco_de_uma_palavra() {
        // "iffy" e "format" não são `if` nem `for`; sem o sinal forte, também não.
        assert!(!parece_codigo("iffy\nformat"));
        assert!(parece_codigo("if (a) x = 1;\nfor (b) y = 2;"));
    }

    #[test]
    fn o_comando_de_terminal_com_o_cifrao() {
        assert!(parece_codigo("$ git status\n$ git pull"));
        // O comando sem o espaço depois não é o comando.
        assert!(!parece_codigo("cdrom\nlsof"));
    }

    #[test]
    fn a_linguagem_pelas_marcas_na_ordem_do_web() {
        assert_eq!(linguagem_provavel("{\n  \"a\": 1\n}"), "json");
        assert_eq!(linguagem_provavel("[1,\n 2]"), "json");
        // O JSON quebrado não é JSON (e o `{` sozinho não casa marca nenhuma).
        assert_eq!(linguagem_provavel("{\n  \"a\": \n"), SEM_LINGUAGEM);
        assert_eq!(linguagem_provavel("<div>\n  <p>oi</p>\n</div>"), "html");
        assert_eq!(linguagem_provavel("SELECT nome\nFROM usuario;"), "sql");
        assert_eq!(linguagem_provavel("procedure Teste;\nbegin\n  x := 1;\nend;"), "pascal");
        assert_eq!(linguagem_provavel("public class Teste {\n}"), "csharp");
        assert_eq!(linguagem_provavel("using System;\nvar a = 1;"), "csharp");
        assert_eq!(
            linguagem_provavel("interface Pessoa {\n  nome: string;\n}"),
            "typescript"
        );
        assert_eq!(linguagem_provavel("def soma(a, b):\n    return a + b"), "python");
        assert_eq!(linguagem_provavel("const a = 1;\nconsole.log(a);"), "javascript");
        assert_eq!(linguagem_provavel(".botao {\n  color: red;\n}"), "css");
        assert_eq!(linguagem_provavel("cd projeto\nnpm install"), "bash");
        assert_eq!(linguagem_provavel("x := 1\ny := 2"), SEM_LINGUAGEM);
        // A ordem: o `function` do Pascal com `begin` antes do JavaScript.
        assert_eq!(linguagem_provavel("function Soma: Integer;\nbegin\nend;"), "pascal");
    }

    #[test]
    fn o_codigo_colado_vai_cercado_com_a_linguagem_numa_linha_propria() {
        let codigo = "function soma(a, b) {\n  return a + b;\n}\n\n";
        assert_eq!(
            colagem_de_texto(codigo, true),
            Colagem::Codigo {
                linguagem: "javascript".into(),
                bloco: "```javascript\nfunction soma(a, b) {\n  return a + b;\n}\n```\n".into(),
            }
        );
        // Com algo no campo, uma quebra antes.
        assert_eq!(
            colagem_de_texto("cd projeto\nnpm install", false).texto(),
            "\n```bash\ncd projeto\nnpm install\n```\n"
        );
        // O desenho é "texto", mesmo com marca de outra linguagem.
        assert_eq!(
            colagem_de_texto("src\n├── main.ts\n└── App.vue", true).texto(),
            "```texto\nsrc\n├── main.ts\n└── App.vue\n```\n"
        );
        // A cerca maior que as crases de dentro.
        assert_eq!(
            colagem_de_texto("const a = '```';\nconst b = 2;", true).texto(),
            "````javascript\nconst a = '```';\nconst b = 2;\n````\n"
        );
    }

    #[test]
    fn as_quebras_do_windows_viram_as_do_campo() {
        assert_eq!(
            colagem_de_texto("cd projeto\r\nnpm install\r\n", true).texto(),
            "```bash\ncd projeto\nnpm install\n```\n"
        );
        assert_eq!(
            colagem_de_texto("Oi,\r\ntudo bem?", true),
            Colagem::Texto("Oi,\ntudo bem?".into())
        );
    }

    #[test]
    fn a_tabela_colada_vai_cercada_com_tsv_ou_csv_antes_do_codigo_e_do_longo() {
        // Do Excel (com os tabs e o CRLF do Windows), no campo vazio.
        assert_eq!(
            colagem_de_texto("Nome\tIdade\r\nAna\t30\r\n", true),
            Colagem::Codigo {
                linguagem: "tsv".into(),
                bloco: "```tsv\nNome\tIdade\nAna\t30\n```\n".into(),
            }
        );
        // O CSV do Excel em português, no campo que já tem texto: numa linha própria.
        assert_eq!(
            colagem_de_texto("nome;valor\nA;1,5", false).texto(),
            "\n```csv\nnome;valor\nA;1,5\n```\n"
        );
        // A longa continua tabela: no web, a tabela vem antes do "Inserir código".
        let longa = std::iter::once("item\tqtd".to_owned())
            .chain((1..=12).map(|i| format!("item {i}\t{i}")))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(texto_longo(&longa));
        assert_eq!(
            colagem_de_texto(&longa, true).texto(),
            format!("```tsv\n{longa}\n```\n")
        );
        // A frase com vírgula não é tabela.
        assert_eq!(
            colagem_de_texto("Oi, tudo bem?\nSim, e você?", true),
            Colagem::Texto("Oi, tudo bem?\nSim, e você?".into())
        );
    }

    #[test]
    fn o_texto_comum_e_o_longo_vao_como_estavam() {
        assert_eq!(
            colagem_de_texto("Oi, @[Ana](7)!\nAté amanhã.", false),
            Colagem::Texto("Oi, @[Ana](7)!\nAté amanhã.".into())
        );
        // O longo, mesmo com cara de código, abre a janela "Inserir código" (7.29, W
        // `sugerirCodigo`), sem as quebras do fim e com a linguagem provável.
        let longo = (1..=11)
            .map(|i| format!("const a{i} = {i};"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(parece_codigo(&longo));
        assert_eq!(
            colagem_de_texto(&format!("{longo}\n\n"), true),
            Colagem::Longo {
                linguagem: linguagem_provavel(&longo).into(),
                codigo: longo.clone(),
            }
        );
        // O "Cancelar" cola o texto como estava (sem as quebras do fim).
        assert_eq!(colagem_de_texto(&longo, false).texto(), longo);
    }

    #[test]
    fn o_texto_longo_abre_a_janela_com_a_linguagem_do_web() {
        // Texto comum longo: a janela também, como sugestão, com o "texto".
        let conversa = (1..=12)
            .map(|i| format!("linha {i} da conversa"))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(
            colagem_de_texto(&conversa, true),
            Colagem::Longo {
                linguagem: SEM_LINGUAGEM.into(),
                codigo: conversa.clone(),
            }
        );
        // Com um bloco de crases dentro, é Markdown.
        let markdown = format!("# Notas\n```js\nconst a = 1;\n```\n{conversa}");
        assert!(matches!(
            colagem_de_texto(&markdown, true),
            Colagem::Longo { linguagem, .. } if linguagem == "markdown"
        ));
        // O desenho ASCII fica "texto", mesmo com cara de código.
        let desenho = (1..=11).map(|_| "┌──┐ fn x() {}").collect::<Vec<_>>().join("\n");
        if e_desenho_ascii(&desenho) {
            assert!(matches!(
                colagem_de_texto(&desenho, true),
                Colagem::Longo { linguagem, .. } if linguagem == SEM_LINGUAGEM
            ));
        }
        // As quebras do Windows viram as do campo também no longo.
        let com_cr = conversa.replace('\n', "\r\n");
        assert_eq!(colagem_de_texto(&com_cr, true).texto(), conversa);
        // Dez linhas não é longo.
        let dez = (1..=10).map(|i| format!("linha {i}")).collect::<Vec<_>>().join("\n");
        assert_eq!(colagem_de_texto(&dez, true), Colagem::Texto(dez.clone()));
    }

    #[test]
    fn as_regras_do_teste_do_kotlin_no_android() {
        // `RegexNoAndroidTest`: o mesmo resultado no regex daqui.
        assert!(parece_codigo("function soma(a, b) {\n  return a + b;\n}"));
    }
}
