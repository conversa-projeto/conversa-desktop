//! Teste da 2.19 (`TODO.md`, FC-227, DSK-03, DSK-04): a bandeja e o encerramento com a janela de
//! verdade do app, sem janela do Windows, com o banco em memória, o servidor falso e o socket falso
//! do `conversa-testes` (nada sai da máquina). A notificação do Windows é um serviço falso.
//!
//! - o X (o `ui.close`, que a plataforma chama no X e no Alt+F4) esconde a janela na bandeja: o
//!   form continua aberto, a presença vai inativa, o socket segue aberto, e na primeira vez o
//!   aviso de onde o Conversa ficou (a marca vai às preferências); o segundo X não avisa;
//! - o clique no ícone traz a janela de volta; o "Sair do Conversa" fecha de verdade;
//! - com o "fechar para a bandeja" desligado, o X fecha o app;
//! - a dica do ícone diz quantas não lidas, e o fim da sessão a volta ao nome.

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::core::platform::{NotificationService, SystemNotification};
use aylis::core::{ComponentId, EventArgs, Ui, WindowCommand};
use conversa::generated::FrmPrincipal;
use conversa::telas::principal::ligacao::MENU_SAIR;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_modelo::aviso::total_de_nao_lidas;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, ConfigTempoReal};
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{ConexaoFalsa, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-da-bandeja";
const AVISO: &str = "O Conversa continua aberto na bandeja. Para sair, clique com o botão direito no ícone e escolha “Sair do Conversa”.";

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

/// As notificações do Windows que o app pediu (o número e o texto de cada uma).
type Avisos = Rc<RefCell<Vec<(u32, String)>>>;

struct NotificacoesFalsas(Avisos);

impl NotificationService for NotificacoesFalsas {
    fn notify(&mut self, notificacao: &SystemNotification) -> Result<(), String> {
        self.0.borrow_mut().push((notificacao.id, notificacao.body.clone()));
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

/// A próxima conexão do socket, com o login dela.
fn conexao(rt: &tokio::runtime::Runtime, socket: &SocketFalso) -> ConexaoFalsa {
    rt.block_on(async {
        let mut conexao = tokio::time::timeout(PRAZO, socket.proxima())
            .await
            .expect("o socket abre");
        let login = conexao.texto().await;
        assert!(login.contains(r#""tipo":1"#), "o login do socket: {login}");
        conexao
    })
}

fn esperar(ui: &mut Ui, pronto: impl Fn(&Ui) -> bool) -> bool {
    let inicio = Instant::now();
    loop {
        ui.process_posted();
        if pronto(ui) {
            return true;
        }
        if inicio.elapsed() > PRAZO {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn abrir_principal(ui: &mut Ui) -> ComponentId {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    principal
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

fn aviso_visto_no_arquivo(pasta: &Path) -> bool {
    let inicio = Instant::now();
    while inicio.elapsed() < PRAZO {
        let gravadas = PreferenciasStore::abrir(pasta.join("preferencias.json")).expect("preferências");
        if gravadas.ler().aviso_da_bandeja_visto {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    false
}

fn dica(ui: &Ui) -> String {
    FrmPrincipal::components(ui)
        .map(|c| c.trayIcone.hint(ui))
        .unwrap_or_default()
}

#[test]
fn o_x_esconde_na_bandeja_avisa_uma_vez_e_o_sair_fecha_o_app() {
    let rt = runtime();
    let http = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &http, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let avisos = instalar_as_notificacoes(ui);
    let principal = abrir_principal(ui);
    let _ws = conexao(&rt, &socket);
    let _ = pedidos(ui, principal);
    assert!(janela_a_mostra(&nucleo));

    // O X: a janela some na bandeja, e o form (e o app) continua aberto.
    assert!(!ui.close(principal), "o X não fecha");
    assert!(ui.is_open(principal));
    assert!(!ui.close_requested(), "o app segue");
    assert_eq!(pedidos(ui, principal), [WindowCommand::Hide]);
    assert!(!janela_a_mostra(&nucleo), "escondida, a minha presença vai inativa");
    // Na primeira vez, o aviso pela notificação do Windows, e a marca vai ao arquivo.
    assert_eq!(avisos.borrow().as_slice(), [(2, AVISO.to_string())]);
    assert!(
        aviso_visto_no_arquivo(pasta.path()),
        "a marca do aviso não foi guardada"
    );
    // O socket segue aberto (dentro da regra D14): nenhuma conexão nova, a de antes viva.
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!((socket.pedidas(), socket.abertas()), (1, 1));

    // O clique no ícone traz a janela de volta.
    let bandeja = FrmPrincipal::components(ui).expect("principal").trayIcone.id;
    ui.fire(bandeja, "on_click", &EventArgs::None);
    assert!(pedidos(ui, principal).contains(&WindowCommand::Show));
    assert!(janela_a_mostra(&nucleo), "à mostra, a presença volta ativa");

    // O segundo X esconde de novo, sem outro aviso.
    assert!(!ui.close(principal));
    assert_eq!(pedidos(ui, principal), [WindowCommand::Hide]);
    assert!(!janela_a_mostra(&nucleo));
    assert_eq!(avisos.borrow().len(), 1, "o aviso sai uma vez só");

    // "Sair do Conversa": fecha de verdade, e com o principal o app.
    ui.fire(bandeja, "on_menu", &EventArgs::Text(MENU_SAIR.into()));
    assert!(!ui.is_open(principal), "o Sair do Conversa fecha a janela");
    assert!(ui.close_requested(), "e encerra o app");
    assert_eq!(avisos.borrow().len(), 1);
}

#[test]
fn com_o_fechar_para_a_bandeja_desligado_o_x_fecha_o_app() {
    let rt = runtime();
    let http = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    PreferenciasStore::abrir(pasta.path().join("preferencias.json"))
        .expect("preferências")
        .alterar(|p| p.fechar_para_a_bandeja = false)
        .expect("grava");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &http, &socket);
    let mut app = conversa::app_com(nucleo).expect("o app abre");
    let ui = &mut app.ui;
    let avisos = instalar_as_notificacoes(ui);
    let principal = abrir_principal(ui);
    let _ = pedidos(ui, principal);

    assert!(ui.close(principal), "desligado, o X fecha");
    assert!(!ui.is_open(principal));
    assert!(ui.close_requested(), "e encerra o app");
    assert!(!pedidos(ui, principal).contains(&WindowCommand::Hide));
    assert!(avisos.borrow().is_empty(), "sem o aviso da bandeja");
}

#[test]
fn a_dica_da_bandeja_diz_quantas_nao_lidas_e_volta_ao_nome_sem_sessao() {
    let rt = runtime();
    let http = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &http, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let _principal = abrir_principal(ui);

    // A lista da fixture tem não lidas (a arquivada que não conta é do teste do modelo).
    assert!(
        esperar(ui, |ui| dica(ui) != "Conversa"),
        "a dica não mudou: {}",
        dica(ui)
    );
    let total = total_de_nao_lidas(&nucleo.conversas().assinar().borrow());
    assert!(total > 1, "a fixture tem mais de uma não lida: {total}");
    assert_eq!(dica(ui), format!("Conversa — {total} mensagens não lidas"));

    // O fim da sessão esvazia a lista, e a dica volta ao nome.
    rt.block_on(nucleo.sair_da_conta());
    assert!(esperar(ui, |ui| dica(ui) == "Conversa"), "a dica ficou: {}", dica(ui));
}
