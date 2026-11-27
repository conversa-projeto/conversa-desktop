//! A qualidade da chamada (FC-807, CFG-06/CHA-20; ≈ K `core/model` `ConfigChamada.kt`, W
//! `useConfigChamada.ts`): o que este computador envia. O modelo, os padrões e o texto guardado são
//! do `conversa-modelo` (`config_chamada`, TODO 8.14); a mídia lê a [`ConfigDaMidia`] ao abrir e
//! recebe a nova durante a chamada ([`crate::MidiaWebRtc::aplicar_config`]).

pub use conversa_modelo::config_chamada::{
    BandaVideo, ConfigChamada, MudancasNaChamada, PrioridadeTela, QUADROS_POR_SEGUNDO, QualidadeAudio, ResolucaoVideo,
};

/// O que a mídia lê: a qualidade das chamadas do modelo (o nome de antes da 8.14 fica).
pub type ConfigDaMidia = ConfigChamada;

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_opus_vai_a_32_64_e_128_kbps_e_so_a_musica_e_estereo() {
        let tabela: Vec<_> = QualidadeAudio::TODAS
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
    fn o_padrao_trata_o_microfone_e_manda_720p_a_24_quadros() {
        let padrao = ConfigDaMidia::default();
        assert!(padrao.cancelamento_eco && padrao.reducao_ruido && padrao.ganho_automatico);
        assert_eq!(padrao.qualidade_audio.bitrate(), 32_000);
        assert_eq!(padrao.resolucao.largura_altura(), (1280, 720));
        assert_eq!(padrao.quadros, 24);
        assert_eq!(padrao.banda.bitrate(), None);
        assert_eq!(BandaVideo::Economica.bitrate(), Some(500_000));
        assert_eq!(ResolucaoVideo::P360.largura_altura(), (640, 360));
    }
}
