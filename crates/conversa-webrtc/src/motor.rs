//! O que a libwebrtc faz, atrás de *traits* (TODO 6.4): o microfone e a câmera, e cada conexão
//! (`PeerConnection`). A [`MidiaWebRtc`](crate::MidiaWebRtc) decide quando abrir, publicar, assinar,
//! repetir e refazer; o motor só executa. O de verdade é o `MotorLiveKit` (feature `nativa`); o
//! [`MotorFalso`](crate::falsos::MotorFalso) é o dos testes.

use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use conversa_modelo::chamada::ServidoresIce;

use crate::config::ConfigDaMidia;
use crate::midia::FalhaWebRtc;

/// O futuro das *traits* daqui (sem `async fn` em *trait object*).
pub type Futuro<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// O estado de uma conexão (o `PeerConnectionState`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EstadoDaConexao {
    Nova,
    Conectando,
    Conectada,
    /// Caiu; pode voltar sozinha.
    Desconectada,
    /// O ICE falhou: só refazendo a conexão.
    Falhou,
    Fechada,
}

/// O que a conexão avisa, de qualquer thread (as da libwebrtc). Ficam ligados **ao criar** a
/// conexão: as trilhas que chegarem já têm onde ficar antes do `setRemoteDescription` (o #10 do
/// Kotlin).
#[derive(Clone)]
pub struct AvisosDaConexao {
    pub ao_mudar: Arc<dyn Fn(EstadoDaConexao) + Send + Sync>,
    /// Chegou a trilha de vídeo do outro (a assinatura).
    pub ao_video: Arc<dyn Fn() + Send + Sync>,
}

impl fmt::Debug for AvisosDaConexao {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AvisosDaConexao").finish_non_exhaustive()
    }
}

/// Que conexão abrir.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoDeConexao {
    /// Só envio, com o microfone e a câmera abertos (o que houver), os codecs graváveis primeiro e,
    /// com `estereo`, o Opus estéreo na oferta.
    Publicacao { estereo: bool },
    /// Só recepção, do áudio e, com `video`, do vídeo; a oferta pede Opus estéreo (como o Kotlin).
    Assinatura { video: bool },
}

/// O pedido de uma conexão: os servidores ICE de agora (o `GET /api/ice` de antes dela), o tipo, os
/// avisos e o rótulo do registro ("publicação", "assinatura de 7").
#[derive(Debug, Clone)]
pub struct PedidoDeConexao {
    pub ice: ServidoresIce,
    pub tipo: TipoDeConexao,
    pub avisos: AvisosDaConexao,
    pub rotulo: String,
}

/// Uma conexão (`PeerConnection`) já com as trilhas e os transceptores.
pub trait Conexao: Send + Sync {
    /// A oferta pronta para o WHIP/WHEP: cria, define como local, espera a coleta
    /// ([`EsperaColeta`](crate::EsperaColeta)) e põe os candidatos no SDP.
    fn oferta(&self) -> Futuro<'_, Result<String, FalhaWebRtc>>;

    /// A resposta do MediaMTX (`setRemoteDescription`).
    fn aplicar_resposta(&self, sdp: String) -> Futuro<'_, Result<(), FalhaWebRtc>>;

    /// Os tetos de envio (o bitrate do Opus, os quadros e a banda do vídeo), depois da resposta.
    fn aplicar_limites(&self, config: &ConfigDaMidia);

    /// Liga ou desliga o som recebido nesta conexão (as trilhas de áudio que chegam na
    /// assinatura; TODO 6.14, CHA-23): desligado, nada dela sai no alto-falante, e a trilha
    /// continua. Vale também para a trilha que chegar depois. O padrão não faz nada (a publicação
    /// não recebe som).
    fn som(&self, _ligado: bool) {}

    /// Fecha a conexão (o `close`/`dispose`). Idempotente.
    fn fechar(&self);
}

/// A libwebrtc: uma fábrica por processo, o microfone, a câmera e as conexões.
pub trait Motor: Send + Sync {
    /// Abre o microfone, com o eco, o ruído e o ganho tratados conforme a `config`. `false` = sem
    /// microfone. Abrir de novo não abre outro.
    fn abrir_microfone(&self, config: &ConfigDaMidia) -> bool;

    /// Abre a câmera na resolução e nos quadros da `config`. `false` = sem câmera.
    fn abrir_camera(&self, config: &ConfigDaMidia) -> bool;

    /// Liga ou desliga o envio do microfone (o mudo: a trilha continua).
    fn microfone(&self, ligado: bool);

    /// Liga ou desliga a câmera (a trilha continua, como no Kotlin).
    fn camera(&self, ligada: bool);

    /// Uma conexão nova, com os avisos já ligados.
    fn conexao(&self, pedido: PedidoDeConexao) -> Result<Arc<dyn Conexao>, FalhaWebRtc>;

    /// Fecha o microfone e a câmera (depois das conexões).
    fn fechar_local(&self);
}
