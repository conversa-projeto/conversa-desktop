//! WHIP (publicar) e WHEP (assistir) no MediaMTX (TODO 6.4, FC-703; doc 01 §9.9; ≈ K
//! `ClienteWhipWhep.kt`).
//!
//! - O caminho é `<base>/webrtc/call-<chamada>-u-<usuário>/whip` (ou `/whep`): a base é a do
//!   servidor configurado **na hora** ([`BaseDaMidia`]; trocar o servidor vale no pedido seguinte).
//! - **Sem Bearer:** o pedido vai pelo `ClienteHttp` do app, que só põe o token na API
//!   (`<base>/api/`); o certificado é validado como em todo o resto.
//! - A oferta vai inteira, com os candidatos (sem *trickle*), como `application/sdp`; volta a resposta
//!   e o `Location` da sessão, para o `DELETE` ao sair. O MediaMTX responde o `Location` a partir da
//!   raiz **dele** (`/call-1-u-7/whip/<id>`, sem o `/webrtc` do nginx: conferido no P3), e
//!   [`recurso_da_sessao`] o põe embaixo da base.
//! - O WHEP 404 é "ainda não publicou" ([`FalhaWhip::StreamAusente`]): quem assina tenta de novo
//!   ([`crate::TENTATIVAS_VIDEO`], [`crate::TENTATIVAS_AUDIO`]).
//! - O `DELETE` não espera nem falha: o MediaMTX também derruba a sessão quando a conexão cai.
//!
//! O registro é o do `ClienteHttp`: o método, o endereço (o caminho tem só os ids) e o status, nunca o
//! corpo (o SDP leva o `ice-pwd`).

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use conversa_rede::http::{ClienteHttp, FalhaHttp, HeaderValue, Method, Requisicao, Url};

use crate::motor::Futuro;

/// O prazo de cada pedido ao MediaMTX (o do OkHttp do Kotlin).
pub const PRAZO_WHIP: Duration = Duration::from_secs(10);

/// De onde vem, a cada pedido, a base do WebRTC (`<servidor>/webrtc/`, com a barra final; o
/// `ServerConfig::webrtc`). `None` = servidor ainda não configurado.
pub trait BaseDaMidia: Send + Sync {
    fn webrtc(&self) -> Option<Url>;
}

impl<F: Fn() -> Option<Url> + Send + Sync> BaseDaMidia for F {
    fn webrtc(&self) -> Option<Url> {
        self()
    }
}

/// O nome do caminho de cada participante (doc 01 §9.9; os ids são números, já no formato que o
/// MediaMTX aceita).
pub fn caminho_stream(chamada_id: i64, usuario_id: i64) -> String {
    format!("call-{chamada_id}-u-{usuario_id}")
}

/// A resposta do MediaMTX: o SDP da resposta e o endereço da sessão, para o `DELETE`.
#[derive(Clone, PartialEq, Eq)]
pub struct SessaoWhip {
    pub resposta: String,
    pub recurso: Option<Url>,
}

impl fmt::Debug for SessaoWhip {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // O SDP fica fora (o `ice-pwd`).
        f.debug_struct("SessaoWhip")
            .field("recurso", &self.recurso.as_ref().map(Url::path))
            .finish_non_exhaustive()
    }
}

/// O WHIP ou o WHEP não deu certo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FalhaWhip {
    /// WHEP 404: o outro ainda não publicou (ou entrou só para assistir).
    StreamAusente,
    /// Qualquer outra recusa do MediaMTX (ex.: 406 com duas trilhas do mesmo tipo).
    Recusa(u16),
    /// Ainda não há servidor configurado.
    SemServidor,
    /// A rede, o prazo, o certificado.
    Rede(String),
}

impl fmt::Display for FalhaWhip {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StreamAusente => f.write_str("transmissão ainda não publicada (404)"),
            Self::Recusa(status) => write!(f, "o MediaMTX recusou: {status}"),
            Self::SemServidor => f.write_str("servidor não configurado"),
            Self::Rede(texto) => f.write_str(texto),
        }
    }
}

impl std::error::Error for FalhaWhip {}

/// O cliente WHIP/WHEP. Clonar é barato (o mesmo `ClienteHttp`).
#[derive(Clone)]
pub struct ClienteWhipWhep {
    http: ClienteHttp,
    base: Arc<dyn BaseDaMidia>,
}

impl fmt::Debug for ClienteWhipWhep {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ClienteWhipWhep").finish_non_exhaustive()
    }
}

impl ClienteWhipWhep {
    pub fn new(http: ClienteHttp, base: impl BaseDaMidia + 'static) -> Self {
        Self {
            http,
            base: Arc::new(base),
        }
    }

    /// `POST <base>/<caminho>/whip` com a oferta.
    pub async fn publicar(&self, caminho: &str, oferta: &str) -> Result<SessaoWhip, FalhaWhip> {
        self.enviar(caminho, "whip", oferta).await
    }

    /// `POST <base>/<caminho>/whep` com a oferta. O 404 é [`FalhaWhip::StreamAusente`].
    pub async fn assinar(&self, caminho: &str, oferta: &str) -> Result<SessaoWhip, FalhaWhip> {
        self.enviar(caminho, "whep", oferta).await
    }

    /// `DELETE` da sessão. A falha só vai ao registro (o `ClienteHttp` já a escreve).
    pub async fn encerrar(&self, recurso: Url) {
        let pedido = Requisicao::url(Method::DELETE, recurso).prazo(PRAZO_WHIP);
        if let Err(falha) = self.http.sem_resposta(pedido).await {
            tracing::debug!("o DELETE da sessão do MediaMTX falhou: {falha}");
        }
    }

    async fn enviar(&self, caminho: &str, tipo: &str, oferta: &str) -> Result<SessaoWhip, FalhaWhip> {
        let base = self.base.webrtc().ok_or(FalhaWhip::SemServidor)?;
        let url = base
            .join(&format!("{caminho}/{tipo}"))
            .map_err(|erro| FalhaWhip::Rede(format!("caminho inválido: {erro}")))?;
        let pedido = Requisicao::url(Method::POST, url.clone())
            .corpo(oferta.to_owned(), HeaderValue::from_static("application/sdp"))
            .prazo(PRAZO_WHIP);
        let resposta = match self.http.enviar(pedido).await {
            Ok(resposta) => resposta,
            Err(FalhaHttp::Status(erro)) if erro.status == 404 => return Err(FalhaWhip::StreamAusente),
            Err(FalhaHttp::Status(erro)) => return Err(FalhaWhip::Recusa(erro.status)),
            Err(FalhaHttp::SemServidor) => return Err(FalhaWhip::SemServidor),
            Err(falha) => return Err(FalhaWhip::Rede(falha.to_string())),
        };
        let recurso = resposta
            .cabecalho("location")
            .and_then(|location| recurso_da_sessao(&base, &url, location));
        let resposta = resposta
            .texto()
            .await
            .map_err(|falha| FalhaWhip::Rede(falha.to_string()))?;
        Ok(SessaoWhip { resposta, recurso })
    }
}

/// O WHIP/WHEP visto pela [`MidiaWebRtc`](crate::MidiaWebRtc): o [`ClienteWhipWhep`] de verdade; o
/// [`MediaMtxFalso`](crate::falsos::MediaMtxFalso) nos testes das repetições, no tempo pausado.
pub trait Sinalizacao: Send + Sync {
    fn publicar<'a>(&'a self, caminho: &'a str, oferta: &'a str) -> Futuro<'a, Result<SessaoWhip, FalhaWhip>>;
    fn assinar<'a>(&'a self, caminho: &'a str, oferta: &'a str) -> Futuro<'a, Result<SessaoWhip, FalhaWhip>>;
    fn encerrar(&self, recurso: Url) -> Futuro<'_, ()>;
}

impl Sinalizacao for ClienteWhipWhep {
    fn publicar<'a>(&'a self, caminho: &'a str, oferta: &'a str) -> Futuro<'a, Result<SessaoWhip, FalhaWhip>> {
        Box::pin(ClienteWhipWhep::publicar(self, caminho, oferta))
    }

    fn assinar<'a>(&'a self, caminho: &'a str, oferta: &'a str) -> Futuro<'a, Result<SessaoWhip, FalhaWhip>> {
        Box::pin(ClienteWhipWhep::assinar(self, caminho, oferta))
    }

    fn encerrar(&self, recurso: Url) -> Futuro<'_, ()> {
        Box::pin(ClienteWhipWhep::encerrar(self, recurso))
    }
}

/// O endereço da sessão a partir do `Location`: o MediaMTX responde com o caminho a partir da raiz
/// **dele** (`/call-1-u-7/whip/<id>`), e atrás do nginx essa raiz é a `base` (`<servidor>/webrtc/`).
/// Aceita também o endereço completo, o caminho já com o prefixo e o caminho relativo ao pedido.
pub fn recurso_da_sessao(base: &Url, pedido: &Url, location: &str) -> Option<Url> {
    if location.starts_with("http://") || location.starts_with("https://") {
        Url::parse(location).ok()
    } else if location.starts_with(base.path()) {
        base.join(location).ok()
    } else if let Some(resto) = location.strip_prefix('/') {
        base.join(resto).ok()
    } else {
        pedido.join(location).ok()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn url(texto: &str) -> Url {
        Url::parse(texto).unwrap_or_else(|_| unreachable!("URL do teste"))
    }

    #[test]
    fn recurso_da_sessao_aceita_os_formatos_de_location() {
        let base = url("https://conversa.exemplo/webrtc/");
        let pedido = base.join("call-1-u-7/whip").unwrap_or_else(|_| unreachable!());

        let recurso = |location| recurso_da_sessao(&base, &pedido, location).map(|u| u.to_string());
        assert_eq!(
            recurso("/call-1-u-7/whip/x").as_deref(),
            Some("https://conversa.exemplo/webrtc/call-1-u-7/whip/x")
        );
        assert_eq!(
            recurso("/webrtc/call-1-u-7/whip/x").as_deref(),
            Some("https://conversa.exemplo/webrtc/call-1-u-7/whip/x")
        );
        assert_eq!(recurso("https://outro/whip/x").as_deref(), Some("https://outro/whip/x"));
        assert_eq!(
            recurso("whip/x").as_deref(),
            Some("https://conversa.exemplo/webrtc/call-1-u-7/whip/x")
        );
    }

    #[test]
    fn recurso_da_sessao_com_o_servidor_num_subcaminho() {
        let base = url("https://empresa.com/conversa/webrtc/");
        let pedido = base.join("call-1-u-7/whip").unwrap_or_else(|_| unreachable!());

        assert_eq!(
            recurso_da_sessao(&base, &pedido, "/call-1-u-7/whip/x").map(|u| u.to_string()),
            Some("https://empresa.com/conversa/webrtc/call-1-u-7/whip/x".to_owned())
        );
        assert_eq!(
            recurso_da_sessao(&base, &pedido, "/conversa/webrtc/call-1-u-7/whip/x").map(|u| u.to_string()),
            Some("https://empresa.com/conversa/webrtc/call-1-u-7/whip/x".to_owned())
        );
    }

    #[test]
    fn nome_do_stream_segue_a_convencao_do_web() {
        assert_eq!(caminho_stream(42, 7), "call-42-u-7");
    }
}
