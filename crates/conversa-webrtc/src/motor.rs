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

/// O áudio que a publicação está mandando, pelas estatísticas da conexão (o `getStats` do
/// navegador; registro `2026-11-28-62`): só os números, nunca o som.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AudioEnviado {
    /// O `media-source` de áudio apareceu nas estatísticas (sem ele, o nível e a energia ficam em
    /// zero e não dizem nada: vale o `outbound-rtp`).
    pub com_fonte: bool,
    /// O `audioLevel` do `media-source` (0 a 1).
    pub nivel: f64,
    /// O `totalAudioEnergy` do `media-source`: cresce enquanto o microfone capta som.
    pub energia_total: f64,
    /// O `packetsSent` e o `bytesSent` do `outbound-rtp` de áudio.
    pub pacotes: u64,
    pub bytes: u64,
}

/// Qual dos `nomes` (os dispositivos de gravação do ADM, na ordem dos índices) é o `escolhido` nas
/// Configurações (o nome que o `aylis-media` lista; DSK-30): o mesmo nome; senão, o mesmo sem
/// diferença de maiúsculas; senão, um que contenha o outro (os dois leem o nome amigável do
/// Windows, mas um pode vir cortado). `None`: não está na lista.
pub fn dispositivo_pelo_nome(nomes: &[String], escolhido: &str) -> Option<usize> {
    let escolhido = escolhido.trim();
    if escolhido.is_empty() {
        return None;
    }
    let minusculo = escolhido.to_lowercase();
    nomes
        .iter()
        .position(|n| n == escolhido)
        .or_else(|| nomes.iter().position(|n| n.to_lowercase() == minusculo))
        .or_else(|| {
            nomes.iter().position(|n| {
                let n = n.to_lowercase();
                !n.is_empty() && (n.contains(&minusculo) || minusculo.contains(&n))
            })
        })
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

    /// O áudio que esta conexão manda agora (as estatísticas da publicação). `None`: não manda
    /// áudio (a assinatura) ou as estatísticas não vieram.
    fn audio_enviado(&self) -> Futuro<'_, Option<AudioEnviado>> {
        Box::pin(async { None })
    }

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

#[cfg(test)]
mod testes {
    use super::dispositivo_pelo_nome;

    #[test]
    fn o_microfone_escolhido_e_achado_pelo_nome_no_adm() {
        let nomes = vec![
            "Microfone (Realtek(R) Audio)".to_owned(),
            "Headset (Fone USB)".to_owned(),
        ];
        assert_eq!(dispositivo_pelo_nome(&nomes, "Headset (Fone USB)"), Some(1));
        assert_eq!(dispositivo_pelo_nome(&nomes, "microfone (realtek(r) audio)"), Some(0));
        assert_eq!(dispositivo_pelo_nome(&nomes, "Fone USB"), Some(1), "um contém o outro");
        assert_eq!(dispositivo_pelo_nome(&nomes, "Webcam C920"), None);
        assert_eq!(dispositivo_pelo_nome(&nomes, "  "), None);
    }
}
