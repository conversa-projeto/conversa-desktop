//! Testes da 1.8 (`TODO.md`, FC-107; porte de K `RedeTest.kt`): o cliente HTTP de verdade contra o
//! servidor HTTP falso do `conversa-testes`. Sucesso, 401, `{error}`, HTML 502 e 503, prazo, JSON
//! inválido, acentos e emoji de ida e volta, o token só na API e o registro sem token nem corpo.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use conversa_rede::dto::{LoginRequisicao, LoginResposta};
use conversa_rede::http::{ClienteHttp, ConfigHttp, FalhaHttp, Method, Requisicao, Url};
use conversa_rede::tls::Tls;
use conversa_rede::{ConversaApi, Token};
use conversa_testes::{RegistroCapturado, RespostaFalsa, ServidorHttpFalso};
use serde::{Deserialize, Serialize};

const TOKEN: &str = "tok-secreto-123";

/// O servidor falso, o endereço e o token que o cliente lê a cada requisição, e o cliente.
struct Cenario {
    servidor: ServidorHttpFalso,
    base: Arc<Mutex<Option<Url>>>,
    token: Arc<Mutex<Option<Token>>>,
    http: ClienteHttp,
    api: ConversaApi,
}

impl Cenario {
    /// Com 1 s de prazo de leitura e duas repetições de 10 ms.
    async fn novo() -> Self {
        Self::com(ConfigHttp {
            leitura: Duration::from_secs(1),
            repetir_apos: vec![Duration::from_millis(10), Duration::from_millis(10)],
            ..ConfigHttp::default()
        })
        .await
    }

    async fn com(config: ConfigHttp) -> Self {
        let servidor = ServidorHttpFalso::subir().await;
        let base = Arc::new(Mutex::new(Some(api_de(&servidor))));
        let token = Arc::new(Mutex::new(Some(Token::new(TOKEN))));
        let http = ClienteHttp::novo(
            &Tls::do_sistema().expect("tls"),
            config,
            {
                let base = Arc::clone(&base);
                move || base.lock().unwrap_or_else(PoisonError::into_inner).clone()
            },
            {
                let token = Arc::clone(&token);
                move || token.lock().unwrap_or_else(PoisonError::into_inner).clone()
            },
        )
        .expect("cliente");
        let api = ConversaApi::new(http.clone());
        Self {
            servidor,
            base,
            token,
            http,
            api,
        }
    }

    fn trocar_servidor(&self, base: Option<Url>) {
        *self.base.lock().unwrap_or_else(PoisonError::into_inner) = base;
    }

    fn trocar_token(&self, token: Option<Token>) {
        *self.token.lock().unwrap_or_else(PoisonError::into_inner) = token;
    }
}

fn api_de(servidor: &ServidorHttpFalso) -> Url {
    Url::parse(&servidor.url("/api/")).expect("url da api")
}

fn url(texto: &str) -> Url {
    Url::parse(texto).expect("url")
}

fn status(falha: &FalhaHttp) -> (u16, Option<String>, bool) {
    match falha {
        FalhaHttp::Status(resposta) => (resposta.status, resposta.campo_error(), resposta.eh_html()),
        outra => panic!("esperava um status, veio {outra:?}"),
    }
}

fn login(senha: &str) -> LoginRequisicao {
    LoginRequisicao {
        login: "ana".into(),
        senha: senha.into(),
        dispositivo_id: Some(12),
    }
}

#[tokio::test]
async fn sucesso_monta_o_endereco_e_manda_o_token() {
    let c = Cenario::novo().await;
    c.servidor
        .responder(RespostaFalsa::json(200, r#"["mensagens","imagens"]"#));

    let permissoes = c.api.minhas_permissoes().await.expect("permissões");

    assert_eq!(permissoes, ["mensagens", "imagens"]);
    let recebida = c.servidor.esperar(1).await;
    assert_eq!(recebida.metodo, "GET");
    assert_eq!(recebida.caminho(), "/api/usuario/permissoes");
    assert_eq!(recebida.cabecalho("authorization"), Some("Bearer tok-secreto-123"));
    let agente = recebida.cabecalho("user-agent").unwrap_or_default();
    assert!(agente.starts_with("ConversaDesktop/"), "{agente}");
}

#[tokio::test]
async fn sem_sessao_nao_manda_authorization() {
    let c = Cenario::novo().await;
    c.trocar_token(None);
    c.servidor
        .responder(RespostaFalsa::json(401, r#"{"error":"Token não informado"}"#));

    let falha = c.api.minhas_permissoes().await.expect_err("401");

    assert_eq!(status(&falha), (401, Some("Token não informado".into()), false));
    assert_eq!(c.servidor.esperar(1).await.cabecalho("authorization"), None);
}

#[tokio::test]
async fn token_so_vai_para_a_api_do_servidor_nunca_para_o_storage_nem_para_outro_servidor() {
    let c = Cenario::novo().await;
    let outro = ServidorHttpFalso::subir().await;
    for _ in 0..3 {
        c.servidor.responder(RespostaFalsa::vazia(200));
    }
    outro.responder(RespostaFalsa::vazia(200));

    // URL assinada do MinIO no mesmo servidor: com o Authorization, o MinIO recusa.
    let assinada = url(&c.servidor.url("/storage/chat/x.jpg?X-Amz-Signature=a"));
    c.http
        .sem_resposta(Requisicao::url(Method::GET, assinada))
        .await
        .expect("storage");
    // O WHIP/WHEP do MediaMTX, que não tem autenticação.
    let whip = url(&c.servidor.url("/webrtc/call-1-u-2/whip"));
    c.http
        .sem_resposta(Requisicao::url(Method::POST, whip))
        .await
        .expect("whip");
    // O mesmo caminho /api/, mas em outra porta: outro servidor.
    let alheia = url(&outro.url("/api/conversas"));
    c.http
        .sem_resposta(Requisicao::url(Method::GET, alheia))
        .await
        .expect("outro servidor");
    // A API do servidor configurado, pela URL completa: com o token.
    let propria = url(&c.servidor.url("/api/contatos/online"));
    c.http
        .sem_resposta(Requisicao::url(Method::GET, propria))
        .await
        .expect("api");

    let recebidas = c.servidor.recebidas();
    assert_eq!(recebidas.len(), 3);
    assert_eq!(recebidas[0].cabecalho("authorization"), None, "storage");
    assert_eq!(recebidas[1].cabecalho("authorization"), None, "whip");
    assert_eq!(recebidas[2].cabecalho("authorization"), Some("Bearer tok-secreto-123"));
    assert_eq!(
        outro.esperar(1).await.cabecalho("authorization"),
        None,
        "outro servidor"
    );
}

#[tokio::test]
async fn o_authorization_nao_entra_por_fora_da_camada() {
    let c = Cenario::novo().await;
    let requisicao = Requisicao::api(Method::GET, "conversas").cabecalho(
        reqwest::header::AUTHORIZATION,
        reqwest::header::HeaderValue::from_static("Bearer outro"),
    );

    let falha = c.http.sem_resposta(requisicao).await.expect_err("recusada");

    assert!(matches!(falha, FalhaHttp::RequisicaoInvalida(_)), "{falha:?}");
    assert!(c.servidor.recebidas().is_empty());
}

#[tokio::test]
async fn trocar_o_servidor_vale_na_proxima_requisicao_sem_refazer_o_cliente() {
    let c = Cenario::novo().await;
    let outro = ServidorHttpFalso::subir().await;
    c.servidor.responder(RespostaFalsa::json(200, r#"["a"]"#));
    outro.responder(RespostaFalsa::json(200, r#"["b"]"#));

    assert_eq!(c.api.minhas_permissoes().await.expect("primeiro"), ["a"]);
    c.trocar_servidor(Some(api_de(&outro)));
    assert_eq!(c.api.minhas_permissoes().await.expect("segundo"), ["b"]);

    let recebida = outro.esperar(1).await;
    assert_eq!(recebida.caminho(), "/api/usuario/permissoes");
    assert_eq!(recebida.cabecalho("authorization"), Some("Bearer tok-secreto-123"));
}

#[tokio::test]
async fn sem_servidor_configurado_nada_e_enviado() {
    let c = Cenario::novo().await;
    c.trocar_servidor(None);

    assert_eq!(c.api.minhas_permissoes().await, Err(FalhaHttp::SemServidor));
    assert!(c.servidor.recebidas().is_empty());
}

#[tokio::test]
async fn query_codificada_com_acentos_emoji_e_separadores() {
    let c = Cenario::novo().await;
    c.servidor.responder(RespostaFalsa::json(200, "[]"));
    let texto = "reunião amanhã & 😀 50%";

    let requisicao = Requisicao::api(Method::GET, "mensagens")
        .consulta("conversa", 42)
        .consulta("mensagensprevias", 80)
        .consulta("texto", texto);
    let _: Vec<i64> = c.http.json(requisicao).await.expect("mensagens");

    let recebida = c.servidor.esperar(1).await;
    assert_eq!(
        recebida.consulta_crua(),
        Some("conversa=42&mensagensprevias=80&texto=reuni%C3%A3o%20amanh%C3%A3%20%26%20%F0%9F%98%80%2050%25")
    );
    assert_eq!(recebida.parametro("conversa").as_deref(), Some("42"));
    assert_eq!(recebida.parametro("texto").as_deref(), Some(texto));
}

#[tokio::test]
async fn acentos_e_emoji_de_ida_e_volta_no_corpo() {
    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Mensagem {
        texto: String,
    }
    let c = Cenario::novo().await;
    let texto = "Reunião às 15h ☕ — ação, coração 😀 👩‍👩‍👧 🇧🇷";
    let resposta = format!(r#"{{"texto":"{texto}"}}"#);
    c.servidor.responder(RespostaFalsa::json(200, &resposta));

    let ida = Mensagem { texto: texto.into() };
    let volta: Mensagem = c
        .http
        .json(Requisicao::api(Method::PUT, "mensagem").json(&ida).expect("json"))
        .await
        .expect("mensagem");

    assert_eq!(volta, ida);
    let recebida = c.servidor.esperar(1).await;
    assert_eq!(recebida.metodo, "PUT");
    assert_eq!(
        recebida.cabecalho("content-type"),
        Some("application/json; charset=utf-8")
    );
    // O UTF-8 cru, sem `\u` escapado: o servidor guarda o que chegou.
    assert_eq!(
        recebida.corpo_texto(),
        Some(format!(r#"{{"texto":"{texto}"}}"#).as_str())
    );
}

#[tokio::test]
async fn login_e_publico_e_o_401_dele_traz_o_error() {
    let c = Cenario::novo().await;
    c.servidor
        .responder(RespostaFalsa::json(401, r#"{"error":"Senha incorreta!"}"#));

    let falha = c.api.login(&login("x")).await.expect_err("senha errada");

    assert_eq!(status(&falha), (401, Some("Senha incorreta!".into()), false));
    let recebida = c.servidor.esperar(1).await;
    assert_eq!(recebida.metodo, "POST");
    assert_eq!(recebida.caminho(), "/api/login");
    assert_eq!(
        recebida.cabecalho("authorization"),
        None,
        "rota pública, mesmo com sessão"
    );
    assert_eq!(
        recebida.corpo_texto(),
        Some(r#"{"login":"ana","senha":"x","dispositivo_id":12}"#)
    );
}

#[tokio::test]
async fn login_com_sucesso_e_sem_token() {
    let c = Cenario::novo().await;
    c.servidor.responder(RespostaFalsa::json(
        200,
        r#"{"id":7,"nome":"Ana Souza","email":"ana@x.com","telefone":null,"avatar_identificador":null,
           "dispositivo":{"id":12,"nome":"desconhecido","modelo":"desconhecido","versao_so":"desconhecido",
           "plataforma":"desconhecido","ativo":true},"token":"eyJ.novo"}"#,
    ));
    c.servidor
        .responder(RespostaFalsa::json(200, r#"{"id":7,"nome":"Ana","token":""}"#));

    let resposta: LoginResposta = c.api.login(&login("x")).await.expect("login");
    assert_eq!((resposta.id, resposta.nome.as_str()), (7, "Ana Souza"));
    assert_eq!(resposta.token.valor(), "eyJ.novo");
    assert_eq!(resposta.dispositivo.map(|d| d.id), Some(12));

    let falha = c.api.login(&login("x")).await.expect_err("sem token");
    assert!(matches!(falha, FalhaHttp::RespostaInvalida(_)), "{falha:?}");
}

#[tokio::test]
async fn token_vencido_e_401_com_o_error() {
    let c = Cenario::novo().await;
    c.servidor
        .responder(RespostaFalsa::json(401, r#"{"error":"Token inválido ou expirado"}"#));

    let falha = c.api.minhas_permissoes().await.expect_err("401");

    assert_eq!(status(&falha), (401, Some("Token inválido ou expirado".into()), false));
}

#[tokio::test]
async fn erro_do_servidor_traz_o_campo_error() {
    let c = Cenario::novo().await;
    c.servidor.responder(RespostaFalsa::json(
        403,
        r#"{"error":"Você não tem permissão para: enviar imagens."}"#,
    ));

    let falha = c.api.minhas_permissoes().await.expect_err("403");

    assert_eq!(
        status(&falha),
        (403, Some("Você não tem permissão para: enviar imagens.".into()), false)
    );
}

#[tokio::test]
async fn pagina_html_do_nginx_no_502() {
    let c = Cenario::novo().await;
    c.servidor
        .responder(RespostaFalsa::html(502, "<html><body>502 Bad Gateway</body></html>"));

    let falha = c.api.minhas_permissoes().await.expect_err("502");

    assert_eq!(status(&falha), (502, None, true));
}

#[tokio::test]
async fn html_503_do_limite_do_login() {
    let c = Cenario::novo().await;
    c.servidor.responder(RespostaFalsa::html(
        503,
        "<html>503 Service Temporarily Unavailable</html>",
    ));

    let falha = c.api.login(&login("x")).await.expect_err("503");

    assert_eq!(status(&falha), (503, None, true));
    assert_eq!(c.servidor.recebidas().len(), 1, "o POST não é repetido");
}

#[tokio::test]
async fn tempo_esgotado_vira_prazo() {
    let c = Cenario::novo().await;
    c.servidor
        .responder(RespostaFalsa::json(200, "[]").com_atraso(Duration::from_secs(3)));
    let inicio = Instant::now();

    let falha = c.api.minhas_permissoes().await.expect_err("prazo");

    assert_eq!(falha, FalhaHttp::Prazo);
    assert!(inicio.elapsed() < Duration::from_millis(2500), "{:?}", inicio.elapsed());
    assert_eq!(c.servidor.recebidas().len(), 1, "o prazo não é repetido");
}

#[tokio::test]
async fn json_inesperado_vira_resposta_invalida_sem_os_textos() {
    let c = Cenario::novo().await;
    c.servidor.responder(RespostaFalsa::json(200, r#"{"nao":"lista"}"#));
    c.servidor
        .responder(RespostaFalsa::json(200, r#"["mensagens", 5, "o segredo da reunião"]"#));
    c.servidor.responder(RespostaFalsa::json(200, "isto não é json"));

    for _ in 0..3 {
        let falha = c.api.minhas_permissoes().await.expect_err("inválida");
        let FalhaHttp::RespostaInvalida(texto) = &falha else {
            panic!("esperava resposta inválida, veio {falha:?}");
        };
        assert!(!texto.contains("segredo") && !texto.contains("lista"), "{texto}");
    }
}

#[tokio::test]
async fn nao_segue_redirecionamento() {
    let c = Cenario::novo().await;
    let outro = ServidorHttpFalso::subir().await;
    c.servidor
        .responder(RespostaFalsa::vazia(301).cabecalho("Location", &outro.url("/api/usuario/permissoes")));

    let falha = c.api.minhas_permissoes().await.expect_err("301");

    assert_eq!(status(&falha).0, 301);
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(outro.recebidas().is_empty(), "o token não segue o redirecionamento");
}

#[tokio::test]
async fn get_que_perdeu_a_conexao_e_repetido_e_post_nao() {
    let c = Cenario::novo().await;
    c.servidor.responder(RespostaFalsa::fechar_sem_responder());
    c.servidor.responder(RespostaFalsa::json(200, r#"["mensagens"]"#));

    assert_eq!(c.api.minhas_permissoes().await.expect("na segunda"), ["mensagens"]);
    assert_eq!(c.servidor.recebidas().len(), 2);

    c.servidor.responder(RespostaFalsa::fechar_sem_responder());
    let falha = c.api.login(&login("x")).await.expect_err("POST sem resposta");
    assert!(matches!(falha, FalhaHttp::Conexao(_)), "{falha:?}");
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(c.servidor.recebidas().len(), 3, "o POST foi uma vez só");
}

#[tokio::test]
async fn servidor_fora_do_ar_e_sem_conexao_depois_das_tentativas() {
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
    let (registro, _guarda) = RegistroCapturado::instalar();

    let falha = c.api.minhas_permissoes().await.expect_err("fora do ar");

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
async fn download_e_upload_em_partes() {
    let c = Cenario::novo().await;
    let arquivo: Vec<u8> = (0..1_048_576u32).map(|i| (i % 251) as u8).collect();
    c.servidor
        .responder(RespostaFalsa::com_corpo(200, "image/jpeg", arquivo.clone()));
    c.servidor.responder(RespostaFalsa::vazia(200));

    let assinada = url(&c.servidor.url("/storage/conversa/abc.jpg?X-Amz-Signature=abc123"));
    let mut resposta = c
        .http
        .enviar(Requisicao::url(Method::GET, assinada.clone()))
        .await
        .expect("download");
    assert_eq!(resposta.tamanho(), Some(arquivo.len() as u64));
    let mut baixado = Vec::new();
    let mut partes = 0;
    while let Some(parte) = resposta.parte().await.expect("parte") {
        baixado.extend_from_slice(&parte);
        partes += 1;
    }
    drop(resposta);
    assert_eq!(baixado, arquivo);
    assert!(partes > 1, "chegou aos pedaços");

    let pedacos: Vec<Result<Vec<u8>, std::io::Error>> =
        arquivo.chunks(300_000).map(|pedaco| Ok(pedaco.to_vec())).collect();
    let upload = Requisicao::url(Method::PUT, assinada).corpo_em_partes(
        futures_util::stream::iter(pedacos),
        reqwest::header::HeaderValue::from_static("image/jpeg"),
        arquivo.len() as u64,
    );
    c.http.sem_resposta(upload).await.expect("upload");

    let recebida = c.servidor.esperar(2).await;
    assert_eq!(recebida.metodo, "PUT");
    assert_eq!(recebida.corpo.len(), arquivo.len());
    assert!(recebida.corpo == arquivo, "o arquivo chegou inteiro");
    assert_eq!(recebida.cabecalho("content-length"), Some("1048576"));
    assert_eq!(recebida.cabecalho("authorization"), None);
}

#[tokio::test]
async fn o_registro_tem_uma_linha_por_requisicao_sem_token_nem_corpo() {
    let c = Cenario::novo().await;
    let (registro, _guarda) = RegistroCapturado::instalar();
    c.servidor.responder(RespostaFalsa::json(200, r#"["mensagens"]"#));
    c.servidor
        .responder(RespostaFalsa::json(401, r#"{"error":"Senha incorreta!"}"#));
    c.servidor
        .responder(RespostaFalsa::json(200, r#"[1, "o segredo da reunião"]"#));
    c.servidor.responder(RespostaFalsa::json(200, "[]"));
    c.servidor.responder(RespostaFalsa::html(502, "<html>502</html>"));
    c.servidor.responder(RespostaFalsa::vazia(200));

    c.api.minhas_permissoes().await.expect("permissões");
    let _ = c.api.login(&login("senha-secreta-da-ana")).await;
    let _ = c
        .http
        .json::<Vec<i64>>(Requisicao::api(Method::GET, "contatos/online"))
        .await;
    let pesquisa = Requisicao::api(Method::GET, "pesquisar")
        .consulta("conversa", 0)
        .consulta("texto", "reunião confidencial");
    let _: Vec<i64> = c.http.json(pesquisa).await.expect("pesquisa");
    let _ = c.api.cadastro().await;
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

/// Com o servidor de desenvolvimento no ar (`CONVERSA_SERVIDOR`, padrão `https://localhost`), pelo
/// TLS de verdade: `cargo test -p conversa-rede --test http -- --ignored`. Só rotas que não mudam
/// nada (sem login: o limite de login do nginx vale para a rede inteira no desenvolvimento).
#[tokio::test]
#[ignore = "precisa do servidor de desenvolvimento no ar"]
async fn conversa_com_o_servidor_de_desenvolvimento() {
    let servidor = std::env::var("CONVERSA_SERVIDOR").unwrap_or_else(|_| "https://localhost".into());
    let base = url(&format!("{}/api/", servidor.trim_end_matches('/')));
    let token = Arc::new(Mutex::new(None::<Token>));
    let http = ClienteHttp::novo(
        &Tls::do_sistema().expect("tls"),
        ConfigHttp::default(),
        move || Some(base.clone()),
        {
            let token = Arc::clone(&token);
            move || token.lock().unwrap_or_else(PoisonError::into_inner).clone()
        },
    )
    .expect("cliente");
    let api = ConversaApi::new(http);

    let cadastro = api.cadastro().await.expect("GET /cadastro é pública");
    println!("cadastro aberto: {}", cadastro.aberto);

    let falha = api.minhas_permissoes().await.expect_err("sem token");
    assert_eq!(status(&falha), (401, Some("Token não informado".into()), false));

    *token.lock().unwrap_or_else(PoisonError::into_inner) = Some(Token::new("nao.e.um.jwt"));
    let falha = api.minhas_permissoes().await.expect_err("token falso");
    assert_eq!(status(&falha), (401, Some("Token inválido ou expirado".into()), false));
}
