//! A qualidade das chamadas (TODO 8.14, FC-807, CFG-06, CHA-20; ≈ K `core/model` `ConfigChamada.kt`;
//! W `composables/useConfigChamada.ts`): o que este computador **envia** nas chamadas, guardado
//! nas preferências do aparelho (`Preferencias::config_chamada`, no texto do Kotlin), como o web
//! guarda no navegador.
//!
//! - **Os padrões** são os do web no computador (o Kotlin usa os do celular: 360p a 15 quadros):
//!   o eco, o ruído e o ganho ligados, o áudio "Normal" (32 kbps), a câmera em 720p a 24 quadros,
//!   a banda automática e a tela com nitidez. O "Restaurar padrão" volta a eles.
//! - **O texto guardado** é o do Kotlin (`ruido=1;eco=1;…`), com a prioridade da tela que o
//!   Kotlin ainda não tem (`tela=`). O que faltar ou não se reconhecer fica no padrão (o
//!   `{ ...padrao(), ...salvo }` do web): uma versão nova não perde o resto.
//! - **Durante a chamada** a mudança vale na hora (o `aplicarConfigAoVivo` do web): o que ela
//!   pede à mídia está em [`MudancasNaChamada`]. O estéreo da "Música" vai na oferta: vale na
//!   próxima chamada (o texto do web diz isso).

/// A qualidade do áudio (o Opus): o teto de bitrate e o estéreo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QualidadeAudio {
    /// 32 kbps, mono.
    #[default]
    Normal,
    /// 64 kbps, mono.
    Alta,
    /// 128 kbps, estéreo (`stereo=1;sprop-stereo=1` na oferta).
    Musica,
}

impl QualidadeAudio {
    /// Todas, na ordem da tela.
    pub const TODAS: [Self; 3] = [Self::Normal, Self::Alta, Self::Musica];

    /// O teto do `RtpSender` do áudio, em bits por segundo (o `BITRATE_AUDIO` do web).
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

    /// A chave guardada (a do web e do Kotlin).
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
    P360,
    #[default]
    P720,
    P1080,
}

impl ResolucaoVideo {
    /// Todas, na ordem da tela.
    pub const TODAS: [Self; 3] = [Self::P360, Self::P720, Self::P1080];

    /// Largura e altura (o `DIMENSOES_VIDEO` do web).
    pub fn largura_altura(self) -> (u32, u32) {
        match self {
            Self::P360 => (640, 360),
            Self::P720 => (1280, 720),
            Self::P1080 => (1920, 1080),
        }
    }

    pub fn chave(self) -> &'static str {
        match self {
            Self::P360 => "360",
            Self::P720 => "720",
            Self::P1080 => "1080",
        }
    }
}

/// O teto de bitrate do vídeo; a automática deixa o WebRTC ajustar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BandaVideo {
    #[default]
    Automatica,
    /// Até 0,5 Mbps.
    Economica,
    /// Até 3 Mbps.
    Alta,
}

impl BandaVideo {
    /// Todas, na ordem da tela.
    pub const TODAS: [Self; 3] = [Self::Automatica, Self::Economica, Self::Alta];

    /// O teto em bits por segundo (o `BITRATE_VIDEO` do web); `None` = o WebRTC ajusta.
    pub fn bitrate(self) -> Option<u64> {
        match self {
            Self::Automatica => None,
            Self::Economica => Some(500_000),
            Self::Alta => Some(3_000_000),
        }
    }

    pub fn chave(self) -> &'static str {
        match self {
            Self::Automatica => "auto",
            Self::Economica => "economico",
            Self::Alta => "alto",
        }
    }
}

/// O que o compartilhamento de tela mantém quando a banda aperta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PrioridadeTela {
    /// Texto e código legíveis: até 15 quadros (`maintain-resolution`).
    #[default]
    Nitidez,
    /// Vídeos e animações suaves: até 30 quadros (`maintain-framerate`).
    Fluidez,
}

impl PrioridadeTela {
    /// Todas, na ordem da tela.
    pub const TODAS: [Self; 2] = [Self::Nitidez, Self::Fluidez];

    /// O teto de quadros da tela.
    pub fn quadros(self) -> u32 {
        match self {
            Self::Nitidez => 15,
            Self::Fluidez => 30,
        }
    }

    pub fn chave(self) -> &'static str {
        match self {
            Self::Nitidez => "nitidez",
            Self::Fluidez => "fluidez",
        }
    }
}

/// Os quadros por segundo da câmera que dá para escolher.
pub const QUADROS_POR_SEGUNDO: [u32; 3] = [15, 24, 30];

/// A qualidade das chamadas: o tratamento do microfone e o que vai no envio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigChamada {
    pub reducao_ruido: bool,
    pub cancelamento_eco: bool,
    pub ganho_automatico: bool,
    pub qualidade_audio: QualidadeAudio,
    pub resolucao: ResolucaoVideo,
    /// Um dos [`QUADROS_POR_SEGUNDO`].
    pub quadros: u32,
    pub banda: BandaVideo,
    pub prioridade_tela: PrioridadeTela,
}

impl ConfigChamada {
    /// Os padrões do web no computador.
    pub const PADRAO: Self = Self {
        reducao_ruido: true,
        cancelamento_eco: true,
        ganho_automatico: true,
        qualidade_audio: QualidadeAudio::Normal,
        resolucao: ResolucaoVideo::P720,
        quadros: 24,
        banda: BandaVideo::Automatica,
        prioridade_tela: PrioridadeTela::Nitidez,
    };

    /// Para guardar nas preferências: `ruido=1;eco=1;ganho=1;audio=normal;resolucao=720;fps=24;banda=auto;tela=nitidez`.
    pub fn para_texto(&self) -> String {
        [
            (RUIDO, bit(self.reducao_ruido).to_owned()),
            (ECO, bit(self.cancelamento_eco).to_owned()),
            (GANHO, bit(self.ganho_automatico).to_owned()),
            (AUDIO, self.qualidade_audio.chave().to_owned()),
            (RESOLUCAO, self.resolucao.chave().to_owned()),
            (QUADROS, self.quadros.to_string()),
            (BANDA, self.banda.chave().to_owned()),
            (TELA, self.prioridade_tela.chave().to_owned()),
        ]
        .iter()
        .map(|(chave, valor)| format!("{chave}={valor}"))
        .collect::<Vec<_>>()
        .join(";")
    }

    /// O texto guardado de volta. O que faltar ou não for reconhecido fica no padrão.
    pub fn de_texto(texto: Option<&str>) -> Self {
        let pares: Vec<(&str, &str)> = texto
            .unwrap_or_default()
            .split(';')
            .filter_map(|par| {
                let (chave, valor) = par.split_once('=')?;
                let chave = chave.trim();
                (!chave.is_empty()).then_some((chave, valor.trim()))
            })
            .collect();
        // O último de cada chave vale (como o `toMap` do Kotlin).
        let valor = |chave: &str| pares.iter().rev().find(|(c, _)| *c == chave).map(|(_, v)| *v);
        let ligado = |chave: &str, padrao: bool| match valor(chave) {
            Some("1") => true,
            Some("0") => false,
            _ => padrao,
        };
        let p = Self::PADRAO;
        Self {
            reducao_ruido: ligado(RUIDO, p.reducao_ruido),
            cancelamento_eco: ligado(ECO, p.cancelamento_eco),
            ganho_automatico: ligado(GANHO, p.ganho_automatico),
            qualidade_audio: escolher(&QualidadeAudio::TODAS, valor(AUDIO), QualidadeAudio::chave)
                .unwrap_or(p.qualidade_audio),
            resolucao: escolher(&ResolucaoVideo::TODAS, valor(RESOLUCAO), ResolucaoVideo::chave).unwrap_or(p.resolucao),
            quadros: valor(QUADROS)
                .and_then(|q| q.parse::<u32>().ok())
                .filter(|q| QUADROS_POR_SEGUNDO.contains(q))
                .unwrap_or(p.quadros),
            banda: escolher(&BandaVideo::TODAS, valor(BANDA), BandaVideo::chave).unwrap_or(p.banda),
            prioridade_tela: escolher(&PrioridadeTela::TODAS, valor(TELA), PrioridadeTela::chave)
                .unwrap_or(p.prioridade_tela),
        }
    }

    /// O que a troca de `antes` para esta pede à mídia de uma chamada em andamento.
    pub fn mudancas_desde(&self, antes: &Self) -> MudancasNaChamada {
        MudancasNaChamada {
            microfone: self.reducao_ruido != antes.reducao_ruido
                || self.cancelamento_eco != antes.cancelamento_eco
                || self.ganho_automatico != antes.ganho_automatico,
            camera: self.resolucao != antes.resolucao || self.quadros != antes.quadros,
            limites: self.qualidade_audio != antes.qualidade_audio
                || self.quadros != antes.quadros
                || self.banda != antes.banda
                || self.prioridade_tela != antes.prioridade_tela,
            estereo_na_proxima: self.qualidade_audio.estereo() != antes.qualidade_audio.estereo(),
        }
    }
}

impl Default for ConfigChamada {
    fn default() -> Self {
        Self::PADRAO
    }
}

/// O que uma troca da qualidade pede à chamada em andamento (o `aplicarConfigAoVivo` do web).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MudancasNaChamada {
    /// O tratamento do microfone (o eco, o ruído, o ganho): o web reabre o microfone.
    pub microfone: bool,
    /// A resolução ou os quadros da câmera.
    pub camera: bool,
    /// Os tetos do envio (o bitrate do Opus, os quadros e a banda do vídeo): no `RtpSender`, na hora.
    pub limites: bool,
    /// O estéreo entra ou sai: vai na oferta, e vale na próxima chamada.
    pub estereo_na_proxima: bool,
}

impl MudancasNaChamada {
    pub fn alguma(&self) -> bool {
        self.microfone || self.camera || self.limites || self.estereo_na_proxima
    }
}

const RUIDO: &str = "ruido";
const ECO: &str = "eco";
const GANHO: &str = "ganho";
const AUDIO: &str = "audio";
const RESOLUCAO: &str = "resolucao";
const QUADROS: &str = "fps";
const BANDA: &str = "banda";
const TELA: &str = "tela";

fn bit(ligado: bool) -> &'static str {
    if ligado { "1" } else { "0" }
}

fn escolher<T: Copy>(todas: &[T], valor: Option<&str>, chave: fn(T) -> &'static str) -> Option<T> {
    let valor = valor?;
    todas.iter().copied().find(|t| chave(*t) == valor)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_padrao_do_computador_trata_o_microfone_32_kbps_720p_a_24_quadros_banda_automatica() {
        let p = ConfigChamada::default();
        assert!(p.reducao_ruido && p.cancelamento_eco && p.ganho_automatico);
        assert_eq!(p.qualidade_audio.bitrate(), 32_000);
        assert!(!p.qualidade_audio.estereo());
        assert_eq!(p.resolucao.largura_altura(), (1280, 720));
        assert_eq!(p.quadros, 24);
        assert_eq!(p.banda.bitrate(), None);
        assert_eq!(p.prioridade_tela, PrioridadeTela::Nitidez);
    }

    #[test]
    fn as_tabelas_do_web() {
        let audio: Vec<_> = QualidadeAudio::TODAS
            .iter()
            .map(|q| (q.chave(), q.bitrate(), q.estereo()))
            .collect();
        assert_eq!(
            audio,
            [
                ("normal", 32_000, false),
                ("alta", 64_000, false),
                ("musica", 128_000, true)
            ]
        );
        let video: Vec<_> = ResolucaoVideo::TODAS
            .iter()
            .map(|r| (r.chave(), r.largura_altura()))
            .collect();
        assert_eq!(
            video,
            [("360", (640, 360)), ("720", (1280, 720)), ("1080", (1920, 1080))]
        );
        let banda: Vec<_> = BandaVideo::TODAS.iter().map(|b| (b.chave(), b.bitrate())).collect();
        assert_eq!(
            banda,
            [("auto", None), ("economico", Some(500_000)), ("alto", Some(3_000_000))]
        );
        let tela: Vec<_> = PrioridadeTela::TODAS.iter().map(|t| (t.chave(), t.quadros())).collect();
        assert_eq!(tela, [("nitidez", 15), ("fluidez", 30)]);
        assert_eq!(QUADROS_POR_SEGUNDO, [15, 24, 30]);
    }

    #[test]
    fn vai_e_volta_pelo_texto() {
        let config = ConfigChamada {
            reducao_ruido: false,
            cancelamento_eco: true,
            ganho_automatico: false,
            qualidade_audio: QualidadeAudio::Musica,
            resolucao: ResolucaoVideo::P1080,
            quadros: 30,
            banda: BandaVideo::Economica,
            prioridade_tela: PrioridadeTela::Fluidez,
        };
        assert_eq!(
            config.para_texto(),
            "ruido=0;eco=1;ganho=0;audio=musica;resolucao=1080;fps=30;banda=economico;tela=fluidez"
        );
        assert_eq!(ConfigChamada::de_texto(Some(&config.para_texto())), config);
        assert_eq!(
            ConfigChamada::de_texto(Some(&ConfigChamada::PADRAO.para_texto())),
            ConfigChamada::PADRAO
        );
    }

    #[test]
    fn o_que_falta_ou_nao_se_reconhece_fica_no_padrao() {
        assert_eq!(ConfigChamada::de_texto(None), ConfigChamada::PADRAO);
        assert_eq!(ConfigChamada::de_texto(Some("")), ConfigChamada::PADRAO);
        assert_eq!(
            ConfigChamada::de_texto(Some("lixo;;=x;fps=60;audio=hifi;eco=talvez;resolucao=4k;banda=;tela=?")),
            ConfigChamada::PADRAO
        );
        assert_eq!(
            ConfigChamada::de_texto(Some("eco=0;fps=15")),
            ConfigChamada {
                cancelamento_eco: false,
                quadros: 15,
                ..ConfigChamada::PADRAO
            }
        );
        // O texto do Kotlin (sem a tela) fica com a nitidez.
        assert_eq!(
            ConfigChamada::de_texto(Some("ruido=1;eco=1;ganho=1;audio=alta;resolucao=360;fps=15;banda=alto")),
            ConfigChamada {
                qualidade_audio: QualidadeAudio::Alta,
                resolucao: ResolucaoVideo::P360,
                quadros: 15,
                banda: BandaVideo::Alta,
                ..ConfigChamada::PADRAO
            }
        );
    }

    #[test]
    fn o_que_cada_troca_pede_a_chamada_em_andamento() {
        let p = ConfigChamada::PADRAO;
        assert!(!p.mudancas_desde(&p).alguma(), "a mesma não pede nada");
        let alta = ConfigChamada {
            qualidade_audio: QualidadeAudio::Alta,
            ..p
        };
        assert_eq!(
            alta.mudancas_desde(&p),
            MudancasNaChamada {
                limites: true,
                ..MudancasNaChamada::default()
            },
            "o bitrate vai no envio, na hora"
        );
        let musica = ConfigChamada {
            qualidade_audio: QualidadeAudio::Musica,
            ..p
        };
        assert_eq!(
            musica.mudancas_desde(&alta),
            MudancasNaChamada {
                limites: true,
                estereo_na_proxima: true,
                ..MudancasNaChamada::default()
            }
        );
        let sem_eco = ConfigChamada {
            cancelamento_eco: false,
            ..p
        };
        assert_eq!(
            sem_eco.mudancas_desde(&p),
            MudancasNaChamada {
                microfone: true,
                ..MudancasNaChamada::default()
            }
        );
        let a_30 = ConfigChamada { quadros: 30, ..p };
        assert_eq!(
            a_30.mudancas_desde(&p),
            MudancasNaChamada {
                camera: true,
                limites: true,
                ..MudancasNaChamada::default()
            }
        );
        let em_1080 = ConfigChamada {
            resolucao: ResolucaoVideo::P1080,
            ..p
        };
        assert_eq!(
            em_1080.mudancas_desde(&p),
            MudancasNaChamada {
                camera: true,
                ..MudancasNaChamada::default()
            }
        );
        let fluidez = ConfigChamada {
            prioridade_tela: PrioridadeTela::Fluidez,
            ..p
        };
        assert!(fluidez.mudancas_desde(&p).limites);
    }
}
