//! As permissões do Windows (TODO 8.9, FC-806, CFG-04, NOT-06; doc 03 §7.9; W
//! `ProfileSettingsModal.vue`, a aba "Permissões do navegador"; K `feature/config`
//! `PermissoesTela.kt`): o acesso ao microfone e à câmera (a Privacidade do Windows) e as
//! notificações, como o app as vê agora.
//!
//! **O microfone e a câmera** têm três chaves em cascata no Windows 10 e 11 (o
//! `CapabilityAccessManager\ConsentStore\<aparelho>` do registro, com o valor `Value` em `Allow` ou
//! `Deny`):
//! 1. "Acesso ao microfone" do computador (no `HKEY_LOCAL_MACHINE`);
//! 2. "Permitir que os aplicativos acessem o microfone" (no `HKEY_CURRENT_USER`);
//! 3. "Permitir que aplicativos da área de trabalho acessem o microfone" (o `NonPackaged` do
//!    usuário), que é a do Conversa (um app de área de trabalho, não da Loja).
//!
//! A primeira `Deny` bloqueia; a que falta não bloqueia (o Windows antigo não tem as chaves, e o
//! acesso é livre). Quem lê o registro é o `conversa-sistema`; a regra fica aqui.
//!
//! **As notificações** são o ajuste do Windows para o Conversa (o `NotificationSetting` do
//! `ToastNotifier`): ligadas, desligadas para o app, desligadas no Windows todo, pela política da
//! empresa.

/// O valor de uma chave do `ConsentStore` que bloqueia.
pub const NEGADO: &str = "Deny";

/// O acesso a um aparelho (o microfone ou a câmera).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcessoAoAparelho {
    Permitido,
    /// "Acesso ao <aparelho>" do computador desligado (vale para todas as contas).
    BloqueadoNoComputador,
    /// "Permitir que os aplicativos acessem" desligado.
    BloqueadoParaOsApps,
    /// "Permitir que aplicativos da área de trabalho acessem" desligado.
    BloqueadoParaAreaDeTrabalho,
    /// Não deu para ler (outro sistema, o registro recusou).
    NaoConferido,
}

impl AcessoAoAparelho {
    /// Bloqueado por alguma das três chaves.
    pub fn bloqueado(self) -> bool {
        matches!(
            self,
            Self::BloqueadoNoComputador | Self::BloqueadoParaOsApps | Self::BloqueadoParaAreaDeTrabalho
        )
    }
}

/// As três chaves de um aparelho, como o registro tem (`None`: a chave ou o valor não existe).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConsentimentoDoAparelho {
    pub computador: Option<String>,
    pub apps: Option<String>,
    pub area_de_trabalho: Option<String>,
}

impl ConsentimentoDoAparelho {
    /// O acesso pela cascata: a primeira `Deny`, de cima para baixo, bloqueia.
    pub fn acesso(&self) -> AcessoAoAparelho {
        let nega = |valor: &Option<String>| valor.as_deref().is_some_and(|v| v.trim().eq_ignore_ascii_case(NEGADO));
        if nega(&self.computador) {
            AcessoAoAparelho::BloqueadoNoComputador
        } else if nega(&self.apps) {
            AcessoAoAparelho::BloqueadoParaOsApps
        } else if nega(&self.area_de_trabalho) {
            AcessoAoAparelho::BloqueadoParaAreaDeTrabalho
        } else {
            AcessoAoAparelho::Permitido
        }
    }
}

/// As notificações do Conversa no Windows (o `NotificationSetting`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcessoAsNotificacoes {
    Permitidas,
    /// Desligadas para o Conversa ("Notificações" › Conversa).
    DesligadasParaOApp,
    /// Desligadas no Windows todo (a chave "Notificações").
    DesligadasNoWindows,
    /// Pela política da empresa (o administrador do computador).
    PelaPolitica,
    NaoConferidas,
}

impl AcessoAsNotificacoes {
    /// O toast não aparece.
    pub fn bloqueadas(self) -> bool {
        matches!(
            self,
            Self::DesligadasParaOApp | Self::DesligadasNoWindows | Self::PelaPolitica
        )
    }
}

/// O que o app sabe das três permissões agora.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PermissoesDoWindows {
    pub microfone: AcessoAoAparelho,
    pub camera: AcessoAoAparelho,
    pub notificacoes: AcessoAsNotificacoes,
}

impl Default for PermissoesDoWindows {
    /// Antes de ler: nada conferido (e nada bloqueia).
    fn default() -> Self {
        Self {
            microfone: AcessoAoAparelho::NaoConferido,
            camera: AcessoAoAparelho::NaoConferido,
            notificacoes: AcessoAsNotificacoes::NaoConferidas,
        }
    }
}

/// O que pede uma permissão (o aviso no momento do uso).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Uso {
    /// Gravar um áudio (4.9).
    Gravar,
    /// Tirar uma foto (4.24).
    Fotografar,
    /// Uma chamada de voz.
    ChamarComAudio,
    /// Uma chamada de vídeo (o microfone e a câmera).
    ChamarComVideo,
    /// O toast de uma mensagem (5.3).
    Notificar,
}

/// A permissão bloqueada que um uso esbarra.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bloqueio {
    Microfone(AcessoAoAparelho),
    Camera(AcessoAoAparelho),
    Notificacoes(AcessoAsNotificacoes),
}

impl PermissoesDoWindows {
    /// O que bloqueia o `uso` agora (o microfone antes da câmera, na chamada de vídeo). `None`:
    /// pode (ou não conferido: o app tenta, e o erro é o de sempre).
    pub fn bloqueio(&self, uso: Uso) -> Option<Bloqueio> {
        let microfone = self
            .microfone
            .bloqueado()
            .then_some(Bloqueio::Microfone(self.microfone));
        let camera = self.camera.bloqueado().then_some(Bloqueio::Camera(self.camera));
        match uso {
            Uso::Gravar | Uso::ChamarComAudio => microfone,
            Uso::Fotografar => camera,
            Uso::ChamarComVideo => microfone.or(camera),
            Uso::Notificar => self
                .notificacoes
                .bloqueadas()
                .then_some(Bloqueio::Notificacoes(self.notificacoes)),
        }
    }
}

/// A página das Configurações do Windows de cada permissão (o `ms-settings:` que o botão abre).
pub mod paginas {
    pub const MICROFONE: &str = "ms-settings:privacy-microphone";
    pub const CAMERA: &str = "ms-settings:privacy-webcam";
    pub const NOTIFICACOES: &str = "ms-settings:notifications";
}

impl Bloqueio {
    /// A página do Windows que desbloqueia.
    pub fn pagina(self) -> &'static str {
        match self {
            Self::Microfone(_) => paginas::MICROFONE,
            Self::Camera(_) => paginas::CAMERA,
            Self::Notificacoes(_) => paginas::NOTIFICACOES,
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn consentimento(computador: Option<&str>, apps: Option<&str>, area: Option<&str>) -> ConsentimentoDoAparelho {
        ConsentimentoDoAparelho {
            computador: computador.map(String::from),
            apps: apps.map(String::from),
            area_de_trabalho: area.map(String::from),
        }
    }

    #[test]
    fn a_primeira_chave_negada_de_cima_para_baixo_bloqueia() {
        use AcessoAoAparelho as A;
        let casos = [
            (consentimento(None, None, None), A::Permitido),
            (consentimento(Some("Allow"), Some("Allow"), Some("Allow")), A::Permitido),
            (
                consentimento(Some("Deny"), Some("Deny"), Some("Deny")),
                A::BloqueadoNoComputador,
            ),
            (
                consentimento(Some("Allow"), Some("Deny"), Some("Deny")),
                A::BloqueadoParaOsApps,
            ),
            (
                consentimento(None, Some("Allow"), Some("deny ")),
                A::BloqueadoParaAreaDeTrabalho,
            ),
            (consentimento(Some("Prompt"), None, Some("Allow")), A::Permitido),
        ];
        for (c, esperado) in casos {
            assert_eq!(c.acesso(), esperado, "{c:?}");
        }
        assert!(A::BloqueadoParaAreaDeTrabalho.bloqueado());
        assert!(!A::NaoConferido.bloqueado() && !A::Permitido.bloqueado());
    }

    #[test]
    fn cada_uso_esbarra_na_permissao_dele() {
        let mut p = PermissoesDoWindows {
            microfone: AcessoAoAparelho::Permitido,
            camera: AcessoAoAparelho::BloqueadoParaOsApps,
            notificacoes: AcessoAsNotificacoes::Permitidas,
        };
        assert_eq!(p.bloqueio(Uso::Gravar), None);
        assert_eq!(p.bloqueio(Uso::ChamarComAudio), None);
        assert_eq!(
            p.bloqueio(Uso::ChamarComVideo),
            Some(Bloqueio::Camera(AcessoAoAparelho::BloqueadoParaOsApps))
        );
        assert_eq!(p.bloqueio(Uso::Fotografar).map(Bloqueio::pagina), Some(paginas::CAMERA));
        assert_eq!(p.bloqueio(Uso::Notificar), None);
        p.microfone = AcessoAoAparelho::BloqueadoNoComputador;
        p.notificacoes = AcessoAsNotificacoes::DesligadasParaOApp;
        assert_eq!(
            p.bloqueio(Uso::ChamarComVideo).map(Bloqueio::pagina),
            Some(paginas::MICROFONE),
            "o microfone antes da câmera"
        );
        assert_eq!(p.bloqueio(Uso::Gravar).map(Bloqueio::pagina), Some(paginas::MICROFONE));
        assert_eq!(
            p.bloqueio(Uso::Notificar).map(Bloqueio::pagina),
            Some(paginas::NOTIFICACOES)
        );
        assert_eq!(
            PermissoesDoWindows::default().bloqueio(Uso::ChamarComVideo),
            None,
            "sem ler, tenta"
        );
        assert!(!AcessoAsNotificacoes::NaoConferidas.bloqueadas());
        assert!(AcessoAsNotificacoes::PelaPolitica.bloqueadas());
    }
}
