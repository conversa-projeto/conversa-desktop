//! Teste da 9.5 (`TODO.md`, FC-907, DSK-32): os avisos de terceiros do "Sobre" são os do grafo de
//! dependências.
//!
//! - toda dependência do `cargo deny list` (as plataformas do `deny.toml`), fora os crates do
//!   próprio workspace, aparece na lista embutida no app (`telas::configuracoes::sobre::avisos`),
//!   com a mesma versão e cada licença que o `cargo-deny` achou; e nenhuma sobra na lista (um crate
//!   que saiu do `Cargo.lock`);
//! - o `AVISOS-DE-TERCEIROS.txt` (o do instalador) tem uma linha para cada uma;
//! - com a libwebrtc no grafo (o crate `webrtc-sys`), o `LICENSE.md` inteiro do binário está nos
//!   avisos (a condição da exceção do ADR 0004: o FFmpeg e o OpenH264 citados).
//!
//! A lista sai do `cargo run -p avisos-de-terceiros`: o teste que falha diz para rodá-lo de novo.
//! Precisa do `cargo-deny` (o mesmo do `cargo deny check`; README, "Como compilar").

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use conversa::telas::configuracoes::sobre::avisos;
use serde_json::Value;

const REGERAR: &str = "rode `cargo run -p avisos-de-terceiros` e confira o app/avisos/";

fn raiz() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn cargo_json(argumentos: &[&str]) -> Value {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let saida = Command::new(cargo)
        .args(argumentos)
        .current_dir(raiz())
        .output()
        .unwrap_or_else(|e| panic!("cargo {}: {e}", argumentos.join(" ")));
    assert!(
        saida.status.success(),
        "cargo {} falhou (o cargo-deny está instalado?): {}",
        argumentos.join(" "),
        String::from_utf8_lossy(&saida.stderr)
    );
    serde_json::from_slice(&saida.stdout).expect("o JSON do cargo")
}

/// As dependências do `cargo deny list`, fora as do workspace: (nome, versão) → licenças.
fn dependencias() -> BTreeMap<(String, String), Vec<String>> {
    let lista = cargo_json(&["deny", "list", "--format", "json", "--layout", "crate"]);
    let metadados = cargo_json(&["metadata", "--format-version", "1", "--no-deps", "--offline"]);
    let do_workspace: BTreeSet<&str> = metadados["packages"]
        .as_array()
        .expect("os pacotes do workspace")
        .iter()
        .filter_map(|p| p["name"].as_str())
        .collect();
    assert!(do_workspace.contains("conversa"), "o metadata do workspace");
    lista
        .as_object()
        .expect("o cargo deny list por crate")
        .iter()
        .filter_map(|(chave, valor)| {
            let mut partes = chave.split(' ');
            let (nome, versao) = (partes.next()?, partes.next()?);
            if do_workspace.contains(nome) {
                return None;
            }
            let licencas = valor["licenses"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|l| l.as_str().map(str::to_string))
                .collect();
            Some(((nome.to_string(), versao.to_string()), licencas))
        })
        .collect()
}

#[test]
fn toda_dependencia_do_cargo_deny_list_aparece_no_sobre_e_nos_avisos() {
    let dependencias = dependencias();
    assert!(dependencias.len() > 100, "o grafo inteiro ({})", dependencias.len());
    let no_sobre: BTreeMap<(String, String), &str> = avisos()
        .iter()
        .filter(|a| a.tipo == "crate")
        .map(|a| ((a.nome.clone(), a.versao.clone()), a.licenca.as_str()))
        .collect();
    let texto =
        std::fs::read_to_string(raiz().join("app/avisos/AVISOS-DE-TERCEIROS.txt")).expect("o AVISOS-DE-TERCEIROS.txt");

    let faltam: Vec<String> = dependencias
        .keys()
        .filter(|c| !no_sobre.contains_key(*c))
        .map(|(n, v)| format!("{n} {v}"))
        .collect();
    assert!(faltam.is_empty(), "fora do Sobre ({REGERAR}): {faltam:?}");
    let sobram: Vec<String> = no_sobre
        .keys()
        .filter(|c| !dependencias.contains_key(*c))
        .map(|(n, v)| format!("{n} {v}"))
        .collect();
    assert!(sobram.is_empty(), "no Sobre sem estar no grafo ({REGERAR}): {sobram:?}");
    for ((nome, versao), licencas) in &dependencias {
        let mostrada = no_sobre[&(nome.clone(), versao.clone())];
        for licenca in licencas {
            assert!(
                mostrada.contains(licenca.as_str()),
                "{nome} {versao}: a licença {licenca} não está em \"{mostrada}\" ({REGERAR})"
            );
        }
        assert!(
            texto.contains(&format!("\n- {nome} {versao} — ")),
            "{nome} {versao} fora do AVISOS-DE-TERCEIROS.txt ({REGERAR})"
        );
    }
}

#[test]
fn com_a_libwebrtc_no_grafo_o_license_md_do_binario_esta_nos_avisos() {
    let com_a_libwebrtc = dependencias().keys().any(|(nome, _)| nome == "webrtc-sys");
    let no_sobre = avisos().iter().any(|a| a.nome.starts_with("libwebrtc"));
    assert_eq!(
        no_sobre, com_a_libwebrtc,
        "a libwebrtc no Sobre só com o webrtc-sys no grafo ({REGERAR})"
    );
    if com_a_libwebrtc {
        let texto = std::fs::read_to_string(raiz().join("app/avisos/AVISOS-DE-TERCEIROS.txt"))
            .expect("o AVISOS-DE-TERCEIROS.txt");
        // O texto do próprio arquivo (o título que o gerador põe), não só a nota do outros.json.
        let inicio = texto
            .find("compilada pela LiveKit): LICENSE.md ==========")
            .unwrap_or_else(|| panic!("o LICENSE.md do binário da libwebrtc nos avisos ({REGERAR})"));
        let licenca = &texto[inicio..];
        let fim = licenca[1..].find("\n========== [T").map_or(licenca.len(), |f| f + 1);
        // As seções do arquivo pelo nome do componente (o binário da `webrtc-sys` 0.3.53 os põe
        // em minúsculas: "# ffmpeg", "# openh264").
        let secoes = licenca[..fim].to_lowercase();
        assert!(
            secoes.contains("\n# ffmpeg") && secoes.contains("\n# openh264"),
            "o LICENSE.md inteiro, com o FFmpeg e o OpenH264 ({REGERAR})"
        );
    }
}
