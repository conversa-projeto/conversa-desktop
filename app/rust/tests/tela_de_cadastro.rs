//! Teste da 2.5 (`TODO.md`, FC-203, AUT-02): o cadastro sem janela, com o servidor falso do
//! `conversa-testes` (nada sai da máquina).
//!
//! - o "Criar conta" do login abre o cadastro no lugar dele, e o "Já tem conta? Entrar" volta;
//! - com o cadastro fechado no servidor, o "Criar conta" some;
//! - as conferências e as recusas aparecem no cartão ("E-mail já cadastrado.");
//! - o Enter passa de campo em campo e, na senha, cadastra;
//! - a conta criada volta ao login com o usuário no campo, o foco na senha e "Conta criada com
//!   sucesso!", sem entrar.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::core::{ComponentId, EventArgs, Key, KeyEvent, Modifiers, Ui};
use conversa::generated::{Edit, FrmCadastro, FrmCadastroComponents, FrmLogin, FrmLoginComponents, FrmPrincipal};
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, fixtures};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-da-tela-de-cadastro";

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

/// O núcleo com as preferências e o cofre na `pasta`, o servidor falso salvo e o `GET /cadastro`
/// respondendo `aberto`, fora da fila dos outros pedidos.
fn nucleo(rt: &tokio::runtime::Runtime, pasta: &Path, servidor: &ServidorHttpFalso, aberto: bool) -> Nucleo {
    let nucleo = Nucleo::montar(
        rt.handle().clone(),
        ConfigDoNucleo {
            preferencias: Some(Arc::new(
                PreferenciasStore::abrir(pasta.join("preferencias.json")).expect("preferências"),
            )),
            sessao: Some(Arc::new(SessaoStore::novo(pasta.join("sessao.dat"), CifradorFalso))),
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    let config = ServerConfig::a_partir_de(&servidor.url("/")).expect("endereço");
    nucleo.servidor().salvar(config).expect("servidor");
    let corpo = format!(r#"{{"aberto":{aberto}}}"#);
    servidor.despachar(move |r| match r.caminho() {
        "/api/cadastro" => Some(RespostaFalsa::json(200, &corpo)),
        // A lista de conversas (2.6), quando a conta aparece.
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

/// O form embutido no `pnlEntrada` da janela principal.
fn entrada(ui: &Ui) -> Option<ComponentId> {
    let principal = FrmPrincipal::components(ui)?;
    ui.children(principal.pnlEntrada.id).first().copied()
}

fn login(ui: &Ui) -> Option<FrmLoginComponents> {
    FrmLogin::components_of(ui, entrada(ui)?)
}

fn cadastro(ui: &Ui) -> Option<FrmCadastroComponents> {
    FrmCadastro::components_of(ui, entrada(ui)?)
}

fn digitar(ui: &mut Ui, campo: Edit, texto: &str) {
    campo.set_text(ui, texto);
    ui.fire(campo.id, "on_change", &EventArgs::None);
    ui.process_posted();
}

fn clicar(ui: &mut Ui, botao: ComponentId) {
    ui.fire(botao, "on_click", &EventArgs::None);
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

/// O aviso do cartão do cadastro (vazio sem aviso à mostra).
fn aviso(ui: &Ui) -> String {
    cadastro(ui)
        .filter(|c| c.pnlErro.visible(ui))
        .map(|c| c.lblErro.text(ui))
        .unwrap_or_default()
}

/// Abre o cadastro pelo "Criar conta" do login.
fn abrir_cadastro(ui: &mut Ui) -> FrmCadastroComponents {
    let l = login(ui).expect("o login");
    assert_eq!(l.btnCriarConta.text(ui), "Não tem conta? Criar conta");
    clicar(ui, l.btnCriarConta.id);
    cadastro(ui).expect("o cadastro no lugar do login")
}

fn preencher(ui: &mut Ui, c: &FrmCadastroComponents, email: &str, senha: &str) {
    digitar(ui, c.edtNome, "Ana Nova");
    digitar(ui, c.edtUsuario, "ana.nova");
    digitar(ui, c.edtEmail, email);
    digitar(ui, c.edtSenha, senha);
}

#[test]
fn o_criar_conta_abre_o_cadastro_e_o_ja_tem_conta_volta_ao_login() {
    let rt = runtime();
    let servidor = rt.block_on(ServidorHttpFalso::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let mut app = conversa::app_com(nucleo(&rt, pasta.path(), &servidor, true)).expect("o app abre");
    let ui = &mut app.ui;
    let principal = abrir_principal(ui);
    assert!(esperar(ui, |ui| login(ui).is_some_and(|l| l.btnCriarConta.visible(ui))));

    let c = abrir_cadastro(ui);
    assert!(login(ui).is_none(), "o login caiu");
    assert_eq!(c.lblSubtitulo.text(ui), "Crie sua conta");
    assert_eq!(c.btnCadastrar.text(ui), "Cadastrar");
    assert_eq!(c.edtSenha.helper(ui), "Pelo menos 4 caracteres.");
    assert_eq!(ui.focused(principal), Some(c.edtNome.id), "o foco começa no nome");
    // Os limites das colunas ficam nos campos (o núcleo corta de novo).
    assert_eq!(
        (
            c.edtNome.max_length(ui),
            c.edtUsuario.max_length(ui),
            c.edtEmail.max_length(ui)
        ),
        (100, 50, 100)
    );

    clicar(ui, c.btnJaTenhoConta.id);
    assert!(esperar(ui, |ui| login(ui).is_some()), "o login de volta");
    assert!(cadastro(ui).is_none());
    assert!(servidor.recebidas_em("PUT", "/api/usuario").is_empty());
}

#[test]
fn com_o_cadastro_fechado_o_criar_conta_some() {
    let rt = runtime();
    let servidor = rt.block_on(ServidorHttpFalso::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let mut app = conversa::app_com(nucleo(&rt, pasta.path(), &servidor, false)).expect("o app abre");
    let ui = &mut app.ui;
    abrir_principal(ui);
    assert!(esperar(ui, |ui| login(ui).is_some_and(|l| !l.btnCriarConta.visible(ui))));
    assert_eq!(servidor.recebidas_em("GET", "/api/cadastro").len(), 1);
}

#[test]
fn as_conferencias_e_as_recusas_aparecem_no_cartao() {
    let rt = runtime();
    let servidor = rt.block_on(ServidorHttpFalso::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let mut app = conversa::app_com(nucleo(&rt, pasta.path(), &servidor, true)).expect("o app abre");
    let ui = &mut app.ui;
    abrir_principal(ui);
    let c = abrir_cadastro(ui);

    clicar(ui, c.btnCadastrar.id);
    assert!(esperar(ui, |ui| aviso(ui) == "Preencha todos os campos."));
    preencher(ui, &c, "ana.nova", SENHA);
    assert!(esperar(ui, |ui| aviso(ui).is_empty()), "digitar tira o aviso");
    clicar(ui, c.btnCadastrar.id);
    assert!(esperar(ui, |ui| aviso(ui) == "Informe um e-mail válido."));
    digitar(ui, c.edtEmail, "ana.nova@exemplo.test");
    digitar(ui, c.edtSenha, "123");
    clicar(ui, c.btnCadastrar.id);
    assert!(esperar(ui, |ui| aviso(ui) == "A senha deve ter pelo menos 4 caracteres."));
    assert!(
        servidor.recebidas_em("PUT", "/api/usuario").is_empty(),
        "nada foi ao servidor"
    );

    // O e-mail repetido (o 500 do Postgres) e o login repetido.
    digitar(ui, c.edtSenha, SENHA);
    servidor.responder(
        RespostaFalsa::json(
            500,
            r#"{"error":"duplicate key value violates unique constraint \"usuario_email_key\""}"#,
        )
        .com_atraso(Duration::from_millis(300)),
    );
    clicar(ui, c.btnCadastrar.id);
    assert!(esperar(ui, |ui| c.btnCadastrar.text(ui) == "Cadastrando..."));
    assert!(!c.btnCadastrar.enabled(ui) && !c.edtEmail.enabled(ui) && !c.btnJaTenhoConta.enabled(ui));
    assert!(
        esperar(ui, |ui| aviso(ui) == "E-mail já cadastrado."),
        "{:?}",
        aviso(ui)
    );
    assert_eq!(c.btnCadastrar.text(ui), "Cadastrar");
    assert!(c.btnCadastrar.enabled(ui));

    servidor.responder(RespostaFalsa::json(400, r#"{"error":"Login já cadastrado!"}"#));
    clicar(ui, c.btnCadastrar.id);
    assert!(esperar(ui, |ui| aviso(ui) == "Login já cadastrado!"), "{:?}", aviso(ui));
    assert!(cadastro(ui).is_some(), "a recusa fica no cadastro");
    assert_eq!(servidor.recebidas_em("PUT", "/api/usuario").len(), 2);
}

#[test]
fn o_enter_passa_de_campo_e_a_conta_criada_volta_ao_login_com_o_aviso() {
    let rt = runtime();
    let servidor = rt.block_on(ServidorHttpFalso::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(&rt, pasta.path(), &servidor, true);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = abrir_principal(ui);
    let c = abrir_cadastro(ui);

    digitar(ui, c.edtNome, "Ana Nova");
    enter(ui, principal);
    assert_eq!(ui.focused(principal), Some(c.edtUsuario.id));
    digitar(ui, c.edtUsuario, "ana.nova");
    enter(ui, principal);
    assert_eq!(ui.focused(principal), Some(c.edtEmail.id));
    digitar(ui, c.edtEmail, "ana.nova@exemplo.test");
    enter(ui, principal);
    assert_eq!(ui.focused(principal), Some(c.edtSenha.id));
    assert!(servidor.recebidas_em("PUT", "/api/usuario").is_empty());

    servidor.responder(RespostaFalsa::json(200, &fixtures::ler("usuario.json")));
    digitar(ui, c.edtSenha, SENHA);
    enter(ui, principal);

    // De volta ao login, com o usuário da conta nova, o foco na senha e o aviso de sucesso.
    assert!(esperar(ui, |ui| login(ui).is_some()), "o login no lugar do cadastro");
    let l = login(ui).expect("o login");
    assert_eq!(l.edtUsuario.text(ui), "ana.nova");
    assert_eq!(ui.focused(principal), Some(l.edtSenha.id));
    assert!(esperar(ui, |ui| l.pnlSucesso.visible(ui)), "o aviso de sucesso");
    assert_eq!(l.lblSucesso.text(ui), "Conta criada com sucesso!");
    assert!(!l.pnlErro.visible(ui));
    // A conta nova não entra sozinha, e a senha não ficou no campo do login.
    assert!(nucleo.sessao().atual().is_none());
    assert!(servidor.recebidas_em("POST", "/api/login").is_empty());
    assert_eq!(l.edtSenha.text(ui), "");
    // O aviso some quando a pessoa digita a senha.
    digitar(ui, l.edtSenha, "x");
    assert!(esperar(ui, |ui| !l.pnlSucesso.visible(ui)));

    let pedidos = servidor.recebidas_em("PUT", "/api/usuario");
    assert_eq!(pedidos.len(), 1);
    let corpo: serde_json::Value = serde_json::from_str(pedidos[0].corpo_texto().expect("corpo")).expect("JSON");
    assert_eq!(corpo["login"], "ana.nova");
    assert_eq!(corpo["email"], "ana.nova@exemplo.test");
}
