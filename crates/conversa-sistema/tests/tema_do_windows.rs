//! A escuta do tema do Windows (TODO 8.13; o contorno da IR-15) com a janela de verdade: a thread,
//! a janela de cima invisível e o aviso. Trocar o modo dos apps do Windows não dá num teste (muda
//! o computador de quem roda, e o registro não é lido nem escrito aqui): o teste manda à janela da
//! escuta o mesmo `WM_SETTINGCHANGE` que o Windows manda, e a troca de verdade com o app aberto
//! fica com o responsável (👤).

#![cfg(windows)]

use std::ffi::c_void;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use conversa_sistema::tema_do_windows::{AREA_DO_TEMA, EscutaDoWindows};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{IsWindow, SendMessageW, WM_SETTINGCHANGE};
use windows::core::HSTRING;

fn janela(escuta: &EscutaDoWindows) -> HWND {
    HWND(escuta.janela() as *mut c_void)
}

/// Manda o `WM_SETTINGCHANGE` com a `area` (`None`: sem área) e espera a janela tratar (o
/// `SendMessageW` entre threads espera).
fn mudou(escuta: &EscutaDoWindows, area: Option<&str>) {
    let texto = area.map(HSTRING::from);
    let lparam = texto.as_ref().map_or(0, |t| t.as_ptr() as isize);
    // SAFETY: a janela é da thread da escuta, viva enquanto `escuta` existe; o texto vive até o fim
    // da chamada, que espera a janela tratar.
    unsafe {
        SendMessageW(
            janela(escuta),
            WM_SETTINGCHANGE,
            Some(WPARAM(0)),
            Some(LPARAM(lparam)),
        )
    };
}

#[test]
fn so_a_troca_do_tema_avisa_e_o_fim_fecha_a_janela() {
    let avisos = Arc::new(AtomicUsize::new(0));
    let escuta = EscutaDoWindows::abrir(Box::new({
        let avisos = Arc::clone(&avisos);
        move || {
            avisos.fetch_add(1, Ordering::SeqCst);
        }
    }))
    .expect("a escuta abre");
    let aberta = janela(&escuta);
    // SAFETY: só pergunta se a janela existe.
    assert!(unsafe { IsWindow(Some(aberta)) }.as_bool());

    // A troca do modo claro/escuro avisa; as outras áreas e a mensagem sem área, não.
    mudou(&escuta, Some(AREA_DO_TEMA));
    assert_eq!(avisos.load(Ordering::SeqCst), 1);
    for outra in ["Policy", "intl", "WindowsThemeElement"] {
        mudou(&escuta, Some(outra));
    }
    mudou(&escuta, None);
    assert_eq!(avisos.load(Ordering::SeqCst), 1, "só a área do tema avisa");
    mudou(&escuta, Some(AREA_DO_TEMA));
    assert_eq!(avisos.load(Ordering::SeqCst), 2);

    // O fim: a janela sai e a thread acaba logo; nada avisa depois.
    let inicio = Instant::now();
    drop(escuta);
    assert!(inicio.elapsed() < Duration::from_secs(2), "a thread saiu logo");
    // SAFETY: só pergunta se a janela existe.
    assert!(!unsafe { IsWindow(Some(aberta)) }.as_bool(), "a janela saiu");
    assert_eq!(avisos.load(Ordering::SeqCst), 2);
}

#[test]
fn duas_escutas_no_mesmo_processo_avisam_cada_uma_a_sua() {
    // A classe da janela é registrada uma vez por processo: a segunda escuta usa a mesma.
    let (a, b) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    let contar = |contador: &Arc<AtomicUsize>| {
        let contador = Arc::clone(contador);
        Box::new(move || {
            contador.fetch_add(1, Ordering::SeqCst);
        })
    };
    let primeira = EscutaDoWindows::abrir(contar(&a)).expect("a primeira");
    let segunda = EscutaDoWindows::abrir(contar(&b)).expect("a segunda");
    mudou(&segunda, Some(AREA_DO_TEMA));
    assert_eq!((a.load(Ordering::SeqCst), b.load(Ordering::SeqCst)), (0, 1));
    drop(segunda);
    mudou(&primeira, Some(AREA_DO_TEMA));
    assert_eq!((a.load(Ordering::SeqCst), b.load(Ordering::SeqCst)), (1, 1));
}
