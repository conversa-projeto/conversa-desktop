// As regras de dependência entre os crates do núcleo (doc 07 §2 e D6; K `CLAUDE.md`, "Estrutura dos
// módulos"). Cada crate inclui este arquivo no próprio teste (`include!`) e confere o próprio
// `Cargo.toml`: assim a regra é provada crate a crate, sem um depender do outro.
//
// - `conversa-modelo` não depende de ninguém;
// - `conversa-rede`, `conversa-banco`, `conversa-sessao` e `conversa-registro` só do `modelo`;
// - `conversa-sistema` só do `modelo` e do `registro`;
// - `conversa-dados` junta os quatro (e o `modelo`);
// - `conversa-midia`, `conversa-webrtc` e `conversa-chamada` usam o `dados` (e o que ele usa); a
//   `chamada` também usa a `midia` e o `webrtc` (o `GerenciadorChamadas` é o dono da mídia);
// - `conversa-testes` pode usar todos;
// - **só o `app/` depende do Aylis**; a exceção é o `aylis-media`, no `conversa-midia` e no
//   `conversa-webrtc` (para tocar e para o `FrameSink`).
//
// Mudou uma regra? Mude aqui, no doc 07 §2 e registre no histórico.

/// Os crates internos que `nome` pode usar nas dependências normais e de build.
fn internas_permitidas(nome: &str) -> &'static [&'static str] {
    const BASE: &[&str] = &["conversa-modelo"];
    const DADOS: &[&str] = &[
        "conversa-modelo",
        "conversa-rede",
        "conversa-banco",
        "conversa-sessao",
        "conversa-registro",
    ];
    const SOBRE_DADOS: &[&str] = &[
        "conversa-modelo",
        "conversa-rede",
        "conversa-banco",
        "conversa-sessao",
        "conversa-registro",
        "conversa-dados",
    ];
    const CHAMADA: &[&str] = &[
        "conversa-modelo",
        "conversa-rede",
        "conversa-banco",
        "conversa-sessao",
        "conversa-registro",
        "conversa-dados",
        "conversa-midia",
        "conversa-webrtc",
    ];
    const TODOS: &[&str] = &[
        "conversa-modelo",
        "conversa-rede",
        "conversa-banco",
        "conversa-sessao",
        "conversa-registro",
        "conversa-dados",
        "conversa-midia",
        "conversa-webrtc",
        "conversa-chamada",
        "conversa-sistema",
    ];
    match nome {
        "conversa-modelo" => &[],
        "conversa-rede" | "conversa-banco" | "conversa-sessao" | "conversa-registro" => BASE,
        "conversa-sistema" => &["conversa-modelo", "conversa-registro"],
        "conversa-dados" => DADOS,
        "conversa-midia" | "conversa-webrtc" => SOBRE_DADOS,
        "conversa-chamada" => CHAMADA,
        "conversa-testes" => TODOS,
        _ => panic!("o crate {nome} não está nas regras de dependência: inclua-o em crates/regras-de-dependencia.rs"),
    }
}

/// Os crates do Aylis que `nome` pode usar (só o `app/` usa o Aylis inteiro).
fn aylis_permitido(nome: &str) -> &'static [&'static str] {
    match nome {
        "conversa-midia" | "conversa-webrtc" => &["aylis-media"],
        _ => &[],
    }
}

/// As dependências de um `Cargo.toml`: (nome, só de desenvolvimento). Lê as seções
/// `[dependencies]`, `[dev-dependencies]`, `[build-dependencies]` e as de `[target.'…'.…]`, uma
/// dependência por linha. A forma `[dependencies.nome]` não é aceita: a conferência não a leria.
fn dependencias_do_manifesto(manifesto: &str) -> Vec<(String, bool)> {
    let mut secao = String::new();
    let mut deps = Vec::new();
    for linha in manifesto.lines() {
        let linha = linha.trim();
        if linha.starts_with('[') {
            secao = linha.trim_matches(|c| c == '[' || c == ']').trim().to_string();
            assert!(
                !secao.contains("dependencies."),
                "seção [{secao}] não é aceita: use `nome = {{ ... }}` dentro de [dependencies]"
            );
            continue;
        }
        if !secao.ends_with("dependencies") || linha.is_empty() || linha.starts_with('#') {
            continue;
        }
        let Some((chave, _)) = linha.split_once('=') else {
            continue;
        };
        let nome = chave.trim().split('.').next().unwrap_or_default().trim_matches('"');
        deps.push((nome.to_string(), secao.ends_with("dev-dependencies")));
    }
    deps
}

/// Confere o `Cargo.toml` do crate `nome` contra as regras.
fn conferir_dependencias(nome: &str, manifesto: &str) {
    let internas = internas_permitidas(nome);
    let aylis = aylis_permitido(nome);
    for (dep, so_desenvolvimento) in dependencias_do_manifesto(manifesto) {
        if dep == "aylis" || dep.starts_with("aylis-") {
            assert!(
                !so_desenvolvimento && aylis.contains(&dep.as_str()),
                "{nome} não pode depender do Aylis ({dep}): só o app/ usa o Aylis (doc 07 §2)"
            );
        } else if dep.starts_with("conversa-") {
            let permitida = internas.contains(&dep.as_str()) || (so_desenvolvimento && dep == "conversa-testes");
            assert!(permitida, "{nome} não pode depender de {dep} (doc 07 §2)");
        }
    }
}
