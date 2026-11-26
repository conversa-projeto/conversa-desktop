//! Teste da 2.2 (`TODO.md`, FC-200, AUT-01): a tela de login sem janela, com o servidor falso do
//! `conversa-testes` (nada sai da máquina).
//!
//! - sem sessão, a janela mostra o login no lugar da barra e das seções, com o servidor atual;
//! - em branco, o aviso aparece sem ir ao servidor;
//! - entrar mostra "Entrando...", trava o cartão e passa à conta; a senha não vai ao disco;
//! - a recusa aparece no cartão, e o botão volta;
//! - o Enter no usuário passa à senha, e na senha entra;
//! - com a sessão guardada, a janela vai direto à conta; sem ela, o último login vem no campo e o
//!   foco na senha;
//! - o "Trocar" abre o assistente com o servidor atual, e fechá-lo não fecha o app.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::core::{ComponentId, EventArgs, Key, KeyEvent, Modifiers, Ui};
use conversa::generated::{Edit, FrmLogin, FrmLoginComponents, FrmPrincipal, FrmServidor};
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, fixtures};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-da-tela-de-login";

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

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime")
}

/// O núcleo com as preferências e o cofre na `pasta` (abrir de novo com a mesma pasta é reabrir o
/// app) e o servidor falso salvo.
fn nucleo(rt: &tokio::runtime::Runtime, pasta: &Path, servidor: &ServidorHttpFalso) -> Nucleo {
    let preferencias = Arc::new(PreferenciasStore::abrir(pasta.join("preferencias.json")).expect("preferências"));
    let sessao = Arc::new(SessaoStore::novo(pasta.join("sessao.dat"), CifradorFalso));
    let nucleo = Nucleo::montar(
        rt.handle().clone(),
        ConfigDoNucleo {
            preferencias: Some(preferencias),
            sessao: Some(sessao),
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    if nucleo.servidor().atual().is_none() {
        let config = ServerConfig::a_partir_de(&servidor.url("/")).expect("endereço");
        nucleo.servidor().salvar(config).expect("servidor");
    }
    // O `GET /cadastro` que o login faz ao abrir (2.5) e o `GET /conversas` da lista (2.6) têm as
    // respostas deles, fora da fila.
    servidor.despachar(|r| match r.caminho() {
        "/api/cadastro" => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
        "/api/conversas" => Some(RespostaFalsa::json(200, "[]")),
        _ => None,
    });
    nucleo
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

/// O login embutido na janela principal, se estiver lá.
fn login(ui: &Ui) -> Option<FrmLoginComponents> {
    let principal = FrmPrincipal::components(ui)?;
    let raiz = *ui.children(principal.pnlEntrada.id).first()?;
    FrmLogin::components_of(ui, raiz)
}

/// A conta à mostra: a barra e as seções, sem o login.
fn na_conta(ui: &Ui) -> bool {
    FrmPrincipal::components(ui)
        .is_some_and(|c| c.pnlBarra.visible(ui) && c.tabSecoes.visible(ui) && !c.pnlEntrada.visible(ui))
        && login(ui).is_none()
}

/// Como a pessoa digitando: o texto muda e o `on_change` dispara.
fn digitar(ui: &mut Ui, campo: Edit, texto: &str) {
    campo.set_text(ui, texto);
    ui.fire(campo.id, "on_change", &EventArgs::None);
    ui.process_posted();
}

fn enter(ui: &mut Ui, janela: ComponentId) {
    ui.key_down(
        janela,
        KeyEvent {
            key: Key::Enter,
            modifiers: Modifiers::default(),
            repeat: false,
            ..KeyEvent::default()
        },
    );
    ui.process_posted();
}

#[test]
fn sem_sessao_a_janela_mostra_o_login_no_lugar_das_secoes() {
    let rt = runtime();
    let servidor = rt.block_on(ServidorHttpFalso::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let mut app = conversa::app_com(nucleo(&rt, pasta.path(), &servidor)).expect("o app abre");
    let ui = &mut app.ui;
    let principal = abrir_principal(ui);

    let p = FrmPrincipal::components(ui).expect("principal");
    assert!(p.pnlEntrada.visible(ui));
    assert!(
        !p.pnlBarra.visible(ui) && !p.tabSecoes.visible(ui),
        "sem conta, sem as seções"
    );
    let c = login(ui).expect("o login embutido");
    assert!(esperar(ui, |ui| c.lblServidor.text(ui) == "Servidor: 127.0.0.1"));
    assert_eq!(c.lblTitulo.text(ui), "Conversa");
    assert_eq!(c.edtUsuario.text(ui), "", "sem login guardado, o campo vem vazio");
    assert_eq!(ui.focused(principal), Some(c.edtUsuario.id), "o foco começa no usuário");
    assert_eq!(c.btnEntrar.text(ui), "Entrar");
    assert!(!c.pnlErro.visible(ui));
}

#[test]
fn em_branco_avisa_sem_ir_ao_servidor() {
    let rt = runtime();
    let servidor = rt.block_on(ServidorHttpFalso::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let mut app = conversa::app_com(nucleo(&rt, pasta.path(), &servidor)).expect("o app abre");
    let ui = &mut app.ui;
    abrir_principal(ui);
    let c = login(ui).expect("o login");

    digitar(ui, c.edtUsuario, "ana.souza");
    assert!(ui.click(c.btnEntrar.id));
    assert!(esperar(ui, |ui| c.pnlErro.visible(ui)
        && c.lblErro.text(ui) == "Informe o usuário e a senha."));
    // Digitar tira o aviso.
    digitar(ui, c.edtSenha, "x");
    assert!(esperar(ui, |ui| !c.pnlErro.visible(ui)));
    assert!(servidor.recebidas_em("POST", "/api/login").is_empty());
}

#[test]
fn entrar_mostra_entrando_e_passa_a_conta() {
    let rt = runtime();
    let servidor = rt.block_on(ServidorHttpFalso::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(&rt, pasta.path(), &servidor);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_principal(ui);
    let c = login(ui).expect("o login");

    // A resposta demora: dá para ver o cartão esperando.
    servidor.responder(RespostaFalsa::json(200, &fixtures::ler("login.json")).com_atraso(Duration::from_millis(300)));
    digitar(ui, c.edtUsuario, "ana.souza");
    digitar(ui, c.edtSenha, SENHA);
    assert!(ui.click(c.btnEntrar.id));
    assert!(esperar(ui, |ui| c.btnEntrar.text(ui) == "Entrando..."));
    assert!(!c.btnEntrar.enabled(ui) && !c.edtUsuario.enabled(ui) && !c.edtSenha.enabled(ui));

    assert!(esperar(ui, na_conta), "a conta à mostra");
    let p = FrmPrincipal::components(ui).expect("principal");
    assert!(p.btnChat.checked(ui), "começa no Chat");
    assert!(nucleo.sessao().atual().is_some(), "a sessão guardada");
    assert_eq!(servidor.recebidas_em("POST", "/api/login").len(), 1);
    for arquivo in ["preferencias.json", "sessao.dat"] {
        let bruto = std::fs::read(pasta.path().join(arquivo)).expect("o arquivo existe");
        assert!(!String::from_utf8_lossy(&bruto).contains(SENHA), "a senha no {arquivo}");
    }
}

#[test]
fn a_recusa_aparece_no_cartao_e_o_botao_volta() {
    let rt = runtime();
    let servidor = rt.block_on(ServidorHttpFalso::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(&rt, pasta.path(), &servidor);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_principal(ui);
    let c = login(ui).expect("o login");

    servidor.responder(RespostaFalsa::json(401, r#"{"error":"Senha incorreta!"}"#));
    digitar(ui, c.edtUsuario, "ana.souza");
    digitar(ui, c.edtSenha, "errada");
    assert!(ui.click(c.btnEntrar.id));
    assert!(
        esperar(ui, |ui| c.pnlErro.visible(ui)
            && c.lblErro.text(ui) == "Senha incorreta!"),
        "{}",
        c.lblErro.text(ui)
    );
    assert_eq!(ui.color_name(c.lblErro.id, "color"), Some("erro"));
    assert!(c.btnEntrar.enabled(ui));
    assert_eq!(c.btnEntrar.text(ui), "Entrar");
    assert!(login(ui).is_some(), "continua no login");
    assert!(nucleo.sessao().atual().is_none());
}

#[test]
fn o_enter_no_usuario_passa_a_senha_e_na_senha_entra() {
    let rt = runtime();
    let servidor = rt.block_on(ServidorHttpFalso::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let mut app = conversa::app_com(nucleo(&rt, pasta.path(), &servidor)).expect("o app abre");
    let ui = &mut app.ui;
    let principal = abrir_principal(ui);
    let c = login(ui).expect("o login");

    digitar(ui, c.edtUsuario, "ana.souza");
    enter(ui, principal);
    assert_eq!(
        ui.focused(principal),
        Some(c.edtSenha.id),
        "a senha em branco: o foco passa a ela"
    );
    assert!(servidor.recebidas_em("POST", "/api/login").is_empty());

    servidor.responder(RespostaFalsa::json(401, r#"{"error":"Senha incorreta!"}"#));
    digitar(ui, c.edtSenha, "errada");
    enter(ui, principal);
    assert!(esperar(ui, |ui| c.lblErro.text(ui) == "Senha incorreta!"));
    assert_eq!(servidor.recebidas_em("POST", "/api/login").len(), 1);
}

#[test]
fn com_a_sessao_guardada_vai_direto_a_conta_e_sem_ela_o_login_lembra_o_usuario() {
    let rt = runtime();
    let servidor = rt.block_on(ServidorHttpFalso::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    {
        let primeiro = nucleo(&rt, pasta.path(), &servidor);
        servidor.responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
        rt.block_on(primeiro.autenticacao().entrar("Ana.Souza", SENHA))
            .expect("login");
    }

    // Reabrir o app: a sessão volta do cofre, e a janela vai direto à conta.
    let mut app = conversa::app_com(nucleo(&rt, pasta.path(), &servidor)).expect("o app abre");
    abrir_principal(&mut app.ui);
    assert!(na_conta(&app.ui));
    drop(app);
    assert_eq!(
        servidor.recebidas_em("POST", "/api/login").len(),
        1,
        "sem login de novo"
    );

    // Sem a sessão (o cofre de outra conta do Windows): o login, com o último usuário no campo e o
    // foco na senha.
    std::fs::remove_file(pasta.path().join("sessao.dat")).expect("apaga o cofre");
    let mut app = conversa::app_com(nucleo(&rt, pasta.path(), &servidor)).expect("o app abre");
    let ui = &mut app.ui;
    let principal = abrir_principal(ui);
    let c = login(ui).expect("o login");
    assert_eq!(c.edtUsuario.text(ui), "Ana.Souza");
    assert_eq!(ui.focused(principal), Some(c.edtSenha.id));
}

#[test]
fn o_trocar_abre_o_assistente_com_o_servidor_atual() {
    let rt = runtime();
    let servidor = rt.block_on(ServidorHttpFalso::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let mut app = conversa::app_com(nucleo(&rt, pasta.path(), &servidor)).expect("o app abre");
    let ui = &mut app.ui;
    let principal = abrir_principal(ui);
    let c = login(ui).expect("o login");

    assert!(ui.click(c.btnTrocarServidor.id));
    ui.process_posted();
    let assistente = FrmServidor::get(ui).map(|f| f.form.id).expect("o assistente abriu");
    let a = FrmServidor::components_of(ui, assistente).expect("componentes");
    assert_eq!(a.edtEndereco.text(ui), servidor.url("/"));

    // Fechar sem salvar volta ao login, sem fechar o app.
    ui.key_down(
        assistente,
        KeyEvent {
            key: Key::Escape,
            modifiers: Modifiers::default(),
            repeat: false,
            ..KeyEvent::default()
        },
    );
    ui.process_posted();
    assert!(!ui.contains(assistente));
    assert!(ui.is_open(principal), "o app continua aberto");
    assert!(login(ui).is_some());
}
