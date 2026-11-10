//! Captura as respostas do servidor de desenvolvimento como *fixtures* (TODO 1.10, FC-108), já
//! higienizadas pelo [`higienizar`] do `conversa-testes` (sem token, assinatura de URL nem
//! credencial) e conferidas pelo [`segredos_em`]: a que ainda tiver segredo não é gravada.
//!
//! Grava fora das *fixtures* versionadas (`target/fixtures-capturadas/`, ou a pasta do primeiro
//! argumento). Quem usa confere, copia para `testes/fixtures/` as que interessam e põe cada uma na
//! tabela do `crates/conversa-rede/tests/desserializacao.rs`.
//!
//! Só faz GET. Nunca escreve o token nem a senha. Variáveis de ambiente e cuidados: `LEIA.md`.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::{Arc, Mutex};

use conversa_rede::dto::LoginRequisicao;
use conversa_rede::http::{ClienteHttp, ConfigHttp, FalhaHttp, Method, Requisicao, Url};
use conversa_rede::tls::Tls;
use conversa_rede::{AvisoDeSessao, ConversaApi, Token};
use conversa_testes::fixtures::{higienizar, segredos_em};

/// As rotas sem parâmetro: o nome do arquivo e o caminho.
const ROTAS: &[(&str, &str)] = &[
    ("conversas", "conversas"),
    ("contatos", "usuario/contatos"),
    ("contatos-online", "contatos/online"),
    ("presenca", "contatos/presenca"),
    ("privacidade", "usuario/privacidade"),
    ("espaco", "usuario/espaco"),
    ("usuario-permissoes", "usuario/permissoes"),
    ("atividades", "atividades"),
    ("atividades-novas", "atividades/novas"),
    ("chamadas-historico", "chamadas"),
    ("chamadas-pendentes", "chamadas/pendentes"),
    ("ice", "ice"),
    ("sip", "sip"),
    ("recursos", "recursos"),
    // Só com as permissões de administração (senão 403, e a rota fica de fora).
    ("parametros", "parametros"),
    ("permissoes", "permissoes"),
];

/// As rotas de uma conversa (`CONVERSA_CONVERSA`), com o id em `conversa`.
const ROTAS_DA_CONVERSA: &[(&str, &str)] = &[
    // Marca as mensagens como recebidas (os outros membros veem): LEIA.md.
    ("mensagens", "mensagens"),
    ("membros", "conversa/usuarios"),
    ("conversa-presentes", "conversa/presentes"),
    ("pastas", "pastas"),
];

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    match capturar().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(erro) => {
            eprintln!("erro: {erro}");
            ExitCode::FAILURE
        }
    }
}

async fn capturar() -> Result<(), String> {
    let servidor = variavel("CONVERSA_SERVIDOR").unwrap_or_else(|| "https://localhost".into());
    let api = Url::parse(&format!("{}/api/", servidor.trim_end_matches('/')))
        .map_err(|erro| format!("CONVERSA_SERVIDOR inválido: {erro}"))?;
    let pasta = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target").join("fixtures-capturadas"));

    let tls = Tls::do_sistema().map_err(|erro| format!("TLS: {erro}"))?;
    let token: Arc<Mutex<Option<Token>>> = Arc::default();
    let fonte = Arc::clone(&token);
    let http = ClienteHttp::novo(
        &tls,
        ConfigHttp::default(),
        move || Some(api.clone()),
        move || fonte.lock().ok().and_then(|token| token.clone()),
        AvisoDeSessao::new(),
    )
    .map_err(|erro| format!("cliente HTTP: {erro}"))?;

    let sessao = entrar(&ConversaApi::new(http.clone())).await?;
    *token.lock().map_err(|_| "o token ficou inacessível")? = Some(sessao);

    std::fs::create_dir_all(&pasta).map_err(|erro| format!("{}: {erro}", pasta.display()))?;
    println!("gravando em {}", pasta.display());
    let mut gravadas = 0;
    gravadas += gravar(
        &http,
        &pasta,
        "cadastro",
        Requisicao::api(Method::GET, "cadastro").publica(),
    )
    .await;
    for (nome, caminho) in ROTAS {
        gravadas += gravar(&http, &pasta, nome, Requisicao::api(Method::GET, *caminho)).await;
    }
    if let Some(conversa) = variavel("CONVERSA_CONVERSA") {
        let conversa: i64 = conversa
            .parse()
            .map_err(|_| "CONVERSA_CONVERSA deve ser o id da conversa")?;
        for (nome, caminho) in ROTAS_DA_CONVERSA {
            let requisicao = Requisicao::api(Method::GET, *caminho).consulta("conversa", conversa);
            gravadas += gravar(&http, &pasta, nome, requisicao).await;
        }
    }
    println!("{gravadas} fixtures gravadas; confira antes de copiar para testes/fixtures/");
    Ok(())
}

/// O token: o de `CONVERSA_TOKEN` ou o do login com `CONVERSA_LOGIN` e `CONVERSA_SENHA`.
async fn entrar(api: &ConversaApi) -> Result<Token, String> {
    if let Some(token) = variavel("CONVERSA_TOKEN") {
        return Ok(Token::new(token));
    }
    let (Some(login), Some(senha)) = (variavel("CONVERSA_LOGIN"), variavel("CONVERSA_SENHA")) else {
        return Err("defina CONVERSA_TOKEN, ou CONVERSA_LOGIN e CONVERSA_SENHA (LEIA.md)".into());
    };
    let dispositivo_id = match variavel("CONVERSA_DISPOSITIVO_ID") {
        Some(id) => Some(
            id.parse::<i64>()
                .map_err(|_| "CONVERSA_DISPOSITIVO_ID deve ser um número")?,
        ),
        None => {
            println!("aviso: sem CONVERSA_DISPOSITIVO_ID, o login cria um dispositivo novo na conta");
            None
        }
    };
    let resposta = api
        .login(&LoginRequisicao {
            login,
            senha,
            dispositivo_id,
        })
        .await
        .map_err(|erro| format!("login: {erro}"))?;
    if let Some(dispositivo) = &resposta.dispositivo
        && dispositivo_id.is_none()
    {
        println!(
            "dispositivo criado: {} (use CONVERSA_DISPOSITIVO_ID={} da próxima vez)",
            dispositivo.id, dispositivo.id
        );
    }
    Ok(resposta.token)
}

/// Pede, higieniza, confere e grava `<nome>.json`. Devolve 1 se gravou.
async fn gravar(http: &ClienteHttp, pasta: &Path, nome: &str, requisicao: Requisicao) -> usize {
    match capturar_uma(http, requisicao).await {
        Ok(json) => {
            let arquivo = pasta.join(format!("{nome}.json"));
            let texto = serde_json::to_string_pretty(&json).unwrap_or_default() + "\n";
            match std::fs::write(&arquivo, texto) {
                Ok(()) => {
                    println!("  {nome}: ok");
                    1
                }
                Err(erro) => {
                    println!("  {nome}: não gravou ({erro})");
                    0
                }
            }
        }
        Err(motivo) => {
            println!("  {nome}: pulada ({motivo})");
            0
        }
    }
}

async fn capturar_uma(http: &ClienteHttp, requisicao: Requisicao) -> Result<serde_json::Value, String> {
    let texto = http
        .enviar(requisicao)
        .await
        .map_err(|falha| match falha {
            // O texto do erro do servidor não vai para a tela: pode repetir o que foi pedido.
            FalhaHttp::Status(resposta) => format!("status {}", resposta.status),
            outra => outra.to_string(),
        })?
        .texto()
        .await
        .map_err(|falha| falha.to_string())?;
    let mut json: serde_json::Value = serde_json::from_str(&texto).map_err(|_| "a resposta não é JSON".to_string())?;
    higienizar(&mut json);
    let restos = segredos_em(&json);
    if restos.is_empty() {
        Ok(json)
    } else {
        Err(format!("ainda com segredo depois de higienizar: {restos:?}"))
    }
}

fn variavel(nome: &str) -> Option<String> {
    std::env::var(nome).ok().filter(|valor| !valor.trim().is_empty())
}
