//! Teste da 4.6 (`TODO.md`, FC-956, DSK-31; doc 07 D12 e §3.5): onde o app guarda o que é do
//! computador no Windows. O banco, o cofre da sessão, o registro e o cache de anexos ficam no
//! perfil local (`%LOCALAPPDATA%\Conversa`); só as preferências vão para o perfil móvel
//! (`%APPDATA%\Conversa`); nada sai da pasta do exe. A cota, o "Limpar cache" e o fim da sessão
//! estão em `tests/downloads.rs`, com o servidor falso.
#![cfg(windows)]

use std::path::{Path, PathBuf};

fn pasta_do_windows(variavel: &str) -> PathBuf {
    PathBuf::from(std::env::var_os(variavel).unwrap_or_else(|| panic!("sem {variavel}")))
}

#[test]
fn os_dados_ficam_no_perfil_local_as_preferencias_no_movel_e_nada_na_pasta_do_exe() {
    let local = pasta_do_windows("LOCALAPPDATA");
    let movel = pasta_do_windows("APPDATA");
    let cache = conversa_dados::caminho_padrao_do_cache().expect("cache");
    let preferencias = conversa_sessao::caminho_padrao_das_preferencias().expect("preferências");
    let locais = [
        ("o banco", conversa_banco::caminho_padrao().expect("banco")),
        (
            "o cofre da sessão",
            conversa_sessao::caminho_padrao_da_sessao().expect("sessão"),
        ),
        ("o registro", conversa_registro::pasta_padrao().expect("registro")),
        ("o cache de anexos", cache.clone()),
    ];

    assert_eq!(cache, local.join("Conversa").join("cache").join("anexos"));
    for (nome, caminho) in &locais {
        assert!(
            caminho.starts_with(local.join("Conversa")),
            "{nome} fora do perfil local: {caminho:?}"
        );
        assert!(!caminho.starts_with(&movel), "{nome} no perfil móvel: {caminho:?}");
    }
    assert_eq!(preferencias, movel.join("Conversa").join("preferencias.json"));

    // Nenhum caminho sai da pasta do exe (no app instalado, `Program Files`, que não é gravável).
    let exe = std::env::current_exe().expect("exe");
    let pasta_do_exe = exe.parent().unwrap_or(Path::new("/"));
    for caminho in locais.iter().map(|(_, caminho)| caminho).chain([&preferencias]) {
        assert!(!caminho.starts_with(pasta_do_exe), "na pasta do exe: {caminho:?}");
    }
}
