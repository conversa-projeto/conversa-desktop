//! A câmera do "+" (TODO 4.24, FC-426, ANX-20, ENV-21; W `CameraModal.vue`, `AnexoPopup.vue` e o
//! `onEnviarCamera` do `MessageInput.vue`; K `feature/chat` `CameraDoCampo.kt`): a webcam ao vivo
//! por cima da janela, o clique tira a foto, e a prévia tem a legenda, o "Refazer" e o "Enviar",
//! que manda na hora a foto e, depois dela, a legenda, numa mensagem só.
//!
//! - **A câmera só liga por ação explícita**: o "Câmera" do "+", o "Refazer" e o "Trocar de
//!   câmera". Ela desliga ao tirar a foto, ao fechar (o "Fechar", o Esc, o chat que fecha) e com o
//!   form, que leva o `CameraView` junto.
//! - **A câmera fica atrás de uma interface** ([`Camera`]), como o microfone da 4.9: o app começa
//!   sem nenhuma ([`SemCamera`]: o "Câmera" não aparece) e só o `main` põe a do sistema
//!   ([`CameraDoSistema`], o `CameraView` do Aylis, por [`crate::usar_os_aparelhos_do_sistema`]).
//!   Os testes põem a falsa, que nunca liga a webcam.
//! - **O "Câmera"** aparece com a permissão `imagem` ou a `video` e alguma câmera ligada ao
//!   computador (W `AnexoPopup.vue`).
//! - **A foto** sai em JPEG de qualidade 92, `foto-<ms>.jpg`, como no web: o `CameraView` grava o
//!   quadro em PNG, e o [`conversa_midia::foto_em_jpeg`] converte, fora da thread da tela.
//! - **O vídeo** (ANX-20): segurar o botão grava, soltar para, arrastar para fora trava a gravação
//!   e o próximo clique para; sem a permissão de foto, o clique liga e desliga ([`Obturador`]). O
//!   `CameraView` do Aylis não grava (IR-57): os quadros que ele mostra e o microfone viram um MP4
//!   H.264 + AAC pelo Media Foundation ([`conversa_midia::GravadorDeVideo`]), `video-<ms>.mp4`
//!   (o web grava WebM; o servidor e o web aceitam o MP4). A gravação fica atrás do
//!   [`GravacaoDaCamera`], com a falsa nos testes.
//!
//! O form é o `frmCamera` (`forms/camera/camera.json`); quem mexe nele é o [`ligacao`].

pub mod ligacao;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use aylis::prelude::*;
use conversa_dados::caminho_padrao_da_camera;
use conversa_midia::{EXTENSAO_DA_FOTO, EXTENSAO_DO_VIDEO, GravadorDeVideo, Microfone, OrdemDasCores, QuadroDaCamera};

/// Uma câmera ligada ao computador (o `MediaDeviceInfo` do web): o que escolhe a câmera no
/// `CameraView` e o nome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CameraDoComputador {
    pub id: String,
    pub nome: String,
}

/// A câmera do app. As chamadas que mexem no `CameraView` (`ligar`, `desligar`, `fotografar`)
/// são da thread da tela; a lista ([`Camera::cameras`]) não abre câmera nenhuma e roda fora dela.
pub trait Camera: Send + Sync {
    /// As câmeras ligadas ao computador, sem abrir nenhuma.
    fn cameras(&self) -> Vec<CameraDoComputador>;

    /// Liga a câmera `id` no `visor` (o `CameraView` do form). A primeira imagem chega pelo
    /// `on_ready` do visor; a câmera que não abre, pelo `on_error`.
    fn ligar(&self, ui: &mut Ui, visor: ComponentId, id: &str);

    /// Desliga a câmera do `visor`.
    fn desligar(&self, ui: &mut Ui, visor: ComponentId);

    /// Grava a imagem de agora do `visor` em `destino`, em PNG.
    fn fotografar(&self, ui: &Ui, visor: ComponentId, destino: &Path) -> Result<(), String>;

    /// Começa a gravar o vídeo do `visor` (ligado) em `destino` (MP4), com o som do microfone,
    /// que abre agora e fecha com a gravação. Sem câmera, não grava.
    fn gravar(&self, _ui: &mut Ui, _visor: ComponentId, _destino: &Path) -> Result<Box<dyn GravacaoDaCamera>, String> {
        Err("esta câmera não grava vídeo".into())
    }
}

/// Um vídeo da câmera gravando (o `MediaRecorder` do web). Solto sem [`GravacaoDaCamera::terminar`],
/// o vídeo é jogado fora: o microfone fecha e o arquivo sai do disco.
pub trait GravacaoDaCamera: Send {
    /// A volta do relógio da gravação (na tela): o quadro de agora do `visor` vai para o vídeo.
    fn quadro(&mut self, ui: &Ui, visor: ComponentId);

    /// Para: o microfone fecha e o arquivo fica pronto. A duração em segundos. Espera o
    /// codificador: fora da thread da tela.
    fn terminar(self: Box<Self>) -> Result<f64, String>;
}

/// Nenhuma câmera: o padrão do app sem o `main` (um teste nunca liga a webcam por engano).
pub struct SemCamera;

impl Camera for SemCamera {
    fn cameras(&self) -> Vec<CameraDoComputador> {
        Vec::new()
    }

    fn ligar(&self, ui: &mut Ui, visor: ComponentId, _id: &str) {
        // Sem câmera, o "Câmera" não aparece; se chegar aqui, o visor avisa como a que não abre.
        ui.poster().post(move |ui| {
            ui.fire(
                visor,
                "on_error",
                &EventArgs::Text("nenhuma câmera ligada ao app".into()),
            );
        });
    }

    fn desligar(&self, _ui: &mut Ui, _visor: ComponentId) {}

    fn fotografar(&self, _ui: &Ui, _visor: ComponentId, _destino: &Path) -> Result<(), String> {
        Err("nenhuma câmera ligada ao app".into())
    }
}

/// A webcam do computador, pelo `CameraView` do Aylis (o Media Foundation no Windows), e o som do
/// vídeo pelo `microfone` (o escolhido nas Configurações, o mesmo da gravação de voz).
pub struct CameraDoSistema {
    pub microfone: Arc<dyn Microfone>,
}

/// O vídeo da webcam gravando: os quadros do `CameraView` no [`GravadorDeVideo`].
struct GravacaoDoSistema {
    gravador: GravadorDeVideo,
    /// O instante do último quadro que foi (o relógio da tela é mais rápido que a câmera).
    ultimo: Option<f64>,
}

/// Os pixels de um quadro do `CameraView`, sem cópia (a imagem é compartilhada).
struct PixelsDoQuadro(aylis::core::Image);

impl AsRef<[u8]> for PixelsDoQuadro {
    fn as_ref(&self) -> &[u8] {
        match self.0.source() {
            aylis::core::ImageSource::Bgra { pixels, .. } | aylis::core::ImageSource::Rgba { pixels, .. } => pixels,
            aylis::core::ImageSource::Encoded(_) => &[],
        }
    }
}

impl GravacaoDaCamera for GravacaoDoSistema {
    fn quadro(&mut self, ui: &Ui, visor: ComponentId) {
        let Some(quadro) = aylis::media::CameraView::frame(ui, visor) else {
            return;
        };
        if self.ultimo == Some(quadro.time) {
            return;
        }
        self.ultimo = Some(quadro.time);
        // O quadro na placa de vídeo (sem pixels) e o arquivo de imagem ficam de fora: o visor da
        // câmera entrega os pixels.
        let (largura, altura, ordem) = match quadro.image.source() {
            aylis::core::ImageSource::Bgra { width, height, .. } => (*width, *height, OrdemDasCores::Bgra),
            aylis::core::ImageSource::Rgba { width, height, .. } => (*width, *height, OrdemDasCores::Rgba),
            aylis::core::ImageSource::Encoded(_) => return,
        };
        self.gravador.quadro(QuadroDaCamera {
            largura,
            altura,
            ordem,
            pixels: Box::new(PixelsDoQuadro(quadro.image)),
        });
    }

    fn terminar(self: Box<Self>) -> Result<f64, String> {
        self.gravador.terminar()
    }
}

impl Camera for CameraDoSistema {
    fn cameras(&self) -> Vec<CameraDoComputador> {
        aylis::media::cameras()
            .into_iter()
            .map(|c| CameraDoComputador { id: c.id, nome: c.name })
            .collect()
    }

    fn ligar(&self, ui: &mut Ui, visor: ComponentId, id: &str) {
        // A câmera antes do `active`: ligado, trocar a câmera reabre o visor nela.
        let ligou = ui
            .set_prop(visor, "camera", id.to_owned())
            .and_then(|()| ui.set_prop(visor, "active", true));
        if let Err(erro) = ligou {
            tracing::warn!(%erro, "o visor da câmera não ligou");
        }
    }

    fn desligar(&self, ui: &mut Ui, visor: ComponentId) {
        if ui.contains(visor)
            && let Err(erro) = ui.set_prop(visor, "active", false)
        {
            tracing::warn!(%erro, "o visor da câmera não desligou");
        }
    }

    fn fotografar(&self, ui: &Ui, visor: ComponentId, destino: &Path) -> Result<(), String> {
        aylis::media::CameraView::photo(ui, visor, destino)
    }

    fn gravar(&self, _ui: &mut Ui, _visor: ComponentId, destino: &Path) -> Result<Box<dyn GravacaoDaCamera>, String> {
        // Sem microfone (ausente, ocupado), o vídeo vai sem som, como no web.
        let som = match self.microfone.abrir() {
            Ok(captura) => Some(captura),
            Err(erro) => {
                tracing::warn!(%erro, "o microfone do vídeo não abriu: o vídeo vai sem som");
                None
            }
        };
        let gravador = GravadorDeVideo::iniciar(destino, som)?;
        Ok(Box::new(GravacaoDoSistema { gravador, ultimo: None }))
    }
}

/// Com que câmera e onde ficam as fotos (no `Ui`). Sem câmera até o `main` pôr a do sistema; os
/// testes põem a falsa ([`usar_na_camera`]).
#[derive(Clone)]
pub struct ConfigDaCamera {
    pub camera: Arc<dyn Camera>,
    /// Onde ficam o quadro e a foto (`%LOCALAPPDATA%\Conversa\cache\anexos\camera`, dentro do cache
    /// dos anexos: sai no "Limpar cache" e, esquecida, depois de uma semana).
    pub pasta: PathBuf,
}

impl ConfigDaCamera {
    /// A webcam do computador, com o som dos vídeos pelo `microfone` e as fotos e os vídeos no
    /// cache dos anexos (ou na pasta temporária, sem ele).
    pub fn do_sistema(microfone: Arc<dyn Microfone>) -> Self {
        Self {
            camera: Arc::new(CameraDoSistema { microfone }),
            ..Self::sem_camera()
        }
    }

    /// Nenhuma câmera: o padrão do app sem o `main`.
    pub fn sem_camera() -> Self {
        let pasta = caminho_padrao_da_camera().unwrap_or_else(|| std::env::temp_dir().join("Conversa").join("camera"));
        Self {
            camera: Arc::new(SemCamera),
            pasta,
        }
    }
}

#[derive(Default)]
struct CameraDoApp(Option<ConfigDaCamera>);

/// Troca a câmera e a pasta das próximas fotos (o `main`: a do sistema; os testes: a falsa, que
/// nunca liga a webcam).
pub fn usar_na_camera(ui: &mut Ui, config: ConfigDaCamera) {
    ui.extension::<CameraDoApp>().0 = Some(config);
}

/// A configuração da câmera (sem câmera, se ninguém pôs outra).
pub(crate) fn config(ui: &mut Ui) -> ConfigDaCamera {
    ui.extension::<CameraDoApp>()
        .0
        .get_or_insert_with(ConfigDaCamera::sem_camera)
        .clone()
}

/// O nome da foto, com o instante em milissegundos (o `foto-${Date.now()}.jpg` do web).
pub fn nome_da_foto(milissegundos: u128) -> String {
    format!("foto-{milissegundos}.{EXTENSAO_DA_FOTO}")
}

/// O quadro em PNG que o `CameraView` grava antes de virar a foto.
pub fn nome_do_quadro(milissegundos: u128) -> String {
    format!("quadro-{milissegundos}.png")
}

/// A câmera depois da `atual`, das `quantas`, em roda (o `trocarCamera` do web).
pub fn proxima_camera(atual: usize, quantas: usize) -> usize {
    if quantas == 0 { 0 } else { (atual + 1) % quantas }
}

/// O vídeo da câmera, com o instante em milissegundos (o `video-${Date.now()}` do web, em MP4).
pub fn nome_do_video(milissegundos: u128) -> String {
    format!("video-{milissegundos}.{EXTENSAO_DO_VIDEO}")
}

/// O "Câmera" do "+" aparece: com a permissão de imagem ou a de vídeo e alguma câmera ligada (W
/// `camera:` do `AnexoPopup.vue`).
pub fn mostra_a_camera(pode_fotografar: bool, pode_gravar_video: bool, cameras: usize) -> bool {
    (pode_fotografar || pode_gravar_video) && cameras > 0
}

/// Quanto segurar o botão para gravar em vez de tirar a foto (o `setTimeout(..., 300)` do web).
pub const SEGURAR_PARA_GRAVAR: f64 = 0.3;

/// O botão redondo (W `apertar`, `soltar` e `sair` do `CameraModal.vue`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Obturador {
    Solto,
    /// Apertado desde `desde` (o relógio da tela, em segundos), ainda sem gravar: soltar tira a
    /// foto; segurar [`SEGURAR_PARA_GRAVAR`] grava.
    Apertado {
        desde: f64,
    },
    /// Gravando. `travada`: arrastou para fora (ou só pode vídeo): soltar não para, o próximo
    /// clique para.
    Gravando {
        travada: bool,
    },
}

/// O que o botão pede.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcaoDoObturador {
    Nada,
    Fotografar,
    Gravar,
    Parar,
}

impl Obturador {
    /// Apertou o botão.
    pub fn apertar(self, pode_foto: bool, pode_video: bool, agora: f64) -> (Self, AcaoDoObturador) {
        match self {
            Self::Gravando { travada: true } => (Self::Solto, AcaoDoObturador::Parar),
            Self::Gravando { travada: false } | Self::Apertado { .. } => (self, AcaoDoObturador::Nada),
            // Sem a permissão de foto, o clique liga a gravação (e o próximo desliga).
            Self::Solto if !pode_foto && pode_video => (Self::Gravando { travada: true }, AcaoDoObturador::Gravar),
            Self::Solto if pode_foto => (Self::Apertado { desde: agora }, AcaoDoObturador::Nada),
            Self::Solto => (self, AcaoDoObturador::Nada),
        }
    }

    /// A volta do relógio com o botão apertado: segurou o bastante, grava (com a permissão).
    pub fn segurando(self, pode_video: bool, agora: f64) -> (Self, AcaoDoObturador) {
        match self {
            Self::Apertado { desde } if pode_video && agora - desde >= SEGURAR_PARA_GRAVAR => {
                (Self::Gravando { travada: false }, AcaoDoObturador::Gravar)
            }
            _ => (self, AcaoDoObturador::Nada),
        }
    }

    /// Soltou o botão: o clique curto tira a foto; gravando sem travar, para.
    pub fn soltar(self) -> (Self, AcaoDoObturador) {
        match self {
            Self::Apertado { .. } => (Self::Solto, AcaoDoObturador::Fotografar),
            Self::Gravando { travada: false } => (Self::Solto, AcaoDoObturador::Parar),
            _ => (self, AcaoDoObturador::Nada),
        }
    }

    /// Saiu do botão apertado: antes de gravar, desiste da foto; gravando, trava.
    pub fn sair(self) -> Self {
        match self {
            Self::Apertado { .. } => Self::Solto,
            Self::Gravando { .. } => Self::Gravando { travada: true },
            Self::Solto => self,
        }
    }

    /// O clique do teclado (o Espaço, o Enter): a foto; sem a permissão de foto, liga e desliga a
    /// gravação; gravando, para.
    pub fn clicar_pelo_teclado(self, pode_foto: bool, pode_video: bool) -> (Self, AcaoDoObturador) {
        match self {
            Self::Gravando { .. } => (Self::Solto, AcaoDoObturador::Parar),
            Self::Apertado { .. } => (self, AcaoDoObturador::Nada),
            Self::Solto if pode_foto => (self, AcaoDoObturador::Fotografar),
            Self::Solto if pode_video => (Self::Gravando { travada: true }, AcaoDoObturador::Gravar),
            Self::Solto => (self, AcaoDoObturador::Nada),
        }
    }

    pub fn gravando(self) -> bool {
        matches!(self, Self::Gravando { .. })
    }
}

/// A dica embaixo do botão (e a do botão; W `dica` do `CameraModal.vue`), já traduzida (cada texto
/// no seu `tr`, para o catálogo os achar).
pub fn dica_do_obturador(obturador: Obturador, pode_foto: bool, pode_video: bool) -> String {
    let gravando = obturador.gravando();
    if obturador == (Obturador::Gravando { travada: true }) && pode_foto {
        return aylis::tr("Gravação travada: clique para parar");
    }
    match (pode_foto, pode_video) {
        (true, true) if gravando => aylis::tr("Solte para parar ou arraste para fora para travar"),
        (true, true) => aylis::tr("Clique para tirar uma foto, segure para gravar um vídeo"),
        (false, true) if gravando => aylis::tr("Clique para parar"),
        (false, true) => aylis::tr("Clique para gravar um vídeo"),
        _ => aylis::tr("Clique para tirar uma foto"),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_foto_e_o_quadro_tem_o_nome_do_web_com_o_instante() {
        assert_eq!(nome_da_foto(1_763_200_000_123), "foto-1763200000123.jpg");
        assert_eq!(nome_do_quadro(1_763_200_000_123), "quadro-1763200000123.png");
    }

    #[test]
    fn trocar_de_camera_anda_em_roda() {
        assert_eq!(proxima_camera(0, 3), 1);
        assert_eq!(proxima_camera(2, 3), 0);
        assert_eq!(proxima_camera(0, 1), 0);
        assert_eq!(proxima_camera(5, 0), 0);
    }

    #[test]
    fn a_camera_so_aparece_com_a_permissao_e_uma_camera() {
        assert!(mostra_a_camera(true, false, 1));
        assert!(mostra_a_camera(false, true, 1), "só o vídeo também");
        assert!(!mostra_a_camera(false, false, 2));
        assert!(!mostra_a_camera(true, true, 0));
    }

    #[test]
    fn o_video_tem_o_nome_do_web_em_mp4() {
        assert_eq!(nome_do_video(1_763_200_000_123), "video-1763200000123.mp4");
    }

    #[test]
    fn o_clique_curto_fotografa_e_segurar_grava_ate_soltar() {
        use AcaoDoObturador::*;
        let (o, a) = Obturador::Solto.apertar(true, true, 10.0);
        assert_eq!((o, a), (Obturador::Apertado { desde: 10.0 }, Nada));
        assert_eq!(o.segurando(true, 10.2), (o, Nada), "antes dos 300 ms");
        assert_eq!(o.soltar(), (Obturador::Solto, Fotografar));
        let (gravando, a) = o.segurando(true, 10.3);
        assert_eq!((gravando, a), (Obturador::Gravando { travada: false }, Gravar));
        assert_eq!(gravando.soltar(), (Obturador::Solto, Parar));
        // Sem a permissão de vídeo, segurar não grava: soltar tira a foto.
        assert_eq!(o.segurando(false, 99.0), (o, Nada));
    }

    #[test]
    fn arrastar_para_fora_trava_e_o_proximo_clique_para() {
        use AcaoDoObturador::*;
        let gravando = Obturador::Gravando { travada: false };
        let travada = gravando.sair();
        assert_eq!(travada, Obturador::Gravando { travada: true });
        assert_eq!(travada.soltar(), (travada, Nada), "soltar não para");
        assert_eq!(travada.apertar(true, true, 0.0), (Obturador::Solto, Parar));
        // Antes de gravar, sair desiste da foto.
        assert_eq!(Obturador::Apertado { desde: 0.0 }.sair(), Obturador::Solto);
        assert_eq!(Obturador::Solto.sair().soltar(), (Obturador::Solto, Nada));
    }

    #[test]
    fn so_com_o_video_o_clique_liga_e_desliga_a_gravacao() {
        use AcaoDoObturador::*;
        let (o, a) = Obturador::Solto.apertar(false, true, 0.0);
        assert_eq!((o, a), (Obturador::Gravando { travada: true }, Gravar));
        assert_eq!(o.soltar().1, Nada);
        assert_eq!(o.apertar(false, true, 1.0), (Obturador::Solto, Parar));
        assert_eq!(Obturador::Solto.clicar_pelo_teclado(false, true).1, Gravar);
        assert_eq!(Obturador::Solto.clicar_pelo_teclado(true, true).1, Fotografar);
        assert_eq!(o.clicar_pelo_teclado(true, true), (Obturador::Solto, Parar));
    }

    #[test]
    fn a_dica_e_a_do_web() {
        let solto = Obturador::Solto;
        let gravando = Obturador::Gravando { travada: false };
        let travada = Obturador::Gravando { travada: true };
        assert_eq!(dica_do_obturador(solto, true, false), "Clique para tirar uma foto");
        assert_eq!(
            dica_do_obturador(solto, true, true),
            "Clique para tirar uma foto, segure para gravar um vídeo"
        );
        assert_eq!(
            dica_do_obturador(gravando, true, true),
            "Solte para parar ou arraste para fora para travar"
        );
        assert_eq!(
            dica_do_obturador(travada, true, true),
            "Gravação travada: clique para parar"
        );
        assert_eq!(dica_do_obturador(solto, false, true), "Clique para gravar um vídeo");
        assert_eq!(dica_do_obturador(travada, false, true), "Clique para parar");
    }

    #[test]
    fn sem_o_main_o_app_nao_tem_camera() {
        let mut app = crate::app().expect("o app abre");
        let config = config(&mut app.ui);
        assert!(config.camera.cameras().is_empty());
        let qualquer = app.ui.find_path("frmPrincipal").expect("o form principal");
        assert!(config.camera.fotografar(&app.ui, qualquer, Path::new("x.png")).is_err());
        // Dentro do cache dos anexos: o "Limpar cache" e o tempo levam as fotos.
        assert!(config.pasta.ends_with("camera"));
        if let Some(cache) = conversa_dados::caminho_padrao_do_cache() {
            assert_eq!(config.pasta.parent(), Some(cache.as_path()));
        }
    }
}
