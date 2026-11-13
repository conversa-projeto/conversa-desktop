//! Teste da 3.10 (`TODO.md`, FC-308, MSG-04; doc 03 §7.11; W `useScrollManager.ts`
//! `validarMensagensCompletamenteVisiveis`): o chat marca como vistas as mensagens de outros que
//! aparecem, só com a pessoa olhando. Sem janela de verdade, com o banco em memória e o servidor e
//! o socket falsos (nada sai da máquina). O foco, a minimizada e a restaurada são os avisos que a
//! plataforma daria (`on_activate`, `on_deactivate`, `on_minimize`, `on_restore`).
//!
//! - sem o foco, nada vai; com o foco, as de outros à mostra vão, uma vez cada, e o contador da
//!   conversa desce; a minha nunca vai;
//! - minimizada (mesmo com o foco), sem o foco ou com outra seção à mostra, a que chega fica não
//!   vista; ao voltar, vai;
//! - só vai a linha com o fim à mostra: a cortada embaixo vai quando a roda a mostra, e as de cima
//!   quando a pessoa sobe até elas.

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::controls::{ScrollAlign, VirtualList};
use aylis::core::{ComponentId, EventArgs, PointF, Ui, WheelEvent};
use conversa::generated::FrmChatComponents;
use conversa::telas::chat::ligacao as chat;
use conversa::telas::principal::Secao;
use conversa::telas::principal::ligacao::mostrar_secao;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
/// O tempo em que nada deve sair (a tela já teve as voltas dela).
const QUIETO: Duration = Duration::from_millis(300);
const SENHA: &str = "senha-do-teste-das-vistas";
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;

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

/// O servidor falso: a lista da *fixture* (com as não lidas da direta contadas das mensagens dela),
/// os contatos, as mensagens da direta e o `POST /mensagem/visualizar`, que marca a vista.
struct Servidor {
    http: ServidorHttpFalso,
    mensagens: Arc<Mutex<Vec<serde_json::Value>>>,
}

impl Servidor {
    async fn com(mensagens: Vec<serde_json::Value>) -> Self {
        let http = ServidorHttpFalso::subir().await;
        let mensagens = Arc::new(Mutex::new(mensagens));
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        http.despachar({
            let mensagens = Arc::clone(&mensagens);
            move |r| match (r.metodo.as_str(), r.caminho()) {
                ("POST", "/api/mensagem/visualizar") => {
                    let corpo: serde_json::Value =
                        serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("o corpo é JSON");
                    let id = corpo["mensagem"].as_i64();
                    let mut mensagens = mensagens.lock().unwrap_or_else(PoisonError::into_inner);
                    for m in mensagens.iter_mut().filter(|m| m["id"].as_i64() == id) {
                        m["visualizada"] = true.into();
                    }
                    Some(RespostaFalsa::json(200, r#"{"sucesso":true}"#))
                }
                ("GET", "/api/mensagens") if r.parametro("conversa").as_deref() == Some("42") => {
                    let lista = mensagens.lock().unwrap_or_else(PoisonError::into_inner).clone();
                    Some(RespostaFalsa::json(200, &serde_json::Value::from(lista).to_string()))
                }
                ("GET", "/api/conversas") => {
                    let nao_lidas = mensagens
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .iter()
                        .filter(|m| m["remetente_id"] != EU && m["visualizada"] == false)
                        .count();
                    let mut lista: serde_json::Value =
                        serde_json::from_str(&fixtures::ler("conversas-casos.json")).expect("a fixture");
                    for c in lista.as_array_mut().into_iter().flatten() {
                        if c["id"] == DIRETA {
                            c["mensagens_sem_visualizar"] = nao_lidas.into();
                        }
                    }
                    Some(RespostaFalsa::json(200, &lista.to_string()))
                }
                ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                _ => sincronizacao_vazia(r),
            }
        });
        Self { http, mensagens }
    }

    /// Chegou mais uma (o Bruno mandou).
    fn chegou(&self, mensagem: serde_json::Value) {
        self.mensagens
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(mensagem);
    }

    /// As mensagens que chegaram ao `POST /mensagem/visualizar`, na ordem, todas da direta.
    fn vistas(&self) -> Vec<i64> {
        self.http
            .recebidas_em("POST", "/api/mensagem/visualizar")
            .iter()
            .map(|r| {
                let corpo: serde_json::Value = serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("JSON");
                assert_eq!(corpo["conversa"], DIRETA, "a conversa vai junto");
                corpo["mensagem"].as_i64().unwrap_or_default()
            })
            .collect()
    }
}

/// Uma mensagem de texto da direta, no formato do `GET /mensagens`.
fn mensagem(id: i64, remetente_id: i64, vista: bool) -> serde_json::Value {
    let nome = if remetente_id == EU { "Ana" } else { "Bruno" };
    serde_json::json!({
        "id": id,
        "remetente_id": remetente_id,
        "remetente": nome,
        "conversa_id": DIRETA,
        "inserida": "2026-11-13T14:00:01.000Z",
        "recebida": true,
        "visualizada": vista,
        "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": format!("Mensagem {id}")}],
    })
}

/// O núcleo com o banco em memória, o servidor e o socket falsos e a sessão da Ana (7).
fn nucleo_na_conta(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    servidor: &Servidor,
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
    rt.block_on(async {
        let mut usuario = nucleo.usuario();
        usuario.wait_for(|u| *u == Some(EU)).await.expect("o usuário da sessão");
    });
    let inicio = Instant::now();
    while !nucleo.conversas().atuais().iter().any(|c| c.id == DIRETA) {
        assert!(inicio.elapsed() < PRAZO, "a direta na lista");
        std::thread::sleep(Duration::from_millis(5));
    }
    nucleo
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

/// As voltas da tela por [`QUIETO`]: o que tinha de sair, saiu.
fn sossegar(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < QUIETO {
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// O app com a janela principal (sem o foco ainda) e o chat da direta aberto, com as `n`
/// mensagens na lista e a `a_vista` à mostra: a abertura com não lidas põe a primeira delas no
/// alto (3.15).
fn abrir_o_chat(nucleo: &Nucleo, n: usize, a_vista: usize) -> (aylis::Application, ComponentId, FrmChatComponents) {
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    let lista = c.lstMensagens.id;
    assert!(
        esperar(ui, |ui| quantas(ui, &c) == n
            && VirtualList::visible(ui, lista).contains(&a_vista)),
        "as {n}, com a {a_vista} à mostra"
    );
    (app, principal, c)
}

fn quantas(ui: &Ui, c: &FrmChatComponents) -> usize {
    usize::try_from(c.lstMensagens.item_count(ui)).unwrap_or(0)
}

/// O aviso da plataforma à janela (`on_activate`, `on_deactivate`, `on_minimize`, `on_restore`).
fn avisar(ui: &mut Ui, principal: ComponentId, evento: &str) {
    match evento {
        "on_minimize" => ui.set_form_minimized(principal, true),
        "on_restore" => ui.set_form_minimized(principal, false),
        _ => {}
    }
    ui.fire(principal, evento, &EventArgs::None);
    ui.process_posted();
}

fn nao_lidas(nucleo: &Nucleo) -> Option<i32> {
    nucleo
        .conversas()
        .atuais()
        .iter()
        .find(|c| c.id == DIRETA)
        .map(|c| c.nao_lidas)
}

/// Mais uma do Bruno chegou e já está na tela (a carga das recentes, como depois do WS 2).
fn chegou(
    rt: &tokio::runtime::Runtime,
    ui: &mut Ui,
    nucleo: &Nucleo,
    servidor: &Servidor,
    c: &FrmChatComponents,
    id: i64,
) {
    servidor.chegou(mensagem(id, BRUNO, false));
    let antes = quantas(ui, c);
    rt.block_on(nucleo.mensagens().expect("com banco").carregar_recentes(DIRETA))
        .expect("as recentes");
    assert!(esperar(ui, |ui| quantas(ui, c) == antes + 1), "a {id} na tela");
}

#[test]
fn so_com_a_janela_ativa_marca_e_o_contador_desce() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::com(vec![
        mensagem(1, BRUNO, false),
        mensagem(2, BRUNO, false),
        mensagem(3, BRUNO, false),
        mensagem(4, EU, false),
    ]));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    assert_eq!(nao_lidas(&nucleo), Some(3));
    let (mut app, principal, c) = abrir_o_chat(&nucleo, 4, 3);
    let ui = &mut app.ui;

    // A janela sem o foco (atrás de outro app): as três à mostra ficam não vistas.
    sossegar(ui);
    assert_eq!(servidor.vistas(), [] as [i64; 0], "sem o foco, nada vai");

    // Com o foco: as três do Bruno vão, uma vez cada; a minha, não. O contador desce.
    avisar(ui, principal, "on_activate");
    assert!(
        esperar(ui, |_| servidor.vistas().len() == 3),
        "as três vão: {:?}",
        servidor.vistas()
    );
    assert!(
        esperar(ui, |_| nao_lidas(&nucleo) == Some(0)),
        "o contador desce: {:?}",
        nao_lidas(&nucleo)
    );
    sossegar(ui);
    assert_eq!(servidor.vistas(), [1, 2, 3], "uma vez cada, e a minha não");

    // Minimizada (o foco não saiu): a que chega fica não vista. Ao voltar, vai.
    avisar(ui, principal, "on_minimize");
    chegou(&rt, ui, &nucleo, &servidor, &c, 5);
    sossegar(ui);
    assert_eq!(servidor.vistas(), [1, 2, 3], "minimizada, nada vai");
    avisar(ui, principal, "on_restore");
    assert!(
        esperar(ui, |_| servidor.vistas() == [1, 2, 3, 5]),
        "restaurada, vai: {:?}",
        servidor.vistas()
    );

    // Sem o foco (outro app na frente): a que chega fica. Com o foco de novo, vai.
    avisar(ui, principal, "on_deactivate");
    chegou(&rt, ui, &nucleo, &servidor, &c, 6);
    sossegar(ui);
    assert_eq!(servidor.vistas(), [1, 2, 3, 5], "sem o foco, nada vai");
    avisar(ui, principal, "on_activate");
    assert!(
        esperar(ui, |_| servidor.vistas() == [1, 2, 3, 5, 6]),
        "com o foco, vai: {:?}",
        servidor.vistas()
    );

    // Com a pessoa olhando, a que chega já vai.
    chegou(&rt, ui, &nucleo, &servidor, &c, 7);
    assert!(
        esperar(ui, |_| servidor.vistas() == [1, 2, 3, 5, 6, 7]),
        "olhando, vai: {:?}",
        servidor.vistas()
    );
    assert!(
        esperar(ui, |_| nao_lidas(&nucleo) == Some(0)),
        "e o contador fica em zero"
    );

    // Em outra seção (as Configurações), o chat não aparece: a que chega fica. De volta, vai.
    mostrar_secao(ui, Secao::Configuracoes);
    chegou(&rt, ui, &nucleo, &servidor, &c, 8);
    sossegar(ui);
    assert_eq!(servidor.vistas(), [1, 2, 3, 5, 6, 7], "em outra seção, nada vai");
    mostrar_secao(ui, Secao::Chat);
    assert!(
        esperar(ui, |_| servidor.vistas() == [1, 2, 3, 5, 6, 7, 8]),
        "de volta ao chat, vai: {:?}",
        servidor.vistas()
    );
}

#[test]
fn so_vai_a_que_aparece_com_o_fim_e_a_roda_e_a_subida_mostram_as_outras() {
    let rt = runtime();
    // As três primeiras e a última não vistas; o resto, vistas.
    let lista: Vec<serde_json::Value> = (1..=40).map(|id| mensagem(id, BRUNO, !(id <= 3 || id == 40))).collect();
    let servidor = rt.block_on(Servidor::com(lista));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    // A abertura põe a primeira não lida (a 1) no alto (3.15).
    let (mut app, principal, c) = abrir_o_chat(&nucleo, 40, 0);
    let ui = &mut app.ui;
    let lista = c.lstMensagens.id;

    // A última cortada embaixo: 30 do fim dela fora da lista (a linha continua à vista).
    VirtualList::scroll_to_item(ui, lista, 39, ScrollAlign::End, -30.0);
    let cortada = |ui: &Ui| {
        let altura = ui.absolute_rect(lista).expect("a lista").height;
        let deslocamento = VirtualList::scroll_offset(ui, lista);
        VirtualList::visible(ui, lista).contains(&39)
            && VirtualList::item_span(ui, lista, 39)
                .is_some_and(|(inicio, tamanho)| inicio - deslocamento + tamanho > altura + 20.0)
    };
    assert!(esperar(ui, cortada), "a última cortada");

    // Com o foco: a cortada não vai, e as de cima (fora da tela) também não.
    avisar(ui, principal, "on_activate");
    sossegar(ui);
    assert_eq!(servidor.vistas(), [] as [i64; 0], "só vai a que aparece com o fim");

    // A roda desce o resto: nenhuma linha nova, e a última vai.
    let r = ui.absolute_rect(lista).expect("a lista");
    ui.wheel(
        principal,
        WheelEvent {
            position: PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0),
            delta: PointF::new(0.0, -60.0),
            ..WheelEvent::default()
        },
    );
    assert!(
        esperar(ui, |_| servidor.vistas() == [40]),
        "a roda mostrou a última: {:?}",
        servidor.vistas()
    );

    // A pessoa sobe até o começo: as três de cima vão.
    VirtualList::scroll_to_item(ui, lista, 0, ScrollAlign::Start, 0.0);
    assert!(
        esperar(ui, |_| servidor.vistas().len() == 4),
        "as de cima vão: {:?}",
        servidor.vistas()
    );
    sossegar(ui);
    let mut vistas = servidor.vistas();
    vistas.sort_unstable();
    assert_eq!(vistas, [1, 2, 3, 40], "uma vez cada");
}
