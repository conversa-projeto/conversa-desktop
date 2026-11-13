//! A instância única por sessão do Windows (TODO 1.17, FC-115; o contorno da IR-16 do doc 09).
//!
//! Duas instâncias seriam dois WebSockets do mesmo usuário: eventos em dobro e a presença errada.
//! Por isso o começo do app pergunta [`InstanciaUnica::tentar`]:
//! - a **primeira** segue abrindo e fica com um *mutex* nomeado (`Local\<nome>`, um por sessão do
//!   Windows) e uma janela de mensagens invisível, que recebe o pedido das próximas pelo
//!   `WM_COPYDATA`. O laço de mensagens é o do Aylis (a janela é criada na thread da tela), e o que
//!   chega vai para quem [`InstanciaUnica::ao_receber`] indicou;
//! - a **próxima** encontra o *mutex*, repassa os argumentos à janela da primeira
//!   ([`OutraInstancia::repassar`]), deixa a primeira passar à frente e sai, antes de montar o
//!   núcleo: não abre nenhum socket.
//!
//! O que chega pelo `WM_COPYDATA` vem de fora (qualquer programa da sessão pode mandar): o pedido
//! sem a marca do Conversa, maior que [`MAXIMO_DE_BYTES`] ou fora do UTF-8 é recusado, e quem
//! recebe os argumentos ainda valida cada um antes de usar (o `conversa://` da Etapa 5 só aceita
//! ids numéricos).

use std::fmt;

/// O maior pedido aceito (os argumentos juntos, em UTF-8). A linha de comando do Windows tem no
/// máximo 32767 caracteres.
pub const MAXIMO_DE_BYTES: usize = 64 * 1024;

/// A marca do pedido no `dwData` do `WM_COPYDATA` ("CONV"): o resto é recusado.
#[cfg_attr(not(windows), allow(dead_code))]
const MARCA: usize = 0x434F_4E56;

/// Quantos pedidos guardar enquanto ninguém os recebe (o tempo entre abrir e o Aylis começar).
#[cfg_attr(not(windows), allow(dead_code))]
const PENDENTES_NO_MAXIMO: usize = 16;

/// O que o começo do app faz.
pub enum Inicio {
    /// Esta é a primeira: segue abrindo e recebe o que as próximas repassarem.
    Primeira(InstanciaUnica),
    /// Já há uma aberta nesta sessão do Windows: repassa os argumentos e sai.
    JaAberta(OutraInstancia),
}

/// Por que a instância única não deu certo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroDaInstancia {
    /// O nome tem de ter de 1 a 200 caracteres, sem `\`.
    NomeInvalido,
    /// O Windows recusou (o que se fazia e o código do erro).
    Sistema { acao: &'static str, codigo: i32 },
    /// A primeira não respondeu a tempo (presa, ou ainda abrindo a janela).
    SemResposta,
    /// A primeira respondeu, mas recusou o pedido.
    Recusada,
    /// Os argumentos passam de [`MAXIMO_DE_BYTES`] (ou um deles tem o caractere nulo).
    ArgumentosDemais,
}

impl fmt::Display for ErroDaInstancia {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NomeInvalido => f.write_str("nome da instância inválido"),
            Self::Sistema { acao, codigo } => write!(f, "o Windows recusou {acao} (0x{codigo:08X})"),
            Self::SemResposta => f.write_str("a instância aberta não respondeu a tempo"),
            Self::Recusada => f.write_str("a instância aberta recusou o pedido"),
            Self::ArgumentosDemais => f.write_str("os argumentos passam do tamanho aceito"),
        }
    }
}

impl std::error::Error for ErroDaInstancia {}

fn validar(nome: &str) -> Result<(), ErroDaInstancia> {
    let tamanho = nome.chars().count();
    if (1..=200).contains(&tamanho) && !nome.contains('\\') && !nome.contains('\0') {
        Ok(())
    } else {
        Err(ErroDaInstancia::NomeInvalido)
    }
}

/// Os argumentos no pedido: cada um em UTF-8, seguido do caractere nulo. `None` se passar de
/// [`MAXIMO_DE_BYTES`] ou se um deles tiver o nulo (a linha de comando do Windows não tem).
#[cfg_attr(not(windows), allow(dead_code))]
fn codificar(argumentos: &[String]) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    for argumento in argumentos {
        if argumento.contains('\0') {
            return None;
        }
        bytes.extend_from_slice(argumento.as_bytes());
        bytes.push(0);
    }
    (bytes.len() <= MAXIMO_DE_BYTES).then_some(bytes)
}

/// O contrário de [`codificar`]; `None` para o que não veio dele.
#[cfg_attr(not(windows), allow(dead_code))]
fn decodificar(bytes: &[u8]) -> Option<Vec<String>> {
    if bytes.len() > MAXIMO_DE_BYTES {
        return None;
    }
    if bytes.is_empty() {
        return Some(Vec::new());
    }
    let texto = std::str::from_utf8(bytes).ok()?;
    let sem_o_ultimo = texto.strip_suffix('\0')?;
    Some(sem_o_ultimo.split('\0').map(String::from).collect())
}

#[cfg(windows)]
pub use windows_impl::{InstanciaUnica, OutraInstancia};

#[cfg(windows)]
mod windows_impl {
    use std::cell::RefCell;
    use std::ffi::c_void;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::rc::Rc;
    use std::time::{Duration, Instant};

    use windows::Win32::Foundation::{
        CloseHandle, ERROR_ALREADY_EXISTS, ERROR_CLASS_ALREADY_EXISTS, GetLastError, HANDLE, HINSTANCE, HWND, LPARAM,
        LRESULT, WIN32_ERROR, WPARAM,
    };
    use windows::Win32::System::DataExchange::COPYDATASTRUCT;
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::System::Threading::CreateMutexW;
    use windows::Win32::UI::WindowsAndMessaging::{
        AllowSetForegroundWindow, CREATESTRUCTW, CreateWindowExW, DefWindowProcW, DestroyWindow, FindWindowExW,
        GWLP_USERDATA, GetWindowLongPtrW, GetWindowThreadProcessId, HWND_MESSAGE, RegisterClassExW, SMTO_ABORTIFHUNG,
        SMTO_BLOCK, SendMessageTimeoutW, SetWindowLongPtrW, WINDOW_EX_STYLE, WINDOW_STYLE, WM_COPYDATA, WM_NCCREATE,
        WNDCLASSEXW,
    };
    use windows::core::{HSTRING, PCWSTR, w};

    use super::{ErroDaInstancia, Inicio, MARCA, PENDENTES_NO_MAXIMO, codificar, decodificar, validar};

    /// A classe da janela de mensagens (uma por processo; o nome da janela é o da instância).
    const CLASSE: PCWSTR = w!("Conversa.InstanciaUnica");

    /// Quanto a próxima espera a janela da primeira aparecer (a primeira pode estar abrindo).
    const ESPERA_PELA_JANELA: Duration = Duration::from_secs(5);

    /// Quanto a próxima espera a primeira atender o pedido.
    const PRAZO_DO_PEDIDO_MS: u32 = 5_000;

    type AoReceber = Rc<dyn Fn(Vec<String>)>;

    /// O que a janela de mensagens sabe (no `GWLP_USERDATA` dela).
    #[derive(Default)]
    struct Estado {
        ao_receber: RefCell<Option<AoReceber>>,
        pendentes: RefCell<Vec<Vec<String>>>,
    }

    impl Estado {
        fn entregar(&self, argumentos: Vec<String>) {
            let ao_receber = self.ao_receber.borrow().clone();
            match ao_receber {
                Some(ao_receber) => ao_receber(argumentos),
                None => {
                    let mut pendentes = self.pendentes.borrow_mut();
                    if pendentes.len() < PENDENTES_NO_MAXIMO {
                        pendentes.push(argumentos);
                    }
                }
            }
        }
    }

    fn erro_do_sistema(acao: &'static str, codigo: WIN32_ERROR) -> ErroDaInstancia {
        ErroDaInstancia::Sistema {
            acao,
            codigo: codigo.to_hresult().0,
        }
    }

    fn erro_do_windows(acao: &'static str, erro: &windows::core::Error) -> ErroDaInstancia {
        ErroDaInstancia::Sistema {
            acao,
            codigo: erro.code().0,
        }
    }

    /// A primeira instância: enquanto existe, as próximas da sessão repassam e saem. Fica na
    /// thread que a criou (a da tela: o laço de mensagens do Aylis atende a janela dela).
    pub struct InstanciaUnica {
        nome: String,
        mutex: HANDLE,
        janela: HWND,
        /// Fica numa caixa: o ponteiro está na janela, e a caixa não muda de lugar.
        estado: Box<Estado>,
    }

    impl InstanciaUnica {
        /// A primeira instância de `nome` nesta sessão do Windows, ou a que já está aberta.
        pub fn tentar(nome: &str) -> Result<Inicio, ErroDaInstancia> {
            validar(nome)?;
            let nome_do_mutex = HSTRING::from(format!("Local\\{nome}"));
            // SAFETY: o nome é um texto válido até o fim da chamada; sem atributos de segurança
            // (os padrão: só o usuário da sessão).
            let mutex = unsafe { CreateMutexW(None, false, &nome_do_mutex) }
                .map_err(|e| erro_do_windows("criar o mutex da instância", &e))?;
            // SAFETY: lido logo depois do `CreateMutexW`, que deu certo e não mexeu nele depois.
            if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
                // SAFETY: o handle é nosso e não é usado depois daqui.
                let _ = unsafe { CloseHandle(mutex) };
                return Ok(Inicio::JaAberta(OutraInstancia { nome: nome.to_string() }));
            }
            match criar_janela(nome) {
                Ok((janela, estado)) => Ok(Inicio::Primeira(Self {
                    nome: nome.to_string(),
                    mutex,
                    janela,
                    estado,
                })),
                Err(erro) => {
                    // SAFETY: o handle é nosso e não é usado depois daqui.
                    let _ = unsafe { CloseHandle(mutex) };
                    Err(erro)
                }
            }
        }

        /// O nome da instância.
        pub fn nome(&self) -> &str {
            &self.nome
        }

        /// Quem recebe os argumentos das próximas instâncias (na thread da tela, pelo laço de
        /// mensagens). O que chegou antes é entregue agora, na ordem.
        pub fn ao_receber(&self, ao_receber: impl Fn(Vec<String>) + 'static) {
            let ao_receber: AoReceber = Rc::new(ao_receber);
            *self.estado.ao_receber.borrow_mut() = Some(Rc::clone(&ao_receber));
            let pendentes = std::mem::take(&mut *self.estado.pendentes.borrow_mut());
            for argumentos in pendentes {
                ao_receber(argumentos);
            }
        }
    }

    impl Drop for InstanciaUnica {
        fn drop(&mut self) {
            // SAFETY: a janela e o handle são desta instância, criados nesta thread (o tipo não é
            // `Send`); a caixa do estado só é liberada depois, com os campos.
            unsafe {
                SetWindowLongPtrW(self.janela, GWLP_USERDATA, 0);
                let _ = DestroyWindow(self.janela);
                let _ = CloseHandle(self.mutex);
            }
        }
    }

    fn criar_janela(nome: &str) -> Result<(HWND, Box<Estado>), ErroDaInstancia> {
        // SAFETY: sem nome, devolve o módulo do próprio executável.
        let modulo =
            unsafe { GetModuleHandleW(PCWSTR::null()) }.map_err(|e| erro_do_windows("ler o módulo do app", &e))?;
        let instancia = HINSTANCE(modulo.0);
        let classe = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(procedimento),
            hInstance: instancia,
            lpszClassName: CLASSE,
            ..Default::default()
        };
        // SAFETY: a estrutura está completa e o nome da classe é constante; registrar de novo (uma
        // segunda instância no mesmo processo, nos testes) dá "já existe", que serve.
        if unsafe { RegisterClassExW(&classe) } == 0 {
            // SAFETY: lido logo depois do `RegisterClassExW`.
            let erro = unsafe { GetLastError() };
            if erro != ERROR_CLASS_ALREADY_EXISTS {
                return Err(erro_do_sistema("registrar a janela da instância", erro));
            }
        }
        let estado = Box::new(Estado::default());
        let ponteiro: *const Estado = &*estado;
        // SAFETY: uma janela só de mensagens (`HWND_MESSAGE`), da classe registrada acima; o
        // ponteiro do estado vale enquanto a janela existir (a caixa sai depois dela, no `Drop`).
        let janela = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                CLASSE,
                &HSTRING::from(nome),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                Some(HWND_MESSAGE),
                None,
                Some(instancia),
                Some(ponteiro.cast::<c_void>()),
            )
        }
        .map_err(|e| erro_do_windows("criar a janela da instância", &e))?;
        Ok((janela, estado))
    }

    /// A janela de mensagens: guarda o estado ao nascer e atende o `WM_COPYDATA` com a marca.
    unsafe extern "system" fn procedimento(janela: HWND, mensagem: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if mensagem == WM_NCCREATE {
            // SAFETY: no `WM_NCCREATE`, o `lparam` é o `CREATESTRUCTW` da criação.
            let criacao = unsafe { &*(lparam.0 as *const CREATESTRUCTW) };
            // SAFETY: a janela é esta, na thread dela.
            unsafe { SetWindowLongPtrW(janela, GWLP_USERDATA, criacao.lpCreateParams as isize) };
        } else if mensagem == WM_COPYDATA {
            // SAFETY: o estado foi guardado no `WM_NCCREATE` e vale até o `Drop` (que o zera antes
            // de destruir a janela).
            let estado = unsafe { GetWindowLongPtrW(janela, GWLP_USERDATA) } as *const Estado;
            // SAFETY: no `WM_COPYDATA`, o `lparam` é um `COPYDATASTRUCT` válido durante a chamada
            // (o Windows copia os dados para este processo).
            let Some(argumentos) = (unsafe { ler_pedido(lparam) }) else {
                return LRESULT(0);
            };
            if estado.is_null() {
                return LRESULT(0);
            }
            // Um pânico não pode atravessar a fronteira com o Windows (o processo cairia).
            let entregue = catch_unwind(AssertUnwindSafe(|| {
                // SAFETY: não nulo e vivo (acima).
                unsafe { &*estado }.entregar(argumentos);
            }));
            return LRESULT(isize::from(entregue.is_ok()));
        }
        // SAFETY: o resto segue o caminho normal.
        unsafe { DefWindowProcW(janela, mensagem, wparam, lparam) }
    }

    /// Os argumentos de um `WM_COPYDATA`, se ele é um pedido do Conversa.
    ///
    /// # Safety
    /// `lparam` é o de um `WM_COPYDATA` (um `COPYDATASTRUCT`, ou nulo).
    unsafe fn ler_pedido(lparam: LPARAM) -> Option<Vec<String>> {
        let pedido = lparam.0 as *const COPYDATASTRUCT;
        if pedido.is_null() {
            return None;
        }
        // SAFETY: pela pré-condição.
        let pedido = unsafe { &*pedido };
        let tamanho = pedido.cbData as usize;
        if pedido.dwData != MARCA || tamanho > super::MAXIMO_DE_BYTES {
            return None;
        }
        if tamanho == 0 {
            return decodificar(&[]);
        }
        if pedido.lpData.is_null() {
            return None;
        }
        // SAFETY: o Windows garante `cbData` bytes em `lpData` durante a mensagem.
        let bytes = unsafe { std::slice::from_raw_parts(pedido.lpData.cast::<u8>(), tamanho) };
        decodificar(bytes)
    }

    /// A instância que já está aberta nesta sessão.
    #[derive(Debug)]
    pub struct OutraInstancia {
        nome: String,
    }

    impl OutraInstancia {
        /// Manda os `argumentos` à primeira e deixa ela passar à frente (a janela dela vem para
        /// a frente quando ela atende). Espera até a janela dela aparecer e até ela atender.
        pub fn repassar(&self, argumentos: &[String]) -> Result<(), ErroDaInstancia> {
            let dados = codificar(argumentos).ok_or(ErroDaInstancia::ArgumentosDemais)?;
            let janela = self.encontrar()?;
            let mut processo = 0u32;
            // SAFETY: a janela existe (acabou de ser achada); se sumir, a chamada só falha.
            unsafe { GetWindowThreadProcessId(janela, Some(&mut processo)) };
            if processo != 0 {
                // A próxima é a que a pessoa abriu agora (tem o direito de passar à frente): passa
                // o direito à primeira, senão o Windows só pisca o botão dela na barra.
                // SAFETY: só um número de processo.
                let _ = unsafe { AllowSetForegroundWindow(processo) };
            }
            let pedido = COPYDATASTRUCT {
                dwData: MARCA,
                cbData: dados.len() as u32,
                lpData: if dados.is_empty() {
                    std::ptr::null_mut()
                } else {
                    dados.as_ptr().cast_mut().cast::<c_void>()
                },
            };
            let mut resposta = 0usize;
            // SAFETY: o pedido e os dados vivem até a volta da chamada (o Windows copia para a
            // outra instância); o prazo impede ficar preso numa instância travada.
            let enviado = unsafe {
                SendMessageTimeoutW(
                    janela,
                    WM_COPYDATA,
                    WPARAM(0),
                    LPARAM(std::ptr::from_ref(&pedido) as isize),
                    SMTO_ABORTIFHUNG | SMTO_BLOCK,
                    PRAZO_DO_PEDIDO_MS,
                    Some(&mut resposta),
                )
            };
            if enviado.0 == 0 {
                Err(ErroDaInstancia::SemResposta)
            } else if resposta == 1 {
                Ok(())
            } else {
                Err(ErroDaInstancia::Recusada)
            }
        }

        fn encontrar(&self) -> Result<HWND, ErroDaInstancia> {
            let nome = HSTRING::from(self.nome.as_str());
            let fim = Instant::now() + ESPERA_PELA_JANELA;
            loop {
                // SAFETY: os nomes são textos válidos até o fim da chamada.
                if let Ok(janela) = unsafe { FindWindowExW(Some(HWND_MESSAGE), None, CLASSE, &nome) } {
                    return Ok(janela);
                }
                if Instant::now() >= fim {
                    return Err(ErroDaInstancia::SemResposta);
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        }
    }
}

#[cfg(not(windows))]
pub use outros::{InstanciaUnica, OutraInstancia};

/// Fora do Windows (Linux e macOS, depois: D4), toda instância é a primeira.
#[cfg(not(windows))]
mod outros {
    use super::{ErroDaInstancia, Inicio, validar};

    pub struct InstanciaUnica {
        nome: String,
    }

    impl InstanciaUnica {
        pub fn tentar(nome: &str) -> Result<Inicio, ErroDaInstancia> {
            validar(nome)?;
            Ok(Inicio::Primeira(Self { nome: nome.to_string() }))
        }

        pub fn nome(&self) -> &str {
            &self.nome
        }

        pub fn ao_receber(&self, _ao_receber: impl Fn(Vec<String>) + 'static) {}
    }

    #[derive(Debug)]
    pub struct OutraInstancia {
        _nome: String,
    }

    impl OutraInstancia {
        pub fn repassar(&self, _argumentos: &[String]) -> Result<(), ErroDaInstancia> {
            Ok(())
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn textos(t: &[&str]) -> Vec<String> {
        t.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn o_pedido_vai_e_volta_igual() {
        for argumentos in [
            textos(&[]),
            textos(&[""]),
            textos(&["conversa://conversa/8?mensagem=12", "--minimizado"]),
            textos(&["ação", "com espaço", "😀"]),
        ] {
            let bytes = codificar(&argumentos).expect("cabe");
            assert_eq!(decodificar(&bytes), Some(argumentos));
        }
    }

    #[test]
    fn recusa_o_pedido_grande_demais_quebrado_ou_com_nulo() {
        assert_eq!(
            codificar(&["x".repeat(MAXIMO_DE_BYTES)]),
            None,
            "o nulo do fim passa do máximo"
        );
        assert!(codificar(&["x".repeat(MAXIMO_DE_BYTES - 1)]).is_some());
        assert_eq!(codificar(&textos(&["a\0b"])), None);
        assert_eq!(decodificar(&vec![0; MAXIMO_DE_BYTES + 1]), None);
        assert_eq!(decodificar(b"sem o nulo do fim"), None);
        assert_eq!(decodificar(&[0xFF, 0xFE, 0]), None, "fora do UTF-8");
    }

    #[test]
    fn o_nome_precisa_servir_para_o_mutex() {
        assert_eq!(validar(""), Err(ErroDaInstancia::NomeInvalido));
        assert_eq!(validar("Global\\Conversa"), Err(ErroDaInstancia::NomeInvalido));
        assert_eq!(validar(&"x".repeat(201)), Err(ErroDaInstancia::NomeInvalido));
        assert_eq!(validar("Conversa.Desktop"), Ok(()));
    }
}
