//! O `ReprodutorVideo` (TODO 4.11, FC-408, ANX-05; ≈ K `ReprodutorVideo.kt`) com o decodificador
//! falso (nada do sistema, sem som): o primeiro quadro no tamanho da miniatura com as medidas do
//! vídeo, o WebM sem o codec (o aviso claro) e o arquivo que não é vídeo.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use aylis_media::{MediaSource, VideoDecoderFactory};
use conversa_midia::{
    ErroDoVideo, FormatoDoVideo, ReprodutorVideo, SomDoWebm, VideoFalso, video_falso, video_falso_sem_codec,
};

/// O WebM/Opus gravado pelo web (Chromium), o mesmo dos testes da `FonteOpus` (2,94 s).
const WEBM_DO_WEB: &[u8] = include_bytes!("../../../ferramentas/prototipo-audio/amostras/web-chromium.webm");

fn gravar(pasta: &Path, nome: &str, conteudo: &str) -> PathBuf {
    let caminho = pasta.join(nome);
    std::fs::write(&caminho, conteudo).expect("o vídeo do teste");
    caminho
}

#[test]
fn o_primeiro_quadro_vem_no_tamanho_da_miniatura_com_as_medidas_do_video() {
    let pasta = tempfile::tempdir().expect("pasta");
    let falso = VideoFalso::default();
    let reprodutor = ReprodutorVideo::com_a_fabrica(Arc::new(falso.clone()));
    let mp4 = gravar(pasta.path(), "praia.mp4", &video_falso(1280, 720, 12.5));

    let primeiro = reprodutor.primeiro_quadro(&mp4, "mp4", 640).expect("o primeiro quadro");
    assert_eq!((primeiro.largura, primeiro.altura), (1280, 720), "as medidas do vídeo");
    assert_eq!(
        primeiro.tamanho_do_quadro(),
        (640, 360),
        "o quadro, no tamanho da miniatura"
    );
    assert_eq!(primeiro.miniatura, (640, 360));
    assert!(!primeiro.precisa_reduzir(), "o decodificador já reduziu");
    assert_eq!(primeiro.duracao, Some(12.5));
    assert_eq!(primeiro.quadro.time, 0.0, "o primeiro, do começo");
    assert!(primeiro.quadro.gpu.is_none(), "com os pixels na CPU");
    assert_eq!(falso.abertos(), std::slice::from_ref(&mp4));

    // O pequeno fica do tamanho dele.
    let pequeno = gravar(pasta.path(), "pequeno.mp4", &video_falso(320, 240, 2.0));
    let primeiro = reprodutor.primeiro_quadro(&pequeno, "mp4", 640).expect("o pequeno");
    assert_eq!(primeiro.tamanho_do_quadro(), (320, 240));
}

#[test]
fn o_webm_sem_o_codec_e_o_aviso_claro_e_o_que_nao_e_video_nao_abre() {
    let pasta = tempfile::tempdir().expect("pasta");
    let reprodutor = ReprodutorVideo::com_a_fabrica(Arc::new(VideoFalso::default()));
    let webm = gravar(pasta.path(), "camera.webm", &video_falso_sem_codec());
    assert_eq!(
        reprodutor.primeiro_quadro(&webm, "webm", 640).map(|_| ()),
        Err(ErroDoVideo::SemCodec(FormatoDoVideo::WebM))
    );
    // O mesmo no MP4 (que o Windows toca de fábrica) é o arquivo que não abriu.
    let mp4 = gravar(pasta.path(), "estragado.mp4", &video_falso_sem_codec());
    assert_eq!(
        reprodutor.primeiro_quadro(&mp4, "MP4", 640).map(|_| ()),
        Err(ErroDoVideo::NaoAbriu)
    );
    let texto = gravar(pasta.path(), "notas.mp4", "isto não é um vídeo");
    assert_eq!(
        reprodutor.primeiro_quadro(&texto, "mp4", 640).map(|_| ()),
        Err(ErroDoVideo::NaoAbriu)
    );
    // O que não existe também (pela extensão: o `ogg` depende do que há instalado).
    assert_eq!(
        reprodutor
            .primeiro_quadro(&pasta.path().join("sumiu.ogg"), "ogg", 640)
            .map(|_| ()),
        Err(ErroDoVideo::SemCodec(FormatoDoVideo::Outro))
    );
}

#[test]
fn o_som_do_webm_vem_da_fonte_opus_e_o_video_do_decodificador_de_baixo() {
    let pasta = tempfile::tempdir().expect("pasta");
    let falso = VideoFalso::default();
    let som = SomDoWebm::sobre(Arc::new(falso.clone()));
    // Só o WebM (e o mkv): o MP4 vai direto ao decodificador de baixo.
    assert!(som.accepts("webm") && som.accepts("MKV"));
    assert!(!som.accepts("mp4") && !som.accepts("ogg"));

    // O WebM da câmera do web: o som pela FonteOpus (2,94 s, os pacotes do Opus), sem tocar nada.
    let webm = pasta.path().join("camera.webm");
    std::fs::write(&webm, WEBM_DO_WEB).expect("o WebM do web");
    let mut decodificador = som.open(&MediaSource::File(webm.clone())).expect("abre");
    assert_eq!(falso.abertos(), std::slice::from_ref(&webm), "o vídeo pelo de baixo");
    let abrir_o_som = decodificador.audio().expect("com o som");
    let fonte = abrir_o_som().expect("a FonteOpus abre o som do WebM");
    let duracao = fonte.duration().expect("a duração");
    assert!((duracao - 2.94).abs() < 0.05, "{duracao}");
    // O vídeo e o erro são os do de baixo (o WebM de áudio só não tem quadro para o falso).
    assert!(decodificador.next_frame().is_none());
    assert!(decodificador.error().is_some());

    // O vídeo falso de verdade passa direto: as medidas e os quadros, sem som nenhum.
    let falso_webm = gravar(pasta.path(), "falso.webm", &video_falso(640, 360, 1.0));
    let mut decodificador = som.open(&MediaSource::File(falso_webm)).expect("abre");
    decodificador.seek(0.0);
    assert_eq!((decodificador.info().width, decodificador.info().height), (640, 360));
    assert!(decodificador.next_frame().is_some());
    let sem_som = decodificador.audio().expect("o abridor do som");
    assert!(sem_som().is_err(), "o texto não é Opus, e o de baixo não tem som");

    // Dos bytes (sem arquivo): o som do de baixo (o falso não tem).
    let bytes = MediaSource::Bytes {
        data: Arc::new(video_falso(320, 240, 1.0).into_bytes()),
        extension: "webm".into(),
    };
    assert!(som.open(&bytes).expect("abre").audio().is_none());
}
