//! Teste da 1.13 (`TODO.md`, FC-105, DSK-01): o assistente do servidor sem janela.
//!
//! - sem servidor salvo, a janela principal abre o assistente; fechar sem salvar fecha o app;
//! - com o servidor salvo, ele não abre;
//! - o endereço inválido e o `http://` dão o aviso sem salvar, e o endereço normalizado aparece
//!   embaixo do campo;
//! - uma porta fechada dá "não foi possível conectar", na cor de erro.
//!
//! O "salvar" que dá certo precisa de um servidor Conversa com um certificado confiável: o teste
//! dele é o do ViewModel (`telas::servidor`, com um testador falso) e o ignorado do
//! `conversa-rede` contra o servidor de desenvolvimento.

use std::time::{Duration, Instant};

use aylis::core::{ComponentId, EventArgs, Key, KeyEvent, Modifiers, Ui};
use conversa::generated::{FrmServidor, FrmServidorComponents};
use conversa::telas::servidor::ligacao as servidor;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;

const PRAZO: Duration = Duration::from_secs(10);

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime")
}

/// O núcleo sem servidor, sem preferências gravadas e sem repetir as requisições.
fn nucleo(rt: &tokio::runtime::Runtime) -> Nucleo {
    Nucleo::montar(
        rt.handle().clone(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo")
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

fn tecla(ui: &mut Ui, form: ComponentId, key: Key) {
    ui.key_down(
        form,
        KeyEvent {
            key,
            modifiers: Modifiers::default(),
            repeat: false,
            ..Default::default()
        },
    );
    ui.process_posted();
}

/// O assistente aberto e os componentes dele.
fn assistente(ui: &Ui) -> Option<(ComponentId, FrmServidorComponents)> {
    let form = FrmServidor::get(ui)?.form.id;
    Some((form, FrmServidor::components_of(ui, form)?))
}

/// Como a pessoa digitando: o texto muda e o `on_change` dispara.
fn digitar(ui: &mut Ui, c: &FrmServidorComponents, texto: &str) {
    c.edtEndereco.set_text(ui, texto);
    ui.fire(c.edtEndereco.id, "on_change", &EventArgs::None);
    ui.process_posted();
}

fn abrir_principal(ui: &mut Ui) -> ComponentId {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    principal
}

#[test]
fn sem_servidor_a_janela_principal_abre_o_assistente_e_fechar_sem_salvar_fecha_o_app() {
    let rt = runtime();
    let mut app = conversa::app_com(nucleo(&rt)).expect("o app abre");
    let ui = &mut app.ui;
    let principal = abrir_principal(ui);

    let (form, c) = assistente(ui).expect("o assistente abriu");
    assert_eq!(c.lblTitulo.text(ui), "Endereço do servidor");
    assert_eq!(c.edtEndereco.text(ui), "", "sem servidor salvo, o campo começa vazio");
    assert_eq!(ui.focused(form), Some(c.edtEndereco.id), "o foco começa no campo");

    // O Esc fecha sem salvar: o app fecha junto (sem o servidor, nada funciona).
    tecla(ui, form, Key::Escape);
    assert!(!ui.contains(form), "o assistente fechou e foi liberado");
    assert!(!ui.is_open(principal), "a janela principal fechou");
}

#[test]
fn com_o_servidor_salvo_o_assistente_nao_abre() {
    let rt = runtime();
    let nucleo = nucleo(&rt);
    nucleo
        .servidor()
        .salvar(ServerConfig::a_partir_de("conversa.empresa.com").expect("válido"))
        .expect("salva");
    let mut app = conversa::app_com(nucleo).expect("o app abre");
    let ui = &mut app.ui;
    let principal = abrir_principal(ui);
    assert!(assistente(ui).is_none());
    assert!(ui.is_open(principal));
}

#[test]
fn endereco_invalido_e_http_dao_o_aviso_sem_salvar() {
    let rt = runtime();
    let nucleo = nucleo(&rt);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    servidor::abrir_assistente(ui, |_, _| {}).expect("abre");
    ui.process_posted();
    let (form, c) = assistente(ui).expect("o assistente abriu");

    digitar(ui, &c, "com espaco");
    assert!(esperar(ui, |ui| c.lblNormalizado.text(ui).is_empty()));
    assert!(ui.click(c.btnSalvar.id));
    assert!(esperar(ui, |ui| c.lblAviso.text(ui) == "Endereço inválido."));
    assert_eq!(ui.color_name(c.lblAviso.id, "color"), Some("erro"));

    // Digitar tira o aviso e mostra o endereço como será usado.
    digitar(ui, &c, "http://127.0.0.1:9/api");
    assert!(esperar(ui, |ui| {
        c.lblNormalizado.text(ui) == "Será usado: http://127.0.0.1:9/" && c.lblAviso.text(ui).is_empty()
    }));
    assert!(ui.click(c.btnSalvar.id));
    assert!(
        esperar(ui, |ui| c.lblAviso.text(ui).contains("HTTPS")),
        "{}",
        c.lblAviso.text(ui)
    );
    assert!(ui.contains(form), "o assistente continua aberto");
    assert_eq!(nucleo.servidor().atual(), None, "nada foi salvo");
    assert!(c.btnSalvar.enabled(ui), "os botões voltam");
}

#[test]
fn porta_fechada_da_nao_foi_possivel_conectar() {
    let rt = runtime();
    // Uma porta que acabou de ficar livre: ninguém escuta nela.
    let porta = {
        let ouvinte = std::net::TcpListener::bind("127.0.0.1:0").expect("porta livre");
        ouvinte.local_addr().expect("endereço").port()
    };
    let mut app = conversa::app_com(nucleo(&rt)).expect("o app abre");
    let ui = &mut app.ui;
    servidor::abrir_assistente(ui, |_, _| {}).expect("abre");
    ui.process_posted();
    let (_, c) = assistente(ui).expect("o assistente abriu");

    digitar(ui, &c, &format!("127.0.0.1:{porta}"));
    assert!(ui.click(c.btnTestar.id));
    assert!(
        esperar(ui, |ui| c.lblAviso.text(ui)
            == "Não foi possível conectar. Verifique a rede e o endereço."),
        "{}",
        c.lblAviso.text(ui)
    );
    assert_eq!(ui.color_name(c.lblAviso.id, "color"), Some("erro"));
    assert_eq!(c.btnTestar.text(ui), "Testar conexão");
}
