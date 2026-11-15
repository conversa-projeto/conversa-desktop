//! Os eventos do sistema no app (TODO 1.18): o `conversa::ouvir_o_sistema`, que o `main` chama
//! depois de montar o núcleo, liga a thread do Windows de verdade ao núcleo. O teste manda à janela
//! dos eventos o que o Windows manda ao voltar da suspensão (suspender de verdade travaria a sessão
//! de quem roda) e confere que o socket do núcleo reabre na hora, sem esperar o *backoff*; e que o
//! estado do Windows chega ao "Não perturbe" (5.10).

#![cfg(windows)]

use std::sync::Arc;
use std::time::{Duration, Instant};

use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, ConfigTempoReal, EstadoConexao};
use conversa_rede::{ServerConfig, Token};
use conversa_testes::SocketFalso;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, GetWindowThreadProcessId, IsWindow, PBT_APMRESUMEAUTOMATIC, PBT_APMSUSPEND, SendMessageW,
    WM_POWERBROADCAST,
};
use windows::core::{PCWSTR, w};

const LOGIN: &str = r#"{"tipo":1,"token":"tok-da-sessao"}"#;

/// A janela dos eventos deste processo (a classe é a do `conversa-sistema`).
fn janela_dos_eventos() -> Option<HWND> {
    let mut depois: Option<HWND> = None;
    // SAFETY: só lê o número do próprio processo.
    let eu = unsafe { GetCurrentProcessId() };
    loop {
        // SAFETY: procura as janelas de cima da classe, uma depois da outra.
        let janela = unsafe { FindWindowExW(None, depois, w!("Conversa.EventosDoSistema"), PCWSTR::null()) }.ok()?;
        let mut dono = 0;
        // SAFETY: a janela acabou de ser achada; só lê o processo dela.
        unsafe { GetWindowThreadProcessId(janela, Some(&mut dono)) };
        if dono == eu {
            return Some(janela);
        }
        depois = Some(janela);
    }
}

fn mandar_energia(janela: HWND, codigo: u32) {
    // SAFETY: a janela é da thread dos eventos deste processo, viva enquanto o teste a segura.
    unsafe {
        SendMessageW(
            janela,
            WM_POWERBROADCAST,
            Some(WPARAM(codigo as usize)),
            Some(LPARAM(0)),
        )
    };
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn voltar_da_suspensao_reabre_o_socket_do_nucleo_na_hora() {
    let socket = SocketFalso::novo();
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            tempo_real: ConfigTempoReal {
                espera: |_| Duration::from_secs(60),
                ..ConfigTempoReal::default()
            },
            abrir_socket: Some(Arc::clone(&socket) as Arc<dyn AbrirSocket>),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    nucleo
        .servidor()
        .salvar(ServerConfig::a_partir_de("um.teste").expect("endereço"))
        .expect("salva");
    nucleo.tempo_real().conectar(Token::new("tok-da-sessao"));
    let mut antes = socket.proxima().await;
    assert_eq!(antes.texto().await, LOGIN);

    assert!(!nucleo.nao_perturbe().ouve_o_windows());
    let sistema = conversa::ouvir_o_sistema(&nucleo).expect("os eventos ligaram");
    // O "não incomodar", a apresentação e a tela cheia do Windows chegam ao "Não perturbe" (5.10).
    assert!(
        nucleo.nao_perturbe().ouve_o_windows(),
        "o estado do Windows não chega ao não perturbe"
    );
    let janela = janela_dos_eventos().expect("a janela dos eventos existe");

    mandar_energia(janela, PBT_APMSUSPEND);
    mandar_energia(janela, PBT_APMRESUMEAUTOMATIC);
    let inicio = Instant::now();
    let mut depois = socket.proxima().await;
    assert!(
        inicio.elapsed() < Duration::from_secs(2),
        "esperou: {:?}",
        inicio.elapsed()
    );
    assert_eq!(depois.texto().await, LOGIN);
    let mut estado = nucleo.tempo_real().assinar_estado();
    tokio::time::timeout(
        Duration::from_secs(5),
        estado.wait_for(|e| *e == EstadoConexao::Conectado),
    )
    .await
    .expect("conecta")
    .expect("o cliente existe");
    let _ = antes.fim().await;
    assert_eq!(socket.maximo_de_abertas(), 1, "nunca dois sockets");

    // Largar desliga a thread e a janela (o `main` larga antes de fechar o runtime).
    drop(sistema);
    // SAFETY: só pergunta se a janela existe.
    assert!(
        !unsafe { IsWindow(Some(janela)) }.as_bool(),
        "a janela dos eventos saiu"
    );
}
