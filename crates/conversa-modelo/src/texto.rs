//! As regras de texto das mensagens que as prévias usam (≈ K `core/model` `Texto.kt`, que porta
//! as do web para dar o mesmo resultado):
//! - a menção `@[Nome](id)` vira `@Nome` (W `utils/formatters.ts`);
//! - o bloco de código: uma cerca de 3 ou mais crases, com a linguagem opcional (W
//!   `utils/codeBlocks.ts`), vira "Código (linguagem)".
//!
//! Sem `regex`: os padrões são poucos, e a leitura à mão segue o `fecharBloco` do web passo a
//! passo. O `\s` de lá é o espaço ASCII da JVM (espaço, tab, as quebras, o `\x0B` e o `\x0C`).

/// Um pedaço da mensagem: texto comum ou bloco de código.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SegmentoCodigo {
    Texto(String),
    Codigo {
        conteudo: String,
        linguagem: Option<String>,
    },
}

/// Texto de uma linha para as prévias (a lista de conversas, a resposta, a notificação): a
/// menção vira `@Nome` e cada bloco de código vira "Código (linguagem)" (K `resumirTexto`).
pub fn resumir_texto(texto: &str) -> String {
    resumir_codigo(&trocar_mencoes(texto))
}

/// Uma linha para as listas: cada bloco de código vira "Código (linguagem)", e os espaços se
/// juntam (K `resumirCodigo`).
pub fn resumir_codigo(texto: &str) -> String {
    let mut junto = String::with_capacity(texto.len());
    for segmento in separar_blocos_de_codigo(texto) {
        match segmento {
            SegmentoCodigo::Texto(conteudo) => junto.push_str(&conteudo),
            SegmentoCodigo::Codigo { linguagem, .. } => {
                junto.push_str(" Código");
                if let Some(linguagem) = linguagem {
                    junto.push_str(" (");
                    junto.push_str(&linguagem);
                    junto.push(')');
                }
                junto.push(' ');
            }
        }
    }
    juntar_espacos(&junto)
}

/// Troca cada sequência de espaços (os do Unicode também, como o `\s` do JS) por um espaço só, e
/// apara (K `juntarEspacos`).
pub fn juntar_espacos(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    let mut em_espaco = false;
    for c in texto.chars() {
        if c.is_whitespace() {
            em_espaco = true;
        } else {
            if em_espaco && !saida.is_empty() {
                saida.push(' ');
            }
            em_espaco = false;
            saida.push(c);
        }
    }
    saida
}

/// O texto tem pelo menos um bloco de código formatado.
pub fn tem_bloco_de_codigo(texto: &str) -> bool {
    !encontrar_blocos(texto).is_empty()
}

/// Separa o texto em pedaços de texto comum e blocos de código (K `separarBlocosDeCodigo`).
pub fn separar_blocos_de_codigo(texto: &str) -> Vec<SegmentoCodigo> {
    let mut segmentos = Vec::new();
    let mut ultimo = 0;
    for bloco in encontrar_blocos(texto) {
        if bloco.inicio > ultimo {
            segmentos.push(SegmentoCodigo::Texto(texto[ultimo..bloco.inicio].to_string()));
        }
        segmentos.push(SegmentoCodigo::Codigo {
            conteudo: bloco.conteudo.to_string(),
            linguagem: (!bloco.linguagem.is_empty()).then(|| bloco.linguagem.to_string()),
        });
        ultimo = bloco.fim;
    }
    if ultimo < texto.len() {
        segmentos.push(SegmentoCodigo::Texto(texto[ultimo..].to_string()));
    }
    segmentos
}

/// Um pedaço do texto da mensagem na bolha: texto comum ou a menção `@[Nome](id)` (o
/// `parseLinks` do web, sem os *links*, que chegam com a 3.16).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrechoDeTexto {
    Texto(String),
    Mencao { nome: String, usuario_id: i64 },
}

/// O texto em pedaços: o texto comum e as menções, na ordem (W `parseLinks`, a parte das
/// menções; K `separarMencoes`).
pub fn separar_mencoes(texto: &str) -> Vec<TrechoDeTexto> {
    let mut trechos = Vec::new();
    let mut comum = String::new();
    percorrer_mencoes(texto, |pedaco| match pedaco {
        Pedaco::Texto(t) => comum.push_str(t),
        Pedaco::Mencao(nome, usuario_id) => {
            if !comum.is_empty() {
                trechos.push(TrechoDeTexto::Texto(std::mem::take(&mut comum)));
            }
            trechos.push(TrechoDeTexto::Mencao {
                nome: nome.to_string(),
                usuario_id,
            });
        }
    });
    if !comum.is_empty() {
        trechos.push(TrechoDeTexto::Texto(comum));
    }
    trechos
}

/// `@[Nome](123)` vira `@Nome` (o `@\[([^\]]+)\]\((\d+)\)` do web e do Kotlin).
fn trocar_mencoes(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    percorrer_mencoes(texto, |pedaco| match pedaco {
        Pedaco::Texto(t) => saida.push_str(t),
        Pedaco::Mencao(nome, _) => {
            saida.push('@');
            saida.push_str(nome);
        }
    });
    saida
}

/// O que o [`percorrer_mencoes`] encontra.
enum Pedaco<'a> {
    Texto(&'a str),
    Mencao(&'a str, i64),
}

/// Passa a `f` os pedaços de `texto`, na ordem: o texto comum e as menções.
fn percorrer_mencoes<'a>(texto: &'a str, mut f: impl FnMut(Pedaco<'a>)) {
    let mut resto = texto;
    while let Some(posicao) = resto.find("@[") {
        if posicao > 0 {
            f(Pedaco::Texto(&resto[..posicao]));
        }
        let depois = &resto[posicao..];
        match ler_mencao(depois) {
            Some((nome, usuario_id, tamanho)) => {
                f(Pedaco::Mencao(nome, usuario_id));
                resto = &depois[tamanho..];
            }
            None => {
                // Não é menção: o "@" fica, e a busca segue do "[".
                f(Pedaco::Texto("@"));
                resto = &depois[1..];
            }
        }
    }
    if !resto.is_empty() {
        f(Pedaco::Texto(resto));
    }
}

/// Lê `@[Nome](123)` no começo de `texto`: o nome, o id e quantos bytes a menção ocupa. Um id
/// que não cabe num `i64` não é menção.
fn ler_mencao(texto: &str) -> Option<(&str, i64, usize)> {
    let corpo = texto.strip_prefix("@[")?;
    let fecha = corpo.find(']')?;
    let nome = &corpo[..fecha];
    if nome.is_empty() {
        return None;
    }
    let id = corpo[fecha + 1..].strip_prefix('(')?;
    let digitos = id.bytes().take_while(u8::is_ascii_digit).count();
    if digitos == 0 || id.as_bytes().get(digitos) != Some(&b')') {
        return None;
    }
    let usuario_id = id[..digitos].parse().ok()?;
    // "@[" + nome + "](" + dígitos + ")"
    Some((nome, usuario_id, 2 + fecha + 2 + digitos + 1))
}

/// O `\s` da JVM (o Kotlin), que o padrão da cerca usa: só os espaços ASCII.
fn espaco_ascii(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\x0B' | b'\x0C' | b'\r')
}

/// A linguagem do bloco (`[A-Za-z0-9_]`, como no web: o `\w` do JS é só ASCII).
fn letra_de_linguagem(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

#[derive(Debug)]
struct Bloco<'a> {
    inicio: usize,
    fim: usize,
    linguagem: &'a str,
    conteudo: &'a str,
}

/// Onde o bloco fecha: o fim do código e o fim do bloco.
#[derive(Debug, Clone, Copy)]
struct Fechamento {
    conteudo_fim: usize,
    fim: usize,
}

/// A abertura a partir de `busca`: 3 ou mais crases, a linguagem e a quebra de linha (o
/// `` (`{3,})([A-Za-z0-9_]*)\n `` do web). Devolve o começo, a cerca, a linguagem e onde o código
/// começa.
fn achar_abertura(texto: &str, busca: usize) -> Option<(usize, usize, &str, usize)> {
    let bytes = texto.as_bytes();
    let mut i = busca;
    while i < bytes.len() {
        if bytes[i] != b'`' {
            i += 1;
            continue;
        }
        let inicio = i;
        while i < bytes.len() && bytes[i] == b'`' {
            i += 1;
        }
        let cerca = i - inicio;
        if cerca < 3 {
            continue;
        }
        let comeco_da_linguagem = i;
        let mut j = i;
        while j < bytes.len() && letra_de_linguagem(bytes[j]) {
            j += 1;
        }
        if bytes.get(j) == Some(&b'\n') {
            return Some((inicio, cerca, &texto[comeco_da_linguagem..j], j + 1));
        }
        // Começar no meio da mesma fileira de crases dá no mesmo: segue depois dela.
    }
    None
}

/// As linhas de `texto` a partir de `posicao`: o começo e o fim de cada uma (sem a quebra). Como
/// o `while (inicioLinha <= texto.length)` do Kotlin, o texto que termina com a quebra tem uma
/// última linha vazia.
fn linhas(texto: &str, posicao: usize) -> impl Iterator<Item = (usize, usize)> + '_ {
    let mut inicio = Some(posicao);
    std::iter::from_fn(move || {
        let comeco = inicio?;
        match texto[comeco..].find('\n') {
            Some(quebra) => {
                inicio = Some(comeco + quebra + 1);
                Some((comeco, comeco + quebra))
            }
            None => {
                inicio = None;
                Some((comeco, texto.len()))
            }
        }
    })
}

/// A linha é só crases e espaços (o `` (`{3,})\s* `` inteiro): quantas crases.
fn linha_so_crases(linha: &str) -> Option<usize> {
    let crases = linha.bytes().take_while(|&c| c == b'`').count();
    (crases >= 3 && linha.bytes().skip(crases).all(espaco_ascii)).then_some(crases)
}

/// A linha é crases, a linguagem e espaços (o `` (`{3,})([A-Za-z0-9_]*)\s* `` inteiro): as
/// crases e a linguagem.
fn linha_crases_linguagem(linha: &str) -> Option<(usize, &str)> {
    let crases = linha.bytes().take_while(|&c| c == b'`').count();
    if crases < 3 {
        return None;
    }
    let linguagem = linha[crases..].bytes().take_while(|&c| letra_de_linguagem(c)).count();
    let resto = &linha[crases + linguagem..];
    resto
        .bytes()
        .all(espaco_ascii)
        .then(|| (crases, &linha[crases..crases + linguagem]))
}

/// Procura o fechamento do bloco aberto pela cerca de `cerca` crases, com o código começando em
/// `posicao` (K `fecharBloco`, a mesma lógica do web). Fecha numa linha só com crases (pelo
/// menos tantas quanto a abertura) ou nas crases do fim da mensagem. Uma linha como
/// ```` ```kotlin ```` dentro do bloco abre um bloco interno, e a próxima linha de crases fecha
/// esse interno. Em Markdown (`md`), o bloco fecha na **última** linha de crases.
fn fechar_bloco(texto: &str, posicao: usize, cerca: usize, linguagem: &str) -> Option<Fechamento> {
    let fechamento_na_linha = |inicio_da_linha: usize, fim_da_linha: usize| Fechamento {
        conteudo_fim: posicao.max(inicio_da_linha.saturating_sub(1)),
        fim: fim_da_linha,
    };
    if linguagem.eq_ignore_ascii_case("md") || linguagem.eq_ignore_ascii_case("markdown") {
        let ultimo = linhas(texto, posicao)
            .filter(|&(inicio, fim)| linha_so_crases(&texto[inicio..fim]).is_some_and(|c| c >= cerca))
            .last();
        if let Some((inicio, fim)) = ultimo {
            return Some(fechamento_na_linha(inicio, fim));
        }
    }

    let mut profundidade = 0usize;
    for (inicio, fim) in linhas(texto, posicao) {
        let Some((crases, interna)) = linha_crases_linguagem(&texto[inicio..fim]) else {
            continue;
        };
        if crases < cerca {
            continue;
        }
        if !interna.is_empty() {
            profundidade += 1;
        } else if profundidade > 0 {
            profundidade -= 1;
        } else {
            return Some(fechamento_na_linha(inicio, fim));
        }
    }
    // Sem a linha de fechamento: aceita as crases coladas no fim da mensagem (o
    // `` `{cerca}\s*\z `` do Kotlin, que acha as últimas `cerca` crases antes dos espaços do fim).
    let resto = &texto[posicao..];
    let sem_espacos = resto
        .trim_end_matches(|c: char| c.is_ascii() && espaco_ascii(c as u8))
        .len();
    let comeco = sem_espacos.checked_sub(cerca)?;
    (comeco > 0 && resto.as_bytes()[comeco..sem_espacos].iter().all(|&c| c == b'`')).then(|| Fechamento {
        conteudo_fim: posicao + comeco,
        fim: texto.len(),
    })
}

fn encontrar_blocos(texto: &str) -> Vec<Bloco<'_>> {
    let mut blocos = Vec::new();
    let mut busca = 0;
    while busca <= texto.len() {
        let Some((inicio, cerca, linguagem, inicio_do_codigo)) = achar_abertura(texto, busca) else {
            break;
        };
        match fechar_bloco(texto, inicio_do_codigo, cerca, linguagem) {
            Some(fechamento) => {
                blocos.push(Bloco {
                    inicio,
                    fim: fechamento.fim,
                    linguagem,
                    conteudo: &texto[inicio_do_codigo..fechamento.conteudo_fim],
                });
                busca = fechamento.fim;
            }
            None => busca = inicio_do_codigo,
        }
    }
    blocos
}

#[cfg(test)]
mod testes {
    use super::*;

    fn codigo(conteudo: &str, linguagem: Option<&str>) -> SegmentoCodigo {
        SegmentoCodigo::Codigo {
            conteudo: conteudo.into(),
            linguagem: linguagem.map(Into::into),
        }
    }

    #[test]
    fn a_mencao_vira_o_nome() {
        assert_eq!(resumir_texto("oi @[Ana](7)"), "oi @Ana");
        assert_eq!(resumir_texto("@[Ana Souza](12) e @[Bruno](3)!"), "@Ana Souza e @Bruno!");
        // Sem o número, ou sem o nome, fica como está.
        assert_eq!(resumir_texto("@[Ana](x) @[](7) @[Ana]"), "@[Ana](x) @[](7) @[Ana]");
    }

    #[test]
    fn separa_o_texto_e_as_mencoes() {
        let mencao = |nome: &str, usuario_id| TrechoDeTexto::Mencao {
            nome: nome.into(),
            usuario_id,
        };
        let texto = |t: &str| TrechoDeTexto::Texto(t.into());
        assert_eq!(
            separar_mencoes("oi @[Ana Souza](12), e @[Bruno](3)!"),
            vec![
                texto("oi "),
                mencao("Ana Souza", 12),
                texto(", e "),
                mencao("Bruno", 3),
                texto("!")
            ]
        );
        assert_eq!(separar_mencoes("@[Ana](7)"), vec![mencao("Ana", 7)]);
        // O que não é menção fica no texto, inteiro: sem o número, sem o nome, sem fechar, o
        // id grande demais e o "@" sozinho.
        let nenhuma = "@[Ana](x) @[](7) @[Ana] @[Ana](99999999999999999999) a@b @";
        assert_eq!(separar_mencoes(nenhuma), vec![texto(nenhuma)]);
        assert_eq!(separar_mencoes(""), Vec::new());
        // Como o regex do web: o nome vai até o primeiro "]", com o "@[" de dentro.
        assert_eq!(separar_mencoes("@[@[Ana](7)"), vec![mencao("@[Ana", 7)]);
        assert_eq!(
            separar_mencoes("@[Ana] e @[Bia](8)"),
            vec![texto("@[Ana] e "), mencao("Bia", 8)]
        );
    }

    #[test]
    fn o_bloco_de_codigo_vira_codigo_e_a_linguagem() {
        assert_eq!(resumir_texto("```js\nx\n```"), "Código (js)");
        assert_eq!(resumir_texto("veja:\n```\nx()\n```\nfim"), "veja: Código fim");
        assert_eq!(resumir_texto("oi @[Ana](7),\n  tudo bem?"), "oi @Ana, tudo bem?");
    }

    #[test]
    fn separa_o_texto_e_os_blocos() {
        assert_eq!(
            separar_blocos_de_codigo("a\n```rust\nfn x() {}\n```\nb"),
            vec![
                SegmentoCodigo::Texto("a\n".into()),
                codigo("fn x() {}", Some("rust")),
                SegmentoCodigo::Texto("\nb".into()),
            ]
        );
        // Sem a quebra depois da abertura, não é bloco.
        assert!(!tem_bloco_de_codigo("```js x```"));
        // A cerca aberta sem fechamento não é bloco.
        assert!(!tem_bloco_de_codigo("```js\nx"));
    }

    #[test]
    fn fecha_nas_crases_do_fim_da_mensagem() {
        assert_eq!(
            separar_blocos_de_codigo("```py\nprint(1)```"),
            vec![codigo("print(1)", Some("py"))]
        );
        assert_eq!(
            separar_blocos_de_codigo("```py\nprint(1)````  "),
            vec![codigo("print(1)`", Some("py"))]
        );
    }

    #[test]
    fn o_bloco_interno_e_o_markdown() {
        // Uma linha com linguagem abre um bloco interno: a próxima cerca fecha ele.
        let texto = "````md\n# título\n```js\nx\n```\nfim\n````";
        assert_eq!(
            separar_blocos_de_codigo(texto),
            vec![codigo("# título\n```js\nx\n```\nfim", Some("md"))]
        );
        let interno = "```txt\na\n```js\nb\n```\nc\n```";
        assert_eq!(
            separar_blocos_de_codigo(interno),
            vec![codigo("a\n```js\nb\n```\nc", Some("txt"))]
        );
        // Em Markdown, a última linha de crases fecha.
        let md = "```markdown\na\n```\nb\n```";
        assert_eq!(
            separar_blocos_de_codigo(md),
            vec![codigo("a\n```\nb", Some("markdown"))]
        );
    }

    #[test]
    fn os_espacos_se_juntam() {
        assert_eq!(juntar_espacos("  a \n\t b\u{00A0} c  "), "a b c");
        assert_eq!(juntar_espacos(" \n "), "");
    }
}
