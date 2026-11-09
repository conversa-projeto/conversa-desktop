//! As *fixtures* JSON do contrato do servidor, em `testes/fixtures/` na raiz do repositório
//! (≈ `Fixtures` do `:core:testing`). São respostas do servidor de desenvolvimento ou exemplos do
//! doc 01, **higienizadas**: sem token, assinatura de URL nem credencial (`CLAUDE.md`).

use std::path::PathBuf;

/// A pasta das *fixtures*.
pub fn pasta() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("testes")
        .join("fixtures")
}

/// O texto da *fixture* `nome` (ex.: `"login.json"`). Só nomes simples, sem pasta nem `..`.
///
/// # Panics
/// Com um nome inválido ou uma *fixture* que não existe (é para testes: o erro aparece na hora).
pub fn ler(nome: &str) -> String {
    assert!(
        nome_valido(nome),
        "nome de fixture inválido: {nome:?} (só letras, números, '-', '_' e '.')"
    );
    let caminho = pasta().join(nome);
    std::fs::read_to_string(&caminho).unwrap_or_else(|e| panic!("fixture não encontrada: {} ({e})", caminho.display()))
}

/// A *fixture* `nome` como JSON.
///
/// # Panics
/// Como [`ler`], e quando o texto não é JSON.
pub fn ler_json(nome: &str) -> serde_json::Value {
    serde_json::from_str(&ler(nome)).unwrap_or_else(|e| panic!("a fixture {nome} não é JSON: {e}"))
}

/// Os nomes das *fixtures* da pasta, em ordem.
pub fn nomes() -> Vec<String> {
    let mut nomes: Vec<String> = std::fs::read_dir(pasta())
        .map(|dir| {
            dir.filter_map(Result::ok)
                .filter_map(|e| e.file_name().into_string().ok())
                .filter(|n| n.ends_with(".json"))
                .collect()
        })
        .unwrap_or_default();
    nomes.sort();
    nomes
}

fn nome_valido(nome: &str) -> bool {
    !nome.is_empty()
        && !nome.contains("..")
        && nome
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_uma_fixture_do_contrato() {
        let login = ler_json("login.json");
        assert!(login.is_object(), "login.json deveria ser um objeto: {login}");
    }

    #[test]
    fn toda_fixture_da_pasta_e_json() {
        let nomes = nomes();
        assert!(
            nomes.len() >= 31,
            "esperava as 31 fixtures da nova-base, achei {}",
            nomes.len()
        );
        for nome in nomes {
            ler_json(&nome);
        }
    }

    #[test]
    #[should_panic(expected = "nome de fixture inválido")]
    fn recusa_um_caminho_fora_da_pasta() {
        ler("../Cargo.toml");
    }

    #[test]
    #[should_panic(expected = "nome de fixture inválido")]
    fn recusa_uma_subpasta() {
        ler("sub/login.json");
    }
}
