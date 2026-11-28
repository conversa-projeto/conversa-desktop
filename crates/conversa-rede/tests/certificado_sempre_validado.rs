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
//!
//! **A única exceção** é o `conversa-rede/src/certificado_local.rs` (decisão do responsável,
//! 2026-11-28, registro `2026-11-28-60`): o verificador que delega ao do sistema e, só num host de
//! rede local, fixa a impressão do certificado. Nele também não pode haver o "aceitar tudo"
//! ([`SEMPRE_PROIBIDOS`]), e ele tem de delegar ao verificador do sistema.

use std::path::{Path, PathBuf};

/// O verificador da rede local, o único que pode usar o `danger` do `rustls`.
const EXCECAO: &str = "certificado_local.rs";

/// O que nem a exceção pode ter.
const SEMPRE_PROIBIDOS: &[&str] = &["danger_accept", "accept_invalid", "NoCertificateVerification"];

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

    let excecao = raiz().join("crates/conversa-rede/src").join(EXCECAO);
    let mut problemas = Vec::new();
    for arquivo in arquivos.iter().filter(|a| a.file_name() != Some(este)) {
        let codigo = std::fs::read_to_string(arquivo).unwrap_or_else(|e| panic!("{}: {e}", arquivo.display()));
        let proibidos = if mesmo_arquivo(arquivo, &excecao) {
            SEMPRE_PROIBIDOS
        } else {
            PROIBIDOS
        };
        for (n, linha) in codigo.lines().enumerate() {
            let codigo = sem_comentario(linha);
            for proibido in proibidos.iter().filter(|p| codigo.contains(**p)) {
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

fn mesmo_arquivo(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

/// A exceção delega ao verificador do sistema: a recusa dele só é trocada pela fixação num host
/// de rede local.
#[test]
fn a_excecao_da_rede_local_delega_ao_verificador_do_sistema() {
    let caminho = raiz().join("crates/conversa-rede/src").join(EXCECAO);
    let codigo = std::fs::read_to_string(&caminho).unwrap_or_else(|e| panic!("{}: {e}", caminho.display()));
    for exigido in [
        "rustls_platform_verifier::Verifier::new",
        ".verify_server_cert(end_entity, intermediates, server_name, ocsp_response, now)",
        "host_local(&host) && substituivel(&recusa)",
        "self.sistema.verify_tls12_signature(",
        "self.sistema.verify_tls13_signature(",
    ] {
        assert!(codigo.contains(exigido), "{EXCECAO} sem `{exigido}`");
    }
}
