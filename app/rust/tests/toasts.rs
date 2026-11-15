//! Os toasts de mensagem na tela (TODO 5.3 a 5.5 e 5.9; FC-603 a FC-605, FC-610; NOT-01 a NOT-03): o
//! `Notification` do Aylis
//! (um `frmToast` por conversa) com o serviço do app no lugar do do Aylis (o contorno da IR-19), e
//! o `ToastsDoSistema` falso no lugar do Windows: nenhum toast de verdade, nenhum som. Com o banco
//! em memória e o servidor e o socket falsos.
//!
//! - o toast sai em silêncio (o som é o do app, 5.2), com o nome do app, o AUMID, o nome completo
//!   de quem mandou, a hora local e o resumo; um por conversa, e o segundo da conversa troca o
//!   primeiro (o mesmo número);
//! - o clique abre a conversa (e o toast sai); com ela aberta e a janela focada, a mensagem nova
//!   não tem toast;
//! - os botões (5.4): "Marcar como lida" vê a não lida no servidor sem abrir a conversa;
//!   "Responder" abre a conversa com o campo focado (o texto digitado espera a IR-19);
//! - fecha (5.5): a conversa lida em outro aparelho (a lista recarregada) tira o toast dela, e o
//!   fim da sessão tira todos e solta os forms;
//! - a resposta a uma postagem (5.9, o WS 64): "<nome> respondeu a uma postagem", com o grupo e a
//!   hora no título e sem foto;
//! - sem o serviço do sistema, nada sai (nem o texto dentro da janela).

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::core::{ComponentId, EventArgs, Ui};
use conversa::generated::FrmPrincipal;
use conversa::telas::principal::hora_local;
use conversa::telas::toasts::servico::ToastsEmSilencio;
use conversa::telas::toasts::{ACAO_LIDA, ACAO_RESPONDER};
use conversa_banco::Banco;
use conversa_dados::{Aviso, AvisoDeToast, ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, EstadoConexao};
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_sistema::toast::{AoTocar, CLIQUE, PedidoDeToast, ToastsDoSistema};
use conversa_testes::{ConexaoFalsa, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};
use time::macros::datetime;
use tokio::sync::broadcast;
use tokio::sync::broadcast::error::TryRecvError;

const PRAZO: Duration = Duration::from_secs(10);
/// O tempo em que nada deve sair (a tela e a sincronização já tiveram as voltas delas).
const QUIETO: Duration = Duration::from_millis(400);
const SENHA: &str = "senha-do-teste-dos-toasts";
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

/// O que o "Windows" recebeu: cada toast mostrado, os que estão na tela (pela etiqueta), o toque
/// de cada um e os escondidos.
#[derive(Default)]
struct Registro {
    mostrados: Vec<PedidoDeToast>,
    na_tela: BTreeMap<u32, PedidoDeToast>,
    toques: BTreeMap<u32, AoTocar>,
    escondidos: Vec<u32>,
}

/// O `ToastsDoSistema` falso: só guarda os pedidos.
#[derive(Clone, Default)]
struct ToastsFalsos(Arc<Mutex<Registro>>);

impl ToastsFalsos {
    fn tirar_os_mostrados(&self) -> Vec<PedidoDeToast> {
        std::mem::take(&mut travar(&self.0).mostrados)
    }

    fn na_tela(&self) -> Vec<u32> {
        travar(&self.0).na_tela.keys().copied().collect()
    }

    fn escondidos(&self) -> Vec<u32> {
        travar(&self.0).escondidos.clone()
    }

    /// A pessoa toca no toast da `etiqueta` (no corpo, [`CLIQUE`], ou num botão).
    fn tocar(&self, etiqueta: u32, argumentos: &str) {
        let registro = travar(&self.0);
        let tocar = registro
            .toques
            .get(&etiqueta)
            .expect("o toast está na tela e ouve o toque");
        tocar(argumentos.to_owned());
    }
}

impl ToastsDoSistema for ToastsFalsos {
    fn mostrar(&mut self, pedido: &PedidoDeToast, ao_tocar: Option<AoTocar>) -> Result<(), String> {
        let mut registro = travar(&self.0);
        registro.mostrados.push(pedido.clone());
        registro.na_tela.insert(pedido.etiqueta, pedido.clone());
        if let Some(ao_tocar) = ao_tocar {
            registro.toques.insert(pedido.etiqueta, ao_tocar);
        }
        Ok(())
    }

    fn esconder(&mut self, etiqueta: u32) -> Result<(), String> {
        let mut registro = travar(&self.0);
        registro.na_tela.remove(&etiqueta);
        registro.toques.remove(&etiqueta);
        registro.escondidos.push(etiqueta);
        Ok(())
    }
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime")
}

/// O servidor falso: a lista (da *fixture*, que o teste troca), os contatos, o `/mensagens/novas` do lote e as
/// mensagens de cada conversa; o resto da ressincronização, vazio.
struct Servidor {
    http: ServidorHttpFalso,
    conversas: Arc<Mutex<String>>,
    novas: Arc<Mutex<String>>,
    mensagens: Arc<Mutex<Vec<serde_json::Value>>>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let novas = Arc::new(Mutex::new("[]".to_string()));
        let mensagens: Arc<Mutex<Vec<serde_json::Value>>> = Arc::new(Mutex::new(Vec::new()));
        let conversas = Arc::new(Mutex::new(lista_com(&[])));
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        http.despachar({
            let novas = Arc::clone(&novas);
            let mensagens = Arc::clone(&mensagens);
            let conversas = Arc::clone(&conversas);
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

/// O núcleo com o banco em memória e a sessão da Ana (7), com o socket conectado, a lista e os
/// contatos.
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
    let contatos = nucleo.sincronizacao().expect("sincronização").contatos().clone();
    let inicio = Instant::now();
    while !nucleo.conversas().atuais().iter().any(|c| c.id == DIRETA) || contatos.outros().is_empty() {
        assert!(inicio.elapsed() < PRAZO, "a direta na lista e os contatos");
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

/// Espera o "Windows" receber `quantos` toasts (o núcleo busca o conteúdo e a foto antes) e os
/// tira.
fn mostrados(ui: &mut Ui, falsos: &ToastsFalsos, quantos: usize) -> Vec<PedidoDeToast> {
    esperar(ui, "os toasts", |_| travar(&falsos.0).mostrados.len() >= quantos);
    sossegar(ui);
    falsos.tirar_os_mostrados()
}

/// As buscas do `GET /mensagens` da conversa até agora.
fn buscas_da(servidor: &Servidor, conversa: i64) -> usize {
    let conversa = conversa.to_string();
    servidor
        .http
        .recebidas_em("GET", "/api/mensagens")
        .iter()
        .filter(|r| r.parametro("conversa").as_deref() == Some(conversa.as_str()))
        .count()
}

/// O app com o serviço do app no lugar do do Aylis, e o "Windows" falso por baixo.
fn com_os_toasts_falsos(ui: &mut Ui) -> ToastsFalsos {
    let falsos = ToastsFalsos::default();
    let servico = ToastsEmSilencio::novo(Box::new(falsos.clone()), ui.poster());
    ui.services_mut().notifications = Some(Box::new(servico));
    falsos
}

/// O Bruno manda a `id` na `conversa`, e o WS 2 chega; volta quando o núcleo avisa o lote (e a
/// tela teve as voltas dela).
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

/// O título com a hora local da mensagem das *fixtures* (14:00:01 UTC).
fn titulo(nome: &str) -> String {
    let quando = datetime!(2026-11-15 14:00:01 UTC);
    format!("{nome} · {}", hora_local(quando, conversa_registro::fuso_local(quando)))
}

// As mensagens dos testes vêm depois das da *fixture* (a direta vai até a 105, o grupo até a 200,
// já lido): uma mensagem de antes da última lida não tem toast.

#[test]
fn o_toast_sai_em_silencio_um_por_conversa_e_o_segundo_troca_o_primeiro() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let (nucleo, conexao) = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut avisos = nucleo.avisos().assinar();
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let falsos = com_os_toasts_falsos(ui);
    let _principal = abrir_principal(ui);
    sossegar(ui);
    assert_eq!(falsos.tirar_os_mostrados(), [], "abrir não mostra toast");

    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, DIRETA, 301);
    assert_eq!(
        mostrados(ui, &falsos, 1),
        [PedidoDeToast {
            app_id: "Conversa.Desktop".into(),
            app_name: "Conversa".into(),
            titulo: titulo("Bruno Lima"),
            corpo: "Mensagem 301".into(),
            etiqueta: 1042,
            silencioso: true,
            acoes: vec![
                ("lida".into(), "Marcar como lida".into()),
                ("responder".into(), "Responder".into())
            ],
            ..PedidoDeToast::default()
        }]
    );

    // A outra conversa: outro toast, com outro número.
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, GRUPO, 302);
    let outro = mostrados(ui, &falsos, 1);
    assert_eq!(outro.len(), 1);
    assert_eq!((outro[0].etiqueta, outro[0].corpo.as_str()), (1044, "Mensagem 302"));
    assert_eq!(falsos.na_tela(), [1042, 1044]);

    // A mensagem nova da direta troca o toast dela (o mesmo número): continuam dois.
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, DIRETA, 303);
    let novo = mostrados(ui, &falsos, 1);
    assert_eq!(novo.len(), 1);
    assert_eq!((novo[0].etiqueta, novo[0].corpo.as_str()), (1042, "Mensagem 303"));
    assert_eq!(falsos.na_tela(), [1042, 1044]);
    assert!(falsos.escondidos().is_empty(), "trocar não tira o toast");
    // Um form por conversa, só com o `Notification`.
    assert!(ui.find_path("frmToast").is_some());
    assert!(ui.find_path("frmToast2").is_some());
    assert!(ui.find_path("frmToast3").is_none());
}

#[test]
fn o_clique_abre_a_conversa_e_com_ela_aberta_e_focada_nao_ha_toast() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let (nucleo, conexao) = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut avisos = nucleo.avisos().assinar();
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let falsos = com_os_toasts_falsos(ui);
    let principal = abrir_principal(ui);
    sossegar(ui);
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, DIRETA, 301);
    assert_eq!(mostrados(ui, &falsos, 1).len(), 1);
    assert_eq!(falsos.na_tela(), [1042]);

    // O clique no corpo: a conversa abre, e o toast sai da central (o form dele é solto).
    falsos.tocar(1042, CLIQUE);
    esperar(ui, "a conversa do toast aberta", |_| {
        nucleo.uso().situacao().atual().conversa_aberta == Some(DIRETA)
    });
    esperar(ui, "o toast fora da central", |_| falsos.na_tela().is_empty());
    assert_eq!(falsos.escondidos(), [1042]);
    esperar(ui, "o form do toast solto", |ui| ui.find_path("frmToast").is_none());
    // O chat da direta, com a mensagem do toast já carregada (3.13).
    esperar(ui, "a mensagem do toast no chat", |ui| {
        conversa::telas::chat::ligacao::aberto(ui)
            .is_some_and(|(c, id)| id == DIRETA && c.lstMensagens.item_count(ui) == 1)
    });

    // A conversa aberta com a janela focada: a mensagem nova nela não tem toast; a da outra tem.
    ui.fire(principal, "on_activate", &EventArgs::None);
    sossegar(ui);
    assert_eq!(falsos.tirar_os_mostrados(), [], "abrir a conversa não mostra toast");
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, GRUPO, 302);
    assert_eq!(mostrados(ui, &falsos, 1).len(), 1, "a outra conversa tem");
    let antes = buscas_da(&servidor, DIRETA);
    servidor.mensagem_nova(DIRETA, 303);
    conexao.enviar(r#"{"tipo":2,"titulo":"Bruno","mensagem":"oi"}"#);
    esperar(ui, "a busca da direta", |_| buscas_da(&servidor, DIRETA) > antes);
    sossegar(ui);
    sossegar(ui);
    assert_eq!(falsos.tirar_os_mostrados(), [], "a conversa na tela não tem toast");
}

#[test]
fn sem_o_servico_do_sistema_nada_sai() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let (nucleo, conexao) = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut avisos = nucleo.avisos().assinar();
    let mut toasts = nucleo.toasts().expect("os toasts do núcleo").assinar();
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let _principal = abrir_principal(ui);
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, DIRETA, 301);
    // O núcleo pediu o toast, e a tela não mostrou (nem o texto dentro da janela).
    let inicio = Instant::now();
    while !matches!(toasts.try_recv(), Ok(AvisoDeToast::Mostrar(_))) {
        assert!(inicio.elapsed() < PRAZO, "o núcleo pediu o toast");
        std::thread::sleep(Duration::from_millis(5));
    }
    sossegar(ui);
    assert!(ui.find_path("frmToast").is_none(), "nenhum form de toast");
}

/// Os `POST /mensagem/visualizar` que chegaram: (conversa, mensagem).
fn vistas_pedidas(servidor: &Servidor) -> Vec<(i64, i64)> {
    servidor
        .http
        .recebidas_em("POST", "/api/mensagem/visualizar")
        .iter()
        .map(|r| {
            let corpo: serde_json::Value =
                serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("o corpo é JSON");
            (
                corpo["conversa"].as_i64().unwrap_or(0),
                corpo["mensagem"].as_i64().unwrap_or(0),
            )
        })
        .collect()
}

#[test]
fn os_botoes_marcam_como_lida_sem_abrir_e_respondem_com_o_campo_focado() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let (nucleo, conexao) = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut avisos = nucleo.avisos().assinar();
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let falsos = com_os_toasts_falsos(ui);
    let principal = abrir_principal(ui);
    sossegar(ui);

    // "Marcar como lida": a não lida vai ao servidor, o toast sai, e a conversa não abre.
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, DIRETA, 301);
    assert_eq!(mostrados(ui, &falsos, 1).len(), 1);
    falsos.tocar(1042, ACAO_LIDA);
    esperar(ui, "a mensagem vista no servidor", |_| {
        vistas_pedidas(&servidor) == [(DIRETA, 301)]
    });
    esperar(ui, "o toast fora da central", |_| falsos.na_tela().is_empty());
    assert_eq!(falsos.escondidos(), [1042]);
    sossegar(ui);
    assert_eq!(
        nucleo.uso().situacao().atual().conversa_aberta,
        None,
        "a conversa não abre"
    );
    assert!(conversa::telas::chat::ligacao::aberto(ui).is_none());

    // "Responder": até a IR-19, sem o texto: a conversa abre com o campo de mensagem focado.
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, DIRETA, 302);
    assert_eq!(mostrados(ui, &falsos, 1).len(), 1);
    falsos.tocar(1042, ACAO_RESPONDER);
    esperar(ui, "a conversa aberta com o campo focado", |ui| {
        conversa::telas::chat::ligacao::aberto(ui)
            .is_some_and(|(c, id)| id == DIRETA && ui.focused(principal) == Some(c.memMensagem.id))
    });
    esperar(ui, "o toast fora da central", |_| falsos.na_tela().is_empty());
    assert_eq!(falsos.escondidos(), [1042, 1042]);
}

#[test]
fn a_conversa_lida_e_o_fim_da_sessao_tiram_os_toasts_e_soltam_os_forms() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let (nucleo, conexao) = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut avisos = nucleo.avisos().assinar();
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let falsos = com_os_toasts_falsos(ui);
    let _principal = abrir_principal(ui);
    sossegar(ui);
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, DIRETA, 301);
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, GRUPO, 302);
    assert_eq!(mostrados(ui, &falsos, 2).len(), 2);
    assert_eq!(falsos.na_tela(), [1042, 1044]);

    // A direta lida em outro aparelho: a lista recarregada vem com o contador zerado (S43).
    servidor.trocar_a_lista(&[(DIRETA, 0)]);
    rt.block_on(nucleo.conversas().atualizar()).expect("a lista");
    esperar(ui, "o toast da direta fora da central", |_| falsos.na_tela() == [1044]);
    assert_eq!(falsos.escondidos(), [1042]);

    // O fim da sessão: o do grupo sai, e nenhum form de toast fica.
    rt.block_on(nucleo.sair_da_conta());
    esperar(ui, "nenhum toast na central", |_| falsos.na_tela().is_empty());
    assert_eq!(falsos.escondidos(), [1042, 1044]);
    esperar(ui, "os forms dos toasts soltos", |ui| {
        ui.find_path("frmToast").is_none()
    });
    assert!(ui.find_path("frmToast2").is_none());
    // O contador da barra de tarefas também zera no fim da sessão (desde a 5.6).
    esperar(ui, "o contador da barra zerado", |ui| {
        FrmPrincipal::components(ui).is_some_and(|c| c.tskBarra.badge(ui).is_empty())
    });
}

#[test]
fn a_resposta_a_uma_postagem_tem_o_toast_do_grupo_sem_foto() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let (nucleo, conexao) = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let falsos = com_os_toasts_falsos(ui);
    let _principal = abrir_principal(ui);
    sossegar(ui);
    // O Bruno respondeu à postagem 200 do grupo "Projeto" (WS 64).
    conexao.enviar(&format!(
        r#"{{"tipo":64,"conversa_id":{GRUPO},"postagem_id":200,"usuario_id":{BRUNO}}}"#
    ));
    let pedido = mostrados(ui, &falsos, 1).pop().expect("o toast da resposta");
    assert_eq!(pedido.etiqueta, 1044);
    assert!(
        pedido.titulo.starts_with("Projeto · "),
        "o grupo e a hora: {}",
        pedido.titulo
    );
    assert_eq!(pedido.corpo, "Bruno Lima respondeu a uma postagem");
    assert_eq!(pedido.imagem, None, "o ícone do app, como o web");
    assert!(pedido.silencioso);
}
