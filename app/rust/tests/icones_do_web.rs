//! Os ícones do web (registro `2026-11-27-J0`): o app leva os mesmos SVG do Heroicons que o
//! `conversa-web` desenha nos `.vue`, em três pacotes de `assets/icons/`:
//!
//! - `heroicons.txt`: o outline (grade de 24, traço de 1,5; a terceira coluna é a espessura
//!   quando o web usa outra);
//! - `heroicons-solid.txt`: o solid (grade de 24, preenchido);
//! - `heroicons-mini.txt`: o mini (grade de 20, preenchido).
//!
//! Confere que todo caminho dos pacotes é lido pelo Aylis (um caminho que o leitor recusa some
//! calado do `register_icon_pack`) e que todo ícone `heroicons*:` citado nos forms e no código
//! existe no pacote.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use aylis::core::icons::{IconPack, parse_pack};
use regex::Regex;

const PACOTES: [&str; 3] = ["heroicons", "heroicons-solid", "heroicons-mini"];

fn pasta_do_projeto() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn pacote(nome: &str) -> IconPack {
    let caminho = pasta_do_projeto().join("assets/icons").join(format!("{nome}.txt"));
    let texto = std::fs::read_to_string(&caminho).unwrap_or_else(|e| panic!("{}: {e}", caminho.display()));
    parse_pack(&texto).unwrap_or_else(|e| panic!("{nome}: {e}"))
}

fn arquivos(pasta: &Path, extensao: &str, saida: &mut Vec<PathBuf>) {
    let Ok(entradas) = std::fs::read_dir(pasta) else {
        return;
    };
    for entrada in entradas.flatten() {
        let caminho = entrada.path();
        if caminho.is_dir() {
            arquivos(&caminho, extensao, saida);
        } else if caminho.extension().is_some_and(|e| e == extensao) {
            saida.push(caminho);
        }
    }
}

#[test]
fn todo_caminho_dos_pacotes_do_web_vira_icone() {
    for nome in PACOTES {
        let p = pacote(nome);
        assert!(p.icons.len() > 3, "{nome}: pacote vazio");
        assert_eq!(p.license, "MIT (Tailwind Labs)", "{nome}");
        assert!(
            p.license_text.contains("Tailwind Labs"),
            "{nome}: falta o texto da licença"
        );
        for icone in p.names() {
            let i = p
                .icon(icone)
                .unwrap_or_else(|| panic!("{nome}:{icone}: o Aylis não leu o caminho"));
            if nome == "heroicons" {
                assert!(
                    i.fill.is_empty() && !i.stroke.is_empty(),
                    "{nome}:{icone}: devia ser traço"
                );
                assert!(i.stroke_width >= 1.0, "{nome}:{icone}: espessura {}", i.stroke_width);
                assert_eq!(i.size, 24.0);
            } else {
                assert!(
                    i.stroke.is_empty() && !i.fill.is_empty(),
                    "{nome}:{icone}: devia ser preenchido"
                );
                assert!(i.fill.even_odd, "{nome}:{icone}: o Heroicons preenchido usa evenodd");
                assert_eq!(i.size, if nome == "heroicons-mini" { 20.0 } else { 24.0 });
            }
        }
    }
    assert_eq!(pacote("heroicons").stroke, Some(1.5));
}

#[test]
fn todo_icone_do_web_citado_existe_no_pacote() {
    let raiz = pasta_do_projeto();
    let mut lista = Vec::new();
    arquivos(&raiz.join("forms"), "json", &mut lista);
    arquivos(&raiz.join("rust/src"), "rs", &mut lista);
    let citacao = Regex::new(r#""(heroicons(?:-solid|-mini)?):([a-z0-9-]+)""#).expect("regex");
    let mut citados = BTreeSet::new();
    for f in &lista {
        let texto = std::fs::read_to_string(f).unwrap_or_default();
        for c in citacao.captures_iter(&texto) {
            citados.insert((c[1].to_string(), c[2].to_string(), f.clone()));
        }
    }
    assert!(citados.len() > 40, "poucos ícones do web citados: {}", citados.len());
    let pacotes: Vec<(&str, BTreeSet<String>)> = PACOTES
        .iter()
        .map(|n| (*n, pacote(n).names().map(str::to_string).collect()))
        .collect();
    let faltando: Vec<String> = citados
        .iter()
        .filter(|(p, i, _)| !pacotes.iter().any(|(n, nomes)| n == p && nomes.contains(i)))
        .map(|(p, i, f)| format!("{p}:{i} ({})", f.display()))
        .collect();
    assert!(
        faltando.is_empty(),
        "ícones citados que o pacote não tem: {faltando:#?}"
    );
}
