//! O tema dos apps do Windows (TODO 8.13, FC-805, DSK-13; o contorno da IR-15): o "Seguir o
//! Windows" das Configurações lê o `AppsUseLightTheme` (o DWORD do `…\Themes\Personalize` do
//! usuário; 0 = os apps no escuro) e escuta o `WM_SETTINGCHANGE` com a área "ImmersiveColorSet",
//! que o Windows manda às janelas de cima quando a pessoa troca o modo dos apps.
//!
//! Atrás do *trait* [`TemaDoWindows`]: no app, o [`do_sistema`]; nos testes, o `TemaDoWindowsFalso`
//! do `conversa-testes`. **Nenhum teste lê nem escreve** o registro de quem roda: o teste daqui
//! manda o `WM_SETTINGCHANGE` só à janela da própria escuta.

use std::sync::Arc;

/// A chave do tema dos apps, relativa ao `HKEY_CURRENT_USER`.
pub const CHAVE_DO_TEMA: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
/// O valor: 1 com os apps no claro, 0 no escuro.
pub const NOME_DO_TEMA: &str = "AppsUseLightTheme";
/// A área do `WM_SETTINGCHANGE` que o Windows manda quando o modo claro/escuro muda.
pub const AREA_DO_TEMA: &str = "ImmersiveColorSet";

/// O aviso de que o tema dos apps mudou. Chega na thread da escuta: quem recebe repassa à tela.
pub type AvisoDoTema = Box<dyn Fn() + Send + Sync>;

/// A escuta das trocas: os avisos chegam enquanto ela vive, e cair (o `Drop`) a desliga.
pub trait EscutaDoTema: Send {}

/// O tema dos apps do Windows.
pub trait TemaDoWindows: Send + Sync {
    /// Os apps do Windows no escuro agora (`None`: sem o valor, como no Windows antigo).
    fn apps_no_escuro(&self) -> Option<bool>;

    /// Começa a escutar as trocas: o `aviso` a cada uma (o tema novo se lê pelo
    /// [`Self::apps_no_escuro`]). `None`: sem escuta (a janela não abriu, ou outro sistema).
    fn escutar(&self, aviso: AvisoDoTema) -> Option<Box<dyn EscutaDoTema>>;
}

/// O do Windows (nos outros sistemas, `None`: o app fica no claro do "Seguir o sistema").
pub fn do_sistema() -> Option<Arc<dyn TemaDoWindows>> {
    #[cfg(windows)]
    {
        Some(Arc::new(windows_impl::TemaDoSistema))
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// O `AppsUseLightTheme` lido → os apps no escuro (o 0; qualquer outro valor é o claro).
pub fn escuro_do_valor(valor: u32) -> bool {
    valor == 0
}

/// A área de um `WM_SETTINGCHANGE` é a da troca do tema (as outras, como a "Policy" e a
/// "intl", não mexem no tema).
pub fn e_a_troca_do_tema(area: &str) -> bool {
    area == AREA_DO_TEMA
}

/// A escuta não abriu (o que se fazia e o código do erro).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErroDaEscuta {
    pub acao: &'static str,
    pub codigo: i32,
}

impl std::fmt::Display for ErroDaEscuta {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "a escuta do tema do Windows não abriu: {} (0x{:08X})",
            self.acao, self.codigo
        )
    }
}

impl std::error::Error for ErroDaEscuta {}

#[cfg(windows)]
pub use windows_impl::EscutaDoWindows;

#[cfg(windows)]
mod windows_impl {
    use std::ffi::c_void;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::sync::mpsc;
    use std::thread::JoinHandle;

    use windows::Win32::Foundation::{
        ERROR_CLASS_ALREADY_EXISTS, ERROR_SUCCESS, GetLastError, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM,
    };
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
    use windows::Win32::UI::WindowsAndMessaging::{
        CREATESTRUCTW, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GWLP_USERDATA, GetMessageW,
        GetWindowLongPtrW, MSG, PostMessageW, RegisterClassExW, SetWindowLongPtrW, TranslateMessage, WM_APP,
        WM_NCCREATE, WM_SETTINGCHANGE, WNDCLASSEXW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP,
    };
    use windows::core::{HSTRING, PCWSTR, w};

    use super::{
        AvisoDoTema, CHAVE_DO_TEMA, ErroDaEscuta, EscutaDoTema, NOME_DO_TEMA, TemaDoWindows, e_a_troca_do_tema,
        escuro_do_valor,
    };

    /// A classe da janela da escuta (uma por processo).
    const CLASSE: PCWSTR = w!("Conversa.TemaDoWindows");
    /// O fim: a thread destrói a janela e sai.
    const WM_DESLIGAR: u32 = WM_APP + 1;

    /// O tema do usuário deste computador.
    pub(super) struct TemaDoSistema;

    impl TemaDoWindows for TemaDoSistema {
        fn apps_no_escuro(&self) -> Option<bool> {
            let (chave, nome) = (HSTRING::from(CHAVE_DO_TEMA), HSTRING::from(NOME_DO_TEMA));
            let mut valor = 0u32;
            let mut bytes = std::mem::size_of::<u32>() as u32;
            // SAFETY: o destino é um `u32` com o tamanho dado (o Windows não passa dele); os nomes
            // valem até o fim da chamada. Só leitura.
            let lido = unsafe {
                RegGetValueW(
                    HKEY_CURRENT_USER,
                    &chave,
                    &nome,
                    RRF_RT_REG_DWORD,
                    None,
                    Some((&raw mut valor).cast()),
                    Some(&mut bytes),
                )
            };
            (lido == ERROR_SUCCESS).then(|| escuro_do_valor(valor))
        }

        fn escutar(&self, aviso: AvisoDoTema) -> Option<Box<dyn EscutaDoTema>> {
            match EscutaDoWindows::abrir(aviso) {
                Ok(escuta) => Some(Box::new(escuta)),
                Err(erro) => {
                    tracing::warn!(%erro, "o app não acompanha a troca do tema do Windows");
                    None
                }
            }
        }
    }

    /// A janela de cima invisível que recebe o `WM_SETTINGCHANGE`, numa thread própria. Cair (o
    /// `Drop`) destrói a janela e espera a thread.
    pub struct EscutaDoWindows {
        /// A janela (o `HWND` não é `Send`: fica o número).
        janela: isize,
        thread: Option<JoinHandle<()>>,
    }

    impl EscutaDoTema for EscutaDoWindows {}

    impl EscutaDoWindows {
        /// Abre a thread e a janela; volta quando a janela existe.
        pub fn abrir(aviso: AvisoDoTema) -> Result<Self, ErroDaEscuta> {
            let (pronto, espera) = mpsc::channel();
            let thread = std::thread::Builder::new()
                .name("conversa-tema".into())
                .spawn(move || rodar(aviso, &pronto))
                .map_err(|e| ErroDaEscuta {
                    acao: "abrir a thread",
                    codigo: e.raw_os_error().unwrap_or(0),
                })?;
            match espera.recv() {
                Ok(Ok(janela)) => Ok(Self {
                    janela,
                    thread: Some(thread),
                }),
                Ok(Err(erro)) => {
                    let _ = thread.join();
                    Err(erro)
                }
                // A thread caiu antes de responder.
                Err(_) => {
                    let _ = thread.join();
                    Err(ErroDaEscuta {
                        acao: "criar a janela",
                        codigo: 0,
                    })
                }
            }
        }

        /// A janela da escuta: o teste manda a ela o que o Windows mandaria.
        #[doc(hidden)]
        pub fn janela(&self) -> isize {
            self.janela
        }
    }

    impl Drop for EscutaDoWindows {
        fn drop(&mut self) {
            // SAFETY: a janela é da thread da escuta; se ela já saiu, a mensagem só se perde.
            let _ = unsafe {
                PostMessageW(
                    Some(HWND(self.janela as *mut c_void)),
                    WM_DESLIGAR,
                    WPARAM(0),
                    LPARAM(0),
                )
            };
            if let Some(thread) = self.thread.take() {
                let _ = thread.join();
            }
        }
    }

    /// A thread da escuta: a janela aponta para o aviso (que vive aqui, na pilha) até ser destruída.
    fn rodar(aviso: AvisoDoTema, pronto: &mpsc::Sender<Result<isize, ErroDaEscuta>>) {
        let ponteiro: *const AvisoDoTema = &raw const aviso;
        let janela = match criar_janela(ponteiro) {
            Ok(janela) => janela,
            Err(erro) => {
                let _ = pronto.send(Err(erro));
                return;
            }
        };
        tracing::debug!("a escuta do tema do Windows abriu");
        if pronto.send(Ok(janela.0 as isize)).is_ok() {
            let mut mensagem = MSG::default();
            loop {
                // SAFETY: a estrutura vale durante a chamada; as janelas desta thread.
                let resultado = unsafe { GetMessageW(&mut mensagem, None, 0, 0) };
                // 0: WM_QUIT; -1: erro.
                if resultado.0 <= 0 || mensagem.message == WM_DESLIGAR {
                    break;
                }
                // SAFETY: a mensagem acabou de chegar pelo `GetMessageW`.
                unsafe {
                    let _ = TranslateMessage(&mensagem);
                    DispatchMessageW(&mensagem);
                }
            }
        }
        // SAFETY: a janela é desta thread; o ponteiro sai dela antes de ela ser destruída (e antes
        // de o aviso cair, no fim desta função).
        unsafe {
            SetWindowLongPtrW(janela, GWLP_USERDATA, 0);
            let _ = DestroyWindow(janela);
        }
        tracing::debug!("a escuta do tema do Windows fechou");
    }

    fn criar_janela(aviso: *const AvisoDoTema) -> Result<HWND, ErroDaEscuta> {
        let erro = |acao, codigo| ErroDaEscuta { acao, codigo };
        // SAFETY: sem nome, devolve o módulo do próprio executável.
        let modulo =
            unsafe { GetModuleHandleW(PCWSTR::null()) }.map_err(|e| erro("ler o módulo do app", e.code().0))?;
        let instancia = HINSTANCE(modulo.0);
        let classe = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(procedimento),
            hInstance: instancia,
            lpszClassName: CLASSE,
            ..Default::default()
        };
        // SAFETY: a estrutura está completa e o nome da classe é constante; registrar de novo (a
        // escuta reaberta no mesmo processo) dá "já existe", que serve.
        if unsafe { RegisterClassExW(&classe) } == 0 {
            // SAFETY: lido logo depois do `RegisterClassExW`.
            let codigo = unsafe { GetLastError() };
            if codigo != ERROR_CLASS_ALREADY_EXISTS {
                return Err(erro("registrar a janela", codigo.to_hresult().0));
            }
        }
        // SAFETY: uma janela de cima invisível (nunca mostrada; fora da barra de tarefas): só as de
        // cima recebem o `WM_SETTINGCHANGE` do sistema (a de mensagens não). O ponteiro vale
        // enquanto a janela existir (ver o `rodar`).
        unsafe {
            CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                CLASSE,
                w!("Conversa: tema do Windows"),
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                Some(instancia),
                Some(aviso.cast::<c_void>()),
            )
        }
        .map_err(|e| erro("criar a janela", e.code().0))
    }

    /// Guarda o ponteiro do aviso ao nascer e avisa na troca do tema.
    unsafe extern "system" fn procedimento(janela: HWND, mensagem: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if mensagem == WM_NCCREATE {
            // SAFETY: no `WM_NCCREATE`, o `lparam` é o `CREATESTRUCTW` da criação.
            let criacao = unsafe { &*(lparam.0 as *const CREATESTRUCTW) };
            // SAFETY: a janela é esta, na thread dela.
            unsafe { SetWindowLongPtrW(janela, GWLP_USERDATA, criacao.lpCreateParams as isize) };
        }
        if mensagem == WM_SETTINGCHANGE && lparam.0 != 0 {
            // SAFETY: guardado no `WM_NCCREATE` e zerado antes de a janela ser destruída.
            let aviso = unsafe { GetWindowLongPtrW(janela, GWLP_USERDATA) } as *const AvisoDoTema;
            // SAFETY: no `WM_SETTINGCHANGE`, o `lparam` não nulo é o nome da área, terminado em nulo.
            let area = unsafe { PCWSTR(lparam.0 as *const u16).to_string() }.unwrap_or_default();
            if !aviso.is_null() && e_a_troca_do_tema(&area) {
                // Um pânico não pode atravessar a fronteira com o Windows (o processo cairia).
                // SAFETY: não nulo e vivo (ver o `rodar`).
                let _ = catch_unwind(AssertUnwindSafe(|| (unsafe { &*aviso })()));
            }
        }
        // SAFETY: o resto segue o caminho normal (o `WM_SETTINGCHANGE` também).
        unsafe { DefWindowProcW(janela, mensagem, wparam, lparam) }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_zero_e_o_escuro_e_so_a_area_do_tema_avisa() {
        assert!(escuro_do_valor(0));
        assert!(!escuro_do_valor(1));
        assert!(!escuro_do_valor(7));
        assert!(e_a_troca_do_tema("ImmersiveColorSet"));
        for outra in ["Policy", "intl", "WindowsThemeElement", "immersivecolorset", ""] {
            assert!(!e_a_troca_do_tema(outra), "{outra}");
        }
    }
}
