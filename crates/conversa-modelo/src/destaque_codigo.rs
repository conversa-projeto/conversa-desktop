//! O destaque de sintaxe dos blocos de código (TODO 7.14, FC-510, MSG-15; K `core/model`
//! `DestaqueCodigo.kt`, o porte do realce que o web faz com o highlight.js): um tokenizador leve,
//! sem biblioteca e sem regex, para as linguagens que o web registra: js/ts, python, sql, json,
//! xml/html, css, bash/sh, csharp/cs e pascal/delphi. As outras (texto, mermaid, markdown...)
//! ficam sem destaque.
//!
//! As posições dos trechos são em **bytes** do texto (o Kotlin conta em `Char`): o começo e o fim
//! caem sempre na fronteira de um caractere, e `&codigo[t.inicio..t.fim]` é o trecho.
//!
//! O bloco na bolha usa o realce do `Markdown` do Aylis (IR-03), que não conhece sql, xml/html,
//! css nem bash (IR-87): este é o realce do projeto, o que diz o que cada linguagem destaca, e o
//! que a bolha vai usar quando o Aylis aceitar as cores de fora.

/// O tipo de um trecho destacado (a cor vem do tema da tela).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TipoToken {
    PalavraChave,
    /// O texto entre aspas.
    Texto,
    Comentario,
    Numero,
    /// O nome da tag no XML/HTML.
    Tag,
    /// O nome do atributo no XML/HTML.
    Atributo,
}

/// Um trecho destacado: `inicio` inclusivo e `fim` exclusivo, em bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TokenCodigo {
    pub inicio: usize,
    pub fim: usize,
    pub tipo: TipoToken,
}

/// As regras de uma linguagem.
struct Linguagem {
    /// As palavras reservadas, em listas (a do TypeScript soma a do JavaScript).
    palavras: &'static [&'static [&'static str]],
    /// O que abre um comentário até o fim da linha.
    linha: &'static [&'static str],
    /// O que abre e o que fecha um comentário de bloco.
    blocos: &'static [(&'static str, &'static str)],
    aspas: &'static [char],
    /// As palavras valem sem diferença de maiúsculas (SQL e Pascal).
    sem_caixa: bool,
}

const PALAVRAS_JS: &[&str] = &[
    "break",
    "case",
    "catch",
    "class",
    "const",
    "continue",
    "debugger",
    "default",
    "delete",
    "do",
    "else",
    "export",
    "extends",
    "false",
    "finally",
    "for",
    "function",
    "if",
    "import",
    "in",
    "instanceof",
    "let",
    "new",
    "null",
    "return",
    "super",
    "switch",
    "this",
    "throw",
    "true",
    "try",
    "typeof",
    "undefined",
    "var",
    "void",
    "while",
    "with",
    "yield",
    "async",
    "await",
    "of",
    "static",
    "get",
    "set",
    "from",
    "as",
];

const PALAVRAS_SO_TS: &[&str] = &[
    "interface",
    "type",
    "enum",
    "implements",
    "private",
    "public",
    "protected",
    "readonly",
    "declare",
    "namespace",
    "abstract",
    "keyof",
    "any",
    "unknown",
    "never",
    "number",
    "string",
    "boolean",
    "is",
];

const ASPAS_JS: &[char] = &['"', '\'', '`'];
const ASPAS_COMUNS: &[char] = &['"', '\''];
const ASPA_SIMPLES: &[char] = &['\''];

static JS: Linguagem = Linguagem {
    palavras: &[PALAVRAS_JS],
    linha: &["//"],
    blocos: &[("/*", "*/")],
    aspas: ASPAS_JS,
    sem_caixa: false,
};

static TS: Linguagem = Linguagem {
    palavras: &[PALAVRAS_JS, PALAVRAS_SO_TS],
    linha: &["//"],
    blocos: &[("/*", "*/")],
    aspas: ASPAS_JS,
    sem_caixa: false,
};

static PYTHON: Linguagem = Linguagem {
    palavras: &[&[
        "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del", "elif", "else", "except",
        "False", "finally", "for", "from", "global", "if", "import", "in", "is", "lambda", "None", "nonlocal", "not",
        "or", "pass", "raise", "return", "True", "try", "while", "with", "yield", "self", "print",
    ]],
    linha: &["#"],
    blocos: &[],
    aspas: ASPAS_COMUNS,
    sem_caixa: false,
};

static SQL: Linguagem = Linguagem {
    palavras: &[&[
        "select",
        "from",
        "where",
        "and",
        "or",
        "not",
        "insert",
        "into",
        "values",
        "update",
        "set",
        "delete",
        "create",
        "table",
        "drop",
        "alter",
        "add",
        "join",
        "inner",
        "left",
        "right",
        "outer",
        "on",
        "as",
        "group",
        "by",
        "order",
        "having",
        "limit",
        "offset",
        "distinct",
        "null",
        "is",
        "in",
        "like",
        "between",
        "union",
        "all",
        "case",
        "when",
        "then",
        "else",
        "end",
        "primary",
        "key",
        "foreign",
        "references",
        "index",
        "default",
        "exists",
        "asc",
        "desc",
        "count",
        "returning",
        "with",
        "lateral",
        "coalesce",
        "true",
        "false",
    ]],
    linha: &["--"],
    blocos: &[("/*", "*/")],
    aspas: ASPA_SIMPLES,
    sem_caixa: true,
};

static JSON: Linguagem = Linguagem {
    palavras: &[&["true", "false", "null"]],
    linha: &[],
    blocos: &[],
    aspas: &['"'],
    sem_caixa: false,
};

static CSS: Linguagem = Linguagem {
    palavras: &[&["important", "inherit", "initial", "none", "auto"]],
    linha: &[],
    blocos: &[("/*", "*/")],
    aspas: ASPAS_COMUNS,
    sem_caixa: false,
};

static BASH: Linguagem = Linguagem {
    palavras: &[&[
        "if", "then", "else", "elif", "fi", "for", "in", "do", "done", "while", "until", "case", "esac", "function",
        "return", "export", "local", "echo", "exit", "cd", "set", "unset", "source", "sudo", "true", "false",
    ]],
    linha: &["#"],
    blocos: &[],
    aspas: ASPAS_COMUNS,
    sem_caixa: false,
};

static CSHARP: Linguagem = Linguagem {
    palavras: &[&[
        "abstract",
        "as",
        "async",
        "await",
        "base",
        "bool",
        "break",
        "case",
        "catch",
        "class",
        "const",
        "continue",
        "decimal",
        "default",
        "do",
        "double",
        "else",
        "enum",
        "false",
        "finally",
        "float",
        "for",
        "foreach",
        "if",
        "in",
        "int",
        "interface",
        "internal",
        "is",
        "long",
        "namespace",
        "new",
        "null",
        "object",
        "out",
        "override",
        "private",
        "protected",
        "public",
        "readonly",
        "ref",
        "return",
        "sealed",
        "static",
        "string",
        "struct",
        "switch",
        "this",
        "throw",
        "true",
        "try",
        "using",
        "var",
        "virtual",
        "void",
        "while",
        "get",
        "set",
    ]],
    linha: &["//"],
    blocos: &[("/*", "*/")],
    aspas: ASPAS_COMUNS,
    sem_caixa: false,
};

static PASCAL: Linguagem = Linguagem {
    palavras: &[&[
        "and",
        "array",
        "as",
        "begin",
        "case",
        "class",
        "const",
        "constructor",
        "destructor",
        "div",
        "do",
        "downto",
        "else",
        "end",
        "except",
        "false",
        "finally",
        "for",
        "function",
        "if",
        "implementation",
        "in",
        "inherited",
        "interface",
        "is",
        "mod",
        "nil",
        "not",
        "of",
        "or",
        "private",
        "procedure",
        "program",
        "property",
        "protected",
        "public",
        "published",
        "raise",
        "record",
        "repeat",
        "result",
        "self",
        "set",
        "string",
        "then",
        "to",
        "true",
        "try",
        "type",
        "unit",
        "until",
        "uses",
        "var",
        "while",
        "with",
        "integer",
        "boolean",
    ]],
    linha: &["//"],
    blocos: &[("{", "}"), ("(*", "*)")],
    aspas: ASPA_SIMPLES,
    sem_caixa: true,
};

/// As regras da linguagem pelo nome da cerca, sem diferença de maiúsculas (o XML/HTML tem o
/// tokenizador próprio: [`destacar_xml`]).
fn linguagem_de(nome: Option<&str>) -> Option<&'static Linguagem> {
    Some(match nome?.to_lowercase().as_str() {
        "javascript" | "js" => &JS,
        "typescript" | "ts" => &TS,
        "python" | "py" => &PYTHON,
        "sql" => &SQL,
        "json" => &JSON,
        "css" => &CSS,
        "bash" | "sh" => &BASH,
        "csharp" | "cs" => &CSHARP,
        "pascal" | "delphi" => &PASCAL,
        _ => return None,
    })
}

/// A cerca é de XML ou HTML.
fn eh_xml(nome: Option<&str>) -> bool {
    nome.is_some_and(|n| n.eq_ignore_ascii_case("xml") || n.eq_ignore_ascii_case("html"))
}

/// A linguagem tem destaque (o XML/HTML também)? As outras aparecem sem cor.
pub fn tem_destaque(linguagem: Option<&str>) -> bool {
    linguagem_de(linguagem).is_some() || eh_xml(linguagem)
}

/// ```` ```md ```` e ```` ```markdown ````: o bloco aparece formatado (W
/// `composables/useMarkdown.ts`, `ehLinguagemMarkdown`; K `ehLinguagemMarkdown`).
pub fn eh_linguagem_markdown(linguagem: Option<&str>) -> bool {
    linguagem.is_some_and(|l| l.eq_ignore_ascii_case("md") || l.eq_ignore_ascii_case("markdown"))
}

/// ```` ```mermaid ````: o bloco é um diagrama (W `useMermaid.ts`; K `ehLinguagemMermaid`).
pub fn eh_linguagem_mermaid(linguagem: Option<&str>) -> bool {
    linguagem.is_some_and(|l| l.eq_ignore_ascii_case("mermaid"))
}

/// O nome no cabeçalho do bloco: a linguagem da cerca ou, sem ela, "code" (W `MessageContent.vue`;
/// K `BlocoCodigo`).
pub fn rotulo_da_linguagem(linguagem: Option<&str>) -> &str {
    linguagem.filter(|l| !l.is_empty()).unwrap_or("code")
}

/// Os trechos destacados de `codigo`, em ordem e sem sobreposição (K `destacarCodigo`).
pub fn destacar_codigo(codigo: &str, linguagem: Option<&str>) -> Vec<TokenCodigo> {
    if eh_xml(linguagem) {
        return destacar_xml(codigo);
    }
    let Some(lingua) = linguagem_de(linguagem) else {
        return Vec::new();
    };
    let mut tokens = Vec::new();
    let mut i = 0;
    while let Some(c) = codigo[i..].chars().next() {
        let resto = &codigo[i..];
        let bloco = lingua.blocos.iter().find(|(abre, _)| resto.starts_with(abre));
        if lingua.linha.iter().any(|abre| resto.starts_with(abre)) {
            let fim = resto.find('\n').map_or(codigo.len(), |quebra| i + quebra);
            tokens.push(token(i, fim, TipoToken::Comentario));
            i = fim;
        } else if let Some((abre, fecha)) = bloco {
            let depois = i + abre.len();
            let fim = codigo[depois..]
                .find(fecha)
                .map_or(codigo.len(), |posicao| depois + posicao + fecha.len());
            tokens.push(token(i, fim, TipoToken::Comentario));
            i = fim;
        } else if lingua.aspas.contains(&c) {
            let fim = fim_do_texto(codigo, i, c);
            tokens.push(token(i, fim, TipoToken::Texto));
            i = fim;
        } else if c.is_ascii_digit() && !codigo[..i].chars().next_back().is_some_and(parte_de_nome) {
            let fim = i + 1 + medir(&codigo[i + 1..], |d| d.is_alphanumeric() || d == '.' || d == '_');
            tokens.push(token(i, fim, TipoToken::Numero));
            i = fim;
        } else if inicio_de_nome(c) {
            let depois = i + c.len_utf8();
            let fim = depois + medir(&codigo[depois..], parte_de_nome);
            let palavra = &codigo[i..fim];
            let chave = if lingua.sem_caixa {
                let minuscula = palavra.to_lowercase();
                lingua.palavras.iter().any(|lista| lista.contains(&minuscula.as_str()))
            } else {
                lingua.palavras.iter().any(|lista| lista.contains(&palavra))
            };
            if chave {
                tokens.push(token(i, fim, TipoToken::PalavraChave));
            }
            i = fim;
        } else {
            i += c.len_utf8();
        }
    }
    tokens
}

fn token(inicio: usize, fim: usize, tipo: TipoToken) -> TokenCodigo {
    TokenCodigo { inicio, fim, tipo }
}

/// Quantos bytes do começo de `texto` passam em `aceita`.
fn medir(texto: &str, aceita: impl Fn(char) -> bool) -> usize {
    texto.chars().take_while(|&c| aceita(c)).map(char::len_utf8).sum()
}

/// O fim de um texto entre aspas (com a aspa do fim): a `\` escapa o caractere seguinte; sem
/// fechar, vai até o fim da linha (a crase do JavaScript, até o fim do código).
fn fim_do_texto(codigo: &str, inicio: usize, aspa: char) -> usize {
    let mut i = inicio + aspa.len_utf8();
    while let Some(c) = codigo[i..].chars().next() {
        if c == '\\' {
            i += 1;
            match codigo[i..].chars().next() {
                Some(escapado) => i += escapado.len_utf8(),
                None => return codigo.len(),
            }
            continue;
        }
        if c == aspa {
            return i + c.len_utf8();
        }
        if c == '\n' && aspa != '`' {
            return i;
        }
        i += c.len_utf8();
    }
    codigo.len()
}

fn inicio_de_nome(c: char) -> bool {
    c.is_alphabetic() || c == '_' || c == '$'
}

fn parte_de_nome(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '$'
}

/// XML/HTML: os comentários, o nome das tags, os atributos e os valores entre aspas.
fn destacar_xml(codigo: &str) -> Vec<TokenCodigo> {
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < codigo.len() {
        let resto = &codigo[i..];
        if resto.starts_with("<!--") {
            let fim = codigo[i + 4..]
                .find("-->")
                .map_or(codigo.len(), |posicao| i + 4 + posicao + 3);
            tokens.push(token(i, fim, TipoToken::Comentario));
            i = fim;
            continue;
        }
        if !resto.starts_with('<') {
            i += resto.chars().next().map_or(1, char::len_utf8);
            continue;
        }
        let mut j = i + 1;
        if matches!(codigo.as_bytes().get(j), Some(b'/' | b'?' | b'!')) {
            j += 1;
        }
        let inicio_do_nome = j;
        j += medir(&codigo[j..], |c| parte_de_nome(c) || matches!(c, '-' | ':' | '.'));
        if j == inicio_do_nome {
            i += 1;
            continue;
        }
        tokens.push(token(inicio_do_nome, j, TipoToken::Tag));
        // Dentro da tag, até o ">": os atributos e os valores.
        while let Some(c) = codigo[j..].chars().next() {
            if c == '>' {
                break;
            }
            if c == '"' || c == '\'' {
                let fim = codigo[j + 1..]
                    .find(c)
                    .map_or(codigo.len(), |posicao| j + 1 + posicao + 1);
                tokens.push(token(j, fim, TipoToken::Texto));
                j = fim;
            } else if inicio_de_nome(c) {
                let depois = j + c.len_utf8();
                let fim = depois + medir(&codigo[depois..], |d| parte_de_nome(d) || matches!(d, '-' | ':'));
                tokens.push(token(j, fim, TipoToken::Atributo));
                j = fim;
            } else {
                j += c.len_utf8();
            }
        }
        // Depois do ">" (ou do fim do código, e aí o laço acaba).
        i = j + 1;
    }
    tokens
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Os trechos como texto, com o tipo (o `trechos` do teste do Kotlin).
    fn trechos<'a>(codigo: &'a str, linguagem: Option<&str>) -> Vec<(&'a str, TipoToken)> {
        destacar_codigo(codigo, linguagem)
            .into_iter()
            .map(|t| (&codigo[t.inicio..t.fim], t.tipo))
            .collect()
    }

    // Os testes do `DestaqueCodigoTest.kt`, um a um.

    #[test]
    fn javascript_palavras_texto_numero_e_comentarios() {
        let codigo = "const x = 'a // b' + 42 // fim\n/* bloco */ return `t`";
        assert_eq!(
            trechos(codigo, Some("js")),
            vec![
                ("const", TipoToken::PalavraChave),
                ("'a // b'", TipoToken::Texto),
                ("42", TipoToken::Numero),
                ("// fim", TipoToken::Comentario),
                ("/* bloco */", TipoToken::Comentario),
                ("return", TipoToken::PalavraChave),
                ("`t`", TipoToken::Texto),
            ]
        );
    }

    #[test]
    fn numero_colado_num_nome_nao_e_numero_e_aspas_escapadas_continuam_o_texto() {
        assert_eq!(
            trechos("let v2 = \"a\\\"b\"", Some("ts")),
            vec![("let", TipoToken::PalavraChave), ("\"a\\\"b\"", TipoToken::Texto)]
        );
    }

    #[test]
    fn sql_e_pascal_sem_diferenciar_maiusculas() {
        let sql: Vec<&str> = trechos("SELECT id FROM t -- x", Some("sql"))
            .into_iter()
            .map(|(t, _)| t)
            .collect();
        assert_eq!(sql, vec!["SELECT", "FROM", "-- x"]);
        let pascal: Vec<TipoToken> = trechos("Begin { c } (* d *) End;", Some("delphi"))
            .into_iter()
            .map(|(_, tipo)| tipo)
            .collect();
        assert_eq!(
            pascal,
            vec![
                TipoToken::PalavraChave,
                TipoToken::Comentario,
                TipoToken::Comentario,
                TipoToken::PalavraChave
            ]
        );
    }

    #[test]
    fn python_e_bash_com_comentario_de_cerquilha() {
        let python: Vec<&str> = trechos("def f(): # oi", Some("python"))
            .into_iter()
            .map(|(t, _)| t)
            .collect();
        assert_eq!(python, vec!["def", "# oi"]);
        let bash: Vec<TipoToken> = trechos("echo \"x\" # y", Some("sh"))
            .into_iter()
            .map(|(_, tipo)| tipo)
            .collect();
        assert_eq!(
            bash,
            vec![TipoToken::PalavraChave, TipoToken::Texto, TipoToken::Comentario]
        );
    }

    #[test]
    fn xml_tag_atributo_valor_e_comentario() {
        assert_eq!(
            trechos("<!-- c --><a href=\"x\">t</a>", Some("html")),
            vec![
                ("<!-- c -->", TipoToken::Comentario),
                ("a", TipoToken::Tag),
                ("href", TipoToken::Atributo),
                ("\"x\"", TipoToken::Texto),
                ("a", TipoToken::Tag),
            ]
        );
    }

    #[test]
    fn linguagem_sem_destaque_nao_marca_nada() {
        assert!(destacar_codigo("const x = 1", Some("mermaid")).is_empty());
        assert!(destacar_codigo("const x = 1", None).is_empty());
        assert!(tem_destaque(Some("JSON")));
        assert!(tem_destaque(Some("Html")));
        assert!(!tem_destaque(Some("markdown")));
        assert!(!tem_destaque(None));
        assert!(eh_linguagem_markdown(Some("MD")));
        assert!(eh_linguagem_markdown(Some("markdown")));
        assert!(!eh_linguagem_markdown(Some("mermaid")));
        assert!(!eh_linguagem_markdown(None));
        assert!(eh_linguagem_mermaid(Some("Mermaid")));
        assert!(!eh_linguagem_mermaid(Some("md")));
    }

    #[test]
    fn texto_sem_fechar_para_no_fim_da_linha() {
        assert_eq!(
            trechos("x = 'aberto\ny = 1", Some("py")),
            vec![("'aberto", TipoToken::Texto), ("1", TipoToken::Numero)]
        );
    }

    // Os casos a mais daqui: os acentos (as posições em bytes) e as pontas do código.

    #[test]
    fn as_posicoes_sao_em_bytes_e_os_acentos_nao_quebram() {
        let codigo = "const ação = 'olá' // é";
        assert_eq!(
            trechos(codigo, Some("javascript")),
            vec![
                ("const", TipoToken::PalavraChave),
                ("'olá'", TipoToken::Texto),
                ("// é", TipoToken::Comentario),
            ]
        );
        // O nome acentuado é um nome só (não vira palavra reservada pela metade).
        assert_eq!(trechos("seleção = 1", Some("sql")), vec![("1", TipoToken::Numero)]);
    }

    #[test]
    fn as_pontas_do_codigo() {
        // O comentário de bloco sem fechar vai até o fim; a barra no fim do texto também.
        assert_eq!(
            trechos("a /* sem fim", Some("cs")),
            vec![("/* sem fim", TipoToken::Comentario)]
        );
        assert_eq!(trechos("'a\\", Some("js")), vec![("'a\\", TipoToken::Texto)]);
        // A crase do JavaScript atravessa as linhas; a aspa comum para na quebra.
        assert_eq!(trechos("`a\nb`", Some("js")), vec![("`a\nb`", TipoToken::Texto)]);
        // O número com ponto e sufixo; o número depois de um nome não é número.
        assert_eq!(trechos("1.5e3 x1", Some("json")), vec![("1.5e3", TipoToken::Numero)]);
        // A palavra do TypeScript não vale no JavaScript.
        assert!(trechos("interface", Some("js")).is_empty());
        assert_eq!(
            trechos("interface", Some("TS")),
            vec![("interface", TipoToken::PalavraChave)]
        );
        // O texto vazio e o "<" sem tag.
        assert!(destacar_codigo("", Some("js")).is_empty());
        assert!(trechos("a < b <", Some("xml")).is_empty());
        // A tag sem fechar: o nome e os atributos até o fim.
        assert_eq!(
            trechos("<div class", Some("xml")),
            vec![("div", TipoToken::Tag), ("class", TipoToken::Atributo)]
        );
    }

    #[test]
    fn o_rotulo_do_cabecalho() {
        assert_eq!(rotulo_da_linguagem(Some("ts")), "ts");
        assert_eq!(rotulo_da_linguagem(None), "code");
        assert_eq!(rotulo_da_linguagem(Some("")), "code");
    }
}
