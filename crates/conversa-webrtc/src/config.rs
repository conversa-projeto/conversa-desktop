//! A qualidade da chamada (FC-807, CFG-06/CHA-20; ≈ K `core/model` `ConfigChamada.kt`, W
//! `useConfigChamada.ts`): o que este computador envia. Os padrões são os do web; a tela que escolhe
//! e guarda é da 8.5 (até lá, a [`ConfigDaMidia::default`]).

/// O Opus: o teto de bitrate e o estéreo ("Música").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QualidadeAudio {
    /// 32 kbps, mono (o padrão do web).
    #[default]
    Normal,
    /// 64 kbps, mono.
    Alta,
    /// 128 kbps, estéreo (`stereo=1;sprop-stereo=1` na oferta).
    Musica,
}

impl QualidadeAudio {
    /// O teto do `RtpSender` do áudio, em bits por segundo.
    pub fn bitrate(self) -> u64 {
        match self {
            Self::Normal => 32_000,
            Self::Alta => 64_000,
            Self::Musica => 128_000,
        }
    }

    pub fn estereo(self) -> bool {
        self == Self::Musica
    }

    /// A chave das preferências (a mesma do web e do Kotlin).
    pub fn chave(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Alta => "alta",
            Self::Musica => "musica",
        }
    }
}

/// A resolução pedida à câmera.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ResolucaoVideo {
    #[default]
    P360,
    P720,
}

impl ResolucaoVideo {
    pub fn largura_altura(self) -> (u32, u32) {
        match self {
            Self::P360 => (640, 360),
            Self::P720 => (1280, 720),
        }
    }
}

/// O teto de bitrate do vídeo; a automática deixa o WebRTC ajustar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BandaVideo {
    #[default]
    Automatica,
    Economica,
    Alta,
}

impl BandaVideo {
    pub fn bitrate(self) -> Option<u64> {
        match self {
            Self::Automatica => None,
            Self::Economica => Some(500_000),
            Self::Alta => Some(3_000_000),
        }
    }
}

/// O que a mídia lê ao abrir: o tratamento do microfone (o eco, o ruído e o ganho, ligados por
/// padrão: TODO 6.5) e a qualidade do envio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigDaMidia {
    pub cancelamento_eco: bool,
    pub reducao_ruido: bool,
    pub ganho_automatico: bool,
    pub qualidade_audio: QualidadeAudio,
    pub resolucao: ResolucaoVideo,
    /// 15 ou 24 (FC-807).
    pub quadros: u32,
    pub banda: BandaVideo,
}

impl Default for ConfigDaMidia {
    fn default() -> Self {
        Self {
            cancelamento_eco: true,
            reducao_ruido: true,
            ganho_automatico: true,
            qualidade_audio: QualidadeAudio::Normal,
            resolucao: ResolucaoVideo::P360,
            quadros: 15,
            banda: BandaVideo::Automatica,
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_opus_vai_a_32_64_e_128_kbps_e_so_a_musica_e_estereo() {
        let tabela: Vec<_> = [QualidadeAudio::Normal, QualidadeAudio::Alta, QualidadeAudio::Musica]
            .into_iter()
            .map(|q| (q.chave(), q.bitrate(), q.estereo()))
            .collect();
        assert_eq!(
            tabela,
            [
                ("normal", 32_000, false),
                ("alta", 64_000, false),
                ("musica", 128_000, true)
            ]
        );
    }

    #[test]
    fn o_padrao_trata_o_microfone_e_manda_360p_a_15_quadros() {
        let padrao = ConfigDaMidia::default();
        assert!(padrao.cancelamento_eco && padrao.reducao_ruido && padrao.ganho_automatico);
        assert_eq!(padrao.qualidade_audio.bitrate(), 32_000);
        assert_eq!(padrao.resolucao.largura_altura(), (640, 360));
        assert_eq!(padrao.quadros, 15);
        assert_eq!(padrao.banda.bitrate(), None);
        assert_eq!(BandaVideo::Economica.bitrate(), Some(500_000));
        assert_eq!(ResolucaoVideo::P720.largura_altura(), (1280, 720));
    }
}
