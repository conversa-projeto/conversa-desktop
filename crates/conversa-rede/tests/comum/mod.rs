//! O cenário dos testes de integração do `conversa-rede` (`http.rs`, `erro_api.rs`, `registro.rs`
//! e `servidor.rs`): o servidor HTTP falso, o endereço e o token que o cliente lê a cada requisição,
//! o aviso de sessão e o cliente; o servidor TLS autoassinado ([`autoassinado`], também do
//! `tls.rs`); e o cenário do tempo real ([`tempo_real`]). Cada arquivo de teste é um crate e usa
//! uma parte daqui.
#![allow(dead_code)]

pub mod autoassinado;
pub mod tempo_real;

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use conversa_rede::dto::{CadastroDto, LoginRequisicao, LoginResposta};
use conversa_rede::http::{ClienteHttp, ConfigHttp, FalhaHttp, Method, Requisicao, Url};
use conversa_rede::tls::Tls;
use conversa_rede::{AvisoDeSessao, ConversaApi, Token};
use conversa_testes::ServidorHttpFalso;

pub const TOKEN: &str = "tok-secreto-123";

pub struct Cenario {
    pub servidor: ServidorHttpFalso,
    base: Arc<Mutex<Option<Url>>>,
    token: Arc<Mutex<Option<Token>>>,
    pub sessao: AvisoDeSessao,
    pub http: ClienteHttp,
    pub api: ConversaApi,
}

impl Cenario {
    /// Com 1 s de prazo de leitura e duas repetições de 10 ms.
    pub async fn novo() -> Self {
        Self::com(ConfigHttp {
            leitura: Duration::from_secs(1),
            repetir_apos: vec![Duration::from_millis(10), Duration::from_millis(10)],
            ..ConfigHttp::default()
        })
        .await
    }

    pub async fn com(config: ConfigHttp) -> Self {
        let servidor = ServidorHttpFalso::subir().await;
        let base = Arc::new(Mutex::new(Some(api_de(&servidor))));
        let token = Arc::new(Mutex::new(Some(Token::new(TOKEN))));
        let sessao = AvisoDeSessao::new();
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
            sessao.clone(),
        )
        .expect("cliente");
        let api = ConversaApi::new(http.clone());
        Self {
            servidor,
            base,
            token,
            sessao,
            http,
            api,
        }
    }

    pub fn trocar_servidor(&self, base: Option<Url>) {
        *self.base.lock().unwrap_or_else(PoisonError::into_inner) = base;
    }

    pub fn trocar_token(&self, token: Option<Token>) {
        *self.token.lock().unwrap_or_else(PoisonError::into_inner) = token;
    }

    // As rotas pelo cliente HTTP, sem o `ErroApi`: os testes do transporte olham a `FalhaHttp`.

    /// `GET usuario/permissoes`, com o token.
    pub async fn permissoes(&self) -> Result<Vec<String>, FalhaHttp> {
        self.http.json(Requisicao::api(Method::GET, "usuario/permissoes")).await
    }

    /// `POST login`, pública.
    pub async fn entrar(&self, corpo: &LoginRequisicao) -> Result<LoginResposta, FalhaHttp> {
        self.http
            .json(Requisicao::api(Method::POST, "login").publica().json(corpo)?)
            .await
    }

    /// `GET cadastro`, pública.
    pub async fn cadastro(&self) -> Result<CadastroDto, FalhaHttp> {
        self.http.json(Requisicao::api(Method::GET, "cadastro").publica()).await
    }
}

pub fn api_de(servidor: &ServidorHttpFalso) -> Url {
    Url::parse(&servidor.url("/api/")).expect("url da api")
}

pub fn url(texto: &str) -> Url {
    Url::parse(texto).expect("url")
}

pub fn status(falha: &FalhaHttp) -> (u16, Option<String>, bool) {
    match falha {
        FalhaHttp::Status(resposta) => (resposta.status, resposta.campo_error(), resposta.eh_html()),
        outra => panic!("esperava um status, veio {outra:?}"),
    }
}

pub fn login(senha: &str) -> LoginRequisicao {
    LoginRequisicao {
        login: "ana".into(),
        senha: senha.into(),
        dispositivo_id: Some(12),
    }
}
