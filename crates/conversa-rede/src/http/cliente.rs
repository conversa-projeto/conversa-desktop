//! O cliente, a requisição e a resposta (as camadas estão no `mod.rs`).

use std::fmt;
use std::future::Future;
use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use bytes::Bytes;
use futures_core::TryStream;
use futures_util::{StreamExt, TryStreamExt};
use reqwest::header::{AUTHORIZATION, CONTENT_LENGTH, CONTENT_TYPE, HeaderName, HeaderValue};
use reqwest::{Method, Url, redirect};
use serde::Serialize;
use serde::de::DeserializeOwned;
use tokio::sync::mpsc;

use super::consulta;
use super::falha::{FalhaHttp, MAXIMO_DO_CORPO_DE_ERRO, RespostaDeErro};
use super::registro::{LinhaHttp, registrar_falha, resumo_da_url};
use crate::sessao::AvisoDeSessao;
use crate::tls::Tls;
use crate::token::Token;

/// Como o app se identifica nas requisições (os serviços públicos de mapa recusam o agente padrão
/// das bibliotecas; K `AGENTE_DO_APP`).
pub const AGENTE_DO_APP: &str = concat!(
    "ConversaDesktop/",
    env!("CARGO_PKG_VERSION"),
    " (app de mensagens do Conversa)"
);

/// O tipo do corpo JSON: sempre UTF-8.
const TIPO_JSON: &str = "application/json; charset=utf-8";

/// Os prazos e o resto do cliente (os do Kotlin, `RedeModulo.kt`).
#[derive(Debug, Clone)]
pub struct ConfigHttp {
    /// Para abrir a conexão (TCP e TLS).
    pub conexao: Duration,
    /// Sem chegar nada numa leitura. Vale a cada pedaço: um download grande não estoura. No
    /// `reqwest`, conta também a espera pela resposta desde o envio (a conexão inclusive): fica
    /// acima do prazo de [`ConfigHttp::conexao`].
    pub leitura: Duration,
    /// Quanto uma conexão parada fica guardada para a próxima requisição: abaixo dos 65 s do
    /// `keepalive_timeout` do nginx do servidor (`bin/nginx/nginx.conf`), para não reaproveitar
    /// uma conexão que ele já fechou.
    pub conexao_ociosa: Duration,
    /// A espera antes de cada nova tentativa de um GET ou HEAD que não conectou: duas esperas, até
    /// três tentativas. Vazio = não repete.
    pub repetir_apos: Vec<Duration>,
    /// O `User-Agent`.
    pub agente: String,
}

impl Default for ConfigHttp {
    fn default() -> Self {
        Self {
            conexao: Duration::from_secs(15),
            leitura: Duration::from_secs(30),
            conexao_ociosa: Duration::from_secs(50),
            repetir_apos: vec![Duration::from_millis(250), Duration::from_secs(1)],
            agente: AGENTE_DO_APP.to_string(),
        }
    }
}

/// De onde vem, a cada requisição, a base da API: `<base>/api/`, com a barra final (o
/// `ServerConfig` da 1.13). `None` = servidor ainda não configurado.
pub trait EnderecoDaApi: Send + Sync {
    fn api(&self) -> Option<Url>;
}

impl<F: Fn() -> Option<Url> + Send + Sync> EnderecoDaApi for F {
    fn api(&self) -> Option<Url> {
        self()
    }
}

/// De onde vem o token a cada requisição (a sessão, TODO 1.12). `None` = sem sessão.
pub trait FonteDoToken: Send + Sync {
    fn token(&self) -> Option<Token>;
}

impl<F: Fn() -> Option<Token> + Send + Sync> FonteDoToken for F {
    fn token(&self) -> Option<Token> {
        self()
    }
}

/// O cliente HTTP do app: **um** por processo (clonar é barato e divide as conexões).
#[derive(Clone)]
pub struct ClienteHttp {
    interno: Arc<Interno>,
}

struct Interno {
    http: reqwest::Client,
    /// O dos corpos em partes (os uploads, TODO 4.2): sem o prazo de leitura, que no `reqwest`
    /// corre desde o começo do pedido até o cabeçalho da resposta e cortaria o upload que passa
    /// de [`ConfigHttp::leitura`]. Quem vigia é o [`vigiar_o_envio`]: o tempo sem mandar nada.
    envio: reqwest::Client,
    /// O [`ConfigHttp::leitura`], para o vigia do envio.
    leitura: Duration,
    api: Box<dyn EnderecoDaApi>,
    tokens: Box<dyn FonteDoToken>,
    sessao: AvisoDeSessao,
    repetir_apos: Vec<Duration>,
}

/// O pedido pronto para sair.
struct Montado {
    pedido: reqwest::Request,
    /// O endereço para o registro, sem segredos.
    resumo: String,
    enviados: Option<u64>,
    /// O token que foi no `Authorization`, para o aviso de sessão expirada no 401.
    token: Option<Token>,
    /// O corpo em partes: quanto já saiu (o vigia do envio).
    progresso: Option<Arc<AtomicU64>>,
}

impl fmt::Debug for ClienteHttp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ClienteHttp").finish_non_exhaustive()
    }
}

impl ClienteHttp {
    /// O cliente sobre o TLS da 1.7, com os prazos de `config`. HTTP/1.1, sem seguir
    /// redirecionamento. O 401 de uma requisição que levou o token vai para `sessao`.
    pub fn novo(
        tls: &Tls,
        config: ConfigHttp,
        api: impl EnderecoDaApi + 'static,
        tokens: impl FonteDoToken + 'static,
        sessao: AvisoDeSessao,
    ) -> Result<Self, reqwest::Error> {
        let base = || {
            tls.cliente_http()
                .connect_timeout(config.conexao)
                .pool_idle_timeout(config.conexao_ociosa)
                .redirect(redirect::Policy::none())
                .user_agent(config.agente.clone())
        };
        let http = base().read_timeout(config.leitura).build()?;
        let envio = base().build()?;
        Ok(Self {
            interno: Arc::new(Interno {
                http,
                envio,
                leitura: config.leitura,
                api: Box::new(api),
                tokens: Box::new(tokens),
                sessao,
                repetir_apos: config.repetir_apos,
            }),
        })
    }

    /// Envia e devolve a resposta 2xx, com o corpo ainda por ler ([`Resposta::parte`] para ler
    /// aos pedaços). Fora do 2xx, [`FalhaHttp::Status`] com o corpo; se for um 401 de uma
    /// requisição que levou o token, a sessão expirada é avisada antes.
    pub async fn enviar(&self, requisicao: Requisicao) -> Result<Resposta, FalhaHttp> {
        let inicio = Instant::now();
        let metodo = requisicao.metodo.clone();
        let Montado {
            mut pedido,
            resumo: url,
            enviados,
            token,
            progresso,
        } = match self.montar(requisicao) {
            Ok(montado) => montado,
            Err((falha, alvo)) => {
                registrar_falha(&metodo, &alvo, &falha, inicio, None);
                return Err(falha);
            }
        };
        let repetivel = metodo == Method::GET || metodo == Method::HEAD;
        let mut tentativa = 0;
        loop {
            let inicio = Instant::now();
            let espera = self.interno.repetir_apos.get(tentativa).copied().filter(|_| repetivel);
            let copia = espera.and_then(|_| pedido.try_clone());
            let resultado = match &progresso {
                None => self.interno.http.execute(pedido).await.map_err(FalhaHttp::do_reqwest),
                Some(saiu) => vigiar_o_envio(self.interno.envio.execute(pedido), saiu, self.interno.leitura).await,
            };
            match resultado {
                Ok(resposta) => {
                    let linha = LinhaHttp {
                        metodo,
                        url,
                        status: resposta.status().as_u16(),
                        inicio,
                        enviados,
                        recebidos: 0,
                        observacao: (tentativa > 0).then(|| format!("{}ª tentativa", tentativa + 1)),
                        falha: None,
                    };
                    let resultado = Resposta {
                        interna: resposta,
                        linha,
                    }
                    .conferir_status()
                    .await;
                    if let (Err(FalhaHttp::Status(erro)), Some(token)) = (&resultado, &token)
                        && erro.status == 401
                    {
                        self.token_recusado(token, erro);
                    }
                    return resultado;
                }
                Err(falha) => match (espera, copia) {
                    (Some(espera), Some(copia)) if falha.pode_repetir() => {
                        let observacao = format!("de novo em {} ms", espera.as_millis());
                        registrar_falha(&metodo, &url, &falha, inicio, Some(&observacao));
                        tokio::time::sleep(espera).await;
                        pedido = copia;
                        tentativa += 1;
                    }
                    _ => {
                        registrar_falha(&metodo, &url, &falha, inicio, None);
                        return Err(falha);
                    }
                },
            }
        }
    }

    /// Envia e lê o corpo JSON da resposta.
    pub async fn json<T: DeserializeOwned>(&self, requisicao: Requisicao) -> Result<T, FalhaHttp> {
        self.enviar(requisicao).await?.json().await
    }

    /// Envia e descarta o corpo da resposta (rotas que só respondem `{}` ou `{ "ok": true }`).
    pub async fn sem_resposta(&self, requisicao: Requisicao) -> Result<(), FalhaHttp> {
        self.enviar(requisicao).await?.bytes().await.map(|_| ())
    }

    /// O servidor recusou o token que foi: a sessão expirou. Se o token já foi trocado no meio
    /// (um login novo enquanto a requisição ia), o 401 é do token velho e não derruba a sessão
    /// nova.
    fn token_recusado(&self, enviado: &Token, erro: &RespostaDeErro) {
        if self.interno.tokens.token().as_ref() == Some(enviado) {
            self.interno.sessao.avisar(enviado, erro.campo_error());
        } else {
            tracing::debug!("401 de um token que já foi trocado: a sessão de agora continua");
        }
    }

    /// O pedido do `reqwest`, o endereço resumido para o registro, o tamanho do corpo e o token
    /// que foi. Na falha, o que descreve o alvo no registro (sem a URL inteira).
    fn montar(&self, requisicao: Requisicao) -> Result<Montado, (FalhaHttp, String)> {
        let alvo = requisicao.alvo.para_registro();
        let url = self.endereco(&requisicao).map_err(|falha| (falha, alvo.clone()))?;
        let resumo = resumo_da_url(&url);
        let token = if requisicao.publica || !self.eh_da_api(&url) {
            None
        } else {
            self.interno.tokens.token()
        };

        let mut pedido = self.interno.http.request(requisicao.metodo, url);
        for (nome, valor) in requisicao.cabecalhos {
            if nome == AUTHORIZATION {
                let falha = FalhaHttp::RequisicaoInvalida("o token só entra pela camada de autenticação".into());
                return Err((falha, resumo));
            }
            pedido = pedido.header(nome, valor);
        }
        if let Some(token) = &token {
            let mut valor = HeaderValue::from_str(&format!("Bearer {}", token.valor())).map_err(|_| {
                let falha = FalhaHttp::RequisicaoInvalida("o token tem caracteres que não vão num cabeçalho".into());
                (falha, resumo.clone())
            })?;
            valor.set_sensitive(true);
            pedido = pedido.header(AUTHORIZATION, valor);
        }
        let mut enviados = None;
        let mut progresso = None;
        if let Some(corpo) = requisicao.corpo {
            pedido = pedido.header(CONTENT_TYPE, corpo.tipo);
            if let Some(tamanho) = corpo.tamanho {
                pedido = pedido.header(CONTENT_LENGTH, tamanho);
                enviados = Some(tamanho);
            }
            progresso = corpo.saiu;
            pedido = pedido.body(corpo.corpo);
        }
        if let Some(prazo) = requisicao.prazo {
            pedido = pedido.timeout(prazo);
        }
        let pedido = pedido
            .build()
            .map_err(|erro| (FalhaHttp::do_reqwest(erro), resumo.clone()))?;
        Ok(Montado {
            pedido,
            resumo,
            enviados,
            token,
            progresso,
        })
    }

    /// O endereço completo: a rota na base da API de agora, ou a URL pronta; mais a *query*.
    fn endereco(&self, requisicao: &Requisicao) -> Result<Url, FalhaHttp> {
        let mut url = match &requisicao.alvo {
            Alvo::Api(caminho) => {
                let api = self.interno.api.api().ok_or(FalhaHttp::SemServidor)?;
                if !api.path().ends_with('/') {
                    return Err(FalhaHttp::RequisicaoInvalida(format!(
                        "a base da API termina com a barra: {}",
                        resumo_da_url(&api)
                    )));
                }
                validar_caminho(caminho)?;
                api.join(caminho)
                    .map_err(|erro| FalhaHttp::RequisicaoInvalida(format!("{caminho}: {erro}")))?
            }
            Alvo::Url(url) => url.clone(),
        };
        if !matches!(url.scheme(), "http" | "https") {
            return Err(FalhaHttp::RequisicaoInvalida(format!(
                "só http e https: {}",
                resumo_da_url(&url)
            )));
        }
        if !requisicao.consulta.is_empty() {
            let nova = consulta::montar(&requisicao.consulta);
            let texto = match url.query() {
                Some(atual) if !atual.is_empty() => format!("{atual}&{nova}"),
                _ => nova,
            };
            url.set_query(Some(&texto));
        }
        Ok(url)
    }

    /// O endereço é da API do servidor configurado agora: o mesmo esquema, servidor e porta, e o
    /// caminho embaixo do da API. Só ele recebe o token.
    fn eh_da_api(&self, url: &Url) -> bool {
        let Some(api) = self.interno.api.api() else {
            return false;
        };
        url.scheme() == api.scheme()
            && url.host_str() == api.host_str()
            && url.port_or_known_default() == api.port_or_known_default()
            && url.path().starts_with(api.path())
    }
}

/// O erro de um pedaço do corpo em partes.
type ErroDoPedaco = Box<dyn std::error::Error + Send + Sync>;

/// O corpo do `reqwest` com os pedaços já contados. Fora do [`Requisicao::corpo_em_partes`], que é
/// genérico: lá, o `Bytes: From<S::Ok>` do `where` faria o compilador ler o `From` do
/// `wrap_stream` como o do *stream* de fora.
fn corpo_contado(
    partes: impl futures_core::Stream<Item = Result<Bytes, ErroDoPedaco>> + Send + 'static,
) -> reqwest::Body {
    reqwest::Body::wrap_stream(partes)
}

/// Espera a resposta de um pedido com o corpo em partes enquanto o corpo anda: sem sair nenhum
/// byte por `parado` (o [`ConfigHttp::leitura`]), [`FalhaHttp::Prazo`]. Depois do último byte, a
/// resposta tem o mesmo `parado` para chegar. O upload grande que anda nunca estoura.
async fn vigiar_o_envio(
    execucao: impl Future<Output = Result<reqwest::Response, reqwest::Error>>,
    saiu: &AtomicU64,
    parado: Duration,
) -> Result<reqwest::Response, FalhaHttp> {
    tokio::pin!(execucao);
    let mut visto = saiu.load(Ordering::Relaxed);
    loop {
        match tokio::time::timeout(parado, &mut execucao).await {
            Ok(resultado) => return resultado.map_err(FalhaHttp::do_reqwest),
            Err(_) => {
                let agora = saiu.load(Ordering::Relaxed);
                if agora == visto {
                    return Err(FalhaHttp::Prazo);
                }
                visto = agora;
            }
        }
    }
}

/// Uma rota é um caminho relativo à base da API, sem `/` no começo, sem `..`, sem *query* nem
/// fragmento (a *query* vai por [`Requisicao::consulta`]).
fn validar_caminho(caminho: &str) -> Result<(), FalhaHttp> {
    let invalido = caminho.is_empty()
        || caminho.starts_with('/')
        || caminho.contains(['?', '#', '\\'])
        || caminho.split('/').any(|parte| parte == "..");
    if invalido {
        return Err(FalhaHttp::RequisicaoInvalida(format!(
            "caminho de rota inválido: {caminho}"
        )));
    }
    Ok(())
}

/// Uma requisição, montada pelo código da rota (a `ConversaApi`, o WHIP/WHEP, os anexos).
pub struct Requisicao {
    metodo: Method,
    alvo: Alvo,
    consulta: Vec<(String, String)>,
    corpo: Option<Corpo>,
    publica: bool,
    prazo: Option<Duration>,
    cabecalhos: Vec<(HeaderName, HeaderValue)>,
}

/// Com o endereço resumido, os nomes da *query* e dos cabeçalhos, e sem os valores nem o corpo:
/// a assinatura de uma URL, o texto de uma pesquisa e a senha do login ficam de fora.
impl fmt::Debug for Requisicao {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let consulta: Vec<&str> = self.consulta.iter().map(|(nome, _)| nome.as_str()).collect();
        let cabecalhos: Vec<&str> = self.cabecalhos.iter().map(|(nome, _)| nome.as_str()).collect();
        f.debug_struct("Requisicao")
            .field("metodo", &self.metodo)
            .field("alvo", &self.alvo.para_registro())
            .field("consulta", &consulta)
            .field("corpo", &self.corpo)
            .field("publica", &self.publica)
            .field("prazo", &self.prazo)
            .field("cabecalhos", &cabecalhos)
            .finish()
    }
}

enum Alvo {
    /// Caminho relativo a `<base>/api/`.
    Api(String),
    /// Um endereço completo: URL assinada de anexo, WHIP/WHEP.
    Url(Url),
}

impl Alvo {
    fn para_registro(&self) -> String {
        match self {
            Self::Api(caminho) => format!("api/{caminho}"),
            Self::Url(url) => resumo_da_url(url),
        }
    }
}

struct Corpo {
    corpo: reqwest::Body,
    tipo: HeaderValue,
    tamanho: Option<u64>,
    /// O corpo em partes: quanto já foi entregue à conexão.
    saiu: Option<Arc<AtomicU64>>,
}

/// Sem o conteúdo: pode ser a senha do login.
impl fmt::Debug for Corpo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Corpo")
            .field("tipo", &self.tipo)
            .field("tamanho", &self.tamanho)
            .finish_non_exhaustive()
    }
}

impl Requisicao {
    fn nova(metodo: Method, alvo: Alvo) -> Self {
        Self {
            metodo,
            alvo,
            consulta: Vec::new(),
            corpo: None,
            publica: false,
            prazo: None,
            cabecalhos: Vec::new(),
        }
    }

    /// Uma rota da API: `caminho` relativo a `<base>/api/` (`"login"`, `"usuario/permissoes"`).
    /// Leva o token, a não ser que seja [`Requisicao::publica`].
    pub fn api(metodo: Method, caminho: impl Into<String>) -> Self {
        Self::nova(metodo, Alvo::Api(caminho.into()))
    }

    /// Um endereço completo (URL assinada de anexo, WHIP/WHEP). Só leva o token se cair na API do
    /// servidor configurado.
    pub fn url(metodo: Method, url: Url) -> Self {
        Self::nova(metodo, Alvo::Url(url))
    }

    /// Um parâmetro da *query*, codificado pelo cliente (UTF-8, `%20`).
    pub fn consulta(mut self, nome: impl Into<String>, valor: impl ToString) -> Self {
        self.consulta.push((nome.into(), valor.to_string()));
        self
    }

    /// O corpo JSON, em UTF-8 (`application/json; charset=utf-8`).
    pub fn json<T: Serialize + ?Sized>(self, corpo: &T) -> Result<Self, FalhaHttp> {
        let dados =
            serde_json::to_vec(corpo).map_err(|erro| FalhaHttp::RequisicaoInvalida(format!("corpo JSON: {erro}")))?;
        Ok(self.corpo(dados, HeaderValue::from_static(TIPO_JSON)))
    }

    /// Um corpo pronto, com o tipo (o SDP do WHIP/WHEP: `application/sdp`).
    pub fn corpo(mut self, dados: impl Into<Bytes>, tipo: HeaderValue) -> Self {
        let dados: Bytes = dados.into();
        self.corpo = Some(Corpo {
            tamanho: Some(dados.len() as u64),
            corpo: reqwest::Body::from(dados),
            tipo,
            saiu: None,
        });
        self
    }

    /// Um corpo que chega aos pedaços (upload de um arquivo), sem ficar todo na memória. O
    /// `tamanho` vai no `Content-Length`: o PUT assinado do MinIO exige. Não corre o prazo de
    /// leitura do [`ConfigHttp`] (o upload grande passaria dele): o pedido falha com
    /// [`FalhaHttp::Prazo`] quando o corpo fica esse tempo sem andar.
    pub fn corpo_em_partes<S>(mut self, partes: S, tipo: HeaderValue, tamanho: u64) -> Self
    where
        S: TryStream + Send + 'static,
        S::Error: Into<Box<dyn std::error::Error + Send + Sync>>,
        Bytes: From<S::Ok>,
    {
        let saiu = Arc::new(AtomicU64::new(0));
        let contador = Arc::clone(&saiu);
        let partes = partes.into_stream().map(move |parte| {
            let pedaco = Bytes::from(parte.map_err(Into::into)?);
            contador.fetch_add(pedaco.len() as u64, Ordering::Relaxed);
            Ok(pedaco)
        });
        self.corpo = Some(Corpo {
            corpo: corpo_contado(partes),
            tipo,
            tamanho: Some(tamanho),
            saiu: Some(saiu),
        });
        self
    }

    /// O [`corpo_em_partes`](Self::corpo_em_partes) de quem não tem um *stream*: os pedaços chegam
    /// por um canal (quem lê o arquivo, numa tarefa à parte). Um `Err` no canal corta o envio, e o
    /// canal fechado antes do `tamanho` também (o `Content-Length` não fecha).
    pub fn corpo_do_canal(
        self,
        mut partes: mpsc::Receiver<io::Result<Vec<u8>>>,
        tipo: HeaderValue,
        tamanho: u64,
    ) -> Self {
        let partes = futures_util::stream::poll_fn(move |cx| partes.poll_recv(cx));
        self.corpo_em_partes(partes, tipo, tamanho)
    }

    /// Rota pública (login, cadastro): não leva o token.
    pub fn publica(mut self) -> Self {
        self.publica = true;
        self
    }

    /// Um prazo para a requisição inteira, além dos do [`ConfigHttp`].
    pub fn prazo(mut self, prazo: Duration) -> Self {
        self.prazo = Some(prazo);
        self
    }

    /// Um cabeçalho a mais (`Accept`, `Range`…). O `Authorization` não: o token só entra pela
    /// camada de autenticação, e a requisição é recusada.
    pub fn cabecalho(mut self, nome: HeaderName, valor: HeaderValue) -> Self {
        self.cabecalhos.push((nome, valor));
        self
    }
}

/// Uma resposta 2xx com o corpo por ler. A linha do registro sai quando ela acaba (lida ou
/// largada), com o que chegou e o tempo total.
#[derive(Debug)]
pub struct Resposta {
    interna: reqwest::Response,
    linha: LinhaHttp,
}

impl Resposta {
    pub fn status(&self) -> u16 {
        self.interna.status().as_u16()
    }

    /// Um cabeçalho da resposta, se for texto.
    pub fn cabecalho(&self, nome: &str) -> Option<&str> {
        self.interna.headers().get(nome)?.to_str().ok()
    }

    /// O `Content-Length`, quando veio.
    pub fn tamanho(&self) -> Option<u64> {
        self.interna.content_length()
    }

    /// O próximo pedaço do corpo; `None` no fim.
    pub async fn parte(&mut self) -> Result<Option<Bytes>, FalhaHttp> {
        match self.interna.chunk().await {
            Ok(Some(pedaco)) => {
                self.linha.recebidos += pedaco.len() as u64;
                Ok(Some(pedaco))
            }
            Ok(None) => Ok(None),
            Err(erro) => {
                let falha = FalhaHttp::do_reqwest(erro);
                self.linha.falha = Some(falha.to_string());
                Err(falha)
            }
        }
    }

    /// O corpo inteiro.
    pub async fn bytes(mut self) -> Result<Vec<u8>, FalhaHttp> {
        self.ler_tudo().await
    }

    /// O corpo como texto UTF-8.
    pub async fn texto(mut self) -> Result<String, FalhaHttp> {
        let dados = self.ler_tudo().await?;
        String::from_utf8(dados).map_err(|_| self.invalida(FalhaHttp::RespostaInvalida("o corpo não é UTF-8".into())))
    }

    /// O corpo JSON.
    pub async fn json<T: DeserializeOwned>(mut self) -> Result<T, FalhaHttp> {
        let dados = self.ler_tudo().await?;
        serde_json::from_slice(&dados).map_err(|erro| self.invalida(FalhaHttp::do_json(&erro)))
    }

    async fn ler_tudo(&mut self) -> Result<Vec<u8>, FalhaHttp> {
        let mut dados = Vec::new();
        while let Some(pedaco) = self.parte().await? {
            dados.extend_from_slice(&pedaco);
        }
        Ok(dados)
    }

    /// Anota a falha na linha do registro e a devolve.
    fn invalida(&mut self, falha: FalhaHttp) -> FalhaHttp {
        self.linha.falha = Some(falha.to_string());
        falha
    }

    /// 2xx segue; o resto vira [`FalhaHttp::Status`], com até 64 kB do corpo.
    async fn conferir_status(mut self) -> Result<Self, FalhaHttp> {
        if self.interna.status().is_success() {
            return Ok(self);
        }
        let tipo = self
            .cabecalho(CONTENT_TYPE.as_str())
            .and_then(|valor| valor.split(';').next())
            .map(|tipo| tipo.trim().to_ascii_lowercase());
        let mut corpo = Vec::new();
        // O corpo de erro é só para a classificação: se a leitura falhar, fica o que veio.
        while corpo.len() < MAXIMO_DO_CORPO_DE_ERRO {
            match self.parte().await {
                Ok(Some(pedaco)) => corpo.extend_from_slice(&pedaco),
                Ok(None) | Err(_) => break,
            }
        }
        corpo.truncate(MAXIMO_DO_CORPO_DE_ERRO);
        Err(FalhaHttp::Status(RespostaDeErro {
            status: self.status(),
            tipo,
            corpo: String::from_utf8_lossy(&corpo).into_owned(),
        }))
    }
}

impl Drop for Resposta {
    fn drop(&mut self) {
        self.linha.registrar();
    }
}

#[cfg(test)]
mod testes {
    use std::sync::Mutex;

    use super::*;

    fn cliente(api: Option<&str>) -> ClienteHttp {
        let api = api.map(|texto| Url::parse(texto).expect("url"));
        let tls = Tls::do_sistema().expect("tls");
        ClienteHttp::novo(
            &tls,
            ConfigHttp::default(),
            move || api.clone(),
            || Some(Token::new("tok")),
            AvisoDeSessao::new(),
        )
        .expect("cliente")
    }

    #[test]
    fn so_o_que_esta_embaixo_da_api_do_servidor_e_da_api() {
        let cliente = cliente(Some("https://s.exemplo.com/api/"));
        let da_api = |texto: &str| cliente.eh_da_api(&Url::parse(texto).expect("url"));
        assert!(da_api("https://s.exemplo.com/api/conversas"));
        assert!(da_api("https://s.exemplo.com:443/api/x?y=1"));
        assert!(!da_api("https://s.exemplo.com/storage/chat/x?X-Amz-Signature=a"));
        assert!(!da_api("https://s.exemplo.com/webrtc/call-1-u-2/whip"));
        assert!(!da_api("https://s.exemplo.com/apix/conversas"));
        assert!(!da_api("http://s.exemplo.com/api/conversas"));
        assert!(!da_api("https://s.exemplo.com:8443/api/conversas"));
        assert!(!da_api("https://outro.exemplo.com/api/conversas"));
        assert!(!self::cliente(None).eh_da_api(&Url::parse("https://s.exemplo.com/api/x").expect("url")));
    }

    #[test]
    fn monta_o_endereco_da_rota_com_a_query() {
        let cliente = cliente(Some("https://s.exemplo.com/api/"));
        let requisicao = Requisicao::api(Method::GET, "mensagens")
            .consulta("conversa", 42)
            .consulta("texto", "olá mundo");
        assert_eq!(
            cliente.endereco(&requisicao).expect("endereço").as_str(),
            "https://s.exemplo.com/api/mensagens?conversa=42&texto=ol%C3%A1%20mundo"
        );
        let assinada = Url::parse("https://s.exemplo.com/storage/x.jpg?X-Amz-Signature=a").expect("url");
        let requisicao = Requisicao::url(Method::GET, assinada).consulta("download", 1);
        assert_eq!(
            cliente.endereco(&requisicao).expect("endereço").as_str(),
            "https://s.exemplo.com/storage/x.jpg?X-Amz-Signature=a&download=1"
        );
    }

    #[test]
    fn recusa_caminho_e_base_que_nao_servem() {
        let cliente = cliente(Some("https://s.exemplo.com/api/"));
        for caminho in ["", "/login", "../storage/x", "a/../../b", "login?x=1", "a#b", "a\\b"] {
            let falha = cliente.endereco(&Requisicao::api(Method::GET, caminho));
            assert!(
                matches!(falha, Err(FalhaHttp::RequisicaoInvalida(_))),
                "{caminho}: {falha:?}"
            );
        }
        let sem_barra = self::cliente(Some("https://s.exemplo.com/api"));
        assert!(matches!(
            sem_barra.endereco(&Requisicao::api(Method::GET, "login")),
            Err(FalhaHttp::RequisicaoInvalida(_))
        ));
        let ftp = Url::parse("ftp://s.exemplo.com/x").expect("url");
        assert!(matches!(
            cliente.endereco(&Requisicao::url(Method::GET, ftp)),
            Err(FalhaHttp::RequisicaoInvalida(_))
        ));
        assert_eq!(
            self::cliente(None).endereco(&Requisicao::api(Method::GET, "login")),
            Err(FalhaHttp::SemServidor)
        );
    }

    #[test]
    fn o_debug_da_requisicao_nao_mostra_o_corpo() {
        #[derive(Serialize)]
        struct Login<'a> {
            senha: &'a str,
        }
        let requisicao = Requisicao::api(Method::POST, "login")
            .json(&Login { senha: "segredo" })
            .expect("json");
        let texto = format!("{requisicao:?}");
        assert!(!texto.contains("segredo"), "{texto}");
        assert!(texto.contains("application/json"), "{texto}");

        let assinada = Url::parse("https://s/storage/x.jpg?X-Amz-Signature=abc123").expect("url");
        let requisicao = Requisicao::url(Method::GET, assinada).consulta("texto", "reunião secreta");
        let texto = format!("{requisicao:?}");
        assert!(!texto.contains("abc123") && !texto.contains("secreta"), "{texto}");
        assert!(
            texto.contains("X-Amz-Signature=…") && texto.contains("\"texto\""),
            "{texto}"
        );
    }

    #[test]
    fn a_fonte_do_token_e_lida_a_cada_requisicao() {
        let atual = Arc::new(Mutex::new(Some(Token::new("um"))));
        let fonte = {
            let atual = Arc::clone(&atual);
            move || atual.lock().ok().and_then(|t| t.clone())
        };
        assert_eq!(fonte.token().map(|t| t.valor().to_owned()).as_deref(), Some("um"));
        if let Ok(mut t) = atual.lock() {
            *t = None;
        }
        assert_eq!(fonte.token(), None);
    }
}
