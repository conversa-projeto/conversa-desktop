//! As permissões do Windows (TODO 8.9, FC-806, CFG-04, NOT-06; doc 03 §7.9): o acesso ao
//! microfone e à câmera (a Privacidade do Windows) e as notificações do Conversa, só lidos (o app
//! nunca muda configuração do Windows: o botão abre a página dele, `ms-settings:`).
//!
//! - **O microfone e a câmera**: as três chaves do `CapabilityAccessManager\ConsentStore` (a
//!   cascata do [`ConsentimentoDoAparelho`]): a do computador (`HKEY_LOCAL_MACHINE`), a dos apps e
//!   a dos apps da área de trabalho (`NonPackaged`), as duas do usuário. Era o "a conferir" da
//!   linha do TODO: o Conversa é um app de área de trabalho, e vale a terceira, depois das outras
//!   duas.
//! - **As notificações**: o `ToastEnabled` do usuário (`PushNotifications`; 0 = desligadas no
//!   Windows), o `Enabled` do Conversa (`Notifications\Settings\<AppUserModelID>`; 0 = desligadas
//!   para o app) e, sem nada disso, o ajuste do `ToastNotifier` (o WinRT, que também sabe da
//!   política da empresa).
//!
//! Atrás do *trait* [`LeitorDasPermissoes`]: o app usa o [`do_sistema`]; os testes do app, um
//! falso (o `PermissoesFalsas` do `conversa-testes`), e os daqui, um registro na memória
//! ([`RegistroDasPermissoes`]). **Nenhum teste lê nem muda** a configuração de quem roda.

use conversa_modelo::permissoes_do_windows::{
    AcessoAoAparelho, AcessoAsNotificacoes, ConsentimentoDoAparelho, PermissoesDoWindows,
};

use crate::chaves_do_usuario::ErroDasChaves;

/// Lê as permissões de agora (no registro: alguns microssegundos; quem chama pode estar fora da
/// thread da tela, como o app faz).
pub trait LeitorDasPermissoes: Send + Sync {
    fn ler(&self) -> PermissoesDoWindows;
}

/// A raiz de uma chave.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Raiz {
    /// `HKEY_LOCAL_MACHINE` (só leitura).
    Computador,
    /// `HKEY_CURRENT_USER`.
    Usuario,
}

/// O que o leitor pergunta ao Windows (o registro e o `ToastNotifier`).
pub trait RegistroDasPermissoes: Send + Sync {
    /// O texto do valor (`None`: a chave ou o valor não existe).
    fn texto(&self, raiz: Raiz, chave: &str, nome: &str) -> Result<Option<String>, ErroDasChaves>;
    /// O número (DWORD) do valor (`None`: não existe).
    fn numero(&self, raiz: Raiz, chave: &str, nome: &str) -> Result<Option<u32>, ErroDasChaves>;
    /// O ajuste do `ToastNotifier` do app `aumid` (`None`: não deu para perguntar).
    fn ajuste_do_toast(&self, aumid: &str) -> Option<AcessoAsNotificacoes>;
}

/// A pasta do consentimento de cada aparelho (no computador e no usuário).
pub const CONSENTIMENTO: &str = r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore";
/// O aparelho do microfone e o da câmera no `ConsentStore`.
pub const MICROFONE: &str = "microphone";
pub const CAMERA: &str = "webcam";
/// A subchave dos apps da área de trabalho.
pub const AREA_DE_TRABALHO: &str = "NonPackaged";
/// O valor `Allow`/`Deny`.
pub const VALOR: &str = "Value";
/// As notificações do Windows todo.
pub const NOTIFICACOES: &str = r"Software\Microsoft\Windows\CurrentVersion\PushNotifications";
pub const TOAST_LIGADO: &str = "ToastEnabled";
/// As notificações de cada app, pelo AppUserModelID.
pub const NOTIFICACOES_DO_APP: &str = r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings";
pub const APP_LIGADO: &str = "Enabled";

/// O leitor pelo registro do Windows (o de verdade, ou o da memória nos testes), para o app `aumid`.
pub struct PermissoesPeloRegistro<R> {
    registro: R,
    aumid: String,
}

impl<R: RegistroDasPermissoes> PermissoesPeloRegistro<R> {
    pub fn novo(registro: R, aumid: &str) -> Self {
        Self {
            registro,
            aumid: aumid.to_owned(),
        }
    }

    fn consentimento(&self, aparelho: &str) -> Result<ConsentimentoDoAparelho, ErroDasChaves> {
        let chave = format!(r"{CONSENTIMENTO}\{aparelho}");
        let area = format!(r"{chave}\{AREA_DE_TRABALHO}");
        Ok(ConsentimentoDoAparelho {
            computador: self.registro.texto(Raiz::Computador, &chave, VALOR)?,
            apps: self.registro.texto(Raiz::Usuario, &chave, VALOR)?,
            area_de_trabalho: self.registro.texto(Raiz::Usuario, &area, VALOR)?,
        })
    }

    fn aparelho(&self, aparelho: &str) -> AcessoAoAparelho {
        match self.consentimento(aparelho) {
            Ok(consentimento) => consentimento.acesso(),
            Err(erro) => {
                tracing::info!(%erro, aparelho, "a permissão do aparelho não foi lida");
                AcessoAoAparelho::NaoConferido
            }
        }
    }

    fn notificacoes(&self) -> AcessoAsNotificacoes {
        let desligado = |chave: &str, nome: &str| {
            self.registro
                .numero(Raiz::Usuario, chave, nome)
                .map(|valor| valor == Some(0))
        };
        match desligado(NOTIFICACOES, TOAST_LIGADO) {
            Ok(true) => return AcessoAsNotificacoes::DesligadasNoWindows,
            Ok(false) => {}
            Err(erro) => {
                tracing::info!(%erro, "as notificações do Windows não foram lidas");
                return AcessoAsNotificacoes::NaoConferidas;
            }
        }
        let do_app = format!(r"{NOTIFICACOES_DO_APP}\{}", self.aumid);
        match desligado(&do_app, APP_LIGADO) {
            Ok(true) => return AcessoAsNotificacoes::DesligadasParaOApp,
            Ok(false) => {}
            Err(erro) => {
                tracing::info!(%erro, "as notificações do Conversa não foram lidas");
                return AcessoAsNotificacoes::NaoConferidas;
            }
        }
        // O registro não desliga: o `ToastNotifier` ainda pode (a política da empresa).
        match self.registro.ajuste_do_toast(&self.aumid) {
            Some(ajuste) => ajuste,
            None => AcessoAsNotificacoes::Permitidas,
        }
    }
}

impl<R: RegistroDasPermissoes> LeitorDasPermissoes for PermissoesPeloRegistro<R> {
    fn ler(&self) -> PermissoesDoWindows {
        PermissoesDoWindows {
            microfone: self.aparelho(MICROFONE),
            camera: self.aparelho(CAMERA),
            notificacoes: self.notificacoes(),
        }
    }
}

/// O leitor deste computador, para o app `aumid` (nos outros sistemas, `None`: o app não confere).
pub fn do_sistema(aumid: &str) -> Option<std::sync::Arc<dyn LeitorDasPermissoes>> {
    #[cfg(windows)]
    {
        Some(std::sync::Arc::new(PermissoesPeloRegistro::novo(
            windows_impl::RegistroDoWindows,
            aumid,
        )))
    }
    #[cfg(not(windows))]
    {
        let _ = aumid;
        None
    }
}

#[cfg(windows)]
mod windows_impl {
    use conversa_modelo::permissoes_do_windows::AcessoAsNotificacoes;
    use windows::UI::Notifications::{NotificationSetting, ToastNotificationManager};
    use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, WIN32_ERROR};
    use windows::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, REG_ROUTINE_FLAGS, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegGetValueW,
    };
    use windows::core::HSTRING;

    use super::{ErroDasChaves, Raiz, RegistroDasPermissoes};

    /// O maior texto lido (em `u16`): os valores daqui são `Allow`/`Deny`.
    const MAXIMO: usize = 64;

    fn erro(acao: &'static str, codigo: WIN32_ERROR) -> ErroDasChaves {
        ErroDasChaves {
            acao,
            codigo: codigo.to_hresult().0,
        }
    }

    fn raiz(raiz: Raiz) -> HKEY {
        match raiz {
            Raiz::Computador => HKEY_LOCAL_MACHINE,
            Raiz::Usuario => HKEY_CURRENT_USER,
        }
    }

    /// O registro deste computador, só lido, e o `ToastNotifier`.
    pub(super) struct RegistroDoWindows;

    impl RegistroDoWindows {
        /// Lê o valor no `destino` (`bytes` é o tamanho dele): `false` se não existe.
        fn ler(
            raiz_: Raiz,
            chave: &str,
            nome: &str,
            tipo: REG_ROUTINE_FLAGS,
            destino: *mut core::ffi::c_void,
            bytes: &mut u32,
        ) -> Result<bool, ErroDasChaves> {
            let (chave, nome) = (HSTRING::from(chave), HSTRING::from(nome));
            // SAFETY: o destino tem `bytes` bytes (o Windows não passa dele); os nomes valem até o
            // fim da chamada. Só leitura.
            let lido = unsafe { RegGetValueW(raiz(raiz_), &chave, &nome, tipo, None, Some(destino), Some(bytes)) };
            if lido == ERROR_FILE_NOT_FOUND {
                return Ok(false);
            }
            if lido != ERROR_SUCCESS {
                return Err(erro("ler uma permissão", lido));
            }
            Ok(true)
        }
    }

    impl RegistroDasPermissoes for RegistroDoWindows {
        fn texto(&self, raiz: Raiz, chave: &str, nome: &str) -> Result<Option<String>, ErroDasChaves> {
            let mut texto = [0u16; MAXIMO];
            let mut bytes = (MAXIMO * 2) as u32;
            if !Self::ler(raiz, chave, nome, RRF_RT_REG_SZ, texto.as_mut_ptr().cast(), &mut bytes)? {
                return Ok(None);
            }
            let usados = (bytes as usize / 2).min(MAXIMO);
            let mut fim = usados;
            while fim > 0 && texto[fim - 1] == 0 {
                fim -= 1;
            }
            Ok(Some(String::from_utf16_lossy(&texto[..fim])))
        }

        fn numero(&self, raiz: Raiz, chave: &str, nome: &str) -> Result<Option<u32>, ErroDasChaves> {
            let mut valor = 0u32;
            let mut bytes = std::mem::size_of::<u32>() as u32;
            let existe = Self::ler(raiz, chave, nome, RRF_RT_REG_DWORD, (&raw mut valor).cast(), &mut bytes)?;
            Ok(existe.then_some(valor))
        }

        fn ajuste_do_toast(&self, aumid: &str) -> Option<AcessoAsNotificacoes> {
            let notificador = ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(aumid)).ok()?;
            let ajuste = notificador.Setting().ok()?;
            Some(match ajuste {
                NotificationSetting::Enabled => AcessoAsNotificacoes::Permitidas,
                NotificationSetting::DisabledForApplication => AcessoAsNotificacoes::DesligadasParaOApp,
                NotificationSetting::DisabledForUser => AcessoAsNotificacoes::DesligadasNoWindows,
                NotificationSetting::DisabledByGroupPolicy => AcessoAsNotificacoes::PelaPolitica,
                // O `DisabledByManifest` (o app da Loja sem toasts) e os que vierem: não conferido.
                _ => AcessoAsNotificacoes::NaoConferidas,
            })
        }
    }

    #[cfg(test)]
    mod testes {
        use super::*;

        /// Só lê: o valor que não existe é `None`, e ler o deste computador não cai.
        #[test]
        fn ler_o_que_nao_existe_e_nada() {
            let r = RegistroDoWindows;
            let chave = r"Software\Conversa.Teste.Chave.Que.Nao.Existe.7f3a";
            assert_eq!(r.texto(Raiz::Usuario, chave, "Value"), Ok(None));
            assert_eq!(r.numero(Raiz::Computador, chave, "Value"), Ok(None));
        }
    }
}

#[cfg(test)]
mod testes {
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    use conversa_modelo::permissoes_do_windows::{AcessoAoAparelho as A, AcessoAsNotificacoes as N};

    use super::*;

    /// O registro na memória: (raiz, chave sem caixa, nome sem caixa) → texto ou número.
    #[derive(Default)]
    struct RegistroFalso {
        textos: Mutex<BTreeMap<(bool, String, String), String>>,
        numeros: Mutex<BTreeMap<(bool, String, String), u32>>,
        recusar: Mutex<bool>,
        toast: Mutex<Option<N>>,
    }

    fn chave(raiz: Raiz, chave: &str, nome: &str) -> (bool, String, String) {
        (raiz == Raiz::Computador, chave.to_lowercase(), nome.to_lowercase())
    }

    impl RegistroFalso {
        fn texto_em(&self, raiz: Raiz, c: &str, nome: &str, valor: &str) {
            self.textos
                .lock()
                .expect("trava")
                .insert(chave(raiz, c, nome), valor.into());
        }
        fn numero_em(&self, raiz: Raiz, c: &str, nome: &str, valor: u32) {
            self.numeros.lock().expect("trava").insert(chave(raiz, c, nome), valor);
        }
        fn recusa(&self) -> Result<(), ErroDasChaves> {
            if *self.recusar.lock().expect("trava") {
                Err(ErroDasChaves {
                    acao: "ler uma permissão",
                    codigo: 5,
                })
            } else {
                Ok(())
            }
        }
    }

    impl RegistroDasPermissoes for &RegistroFalso {
        fn texto(&self, raiz: Raiz, c: &str, nome: &str) -> Result<Option<String>, ErroDasChaves> {
            self.recusa()?;
            Ok(self.textos.lock().expect("trava").get(&chave(raiz, c, nome)).cloned())
        }
        fn numero(&self, raiz: Raiz, c: &str, nome: &str) -> Result<Option<u32>, ErroDasChaves> {
            self.recusa()?;
            Ok(self.numeros.lock().expect("trava").get(&chave(raiz, c, nome)).copied())
        }
        fn ajuste_do_toast(&self, _aumid: &str) -> Option<N> {
            *self.toast.lock().expect("trava")
        }
    }

    const AUMID: &str = "Conversa.Desktop";

    fn microfone() -> String {
        format!(r"{CONSENTIMENTO}\{MICROFONE}")
    }

    #[test]
    fn sem_as_chaves_tudo_pode_e_cada_chave_negada_bloqueia_o_aparelho_dela() {
        let r = RegistroFalso::default();
        let leitor = PermissoesPeloRegistro::novo(&r, AUMID);
        assert_eq!(
            leitor.ler(),
            PermissoesDoWindows {
                microfone: A::Permitido,
                camera: A::Permitido,
                notificacoes: N::Permitidas,
            },
            "o Windows antigo, sem as chaves"
        );
        r.texto_em(Raiz::Usuario, &microfone(), VALOR, "Allow");
        r.texto_em(
            Raiz::Usuario,
            &format!(r"{}\{AREA_DE_TRABALHO}", microfone()),
            VALOR,
            "Deny",
        );
        assert_eq!(leitor.ler().microfone, A::BloqueadoParaAreaDeTrabalho);
        assert_eq!(leitor.ler().camera, A::Permitido, "a câmera é outra chave");
        r.texto_em(Raiz::Computador, &microfone(), VALOR, "Deny");
        assert_eq!(
            leitor.ler().microfone,
            A::BloqueadoNoComputador,
            "a do computador vem antes"
        );
        r.texto_em(Raiz::Usuario, &format!(r"{CONSENTIMENTO}\{CAMERA}"), VALOR, "Deny");
        assert_eq!(leitor.ler().camera, A::BloqueadoParaOsApps);
        *r.recusar.lock().expect("trava") = true;
        assert_eq!(
            leitor.ler(),
            PermissoesDoWindows::default(),
            "o registro que recusa: nada conferido"
        );
    }

    #[test]
    fn as_notificacoes_desligadas_no_windows_no_app_ou_pela_politica() {
        let r = RegistroFalso::default();
        let leitor = PermissoesPeloRegistro::novo(&r, AUMID);
        *r.toast.lock().expect("trava") = Some(N::PelaPolitica);
        assert_eq!(
            leitor.ler().notificacoes,
            N::PelaPolitica,
            "o registro não desliga: vale o WinRT"
        );
        r.numero_em(Raiz::Usuario, &format!(r"{NOTIFICACOES_DO_APP}\{AUMID}"), APP_LIGADO, 0);
        assert_eq!(leitor.ler().notificacoes, N::DesligadasParaOApp);
        r.numero_em(Raiz::Usuario, NOTIFICACOES, TOAST_LIGADO, 0);
        assert_eq!(
            leitor.ler().notificacoes,
            N::DesligadasNoWindows,
            "a do Windows vem antes"
        );
        r.numero_em(Raiz::Usuario, NOTIFICACOES, TOAST_LIGADO, 1);
        r.numero_em(Raiz::Usuario, &format!(r"{NOTIFICACOES_DO_APP}\{AUMID}"), APP_LIGADO, 1);
        *r.toast.lock().expect("trava") = None;
        assert_eq!(
            leitor.ler().notificacoes,
            N::Permitidas,
            "sem o WinRT, o registro basta"
        );
    }
}
