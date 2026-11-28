//! Teste da 1.6 (`TODO.md`, FC-104): os textos e as cores da interface ficam num lugar só.
//!
//! - todo texto da interface está no `locales/pt-BR.json` com o valor preenchido: as propriedades
//!   de texto dos forms e os `tr("...")` do código (a mesma lista que a IDE do Aylis junta no
//!   "Atualizar traduções") e os itens do menu da bandeja; o catálogo não guarda texto que
//!   ninguém usa;
//! - o código não põe texto na tela sem o `tr` (`set_text(ui, "...")` com letra);
//! - nenhuma cor solta: nada de `#RRGGBB` nos forms e nos temas do projeto (`themes/`) nem de
//!   `Color::rgb`/`from_hex`/`"#..."` no código do app. As cores vêm da paleta do projeto
//!   (`docs/design/cores.md` §7.8).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use aylis::project::{Project, i18n};
use regex::Regex;
use serde_json::Value;

fn pasta_do_projeto() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn arquivos(pasta: &Path, extensao: &str) -> Vec<PathBuf> {
    let mut saida = Vec::new();
    let Ok(entradas) = std::fs::read_dir(pasta) else {
        return saida;
    };
    for entrada in entradas.flatten() {
        let caminho = entrada.path();
        if caminho.is_dir() {
            saida.extend(arquivos(&caminho, extensao));
        } else if caminho.extension().is_some_and(|e| e == extensao) {
            saida.push(caminho);
        }
    }
    saida.sort();
    saida
}

fn ler(caminho: &Path) -> String {
    std::fs::read_to_string(caminho).unwrap_or_else(|e| panic!("{}: {e}", caminho.display()))
}

/// Os textos que o Aylis não traduz por estarem fora do `TRANSLATABLE` (IR-31): os itens dos
/// menus (`menu_items` da `TrayIcon`), sem os separadores, a ajuda dos campos (`helper` do
/// `Edit`, 2.5) e as tarefas da Jump List (`tasks` do `Taskbar`, 9.10).
fn textos_fora_do_aylis(no: &Value, saida: &mut BTreeSet<String>) {
    if let Some(itens) = no.get("menu_items").and_then(Value::as_str) {
        saida.extend(
            itens
                .split(';')
                .map(str::trim)
                .filter(|t| i18n::translatable(t))
                .map(String::from),
        );
    }
    // As tarefas da Jump List (`tasks` do `Taskbar`, 9.10): a lista de registros no form.
    for tarefa in no.get("tasks").and_then(Value::as_array).into_iter().flatten() {
        if let Some(nome) = tarefa
            .get("name")
            .and_then(Value::as_str)
            .filter(|t| i18n::translatable(t))
        {
            saida.insert(nome.trim().to_string());
        }
    }
    if let Some(ajuda) = no
        .get("helper")
        .and_then(Value::as_str)
        .filter(|t| i18n::translatable(t))
    {
        saida.insert(ajuda.trim().to_string());
    }
    for filho in no.get("children").and_then(Value::as_array).into_iter().flatten() {
        textos_fora_do_aylis(filho, saida);
    }
}

/// Os textos da interface: os que o Aylis junta, os dos menus e as ajudas dos campos.
fn textos_da_interface() -> BTreeSet<String> {
    let projeto = Project::open(pasta_do_projeto().join("Conversa.aylisproj")).expect("o projeto abre");
    let mut textos = i18n::texts(&projeto).expect("os textos do projeto");
    for form in arquivos(&pasta_do_projeto().join("forms"), "json") {
        let doc: Value = serde_json::from_str(&ler(&form)).expect("form em JSON");
        textos_fora_do_aylis(&doc["root"], &mut textos);
    }
    textos
}

#[test]
fn todo_texto_da_interface_esta_no_catalogo() {
    let caminho = pasta_do_projeto().join("locales").join("pt-BR.json");
    let catalogo: BTreeMap<String, String> =
        serde_json::from_str(&ler(&caminho)).expect("o catálogo é um objeto JSON de textos");
    let textos = textos_da_interface();
    assert!(textos.len() > 20, "a lista de textos veio quase vazia: {textos:?}");

    let faltando: Vec<&String> = textos
        .iter()
        .filter(|t| catalogo.get(*t).is_none_or(String::is_empty))
        .collect();
    assert!(
        faltando.is_empty(),
        "textos sem valor no locales/pt-BR.json (o valor é o próprio texto, acentuado):\n{}",
        faltando
            .iter()
            .map(|t| format!("  {}: {},", Value::from(t.as_str()), Value::from(t.as_str())))
            .collect::<Vec<_>>()
            .join("\n")
    );
    let sobrando: Vec<&String> = catalogo.keys().filter(|k| !textos.contains(*k)).collect();
    assert!(
        sobrando.is_empty(),
        "textos no catálogo que nenhuma tela usa: {sobrando:?}"
    );
}

#[test]
fn o_codigo_nao_poe_texto_na_tela_sem_o_tr() {
    // O texto literal com alguma letra direto num setter de texto (vazio pode).
    let setter =
        Regex::new(r#"\.set_(text|title|caption|placeholder|hint|action|display_label)\(\s*ui\s*,\s*"([^"]*)""#)
            .expect("regex");
    let set_prop =
        Regex::new(r#"set_prop\([^;]*?"(text|caption|title|placeholder|hint|action)"\s*,\s*"([^"]*)""#).expect("regex");
    let mut problemas = Vec::new();
    for arquivo in arquivos(&pasta_do_projeto().join("rust").join("src"), "rs") {
        let codigo = ler(&arquivo);
        for (n, linha) in codigo.lines().enumerate() {
            for re in [&setter, &set_prop] {
                for c in re.captures_iter(linha) {
                    if i18n::translatable(&c[2]) {
                        problemas.push(format!("{}:{}: {}", arquivo.display(), n + 1, linha.trim()));
                    }
                }
            }
        }
    }
    assert!(
        problemas.is_empty(),
        "texto na tela sem o tr:\n{}",
        problemas.join("\n")
    );
}

#[test]
fn nenhuma_cor_solta_nos_forms_nem_no_codigo() {
    let hex = Regex::new(r##""#[0-9A-Fa-f]{3,8}""##).expect("regex");
    let mut problemas = Vec::new();
    // Os forms e os temas do projeto (os estilos de `themes/`, da 2.1, também só com nomes).
    let forms = arquivos(&pasta_do_projeto().join("forms"), "json");
    let temas = arquivos(&pasta_do_projeto().join("themes"), "json");
    assert!(!temas.is_empty(), "o tema do projeto está em themes/");
    for form in forms.into_iter().chain(temas) {
        for (n, linha) in ler(&form).lines().enumerate() {
            if hex.is_match(linha) {
                problemas.push(format!("{}:{}: {}", form.display(), n + 1, linha.trim()));
            }
        }
    }
    // Os testes podem citar a cor para conferir a paleta (também o módulo `#[cfg(test)]` no fim de
    // um arquivo do app); o código do app, não. A exceção é a cor que vem do conteúdo de um
    // arquivo (como os pixels de uma imagem: o fundo e o texto de um slide do `.pptx`, registro
    // `2026-11-28-21`), na linha marcada com `// cor do documento`.
    let cor_no_codigo =
        Regex::new(r##"Color::(rgb|rgba|from_hex|from_rgba|new)\s*\(|"#[0-9A-Fa-f]{6}([0-9A-Fa-f]{2})?""##)
            .expect("regex");
    for arquivo in arquivos(&pasta_do_projeto().join("rust").join("src"), "rs") {
        // O módulo de teste no fim do arquivo (`#[cfg(test)]`) é teste: pode citar a cor.
        let codigo = ler(&arquivo);
        let do_app = codigo.split("#[cfg(test)]").next().unwrap_or_default();
        for (n, linha) in do_app.lines().enumerate() {
            if cor_no_codigo.is_match(linha) && !linha.contains("// cor do documento") {
                problemas.push(format!("{}:{}: {}", arquivo.display(), n + 1, linha.trim()));
            }
        }
    }
    assert!(
        problemas.is_empty(),
        "cor fora da paleta (use o nome da cor: docs/design/cores.md §7.8):\n{}",
        problemas.join("\n")
    );
}
