//! Os eventos do sistema com o Windows de verdade (TODO 1.18): a thread, a janela e os avisos
//! ligados. Bloquear a sessão e suspender o computador não dá num teste (travaria a sessão de quem
//! roda): o teste manda à janela as mesmas mensagens que o Windows manda, e a conferência à mão
//! (Win+L, suspender, desligar a rede) fica com o responsável. A rede usa uma conferência falsa,
//! para cair e voltar sem mexer no computador.

#![cfg(windows)]

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use conversa_modelo::sistema::EventoDoSistema;
use conversa_sistema::{EventosDoSistema, EventosDoWindows};
use tokio::sync::broadcast::Receiver;
use tokio::sync::broadcast::error::TryRecvError;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::{
    IsWindow, PBT_APMRESUMEAUTOMATIC, PBT_APMRESUMESUSPEND, PBT_APMSUSPEND, SendMessageW, WM_POWERBROADCAST,
    WM_WTSSESSION_CHANGE, WTS_SESSION_LOCK, WTS_SESSION_UNLOCK,
};

/// `PBT_APMPOWERSTATUSCHANGE`: a bateria ou a tomada (não é suspensão).
const PBT_APMPOWERSTATUSCHANGE: u32 = 10;
/// `WTS_CONSOLE_CONNECT`: não é bloqueio.
const WTS_CONSOLE_CONNECT: u32 = 1;

fn janela(eventos: &EventosDoWindows) -> HWND {
    HWND(eventos.janela() as *mut c_void)
}

/// Manda como o Windows mandaria e espera a janela tratar (o `SendMessageW` entre threads espera).
fn mandar(eventos: &EventosDoWindows, mensagem: u32, wparam: u32, lparam: u32) -> isize {
    // SAFETY: a janela é da thread dos eventos, viva enquanto `eventos` existe.
    unsafe {
        SendMessageW(
            janela(eventos),
            mensagem,
            Some(WPARAM(wparam as usize)),
            Some(LPARAM(lparam as isize)),
        )
    }
    .0
}

fn sessao() -> u32 {
    let mut sessao = 0;
    // SAFETY: o próprio processo e um `u32` para a resposta.
    unsafe { ProcessIdToSessionId(GetCurrentProcessId(), &mut sessao) }.expect("a sessão do processo");
    sessao
}

/// O que chegou até agora.
fn chegados(rx: &mut Receiver<EventoDoSistema>) -> Vec<EventoDoSistema> {
    let mut chegados = Vec::new();
    loop {
        match rx.try_recv() {
            Ok(evento) => chegados.push(evento),
            Err(TryRecvError::Empty) => return chegados,
            Err(erro) => panic!("o canal: {erro:?}"),
        }
    }
}

/// O próximo evento, em até `prazo`.
fn esperar(rx: &mut Receiver<EventoDoSistema>, prazo: Duration) -> Option<EventoDoSistema> {
    let inicio = Instant::now();
    loop {
        match rx.try_recv() {
            Ok(evento) => return Some(evento),
            Err(TryRecvError::Empty) if inicio.elapsed() < prazo => std::thread::sleep(Duration::from_millis(20)),
            Err(TryRecvError::Empty) => return None,
            Err(erro) => panic!("o canal: {erro:?}"),
        }
    }
}

fn com_rede() -> bool {
    true
}

#[test]
fn liga_os_avisos_do_windows_e_responde_as_perguntas() {
    let eventos = EventosDoWindows::ligar().expect("liga");
    let avisos = eventos.avisos();
    assert!(avisos.sessao, "o aviso de bloqueio");
    assert!(avisos.energia, "o aviso de suspensão");
    assert!(avisos.rede, "os avisos de rede");
    // SAFETY: só pergunta se a janela existe.
    assert!(unsafe { IsWindow(Some(janela(&eventos))) }.as_bool());
    let parado = eventos.segundos_sem_entrada().expect("o Windows diz há quanto tempo");
    assert!(parado < 60 * 60 * 24 * 50, "menos que a volta do contador: {parado}");
    // A atenção e a rede dependem do computador: só não podem falhar (e ficam na saída do teste).
    eprintln!(
        "atenção: {:?}; com rede: {}; parado há {parado} s",
        eventos.atencao(),
        eventos.tem_rede()
    );
}

#[test]
fn bloquear_e_desbloquear_chegam_uma_vez_e_so_os_desta_sessao() {
    let eventos = EventosDoWindows::ligar_com(com_rede).expect("liga");
    let mut rx = eventos.assinar();
    let minha = sessao();

    mandar(&eventos, WM_WTSSESSION_CHANGE, WTS_SESSION_LOCK, minha);
    assert_eq!(chegados(&mut rx), [EventoDoSistema::SessaoBloqueada]);
    mandar(&eventos, WM_WTSSESSION_CHANGE, WTS_SESSION_LOCK, minha);
    assert_eq!(chegados(&mut rx), [], "o bloqueio repetido");

    mandar(&eventos, WM_WTSSESSION_CHANGE, WTS_SESSION_UNLOCK, minha + 1);
    assert_eq!(chegados(&mut rx), [], "o desbloqueio de outra sessão");
    mandar(&eventos, WM_WTSSESSION_CHANGE, WTS_CONSOLE_CONNECT, minha);
    assert_eq!(chegados(&mut rx), [], "outra mudança da sessão");

    mandar(&eventos, WM_WTSSESSION_CHANGE, WTS_SESSION_UNLOCK, minha);
    assert_eq!(chegados(&mut rx), [EventoDoSistema::SessaoDesbloqueada]);
}

#[test]
fn suspender_e_retomar_chegam_uma_vez() {
    let eventos = EventosDoWindows::ligar_com(com_rede).expect("liga");
    let mut rx = eventos.assinar();

    assert_eq!(
        mandar(&eventos, WM_POWERBROADCAST, PBT_APMSUSPEND, 0),
        1,
        "responde TRUE"
    );
    assert_eq!(chegados(&mut rx), [EventoDoSistema::Suspendeu]);
    // O par da volta: a automática e a do usuário.
    mandar(&eventos, WM_POWERBROADCAST, PBT_APMRESUMEAUTOMATIC, 0);
    mandar(&eventos, WM_POWERBROADCAST, PBT_APMRESUMESUSPEND, 0);
    assert_eq!(chegados(&mut rx), [EventoDoSistema::Retomou]);
    mandar(&eventos, WM_POWERBROADCAST, PBT_APMPOWERSTATUSCHANGE, 0);
    assert_eq!(chegados(&mut rx), [], "a tomada não é suspensão");
}

static REDE_FALSA: AtomicBool = AtomicBool::new(true);

fn rede_falsa() -> bool {
    REDE_FALSA.load(Ordering::SeqCst)
}

#[test]
fn a_rede_confere_depois_da_rajada_e_avisa_so_a_mudanca() {
    REDE_FALSA.store(true, Ordering::SeqCst);
    let eventos = EventosDoWindows::ligar_com(rede_falsa).expect("liga");
    let mut rx = eventos.assinar();
    assert!(eventos.tem_rede());

    // Uma rajada de avisos (as rotas, o DHCP): uma conferência só, depois de 1 s sem outro.
    REDE_FALSA.store(false, Ordering::SeqCst);
    for _ in 0..3 {
        eventos.avisar_que_a_rede_mudou();
        std::thread::sleep(Duration::from_millis(200));
    }
    let ultimo_aviso = Instant::now() - Duration::from_millis(200);
    assert_eq!(
        esperar(&mut rx, Duration::from_secs(5)),
        Some(EventoDoSistema::RedeCaiu)
    );
    assert!(
        ultimo_aviso.elapsed() >= Duration::from_millis(900),
        "conferiu antes da rajada acabar: {:?}",
        ultimo_aviso.elapsed()
    );
    assert!(!eventos.tem_rede());

    // Um aviso sem mudança não vira evento.
    eventos.avisar_que_a_rede_mudou();
    assert_eq!(esperar(&mut rx, Duration::from_millis(1_600)), None);

    REDE_FALSA.store(true, Ordering::SeqCst);
    eventos.avisar_que_a_rede_mudou();
    assert_eq!(
        esperar(&mut rx, Duration::from_secs(5)),
        Some(EventoDoSistema::RedeVoltou)
    );
    assert!(eventos.tem_rede());
    assert_eq!(chegados(&mut rx), [], "um evento por mudança");
}

#[test]
fn dois_ligados_no_mesmo_processo_sao_separados() {
    let um = EventosDoWindows::ligar_com(com_rede).expect("liga o primeiro");
    let outro = EventosDoWindows::ligar_com(com_rede).expect("liga o segundo");
    let (mut rx_um, mut rx_outro) = (um.assinar(), outro.assinar());

    mandar(&um, WM_POWERBROADCAST, PBT_APMSUSPEND, 0);
    assert_eq!(chegados(&mut rx_um), [EventoDoSistema::Suspendeu]);
    assert_eq!(chegados(&mut rx_outro), []);
}

#[test]
fn sair_desliga_a_janela_e_fecha_o_canal() {
    let eventos = EventosDoWindows::ligar_com(com_rede).expect("liga");
    let janela = janela(&eventos);
    let mut rx = eventos.assinar();

    let inicio = Instant::now();
    drop(eventos);
    assert!(inicio.elapsed() < Duration::from_secs(2), "a thread saiu logo");
    // SAFETY: só pergunta se a janela existe.
    assert!(!unsafe { IsWindow(Some(janela)) }.as_bool(), "a janela saiu");
    assert_eq!(rx.try_recv(), Err(TryRecvError::Closed), "quem ouvia sabe que acabou");
}
