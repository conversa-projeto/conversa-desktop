//! Teste da 2.4 (`TODO.md`, FC-202, AUT-03, AUT-05): o fim da sessão na janela, sem janela de
//! verdade e com o servidor falso do `conversa-testes` (nada sai da máquina).
//!
//! - o "Sair da conta" do pé das Configurações volta ao login, sem aviso;
//! - o 401 volta ao login com "Sua sessão expirou. Entre novamente.", que some ao digitar;
//! - perto do `exp`, a notificação "Sua sessão vence às hh:mm".

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::core::{ComponentId, EventArgs, Ui};
use conversa::generated::{Edit, FrmLogin, FrmLoginComponents, FrmPrincipal};
use conversa::telas::principal::hora_local;
use conversa_dados::{ConfigDoNucleo, ConfigDoVencimento, Nucleo};
use conversa_modelo::Segredo;
use conversa_modelo::sessao::Sessao;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RelogioControlado, RespostaFalsa, ServidorHttpFalso, fixtures};
use time::OffsetDateTime;

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-do-fim-da-sessao";
/// Um JWT de mentira com `exp` 1794330300 (2026-11-10 17:05 UTC); a assinatura é do servidor.
const TOKEN_QUE_VENCE: &str = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiI3IiwiZXhwIjoxNzk0MzMwMzAwfQ.YXNzaW5hdHVyYQ";
const EXP: i64 = 1_794_330_300;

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

/// O núcleo com as preferências e o cofre na `pasta`, o servidor falso salvo e o `relogio`.
fn nucleo(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    servidor: &ServidorHttpFalso,
    relogio: &RelogioControlado,
) -> Nucleo {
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
            relogio: Some(Arc::new(relogio.clone())),
            vencimento: ConfigDoVencimento {
                conferir_a_cada: Duration::from_millis(20),
                ..ConfigDoVencimento::default()
            },
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    let config = ServerConfig::a_partir_de(&servidor.url("/")).expect("endereço");
    nucleo.servidor().salvar(config).expect("servidor");
    // O `GET /cadastro` que o login faz ao abrir (2.5) e o `GET /conversas` da lista (2.6) têm as
    // respostas deles, fora da fila.
    servidor.despachar(|r| match r.caminho() {
        "/api/cadastro" => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
        "/api/conversas" => Some(RespostaFalsa::json(200, "[]")),
        _ => None,
    });
    nucleo
}

fn relogio_em(segundos: i64) -> RelogioControlado {
    RelogioControlado::em(OffsetDateTime::from_unix_timestamp(segundos).expect("data"))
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

fn login(ui: &Ui) -> Option<FrmLoginComponents> {
    let principal = FrmPrincipal::components(ui)?;
    let raiz = *ui.children(principal.pnlEntrada.id).first()?;
    FrmLogin::components_of(ui, raiz)
}

fn na_conta(ui: &Ui) -> bool {
    FrmPrincipal::components(ui)
        .is_some_and(|c| c.pnlBarra.visible(ui) && c.tabSecoes.visible(ui) && !c.pnlEntrada.visible(ui))
        && login(ui).is_none()
}

fn no_login(ui: &Ui) -> bool {
    FrmPrincipal::components(ui).is_some_and(|c| c.pnlEntrada.visible(ui) && !c.pnlBarra.visible(ui))
        && login(ui).is_some()
}

/// O aviso do cartão de login (vazio sem aviso à mostra).
fn aviso_do_login(ui: &Ui) -> String {
    login(ui)
        .filter(|l| l.pnlErro.visible(ui))
        .map(|l| l.lblErro.text(ui))
        .unwrap_or_default()
}

fn digitar(ui: &mut Ui, campo: Edit, texto: &str) {
    campo.set_text(ui, texto);
    ui.fire(campo.id, "on_change", &EventArgs::None);
    ui.process_posted();
}

/// Entra pelo núcleo (o login da *fixture*), antes de abrir a janela.
fn entrar(rt: &tokio::runtime::Runtime, nucleo: &Nucleo, servidor: &ServidorHttpFalso) {
    servidor.responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
    rt.block_on(nucleo.autenticacao().entrar("ana.souza", SENHA))
        .expect("login aceito");
}

#[test]
fn sair_da_conta_nas_configuracoes_volta_ao_login_sem_aviso() {
    let rt = runtime();
    let servidor = rt.block_on(ServidorHttpFalso::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(&rt, pasta.path(), &servidor, &relogio_em(EXP));
    entrar(&rt, &nucleo, &servidor);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_principal(ui);
    assert!(esperar(ui, na_conta), "com a sessão, a conta");

    let p = FrmPrincipal::components(ui).expect("principal");
    ui.fire(p.btnConfiguracoes.id, "on_click", &EventArgs::None);
    ui.process_posted();
    assert_eq!(p.btnSairDaConta.text(ui), "Sair da conta");
    ui.fire(p.btnSairDaConta.id, "on_click", &EventArgs::None);

    assert!(esperar(ui, no_login), "o login no lugar da conta");
    assert!(nucleo.sessao().atual().is_none());
    assert_eq!(aviso_do_login(ui), "", "sair não é sessão expirada");
    let l = login(ui).expect("login");
    assert_eq!(l.edtUsuario.text(ui), "ana.souza", "o último login fica no campo");
}

#[test]
fn o_401_volta_ao_login_com_o_aviso_de_sessao_expirada() {
    let rt = runtime();
    let servidor = rt.block_on(ServidorHttpFalso::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(&rt, pasta.path(), &servidor, &relogio_em(EXP));
    entrar(&rt, &nucleo, &servidor);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_principal(ui);
    assert!(esperar(ui, na_conta));

    servidor.responder(RespostaFalsa::json(401, r#"{"error":"Token inválido ou expirado"}"#));
    let _ = rt.block_on(nucleo.api().minhas_permissoes());

    assert!(esperar(ui, no_login), "o login no lugar da conta");
    assert!(
        esperar(ui, |ui| aviso_do_login(ui) == "Sua sessão expirou. Entre novamente."),
        "o aviso: {:?}",
        aviso_do_login(ui)
    );
    // O aviso some quando a pessoa começa a digitar.
    let l = login(ui).expect("login");
    digitar(ui, l.edtSenha, "x");
    assert!(esperar(ui, |ui| aviso_do_login(ui).is_empty()));
    // Nunca entra sozinho de novo (S14).
    assert_eq!(servidor.recebidas_em("POST", "/api/login").len(), 1);
}

#[test]
fn perto_do_exp_a_notificacao_avisa_a_hora_em_que_a_sessao_vence() {
    let rt = runtime();
    let servidor = rt.block_on(ServidorHttpFalso::subir());
    let pasta = tempfile::tempdir().expect("pasta");
    // A 10 min do `exp`: já dentro dos 15 min do aviso.
    let nucleo = nucleo(&rt, pasta.path(), &servidor, &relogio_em(EXP - 10 * 60));
    rt.block_on(nucleo.sessao().salvar(Sessao {
        token: Segredo::new(TOKEN_QUE_VENCE),
        usuario_id: 7,
        nome: "Ana Souza".into(),
        email: None,
        telefone: None,
        avatar_identificador: None,
        dispositivo_id: Some(12),
    }));
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_principal(ui);

    let vence = OffsetDateTime::from_unix_timestamp(EXP).expect("data");
    let esperado = format!(
        "Sua sessão vence às {}",
        hora_local(vence, conversa_registro::fuso_local(vence))
    );
    assert!(
        esperar(ui, |ui| FrmPrincipal::components(ui)
            .is_some_and(|c| c.ntfSessao.text(ui) == esperado)),
        "a notificação: {:?}",
        FrmPrincipal::components(ui).map(|c| c.ntfSessao.text(ui))
    );
    assert!(na_conta(ui), "o aviso não tira a pessoa da conta");
}
