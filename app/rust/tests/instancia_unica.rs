//! Abrir o Conversa duas vezes (TODO 1.17, FC-115): o executável de verdade, aberto como a segunda
//! instância de uma primeira que é este teste (com um nome só dele, pelo `CONVERSA_INSTANCIA` do
//! build de desenvolvimento, e as pastas do usuário numa pasta temporária).
//!
//! - a segunda repassa os argumentos à primeira e sai logo, com sucesso;
//! - sai **antes de montar o núcleo**, então sem socket nem janela: o registro dela diz que
//!   repassou e não tem o "núcleo montado" nem o fim do app;
//! - com a primeira presa (só o *mutex*, sem atender), a segunda desiste e também não abre.
//!
//! Trazer a janela da primeira para a frente é o `abrir_de_novo` (teste `base_da_janela`).
#![cfg(windows)]

use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use conversa_sistema::{Inicio, InstanciaUnica};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, MSG, PM_REMOVE, PeekMessageW, TranslateMessage};
use windows::core::HSTRING;

/// O prazo para o executável terminar (a espera dele pela primeira é de 5 s).
const PRAZO: Duration = Duration::from_secs(30);

fn nome_novo() -> String {
    static CONTADOR: AtomicUsize = AtomicUsize::new(0);
    format!(
        "Conversa.Teste.App.{}.{}",
        std::process::id(),
        CONTADOR.fetch_add(1, Ordering::SeqCst)
    )
}

/// O laço de mensagens desta thread (o da primeira instância; no app, o do Aylis).
fn atender_mensagens() {
    let mut msg = MSG::default();
    // SAFETY: o laço de sempre, nesta thread, sem esperar.
    unsafe {
        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

/// Abre o executável como a segunda instância de `nome`, atende as mensagens até ele terminar e
/// devolve como saiu e quanto levou depois de o processo existir. O `CreateProcess` fica de fora da
/// conta: o executável de debug com a libwebrtc tem uns 98 MB, e aberto por este teste (um
/// executável novo a cada build) o Windows leva uns 6 s só para criar o processo, que de um shell
/// sai em 0,2 s (registro `2026-11-28-40`); a espera que conta é a do app pela primeira.
fn abrir_o_conversa(nome: &str, pasta: &Path, argumentos: &[&str]) -> (ExitStatus, Duration) {
    let antes = Instant::now();
    let mut filho = Command::new(env!("CARGO_BIN_EXE_conversa"))
        .args(argumentos)
        .env("CONVERSA_INSTANCIA", nome)
        .env("LOCALAPPDATA", pasta.join("local"))
        .env("APPDATA", pasta.join("roaming"))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("abre o executável");
    let inicio = Instant::now();
    loop {
        atender_mensagens();
        if let Some(saida) = filho.try_wait().expect("o estado do processo") {
            return (saida, inicio.elapsed());
        }
        if antes.elapsed() > PRAZO {
            let _ = filho.kill();
            panic!("o executável não terminou em {PRAZO:?}: abriu como primeira?");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// O registro que o executável escreveu (na pasta temporária).
fn registro(pasta: &Path) -> String {
    let dir = pasta.join("local").join("Conversa").join("registro");
    let mut texto = String::new();
    for arquivo in std::fs::read_dir(&dir).expect("a pasta do registro").flatten() {
        texto.push_str(&std::fs::read_to_string(arquivo.path()).unwrap_or_default());
    }
    texto
}

#[test]
fn abrir_duas_vezes_repassa_a_primeira_e_sai_sem_montar_o_nucleo() {
    let pasta = tempfile::tempdir().expect("pasta temporária");
    let nome = nome_novo();
    let Inicio::Primeira(primeira) = InstanciaUnica::tentar(&nome).expect("tenta") else {
        panic!("{nome} já estava aberta");
    };
    let (entrega, recebidos) = mpsc::channel();
    primeira.ao_receber(move |argumentos| {
        let _ = entrega.send(argumentos);
    });

    let argumentos = ["conversa://conversa/8?mensagem=12", "--minimizado"];
    let (saida, levou) = abrir_o_conversa(&nome, pasta.path(), &argumentos);
    println!("a segunda instância levou {levou:?}");

    assert!(saida.success(), "{saida:?}");
    assert!(
        levou < Duration::from_secs(5),
        "não esperou a primeira desistir: {levou:?}"
    );
    assert_eq!(
        recebidos.try_recv(),
        Ok(argumentos.iter().map(|a| (*a).to_string()).collect::<Vec<_>>())
    );
    let registro = registro(pasta.path());
    assert!(
        registro.contains("o Conversa já estava aberto nesta sessão"),
        "{registro}"
    );
    assert!(!registro.contains("núcleo montado"), "nem o núcleo: {registro}");
    assert!(!registro.contains("o app fechou"), "o Aylis não rodou: {registro}");
    assert!(
        !registro.contains("conversa://"),
        "os argumentos não vão para o registro: {registro}"
    );
    assert!(!pasta.path().join("roaming").exists(), "nada gravado nas preferências");
}

#[test]
fn com_a_primeira_presa_a_segunda_desiste_e_nao_abre() {
    let pasta = tempfile::tempdir().expect("pasta temporária");
    let nome = nome_novo();
    // Só o mutex: uma primeira que não atende.
    // SAFETY: o nome vale durante a chamada; o handle é fechado no fim.
    let mutex = unsafe { CreateMutexW(None, false, &HSTRING::from(format!("Local\\{nome}"))) }.expect("mutex");

    let (saida, levou) = abrir_o_conversa(&nome, pasta.path(), &[]);

    assert!(!saida.success(), "{saida:?}");
    assert!(levou >= Duration::from_secs(4), "esperou a primeira: {levou:?}");
    let registro = registro(pasta.path());
    assert!(registro.contains("não atendeu"), "{registro}");
    assert!(!registro.contains("núcleo montado"), "{registro}");
    assert!(!pasta.path().join("roaming").exists(), "não montou o núcleo");
    // SAFETY: o handle é deste teste.
    unsafe { CloseHandle(mutex) }.expect("fecha");
}

/// O "Sair do Conversa" da Jump List com o app fechado (TODO 9.10): o executável abre como a
/// primeira instância com o `--sair` e sai logo, com sucesso, sem montar o núcleo nem abrir janela.
#[test]
fn o_sair_da_jump_list_sem_o_app_aberto_nao_abre_nada() {
    let pasta = tempfile::tempdir().expect("pasta temporária");
    let nome = nome_novo();

    let (saida, levou) = abrir_o_conversa(&nome, pasta.path(), &["--sair"]);

    assert!(saida.success(), "{saida:?}");
    assert!(levou < Duration::from_secs(5), "saiu logo: {levou:?}");
    let registro = registro(pasta.path());
    assert!(
        registro.contains("da Jump List com o app fechado: nada abre"),
        "{registro}"
    );
    assert!(!registro.contains("núcleo montado"), "nem o núcleo: {registro}");
    assert!(!registro.contains("o app fechou"), "o Aylis não rodou: {registro}");
    assert!(!pasta.path().join("roaming").exists(), "nada gravado nas preferências");
    // A instância saiu: o nome está livre de novo.
    assert!(matches!(InstanciaUnica::tentar(&nome), Ok(Inicio::Primeira(_))));
}
