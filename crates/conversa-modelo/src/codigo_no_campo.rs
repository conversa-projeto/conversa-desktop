//! O código no campo de mensagem (TODO 7.29 e 7.31, FC-515, FC-526, ENV-10, ENV-28; W
//! `components/CodigoModal.vue`, `editor/pecas.ts` (o `blocoDeCodigo`) e `editor/PecaCodigo.vue`;
//! K `feature/chat` `InserirCodigo.kt`):
//!
//! - a janela "Inserir código" escolhe a linguagem na lista do web ([`LINGUAGENS_DO_EDITOR`], com a
//!   detectada no texto colado a mais, se não estiver nela: [`linguagens_da_janela`]);
//! - o "Enviar" manda o bloco sozinho, na hora ([`bloco_de_codigo`]);
//! - o "Inserir na mensagem" vira uma peça no campo ([`CodigoNoCampo`]), com a linguagem, o total
//!   de linhas e as primeiras linhas ([`CodigoNoCampo::previa`]); no envio, cada peça vai como um
//!   bloco ``` próprio, numa linha só dela, depois do texto ([`juntar_ao_texto`]).

use crate::parece_codigo::{SEM_LINGUAGEM, cerca_de_codigo};

/// As linguagens do seletor da janela, na ordem do web (W `LINGUAGENS`).
pub const LINGUAGENS_DO_EDITOR: [&str; 15] = [
    "texto",
    "javascript",
    "typescript",
    "python",
    "sql",
    "json",
    "html",
    "css",
    "bash",
    "csharp",
    "pascal",
    "markdown",
    "mermaid",
    "csv",
    "tsv",
];

/// Quantas linhas a prévia da peça mostra (W `LINHAS_NA_PREVIA`).
pub const LINHAS_NA_PREVIA: usize = 4;

/// As linguagens do seletor com a `inicial` (a detectada no texto colado, a da peça editada): a
/// que não está na lista do web entra no fim (W `linguagens`). A vazia não entra.
pub fn linguagens_da_janela(inicial: &str) -> Vec<String> {
    let mut lista: Vec<String> = LINGUAGENS_DO_EDITOR.iter().map(|l| (*l).to_owned()).collect();
    let inicial = inicial.trim();
    if !inicial.is_empty() && !lista.iter().any(|l| l == inicial) {
        lista.push(inicial.to_owned());
    }
    lista
}

/// A linguagem com que a janela abre: a `inicial`, ou "texto" (W `props.linguagemInicial ||
/// 'texto'`).
pub fn linguagem_inicial(inicial: &str) -> &str {
    let inicial = inicial.trim();
    if inicial.is_empty() { SEM_LINGUAGEM } else { inicial }
}

/// O realce do editor da janela para a `linguagem` do seletor (o `syntax` do `Memo` do Aylis): o
/// texto, o Markdown, o Mermaid e as tabelas ficam sem realce, como no CodeMirror do web.
pub fn realce_do_editor(linguagem: &str) -> &str {
    match linguagem {
        "texto" | "markdown" | "mermaid" | "csv" | "tsv" => "",
        outra => outra,
    }
}

/// O bloco cercado que vai na mensagem (W `blocoDeCodigo`): a cerca com uma crase a mais que a
/// maior sequência de dentro ([`cerca_de_codigo`]), a linguagem colada nela e o código como foi
/// escrito.
pub fn bloco_de_codigo(linguagem: &str, codigo: &str) -> String {
    let cerca = cerca_de_codigo(codigo);
    format!("{cerca}{linguagem}\n{codigo}\n{cerca}")
}

/// Há código para ir (W `temCodigo`): o "Enviar" e o "Inserir na mensagem" só com ele.
pub fn tem_codigo(codigo: &str) -> bool {
    !codigo.trim().is_empty()
}

/// Uma peça de código no campo (W o nó `codigo` do `pecas.ts`, com os `attrs` `linguagem` e
/// `codigo`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodigoNoCampo {
    pub linguagem: String,
    pub codigo: String,
}

impl CodigoNoCampo {
    pub fn new(linguagem: impl Into<String>, codigo: impl Into<String>) -> Self {
        Self {
            linguagem: linguagem.into(),
            codigo: codigo.into(),
        }
    }

    /// A linguagem que a peça mostra (a vazia é "texto", W `node.attrs.linguagem || 'texto'`).
    pub fn linguagem_a_mostra(&self) -> &str {
        linguagem_inicial(&self.linguagem)
    }

    /// Quantas linhas o código tem (W `totalLinhas`).
    pub fn total_de_linhas(&self) -> usize {
        self.codigo.split('\n').count()
    }

    /// As primeiras [`LINHAS_NA_PREVIA`] linhas, com "…" numa linha a mais quando há mais (W
    /// `previa`).
    pub fn previa(&self) -> String {
        let linhas: Vec<&str> = self.codigo.split('\n').collect();
        let inicio = linhas
            .iter()
            .take(LINHAS_NA_PREVIA)
            .copied()
            .collect::<Vec<_>>()
            .join("\n");
        if linhas.len() > LINHAS_NA_PREVIA {
            format!("{inicio}\n…")
        } else {
            inicio
        }
    }

    /// O bloco que a peça vira no envio ([`bloco_de_codigo`]).
    pub fn bloco(&self) -> String {
        bloco_de_codigo(&self.linguagem, &self.codigo)
    }
}

/// O texto do campo com as `pecas` de código, para o envio: cada peça vira um bloco ``` numa linha
/// só dela, na ordem, depois do texto (o campo do desktop é o simplificado, FC-416: as peças ficam
/// na faixa acima do campo, e não no meio do texto como no web). A peça sem código fica de fora (W
/// `blocosDoDocumento`, o `trim`). Sem peça, o texto como está.
pub fn juntar_ao_texto(texto: &str, pecas: &[CodigoNoCampo]) -> String {
    let blocos: Vec<String> = pecas
        .iter()
        .filter(|p| tem_codigo(&p.codigo))
        .map(CodigoNoCampo::bloco)
        .collect();
    if blocos.is_empty() {
        return texto.to_owned();
    }
    let texto = texto.trim_end();
    if texto.trim().is_empty() {
        return blocos.join("\n");
    }
    format!("{texto}\n{}", blocos.join("\n"))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_lista_do_web_com_a_detectada_no_fim() {
        let lista = linguagens_da_janela("");
        assert_eq!(lista.len(), 15);
        assert_eq!(lista.first().map(String::as_str), Some("texto"));
        assert_eq!(lista.last().map(String::as_str), Some("tsv"));
        assert_eq!(linguagens_da_janela("python"), lista, "a que já está não repete");
        let com_rust = linguagens_da_janela("rust");
        assert_eq!(com_rust.len(), 16);
        assert_eq!(com_rust.last().map(String::as_str), Some("rust"));
        assert_eq!(linguagem_inicial(""), "texto");
        assert_eq!(linguagem_inicial("sql"), "sql");
    }

    #[test]
    fn o_realce_do_editor_sem_o_texto_e_as_tabelas() {
        assert_eq!(realce_do_editor("texto"), "");
        assert_eq!(realce_do_editor("markdown"), "");
        assert_eq!(realce_do_editor("tsv"), "");
        assert_eq!(realce_do_editor("python"), "python");
        assert_eq!(realce_do_editor("csharp"), "csharp");
    }

    #[test]
    fn o_bloco_do_web_com_a_cerca_maior_que_as_crases_de_dentro() {
        assert_eq!(bloco_de_codigo("js", "const a = 1;"), "```js\nconst a = 1;\n```");
        assert_eq!(
            bloco_de_codigo("markdown", "```py\nx = 1\n```"),
            "````markdown\n```py\nx = 1\n```\n````"
        );
        assert_eq!(bloco_de_codigo("texto", ""), "```texto\n\n```");
        assert!(!tem_codigo("  \n\t"));
        assert!(tem_codigo(" x "));
    }

    #[test]
    fn a_previa_com_as_quatro_primeiras_linhas_e_o_total() {
        let curta = CodigoNoCampo::new("sql", "select 1");
        assert_eq!(curta.total_de_linhas(), 1);
        assert_eq!(curta.previa(), "select 1");
        let quatro = CodigoNoCampo::new("", "a\nb\nc\nd");
        assert_eq!(quatro.previa(), "a\nb\nc\nd", "quatro linhas: sem o …");
        assert_eq!(quatro.linguagem_a_mostra(), "texto");
        let longa = CodigoNoCampo::new("python", "1\n2\n3\n4\n5\n6");
        assert_eq!(longa.total_de_linhas(), 6);
        assert_eq!(longa.previa(), "1\n2\n3\n4\n…");
    }

    #[test]
    fn as_pecas_vao_como_blocos_proprios_depois_do_texto() {
        let pecas = [
            CodigoNoCampo::new("python", "print(1)"),
            CodigoNoCampo::new("sql", "   "),
            CodigoNoCampo::new("bash", "ls"),
        ];
        assert_eq!(
            juntar_ao_texto("Olha isto:  \n", &pecas),
            "Olha isto:\n```python\nprint(1)\n```\n```bash\nls\n```"
        );
        assert_eq!(
            juntar_ao_texto("  ", &pecas[..1]),
            "```python\nprint(1)\n```",
            "só a peça, sem o texto vazio"
        );
        assert_eq!(juntar_ao_texto("Oi", &[]), "Oi", "sem peça, o texto como está");
        assert_eq!(juntar_ao_texto("Oi", &pecas[1..2]), "Oi", "a peça vazia fica de fora");
    }
}
