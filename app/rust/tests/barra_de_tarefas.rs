//! Testes da 5.6 (`TODO.md`, FC-616, DSK-11, DSK-15): o botão da janela principal na barra de
//! tarefas. Sem janela de verdade e sem piscar a barra de quem roda o teste (o `PiscarFalso` do
//! `conversa-testes` só guarda os pedidos, com um `hwnd` de mentira), com o banco em memória e o
//! servidor e o socket falsos.
//!
//! - o contador do `Taskbar` e o selo da bandeja batem com a soma da lista, sem as arquivadas, com
//!   o "99+" e sem número quando não há não lidas, e somem no fim da sessão; a dica da bandeja diz a
//!   frase (2.19); o selo com a descrição (DSK-15, o contorno da IR-61) vai com o mesmo ícone e
//!   "N mensagens não lidas";
//! - a mensagem nova com a janela sem o foco (atrás de outra, minimizada) pisca o botão algumas
//!   vezes; com a janela focada, não; a chamada recebida (Etapa 6) pisca sem parar até o `parar`.

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::core::{ComponentId, EventArgs, Ui};
use conversa::generated::FrmPrincipal;
use conversa::telas::principal::barra_de_tarefas::{self, piscar_pela_chamada, usar_o_piscar, usar_o_selo};
use conversa::telas::principal::texto_do_contador;
use conversa_banco::Banco;
use conversa_dados::{Aviso, ConfigDoNucleo, Nucleo};
use conversa_modelo::aviso::total_de_nao_lidas;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, EstadoConexao};
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_sistema::piscar::{Piscada, PiscarJanela};
use conversa_sistema::selo::{IconeRgba, SeloDaBarra};
use conversa_testes::{
    ConexaoFalsa, PedidoDePiscar, PiscarFalso, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures,
    sincronizacao_vazia,
};
use tokio::sync::broadcast;
use tokio::sync::broadcast::error::TryRecvError;

const PRAZO: Duration = Duration::from_secs(10);
/// O tempo em que nada deve sair (a tela e a sincronização já tiveram as voltas delas).
const QUIETO: Duration = Duration::from_millis(400);
const SENHA: &str = "senha-do-teste-da-barra-de-tarefas";
/// A direta com o Bruno, a arquivada e o grupo "Projeto", da *fixture* da lista.
const DIRETA: i64 = 42;
const ARQUIVADA: i64 = 43;
const GRUPO: i64 = 44;
const EU: i64 = 7;
const BRUNO: i64 = 8;
/// O `HWND` de mentira da janela principal.
const HWND: isize = 0x5A5A;

fn hwnd_de_teste(_form: ComponentId) -> Option<isize> {
    Some(HWND)
}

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

fn travar<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A lista da *fixture* com as não lidas de cada conversa (`[(id, não lidas)]`).
fn lista_com(nao_lidas: &[(i64, i64)]) -> String {
    let mut lista: serde_json::Value =
        serde_json::from_str(&fixtures::ler("conversas-casos.json")).expect("a fixture da lista");
    for conversa in lista.as_array_mut().expect("uma lista") {
        let id = conversa["id"].as_i64().expect("o id");
        if let Some(&(_, quantas)) = nao_lidas.iter().find(|(de, _)| *de == id) {
            conversa["mensagens_sem_visualizar"] = quantas.into();
        }
    }
    lista.to_string()
}

/// O servidor falso: a lista (que o teste troca), os contatos, o `/mensagens/novas` do lote e as
/// mensagens de cada conversa; o resto da ressincronização, vazio.
struct Servidor {
    http: ServidorHttpFalso,
    /// O `GET /conversas` de agora.
    conversas: Arc<Mutex<String>>,
    /// O `/mensagens/novas` de agora.
    novas: Arc<Mutex<String>>,
    /// As mensagens de cada conversa, no formato do `GET /mensagens`.
    mensagens: Arc<Mutex<Vec<serde_json::Value>>>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let conversas = Arc::new(Mutex::new(lista_com(&[])));
        let novas = Arc::new(Mutex::new("[]".to_string()));
        let mensagens: Arc<Mutex<Vec<serde_json::Value>>> = Arc::new(Mutex::new(Vec::new()));
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        http.despachar({
            let conversas = Arc::clone(&conversas);
            let novas = Arc::clone(&novas);
            let mensagens = Arc::clone(&mensagens);
            move |r| match (r.metodo.as_str(), r.caminho()) {
                ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &travar(&conversas))),
                ("GET", "/api/mensagens/novas") => Some(RespostaFalsa::json(200, &travar(&novas))),
                ("GET", "/api/mensagens") => {
                    let conversa: i64 = r.parametro("conversa").and_then(|c| c.parse().ok()).unwrap_or_default();
                    let lista: Vec<serde_json::Value> = travar(&mensagens)
                        .iter()
                        .filter(|m| m["conversa_id"] == conversa)
                        .cloned()
                        .collect();
                    Some(RespostaFalsa::json(200, &serde_json::Value::from(lista).to_string()))
                }
                ("POST", "/api/mensagem/visualizar") => Some(RespostaFalsa::json(200, r#"{"sucesso":true}"#)),
                ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                _ => sincronizacao_vazia(r),
            }
        });
        Self {
            http,
            conversas,
            novas,
            mensagens,
        }
    }

    /// A lista que o próximo `GET /conversas` devolve.
    fn trocar_a_lista(&self, nao_lidas: &[(i64, i64)]) {
        *travar(&self.conversas) = lista_com(nao_lidas);
    }

    /// O Bruno mandou a `id` na `conversa`: ela é a nova do próximo `/mensagens/novas`.
    fn mensagem_nova(&self, conversa: i64, id: i64) {
        travar(&self.mensagens).push(serde_json::json!({
            "id": id,
            "remetente_id": BRUNO,
            "remetente": "Bruno",
            "conversa_id": conversa,
            "inserida": "2026-11-15T14:00:01.000Z",
            "recebida": true,
            "visualizada": false,
            "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": format!("Mensagem {id}")}],
        }));
        *travar(&self.novas) =
            format!(r#"[{{"conversa_id":{conversa},"mensagem_id":{id},"ate":"2026-11-15T14:00:01.000Z"}}]"#);
    }
}

/// O núcleo com o banco em memória e a sessão da Ana (7), com o socket conectado e a lista.
fn nucleo_na_conta(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    servidor: &Servidor,
    socket: &Arc<SocketFalso>,
) -> (Nucleo, ConexaoFalsa) {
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
            abrir_socket: Some(Arc::clone(socket) as Arc<dyn AbrirSocket>),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    let config = ServerConfig::a_partir_de(&servidor.http.url("/")).expect("endereço");
    nucleo.servidor().salvar(config).expect("servidor");
    servidor
        .http
        .responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
    rt.block_on(nucleo.autenticacao().entrar("ana.souza", SENHA))
        .expect("login aceito");
    let conexao = rt.block_on(async {
        let mut conexao = socket.proxima().await;
        let _login_do_socket = conexao.texto().await;
        let mut estado = nucleo.tempo_real().assinar_estado();
        tokio::time::timeout(PRAZO, estado.wait_for(|e| *e == EstadoConexao::Conectado))
            .await
            .expect("o socket conectou")
            .expect("o cliente existe");
        let mut usuario = nucleo.usuario();
        usuario.wait_for(|u| *u == Some(EU)).await.expect("o usuário da sessão");
        conexao
    });
    let inicio = Instant::now();
    while !nucleo.conversas().atuais().iter().any(|c| c.id == DIRETA) {
        assert!(inicio.elapsed() < PRAZO, "a direta na lista");
        std::thread::sleep(Duration::from_millis(5));
    }
    (nucleo, conexao)
}

fn esperar(ui: &mut Ui, descricao: &str, pronto: impl Fn(&Ui) -> bool) {
    let inicio = Instant::now();
    loop {
        ui.process_posted();
        ui.update_layout();
        if pronto(ui) {
            return;
        }
        assert!(inicio.elapsed() < PRAZO, "não aconteceu em 10 s: {descricao}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// As voltas da tela por [`QUIETO`].
fn sossegar(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < QUIETO {
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn abrir_principal(ui: &mut Ui) -> ComponentId {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    principal
}

/// O aviso da plataforma à janela (`on_activate`, `on_deactivate`, `on_minimize`, `on_restore`).
fn avisar(ui: &mut Ui, principal: ComponentId, evento: &str) {
    match evento {
        "on_minimize" => ui.set_form_minimized(principal, true),
        "on_restore" => ui.set_form_minimized(principal, false),
        _ => {}
    }
    ui.fire(principal, evento, &EventArgs::None);
    sossegar(ui);
}

/// O contador do botão da barra, o selo da bandeja e a dica dela.
fn contadores(ui: &Ui) -> (String, String, String) {
    FrmPrincipal::components(ui)
        .map(|c| (c.tskBarra.badge(ui), c.trayIcone.badge(ui), c.trayIcone.hint(ui)))
        .unwrap_or_default()
}

/// O contador que a soma da lista do núcleo pede (o mesmo texto do contador da barra do app).
fn o_da_lista(nucleo: &Nucleo) -> String {
    texto_do_contador(total_de_nao_lidas(&nucleo.conversas().atuais())).unwrap_or_default()
}

/// O selo de mentira (DSK-15): guarda o que iria ao `SetOverlayIcon` (a janela, o texto do ícone
/// redesenhado e a descrição), sem tocar a barra de quem roda o teste.
#[derive(Default)]
struct SeloFalso(Mutex<Vec<SeloPedido>>);

/// Um pedido ao selo: a janela e, se houver, o ícone e a descrição.
type SeloPedido = (isize, Option<(IconeRgba, String)>);

impl SeloDaBarra for SeloFalso {
    fn definir(&self, hwnd: isize, selo: Option<(&IconeRgba, &str)>) -> bool {
        travar(&self.0).push((
            hwnd,
            selo.map(|(icone, descricao)| (icone.clone(), descricao.to_string())),
        ));
        true
    }
}

/// O selo que vai agora (o `set_timeout` não corre sem a plataforma: o teste o chama), com o ícone
/// comparado ao desenho do contador na cor do `tskBarra`.
fn selo_posto(ui: &mut Ui, falso: &SeloFalso) -> Option<String> {
    barra_de_tarefas::aplicar_o_selo(ui);
    let (hwnd, selo) = travar(&falso.0).pop().expect("o selo foi");
    assert_eq!(hwnd, HWND);
    let (icone, descricao) = selo?;
    let c = FrmPrincipal::components(ui).expect("a principal");
    let cor = c.tskBarra.badge_color(ui);
    assert_eq!(
        icone,
        conversa_sistema::selo::desenhar(&c.tskBarra.badge(ui), [cor.r, cor.g, cor.b], 32),
        "o mesmo ícone do selo do Aylis"
    );
    Some(descricao)
}

/// O Bruno manda a `id` na `conversa`, e o WS 2 chega; volta quando o núcleo avisa o lote.
fn chegou_pelo_ws2(
    ui: &mut Ui,
    servidor: &Servidor,
    conexao: &ConexaoFalsa,
    avisos: &mut broadcast::Receiver<Aviso>,
    conversa: i64,
    id: i64,
) {
    servidor.mensagem_nova(conversa, id);
    conexao.enviar(r#"{"tipo":2,"titulo":"Bruno","mensagem":"oi"}"#);
    let inicio = Instant::now();
    loop {
        ui.process_posted();
        match avisos.try_recv() {
            Ok(Aviso::Mostrar(conversas)) if conversas.contains(&conversa) => break,
            Ok(_) | Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Lagged(_) | TryRecvError::Closed) => panic!("os avisos pararam"),
        }
        assert!(inicio.elapsed() < PRAZO, "não aconteceu em 10 s: o aviso da {conversa}");
        std::thread::sleep(Duration::from_millis(5));
    }
    sossegar(ui);
}

#[test]
fn o_contador_bate_com_a_soma_da_lista() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    // A arquivada com não lidas: não conta (como o contador do item, 2.11).
    servidor.trocar_a_lista(&[(DIRETA, 3), (ARQUIVADA, 5), (GRUPO, 2)]);
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let (nucleo, _conexao) = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let selo = Arc::new(SeloFalso::default());
    usar_o_selo(ui, Arc::clone(&selo) as Arc<dyn SeloDaBarra>, hwnd_de_teste, None);
    let _principal = abrir_principal(ui);

    esperar(ui, "o contador com as cinco", |ui| contadores(ui).0 == "5");
    assert_eq!(selo_posto(ui, &selo).as_deref(), Some("5 mensagens não lidas"));
    assert_eq!(o_da_lista(&nucleo), "5", "a soma da lista, sem a arquivada");
    assert_eq!(
        contadores(ui),
        (
            "5".to_string(),
            "5".to_string(),
            "Conversa — 5 mensagens não lidas".to_string()
        )
    );

    // Mais de 99: o contador para em "99+", e a dica diz o número todo.
    servidor.trocar_a_lista(&[(DIRETA, 120), (ARQUIVADA, 5), (GRUPO, 2)]);
    rt.block_on(nucleo.conversas().atualizar()).expect("a lista");
    esperar(ui, "o 99+", |ui| contadores(ui).0 == "99+");
    assert_eq!(selo_posto(ui, &selo).as_deref(), Some("99+ mensagens não lidas"));
    assert_eq!(o_da_lista(&nucleo), "99+");
    assert_eq!(
        contadores(ui),
        (
            "99+".to_string(),
            "99+".to_string(),
            "Conversa — 122 mensagens não lidas".to_string()
        )
    );

    // Uma só.
    servidor.trocar_a_lista(&[(DIRETA, 0), (ARQUIVADA, 5), (GRUPO, 1)]);
    rt.block_on(nucleo.conversas().atualizar()).expect("a lista");
    esperar(ui, "o contador com uma", |ui| contadores(ui).0 == "1");
    assert_eq!(selo_posto(ui, &selo).as_deref(), Some("1 mensagem não lida"));
    assert_eq!(
        contadores(ui),
        (
            "1".to_string(),
            "1".to_string(),
            "Conversa — 1 mensagem não lida".to_string()
        )
    );

    // Só a arquivada com não lidas: sem número.
    servidor.trocar_a_lista(&[(DIRETA, 0), (ARQUIVADA, 5), (GRUPO, 0)]);
    rt.block_on(nucleo.conversas().atualizar()).expect("a lista");
    esperar(ui, "o contador sem número", |ui| contadores(ui).0.is_empty());
    assert_eq!(selo_posto(ui, &selo), None, "sem não lidas, o selo sai");
    assert_eq!(o_da_lista(&nucleo), "");
    assert_eq!(contadores(ui), (String::new(), String::new(), "Conversa".to_string()));

    // O fim da sessão zera o contador (o Encerramento esvazia a lista).
    servidor.trocar_a_lista(&[(DIRETA, 4)]);
    rt.block_on(nucleo.conversas().atualizar()).expect("a lista");
    esperar(ui, "o contador com quatro", |ui| contadores(ui).0 == "4");
    rt.block_on(nucleo.sair_da_conta());
    esperar(ui, "o contador zerado no fim da sessão", |ui| {
        contadores(ui) == (String::new(), String::new(), "Conversa".to_string())
    });
}

#[test]
fn a_mensagem_nova_sem_o_foco_pisca_e_a_chamada_pisca_ate_parar() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let (nucleo, conexao) = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut avisos = nucleo.avisos().assinar();
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let piscar = Arc::new(PiscarFalso::default());
    usar_o_piscar(ui, Arc::clone(&piscar) as Arc<dyn PiscarJanela>, hwnd_de_teste);
    let principal = abrir_principal(ui);
    sossegar(ui);
    assert_eq!(piscar.tirar(), [], "abrir não pisca");

    // A janela sem o foco (atrás de outro app): a mensagem nova pisca algumas vezes.
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, DIRETA, 1);
    assert_eq!(piscar.tirar(), [PedidoDePiscar::Piscar(HWND, Piscada::Algumas)]);

    // Com o foco: avisa (nenhuma conversa aberta) e não pisca.
    avisar(ui, principal, "on_activate");
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, GRUPO, 2);
    assert_eq!(piscar.tirar(), [], "a pessoa está olhando a janela");

    // Com o foco e minimizada: pisca.
    avisar(ui, principal, "on_minimize");
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, DIRETA, 3);
    assert_eq!(piscar.tirar(), [PedidoDePiscar::Piscar(HWND, Piscada::Algumas)]);

    // De volta e sem o foco de novo: pisca.
    avisar(ui, principal, "on_restore");
    avisar(ui, principal, "on_deactivate");
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, GRUPO, 4);
    assert_eq!(piscar.tirar(), [PedidoDePiscar::Piscar(HWND, Piscada::Algumas)]);

    // O lote vazio e o aviso que fecha não piscam.
    barra_de_tarefas::ao_avisar(ui, &Aviso::Mostrar(Vec::new()));
    barra_de_tarefas::ao_avisar(ui, &Aviso::Fechar(DIRETA));
    assert_eq!(piscar.tirar(), []);

    // A chamada recebida (Etapa 6): pisca sem parar, mesmo com a janela focada, até o parar.
    avisar(ui, principal, "on_activate");
    piscar_pela_chamada(ui, true);
    assert_eq!(piscar.tirar(), [PedidoDePiscar::Piscar(HWND, Piscada::Continua)]);
    piscar_pela_chamada(ui, false);
    assert_eq!(piscar.tirar(), [PedidoDePiscar::Parar(HWND)]);
}

#[test]
fn sem_o_piscar_ligado_nada_pisca_nem_cai() {
    // Os outros testes de tela (e o app sem janela): sem o `usar_o_piscar`, os avisos e a chamada
    // passam sem piscar nada.
    let mut app = conversa::app().expect("o app abre");
    let ui = &mut app.ui;
    let _principal = abrir_principal(ui);
    barra_de_tarefas::ao_avisar(ui, &Aviso::Mostrar(vec![DIRETA]));
    piscar_pela_chamada(ui, true);
    piscar_pela_chamada(ui, false);
    // E com o piscar ligado, mas sem a janela (o `hwnd` ainda não existe): nada.
    let piscar = Arc::new(PiscarFalso::default());
    usar_o_piscar(ui, Arc::clone(&piscar) as Arc<dyn PiscarJanela>, |_| None);
    barra_de_tarefas::ao_avisar(ui, &Aviso::Mostrar(vec![DIRETA]));
    piscar_pela_chamada(ui, true);
    assert_eq!(piscar.tirar(), []);
}
