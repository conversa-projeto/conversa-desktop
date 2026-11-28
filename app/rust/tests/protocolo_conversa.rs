//! Teste da 5.8 (`TODO.md`, FC-617, CON-12, DSK-28): o link do `conversa://` com a janela de verdade
//! do app, sem janela do Windows, com o banco em memória, o servidor falso e o socket falso (nada
//! sai da máquina; nenhum `start conversa://`, nada vai ao registro do Windows: a chave do
//! protocolo é testada com o falso, no `conversa-sistema`). O link chega como chegaria pelo
//! Windows: no começo (o `main`) ou repassado por outra instância (a instância única, 1.17).
//!
//! - o link de outra instância traz a janela e abre a conversa, na seção Chat (a arquivada
//!   também); o de uma conversa fora da lista traz a janela e não abre nada;
//! - o link do começo espera a lista da sessão e então abre a conversa (com o `--minimizado`
//!   junto, a janela abre: quem clicou num link quer vê-la);
//! - o endereço do toast de conversa (a ativação por protocolo, CON-12) é um link desses: com o
//!   app fechado, o Windows o começa com ele, e a conversa do toast abre na partida;
//! - os links ruins (o id vazio, negativo, com letras, enorme, o `..`, o `%2F`, outro esquema, o
//!   parâmetro a mais, o texto depois do id, e os dois links juntos) não abrem nada: nem a janela,
//!   nem a seção, nem a conversa; no começo, a janela abre como sempre, sem conversa.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::core::{ComponentId, Ui, WindowCommand};
use conversa::generated::{FrmConversas, FrmPrincipal};
use conversa::telas::chat::ligacao as chat;
use conversa::telas::principal::Secao;
use conversa::telas::principal::inicio::usar_os_argumentos;
use conversa::telas::principal::ligacao::{abrir_de_novo, esconder_na_bandeja, mostrar_secao, secao_atual};
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, ConfigTempoReal};
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_sistema::argumentos::ArgumentosDoApp;
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-do-protocolo";
/// A direta com o Bruno, o grupo arquivado e o grupo "Projeto", da *fixture* da lista.
const DIRETA: i64 = 42;
const ARQUIVADA: i64 = 43;
const GRUPO: i64 = 44;
/// A lista que demora, no teste do link do começo.
const LISTA_LENTA: Duration = Duration::from_millis(600);

/// As entradas ruins do pedido do lote, e as vizinhas.
const RUINS: &[&str] = &[
    "conversa://conversa/",
    "conversa://conversa/?mensagem=1",
    "conversa://conversa/-44",
    "conversa://conversa/0",
    "conversa://conversa/44a",
    "conversa://conversa/abc",
    "conversa://conversa/99999999999999999999",
    "conversa://conversa/..",
    "conversa://conversa/../44",
    "conversa://conversa/%2F44",
    "conversa://conversa/44%2F..",
    "conversa://outra/44",
    "conversa:conversa/44",
    "conversa://conversa/44?mensagem=1&outro=2",
    "conversa://conversa/44?outro=2",
    "conversa://conversa/44?mensagem=-1",
    "conversa://conversa/44 depois",
    "conversa://conversa/44/depois",
    "conversa://conversa/44#topo",
];

/// Os links de outro esquema: não são do Conversa (o argumento desconhecido, que só traz a janela,
/// como abrir o Conversa de novo), e nada abre.
const DE_OUTRO_ESQUEMA: &[&str] = &["https://conversa/44", "http://conversa/conversa/44", "file:///C:/44"];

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

/// O servidor falso: o cadastro aberto, a lista da *fixture* (com `atraso`, se houver) e o resto
/// da ressincronização vazio.
async fn servidor(atraso: Option<Duration>) -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    let conversas = fixtures::ler("conversas-casos.json");
    http.despachar(move |r| match (r.metodo.as_str(), r.caminho()) {
        ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
        ("GET", "/api/conversas") => {
            let lista = RespostaFalsa::json(200, &conversas);
            Some(match atraso {
                Some(atraso) => lista.com_atraso(atraso),
                None => lista,
            })
        }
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

/// O que a plataforma faz no `run` do Aylis: abre o form principal.
fn abrir_como_a_plataforma(ui: &mut Ui) -> ComponentId {
    let form = FrmPrincipal::components(ui).expect("form principal").form.id;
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

fn esperar(ui: &mut Ui, pronto: impl Fn(&Ui) -> bool) -> bool {
    let inicio = Instant::now();
    loop {
        ui.process_posted();
        ui.update_layout();
        if pronto(ui) {
            return true;
        }
        if inicio.elapsed() > PRAZO {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A lista da sessão já carregou, e a tela da lista está embutida.
fn lista_carregada(ui: &mut Ui, nucleo: &Nucleo) -> bool {
    let carregada = nucleo.conversas().assinar_carregada();
    esperar(ui, |ui| {
        *carregada.borrow()
            && FrmPrincipal::components(ui).is_some_and(|p| {
                ui.children(p.pnlLista.id)
                    .iter()
                    .any(|&f| FrmConversas::components_of(ui, f).is_some())
            })
    })
}

/// A conversa aberta no chat.
fn aberta(ui: &Ui) -> Option<i64> {
    chat::aberto(ui).map(|(_, id)| id)
}

fn janela_a_mostra(nucleo: &Nucleo) -> bool {
    nucleo.uso().situacao().atual().janela_a_mostra
}

/// O app na conta, com a lista carregada e a janela aberta.
struct NaConta {
    _rt: tokio::runtime::Runtime,
    _http: ServidorHttpFalso,
    _socket: Arc<SocketFalso>,
    _pasta: tempfile::TempDir,
    nucleo: Nucleo,
    app: aylis::Application,
    form: ComponentId,
}

fn na_conta() -> NaConta {
    let rt = runtime();
    let http = rt.block_on(servidor(None));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &http, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let form = abrir_como_a_plataforma(&mut app.ui);
    assert!(lista_carregada(&mut app.ui, &nucleo), "a lista carregou");
    NaConta {
        _rt: rt,
        _http: http,
        _socket: socket,
        _pasta: pasta,
        nucleo,
        app,
        form,
    }
}

#[test]
fn o_link_de_outra_instancia_traz_a_janela_e_abre_a_conversa() {
    let mut c = na_conta();
    let (ui, form) = (&mut c.app.ui, c.form);
    // A janela na bandeja, em outra seção, sem conversa aberta.
    mostrar_secao(ui, Secao::Atividades);
    esconder_na_bandeja(ui, form, &c.nucleo);
    let _ = pedidos(ui, form);
    assert_eq!(aberta(ui), None);

    abrir_de_novo(ui, argumentos(&["conversa://conversa/42?mensagem=345"]));
    assert!(pedidos(ui, form).contains(&WindowCommand::Show), "a janela vem");
    assert!(janela_a_mostra(&c.nucleo));
    assert_eq!(secao_atual(ui), Secao::Chat, "na seção Chat");
    assert_eq!(
        aberta(ui),
        Some(DIRETA),
        "a direta abriu (e o salto vai à mensagem: 7.8, `ir_para_a_mensagem.rs`)"
    );

    // Outro link troca a conversa; a arquivada também abre (é da conta).
    abrir_de_novo(ui, argumentos(&["conversa://conversa/44"]));
    assert_eq!(aberta(ui), Some(GRUPO));
    abrir_de_novo(ui, argumentos(&["CONVERSA://conversa/43?mensagem=1"]));
    assert_eq!(aberta(ui), Some(ARQUIVADA));

    // A conversa que não é da conta: a janela vem (o pedido é bom), e nada abre.
    mostrar_secao(ui, Secao::Anexos);
    esconder_na_bandeja(ui, form, &c.nucleo);
    let _ = pedidos(ui, form);
    abrir_de_novo(ui, argumentos(&["conversa://conversa/999"]));
    assert!(pedidos(ui, form).contains(&WindowCommand::Show));
    assert_eq!(secao_atual(ui), Secao::Anexos, "a seção fica");
    assert_eq!(aberta(ui), Some(ARQUIVADA), "a aberta fica");
}

#[test]
fn o_link_do_comeco_espera_a_lista_da_sessao() {
    let rt = runtime();
    let http = rt.block_on(servidor(Some(LISTA_LENTA)));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &http, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;

    // O `main`: o link com o `--minimizado` (o link vale mais: a janela abre).
    usar_os_argumentos(
        ui,
        &ArgumentosDoApp::ler(&argumentos(&["--minimizado", "conversa://conversa/44?mensagem=9"])),
    );
    let form = abrir_como_a_plataforma(ui);
    assert!(!ui.take_start_hidden(form), "com o link, a janela abre");
    assert!(
        !*nucleo.conversas().assinar_carregada().borrow(),
        "a lista ainda não chegou"
    );
    assert_eq!(aberta(ui), None, "antes da lista, nada abre");

    assert!(
        esperar(ui, |ui| aberta(ui) == Some(GRUPO)),
        "a lista chegou e o grupo abriu"
    );
    assert_eq!(secao_atual(ui), Secao::Chat);
    assert!(janela_a_mostra(&nucleo));
}

/// O clique no toast com o app fechado (CON-12, a ativação por protocolo): o Windows começa o app
/// com o `launch` do toast no argumento. O endereço sai do pedido que o serviço dos toasts monta
/// para o toast do grupo (o número 1044), e o começo o trata como qualquer link: espera a lista e
/// abre o grupo, com a janela à mostra.
#[test]
fn o_endereco_do_toast_com_o_app_fechado_abre_a_conversa_na_partida() {
    let notificacao = aylis::core::platform::SystemNotification {
        id: 1044,
        ..Default::default()
    };
    let pedido = conversa::telas::toasts::servico::pedido_de(&notificacao);
    let link = pedido.link.expect("o toast da conversa tem o link");
    assert_eq!(link, "conversa://conversa/44");
    assert_eq!(pedido.acoes_pelo_link, ["responder"]);
    // Os avisos da janela (o 1 e o 2) e a chamada (o 3) não abrem pelo protocolo.
    for numero in [1, 2, 3] {
        let aviso = aylis::core::platform::SystemNotification {
            id: numero,
            ..Default::default()
        };
        let pedido = conversa::telas::toasts::servico::pedido_de(&aviso);
        assert_eq!((pedido.link, pedido.acoes_pelo_link.len()), (None, 0), "{numero}");
    }

    let rt = runtime();
    let http = rt.block_on(servidor(Some(LISTA_LENTA)));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &http, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    // O `main` do app que o Windows abriu pelo protocolo: `"<exe>" "conversa://conversa/44"`.
    usar_os_argumentos(ui, &ArgumentosDoApp::ler(&[link]));
    let form = abrir_como_a_plataforma(ui);
    assert!(!ui.take_start_hidden(form), "a janela abre");
    assert_eq!(aberta(ui), None, "antes da lista, nada abre");
    assert!(
        esperar(ui, |ui| aberta(ui) == Some(GRUPO)),
        "a lista chegou e o grupo do toast abriu"
    );
    assert_eq!(secao_atual(ui), Secao::Chat);
    assert!(janela_a_mostra(&nucleo));
}

#[test]
fn os_links_ruins_de_outra_instancia_nao_abrem_nada() {
    let mut c = na_conta();
    let (ui, form) = (&mut c.app.ui, c.form);
    abrir_de_novo(ui, argumentos(&["conversa://conversa/42"]));
    assert_eq!(aberta(ui), Some(DIRETA));
    mostrar_secao(ui, Secao::Atividades);
    esconder_na_bandeja(ui, form, &c.nucleo);
    let _ = pedidos(ui, form);

    let mut pedidos_ruins: Vec<Vec<&str>> = RUINS.iter().map(|ruim| vec![*ruim]).collect();
    // Os dois links juntos (qual?), o bom com o ruim, e o ruim com o `--minimizado`.
    pedidos_ruins.push(vec!["conversa://conversa/44", "conversa://conversa/43"]);
    pedidos_ruins.push(vec!["conversa://conversa/44", "conversa://conversa/x"]);
    pedidos_ruins.push(vec!["--minimizado", "conversa://conversa/../44"]);
    for ruim in &pedidos_ruins {
        abrir_de_novo(ui, argumentos(ruim));
        ui.process_posted();
        assert!(pedidos(ui, form).is_empty(), "a janela fica na bandeja: {ruim:?}");
        assert!(!janela_a_mostra(&c.nucleo), "{ruim:?}");
        assert_eq!(secao_atual(ui), Secao::Atividades, "a seção fica: {ruim:?}");
        assert_eq!(aberta(ui), Some(DIRETA), "a conversa fica: {ruim:?}");
    }

    // O de outro esquema não é do Conversa: é abrir o Conversa de novo (a janela vem), sem abrir
    // nenhuma conversa nem trocar a seção.
    for outro in DE_OUTRO_ESQUEMA {
        abrir_de_novo(ui, argumentos(&[outro]));
        assert!(pedidos(ui, form).contains(&WindowCommand::Show), "{outro:?}");
        assert_eq!(secao_atual(ui), Secao::Atividades, "{outro:?}");
        assert_eq!(aberta(ui), Some(DIRETA), "{outro:?}");
    }
}

#[test]
fn os_links_ruins_do_comeco_nao_abrem_nada() {
    for ruim in [RUINS[0], RUINS[8], RUINS[9], RUINS[13], RUINS[16]] {
        let rt = runtime();
        let http = rt.block_on(servidor(None));
        let socket = SocketFalso::novo();
        let pasta = tempfile::tempdir().expect("pasta");
        let nucleo = nucleo_na_conta(&rt, pasta.path(), &http, &socket);
        let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
        let ui = &mut app.ui;

        usar_os_argumentos(ui, &ArgumentosDoApp::ler(&argumentos(&["--minimizado", ruim])));
        let form = abrir_como_a_plataforma(ui);
        assert!(!ui.take_start_hidden(form), "a janela abre como sempre: {ruim:?}");
        assert!(lista_carregada(ui, &nucleo), "{ruim:?}");
        // Mais um pouco, para a entrega da lista carregada passar.
        let ate = Instant::now() + Duration::from_millis(200);
        while Instant::now() < ate {
            ui.process_posted();
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(aberta(ui), None, "nenhuma conversa: {ruim:?}");
        assert_eq!(secao_atual(ui), Secao::Chat, "{ruim:?}");
    }
}

/// O toque no toast com o app fechado pelo ativador COM (IR-19, resolvida no app; CON-12,
/// DSK-05): o COM começa o app com o `-ToastActivated -Embedding`, que sobe na bandeja (sem
/// janela), e a fábrica entrega os toques antes de a lista chegar: eles esperam a lista (nada abre
/// antes) e, com ela, o "Responder" sem texto traz a janela e abre o grupo.
#[test]
fn o_toque_do_ativador_com_o_app_fechado_sobe_na_bandeja_e_espera_a_lista() {
    use conversa_sistema::ativador::{AcaoDoToast, ToqueNoToast, argumentos_da_acao};

    let rt = runtime();
    let http = rt.block_on(servidor(Some(LISTA_LENTA)));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &http, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    // O `main` do app que o COM começou: `"<exe>" -ToastActivated -Embedding`.
    usar_os_argumentos(
        ui,
        &ArgumentosDoApp::ler(&argumentos(&["-ToastActivated", "-Embedding"])),
    );
    let form = abrir_como_a_plataforma(ui);
    assert!(ui.take_start_hidden(form), "o app do ativador sobe na bandeja");
    let toque = |acao| ToqueNoToast {
        argumentos: argumentos_da_acao(acao, GRUPO).expect("id positivo"),
        entradas: vec![("resposta".into(), String::new())],
    };
    // A fábrica entrega os toques (pelo `Poster`, como o `main`) antes de a lista chegar.
    conversa::telas::toasts::ativacao::ao_tocar(ui, toque(AcaoDoToast::MarcarComoLida));
    conversa::telas::toasts::ativacao::ao_tocar(ui, toque(AcaoDoToast::Responder));
    ui.process_posted();
    assert!(
        !*nucleo.conversas().assinar_carregada().borrow(),
        "a lista ainda não chegou"
    );
    assert_eq!(aberta(ui), None, "antes da lista, nada abre");
    assert!(!pedidos(ui, form).contains(&WindowCommand::Show), "nem a janela vem");
    assert!(!janela_a_mostra(&nucleo));
    assert!(
        esperar(ui, |ui| aberta(ui) == Some(GRUPO)),
        "o Responder sem texto abre o grupo"
    );
    assert!(pedidos(ui, form).contains(&WindowCommand::Show));
    assert!(janela_a_mostra(&nucleo));
}
