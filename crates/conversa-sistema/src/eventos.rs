//! Os eventos do sistema (TODO 1.18, FC-116; o contorno da IR-18 do doc 09): suspender e
//! retomar, bloquear e desbloquear a sessão, a rede que cai e volta, os segundos sem entrada e se
//! o usuário pode ser interrompido.
//!
//! O núcleo recebe os eventos por canal ([`EventosDoSistema::assinar`], só as mudanças) e pergunta
//! o resto na hora em que precisa: nada de *polling* (o FMX olhava a cada 100 ms, #75).
//!
//! No Windows ([`EventosDoWindows`]), uma thread própria, com uma janela invisível, recebe:
//! - o `WM_POWERBROADCAST` (suspender e retomar; pedido também pelo
//!   `RegisterSuspendResumeNotification`);
//! - o `WM_WTSSESSION_CHANGE` (bloquear e desbloquear, só os desta sessão, pelo
//!   `WTSRegisterSessionNotification`);
//! - os avisos do `NotifyRouteChange2` e do `NotifyIpInterfaceChange`, que chegam numa thread do
//!   sistema e são repassados à janela: depois de 1 s sem outro, ela confere se há rota padrão numa
//!   interface ligada.
//!
//! Os segundos sem entrada vêm do `GetLastInputInfo`, e a atenção do
//! `SHQueryUserNotificationState`, quando alguém pergunta. A thread não é a da tela: a tela não
//! espera nada daqui, e nada daqui espera a tela.
//!
//! O que chega à janela pode vir de outro programa da sessão (qualquer um manda mensagem a uma
//! janela). O pior que um pedido forjado faz é uma reconexão a mais; o bloqueio de outra sessão é
//! ignorado.

use std::fmt;
use std::sync::Arc;
use std::time::{Duration, Instant};

use conversa_modelo::sistema::{Atencao, EventoDoSistema};
use tokio::sync::broadcast;

/// Quantos eventos esperam por um assinante lento antes de ele perder os mais velhos.
pub const CAPACIDADE: usize = 32;

/// Uma segunda retomada sem suspensão no meio só conta depois disto: o Windows avisa a retomada
/// duas vezes (a automática e, com o usuário mexendo, a "do usuário").
const RETOMADA_REPETIDA: Duration = Duration::from_secs(60);

/// O que o sistema operacional conta ao núcleo.
pub trait EventosDoSistema: Send + Sync {
    /// Os eventos daqui em diante: só as mudanças, na ordem.
    fn assinar(&self) -> broadcast::Receiver<EventoDoSistema>;

    /// Há quantos segundos não chega teclado nem mouse nesta sessão (`None`: o sistema não diz).
    fn segundos_sem_entrada(&self) -> Option<u64>;

    /// Se o usuário pode ser interrompido agora.
    fn atencao(&self) -> Atencao;

    /// Se havia caminho para fora na última conferência (no começo, ou no último aviso de rede).
    fn tem_rede(&self) -> bool;
}

/// Os eventos não ligaram (o que se fazia e o código do erro).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErroDosEventos {
    pub acao: &'static str,
    pub codigo: i32,
}

impl fmt::Display for ErroDosEventos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "o sistema recusou {} (0x{:08X})", self.acao, self.codigo)
    }
}

impl std::error::Error for ErroDosEventos {}

/// Liga os eventos deste computador: no Windows, [`EventosDoWindows`]; nos outros sistemas, ainda
/// nenhum (nunca avisam, e a atenção é sempre livre).
pub fn ligar() -> Result<Arc<dyn EventosDoSistema>, ErroDosEventos> {
    #[cfg(windows)]
    {
        EventosDoWindows::ligar().map(|eventos| Arc::new(eventos) as Arc<dyn EventosDoSistema>)
    }
    #[cfg(not(windows))]
    {
        Ok(Arc::new(SemEventos(broadcast::channel(CAPACIDADE).0)))
    }
}

#[cfg(not(windows))]
struct SemEventos(broadcast::Sender<EventoDoSistema>);

#[cfg(not(windows))]
impl EventosDoSistema for SemEventos {
    fn assinar(&self) -> broadcast::Receiver<EventoDoSistema> {
        self.0.subscribe()
    }

    fn segundos_sem_entrada(&self) -> Option<u64> {
        None
    }

    fn atencao(&self) -> Atencao {
        Atencao::Livre
    }

    fn tem_rede(&self) -> bool {
        true
    }
}

/// Só as mudanças: o bloqueio pode chegar repetido, e a retomada vem duas vezes.
#[derive(Debug, Default)]
struct Transicoes {
    suspenso: Option<bool>,
    ultima_retomada: Option<Instant>,
    bloqueada: Option<bool>,
    com_rede: Option<bool>,
}

impl Transicoes {
    fn energia(&mut self, suspendendo: bool, agora: Instant) -> Option<EventoDoSistema> {
        if suspendendo {
            if self.suspenso == Some(true) {
                return None;
            }
            self.suspenso = Some(true);
            return Some(EventoDoSistema::Suspendeu);
        }
        // Sem a suspensão antes (perdida, ou a segunda retomada do par), só depois de um tempo.
        let repetida = self.suspenso != Some(true)
            && self
                .ultima_retomada
                .is_some_and(|ultima| agora.saturating_duration_since(ultima) < RETOMADA_REPETIDA);
        self.suspenso = Some(false);
        if repetida {
            return None;
        }
        self.ultima_retomada = Some(agora);
        Some(EventoDoSistema::Retomou)
    }

    fn sessao(&mut self, bloqueada: bool) -> Option<EventoDoSistema> {
        if self.bloqueada == Some(bloqueada) {
            return None;
        }
        self.bloqueada = Some(bloqueada);
        Some(if bloqueada {
            EventoDoSistema::SessaoBloqueada
        } else {
            EventoDoSistema::SessaoDesbloqueada
        })
    }

    /// A primeira conferência só guarda: o começo não é uma mudança.
    fn rede(&mut self, tem: bool) -> Option<EventoDoSistema> {
        match self.com_rede.replace(tem) {
            Some(antes) if antes != tem => Some(if tem {
                EventoDoSistema::RedeVoltou
            } else {
                EventoDoSistema::RedeCaiu
            }),
            _ => None,
        }
    }

    fn tem_rede(&self) -> bool {
        self.com_rede.unwrap_or(true)
    }
}

/// A atenção pelo `QUERY_USER_NOTIFICATION_STATE` do Windows.
#[cfg_attr(not(windows), allow(dead_code))]
fn atencao_do_estado(estado: i32) -> Atencao {
    match estado {
        // QUNS_NOT_PRESENT: protetor de tela, sessão bloqueada, troca rápida de usuário.
        1 => Atencao::Ausente,
        // QUNS_BUSY, QUNS_RUNNING_D3D_FULL_SCREEN, QUNS_APP: alguém em tela cheia.
        2 | 3 | 7 => Atencao::TelaCheia,
        // QUNS_PRESENTATION_MODE.
        4 => Atencao::Apresentacao,
        // QUNS_QUIET_TIME.
        6 => Atencao::NaoPerturbe,
        // QUNS_ACCEPTS_NOTIFICATIONS (5) e o que vier de novo.
        _ => Atencao::Livre,
    }
}

#[cfg(windows)]
pub use windows_impl::{AvisosLigados, EventosDoWindows};

#[cfg(windows)]
mod windows_impl {
    use std::ffi::c_void;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::sync::{Arc, Mutex, MutexGuard, PoisonError, mpsc};
    use std::thread::JoinHandle;
    use std::time::Instant;

    use conversa_modelo::sistema::{Atencao, EventoDoSistema};
    use tokio::sync::broadcast;
    use windows::Win32::Foundation::{
        ERROR_CLASS_ALREADY_EXISTS, GetLastError, HANDLE, HINSTANCE, HWND, LPARAM, LRESULT, NO_ERROR, WPARAM,
    };
    use windows::Win32::NetworkManagement::IpHelper::{
        CancelMibChangeNotify2, FreeMibTable, GetIfEntry2, GetIpForwardTable2, IF_TYPE_SOFTWARE_LOOPBACK, MIB_IF_ROW2,
        MIB_IPFORWARD_ROW2, MIB_IPFORWARD_TABLE2, MIB_IPINTERFACE_ROW, MIB_NOTIFICATION_TYPE, NotifyIpInterfaceChange,
        NotifyRouteChange2,
    };
    use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;
    use windows::Win32::Networking::WinSock::AF_UNSPEC;
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::System::Power::{
        HPOWERNOTIFY, RegisterSuspendResumeNotification, UnregisterSuspendResumeNotification,
    };
    use windows::Win32::System::RemoteDesktop::{
        NOTIFY_FOR_THIS_SESSION, ProcessIdToSessionId, WTSRegisterSessionNotification, WTSUnRegisterSessionNotification,
    };
    use windows::Win32::System::SystemInformation::GetTickCount;
    use windows::Win32::System::Threading::GetCurrentProcessId;
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
    use windows::Win32::UI::Shell::SHQueryUserNotificationState;
    use windows::Win32::UI::WindowsAndMessaging::{
        CREATESTRUCTW, CreateWindowExW, DEVICE_NOTIFY_WINDOW_HANDLE, DefWindowProcW, DestroyWindow, DispatchMessageW,
        GWLP_USERDATA, GetMessageW, GetWindowLongPtrW, KillTimer, MSG, PBT_APMRESUMEAUTOMATIC, PBT_APMRESUMESUSPEND,
        PBT_APMSUSPEND, PostMessageW, RegisterClassExW, SetTimer, SetWindowLongPtrW, TranslateMessage, WM_APP,
        WM_NCCREATE, WM_POWERBROADCAST, WM_TIMER, WM_WTSSESSION_CHANGE, WNDCLASSEXW, WS_EX_NOACTIVATE,
        WS_EX_TOOLWINDOW, WS_POPUP, WTS_SESSION_LOCK, WTS_SESSION_UNLOCK,
    };
    use windows::core::{PCWSTR, w};

    use super::{CAPACIDADE, ErroDosEventos, EventosDoSistema, Transicoes, atencao_do_estado};

    /// A classe da janela dos eventos (uma por processo).
    const CLASSE: PCWSTR = w!("Conversa.EventosDoSistema");
    /// O aviso de rede, repassado à janela pela thread do sistema.
    const WM_REDE_MUDOU: u32 = WM_APP + 1;
    /// O fim: a thread desliga os avisos e sai.
    const WM_DESLIGAR: u32 = WM_APP + 2;
    /// O relógio da conferência da rede.
    const RELOGIO_DA_REDE: usize = 1;
    /// A rede muda em rajadas (várias rotas, o DHCP): a conferência sai depois disto sem outro aviso.
    const ESPERA_DA_REDE_MS: u32 = 1_000;

    /// O que a thread dos eventos e quem pergunta dividem.
    struct Compartilhado {
        eventos: broadcast::Sender<EventoDoSistema>,
        transicoes: Mutex<Transicoes>,
        /// A sessão do Windows deste processo: o bloqueio de outra é ignorado.
        sessao: u32,
        conferir_rede: fn() -> bool,
    }

    impl Compartilhado {
        fn transicoes(&self) -> MutexGuard<'_, Transicoes> {
            self.transicoes.lock().unwrap_or_else(PoisonError::into_inner)
        }

        fn emitir(&self, evento: Option<EventoDoSistema>) {
            if let Some(evento) = evento {
                // Sem ninguém ouvindo, o evento só se perde (o núcleo assina antes do Aylis abrir).
                let _ = self.eventos.send(evento);
            }
        }
    }

    /// O que o Windows aceitou avisar (cada um pode falhar sozinho: o app segue com os outros).
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct AvisosLigados {
        /// Bloquear e desbloquear (`WTSRegisterSessionNotification`).
        pub sessao: bool,
        /// Suspender e retomar (`RegisterSuspendResumeNotification`; o `WM_POWERBROADCAST` chega
        /// às janelas de cima de qualquer jeito).
        pub energia: bool,
        /// A rede (`NotifyRouteChange2` e `NotifyIpInterfaceChange`).
        pub rede: bool,
    }

    /// Os eventos do Windows, numa thread própria (`conversa-sistema`). Sair (o `Drop`) desliga os
    /// avisos e espera a thread terminar.
    pub struct EventosDoWindows {
        compartilhado: Arc<Compartilhado>,
        /// A janela dos avisos (o `HWND` não é `Send`: fica o número).
        janela: isize,
        avisos: AvisosLigados,
        thread: Option<JoinHandle<()>>,
    }

    impl EventosDoWindows {
        /// Abre a thread, a janela e os avisos, e confere a rede de agora. Volta quando tudo está
        /// pronto (alguns milissegundos).
        pub fn ligar() -> Result<Self, ErroDosEventos> {
            Self::ligar_com(tem_rota_para_fora)
        }

        /// Como o [`ligar`](Self::ligar), com outra conferência da rede (os testes).
        #[doc(hidden)]
        pub fn ligar_com(conferir_rede: fn() -> bool) -> Result<Self, ErroDosEventos> {
            let mut sessao = 0u32;
            // SAFETY: o número do próprio processo e um `u32` para a resposta.
            unsafe { ProcessIdToSessionId(GetCurrentProcessId(), &mut sessao) }.map_err(|e| ErroDosEventos {
                acao: "ler a sessão do processo",
                codigo: e.code().0,
            })?;
            let compartilhado = Arc::new(Compartilhado {
                eventos: broadcast::channel(CAPACIDADE).0,
                transicoes: Mutex::new(Transicoes::default()),
                sessao,
                conferir_rede,
            });
            let (pronto, espera) = mpsc::channel();
            let thread = std::thread::Builder::new()
                .name("conversa-sistema".into())
                .spawn({
                    let compartilhado = Arc::clone(&compartilhado);
                    move || rodar(&compartilhado, &pronto)
                })
                .map_err(|e| ErroDosEventos {
                    acao: "abrir a thread dos eventos",
                    codigo: e.raw_os_error().unwrap_or(0),
                })?;
            match espera.recv() {
                Ok(Ok((janela, avisos))) => Ok(Self {
                    compartilhado,
                    janela,
                    avisos,
                    thread: Some(thread),
                }),
                Ok(Err(erro)) => {
                    let _ = thread.join();
                    Err(erro)
                }
                // A thread caiu antes de responder.
                Err(_) => {
                    let _ = thread.join();
                    Err(ErroDosEventos {
                        acao: "abrir a janela dos eventos",
                        codigo: 0,
                    })
                }
            }
        }

        /// O que o Windows aceitou avisar.
        pub fn avisos(&self) -> AvisosLigados {
            self.avisos
        }

        /// A janela que recebe os avisos: os testes mandam a ela o que o Windows mandaria.
        #[doc(hidden)]
        pub fn janela(&self) -> isize {
            self.janela
        }

        /// Como se o Windows avisasse que a rede mudou (o mesmo caminho dos avisos de verdade).
        #[doc(hidden)]
        pub fn avisar_que_a_rede_mudou(&self) {
            avisar_rede(self.janela as *const c_void);
        }
    }

    impl EventosDoSistema for EventosDoWindows {
        fn assinar(&self) -> broadcast::Receiver<EventoDoSistema> {
            self.compartilhado.eventos.subscribe()
        }

        fn segundos_sem_entrada(&self) -> Option<u64> {
            let mut info = LASTINPUTINFO {
                cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
                dwTime: 0,
            };
            // SAFETY: a estrutura com o tamanho preenchido, válida durante a chamada.
            if !unsafe { GetLastInputInfo(&mut info) }.as_bool() {
                return None;
            }
            // SAFETY: sem parâmetros. O contador dá a volta a cada 49,7 dias: a diferença também.
            let agora = unsafe { GetTickCount() };
            Some(u64::from(agora.wrapping_sub(info.dwTime) / 1_000))
        }

        fn atencao(&self) -> Atencao {
            // SAFETY: sem parâmetros; só lê o estado do shell.
            match unsafe { SHQueryUserNotificationState() } {
                Ok(estado) => atencao_do_estado(estado.0),
                Err(_) => Atencao::Livre,
            }
        }

        fn tem_rede(&self) -> bool {
            self.compartilhado.transicoes().tem_rede()
        }
    }

    impl Drop for EventosDoWindows {
        fn drop(&mut self) {
            // SAFETY: a janela é desta thread de eventos; se ela já saiu, a mensagem só se perde.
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

    type Pronto = mpsc::Sender<Result<(isize, AvisosLigados), ErroDosEventos>>;

    /// A thread dos eventos: a janela, os avisos, a rede de agora e o laço de mensagens até o fim.
    fn rodar(compartilhado: &Arc<Compartilhado>, pronto: &Pronto) {
        let janela = match criar_janela(compartilhado) {
            Ok(janela) => janela,
            Err(erro) => {
                let _ = pronto.send(Err(erro));
                return;
            }
        };
        let ligados = Ligados::ligar(janela);
        let com_rede = (compartilhado.conferir_rede)();
        let _ = compartilhado.transicoes().rede(com_rede);
        let avisos = ligados.avisos();
        tracing::info!(
            sessao = avisos.sessao,
            energia = avisos.energia,
            rede = avisos.rede,
            com_rede,
            "eventos do sistema ligados"
        );
        if pronto.send(Ok((janela.0 as isize, avisos))).is_ok() {
            laco_de_mensagens();
        }
        ligados.desligar(janela);
        // SAFETY: a janela é desta thread; o ponteiro sai dela antes de ela ser destruída.
        unsafe {
            SetWindowLongPtrW(janela, GWLP_USERDATA, 0);
            let _ = DestroyWindow(janela);
        }
        tracing::debug!("eventos do sistema desligados");
    }

    fn laco_de_mensagens() {
        let mut mensagem = MSG::default();
        loop {
            // SAFETY: a estrutura vale durante a chamada; todas as janelas desta thread.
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

    fn criar_janela(compartilhado: &Arc<Compartilhado>) -> Result<HWND, ErroDosEventos> {
        let erro = |acao, codigo| ErroDosEventos { acao, codigo };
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
        // SAFETY: a estrutura está completa e o nome da classe é constante; registrar de novo (os
        // testes ligam mais de uma vez no mesmo processo) dá "já existe", que serve.
        if unsafe { RegisterClassExW(&classe) } == 0 {
            // SAFETY: lido logo depois do `RegisterClassExW`.
            let codigo = unsafe { GetLastError() };
            if codigo != ERROR_CLASS_ALREADY_EXISTS {
                return Err(erro("registrar a janela dos eventos", codigo.to_hresult().0));
            }
        }
        let ponteiro: *const Compartilhado = Arc::as_ptr(compartilhado);
        // SAFETY: uma janela de cima invisível (nunca mostrada; fora da barra de tarefas), da classe
        // acima: as de cima recebem o `WM_POWERBROADCAST` do sistema. O ponteiro vale enquanto a
        // janela existir: a thread guarda o `Arc` até destruí-la.
        unsafe {
            CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                CLASSE,
                w!("Conversa: eventos do sistema"),
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                Some(instancia),
                Some(ponteiro.cast::<c_void>()),
            )
        }
        .map_err(|e| erro("criar a janela dos eventos", e.code().0))
    }

    /// Os avisos pedidos ao Windows, para desligar no fim.
    struct Ligados {
        sessao: bool,
        energia: Option<HPOWERNOTIFY>,
        rotas: Option<HANDLE>,
        interfaces: Option<HANDLE>,
    }

    impl Ligados {
        fn ligar(janela: HWND) -> Self {
            // SAFETY: a janela é desta thread e vive até o `desligar`.
            let sessao = match unsafe { WTSRegisterSessionNotification(janela, NOTIFY_FOR_THIS_SESSION) } {
                Ok(()) => true,
                Err(e) => {
                    tracing::warn!(codigo = e.code().0, "o aviso de bloqueio da sessão não ligou");
                    false
                }
            };
            // SAFETY: idem; o handle volta no `desligar`.
            let energia =
                match unsafe { RegisterSuspendResumeNotification(HANDLE(janela.0), DEVICE_NOTIFY_WINDOW_HANDLE) } {
                    Ok(handle) => Some(handle),
                    Err(e) => {
                        tracing::warn!(codigo = e.code().0, "o aviso de suspensão não ligou");
                        None
                    }
                };
            // O contexto dos avisos de rede é só o número da janela (nenhum ponteiro para a memória
            // daqui): se ela já saiu, o `PostMessageW` falha e pronto.
            let contexto = janela.0 as *const c_void;
            let mut rotas = HANDLE::default();
            // SAFETY: a função de aviso é `extern "system"` e só repassa à janela; o handle volta
            // no `desligar`.
            let rotas = match unsafe { NotifyRouteChange2(AF_UNSPEC, Some(rota_mudou), contexto, false, &mut rotas) } {
                NO_ERROR => Some(rotas),
                codigo => {
                    tracing::warn!(codigo = codigo.0, "o aviso das rotas não ligou");
                    None
                }
            };
            let mut interfaces = HANDLE::default();
            // SAFETY: idem.
            let interfaces = match unsafe {
                NotifyIpInterfaceChange(AF_UNSPEC, Some(interface_mudou), Some(contexto), false, &mut interfaces)
            } {
                NO_ERROR => Some(interfaces),
                codigo => {
                    tracing::warn!(codigo = codigo.0, "o aviso das interfaces de rede não ligou");
                    None
                }
            };
            Self {
                sessao,
                energia,
                rotas,
                interfaces,
            }
        }

        fn avisos(&self) -> AvisosLigados {
            AvisosLigados {
                sessao: self.sessao,
                energia: self.energia.is_some(),
                rede: self.rotas.is_some() && self.interfaces.is_some(),
            }
        }

        fn desligar(self, janela: HWND) {
            // SAFETY: os handles são os que o `ligar` recebeu, desligados uma vez só; o
            // `CancelMibChangeNotify2` espera os avisos em andamento terminarem.
            unsafe {
                for handle in [self.rotas, self.interfaces].into_iter().flatten() {
                    let _ = CancelMibChangeNotify2(handle);
                }
                if let Some(handle) = self.energia {
                    let _ = UnregisterSuspendResumeNotification(handle);
                }
                if self.sessao {
                    let _ = WTSUnRegisterSessionNotification(janela);
                }
            }
        }
    }

    /// Repassa o aviso de rede à janela (de qualquer thread).
    fn avisar_rede(janela: *const c_void) {
        // SAFETY: só posta; uma janela que já não existe faz a chamada falhar, sem mais nada.
        let _ = unsafe { PostMessageW(Some(HWND(janela.cast_mut())), WM_REDE_MUDOU, WPARAM(0), LPARAM(0)) };
    }

    unsafe extern "system" fn rota_mudou(
        contexto: *const c_void,
        _rota: *const MIB_IPFORWARD_ROW2,
        _tipo: MIB_NOTIFICATION_TYPE,
    ) {
        avisar_rede(contexto);
    }

    unsafe extern "system" fn interface_mudou(
        contexto: *const c_void,
        _interface: *const MIB_IPINTERFACE_ROW,
        _tipo: MIB_NOTIFICATION_TYPE,
    ) {
        avisar_rede(contexto);
    }

    /// Há caminho para fora: uma rota padrão (`0.0.0.0/0` ou `::/0`) numa interface ligada que não
    /// é a de *loopback*. Sem conseguir ler, conta como com rede (não derruba nada à toa).
    fn tem_rota_para_fora() -> bool {
        let mut tabela: *mut MIB_IPFORWARD_TABLE2 = std::ptr::null_mut();
        // SAFETY: o Windows aloca a tabela e devolve o ponteiro; ela sai no `FreeMibTable` abaixo.
        if unsafe { GetIpForwardTable2(AF_UNSPEC, &mut tabela) } != NO_ERROR || tabela.is_null() {
            return true;
        }
        // SAFETY: a tabela tem `NumEntries` linhas seguidas a partir de `Table` (o vetor do C).
        let linhas = unsafe {
            std::slice::from_raw_parts(
                std::ptr::addr_of!((*tabela).Table).cast::<MIB_IPFORWARD_ROW2>(),
                (*tabela).NumEntries as usize,
            )
        };
        let tem = linhas.iter().any(|rota| {
            rota.DestinationPrefix.PrefixLength == 0 && !rota.Loopback && interface_ligada(rota.InterfaceIndex)
        });
        // SAFETY: a tabela do `GetIpForwardTable2`, liberada uma vez; `linhas` não é usada depois.
        unsafe { FreeMibTable(tabela.cast::<c_void>()) };
        tem
    }

    fn interface_ligada(indice: u32) -> bool {
        let mut linha = MIB_IF_ROW2 {
            InterfaceIndex: indice,
            ..Default::default()
        };
        // SAFETY: a linha com o índice preenchido (a LUID zerada: vale o índice).
        if unsafe { GetIfEntry2(&mut linha) } != NO_ERROR {
            return false;
        }
        linha.OperStatus == IfOperStatusUp && linha.Type != IF_TYPE_SOFTWARE_LOOPBACK
    }

    /// A janela dos eventos: guarda o ponteiro ao nascer e trata o que conhece.
    unsafe extern "system" fn procedimento(janela: HWND, mensagem: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if mensagem == WM_NCCREATE {
            // SAFETY: no `WM_NCCREATE`, o `lparam` é o `CREATESTRUCTW` da criação.
            let criacao = unsafe { &*(lparam.0 as *const CREATESTRUCTW) };
            // SAFETY: a janela é esta, na thread dela.
            unsafe { SetWindowLongPtrW(janela, GWLP_USERDATA, criacao.lpCreateParams as isize) };
        }
        // SAFETY: guardado no `WM_NCCREATE` e zerado antes de a janela ser destruída; o `Arc` da
        // thread o mantém vivo até lá.
        let compartilhado = unsafe { GetWindowLongPtrW(janela, GWLP_USERDATA) } as *const Compartilhado;
        if !compartilhado.is_null() {
            // Um pânico não pode atravessar a fronteira com o Windows (o processo cairia).
            let tratado = catch_unwind(AssertUnwindSafe(|| {
                // SAFETY: não nulo e vivo (acima).
                tratar(unsafe { &*compartilhado }, janela, mensagem, wparam, lparam)
            }));
            if let Ok(Some(resposta)) = tratado {
                return resposta;
            }
        }
        // SAFETY: o resto segue o caminho normal.
        unsafe { DefWindowProcW(janela, mensagem, wparam, lparam) }
    }

    fn tratar(c: &Compartilhado, janela: HWND, mensagem: u32, wparam: WPARAM, lparam: LPARAM) -> Option<LRESULT> {
        match mensagem {
            WM_POWERBROADCAST => {
                let codigo = wparam.0 as u32;
                let suspendendo = match codigo {
                    PBT_APMSUSPEND => true,
                    PBT_APMRESUMEAUTOMATIC | PBT_APMRESUMESUSPEND => false,
                    _ => return None,
                };
                tracing::debug!(codigo, "WM_POWERBROADCAST");
                let evento = c.transicoes().energia(suspendendo, Instant::now());
                c.emitir(evento);
                Some(LRESULT(1))
            }
            WM_WTSSESSION_CHANGE => {
                let codigo = wparam.0 as u32;
                let bloqueada = match codigo {
                    WTS_SESSION_LOCK => true,
                    WTS_SESSION_UNLOCK => false,
                    _ => return Some(LRESULT(0)),
                };
                if lparam.0 as u32 != c.sessao {
                    tracing::debug!(codigo, "WM_WTSSESSION_CHANGE de outra sessão: ignorado");
                    return Some(LRESULT(0));
                }
                tracing::debug!(codigo, "WM_WTSSESSION_CHANGE");
                let evento = c.transicoes().sessao(bloqueada);
                c.emitir(evento);
                Some(LRESULT(0))
            }
            WM_REDE_MUDOU => {
                // Recomeça a espera a cada aviso: a conferência sai depois da rajada.
                // SAFETY: o relógio é desta janela, nesta thread.
                unsafe { SetTimer(Some(janela), RELOGIO_DA_REDE, ESPERA_DA_REDE_MS, None) };
                Some(LRESULT(0))
            }
            WM_TIMER if wparam.0 == RELOGIO_DA_REDE => {
                // SAFETY: idem.
                let _ = unsafe { KillTimer(Some(janela), RELOGIO_DA_REDE) };
                let com_rede = (c.conferir_rede)();
                tracing::debug!(com_rede, "a rede mudou");
                let evento = c.transicoes().rede(com_rede);
                c.emitir(evento);
                Some(LRESULT(0))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn suspender_e_retomar_so_as_mudancas() {
        let mut t = Transicoes::default();
        let inicio = Instant::now();
        assert_eq!(t.energia(true, inicio), Some(EventoDoSistema::Suspendeu));
        assert_eq!(t.energia(true, inicio), None, "a suspensão repetida");
        // A automática e a do usuário: uma retomada só.
        assert_eq!(t.energia(false, inicio), Some(EventoDoSistema::Retomou));
        assert_eq!(t.energia(false, inicio + Duration::from_secs(2)), None);
        // Outra volta: suspendeu e retomou de novo, mesmo logo depois.
        assert_eq!(
            t.energia(true, inicio + Duration::from_secs(3)),
            Some(EventoDoSistema::Suspendeu)
        );
        assert_eq!(
            t.energia(false, inicio + Duration::from_secs(4)),
            Some(EventoDoSistema::Retomou)
        );
    }

    #[test]
    fn retomar_sem_a_suspensao_conta_uma_vez_e_de_novo_so_depois_de_um_tempo() {
        let mut t = Transicoes::default();
        let inicio = Instant::now();
        // A suspensão se perdeu (o app ainda abrindo): a retomada vale.
        assert_eq!(t.energia(false, inicio), Some(EventoDoSistema::Retomou));
        assert_eq!(t.energia(false, inicio + Duration::from_secs(30)), None);
        assert_eq!(
            t.energia(false, inicio + RETOMADA_REPETIDA + Duration::from_secs(1)),
            Some(EventoDoSistema::Retomou),
            "outra suspensão perdida, bem depois"
        );
    }

    #[test]
    fn bloquear_e_desbloquear_so_as_mudancas() {
        let mut t = Transicoes::default();
        assert_eq!(t.sessao(true), Some(EventoDoSistema::SessaoBloqueada));
        assert_eq!(t.sessao(true), None);
        assert_eq!(t.sessao(false), Some(EventoDoSistema::SessaoDesbloqueada));
        assert_eq!(t.sessao(false), None);
        // Sem o bloqueio antes (o app abriu com a sessão bloqueada): o desbloqueio vale.
        assert_eq!(
            Transicoes::default().sessao(false),
            Some(EventoDoSistema::SessaoDesbloqueada)
        );
    }

    #[test]
    fn a_rede_so_avisa_a_mudanca_e_o_comeco_so_guarda() {
        let mut t = Transicoes::default();
        assert!(t.tem_rede(), "sem saber, com rede");
        assert_eq!(t.rede(false), None, "o começo não é uma mudança");
        assert!(!t.tem_rede());
        assert_eq!(t.rede(false), None);
        assert_eq!(t.rede(true), Some(EventoDoSistema::RedeVoltou));
        assert_eq!(t.rede(true), None);
        assert_eq!(t.rede(false), Some(EventoDoSistema::RedeCaiu));
    }

    #[test]
    fn a_atencao_pelo_estado_do_windows() {
        assert_eq!(atencao_do_estado(1), Atencao::Ausente);
        for estado in [2, 3, 7] {
            assert_eq!(atencao_do_estado(estado), Atencao::TelaCheia, "{estado}");
        }
        assert_eq!(atencao_do_estado(4), Atencao::Apresentacao);
        assert_eq!(atencao_do_estado(5), Atencao::Livre);
        assert_eq!(atencao_do_estado(6), Atencao::NaoPerturbe);
        assert_eq!(atencao_do_estado(99), Atencao::Livre, "um estado novo não cala o app");
    }
}
