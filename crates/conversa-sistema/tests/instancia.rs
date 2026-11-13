//! A instância única de verdade, com o Windows (TODO 1.17): a primeira numa thread com laço de
//! mensagens (no app, o laço é o do Aylis), a próxima nesta. Cada teste usa um nome só dele.
#![cfg(windows)]

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use conversa_sistema::instancia::MAXIMO_DE_BYTES;
use conversa_sistema::processo::{aumid_do_processo, marcar_aumid};
use conversa_sistema::{ErroDaInstancia, Inicio, InstanciaUnica};
use windows::Win32::Foundation::{CloseHandle, LPARAM, WPARAM};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::Threading::{CreateMutexW, GetCurrentThreadId};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, FindWindowExW, GetMessageW, HWND_MESSAGE, MSG, PM_NOREMOVE, PeekMessageW, PostThreadMessageW,
    SMTO_ABORTIFHUNG, SendMessageTimeoutW, TranslateMessage, WM_APP, WM_COPYDATA, WM_QUIT,
};
use windows::core::{HSTRING, w};

const ESPERA: Duration = Duration::from_secs(5);

fn nome_novo() -> String {
    static CONTADOR: AtomicUsize = AtomicUsize::new(0);
    format!(
        "Conversa.Teste.{}.{}",
        std::process::id(),
        CONTADOR.fetch_add(1, Ordering::SeqCst)
    )
}

fn textos(t: &[&str]) -> Vec<String> {
    t.iter().map(|s| (*s).to_string()).collect()
}

/// A primeira instância numa thread com o laço de mensagens. Com `receber_ja = false`, só passa a
/// receber ao chegar o `WM_APP` (para o teste do que chega antes).
struct Primeira {
    thread: u32,
    alca: Option<JoinHandle<()>>,
    recebidos: mpsc::Receiver<Vec<String>>,
}

impl Primeira {
    fn abrir(nome: &str, receber_ja: bool) -> Self {
        let (pronta, aviso) = mpsc::channel();
        let (entrega, recebidos) = mpsc::channel();
        let nome = nome.to_string();
        let alca = std::thread::spawn(move || {
            // A fila de mensagens da thread nasce aqui (antes de alguém postar nela).
            let mut msg = MSG::default();
            // SAFETY: só cria a fila da thread.
            unsafe {
                let _ = PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE);
            }
            let instancia = match InstanciaUnica::tentar(&nome) {
                Ok(Inicio::Primeira(instancia)) => instancia,
                Ok(Inicio::JaAberta(_)) => panic!("já havia uma {nome}"),
                Err(erro) => panic!("{erro}"),
            };
            let receber = {
                let entrega = entrega.clone();
                move |argumentos| {
                    let _ = entrega.send(argumentos);
                }
            };
            if receber_ja {
                instancia.ao_receber(receber.clone());
            }
            // SAFETY: o número da própria thread.
            pronta.send(unsafe { GetCurrentThreadId() }).expect("avisa");
            // SAFETY: o laço de mensagens de sempre, nesta thread.
            unsafe {
                while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                    if msg.message == WM_APP {
                        instancia.ao_receber(receber.clone());
                        continue;
                    }
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
            drop(instancia);
        });
        let thread = aviso.recv_timeout(ESPERA).expect("a primeira abriu");
        Self {
            thread,
            alca: Some(alca),
            recebidos,
        }
    }

    fn postar(&self, mensagem: u32) {
        // SAFETY: a thread existe e tem fila.
        unsafe { PostThreadMessageW(self.thread, mensagem, WPARAM(0), LPARAM(0)) }.expect("posta");
    }

    fn fechar(mut self) {
        self.postar(WM_QUIT);
        if let Some(alca) = self.alca.take() {
            alca.join().expect("a thread da primeira termina");
        }
    }
}

impl Drop for Primeira {
    fn drop(&mut self) {
        if self.alca.is_some() {
            self.postar(WM_QUIT);
        }
    }
}

fn outra(nome: &str) -> conversa_sistema::OutraInstancia {
    match InstanciaUnica::tentar(nome).expect("tenta") {
        Inicio::JaAberta(outra) => outra,
        Inicio::Primeira(_) => panic!("devia haver uma aberta"),
    }
}

/// Manda um `WM_COPYDATA` qualquer à janela da instância (o que outro programa poderia fazer).
fn mandar_cru(nome: &str, marca: usize, dados: &[u8]) -> usize {
    // SAFETY: os nomes valem durante a chamada.
    let janela = unsafe {
        FindWindowExW(
            Some(HWND_MESSAGE),
            None,
            w!("Conversa.InstanciaUnica"),
            &HSTRING::from(nome),
        )
    }
    .expect("a janela da instância");
    let pedido = COPYDATASTRUCT {
        dwData: marca,
        cbData: dados.len() as u32,
        lpData: dados.as_ptr().cast_mut().cast(),
    };
    let mut resposta = 0usize;
    // SAFETY: o pedido vive até a volta.
    let enviado = unsafe {
        SendMessageTimeoutW(
            janela,
            WM_COPYDATA,
            WPARAM(0),
            LPARAM(std::ptr::from_ref(&pedido) as isize),
            SMTO_ABORTIFHUNG,
            5_000,
            Some(&mut resposta),
        )
    };
    assert_ne!(enviado.0, 0, "a janela atendeu");
    resposta
}

#[test]
fn a_proxima_repassa_os_argumentos_a_primeira_e_nao_vira_outra() {
    let nome = nome_novo();
    let primeira = Primeira::abrir(&nome, true);

    let proxima = outra(&nome);
    let argumentos = textos(&["conversa://conversa/8?mensagem=12", "--minimizado", "ação"]);
    proxima.repassar(&argumentos).expect("repassa");
    assert_eq!(primeira.recebidos.recv_timeout(ESPERA), Ok(argumentos));
    // Sem argumentos (abrir pelo atalho de novo) também chega: é o pedido da janela.
    outra(&nome).repassar(&[]).expect("repassa");
    assert_eq!(primeira.recebidos.recv_timeout(ESPERA), Ok(Vec::new()));
    primeira.fechar();
}

#[test]
fn fechada_a_primeira_a_proxima_abre_como_primeira() {
    let nome = nome_novo();
    Primeira::abrir(&nome, true).fechar();
    match InstanciaUnica::tentar(&nome).expect("tenta") {
        Inicio::Primeira(instancia) => assert_eq!(instancia.nome(), nome),
        Inicio::JaAberta(_) => panic!("o mutex devia ter saído com a primeira"),
    }
}

#[test]
fn nomes_diferentes_nao_se_misturam() {
    let (a, b) = (nome_novo(), nome_novo());
    let primeira_a = Primeira::abrir(&a, true);
    let primeira_b = Primeira::abrir(&b, true);
    outra(&b).repassar(&textos(&["para o b"])).expect("repassa");
    assert_eq!(primeira_b.recebidos.recv_timeout(ESPERA), Ok(textos(&["para o b"])));
    assert!(primeira_a.recebidos.recv_timeout(Duration::from_millis(200)).is_err());
    primeira_a.fechar();
    primeira_b.fechar();
}

#[test]
fn o_que_chega_antes_de_alguem_receber_fica_guardado() {
    let nome = nome_novo();
    let primeira = Primeira::abrir(&nome, false);
    outra(&nome).repassar(&textos(&["primeiro"])).expect("repassa");
    outra(&nome).repassar(&textos(&["segundo"])).expect("repassa");
    assert!(primeira.recebidos.recv_timeout(Duration::from_millis(200)).is_err());
    primeira.postar(WM_APP);
    assert_eq!(primeira.recebidos.recv_timeout(ESPERA), Ok(textos(&["primeiro"])));
    assert_eq!(primeira.recebidos.recv_timeout(ESPERA), Ok(textos(&["segundo"])));
    primeira.fechar();
}

#[test]
fn o_pedido_de_fora_sem_a_marca_grande_ou_quebrado_e_recusado() {
    let nome = nome_novo();
    let primeira = Primeira::abrir(&nome, true);
    const MARCA: usize = 0x434F_4E56;
    assert_eq!(mandar_cru(&nome, 0x1234, b"x\0"), 0, "sem a marca");
    assert_eq!(
        mandar_cru(&nome, MARCA, &vec![b'x'; MAXIMO_DE_BYTES + 1]),
        0,
        "grande demais"
    );
    assert_eq!(mandar_cru(&nome, MARCA, &[0xFF, 0xFE, 0]), 0, "fora do UTF-8");
    assert_eq!(mandar_cru(&nome, MARCA, b"sem o nulo do fim"), 0);
    assert!(primeira.recebidos.recv_timeout(Duration::from_millis(200)).is_err());
    // O pedido certo, pelo mesmo caminho, passa.
    assert_eq!(mandar_cru(&nome, MARCA, b"ok\0"), 1);
    assert_eq!(primeira.recebidos.recv_timeout(ESPERA), Ok(textos(&["ok"])));
    primeira.fechar();
}

#[test]
fn com_a_primeira_sem_janela_a_proxima_desiste_e_nao_vira_outra() {
    let nome = nome_novo();
    // Só o mutex (como uma primeira travada antes de abrir a janela).
    // SAFETY: o nome vale durante a chamada; o handle é fechado no fim.
    let mutex = unsafe { CreateMutexW(None, false, &HSTRING::from(format!("Local\\{nome}"))) }.expect("mutex");
    let inicio = Instant::now();
    assert_eq!(
        outra(&nome).repassar(&textos(&["x"])),
        Err(ErroDaInstancia::SemResposta)
    );
    assert!(inicio.elapsed() >= Duration::from_secs(4), "{:?}", inicio.elapsed());
    // SAFETY: o handle é deste teste.
    unsafe { CloseHandle(mutex) }.expect("fecha");
}

#[test]
fn argumentos_demais_nao_saem() {
    let nome = nome_novo();
    let primeira = Primeira::abrir(&nome, true);
    assert_eq!(
        outra(&nome).repassar(&["x".repeat(MAXIMO_DE_BYTES)]),
        Err(ErroDaInstancia::ArgumentosDemais)
    );
    primeira.fechar();
}

#[test]
fn o_aumid_fica_marcado_no_processo() {
    marcar_aumid("Conversa.Teste.Aumid").expect("marca");
    assert_eq!(aumid_do_processo().as_deref(), Some("Conversa.Teste.Aumid"));
    assert!(marcar_aumid("com espaço").is_err());
}
