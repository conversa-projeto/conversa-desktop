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
//! - **Só foto** (IR-57): o `CameraView` do Aylis não grava vídeo; o "segure para gravar um vídeo"
//!   do web fica para quando gravar. O "Câmera" aparece com a permissão `imagem` (o web também
//!   aceita só a `video`) e alguma câmera ligada ao computador.
//! - **A foto** sai em JPEG de qualidade 92, `foto-<ms>.jpg`, como no web: o `CameraView` grava o
//!   quadro em PNG, e o [`conversa_midia::foto_em_jpeg`] converte, fora da thread da tela.
//!
//! O form é o `frmCamera` (`forms/camera/camera.json`); quem mexe nele é o [`ligacao`].

pub mod ligacao;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use aylis::prelude::*;
use conversa_dados::caminho_padrao_da_camera;
use conversa_midia::EXTENSAO_DA_FOTO;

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

/// A webcam do computador, pelo `CameraView` do Aylis (o Media Foundation no Windows).
pub struct CameraDoSistema;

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
    /// A webcam do computador, com as fotos no cache dos anexos (ou na pasta temporária, sem ele).
    pub fn do_sistema() -> Self {
        Self {
            camera: Arc::new(CameraDoSistema),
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

/// O "Câmera" do "+" aparece: com a permissão de imagem e alguma câmera ligada (W `camera:` do
/// `AnexoPopup.vue`, sem a `video` enquanto não há vídeo: IR-57).
pub fn mostra_a_camera(pode_fotografar: bool, cameras: usize) -> bool {
    pode_fotografar && cameras > 0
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
        assert!(mostra_a_camera(true, 1));
        assert!(!mostra_a_camera(false, 2));
        assert!(!mostra_a_camera(true, 0));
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
