//! Teste da 5.7 (`TODO.md`, FC-615, DSK-08): o `--minimizado` do iniciar com o Windows, com a
//! janela de verdade do app, sem janela do Windows, com o banco em memória, o servidor falso e o
//! socket falso (nada sai da máquina; nada vai ao registro do Windows: o valor do `Run` é testado
//! com o falso, no `conversa-sistema`).
//!
//! - com o `--minimizado`, o form principal abre e a janela nasce escondida (o `set_start_hidden`
//!   do Aylis): nenhum pedido de mostrar, a presença como a da janela na bandeja e sem o aviso da
//!   primeira vez na bandeja; o clique no ícone traz a janela;
//! - sem ele, a janela abre como sempre;
//! - repassado por outra instância (o iniciar com o Windows com o app já aberto), a janela fica
//!   onde está; o pedido sem argumentos a traz.

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use aylis::core::platform::{NotificationService, SystemNotification};
use aylis::core::{ComponentId, EventArgs, Ui, WindowCommand};
use conversa::generated::FrmPrincipal;
use conversa::telas::principal::inicio::usar_os_argumentos;
use conversa::telas::principal::ligacao::abrir_de_novo;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, ConfigTempoReal};
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_sistema::argumentos::ArgumentosDoApp;
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const SENHA: &str = "senha-do-teste-do-iniciar";

/// Cifrador de mentira: inverte bits (o arquivo não fica em texto puro).
struct CifradorFalso;

impl Cifrador for CifradorFalso {
    fn cifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        Ok(dados.iter().map(|b| b ^ 0x5A).collect())
    }

    fn decifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        self.cifrar(dados)
    }
}

/// As notificações do Windows que o app pediu (o número de cada uma).
type Avisos = Rc<RefCell<Vec<u32>>>;

struct NotificacoesFalsas(Avisos);

impl NotificationService for NotificacoesFalsas {
    fn notify(&mut self, notificacao: &SystemNotification) -> Result<(), String> {
        self.0.borrow_mut().push(notificacao.id);
        Ok(())
    }
}

fn instalar_as_notificacoes(ui: &mut Ui) -> Avisos {
    let avisos = Avisos::default();
    ui.services_mut().notifications = Some(Box::new(NotificacoesFalsas(Rc::clone(&avisos))));
    avisos
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime")
}

/// O servidor falso: o cadastro aberto, a lista da *fixture* e o resto da ressincronização vazio.
async fn servidor() -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    let conversas = fixtures::ler("conversas-casos.json");
    http.despachar(move |r| match (r.metodo.as_str(), r.caminho()) {
        ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
        ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &conversas)),
        _ => sincronizacao_vazia(r),
    });
    http
}

/// O núcleo com o banco em memória, as preferências e o cofre na `pasta`, o servidor e o socket
/// falsos e a sessão aberta (a Ana, da *fixture* do login).
fn nucleo_na_conta(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    http: &ServidorHttpFalso,
    socket: &Arc<SocketFalso>,
) -> Nucleo {
    let nucleo = Nucleo::montar(
        rt.handle().clone(),
        ConfigDoNucleo {
            preferencias: Some(Arc::new(
                PreferenciasStore::abrir(pasta.join("preferencias.json")).expect("preferências"),
            )),
            sessao: Some(Arc::new(SessaoStore::novo(pasta.join("sessao.dat"), CifradorFalso))),
            banco: Some(Arc::new(Banco::em_memoria().expect("banco"))),
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            tempo_real: ConfigTempoReal {
                espera: |_| Duration::from_secs(60),
                ..ConfigTempoReal::default()
            },
            abrir_socket: Some(Arc::clone(socket) as Arc<dyn AbrirSocket>),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    let config = ServerConfig::a_partir_de(&http.url("/")).expect("endereço");
    nucleo.servidor().salvar(config).expect("servidor");
    http.responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
    rt.block_on(nucleo.autenticacao().entrar("ana.souza", SENHA))
        .expect("login aceito");
    nucleo
}

fn argumentos(lista: &[&str]) -> Vec<String> {
    lista.iter().map(|a| (*a).to_string()).collect()
}

fn principal(ui: &Ui) -> ComponentId {
    FrmPrincipal::components(ui).expect("form principal").form.id
}

/// O que a plataforma faz no `run` do Aylis: abre o form principal (a janela nasce depois, e
/// pergunta se nasce escondida).
fn abrir_como_a_plataforma(ui: &mut Ui) -> ComponentId {
    let form = principal(ui);
    ui.show(form).expect("abre");
    ui.process_posted();
    form
}

/// Os pedidos à janela `form` desde a última olhada.
fn pedidos(ui: &mut Ui, form: ComponentId) -> Vec<WindowCommand> {
    ui.take_window_commands()
        .into_iter()
        .filter(|&(f, _)| f == form)
        .map(|(_, c)| c)
        .collect()
}

fn janela_a_mostra(nucleo: &Nucleo) -> bool {
    nucleo.uso().situacao().atual().janela_a_mostra
}

#[test]
fn com_o_minimizado_a_janela_nasce_escondida_na_bandeja_e_o_clique_a_traz() {
    let rt = runtime();
    let http = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &http, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let avisos = instalar_as_notificacoes(ui);

    // O `main`: os argumentos antes do `run`.
    usar_os_argumentos(ui, &ArgumentosDoApp::ler(&argumentos(&["--minimizado"])));
    let form = abrir_como_a_plataforma(ui);
    assert!(ui.is_open(form), "o form abre (a bandeja, o socket e os avisos seguem)");
    assert!(ui.take_start_hidden(form), "a janela nasce escondida");
    assert!(
        !pedidos(ui, form).contains(&WindowCommand::Show),
        "nada pede a janela à mostra"
    );
    assert!(
        !janela_a_mostra(&nucleo),
        "a presença e a recarga como as da janela na bandeja"
    );
    assert!(
        avisos.borrow().is_empty(),
        "sem o aviso da primeira vez na bandeja: quem pediu foi a pessoa"
    );

    // O clique no ícone traz a janela.
    let bandeja = FrmPrincipal::components(ui).expect("principal").trayIcone.id;
    ui.fire(bandeja, "on_click", &EventArgs::None);
    assert!(pedidos(ui, form).contains(&WindowCommand::Show));
    assert!(janela_a_mostra(&nucleo), "à mostra, a presença volta ativa");
}

#[test]
fn sem_o_minimizado_a_janela_abre_como_sempre() {
    let rt = runtime();
    let http = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &http, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;

    for outros in [&[][..], &["--outro"], &["--MINIMIZADO"], &["minimizado"]] {
        usar_os_argumentos(ui, &ArgumentosDoApp::ler(&argumentos(outros)));
        assert!(!ui.take_start_hidden(principal(ui)), "{outros:?}");
    }
    let form = abrir_como_a_plataforma(ui);
    assert!(!ui.take_start_hidden(form), "a janela nasce à mostra");
    assert!(janela_a_mostra(&nucleo));
}

#[test]
fn outra_instancia_com_o_minimizado_deixa_a_janela_onde_esta() {
    let mut app = conversa::app().expect("o app abre");
    let ui = &mut app.ui;
    usar_os_argumentos(ui, &ArgumentosDoApp::ler(&argumentos(&["--minimizado"])));
    let form = abrir_como_a_plataforma(ui);
    let _ = pedidos(ui, form);

    // O iniciar com o Windows de novo, com o app aberto na bandeja: a janela não vem.
    abrir_de_novo(ui, argumentos(&["--minimizado"]));
    assert!(pedidos(ui, form).is_empty(), "a janela fica na bandeja");

    // Abrir o Conversa de novo (sem argumentos) a traz.
    abrir_de_novo(ui, Vec::new());
    assert!(pedidos(ui, form).contains(&WindowCommand::Show));
}
