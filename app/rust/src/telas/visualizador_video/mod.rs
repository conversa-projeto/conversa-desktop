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
//! - **Ficou de fora** (linha nova na 4.11): o volume até 200% e a velocidade do web (o
//!   `PlayerVideo.vue` completo), a tela cheia, o vídeo tocando na própria bolha e na galeria do
//!   visualizador de imagens.

pub mod ligacao;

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
}
