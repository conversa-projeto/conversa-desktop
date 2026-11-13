//! Teste da 1.7 (`TODO.md`, FC-106; CLAUDE.md, "Segurança"): a validação do certificado nunca é
//! desligada. Procura no código Rust do *workspace* (crates, app e ferramentas) os jeitos de
//! aceitar qualquer certificado:
//! - os `danger_accept_invalid_certs`/`_hostnames` do `reqwest` e do `native-tls` (o
//!   `danger_soft` da paleta é uma cor, e fica de fora);
//! - o `dangerous()` e o módulo `danger` do `rustls`, por onde entra um verificador próprio;
//! - um `ServerCertVerifier` nosso (o "aceitar tudo" devolve `ServerCertVerified::assertion()`);
//! - os nomes que outras bibliotecas dão a isso (`accept_invalid`, `NoCertificateVerification`).
//!
//! Os comentários ficam de fora (a documentação pode citar o que é proibido). O verificador do
//! sistema faz o `dangerous()` dentro dele, na biblioteca: isso não é código daqui.

use std::path::{Path, PathBuf};

/// O que não pode aparecer no código (sem os comentários).
const PROIBIDOS: &[&str] = &[
    "danger_accept",
    ".dangerous(",
    "::danger",
    "ServerCertVerifier",
    "ServerCertVerified",
    "accept_invalid",
    "NoCertificateVerification",
];

/// As pastas com código Rust do *workspace*, a partir da raiz.
const PASTAS: &[&str] = &[
    "crates",
    "app/rust/src",
    "app/rust/tests",
    "app/rust/examples",
    "ferramentas",
];

fn raiz() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

fn fontes(pasta: &Path, saida: &mut Vec<PathBuf>) {
    let Ok(entradas) = std::fs::read_dir(pasta) else {
        return;
    };
    for entrada in entradas.flatten() {
        let caminho = entrada.path();
        if caminho.is_dir() {
            // O `target/` dos protótipos (o P3 tem o dele) e o que o cargo baixou não são nossos.
            if caminho.file_name().is_some_and(|n| n == "target" || n == ".aylis") {
                continue;
            }
            fontes(&caminho, saida);
        } else if caminho.extension().is_some_and(|e| e == "rs") {
            saida.push(caminho);
        }
    }
}

/// A linha sem o comentário de fim de linha (e vazia, se ela toda é comentário).
fn sem_comentario(linha: &str) -> &str {
    let linha = linha.trim_start();
    if linha.starts_with("//") {
        return "";
    }
    match linha.find("// ") {
        Some(i) => &linha[..i],
        None => linha,
    }
}

#[test]
fn nenhum_jeito_de_aceitar_qualquer_certificado() {
    let este = Path::new(file!()).file_name().expect("nome deste arquivo");
    let mut arquivos = Vec::new();
    for pasta in PASTAS {
        fontes(&raiz().join(pasta), &mut arquivos);
    }
    assert!(arquivos.len() > 20, "poucos fontes achados: {arquivos:?}");

    let mut problemas = Vec::new();
    for arquivo in arquivos.iter().filter(|a| a.file_name() != Some(este)) {
        let codigo = std::fs::read_to_string(arquivo).unwrap_or_else(|e| panic!("{}: {e}", arquivo.display()));
        for (n, linha) in codigo.lines().enumerate() {
            let codigo = sem_comentario(linha);
            for proibido in PROIBIDOS.iter().filter(|p| codigo.contains(**p)) {
                problemas.push(format!(
                    "{}:{}: `{proibido}`: {}",
                    arquivo.display(),
                    n + 1,
                    linha.trim()
                ));
            }
        }
    }
    assert!(
        problemas.is_empty(),
        "a validação do certificado não pode ser desligada (FC-106):\n{}",
        problemas.join("\n")
    );
}
