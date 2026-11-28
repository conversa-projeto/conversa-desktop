//! O TLS do Conversa (TODO 1.7, FC-106, DSK-02; doc 07 D10): o `rustls` com o provedor `ring` e o
//! verificador do sistema (`rustls-platform-verifier`, escolhido no protótipo P2, TODO 0.6).
//!
//! - **Uma** configuração para o REST (`reqwest`, [`Tls::cliente_http`]) e o tempo real
//!   (`tokio-tungstenite`, [`Tls::abrir_websocket`]). Sem ALPN: o *upgrade* do WebSocket é
//!   HTTP/1.1, e o `reqwest` do app só fala HTTP/1.1.
//! - O certificado é **sempre** validado pelo Windows: a cadeia até uma raiz confiável do
//!   sistema (no desenvolvimento, a CA do mkcert instalada no repositório do usuário), o nome e a
//!   revogação do certificado final. A "revogação desconhecida" é ignorada, como no navegador: o
//!   mkcert não publica lista de revogação, e é ela que derruba o `curl` do Windows. Nenhum
//!   "aceitar tudo": o teste `certificado_sempre_validado` procura no código do *workspace*.
//! - **A exceção da rede local** (decisão do responsável, 2026-11-28; registro `2026-11-28-60`):
//!   o TLS do app ([`Tls::com_certificado_local`]) aceita, num host de rede local, o certificado
//!   que o sistema recusa pela autoridade ou pelo nome, **fixando a impressão SHA-256** dele na
//!   primeira conexão; outra impressão depois é recusada. A regra inteira está no
//!   [`crate::certificado_local`], o único verificador próprio do *workspace*.
//! - O provedor `ring` vai na configuração, e não instalado no processo (nada de estado global).
//! - Certificado recusado → [`CertificadoRecusado`], com o [`MotivoDoCertificado`] que a tela
//!   transforma na mensagem com o guia do mkcert (`app/rust/src/mensagens.rs`).
//!
//! A verificação do Windows roda dentro do *handshake*, numa thread do `tokio`, e pode demorar
//! quando consulta a revogação pela rede: nunca na thread da tela (CLAUDE.md, "Threads").

use std::error::Error;
use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use rustls::ClientConfig;
use rustls::pki_types::ServerName;
use rustls_platform_verifier::BuilderVerifierExt;
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;
use tokio_rustls::client::TlsStream;
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;

use crate::certificado_local::{
    CertificadoAConfirmar, CertificadoLocalMudou, ImpressoesGuardadas, config_com_fixacao_local,
};

/// Quanto esperar uma conexão: TCP, TLS e o *upgrade* do WebSocket, juntos.
pub const PRAZO_DE_CONEXAO: Duration = Duration::from_secs(10);

/// O WebSocket sobre o TLS do Conversa.
pub type WebSocketTls = WebSocketStream<TlsStream<TcpStream>>;

/// A configuração de TLS do app, a mesma para o REST e para o WebSocket. Clonar é barato.
#[derive(Debug, Clone)]
pub struct Tls {
    config: Arc<ClientConfig>,
}

impl Tls {
    /// O TLS com as raízes e a verificação do sistema (TLS 1.2 e 1.3).
    pub fn do_sistema() -> Result<Self, rustls::Error> {
        let provedor = Arc::new(rustls::crypto::ring::default_provider());
        let config = ClientConfig::builder_with_provider(provedor)
            .with_safe_default_protocol_versions()?
            .with_platform_verifier()?
            .with_no_client_auth();
        Ok(Self {
            config: Arc::new(config),
        })
    }

    /// O TLS do app: o do sistema e, num host de rede local, a fixação da impressão do certificado
    /// (as impressões em `guardadas`; [`crate::certificado_local`]).
    pub fn com_certificado_local(guardadas: Arc<dyn ImpressoesGuardadas>) -> Result<Self, rustls::Error> {
        Ok(Self {
            config: Arc::new(config_com_fixacao_local(guardadas)?),
        })
    }

    /// A configuração do `rustls`, para quem monta a própria conexão (a mídia, na Etapa 6).
    pub fn config(&self) -> Arc<ClientConfig> {
        Arc::clone(&self.config)
    }

    /// Um construtor do `reqwest` com este TLS. O cliente HTTP do app (TODO 1.8) acrescenta os
    /// *timeouts*, o registro e o resto.
    pub fn cliente_http(&self) -> reqwest::ClientBuilder {
        reqwest::Client::builder().tls_backend_preconfigured(ClientConfig::clone(&self.config))
    }

    /// TCP e TLS até `host:porta`, com o certificado validado, dentro do [`PRAZO_DE_CONEXAO`].
    /// `host` é um nome ou um IP (o IPv6 com ou sem colchetes).
    pub async fn conectar(&self, host: &str, porta: u16) -> Result<TlsStream<TcpStream>, ErroDeConexao> {
        tokio::time::timeout(PRAZO_DE_CONEXAO, self.conectar_sem_prazo(host, porta))
            .await
            .map_err(|_| ErroDeConexao::Prazo)?
    }

    /// Abre o WebSocket `wss://…` (TCP, TLS e o *upgrade*), dentro do [`PRAZO_DE_CONEXAO`]. O
    /// endereço vem pronto do `ServerConfig` (com a barra final de `/ws/`: TODO 1.13).
    pub async fn abrir_websocket(&self, url: &str) -> Result<WebSocketTls, ErroDeConexao> {
        tokio::time::timeout(PRAZO_DE_CONEXAO, self.abrir_websocket_sem_prazo(url))
            .await
            .map_err(|_| ErroDeConexao::Prazo)?
    }

    async fn abrir_websocket_sem_prazo(&self, url: &str) -> Result<WebSocketTls, ErroDeConexao> {
        let endereco = reqwest::Url::parse(url).map_err(|e| ErroDeConexao::EnderecoInvalido(format!("{url}: {e}")))?;
        let (host, porta) = destino_wss(&endereco)?;
        let tls = self.conectar_sem_prazo(&host, porta).await?;
        let pedido = url
            .into_client_request()
            .map_err(|e| ErroDeConexao::EnderecoInvalido(format!("{url}: {}", descrever(&e))))?;
        let (ws, _resposta) = tokio_tungstenite::client_async_with_config(pedido, tls, None)
            .await
            .map_err(|e| ErroDeConexao::Falha(format!("WebSocket: {}", descrever(&e))))?;
        Ok(ws)
    }

    pub(crate) async fn conectar_sem_prazo(
        &self,
        host: &str,
        porta: u16,
    ) -> Result<TlsStream<TcpStream>, ErroDeConexao> {
        let host = host.trim_start_matches('[').trim_end_matches(']');
        let nome = ServerName::try_from(host.to_string())
            .map_err(|e| ErroDeConexao::EnderecoInvalido(format!("{host}: {e}")))?;
        let tcp = TcpStream::connect((host, porta))
            .await
            .map_err(|e| ErroDeConexao::Falha(format!("TCP {host}:{porta}: {}", descrever(&e))))?;
        tcp.set_nodelay(true)
            .map_err(|e| ErroDeConexao::Falha(format!("TCP {host}:{porta}: {}", descrever(&e))))?;
        match TlsConnector::from(self.config()).connect(nome, tcp).await {
            Ok(tls) => Ok(tls),
            Err(erro) => {
                let erro = ErroDeConexao::do_tls(&erro);
                if let ErroDeConexao::Certificado(recusa) = &erro {
                    tracing::warn!(
                        servidor = host,
                        porta,
                        motivo = ?recusa.motivo,
                        detalhe = %recusa.detalhe,
                        "certificado do servidor recusado"
                    );
                }
                Err(erro)
            }
        }
    }
}

/// O servidor e a porta de um WebSocket com TLS. Só o `wss://`: o tempo real nunca vai sem TLS
/// (o `ws://` que o `ServerConfig` deriva de um `http://` é recusado aqui).
pub(crate) fn destino_wss(url: &reqwest::Url) -> Result<(String, u16), ErroDeConexao> {
    if url.scheme() != "wss" {
        return Err(ErroDeConexao::EnderecoInvalido(format!(
            "{url}: o WebSocket com TLS é wss://"
        )));
    }
    let host = url
        .host_str()
        .ok_or_else(|| ErroDeConexao::EnderecoInvalido(format!("{url}: sem o servidor")))?;
    Ok((host.to_string(), url.port_or_known_default().unwrap_or(443)))
}

/// Por que o certificado do servidor foi recusado (o que a pessoa pode fazer muda com o motivo).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotivoDoCertificado {
    /// Emitido por quem o computador não conhece: autoassinado, ou a CA do mkcert não instalada.
    AutoridadeDesconhecida,
    /// O endereço usado não está no certificado (outro nome, outro IP).
    OutroEndereco,
    /// Vencido ou ainda não válido (ou o relógio do computador errado).
    ForaDaValidade,
    /// Revogado por quem o emitiu.
    Revogado,
    /// O certificado não é o que foi fixado (o de rede local aceito na primeira conexão, ou o
    /// confiado pela pessoa; [`crate::certificado_local`]): a pessoa esquece o guardado em
    /// Configurações › Servidor.
    CertificadoLocalMudou,
    /// Autoridade desconhecida num host fora da rede local, sem impressão guardada: a tela do
    /// servidor pergunta "Confiar neste certificado?" (a impressão vai no
    /// [`CertificadoRecusado::impressao`]).
    ConfiarNoCertificado,
    /// Outro motivo (uso errado, assinatura, codificação...): o detalhe vai para o registro.
    Outro,
}

impl MotivoDoCertificado {
    fn de(erro: &rustls::CertificateError) -> Self {
        use rustls::CertificateError as E;
        match erro {
            E::UnknownIssuer => Self::AutoridadeDesconhecida,
            E::NotValidForName | E::NotValidForNameContext { .. } => Self::OutroEndereco,
            E::Expired | E::ExpiredContext { .. } | E::NotValidYet | E::NotValidYetContext { .. } => {
                Self::ForaDaValidade
            }
            E::Revoked => Self::Revogado,
            E::Other(rustls::OtherError(causa)) if causa.downcast_ref::<CertificadoLocalMudou>().is_some() => {
                Self::CertificadoLocalMudou
            }
            E::Other(rustls::OtherError(causa)) if causa.downcast_ref::<CertificadoAConfirmar>().is_some() => {
                Self::ConfiarNoCertificado
            }
            _ => Self::Outro,
        }
    }
}

/// A impressão SHA-256 do certificado recebido, quando a recusa veio da fixação.
fn impressao_da_recusa(erro: &rustls::CertificateError) -> Option<String> {
    let rustls::CertificateError::Other(rustls::OtherError(causa)) = erro else {
        return None;
    };
    if let Some(confirmar) = causa.downcast_ref::<CertificadoAConfirmar>() {
        return Some(confirmar.impressao.clone());
    }
    causa
        .downcast_ref::<CertificadoLocalMudou>()
        .map(|mudou| mudou.recebida.clone())
}

/// O certificado do servidor foi recusado, e a conexão não foi feita.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CertificadoRecusado {
    pub motivo: MotivoDoCertificado,
    /// O erro do `rustls`, para o registro (o motivo técnico; não tem segredo nenhum).
    pub detalhe: String,
    /// A impressão SHA-256 do certificado recebido, quando a fixação recusou (o que mudou ou o
    /// que espera o "Confiar").
    pub impressao: Option<String>,
}

/// Procura nas causas de `erro` o certificado recusado pelo `rustls`. Serve para o erro do
/// `tokio-rustls` (o do `rustls` dentro de um `io::Error`) e para o do `reqwest` (esse
/// `io::Error` dentro de outro, na causa do erro do `hyper`).
pub fn certificado_recusado(erro: &(dyn Error + 'static)) -> Option<CertificadoRecusado> {
    let mut atual = Some(erro);
    while let Some(e) = atual {
        if let Some(rustls::Error::InvalidCertificate(certificado)) = e.downcast_ref::<rustls::Error>() {
            return Some(CertificadoRecusado {
                motivo: MotivoDoCertificado::de(certificado),
                detalhe: e.to_string(),
                impressao: impressao_da_recusa(certificado),
            });
        }
        atual = proxima_causa(e);
    }
    None
}

/// A causa de `erro`. O `source()` do `io::Error` pula o erro guardado nele (vai direto para a
/// causa dele), então o guardado vem pelo `get_ref`.
fn proxima_causa<'a>(erro: &'a (dyn Error + 'static)) -> Option<&'a (dyn Error + 'static)> {
    if let Some(io) = erro.downcast_ref::<std::io::Error>()
        && let Some(dentro) = io.get_ref()
    {
        let dentro: &(dyn Error + 'static) = dentro;
        return Some(dentro);
    }
    erro.source()
}

/// Por que a conexão não foi feita.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroDeConexao {
    /// O endereço não serve: sem o servidor, esquema errado, nome inválido.
    EnderecoInvalido(String),
    /// O certificado do servidor foi recusado (FC-106).
    Certificado(CertificadoRecusado),
    /// O TCP, o TLS por outro motivo ou o *upgrade* do WebSocket, com as causas.
    Falha(String),
    /// Passou o [`PRAZO_DE_CONEXAO`].
    Prazo,
}

impl ErroDeConexao {
    fn do_tls(erro: &(dyn Error + 'static)) -> Self {
        match certificado_recusado(erro) {
            Some(recusa) => Self::Certificado(recusa),
            None => Self::Falha(format!("TLS: {}", descrever(erro))),
        }
    }
}

impl fmt::Display for ErroDeConexao {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EnderecoInvalido(texto) => write!(f, "endereço inválido: {texto}"),
            Self::Certificado(recusa) => {
                write!(f, "certificado recusado ({:?}): {}", recusa.motivo, recusa.detalhe)
            }
            Self::Falha(texto) => f.write_str(texto),
            Self::Prazo => write!(f, "{} s sem conectar", PRAZO_DE_CONEXAO.as_secs()),
        }
    }
}

impl Error for ErroDeConexao {}

/// O erro com as causas, numa linha (o `reqwest` e o `tungstenite` escondem o motivo nelas).
pub(crate) fn descrever(erro: &(dyn Error + 'static)) -> String {
    let mut texto = erro.to_string();
    let mut causa = erro.source();
    while let Some(c) = causa {
        let parte = c.to_string();
        if !texto.contains(&parte) {
            texto.push_str(" ← ");
            texto.push_str(&parte);
        }
        causa = c.source();
    }
    texto
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Um erro de fora com o do `rustls` no `io::Error`, como o `reqwest` entrega.
    #[derive(Debug)]
    struct Envolve(std::io::Error);

    impl fmt::Display for Envolve {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("erro de fora")
        }
    }

    impl Error for Envolve {
        fn source(&self) -> Option<&(dyn Error + 'static)> {
            Some(&self.0)
        }
    }

    fn envolvido(certificado: rustls::CertificateError) -> Envolve {
        Envolve(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            rustls::Error::InvalidCertificate(certificado),
        ))
    }

    #[test]
    fn acha_o_motivo_dentro_do_io_error() {
        use rustls::CertificateError as E;
        let casos = [
            (E::UnknownIssuer, MotivoDoCertificado::AutoridadeDesconhecida),
            (E::NotValidForName, MotivoDoCertificado::OutroEndereco),
            (E::Expired, MotivoDoCertificado::ForaDaValidade),
            (E::NotValidYet, MotivoDoCertificado::ForaDaValidade),
            (E::Revoked, MotivoDoCertificado::Revogado),
            (E::BadSignature, MotivoDoCertificado::Outro),
            (E::InvalidPurpose, MotivoDoCertificado::Outro),
        ];
        for (certificado, esperado) in casos {
            let erro = envolvido(certificado.clone());
            let recusa = certificado_recusado(&erro).unwrap_or_else(|| panic!("{certificado:?} não foi achado"));
            assert_eq!(recusa.motivo, esperado, "{certificado:?}");
            assert!(!recusa.detalhe.is_empty());
        }
        // Como o `reqwest` entrega: um `io::Error` dentro de outro.
        let dois = Envolve(std::io::Error::other(envolvido(E::UnknownIssuer).0));
        assert_eq!(
            certificado_recusado(&dois).map(|r| r.motivo),
            Some(MotivoDoCertificado::AutoridadeDesconhecida)
        );
    }

    #[test]
    fn outro_erro_de_tls_nao_e_certificado_recusado() {
        let erro = Envolve(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            rustls::Error::AlertReceived(rustls::AlertDescription::HandshakeFailure),
        ));
        assert_eq!(certificado_recusado(&erro), None);
        let erro = std::io::Error::new(std::io::ErrorKind::ConnectionRefused, "recusada");
        assert_eq!(certificado_recusado(&erro), None);
        assert_eq!(
            ErroDeConexao::do_tls(&erro),
            ErroDeConexao::Falha("TLS: recusada".into())
        );
    }

    #[test]
    fn o_tls_do_sistema_monta() {
        let tls = Tls::do_sistema().expect("o verificador do sistema");
        assert!(
            tls.config().alpn_protocols.is_empty(),
            "sem ALPN: o WebSocket é HTTP/1.1"
        );
        tls.cliente_http()
            .build()
            .expect("o reqwest aceita a configuração pronta");
    }
}
