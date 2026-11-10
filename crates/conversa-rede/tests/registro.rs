//! O que vai ao registro (`tracing`; CLAUDE.md, "Segurança"): nunca o token, a senha nem o
//! conteúdo, só o resumo. Do cliente HTTP (1.8: uma linha por requisição, sem o token, o corpo nem
//! a assinatura das URLs; as tentativas de quando o servidor está fora do ar), do `ErroApi` (1.9: o
//! erro cru do banco sem os valores; os textos para a pessoa não vão de novo) e do `RealtimeClient`
//! (1.14: só o resumo de cada evento).
//!
//! Num binário só deles, e cada teste **começa** pela captura. O `tracing` guarda, para cada ponto
//! de registro, se algum assinante o ouve. Um teste sem captura, rodando ao mesmo tempo em outra
//! thread, que passasse por um ponto pela primeira vez bem na hora em que uma captura começava,
//! deixava o ponto marcado como "ninguém ouve", e uma linha sumia do registro (o teste passava
//! sozinho e falhava às vezes com os outros). Aqui, todo ponto é visto já com uma captura
//! instalada.

mod comum;

use std::time::Duration;

use comum::tempo_real::{esperar, montar, proximo, rapido};
use comum::{Cenario, TOKEN, login, url};
use conversa_rede::http::{ConfigHttp, FalhaHttp, Method, Requisicao};
use conversa_rede::tempo_real::EstadoConexao;
use conversa_rede::{ErroApi, Token};
use conversa_testes::{RegistroCapturado, RespostaFalsa};
use serde_json::json;

// O cliente HTTP (1.8).

#[tokio::test]
async fn servidor_fora_do_ar_e_sem_conexao_depois_das_tentativas() {
    let (registro, _guarda) = RegistroCapturado::instalar();
    // No Windows, a conexão recusada numa porta local leva uns 2 s (ele tenta o SYN de novo), e o
    // prazo de leitura do `reqwest` conta desde o envio: com 1 s, viraria prazo.
    let c = Cenario::com(ConfigHttp {
        leitura: Duration::from_secs(10),
        repetir_apos: vec![Duration::from_millis(10)],
        ..ConfigHttp::default()
    })
    .await;
    // Uma porta que acabou de ser liberada: ninguém escuta nela.
    let porta = {
        let ouvinte = std::net::TcpListener::bind("127.0.0.1:0").expect("porta");
        ouvinte.local_addr().expect("endereço").port()
    };
    c.trocar_servidor(Some(url(&format!("http://127.0.0.1:{porta}/api/"))));

    let falha = c.permissoes().await.expect_err("fora do ar");

    assert!(matches!(falha, FalhaHttp::Conexao(_)), "{falha:?}");
    let linhas = registro.com("/api/usuario/permissoes");
    assert_eq!(linhas.len(), 2, "duas tentativas: {linhas:?}");
    assert!(
        linhas[0].contains("✗ sem conexão") && linhas[0].contains("de novo em 10 ms"),
        "{linhas:?}"
    );
    assert!(!linhas[1].contains("de novo"), "{linhas:?}");
}

#[tokio::test]
async fn o_registro_tem_uma_linha_por_requisicao_sem_token_nem_corpo() {
    let (registro, _guarda) = RegistroCapturado::instalar();
    let c = Cenario::novo().await;
    c.servidor.responder(RespostaFalsa::json(200, r#"["mensagens"]"#));
    c.servidor
        .responder(RespostaFalsa::json(401, r#"{"error":"Senha incorreta!"}"#));
    c.servidor
        .responder(RespostaFalsa::json(200, r#"[1, "o segredo da reunião"]"#));
    c.servidor.responder(RespostaFalsa::json(200, "[]"));
    c.servidor.responder(RespostaFalsa::html(502, "<html>502</html>"));
    c.servidor.responder(RespostaFalsa::vazia(200));

    c.permissoes().await.expect("permissões");
    let _ = c.entrar(&login("senha-secreta-da-ana")).await;
    let _ = c
        .http
        .json::<Vec<i64>>(Requisicao::api(Method::GET, "contatos/online"))
        .await;
    let pesquisa = Requisicao::api(Method::GET, "pesquisar")
        .consulta("conversa", 0)
        .consulta("texto", "reunião confidencial");
    let _: Vec<i64> = c.http.json(pesquisa).await.expect("pesquisa");
    let _ = c.cadastro().await;
    let assinada = url(&c
        .servidor
        .url("/storage/x.jpg?X-Amz-Credential=AK123&X-Amz-Signature=abc123"));
    c.http
        .sem_resposta(Requisicao::url(Method::GET, assinada))
        .await
        .expect("storage");

    // As linhas do cliente; as da biblioteca (o `hyper_util` registra a conexão em `trace` e
    // `debug`) também entram na procura do que não pode aparecer.
    let linhas = registro.do_alvo("conversa_rede");
    let todas = registro.linhas();
    let porta = c.servidor.porta();
    let esperadas = [
        format!("GET http://127.0.0.1:{porta}/api/usuario/permissoes → 200"),
        format!("POST http://127.0.0.1:{porta}/api/login → 401"),
        format!("GET http://127.0.0.1:{porta}/api/contatos/online → 200"),
        format!("GET http://127.0.0.1:{porta}/api/pesquisar?conversa=0&texto=… → 200"),
        format!("GET http://127.0.0.1:{porta}/api/cadastro → 502"),
        format!("GET http://127.0.0.1:{porta}/storage/x.jpg?X-Amz-Credential=…&X-Amz-Signature=… → 200"),
    ];
    for proibido in [
        TOKEN,
        "Bearer",
        "senha-secreta",
        "segredo",
        "confidencial",
        "reunião",
        "abc123",
        "AK123",
    ] {
        assert!(
            todas.iter().all(|linha| !linha.contains(proibido)),
            "{proibido:?} no registro: {todas:#?}"
        );
    }
    assert!(
        todas
            .iter()
            .all(|linha| !linha.to_lowercase().contains("authorization")),
        "cabeçalho no registro: {todas:#?}"
    );
    for esperada in &esperadas {
        assert_eq!(
            registro.com(esperada).len(),
            1,
            "falta a linha {esperada:?} em {linhas:#?}"
        );
    }
    assert_eq!(linhas.len(), esperadas.len(), "uma linha por requisição: {linhas:#?}");
    // O nível sobe com o problema.
    assert!(registro.com(" → 200 ")[0].starts_with("DEBUG "), "{linhas:#?}");
    assert!(registro.com(" → 401 ")[0].starts_with("INFO "), "{linhas:#?}");
    assert!(registro.com(" → 502 ")[0].starts_with("WARN "), "{linhas:#?}");
    assert!(registro.com("resposta inválida")[0].starts_with("WARN "), "{linhas:#?}");
    assert!(registro.com("/api/login → 401")[0].contains("enviou "), "{linhas:#?}");
}

// O ErroApi (1.9).

#[tokio::test]
async fn o_erro_cru_do_banco_vai_ao_registro_sem_os_valores_e_nao_a_tela() {
    let (registro, _guarda) = RegistroCapturado::instalar();
    let c = Cenario::novo().await;
    c.servidor.responder(RespostaFalsa::json(
        500,
        r#"{"error":"invalid input syntax for type integer: \"o segredo da reunião\""}"#,
    ));
    c.servidor.responder(RespostaFalsa::json(
        400,
        r#"{"error":"Campo \"conversa\" é obrigatório e não foi informado!"}"#,
    ));

    let erro = c.api.minhas_permissoes().await.expect_err("500");
    assert!(matches!(erro, ErroApi::Servidor { status: 500, .. }), "{erro:?}");
    assert_eq!(erro.texto_do_servidor(), None, "o 500 não vai para a tela");
    let erro = c.api.minhas_permissoes().await.expect_err("400");
    assert_eq!(
        erro.texto_do_servidor(),
        None,
        "a validação de esquema não vai para a tela"
    );

    let linhas = registro.com("erro da API");
    assert_eq!(linhas.len(), 2, "{linhas:#?}");
    assert!(linhas[0].starts_with("WARN "), "{linhas:#?}");
    assert!(
        linhas[0].contains(r#"Servidor 500: invalid input syntax for type integer: "…""#),
        "{linhas:#?}"
    );
    assert!(linhas[1].contains("Servidor 400: Campo"), "{linhas:#?}");
    let todas = registro.linhas();
    assert!(
        todas.iter().all(|linha| !linha.contains("segredo")),
        "o valor no registro: {todas:#?}"
    );
}

#[tokio::test]
async fn os_textos_da_pessoa_nao_vao_ao_registro_de_novo() {
    let (registro, _guarda) = RegistroCapturado::instalar();
    let c = Cenario::novo().await;
    c.servidor
        .responder(RespostaFalsa::json(401, r#"{"error":"Senha incorreta!"}"#));

    let _ = c.api.login(&login("x")).await;

    assert!(registro.com("erro da API").is_empty(), "{:#?}", registro.linhas());
}

// O RealtimeClient (1.14).

#[tokio::test(start_paused = true)]
async fn no_registro_nao_vai_o_token_nem_o_conteudo() {
    let (registro, _guarda) = RegistroCapturado::instalar();
    let m = montar(rapido());
    let mut eventos = m.cliente.assinar();
    m.cliente.conectar(Token::new("eyJ.token-secreto.assinatura"));
    let mut conexao = m.socket.proxima().await;
    conexao.texto().await;
    esperar(&m.cliente, EstadoConexao::Conectado).await;
    conexao.enviar(r#"{"tipo":2,"titulo":"Fulana de Tal","mensagem":"a senha do cofre é 9876"}"#);
    conexao.enviar(r#"{"tipo":7,"conversa_id":1,"mensagem_id":2,"usuario_id":3,"emoji":"🤫","acao":"add"}"#);
    conexao.enviar(r#"{"tipo":99,"segredo":"campo de um tipo novo"}"#);
    for _ in 0..3 {
        proximo(&mut eventos).await;
    }
    let mut dados = serde_json::Map::new();
    dados.insert("acao".into(), json!("chat"));
    dados.insert("texto".into(), json!("o texto do chat da chamada"));
    assert!(m.cliente.enviar_sinal(5, dados));
    conexao.texto().await;
    m.cliente.desconectar();
    conexao.fim().await;

    let linhas = registro.linhas().join("\n");
    for proibido in [
        "token-secreto",
        "Fulana",
        "9876",
        "🤫",
        "campo de um tipo novo",
        "texto do chat",
    ] {
        assert!(!linhas.contains(proibido), "{proibido:?} foi ao registro:\n{linhas}");
    }
    for esperado in [
        "mensagem nova",
        "reação posta pelo usuário 3",
        "tipo desconhecido 99",
        "sinal chat na chamada 5",
        "abrindo o socket",
    ] {
        assert!(linhas.contains(esperado), "{esperado:?} faltou no registro:\n{linhas}");
    }
}
