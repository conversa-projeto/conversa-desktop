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

/// O token de mentira das *fixtures*: a assinatura é `base64("assinatura-falsa")`.
pub const TOKEN_FALSO: &str =
    "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiI3IiwiaXNzIjoiY29udmVyc2EubG9naW4ifQ.YXNzaW5hdHVyYS1mYWxzYQ";

/// Os valores de mentira aceitos no lugar de uma senha, credencial ou token.
const VALORES_FALSOS: &[&str] = &[TOKEN_FALSO, "c", "Y3JlZGVuY2lhbC1kZS10ZXN0ZQ==", "senha-de-teste"];

/// O que, numa *fixture*, parece um segredo de verdade (CLAUDE.md, "Testes": sem token, assinatura
/// de URL nem credencial). Confere:
/// - a chave com cara de segredo (`credential`, `token`, `…_token`, `token_…`, `…password…`,
///   `…senha…`, `…private_key…`, `…secret…`) com um texto que não é um dos [`VALORES_FALSOS`];
/// - a URL com `X-Amz-Signature` diferente de `ASSINATURA`, `X-Amz-Credential` diferente de
///   `CREDENCIAL` ou com `X-Amz-Security-Token`;
/// - o texto com cara de JWT (`eyJ….eyJ….…`) diferente do [`TOKEN_FALSO`].
pub fn segredos_em(json: &serde_json::Value) -> Vec<String> {
    let mut achados = Vec::new();
    procurar(json, "", &mut achados);
    achados
}

fn procurar(valor: &serde_json::Value, caminho: &str, achados: &mut Vec<String>) {
    match valor {
        serde_json::Value::Object(campos) => {
            for (chave, filho) in campos {
                let caminho = format!("{caminho}.{chave}");
                if let serde_json::Value::String(texto) = filho
                    && chave_de_segredo(chave)
                    && !texto.is_empty()
                    && !VALORES_FALSOS.contains(&texto.as_str())
                {
                    achados.push(format!("{caminho}: valor que não é de mentira"));
                }
                procurar(filho, &caminho, achados);
            }
        }
        serde_json::Value::Array(itens) => {
            for (posicao, item) in itens.iter().enumerate() {
                procurar(item, &format!("{caminho}[{posicao}]"), achados);
            }
        }
        serde_json::Value::String(texto) => conferir_texto(texto, caminho, achados),
        _ => {}
    }
}

fn chave_de_segredo(chave: &str) -> bool {
    let chave = chave.to_ascii_lowercase();
    chave == "credential"
        || chave == "token"
        || chave.ends_with("_token")
        || chave.starts_with("token_")
        || ["password", "senha", "private_key", "secret"]
            .iter()
            .any(|parte| chave.contains(parte))
}

fn conferir_texto(texto: &str, caminho: &str, achados: &mut Vec<String>) {
    for (parametro, falso) in [("X-Amz-Signature=", "ASSINATURA"), ("X-Amz-Credential=", "CREDENCIAL")] {
        for (posicao, _) in texto.match_indices(parametro) {
            let valor = texto[posicao + parametro.len()..].split('&').next().unwrap_or_default();
            if valor != falso {
                achados.push(format!("{caminho}: {parametro} sem o valor de mentira"));
            }
        }
    }
    if texto.contains("X-Amz-Security-Token") {
        achados.push(format!("{caminho}: X-Amz-Security-Token"));
    }
    if texto
        .split(fora_de_palavra)
        .any(|palavra| eh_jwt(palavra) && palavra != TOKEN_FALSO)
    {
        achados.push(format!("{caminho}: um JWT que não é o de mentira"));
    }
}

/// Fora de uma "palavra" de token ou de assinatura (base64url e o ponto do JWT).
fn fora_de_palavra(c: char) -> bool {
    !(c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

fn eh_jwt(palavra: &str) -> bool {
    let partes: Vec<_> = palavra.split('.').collect();
    partes.len() == 3 && partes[0].starts_with("eyJ") && partes[1].starts_with("eyJ")
}

/// Troca, numa resposta capturada do servidor de desenvolvimento, o que é segredo pelos valores
/// de mentira (a ferramenta `capturar-fixtures`, TODO 1.10): o texto das chaves de segredo, a
/// assinatura e a credencial das URLs do MinIO (o `X-Amz-Security-Token` sai) e os JWT. Depois
/// dela, [`segredos_em`] fica vazio.
pub fn higienizar(valor: &mut serde_json::Value) {
    match valor {
        serde_json::Value::Object(campos) => {
            for (chave, filho) in campos.iter_mut() {
                if let serde_json::Value::String(texto) = filho
                    && chave_de_segredo(chave)
                    && !texto.is_empty()
                {
                    *texto = valor_falso(chave, texto).to_owned();
                } else {
                    higienizar(filho);
                }
            }
        }
        serde_json::Value::Array(itens) => itens.iter_mut().for_each(higienizar),
        serde_json::Value::String(texto) => *texto = higienizar_texto(texto),
        _ => {}
    }
}

fn valor_falso(chave: &str, texto: &str) -> &'static str {
    if chave.eq_ignore_ascii_case("token") || eh_jwt(texto) {
        TOKEN_FALSO
    } else if chave.eq_ignore_ascii_case("credential") {
        "Y3JlZGVuY2lhbC1kZS10ZXN0ZQ=="
    } else {
        "senha-de-teste"
    }
}

fn higienizar_texto(texto: &str) -> String {
    let texto = match texto.split_once('?') {
        Some((endereco, consulta)) if consulta.contains("X-Amz-") => {
            let parametros: Vec<String> = consulta
                .split('&')
                .filter(|parametro| !parametro.starts_with("X-Amz-Security-Token="))
                .map(|parametro| {
                    if parametro.starts_with("X-Amz-Signature=") {
                        "X-Amz-Signature=ASSINATURA".to_owned()
                    } else if parametro.starts_with("X-Amz-Credential=") {
                        "X-Amz-Credential=CREDENCIAL".to_owned()
                    } else {
                        parametro.to_owned()
                    }
                })
                .collect();
            format!("{endereco}?{}", parametros.join("&"))
        }
        _ => texto.to_owned(),
    };
    // Os JWT soltos no texto (um token colado numa mensagem de teste, por exemplo).
    let mut saida = String::with_capacity(texto.len());
    let mut palavra = String::new();
    let fechar = |palavra: &mut String, saida: &mut String| {
        saida.push_str(if eh_jwt(palavra) { TOKEN_FALSO } else { palavra });
        palavra.clear();
    };
    for c in texto.chars() {
        if fora_de_palavra(c) {
            fechar(&mut palavra, &mut saida);
            saida.push(c);
        } else {
            palavra.push(c);
        }
    }
    fechar(&mut palavra, &mut saida);
    saida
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
            nomes.len() >= 49,
            "esperava as 31 fixtures da nova-base e as 18 da 1.10, achei {}",
            nomes.len()
        );
        for nome in nomes {
            ler_json(&nome);
        }
    }

    #[test]
    fn nenhuma_fixture_tem_segredo() {
        for nome in nomes() {
            let achados = segredos_em(&ler_json(&nome));
            assert!(achados.is_empty(), "{nome}: {achados:?}");
        }
    }

    #[test]
    fn higienizar_troca_os_segredos_e_deixa_o_resto() {
        let mut json = serde_json::json!({
            "token": "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiI3In0.assinatura-de-verdade",
            "iceServers": [{ "urls": ["turn:h:3478"], "username": "1791:7", "credential": "credencial-de-verdade" }],
            "avatar_url": "https://s/a.jpg?X-Amz-Algorithm=AWS4-HMAC-SHA256&X-Amz-Credential=AKIA0000%2F2026&X-Amz-Security-Token=sess&X-Amz-Signature=abc123",
            "sip_password": "senha-de-verdade",
            "texto": "veja eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiI4In0.outra, ok",
            "fcm_private_key_configurada": true,
            "nome": "Ana Souza",
        });
        higienizar(&mut json);
        assert_eq!(segredos_em(&json), Vec::<String>::new());
        assert_eq!(json["token"], TOKEN_FALSO);
        assert_eq!(json["iceServers"][0]["credential"], "Y3JlZGVuY2lhbC1kZS10ZXN0ZQ==");
        assert_eq!(json["iceServers"][0]["username"], "1791:7");
        assert_eq!(
            json["avatar_url"],
            "https://s/a.jpg?X-Amz-Algorithm=AWS4-HMAC-SHA256&X-Amz-Credential=CREDENCIAL&X-Amz-Signature=ASSINATURA"
        );
        assert_eq!(json["sip_password"], "senha-de-teste");
        assert_eq!(json["texto"], format!("veja {TOKEN_FALSO}, ok"));
        assert_eq!(json["fcm_private_key_configurada"], true);
        assert_eq!(json["nome"], "Ana Souza");
    }

    #[test]
    fn a_procura_acha_o_segredo_de_verdade() {
        let json = serde_json::json!({
            "token": "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiI3In0.assinatura-de-verdade",
            "iceServers": [{ "urls": "turn:h", "credential": "credencial-de-verdade" }],
            "url": "https://s/a.jpg?X-Amz-Credential=AKIA0000&X-Amz-Signature=abc123",
            "sip_password": "senha-de-verdade",
            "texto": "veja eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiI4In0.outra",
            "fcm_private_key_configurada": true,
            "turn_password": "senha-de-teste",
        });
        let achados = segredos_em(&json);
        assert_eq!(achados.len(), 7, "{achados:#?}");
        let caminhos = achados.join("\n");
        for caminho in [".token", ".iceServers[0].credential", ".url", ".sip_password", ".texto"] {
            assert!(caminhos.contains(caminho), "{caminho} não foi achado:\n{caminhos}");
        }
        assert!(!caminhos.contains("turn_password") && !caminhos.contains("configurada"));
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
