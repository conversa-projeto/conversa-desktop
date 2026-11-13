//! Teste da 2.30 (`TODO.md`, FC-229, GER-10): ocultar a barra de navegação, com a janela de
//! verdade do app, sem janela do Windows, com o banco em memória, o servidor falso e o socket
//! falso do `conversa-testes` (nada sai da máquina).
//!
//! - o "Ocultar menu" do pé da barra a esconde: as seções vão até a borda, e a aba "Mostrar menu"
//!   fica no pé da borda esquerda, com o foco; a camada da aba não pega os cliques fora dela;
//! - com atividades pendentes, o ponto na aba;
//! - a escolha sobrevive a reabrir o app (outro núcleo, o mesmo arquivo de preferências);
//! - sem sessão, nem a barra nem a aba; a conta de volta, a aba de novo;
//! - o "Mostrar menu" (aqui pelo teclado) traz a barra de volta, e reabrir o app também.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::core::{ComponentId, Key, KeyEvent, PointF, PointerEvent, RectF, Ui};
use conversa::generated::{FrmPrincipal, FrmPrincipalComponents};
use conversa::telas::principal::ligacao::mostrar_atividades;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, ConfigTempoReal};
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-do-menu";
const LARGURA: f32 = 1100.0;
const ALTURA: f32 = 720.0;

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

/// Uma abertura do app: o núcleo com o banco em memória, as preferências e o cofre na `pasta`, o
/// servidor e o socket falsos e a sessão aberta (a Ana, da *fixture* do login).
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
    entrar(rt, &nucleo, http);
    nucleo
}

fn entrar(rt: &tokio::runtime::Runtime, nucleo: &Nucleo, http: &ServidorHttpFalso) {
    http.responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
    rt.block_on(nucleo.autenticacao().entrar("ana.souza", SENHA))
        .expect("login aceito");
}

fn esperar(ui: &mut Ui, pronto: impl Fn(&Ui, &FrmPrincipalComponents) -> bool) -> bool {
    let inicio = Instant::now();
    loop {
        ui.process_posted();
        if let Some(c) = FrmPrincipal::components(ui)
            && pronto(ui, &c)
        {
            return true;
        }
        if inicio.elapsed() > PRAZO {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Abre a janela principal no tamanho de começo do form.
fn abrir_principal(ui: &mut Ui) -> (ComponentId, FrmPrincipalComponents) {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    if let Some(base) = ui.control_mut(principal) {
        base.set_size(LARGURA, ALTURA);
    }
    ui.layout();
    let c = FrmPrincipal::components(ui).expect("principal");
    (principal, c)
}

fn visivel(ui: &Ui, id: ComponentId) -> bool {
    ui.control(id).is_some_and(|c| c.visible())
}

fn lugar(ui: &Ui, id: ComponentId) -> RectF {
    ui.absolute_rect(id).expect("o controle tem lugar")
}

fn meio(r: RectF) -> PointF {
    PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0)
}

/// O clique (descer e subir) no meio do controle, como a pessoa faria.
fn clicar(ui: &mut Ui, form: ComponentId, id: ComponentId) {
    let evento = PointerEvent {
        position: meio(lugar(ui, id)),
        click_count: 1,
        ..Default::default()
    };
    ui.pointer_down(form, evento);
    ui.pointer_up(form, evento);
    ui.layout();
}

fn tecla(ui: &mut Ui, form: ComponentId, key: Key) {
    let evento = KeyEvent {
        key,
        ..Default::default()
    };
    ui.key_down(form, evento);
    ui.key_up(form, evento);
    ui.layout();
}

/// A barra à mostra e a aba escondida (`true`), ou o contrário.
fn com_a_barra(ui: &Ui, c: &FrmPrincipalComponents) -> bool {
    visivel(ui, c.pnlBarra.id) && !visivel(ui, c.lytAbaDoMenu.id)
}

fn com_a_aba(ui: &Ui, c: &FrmPrincipalComponents) -> bool {
    !visivel(ui, c.pnlBarra.id) && visivel(ui, c.lytAbaDoMenu.id)
}

/// Espera o arquivo de preferências ter a barra `oculta` (a gravação é numa tarefa à parte).
fn no_arquivo(pasta: &Path, oculta: bool) -> bool {
    let inicio = Instant::now();
    while inicio.elapsed() < PRAZO {
        let gravadas = PreferenciasStore::abrir(pasta.join("preferencias.json")).expect("preferências");
        if gravadas.ler().menu_oculto == oculta {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    false
}

#[test]
fn a_barra_oculta_sobrevive_a_reabrir_o_app() {
    let rt = runtime();
    let http = rt.block_on(servidor());
    let pasta = tempfile::tempdir().expect("pasta");

    // A primeira abertura: a barra à mostra; o "Ocultar menu" a esconde.
    {
        let socket = SocketFalso::novo();
        let nucleo = nucleo_na_conta(&rt, pasta.path(), &http, &socket);
        let mut app = conversa::app_com(nucleo).expect("o app abre");
        let ui = &mut app.ui;
        let (principal, c) = abrir_principal(ui);
        assert!(com_a_barra(ui, &c), "a barra à mostra até a pessoa ocultar");
        assert_eq!(lugar(ui, c.pnlLista.id).x, 64.0, "a lista encosta na barra");
        let ocultar = lugar(ui, c.btnOcultarMenu.id);
        assert!(
            ocultar.bottom() > ALTURA - 44.0 && ocultar.x > 0.0 && ocultar.right() < 64.0,
            "o \"Ocultar menu\" fica no pé da barra: {ocultar:?}"
        );

        clicar(ui, principal, c.btnOcultarMenu.id);
        assert!(com_a_aba(ui, &c), "o clique esconde a barra e mostra a aba");
        assert_eq!(lugar(ui, c.pnlLista.id).x, 0.0, "as seções vão até a borda");
        assert_eq!(lugar(ui, c.lytConversa.id).right(), LARGURA);
        // A aba no pé da borda esquerda, com o foco (o botão clicado sumiu).
        let aba = lugar(ui, c.pnlAbaDoMenu.id);
        assert_eq!((aba.x, aba.width, aba.height), (0.0, 16.0, 40.0), "{aba:?}");
        assert_eq!(aba.bottom(), ALTURA - 8.0, "{aba:?}");
        assert_eq!(ui.focused(principal), Some(c.btnMostrarMenu.id));
        assert!(
            !ui.focus_visible(principal),
            "o foco que veio do mouse fica sem o anel (o :focus-visible do web)"
        );
        // A camada da aba cobre a janela, mas só a aba pega o clique.
        assert_eq!(ui.hit_test(principal, meio(aba)), Some(c.btnMostrarMenu.id));
        let camada = [c.lytAbaDoMenu.id, c.lytPeDaAba.id];
        for ponto in [
            meio(lugar(ui, c.lytConversa.id)),
            PointF::new(120.0, ALTURA - 20.0),
            PointF::new(30.0, ALTURA - 4.0),
        ] {
            let alvo = ui.hit_test(principal, ponto);
            assert!(
                alvo.is_some_and(|alvo| !camada.contains(&alvo)),
                "a camada da aba pegou o clique em {ponto:?}: {alvo:?}"
            );
        }

        // Com atividades pendentes, o ponto no canto da aba (como o web); sem elas, some.
        mostrar_atividades(ui, 2);
        ui.layout();
        assert!(visivel(ui, c.bdgMenuOculto.id));
        let ponto = meio(lugar(ui, c.bdgMenuOculto.id));
        assert!(
            ponto.x > aba.x + aba.width / 2.0 && ponto.y < aba.y + aba.height / 2.0,
            "o ponto {ponto:?} fica no canto de cima da aba {aba:?}"
        );
        mostrar_atividades(ui, 0);
        assert!(!visivel(ui, c.bdgMenuOculto.id));

        assert!(no_arquivo(pasta.path(), true), "a escolha não foi guardada");
    }

    // A segunda abertura: começa com a aba.
    {
        let socket = SocketFalso::novo();
        let nucleo = nucleo_na_conta(&rt, pasta.path(), &http, &socket);
        let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
        let ui = &mut app.ui;
        let (principal, c) = abrir_principal(ui);
        assert!(com_a_aba(ui, &c), "a barra continua oculta depois de reabrir");

        // Sem sessão, o login sozinho: nem a barra nem a aba.
        rt.block_on(nucleo.sair_da_conta());
        assert!(
            esperar(ui, |ui, c| visivel(ui, c.pnlEntrada.id)),
            "o fim da sessão não voltou ao login"
        );
        assert!(!visivel(ui, c.pnlBarra.id) && !visivel(ui, c.lytAbaDoMenu.id));
        // A conta de volta: a aba de novo.
        entrar(&rt, &nucleo, &http);
        assert!(
            esperar(ui, |ui, c| !visivel(ui, c.pnlEntrada.id) && com_a_aba(ui, c)),
            "a conta voltou sem a aba"
        );

        // O "Mostrar menu" pelo teclado: a barra volta, e o foco vai ao "Ocultar menu".
        ui.layout();
        assert!(ui.set_focus(c.btnMostrarMenu.id), "a aba recebe o foco");
        tecla(ui, principal, Key::Enter);
        assert!(com_a_barra(ui, &c), "o Enter na aba traz a barra");
        assert_eq!(lugar(ui, c.pnlLista.id).x, 64.0);
        assert_eq!(ui.focused(principal), Some(c.btnOcultarMenu.id));
        assert!(ui.focus_visible(principal), "pelo teclado, o anel de foco aparece");
        assert!(no_arquivo(pasta.path(), false), "a volta não foi guardada");
    }

    // A terceira abertura: a barra à mostra.
    let socket = SocketFalso::novo();
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &http, &socket);
    let mut app = conversa::app_com(nucleo).expect("o app abre");
    let ui = &mut app.ui;
    let (_principal, c) = abrir_principal(ui);
    assert!(com_a_barra(ui, &c), "a barra à mostra depois de reabrir");
}
