//! O visualizador de vídeo (TODO 4.11, FC-408, ANX-05; W `ImageViewerModal.vue` com o
//! `PlayerVideo.vue` completo; K `feature/chat` o vídeo do `VisualizadorImagens` e o
//! `core/media` `ReprodutorVideo.kt`): o `frmVisualizadorVideo`, com o `VideoPlayer` do Aylis, por
//! cima da janela inteira, como o de PDF (4.18), com o nome, o "Baixar vídeo", o "Abrir no
//! programa do sistema" e o "Fechar (Esc)"; embaixo, a barra do player: "Pausar"/"Reproduzir", o
//! tempo "mm:ss / mm:ss" ("--:--" sem a duração), a posição (que busca) e "Silenciar"/"Ativar som".
//!
//! As regras ficam aqui, sem mexer nos componentes; o que mexe neles, no [`ligacao`]. A entrada é
//! o [`ligacao::abrir`] (o [`ligacao::abrir_do_chat`], da bolha).
//!
//! - **Começa tocando**, como o web. Antes, a conferência: o primeiro quadro, pequeno, pelo
//!   [`conversa_midia::ReprodutorVideo`] (o mesmo decodificador do player), diz se o vídeo abre. O
//!   que não abre não chega ao player: o aviso claro no lugar ([`texto_do_erro`]), com o "Abrir no
//!   programa do sistema" (outro programa pode ter o codec).
//! - **O WebM** da câmera do web (VP9, IR-07) depende das extensões de vídeo do Windows: sem elas, o
//!   aviso diz o que instalar. O áudio Opus do WebM, o Media Foundation pode não ler, e o
//!   `VideoPlayer` só toca o som que vem do decodificador do vídeo (IR-58): o
//!   [`conversa_midia::SomDoWebm`] (registrado no `main`) põe o `FonteOpus` da 4.8 (registro
//!   `2026-11-15-03`) por baixo do decodificador do WebM.
//! - **Um som por vez:** abrir o vídeo para o áudio que tocava no chat.
//! - **O volume até 200%** (W `aplicarVolume`, o ganho do Web Audio acima de 100%): a barra vai
//!   de 0 a 2, de 5 em 5% ([`volume_da_barra`]), com o "%" ao lado, em `erro` acima de 100% (o
//!   vermelho do web). O `AudioPlayer` do Aylis aceita o ganho até 2 (o `VideoPlayer` passa o
//!   `volume` a ele). O "Silenciar" segue o `alternarMudo` do web ([`Som`]).
//! - **A velocidade** (W `VELOCIDADES`, de 0,25x a 3x, num menu; não é a regra dos áudios): o
//!   `rate` do `VideoPlayer`. Fora de 1x o Aylis cala o som (não estica o áudio): pedido ao Aylis
//!   (`docs/aylis/pedidos-ao-aylis.md`); o vídeo anda na velocidade, sem som.
//! - **A tela cheia** (W `requestFullscreen` da caixa do player): a janela principal em tela
//!   cheia, sem a barra de cima do visualizador; o duplo clique no vídeo entra e sai, o Esc sai
//!   antes de fechar, e fechar devolve a janela.
//! - **O vídeo na própria bolha** fica no [`crate::telas::chat::video`]; a bolha passa ao
//!   visualizador a posição (e a tela cheia) em que estava.
//! - **Ficou de fora:** o vídeo na galeria do visualizador de imagens.

pub mod ligacao;

/// As velocidades do menu (W `VELOCIDADES` do `PlayerVideo.vue`).
pub const VELOCIDADES: [f64; 10] = [0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0];
/// O volume mais alto (200%).
pub const VOLUME_MAXIMO: f64 = 2.0;

/// O rótulo da velocidade (W `rotuloVelocidade`: "1x", "1,5x", "0,25x").
pub fn rotulo_da_velocidade(velocidade: f64) -> String {
    format!("{}x", velocidade.to_string().replace('.', ","))
}

/// O volume posto pela barra, de 5 em 5% (W `Math.round(fracao * 40) / 20`), entre 0 e 200%.
pub fn volume_da_barra(valor: f64) -> f64 {
    if !valor.is_finite() {
        return 1.0;
    }
    ((valor.clamp(0.0, VOLUME_MAXIMO) * 20.0).round()) / 20.0
}

/// O "%" ao lado da barra (W `Math.round(volumeExibido * 100)%`).
pub fn texto_do_volume(volume: f64) -> String {
    // Até 200: cabe folgado.
    format!("{}%", (volume * 100.0).round() as i64)
}

/// O som do player (W `volume` e `mudo` do `PlayerVideo.vue`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Som {
    /// De 0 a 2 (acima de 1, o ganho).
    pub volume: f64,
    pub mudo: bool,
}

impl Default for Som {
    fn default() -> Self {
        Self {
            volume: 1.0,
            mudo: false,
        }
    }
}

impl Som {
    /// O que a barra mostra (W `volumeExibido`): zero no mudo.
    pub fn exibido(self) -> f64 {
        if self.mudo { 0.0 } else { self.volume }
    }

    /// Acima de 100% (a barra e o "%" em vermelho).
    pub fn acima_de_cem(self) -> bool {
        self.exibido() > 1.0
    }

    /// A barra mudou (W `mudarVolume`): o zero é o mudo.
    pub fn na_barra(valor: f64) -> Self {
        let volume = volume_da_barra(valor);
        Self {
            volume,
            mudo: volume == 0.0,
        }
    }

    /// O "Silenciar"/"Ativar som" (W `alternarMudo`): o mudo, ou o zero, volta com som (o zero
    /// volta a 100%).
    pub fn alternar_mudo(self) -> Self {
        if self.mudo || self.volume == 0.0 {
            Self {
                volume: if self.volume == 0.0 { 1.0 } else { self.volume },
                mudo: false,
            }
        } else {
            Self { mudo: true, ..self }
        }
    }
}

/// O ícone e a dica do botão da tela cheia (W `telaCheia ? 'Sair da tela cheia' : 'Tela cheia'`).
pub fn botao_da_tela_cheia(tela_cheia: bool) -> (&'static str, String) {
    if tela_cheia {
        ("fullscreen-exit", aylis::tr("Sair da tela cheia"))
    } else {
        ("fullscreen", aylis::tr("Tela cheia"))
    }
}

use conversa_midia::{ErroDoVideo, FormatoDoVideo};
use conversa_modelo::chat::formatar_duracao;

/// De quanto em quanto a barra (o tempo, a posição, o "Pausar") olha o player, em milissegundos.
pub const INTERVALO_DA_BARRA: u32 = 200;
/// O lado do quadro da conferência (só para saber se o vídeo abre).
pub const LADO_DA_CONFERENCIA: u32 = 64;
/// Quanto a posição que a pessoa pôs na barra precisa se afastar da do player para virar uma busca
/// (o arraste que repete o lugar não busca; o `Timer` põe a do player sem o `on_change`).
pub const FOLGA_DA_BUSCA: f64 = 0.5;

/// Os segundos inteiros (o `Math.floor` do `formatarDuracao` do web); `None` sem o número.
fn inteiros(segundos: f64) -> Option<i64> {
    // Um vídeo cabe folgado num i64 de segundos.
    (segundos.is_finite() && segundos >= 0.0).then(|| segundos.floor() as i64)
}

/// O tempo da barra (W `{{ formatarDuracao(atual) }} / {{ formatarDuracao(duracao) }}`): a posição e
/// a duração, "--:--" na que não se sabe (a duração zero também).
pub fn texto_do_tempo(posicao: Option<f64>, duracao: Option<f64>) -> String {
    let duracao = duracao.filter(|d| *d > 0.0).and_then(inteiros);
    format!(
        "{} / {}",
        formatar_duracao(posicao.and_then(inteiros)),
        formatar_duracao(duracao)
    )
}

/// O aviso do vídeo que não abriu: o que falta (o codec do WebM, de outro formato) ou o do arquivo.
pub fn texto_do_erro(erro: ErroDoVideo) -> String {
    match erro {
        ErroDoVideo::SemCodec(FormatoDoVideo::WebM) => {
            aylis::tr("Para tocar este vídeo, instale as Extensões de Vídeo VP9 da Microsoft Store.")
        }
        ErroDoVideo::SemCodec(_) => aylis::tr("Este formato de vídeo precisa de um codec que o Windows não tem."),
        ErroDoVideo::NaoAbriu => aylis::tr("Não foi possível reproduzir o vídeo. Tente baixar o arquivo."),
    }
}

/// O erro do player (o `on_error` do `VideoPlayer`, que vem só com o texto do sistema) pelo formato
/// do vídeo: o que depende de codec é o codec que falta.
pub fn erro_do_player(extensao: &str) -> ErroDoVideo {
    let formato = FormatoDoVideo::da_extensao(extensao);
    if formato.depende_de_codec_instalado() {
        ErroDoVideo::SemCodec(formato)
    } else {
        ErroDoVideo::NaoAbriu
    }
}

/// O ícone e a dica do botão de tocar (W `tocando ? 'Pausar' : 'Reproduzir'`).
pub fn botao_de_tocar(tocando: bool) -> (&'static str, String) {
    if tocando {
        ("pause", aylis::tr("Pausar"))
    } else {
        ("play", aylis::tr("Reproduzir"))
    }
}

/// O ícone e a dica do botão do som (W `volumeExibido === 0 ? 'Ativar som' : 'Silenciar'`).
pub fn botao_do_som(mudo: bool) -> (&'static str, String) {
    if mudo {
        ("volume-off", aylis::tr("Ativar som"))
    } else {
        ("volume", aylis::tr("Silenciar"))
    }
}

/// A barra pede uma busca: a `pedida` se afastou da `atual` do player mais que a folga.
pub fn e_busca(pedida: f64, atual: f64) -> bool {
    (pedida - atual).abs() > FOLGA_DA_BUSCA
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_tempo_e_o_do_web_com_tracos_sem_a_duracao() {
        assert_eq!(texto_do_tempo(Some(0.0), Some(12.5)), "00:00 / 00:12");
        assert_eq!(texto_do_tempo(Some(65.9), Some(3600.0)), "01:05 / 60:00");
        assert_eq!(texto_do_tempo(Some(3.2), None), "00:03 / --:--");
        assert_eq!(texto_do_tempo(Some(3.2), Some(0.0)), "00:03 / --:--", "a duração zero");
        assert_eq!(texto_do_tempo(None, None), "--:-- / --:--");
        assert_eq!(texto_do_tempo(Some(f64::NAN), Some(f64::INFINITY)), "--:-- / --:--");
    }

    #[test]
    fn o_aviso_diz_o_que_falta_e_o_player_segue_o_formato() {
        let webm = texto_do_erro(ErroDoVideo::SemCodec(FormatoDoVideo::WebM));
        assert!(webm.contains("VP9") && webm.contains("Microsoft Store"), "{webm}");
        let outro = texto_do_erro(ErroDoVideo::SemCodec(FormatoDoVideo::Outro));
        let arquivo = texto_do_erro(ErroDoVideo::NaoAbriu);
        assert!(arquivo.contains("Tente baixar"), "{arquivo}");
        assert!(webm != outro && outro != arquivo);
        assert_eq!(erro_do_player("webm"), ErroDoVideo::SemCodec(FormatoDoVideo::WebM));
        assert_eq!(erro_do_player("MP4"), ErroDoVideo::NaoAbriu);
        assert_eq!(erro_do_player("ogv"), ErroDoVideo::SemCodec(FormatoDoVideo::Outro));
    }

    #[test]
    fn os_botoes_mudam_com_o_estado_e_a_barra_so_busca_longe() {
        assert_eq!(botao_de_tocar(true), ("pause", "Pausar".to_string()));
        assert_eq!(botao_de_tocar(false), ("play", "Reproduzir".to_string()));
        assert_eq!(botao_do_som(false), ("volume", "Silenciar".to_string()));
        assert_eq!(botao_do_som(true), ("volume-off", "Ativar som".to_string()));
        assert!(!e_busca(10.2, 10.0), "a barra posta pelo Timer");
        assert!(e_busca(30.0, 10.0) && e_busca(0.0, 10.0));
    }

    #[test]
    fn a_velocidade_e_o_volume_seguem_o_player_do_web() {
        let rotulos: Vec<String> = VELOCIDADES.iter().map(|v| rotulo_da_velocidade(*v)).collect();
        assert_eq!(
            rotulos,
            [
                "0,25x", "0,5x", "0,75x", "1x", "1,25x", "1,5x", "1,75x", "2x", "2,5x", "3x"
            ]
        );
        assert_eq!(volume_da_barra(1.234), 1.25, "de 5 em 5%");
        assert_eq!(volume_da_barra(2.7), 2.0, "até 200%");
        assert_eq!(volume_da_barra(-1.0), 0.0);
        assert_eq!(texto_do_volume(1.5), "150%");
        assert_eq!(texto_do_volume(0.05), "5%");

        let alto = Som::na_barra(1.8);
        assert!(alto.acima_de_cem() && !alto.mudo);
        let mudo = alto.alternar_mudo();
        assert!(mudo.mudo && mudo.exibido() == 0.0 && !mudo.acima_de_cem());
        assert_eq!(mudo.alternar_mudo(), alto, "volta ao volume de antes");
        let zero = Som::na_barra(0.01);
        assert!(zero.mudo && zero.volume == 0.0, "o zero é o mudo");
        assert_eq!(zero.alternar_mudo(), Som::default(), "o zero volta a 100%");
        assert_eq!(botao_da_tela_cheia(false).1, "Tela cheia");
        assert_eq!(
            botao_da_tela_cheia(true),
            ("fullscreen-exit", "Sair da tela cheia".to_string())
        );
    }
}
