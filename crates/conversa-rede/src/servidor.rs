//! O endereço do servidor (TODO 1.13, FC-105, DSK-01; doc 07 §3.1; ≈ K `ServerConfig.kt` e o
//! `testar` do `ServidorRepositorio.kt`).
//!
//! Tudo passa pela mesma origem (o nginx do servidor, doc 01 §1.2), então **um** endereço dá os três
//! caminhos do app:
//! - o REST em `<base>/api/`;
//! - o WebSocket em `<base>/ws/`, com `wss` no lugar de `https` (a barra final é obrigatória: `/ws`
//!   recebe um 301, que o cliente não segue);
//! - o WebRTC (o MediaMTX, WHIP/WHEP) em `<base>/webrtc/`.
//!
//! O "Testar conexão" ([`testar_servidor`]) pede uma rota protegida sem o token: o Conversa responde
//! 401 com `{ "error": … }` (doc 01 §2.4). Uma página HTML, outro status ou um 2xx não é a API.

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use crate::http::{ClienteHttp, FalhaHttp, Method, Requisicao, Url};
use crate::tls::CertificadoRecusado;

/// O endereço do servidor Conversa, já normalizado. Dois endereços são o mesmo servidor quando a
/// base é a mesma (`"x"` e `"https://x/api"`). Clonar é barato: os endereços ficam num `Arc`
/// (o cliente HTTP lê o servidor a cada requisição).
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct ServerConfig {
    caminhos: Arc<Caminhos>,
}

#[derive(PartialEq, Eq, Hash)]
struct Caminhos {
    /// Sempre termina com a barra; sem *query*, fragmento, usuário nem senha.
    base: Url,
    api: Url,
    ws: Url,
    webrtc: Url,
}

impl ServerConfig {
    /// Lê o que a pessoa digitou, como o Kotlin:
    /// - sem o esquema, usa o `https` (o `http` só quando a pessoa escreve `http://`);
    /// - com ou sem a barra final, com ou sem o `/api` no fim (que sai);
    /// - a *query* e o fragmento saem; um subcaminho fica (`https://empresa.com/conversa`);
    /// - a porta padrão sai (`https://x:443` é `https://x/`).
    ///
    /// `None` se não for um endereço `http(s)` com servidor, se tiver espaço no meio, ou se tiver
    /// usuário e senha (que não são o endereço do servidor e iriam parar no registro).
    pub fn a_partir_de(texto: &str) -> Option<Self> {
        let limpo = texto.trim();
        if limpo.is_empty() || limpo.chars().any(char::is_whitespace) {
            return None;
        }
        let com_esquema = if limpo.contains("://") {
            limpo.to_owned()
        } else {
            format!("https://{limpo}")
        };
        let mut url = Url::parse(&com_esquema).ok()?;
        if !matches!(url.scheme(), "http" | "https") {
            return None;
        }
        if url.host_str().is_none_or(str::is_empty) {
            return None;
        }
        if !url.username().is_empty() || url.password().is_some() {
            return None;
        }

        let mut segmentos: Vec<String> = url
            .path_segments()
            .map(|partes| partes.filter(|s| !s.is_empty()).map(str::to_owned).collect())
            .unwrap_or_default();
        if segmentos.last().is_some_and(|s| s.eq_ignore_ascii_case("api")) {
            segmentos.pop();
        }
        // Os segmentos já vêm codificados (`%20`), e o `set_path` não codifica o `%` de novo.
        let caminho = if segmentos.is_empty() {
            "/".to_owned()
        } else {
            format!("/{}/", segmentos.join("/"))
        };
        url.set_path(&caminho);
        url.set_query(None);
        url.set_fragment(None);
        Self::da_base(url)
    }

    /// Os três caminhos a partir da base (que termina com a barra).
    fn da_base(base: Url) -> Option<Self> {
        let api = base.join("api/").ok()?;
        let webrtc = base.join("webrtc/").ok()?;
        let mut ws = base.join("ws/").ok()?;
        let esquema = if base.scheme() == "https" { "wss" } else { "ws" };
        // De `https` para `wss` (e de `http` para `ws`) o `url` deixa: os quatro são esquemas
        // "especiais" do WHATWG. A porta explícita fica (a padrão já saiu na leitura).
        ws.set_scheme(esquema).ok()?;
        Some(Self {
            caminhos: Arc::new(Caminhos { base, api, ws, webrtc }),
        })
    }

    /// `https://servidor/` (com a barra final): o que a tela mostra e o que vai para as
    /// preferências.
    pub fn base(&self) -> &Url {
        &self.caminhos.base
    }

    /// `<base>/api/`: a base do REST (o [`EnderecoDaApi`](crate::http::EnderecoDaApi) do cliente).
    pub fn api(&self) -> &Url {
        &self.caminhos.api
    }

    /// `wss://servidor/ws/` (`ws://` quando o servidor é `http`): o tempo real (TODO 1.14).
    pub fn ws(&self) -> &Url {
        &self.caminhos.ws
    }

    /// `<base>/webrtc/`: o WHIP/WHEP do MediaMTX (Etapa 6).
    pub fn webrtc(&self) -> &Url {
        &self.caminhos.webrtc
    }

    /// O endereço é `https` (e o WebSocket, `wss`).
    pub fn usa_tls(&self) -> bool {
        self.caminhos.base.scheme() == "https"
    }
}

impl fmt::Display for ServerConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.caminhos.base.as_str())
    }
}

/// Só a base: as outras três são dela.
impl fmt::Debug for ServerConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("ServerConfig")
            .field(&self.caminhos.base.as_str())
            .finish()
    }
}

/// O prazo do "Testar conexão" inteiro, com as repetições (o `callTimeout` do Kotlin).
pub const PRAZO_DO_TESTE: Duration = Duration::from_secs(10);

/// A rota protegida que o teste pede sem o token.
const ROTA_DO_TESTE: &str = "usuario/permissoes";

/// O que o "Testar conexão" achou (≈ K `ResultadoTesteServidor`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResultadoDoTeste {
    /// É um servidor Conversa: a rota protegida, sem o token, deu 401 com `{error}`.
    Conversa,
    /// O endereço é `http://`: o app só conecta com TLS (o token e as mensagens não andam em
    /// texto claro, e o WebSocket da 1.7 só abre `wss://`). Nada foi enviado.
    SemTls,
    /// Respondeu, mas não como o Conversa: outro site, a página do nginx, um redirecionamento.
    NaoEConversa,
    /// O certificado foi recusado (a tela mostra o guia do mkcert; a validação nunca é desligada).
    Certificado(CertificadoRecusado),
    /// O nome do servidor não existe (ou não há DNS: sem rede, o Kotlin também cai aqui).
    HostNaoEncontrado,
    /// O nginx está no ar, mas a API não (502, 503 ou 504).
    Indisponivel,
    /// Conectou (ou tentou) e nada voltou em [`PRAZO_DO_TESTE`].
    SemResposta,
    /// Não conectou: a porta recusou, a rede caiu. O texto tem as causas, sem o endereço.
    SemConexao(String),
}

/// O "Testar conexão": `GET <api>/usuario/permissoes` **sem o token**, em até
/// [`PRAZO_DO_TESTE`]. Usa o cliente do app (o mesmo TLS, que valida o certificado pelo
/// sistema). Um endereço `http://` não é testado ([`ResultadoDoTeste::SemTls`]), e o `https` que
/// falha não vira `http` (o Kotlin tenta o `http` no debug).
pub async fn testar_servidor(http: &ClienteHttp, servidor: &ServerConfig) -> ResultadoDoTeste {
    if !servidor.usa_tls() {
        return ResultadoDoTeste::SemTls;
    }
    sondar(http, servidor, PRAZO_DO_TESTE).await
}

/// O pedido e a classificação, sem a exigência do TLS (os testes daqui usam o servidor falso, que é
/// `http`).
async fn sondar(http: &ClienteHttp, servidor: &ServerConfig, prazo: Duration) -> ResultadoDoTeste {
    // Não falha: a API é um `http(s)` com a barra final, e o caminho é fixo.
    let Ok(url) = servidor.api().join(ROTA_DO_TESTE) else {
        return ResultadoDoTeste::NaoEConversa;
    };
    let requisicao = Requisicao::url(Method::GET, url).publica().prazo(prazo);
    let resposta = match tokio::time::timeout(prazo, http.enviar(requisicao)).await {
        Ok(resposta) => resposta,
        Err(_) => return ResultadoDoTeste::SemResposta,
    };
    match resposta {
        // Uma rota protegida que responde sem o token não é o Conversa.
        Ok(_) => ResultadoDoTeste::NaoEConversa,
        Err(FalhaHttp::Status(erro)) if erro.status == 401 && tem_o_campo_error(&erro.corpo) => {
            ResultadoDoTeste::Conversa
        }
        Err(FalhaHttp::Status(erro)) if matches!(erro.status, 502..=504) => ResultadoDoTeste::Indisponivel,
        Err(FalhaHttp::Status(_)) => ResultadoDoTeste::NaoEConversa,
        Err(FalhaHttp::Certificado(recusa)) => ResultadoDoTeste::Certificado(recusa),
        Err(FalhaHttp::Prazo) => ResultadoDoTeste::SemResposta,
        Err(FalhaHttp::Conexao(causas)) => {
            if nome_existe(servidor.base()).await {
                ResultadoDoTeste::SemConexao(causas)
            } else {
                ResultadoDoTeste::HostNaoEncontrado
            }
        }
        // Não acontecem com um endereço completo e sem corpo: a rota fica como "não é o Conversa".
        Err(outra @ (FalhaHttp::SemServidor | FalhaHttp::RequisicaoInvalida(_) | FalhaHttp::RespostaInvalida(_))) => {
            tracing::warn!(falha = %outra, "o teste do servidor não saiu");
            ResultadoDoTeste::NaoEConversa
        }
    }
}

/// O corpo é um objeto JSON com a chave `error` (o Kotlin aceita qualquer valor nela).
fn tem_o_campo_error(corpo: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(corpo)
        .ok()
        .and_then(|valor| valor.as_object().map(|objeto| objeto.contains_key("error")))
        .unwrap_or(false)
}

/// O nome do servidor resolve? Só depois de a conexão falhar (com um *proxy*, o nome pode não
/// resolver aqui e a requisição passar). Um IP sempre "existe".
async fn nome_existe(base: &Url) -> bool {
    let Some(nome) = base.domain() else {
        return true;
    };
    let porta = base.port_or_known_default().unwrap_or(443);
    tokio::net::lookup_host((nome, porta)).await.is_ok()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn config(texto: &str) -> ServerConfig {
        ServerConfig::a_partir_de(texto).unwrap_or_else(|| panic!("endereço válido: {texto}"))
    }

    // Os casos do `ServerConfigTest.kt`.

    #[test]
    fn https_sem_porta_da_wss_na_mesma_origem_com_a_barra_final() {
        let c = config("https://x");
        assert_eq!(c.base().as_str(), "https://x/");
        assert_eq!(c.api().as_str(), "https://x/api/");
        assert_eq!(c.ws().as_str(), "wss://x/ws/");
        assert_eq!(c.webrtc().as_str(), "https://x/webrtc/");
    }

    #[test]
    fn http_com_porta_da_ws_com_a_mesma_porta() {
        let c = config("http://x:8080");
        assert_eq!(c.ws().as_str(), "ws://x:8080/ws/");
        assert_eq!(c.api().as_str(), "http://x:8080/api/");
        assert_eq!(c.webrtc().as_str(), "http://x:8080/webrtc/");
    }

    #[test]
    fn sem_esquema_usa_o_https() {
        assert_eq!(config("192.168.2.5").base().as_str(), "https://192.168.2.5/");
        assert_eq!(config("localhost:3000").ws().as_str(), "wss://localhost:3000/ws/");
        assert_eq!(config("[::1]:8443").api().as_str(), "https://[::1]:8443/api/");
    }

    #[test]
    fn tira_o_api_do_fim_a_query_e_o_fragmento() {
        let c = config("  https://conversa.empresa.com/api/?a=1#x  ");
        assert_eq!(c.base().as_str(), "https://conversa.empresa.com/");
        assert_eq!(config("https://x/API").base().as_str(), "https://x/");
        // Só o último: um `api` no meio é um subcaminho.
        assert_eq!(
            config("https://x/api/conversa").base().as_str(),
            "https://x/api/conversa/"
        );
    }

    #[test]
    fn mantem_o_subcaminho() {
        let c = config("https://empresa.com/conversa");
        assert_eq!(c.api().as_str(), "https://empresa.com/conversa/api/");
        assert_eq!(c.ws().as_str(), "wss://empresa.com/conversa/ws/");
        assert_eq!(c.webrtc().as_str(), "https://empresa.com/conversa/webrtc/");
        // As barras repetidas saem, e o que já vem codificado não é codificado de novo.
        assert_eq!(config("https://x//a//b/").base().as_str(), "https://x/a/b/");
        assert_eq!(config("https://x/a%20b").base().as_str(), "https://x/a%20b/");
    }

    #[test]
    fn a_porta_padrao_sai_e_a_443_explicita_tambem() {
        assert_eq!(config("https://x:443/").ws().as_str(), "wss://x/ws/");
        assert_eq!(config("https://x:443/").to_string(), "https://x/");
        assert_eq!(config("http://x:80").ws().as_str(), "ws://x/ws/");
        // A 443 no `http` não é a padrão: fica.
        assert_eq!(config("http://x:443").ws().as_str(), "ws://x:443/ws/");
    }

    #[test]
    fn recusa_os_enderecos_invalidos() {
        for texto in [
            "",
            "   ",
            "ftp://x",
            "https://",
            "com espaco",
            "https://x/com espaco",
            "file:///c:/x",
            "https://ana:senha@x",
            "https://ana@x",
            "x:porta",
        ] {
            assert_eq!(ServerConfig::a_partir_de(texto), None, "{texto:?}");
        }
    }

    #[test]
    fn igualdade_pela_base() {
        assert_eq!(config("x"), config("https://x/api"));
        assert_eq!(config("HTTPS://X/"), config("https://x"));
        assert_ne!(config("x"), config("http://x"));
        assert_ne!(config("x"), config("https://x:8443"));
    }

    #[test]
    fn o_debug_e_o_texto_sao_a_base() {
        let c = config("https://x/api");
        assert_eq!(c.to_string(), "https://x/");
        assert_eq!(format!("{c:?}"), r#"ServerConfig("https://x/")"#);
    }

    #[test]
    fn so_o_https_usa_tls() {
        assert!(config("x").usa_tls());
        assert!(!config("http://x").usa_tls());
    }

    // A classificação do "Testar conexão", contra o servidor falso (que é `http`: por isso o
    // `sondar`, sem a exigência do TLS; o `testar_servidor` está em `tests/servidor.rs`).

    mod sondagem {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicBool, Ordering};

        use conversa_testes::{RespostaFalsa, ServidorHttpFalso};

        use super::*;
        use crate::http::ConfigHttp;
        use crate::tls::Tls;
        use crate::{AvisoDeSessao, Token};

        /// O cliente do app, com um token na fonte (que o teste não pode levar) e sem repetição.
        fn cliente(sessao: &AvisoDeSessao) -> ClienteHttp {
            ClienteHttp::novo(
                &Tls::do_sistema().expect("tls"),
                ConfigHttp {
                    repetir_apos: Vec::new(),
                    ..ConfigHttp::default()
                },
                || None,
                || Some(Token::new("tok-que-nao-vai")),
                sessao.clone(),
            )
            .expect("cliente")
        }

        async fn sondar_com(resposta: RespostaFalsa) -> (ResultadoDoTeste, ServidorHttpFalso) {
            let servidor = ServidorHttpFalso::subir().await;
            servidor.responder(resposta);
            let sessao = AvisoDeSessao::new();
            let resultado = sondar(&cliente(&sessao), &config(&servidor.url("/")), PRAZO_DO_TESTE).await;
            (resultado, servidor)
        }

        #[tokio::test]
        async fn o_401_com_error_e_o_conversa_e_vai_sem_o_token() {
            let (resultado, servidor) =
                sondar_com(RespostaFalsa::json(401, r#"{"error":"Token não informado!"}"#)).await;
            assert_eq!(resultado, ResultadoDoTeste::Conversa);
            let recebida = servidor.esperar(1).await;
            assert_eq!(recebida.metodo, "GET");
            assert_eq!(recebida.caminho(), "/api/usuario/permissoes");
            assert_eq!(recebida.cabecalho("authorization"), None);
        }

        #[tokio::test]
        async fn o_401_publico_nao_avisa_a_sessao_expirada() {
            let servidor = ServidorHttpFalso::subir().await;
            servidor.responder(RespostaFalsa::json(401, r#"{"error":"x"}"#));
            let sessao = AvisoDeSessao::new();
            let avisou = Arc::new(AtomicBool::new(false));
            let marca = Arc::clone(&avisou);
            sessao.antes_de_tudo(move || marca.store(true, Ordering::SeqCst));
            let resultado = sondar(&cliente(&sessao), &config(&servidor.url("/")), PRAZO_DO_TESTE).await;
            assert_eq!(resultado, ResultadoDoTeste::Conversa);
            assert!(!avisou.load(Ordering::SeqCst));
        }

        #[tokio::test]
        async fn o_que_nao_e_o_401_com_error_nao_e_o_conversa() {
            for resposta in [
                RespostaFalsa::html(401, "<html>401 Authorization Required</html>"),
                RespostaFalsa::json(401, r#"{"erro":"x"}"#),
                RespostaFalsa::json(200, "[]"),
                RespostaFalsa::html(200, "<html>outro site</html>"),
                RespostaFalsa::html(404, "<html>404 Not Found</html>"),
                RespostaFalsa::vazia(301).cabecalho("location", "https://outro/"),
                RespostaFalsa::json(500, r#"{"error":"x"}"#),
            ] {
                let (resultado, _servidor) = sondar_com(resposta).await;
                assert_eq!(resultado, ResultadoDoTeste::NaoEConversa);
            }
        }

        #[tokio::test]
        async fn o_502_503_e_504_sao_a_api_fora() {
            for status in [502, 503, 504] {
                let (resultado, _servidor) = sondar_com(RespostaFalsa::html(status, "<html>Bad Gateway</html>")).await;
                assert_eq!(resultado, ResultadoDoTeste::Indisponivel, "{status}");
            }
        }

        #[tokio::test]
        async fn sem_resposta_no_prazo() {
            // Aceita a conexão e não responde nada (um *firewall* que segura, um servidor travado).
            let ouvinte = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("porta livre");
            let porta = ouvinte.local_addr().expect("endereço").port();
            let mudo = tokio::spawn(async move {
                let mut abertas = Vec::new();
                while let Ok((conexao, _)) = ouvinte.accept().await {
                    abertas.push(conexao);
                }
            });
            let sessao = AvisoDeSessao::new();
            let prazo = Duration::from_millis(300);
            let resultado = sondar(&cliente(&sessao), &config(&format!("http://127.0.0.1:{porta}")), prazo).await;
            mudo.abort();
            assert_eq!(resultado, ResultadoDoTeste::SemResposta);
        }

        #[tokio::test]
        async fn porta_fechada_e_sem_conexao() {
            // Uma porta que acabou de ficar livre: ninguém escuta nela.
            let porta = {
                let ouvinte = std::net::TcpListener::bind("127.0.0.1:0").expect("porta livre");
                ouvinte.local_addr().expect("endereço").port()
            };
            let sessao = AvisoDeSessao::new();
            let resultado = sondar(
                &cliente(&sessao),
                &config(&format!("http://127.0.0.1:{porta}")),
                PRAZO_DO_TESTE,
            )
            .await;
            assert!(matches!(resultado, ResultadoDoTeste::SemConexao(_)), "{resultado:?}");
        }

        #[tokio::test]
        async fn nome_que_nao_existe() {
            // O `.invalid` é reservado (RFC 6761): nenhum DNS resolve.
            let sessao = AvisoDeSessao::new();
            let resultado = sondar(
                &cliente(&sessao),
                &config("http://servidor-que-nao-existe.invalid"),
                PRAZO_DO_TESTE,
            )
            .await;
            assert_eq!(resultado, ResultadoDoTeste::HostNaoEncontrado);
        }
    }

    #[test]
    fn o_campo_error_e_o_do_conversa() {
        assert!(tem_o_campo_error(r#"{"error":"Token não informado!"}"#));
        assert!(tem_o_campo_error(r#"{"error":null}"#));
        assert!(!tem_o_campo_error(r#"{"erro":"x"}"#));
        assert!(!tem_o_campo_error(r#"["error"]"#));
        assert!(!tem_o_campo_error("<html>401</html>"));
        assert!(!tem_o_campo_error(""));
    }
}
