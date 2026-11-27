//! A qualidade das chamadas na aba Chamadas e dispositivos › Qualidade (TODO 8.14, FC-807, CFG-06,
//! CHA-20; W `components/ConfiguracaoChamadas.vue`; K `feature/config` `QualidadeChamadas.kt`): o
//! tratamento do microfone, a qualidade do áudio, a câmera, a banda e a prioridade da tela, com o
//! "Restaurar padrão". A tela inteira está no `lytAbaQualidade` do form; aqui, as regras: a posição
//! de cada opção nos seletores, a configuração nova de cada escolha e a descrição da opção de agora
//! (os textos do web; o "navegador" do web é o Conversa aqui). Quem lê, grava e pinta é o
//! [`ligacao`]; a mídia da chamada segue a escolha pelo `conversa_chamada::seguir_a_qualidade`.

pub mod ligacao;

use conversa_modelo::config_chamada::{
    BandaVideo, ConfigChamada, PrioridadeTela, QUADROS_POR_SEGUNDO, QualidadeAudio, ResolucaoVideo,
};

/// As chaves da seção Áudio.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChaveDaQualidade {
    ReducaoRuido,
    CancelamentoEco,
    GanhoAutomatico,
}

impl ChaveDaQualidade {
    pub const TODAS: [Self; 3] = [Self::ReducaoRuido, Self::CancelamentoEco, Self::GanhoAutomatico];

    /// Ligada na `config`?
    pub fn ligada(self, config: &ConfigChamada) -> bool {
        match self {
            Self::ReducaoRuido => config.reducao_ruido,
            Self::CancelamentoEco => config.cancelamento_eco,
            Self::GanhoAutomatico => config.ganho_automatico,
        }
    }

    /// A `config` com esta chave `ligada`.
    pub fn com(self, config: ConfigChamada, ligada: bool) -> ConfigChamada {
        let mut nova = config;
        match self {
            Self::ReducaoRuido => nova.reducao_ruido = ligada,
            Self::CancelamentoEco => nova.cancelamento_eco = ligada,
            Self::GanhoAutomatico => nova.ganho_automatico = ligada,
        }
        nova
    }
}

/// Os seletores da aba (os `SegmentedControl`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeletorDaQualidade {
    Audio,
    Resolucao,
    Quadros,
    Banda,
    Tela,
}

impl SeletorDaQualidade {
    pub const TODOS: [Self; 5] = [Self::Audio, Self::Resolucao, Self::Quadros, Self::Banda, Self::Tela];

    /// A posição da opção da `config` neste seletor (a ordem dos `items` do form, a do web).
    pub fn indice(self, config: &ConfigChamada) -> i64 {
        let posicao = match self {
            Self::Audio => posicao(&QualidadeAudio::TODAS, config.qualidade_audio),
            Self::Resolucao => posicao(&ResolucaoVideo::TODAS, config.resolucao),
            Self::Quadros => posicao(&QUADROS_POR_SEGUNDO, config.quadros),
            Self::Banda => posicao(&BandaVideo::TODAS, config.banda),
            Self::Tela => posicao(&PrioridadeTela::TODAS, config.prioridade_tela),
        };
        posicao.and_then(|i| i64::try_from(i).ok()).unwrap_or_default()
    }

    /// A `config` com a opção da posição `indice` deste seletor (`None`: fora dele).
    pub fn com(self, config: ConfigChamada, indice: i64) -> Option<ConfigChamada> {
        let i = usize::try_from(indice).ok()?;
        let mut nova = config;
        match self {
            Self::Audio => nova.qualidade_audio = *QualidadeAudio::TODAS.get(i)?,
            Self::Resolucao => nova.resolucao = *ResolucaoVideo::TODAS.get(i)?,
            Self::Quadros => nova.quadros = *QUADROS_POR_SEGUNDO.get(i)?,
            Self::Banda => nova.banda = *BandaVideo::TODAS.get(i)?,
            Self::Tela => nova.prioridade_tela = *PrioridadeTela::TODAS.get(i)?,
        }
        Some(nova)
    }
}

fn posicao<T: PartialEq + Copy>(todas: &[T], valor: T) -> Option<usize> {
    todas.iter().position(|t| *t == valor)
}

/// A descrição da qualidade do áudio escolhida (os textos do web).
pub fn descricao_do_audio(qualidade: QualidadeAudio) -> String {
    match qualidade {
        QualidadeAudio::Normal => aylis::tr("Voz clara usando pouca banda (32 kbps)."),
        QualidadeAudio::Alta => aylis::tr("Voz com mais detalhe (64 kbps)."),
        QualidadeAudio::Musica => aylis::tr(
            "Estéreo a 128 kbps, para música ou som do computador. O estéreo vale a partir da próxima chamada.",
        ),
    }
}

/// A descrição do limite de banda escolhido.
pub fn descricao_da_banda(banda: BandaVideo) -> String {
    match banda {
        BandaVideo::Automatica => aylis::tr("O Conversa ajusta conforme a conexão."),
        BandaVideo::Economica => aylis::tr("Até 0,5 Mbps: para conexões fracas ou dados móveis."),
        BandaVideo::Alta => aylis::tr("Até 3 Mbps: imagem mais nítida em conexões boas."),
    }
}

/// A descrição da prioridade da tela escolhida.
pub fn descricao_da_tela(prioridade: PrioridadeTela) -> String {
    match prioridade {
        PrioridadeTela::Nitidez => aylis::tr("Texto e código legíveis; até 15 quadros por segundo."),
        PrioridadeTela::Fluidez => {
            aylis::tr("Vídeos e animações suaves; até 30 quadros por segundo, com menos nitidez.")
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cada_seletor_vai_e_volta_pela_posicao_e_recusa_o_que_esta_fora() {
        let p = ConfigChamada::PADRAO;
        let posicoes: Vec<i64> = SeletorDaQualidade::TODOS.iter().map(|s| s.indice(&p)).collect();
        assert_eq!(posicoes, [0, 1, 1, 0, 0], "Normal, 720p, 24, Automático, Nitidez");
        let tamanhos = [3, 3, 3, 3, 2];
        for (seletor, tamanho) in SeletorDaQualidade::TODOS.into_iter().zip(tamanhos) {
            for i in 0..tamanho {
                let nova = seletor.com(p, i).expect("dentro do seletor");
                assert_eq!(seletor.indice(&nova), i, "{seletor:?} {i}");
            }
            assert_eq!(seletor.com(p, -1), None);
            assert_eq!(seletor.com(p, tamanho), None);
        }
        let musica = SeletorDaQualidade::Audio.com(p, 2).expect("Música");
        assert_eq!(musica.qualidade_audio, QualidadeAudio::Musica);
        assert_eq!(musica.qualidade_audio.bitrate(), 128_000);
        assert_eq!(SeletorDaQualidade::Quadros.com(p, 2).map(|c| c.quadros), Some(30));
        assert_eq!(
            SeletorDaQualidade::Banda.com(p, 1).map(|c| c.banda.bitrate()),
            Some(Some(500_000))
        );
    }

    #[test]
    fn as_chaves_mudam_so_o_tratamento_delas() {
        let p = ConfigChamada::PADRAO;
        for chave in ChaveDaQualidade::TODAS {
            assert!(chave.ligada(&p), "{chave:?} ligada no padrão");
            let sem = chave.com(p, false);
            assert!(!chave.ligada(&sem));
            let outras = ChaveDaQualidade::TODAS.iter().filter(|c| **c != chave);
            assert!(outras.clone().all(|c| c.ligada(&sem)), "as outras ficam");
            assert_eq!(chave.com(sem, true), p);
        }
    }
}
