//! Tabelas CSV e TSV nas mensagens (TODO 7.32, FC-529, MSG-26; W `utils/tabelaCsv.ts`; K
//! `core/model` `TabelaCsv.kt`): o bloco ```` ```csv ```` / ```` ```tsv ```` guarda os dados
//! originais (é o que o "Copiar" copia) e aparece como tabela.
//!
//! - [`ler_tabela`]: as linhas e as células, com as aspas do CSV (`"a;b"`, `"com ""aspas"""` e a
//!   quebra de linha dentro das aspas, que o Excel copia da célula com Enter);
//! - [`separador_csv`]: o `;` do Excel em português ou a vírgula;
//! - [`montar_tabela`]: a tabela pronta para desenhar, como o Kotlin (o cabeçalho, as linhas curtas
//!   completadas e as colunas de números à direita);
//! - [`tabela_para_markdown`]: a mesma tabela em Markdown (GFM), como o web, para o `Markdown` do
//!   Aylis desenhar no bloco de código (o terceiro visual dele, com a 7.14);
//! - [`parece_tabela`]: o texto colado que é uma tabela (do Excel, do Sheets, um CSV) entra como
//!   o bloco ```` ```tsv ```` / ```` ```csv ```` ([`crate::parece_codigo::colagem_de_texto`]).
//!
//! Sem `regex`: os padrões são poucos e a leitura à mão segue o web passo a passo.

use crate::parece_codigo::parece_codigo;

/// A linguagem do bloco é de tabela: `csv` ou `tsv`, sem diferença de maiúsculas.
pub fn eh_linguagem_tabela(linguagem: Option<&str>) -> bool {
    linguagem.is_some_and(|l| l.eq_ignore_ascii_case("csv") || l.eq_ignore_ascii_case("tsv"))
}

/// As linhas e as células de `texto`, separadas por `separador`, respeitando as aspas do CSV:
/// `"x;y"`, `"com ""aspas"""` e a quebra de linha dentro das aspas. As quebras do Windows (`\r\n`)
/// e a sozinha (`\r`) também terminam a linha. As linhas vazias (só espaços) ficam de fora.
pub fn ler_tabela(texto: &str, separador: char) -> Vec<Vec<String>> {
    let mut linhas = Vec::new();
    let mut linha: Vec<String> = Vec::new();
    let mut celula = String::new();
    let mut aspas = false;
    let mut inicio_celula = true;
    let mut caracteres = texto.chars().peekable();
    while let Some(c) = caracteres.next() {
        if aspas {
            if c == '"' {
                if caracteres.peek() == Some(&'"') {
                    celula.push('"');
                    caracteres.next();
                } else {
                    aspas = false;
                }
            } else {
                celula.push(c);
            }
            continue;
        }
        if c == '"' && inicio_celula {
            aspas = true;
            inicio_celula = false;
        } else if c == separador {
            linha.push(std::mem::take(&mut celula));
            inicio_celula = true;
        } else if c == '\n' || c == '\r' {
            if c == '\r' && caracteres.peek() == Some(&'\n') {
                caracteres.next();
            }
            fechar_linha(&mut linhas, &mut linha, &mut celula);
            inicio_celula = true;
        } else {
            celula.push(c);
            inicio_celula = false;
        }
    }
    if !celula.is_empty() || !linha.is_empty() {
        fechar_linha(&mut linhas, &mut linha, &mut celula);
    }
    linhas
}

/// Fecha a `linha` com a `celula` de agora: entra em `linhas` se alguma célula tem algo além de
/// espaços.
fn fechar_linha(linhas: &mut Vec<Vec<String>>, linha: &mut Vec<String>, celula: &mut String) {
    linha.push(std::mem::take(celula));
    let fechada = std::mem::take(linha);
    if fechada.iter().any(|c| !c.trim().is_empty()) {
        linhas.push(fechada);
    }
}

/// Todas as linhas com o mesmo número de colunas, no mínimo duas.
fn colunas_iguais(linhas: &[Vec<String>]) -> bool {
    let colunas = linhas.first().map_or(0, Vec::len);
    colunas >= 2 && linhas.iter().all(|l| l.len() == colunas)
}

/// O separador do CSV: o `;` (o Excel em português) ou a vírgula, o que der as mesmas colunas em
/// todas as linhas; no empate, o que der mais colunas na primeira linha (e, aí, o `;`).
pub fn separador_csv(texto: &str) -> char {
    let ponto_e_virgula = ler_tabela(texto, ';');
    let virgula = ler_tabela(texto, ',');
    let ok_pv = colunas_iguais(&ponto_e_virgula);
    let ok_v = colunas_iguais(&virgula);
    if ok_pv != ok_v {
        return if ok_pv { ';' } else { ',' };
    }
    if ponto_e_virgula.first().map_or(0, Vec::len) >= virgula.first().map_or(0, Vec::len) {
        ';'
    } else {
        ','
    }
}

/// O separador do bloco: o tab no `tsv`; no `csv`, o [`separador_csv`].
fn separador_da(linguagem: &str, texto: &str) -> char {
    if linguagem.eq_ignore_ascii_case("tsv") {
        '\t'
    } else {
        separador_csv(texto)
    }
}

/// O espaço que pode aparecer num número de tabela: o comum, o tab e os não separáveis que o
/// Excel põe nos milhares (`\u{A0}` e `\u{202F}`).
fn espaco_de_numero(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\u{A0}' | '\u{202F}')
}

/// Número, valor em reais ou porcentagem (o `[-+]?(R\$\s*)?\d[\d.,\s]*%?` do web, inteiro): a
/// coluna só com eles fica à direita.
pub fn eh_numero_de_tabela(valor: &str) -> bool {
    let mut resto = valor.strip_prefix(['-', '+']).unwrap_or(valor);
    if let Some(depois) = resto.strip_prefix("R$") {
        resto = depois.trim_start_matches(espaco_de_numero);
    }
    let resto = resto.strip_suffix('%').unwrap_or(resto);
    let mut caracteres = resto.chars();
    caracteres.next().is_some_and(|c| c.is_ascii_digit())
        && caracteres.all(|c| c.is_ascii_digit() || c == '.' || c == ',' || espaco_de_numero(c))
}

/// A tabela pronta para desenhar (K `TabelaDeDados`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabelaDeDados {
    /// A primeira linha.
    pub cabecalho: Vec<String>,
    /// As outras, todas com as colunas do cabeçalho.
    pub corpo: Vec<Vec<String>>,
    /// A coluna em que todo valor não vazio do corpo é número fica à direita.
    pub a_direita: Vec<bool>,
}

/// A tabela do bloco de `linguagem` (`csv` ou `tsv`): a primeira linha é o cabeçalho; as linhas
/// curtas ganham células vazias; as células perdem os espaços das pontas; a coluna em que todo
/// valor não vazio do corpo é número fica à direita (o cabeçalho não conta). Sem nada, `None`.
pub fn montar_tabela(texto: &str, linguagem: &str) -> Option<TabelaDeDados> {
    let linhas = ler_tabela(texto, separador_da(linguagem, texto));
    let colunas = linhas.iter().map(Vec::len).max().unwrap_or(0);
    if colunas == 0 {
        return None;
    }
    let mut completas = linhas.into_iter().map(|mut linha| {
        linha.resize(colunas, String::new());
        linha.into_iter().map(|c| c.trim().to_owned()).collect::<Vec<_>>()
    });
    let cabecalho = completas.next()?;
    let corpo: Vec<Vec<String>> = completas.collect();
    let a_direita = (0..colunas)
        .map(|i| {
            let mut valores = corpo
                .iter()
                .map(|linha| linha.get(i).map_or("", String::as_str))
                .filter(|v| !v.is_empty())
                .peekable();
            valores.peek().is_some() && valores.all(eh_numero_de_tabela)
        })
        .collect();
    Some(TabelaDeDados {
        cabecalho,
        corpo,
        a_direita,
    })
}

/// A tabela do bloco em Markdown (GFM; W `tabelaParaMarkdown`), para o `Markdown` do Aylis: a
/// linha do cabeçalho, a do alinhamento (`---:` na coluna de números) e as do corpo. O texto das
/// células aparece como é: a pontuação ASCII vai escapada, como na bolha (W1), e a quebra de linha
/// dentro da célula vira espaço (o web põe `<br>`, mas o `Markdown` do Aylis deixa o HTML de fora,
/// e as duas linhas se colariam). Sem nada, vazio.
pub fn tabela_para_markdown(texto: &str, linguagem: &str) -> String {
    let Some(tabela) = montar_tabela(texto, linguagem) else {
        return String::new();
    };
    let linha_md = |celulas: &[String]| {
        let mut linha = String::from("|");
        for celula in celulas {
            linha.push(' ');
            escapar_celula(celula, &mut linha);
            linha.push_str(" |");
        }
        linha
    };
    let mut linhas = vec![linha_md(tabela.cabecalho.as_slice())];
    let mut alinhamento = String::from("|");
    for direita in &tabela.a_direita {
        alinhamento.push_str(if *direita { " ---: |" } else { " --- |" });
    }
    linhas.push(alinhamento);
    linhas.extend(tabela.corpo.iter().map(|linha| linha_md(linha.as_slice())));
    linhas.join("\n")
}

/// A célula sem virar formatação: a pontuação ASCII com a barra (o CommonMark aceita antes de
/// qualquer uma; a `|` escapada fica dentro da célula) e as quebras como espaço.
fn escapar_celula(celula: &str, saida: &mut String) {
    let mut anterior_era_quebra = false;
    for c in celula.chars() {
        if c == '\r' || c == '\n' {
            if !anterior_era_quebra {
                saida.push(' ');
            }
            anterior_era_quebra = true;
            continue;
        }
        anterior_era_quebra = false;
        if c.is_ascii_punctuation() {
            saida.push('\\');
        }
        saida.push(c);
    }
}

/// O texto colado que é uma tabela (K `TabelaColada`): a linguagem (`csv` ou `tsv`) e o texto sem
/// as linhas vazias do começo nem os espaços do fim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabelaColada {
    pub linguagem: String,
    pub tabela: String,
}

/// O texto colado é uma tabela (W `pareceTabela`): duas linhas ou mais, todas com o mesmo número
/// de colunas (no mínimo duas). O tab é o que vem do Excel, do Sheets e das tabelas de páginas.
/// Com `;` ou vírgula, nenhuma célula pode começar com espaço (para "Oi, tudo bem?" não virar
/// tabela), nem o texto pode ter cerca de crases ou parecer código.
pub fn parece_tabela(texto: &str) -> Option<TabelaColada> {
    let tabela = texto
        .lines()
        .skip_while(|linha| linha.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n")
        .trim_end()
        .to_owned();
    if !tabela.contains('\n') {
        return None;
    }
    if tabela.contains('\t') {
        let linhas = ler_tabela(&tabela, '\t');
        return (linhas.len() >= 2 && colunas_iguais(&linhas)).then(|| TabelaColada {
            linguagem: "tsv".to_owned(),
            tabela,
        });
    }
    if tabela.lines().any(|linha| linha.starts_with("```")) || parece_codigo(&tabela) {
        return None;
    }
    let linhas = ler_tabela(&tabela, separador_csv(&tabela));
    if linhas.len() < 2 || !colunas_iguais(&linhas) {
        return None;
    }
    if linhas
        .iter()
        .any(|linha| linha.iter().any(|c| c.chars().next().is_some_and(char::is_whitespace)))
    {
        return None;
    }
    Some(TabelaColada {
        linguagem: "csv".to_owned(),
        tabela,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    // Os casos de `TabelaCsvTest.kt` (K) e de `tests/unit/tabelaCsv.test.ts` (W), um a um.

    fn exemplo() -> String {
        [
            "Teste\tResultado",
            "9998 liga para o 9996 registrado com o sip.js 0.21 (o do app)\t486 Busy Here depois de ~7 s",
            "9996 liga para o *43\tatende normalmente",
        ]
        .join("\n")
    }

    fn linhas(esperadas: &[&[&str]]) -> Vec<Vec<String>> {
        esperadas
            .iter()
            .map(|l| l.iter().map(|c| (*c).to_owned()).collect())
            .collect()
    }

    #[test]
    fn separa_linhas_e_celulas_e_ignora_linhas_vazias() {
        assert_eq!(ler_tabela("a;b\r\n\nc;d\n", ';'), linhas(&[&["a", "b"], &["c", "d"]]));
        // A linha só de espaços também fica de fora, e a quebra sozinha (`\r`) termina a linha.
        assert_eq!(ler_tabela("a;b\r  ;  \nc;d", ';'), linhas(&[&["a", "b"], &["c", "d"]]));
    }

    #[test]
    fn respeita_aspas_aspas_duplas_e_quebra_de_linha_dentro_delas() {
        assert_eq!(
            ler_tabela("\"x;y\";\"com \"\"aspas\"\"\"\n\"duas\nlinhas\";z", ';'),
            linhas(&[&["x;y", "com \"aspas\""], &["duas\nlinhas", "z"]])
        );
        // A aspa no meio da célula é texto (só a do começo abre).
        assert_eq!(ler_tabela("a\"b;c\nd;e", ';'), linhas(&[&["a\"b", "c"], &["d", "e"]]));
    }

    #[test]
    fn separador_do_csv_ponto_e_virgula_do_excel_ou_virgula() {
        assert_eq!(separador_csv("nome;valor\nA;1,5\nB;2,25"), ';');
        assert_eq!(separador_csv("nome,valor\nA,1\nB,2"), ',');
        // Empate (nenhum dá colunas iguais): o que der mais colunas na primeira linha.
        assert_eq!(separador_csv("a,b,c\nd"), ',');
        assert_eq!(separador_csv("a;b\nc"), ';');
        // Só um dá colunas iguais: ele vence, mesmo com menos colunas na primeira linha (o `;` dá
        // 3 na primeira e 1 na segunda; a `,` dá 2 nas duas).
        assert_eq!(separador_csv("a;b;c,d\ne,f"), ',');
        assert_eq!(separador_csv("a,b,c;d\ne;f"), ';');
    }

    #[test]
    fn cabecalho_linhas_curtas_completadas_e_numeros_a_direita() {
        let tabela = montar_tabela("item,qtd\nA,1\nB", "csv").expect("a tabela");
        assert_eq!(tabela.cabecalho, ["item", "qtd"]);
        assert_eq!(tabela.corpo, linhas(&[&["A", "1"], &["B", ""]]));
        assert_eq!(tabela.a_direita, [false, true]);
        // TSV com aspas, barra vertical e quebra de linha na célula: o texto fica como é.
        let com_aspas = montar_tabela("a\tb\n\"x|y\nz\"\t<b>", "tsv").expect("a tabela");
        assert_eq!(com_aspas.corpo, linhas(&[&["x|y\nz", "<b>"]]));
        assert_eq!(montar_tabela(&exemplo(), "TSV").expect("a tabela").corpo.len(), 2);
        assert_eq!(montar_tabela("", "csv"), None);
        // As pontas das células sem espaços; a coluna só com o cabeçalho não fica à direita.
        let aparada = montar_tabela("  n  ; v \n x ; 10 \n y ;", "csv").expect("a tabela");
        assert_eq!(aparada.cabecalho, ["n", "v"]);
        assert_eq!(aparada.corpo, linhas(&[&["x", "10"], &["y", ""]]));
        assert_eq!(aparada.a_direita, [false, true]);
        assert_eq!(
            montar_tabela("so;cabecalho", "csv").expect("a tabela").a_direita,
            [false, false]
        );
    }

    #[test]
    fn numeros_reais_e_porcentagem_ficam_a_direita() {
        for numero in [
            "10",
            "-3,5",
            "+1.234,56",
            "R$ 10,00",
            "R$10",
            "45%",
            "1 234",
            "1\u{A0}234",
            "-R$ 5",
        ] {
            assert!(eh_numero_de_tabela(numero), "{numero:?} é número");
        }
        for texto in ["abc", "10 reais", "R$", "", "1a", "%", "R$ -10", "1%%", " 10"] {
            assert!(!eh_numero_de_tabela(texto), "{texto:?} não é número");
        }
    }

    #[test]
    fn a_tabela_em_markdown_tem_o_cabecalho_o_alinhamento_e_as_linhas_completadas() {
        assert_eq!(
            tabela_para_markdown("item,qtd\nA,1\nB", "csv"),
            "| item | qtd |\n| --- | ---: |\n| A | 1 |\n| B |  |"
        );
        assert_eq!(tabela_para_markdown("", "csv"), "");
    }

    #[test]
    fn os_caracteres_de_markdown_aparecem_como_sao() {
        let md = tabela_para_markdown(&exemplo(), "tsv");
        assert_eq!(md.lines().count(), 4, "o cabeçalho, o alinhamento e as duas linhas");
        assert!(md.starts_with("| Teste | Resultado |\n| --- | --- |\n"));
        assert!(
            md.contains("9996 liga para o \\*43"),
            "o asterisco não vira itálico: {md}"
        );
        assert!(md.contains("\\(o do app\\)"));
        // A barra vertical fica dentro da célula; a quebra vira espaço; o HTML, texto.
        let celulas = tabela_para_markdown("a\tb\n\"x|y\nz\"\t<b>", "tsv");
        assert_eq!(celulas.lines().last(), Some("| x\\|y z | \\<b\\> |"));
        let crlf = tabela_para_markdown("a;b\n\"um\r\ndois\";c", "csv");
        assert_eq!(crlf.lines().last(), Some("| um dois | c |"));
    }

    #[test]
    fn texto_com_tabs_copiado_do_excel_vira_tsv_e_csv_com_ponto_e_virgula_ou_virgula() {
        assert_eq!(
            parece_tabela(&format!("{}\n", exemplo())),
            Some(TabelaColada {
                linguagem: "tsv".into(),
                tabela: exemplo(),
            })
        );
        assert_eq!(
            parece_tabela("nome;idade\nAna;30").map(|t| t.linguagem),
            Some("csv".into())
        );
        assert_eq!(
            parece_tabela("nome,idade\nAna,30").map(|t| t.linguagem),
            Some("csv".into())
        );
        assert_eq!(
            parece_tabela("\n\nnome,idade\nAna,30\n  ").map(|t| t.tabela),
            Some("nome,idade\nAna,30".into())
        );
        // As quebras do Windows saem do texto da tabela.
        assert_eq!(
            parece_tabela("a\tb\r\nc\td\r\n").map(|t| t.tabela),
            Some("a\tb\nc\td".into())
        );
    }

    #[test]
    fn nao_pega_frases_uma_linha_so_colunas_diferentes_nem_codigo() {
        assert_eq!(parece_tabela("Oi, tudo bem?\nSim, e você?"), None);
        assert_eq!(parece_tabela("a\tb"), None);
        assert_eq!(parece_tabela("a\tb\nc"), None);
        assert_eq!(parece_tabela("const a = f(x,y);\nconst b = g(z,w);"), None);
        assert_eq!(parece_tabela("linha um\nlinha dois"), None);
        assert_eq!(parece_tabela("```\na,b\nc,d\n```"), None);
    }

    #[test]
    fn linguagem_de_tabela() {
        assert!(eh_linguagem_tabela(Some("CSV")));
        assert!(eh_linguagem_tabela(Some("tsv")));
        assert!(!eh_linguagem_tabela(Some("md")));
        assert!(!eh_linguagem_tabela(Some("")));
        assert!(!eh_linguagem_tabela(None));
    }
}
