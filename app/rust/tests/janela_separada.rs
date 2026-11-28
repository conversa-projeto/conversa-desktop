//! Teste da 9.6 (`TODO.md`, FC-903, CON-10, DSK-16; doc 03 §7.5; W `chat-popup.ts`,
//! `ChatPopup.vue`): a conversa numa janela própria, no mesmo processo. Sem janela de verdade e sem
//! som (a `SaidaFalsa` só conta), com o banco em memória e o servidor e o socket falsos; o foco, a
//! perda dele e o × são os avisos que a plataforma daria.
//!
//! - abre uma janela por conversa: a segunda vez traz a mesma, e o chat da principal continua o
//!   dele (as funções do "chat aberto" não confundem os dois);
//! - **com a conversa na janela separada focada, a mensagem nela não avisa nem toca** (nem toast
//!   nem som); a de outra conversa avisa; e **um só socket** do começo ao fim;
//! - a presença (a conversa aberta do núcleo) segue a janela ativa;
//! - o cabeçalho da separada fica sem as pastas, o "Participantes e anexos", a pesquisa e a
//!   gravação; os de ligar ficam (a chamada é do app);
//! - a primeira abre 900×700 no meio da principal; fechada, o lugar fica nas preferências, e a
//!   próxima abre nele;
//! - o fim da sessão fecha as janelas separadas.

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::core::{ComponentId, EventArgs, Ui, WindowPlacement};
use conversa::generated::FrmChat;
use conversa::telas::chat::ligacao as chat;
use conversa::telas::janela_conversa::ligacao as janela;
use conversa_banco::Banco;
use conversa_dados::{Aviso, ConfigDoNucleo, Nucleo};
use conversa_midia::{SaidaFalsa, Sons};
use conversa_modelo::janela_de_conversa::LugarDaJanela;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, EstadoConexao};
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{ConexaoFalsa, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};
use tokio::sync::broadcast;
use tokio::sync::broadcast::error::TryRecvError;

const PRAZO: Duration = Duration::from_secs(10);
/// O tempo em que nada deve sair (a tela e a sincronização já tiveram as voltas delas).
const QUIETO: Duration = Duration::from_millis(400);
const SENHA: &str = "senha-do-teste-da-janela-separada";
/// A direta com o Bruno e o grupo "Projeto", da *fixture* da lista.
const DIRETA: i64 = 42;
const GRUPO: i64 = 44;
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

/// O servidor falso: a lista da *fixture*, os contatos, o `/mensagens/novas` do lote e as
/// mensagens de cada conversa (as que o teste põe); o resto da ressincronização, vazio.
struct Servidor {
    http: ServidorHttpFalso,
    novas: Arc<Mutex<String>>,
    mensagens: Arc<Mutex<Vec<serde_json::Value>>>,
}

fn travar<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let novas = Arc::new(Mutex::new("[]".to_string()));
        let mensagens: Arc<Mutex<Vec<serde_json::Value>>> = Arc::new(Mutex::new(Vec::new()));
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        http.despachar({
            let novas = Arc::clone(&novas);
            let mensagens = Arc::clone(&mensagens);
            move |r| match (r.metodo.as_str(), r.caminho()) {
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
                ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                _ => sincronizacao_vazia(r),
            }
        });
        Self { http, novas, mensagens }
    }

    /// O Bruno mandou a `id` na `conversa`: ela é a nova do próximo `/mensagens/novas`.
    fn mensagem_nova(&self, conversa: i64, id: i64) {
        travar(&self.mensagens).push(serde_json::json!({
            "id": id,
            "remetente_id": BRUNO,
            "remetente": "Bruno",
            "conversa_id": conversa,
            "inserida": "2026-11-27T14:00:01.000Z",
            "recebida": true,
            "visualizada": false,
            "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": format!("Mensagem {id}")}],
        }));
        *travar(&self.novas) =
            format!(r#"[{{"conversa_id":{conversa},"mensagem_id":{id},"ate":"2026-11-27T14:00:01.000Z"}}]"#);
    }

    fn buscas_de(&self, conversa: i64) -> usize {
        self.http
            .recebidas()
            .iter()
            .filter(|r| r.caminho() == "/api/mensagens" && r.parametro("conversa") == Some(conversa.to_string()))
            .count()
    }
}

/// O núcleo com o banco em memória, as preferências na `pasta` e a sessão da Ana (7), com o socket
/// conectado e a lista.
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
    while ![DIRETA, GRUPO]
        .iter()
        .all(|id| nucleo.conversas().atuais().iter().any(|c| c.id == *id))
    {
        assert!(inicio.elapsed() < PRAZO, "a direta e o grupo na lista");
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

/// O aviso da plataforma à janela `form` (`on_activate`, `on_deactivate`, `on_minimize`,
/// `on_restore`, `on_close`).
fn avisar(ui: &mut Ui, form: ComponentId, evento: &str) {
    match evento {
        "on_minimize" => ui.set_form_minimized(form, true),
        "on_restore" => ui.set_form_minimized(form, false),
        _ => {}
    }
    ui.fire(form, evento, &EventArgs::None);
    sossegar(ui);
}

/// O Bruno manda a `id` na `conversa`, o WS 2 chega, e a sincronização busca a conversa.
fn chegou_pelo_ws2(ui: &mut Ui, servidor: &Servidor, conexao: &ConexaoFalsa, conversa: i64, id: i64) {
    servidor.mensagem_nova(conversa, id);
    let antes = servidor.buscas_de(conversa);
    conexao.enviar(r#"{"tipo":2,"titulo":"Bruno","mensagem":"oi"}"#);
    esperar(ui, "a busca da conversa", |_| servidor.buscas_de(conversa) > antes);
    sossegar(ui);
}

fn so_os_avisos(avisos: &mut broadcast::Receiver<Aviso>) -> Vec<Aviso> {
    let mut lidos = Vec::new();
    loop {
        match avisos.try_recv() {
            Ok(aviso @ Aviso::Mostrar(_)) => lidos.push(aviso),
            Ok(Aviso::Fechar(_)) => {}
            Err(TryRecvError::Empty | TryRecvError::Closed) => return lidos,
            Err(TryRecvError::Lagged(_)) => panic!("avisos perdidos"),
        }
    }
}

/// O app aberto na conta, com a janela principal à mostra.
fn app_na_conta(nucleo: &Nucleo) -> (aylis::Application, ComponentId) {
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let principal = app.ui.find_path("frmPrincipal").expect("form principal");
    app.ui.show(principal).expect("abre");
    app.ui.process_posted();
    (app, principal)
}

#[test]
fn a_conversa_na_janela_separada_focada_nao_avisa_e_o_socket_e_um_so() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let (nucleo, conexao) = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    // Os sons como o `main` liga, com a saída falsa.
    let saida = SaidaFalsa::default();
    let sons = Sons::novo(Arc::new(saida.clone()), None);
    let tarefa = sons.iniciar(rt.handle(), nucleo.avisos().assinar());
    let mut avisos = nucleo.avisos().assinar();

    let (mut app, principal) = app_na_conta(&nucleo);
    let ui = &mut app.ui;
    // A principal com o grupo; a direta na janela separada.
    chat::abrir(ui, &nucleo, GRUPO).expect("o grupo abre na principal");
    sossegar(ui);
    let separada = janela::abrir(ui, &nucleo, DIRETA).expect("a janela da direta abre");
    sossegar(ui);
    assert_ne!(separada, principal);
    let s = chat::separado_da_conversa(ui, DIRETA).expect("a janela da direta no registro");
    assert_eq!(s.janela, separada);
    assert_eq!(ui.root_of(s.chat), separada, "o chat está dentro da janela dela");
    // O chat da principal continua o do grupo; o da janela, o da direta.
    assert_eq!(chat::aberto(ui).map(|(_, id)| id), Some(GRUPO));
    assert_eq!(chat::chat_de(ui, s.chat).map(|(_, id)| id), Some(DIRETA));
    assert!(chat::separado(ui, s.chat));
    assert!(chat::aberto(ui).is_some_and(|(c, _)| !chat::separado(ui, c.form.id)));
    assert_eq!(chat::chat_da_janela(ui, separada).map(|(_, id)| id), Some(DIRETA));
    assert_eq!(chat::chat_da_janela(ui, principal).map(|(_, id)| id), Some(GRUPO));
    // A mesma conversa de novo: a mesma janela, sem outra.
    assert_eq!(janela::abrir(ui, &nucleo, DIRETA).expect("de novo"), separada);
    assert_eq!(chat::separados(ui).len(), 1, "uma janela por conversa");

    // A pessoa vai para a janela separada: a conversa dela é a aberta (a presença).
    avisar(ui, principal, "on_deactivate");
    avisar(ui, separada, "on_activate");
    esperar(ui, "a direta como a aberta", |_| {
        nucleo.uso().situacao().atual().conversa_aberta == Some(DIRETA)
    });
    let _ = so_os_avisos(&mut avisos);
    let sons_antes = saida.quantos();

    // A mensagem na conversa da janela focada: nem aviso (o toast) nem som.
    chegou_pelo_ws2(ui, &servidor, &conexao, DIRETA, 1);
    assert_eq!(so_os_avisos(&mut avisos), [], "a direta na janela separada focada");
    assert_eq!(
        saida.quantos(),
        sons_antes,
        "sem som na conversa que a pessoa está vendo"
    );
    // A do grupo (aberto na principal, sem o foco) avisa e toca uma vez.
    chegou_pelo_ws2(ui, &servidor, &conexao, GRUPO, 2);
    assert_eq!(so_os_avisos(&mut avisos), [Aviso::Mostrar(vec![GRUPO])]);
    esperar(ui, "o som do grupo", |_| saida.quantos() == sons_antes + 1);
    sossegar(ui);
    assert_eq!(saida.quantos(), sons_antes + 1, "o som toca uma vez só");

    // De volta à principal: o grupo é o aberto, e a direta volta a avisar.
    avisar(ui, separada, "on_deactivate");
    avisar(ui, principal, "on_activate");
    esperar(ui, "o grupo como o aberto", |_| {
        nucleo.uso().situacao().atual().conversa_aberta == Some(GRUPO)
    });
    let _ = so_os_avisos(&mut avisos);
    chegou_pelo_ws2(ui, &servidor, &conexao, DIRETA, 3);
    assert_eq!(so_os_avisos(&mut avisos), [Aviso::Mostrar(vec![DIRETA])]);

    // Um só socket do começo ao fim: a janela separada não abre outra conexão.
    assert_eq!(socket.abertas(), 1, "um socket aberto");
    assert_eq!(socket.maximo_de_abertas(), 1, "nunca dois ao mesmo tempo");
    tarefa.abort();
}

#[test]
fn o_cabecalho_da_janela_separada_fica_sem_os_paineis_da_principal() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let (nucleo, _conexao) = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let (mut app, _principal) = app_na_conta(&nucleo);
    let ui = &mut app.ui;
    chat::abrir(ui, &nucleo, DIRETA).expect("a direta abre na principal");
    janela::abrir(ui, &nucleo, DIRETA).expect("a direta também na janela separada");
    janela::abrir(ui, &nucleo, GRUPO).expect("o grupo na janela separada");
    let da_principal = chat::aberto(ui).map(|(c, _)| c).expect("o chat da principal");
    let direta = chat::separado_da_conversa(ui, DIRETA)
        .and_then(|s| FrmChat::components_of(ui, s.chat))
        .expect("o chat da direta separada");
    let grupo = chat::separado_da_conversa(ui, GRUPO)
        .and_then(|s| FrmChat::components_of(ui, s.chat))
        .expect("o chat do grupo separado");
    esperar(ui, "os cabeçalhos preenchidos", |ui| {
        !da_principal.lblTitulo.text(ui).is_empty()
            && !direta.lblTitulo.text(ui).is_empty()
            && !grupo.lblTitulo.text(ui).is_empty()
    });
    sossegar(ui);
    // Na principal, a direta tem as pastas.
    assert!(da_principal.btnPastas.visible(ui), "as pastas na principal");
    // Na separada, nem as pastas, nem a pesquisa, nem a gravação (que são de um chat só).
    assert!(!direta.btnPastas.visible(ui), "sem as pastas na separada");
    assert!(!direta.btnPesquisar.visible(ui), "sem a pesquisa na separada");
    assert!(!direta.btnGravar.visible(ui), "sem a gravação na separada");
    assert!(!direta.btnAgendar.visible(ui), "sem o agendar na separada");
    // O grupo separado fica sem o "Participantes e anexos".
    assert!(!grupo.btnParticipantes.visible(ui), "sem os participantes na separada");
    // A da principal continua com a pesquisa (a janela separada não tomou o lugar dela).
    assert!(
        conversa::telas::chat::pesquisa::barra(ui)
            .is_some_and(|p| ui.root_of(p.form.id) == ui.root_of(da_principal.form.id)),
        "a barra da pesquisa é a do chat da principal"
    );
    // As duas janelas da direta mostram a mesma conversa, com o mesmo núcleo.
    assert_eq!(chat::todos(ui).len(), 3);
}

#[test]
fn a_primeira_abre_no_meio_da_principal_e_a_proxima_no_lugar_guardado() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let (nucleo, _conexao) = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let (mut app, principal) = app_na_conta(&nucleo);
    let ui = &mut app.ui;
    // A plataforma diz onde está a principal (sem monitores informados, a escala é 1).
    ui.set_window_placement(
        principal,
        WindowPlacement {
            x: 100,
            y: 50,
            width: 1100,
            height: 720,
            ..WindowPlacement::default()
        },
    );
    let primeira = janela::abrir(ui, &nucleo, DIRETA).expect("abre");
    let lugar = ui.window_placement(primeira).expect("o lugar da janela");
    assert_eq!(
        (lugar.x, lugar.y, lugar.width, lugar.height),
        (200, 60, 900, 700),
        "900×700 no meio da principal"
    );

    // A pessoa leva a janela para outro lugar (a plataforma informa) e fecha pelo ×.
    let movida = WindowPlacement {
        x: 640,
        y: 300,
        width: 1000,
        height: 760,
        ..WindowPlacement::default()
    };
    ui.set_window_placement(primeira, movida);
    avisar(ui, primeira, "on_close");
    assert!(chat::separados(ui).is_empty(), "a janela saiu do registro");
    assert!(!ui.contains(primeira), "o form saiu");
    let guardado = LugarDaJanela {
        x: 640,
        y: 300,
        largura: 1000,
        altura: 760,
        maximizada: false,
    };
    esperar(ui, "o lugar nas preferências", |_| {
        nucleo.lugar_da_janela_de_conversa(DIRETA) == Some(guardado)
    });
    // Ficou no arquivo das preferências deste computador.
    let arquivo = std::fs::read_to_string(pasta.path().join("preferencias.json")).expect("o arquivo");
    assert!(
        arquivo.contains("janelas_de_conversa"),
        "o lugar está no arquivo: {arquivo}"
    );

    // A próxima abre onde a pessoa deixou; outra conversa, no meio da principal.
    let segunda = janela::abrir(ui, &nucleo, DIRETA).expect("abre de novo");
    assert_eq!(ui.window_placement(segunda), Some(movida));
    let do_grupo = janela::abrir(ui, &nucleo, GRUPO).expect("o grupo abre");
    let lugar = ui.window_placement(do_grupo).expect("o lugar do grupo");
    assert_eq!((lugar.x, lugar.y), (200, 60));
}

#[test]
fn o_fim_da_sessao_fecha_as_janelas_separadas() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let (nucleo, _conexao) = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let (mut app, _principal) = app_na_conta(&nucleo);
    let ui = &mut app.ui;
    let direta = janela::abrir(ui, &nucleo, DIRETA).expect("abre");
    let grupo = janela::abrir(ui, &nucleo, GRUPO).expect("abre");
    sossegar(ui);
    rt.block_on(nucleo.sair_da_conta());
    esperar(ui, "as janelas fechadas", |ui| {
        chat::separados(ui).is_empty() && !ui.contains(direta) && !ui.contains(grupo)
    });
    assert!(conversa::telas::principal::ligacao::no_login(ui), "de volta ao login");
}
