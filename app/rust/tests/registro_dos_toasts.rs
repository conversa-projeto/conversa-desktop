//! Teste da segurança do fecho da Etapa 5 (`TODO.md` 5.11; FC-958, Q.2): o texto das mensagens e o
//! nome de quem mandou ficam fora do registro dos toasts. Os caminhos do toast de uma ponta à outra
//! (o servidor e o socket falsos, o banco em memória, o `ToastsDoSistema` falso no lugar do Windows:
//! nenhum toast de verdade, nada toca), com o registro de **todas** as threads capturado sem a
//! redação do `conversa-registro` ([`RegistroCapturado::instalar_em_todas_as_threads`]):
//! - mostrar (5.3) e trocar o da mesma conversa;
//! - fechar pela lista (5.5, a conversa lida em outro aparelho);
//! - as ações (5.4): "Marcar como lida", "Responder" (o do app, que abre a conversa) e o "Responder"
//!   com o texto do núcleo (o que espera a IR-19, pela fila de envio);
//! - a resposta a uma postagem (5.9, o WS 64);
//! - o calado pelo "não perturbe" (5.10), a mensagem e a resposta a uma postagem;
//! - o fim da sessão (o "Sair da conta" fecha todos).
//!
//! Nem o texto das mensagens, nem a prévia do WS 2, nem o nome de quem mandou (o do contato, o da
//! mensagem e o do título do WS 2), nem o texto da resposta aparecem em linha nenhuma; e cada
//! caminho deixou a linha dele no registro (só com os ids), para provar que passou.
//!
//! O assinante global é um só por processo: este binário tem um teste só, que começa pela captura
//! (o `CLAUDE.md`, "Uma linha some do `RegistroCapturado`").

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::core::Ui;
use conversa::telas::toasts::servico::ToastsEmSilencio;
use conversa::telas::toasts::{ACAO_LIDA, ACAO_RESPONDER};
use conversa_banco::Banco;
use conversa_dados::{Aviso, AvisoDeToast, ConfigDoNucleo, Nucleo};
use conversa_modelo::nao_perturbe::PrazoDoNaoPerturbe;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, EstadoConexao};
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_sistema::toast::{AoTocar, PedidoDeToast, ToastsDoSistema};
use conversa_testes::{
    ConexaoFalsa, RegistroCapturado, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia,
};
use time::UtcOffset;
use tokio::sync::broadcast;
use tokio::sync::broadcast::error::TryRecvError;

const PRAZO: Duration = Duration::from_secs(10);
/// O tempo em que nada deve sair (a tela e a sincronização já tiveram as voltas delas).
const QUIETO: Duration = Duration::from_millis(400);
const SENHA: &str = "senha-do-teste-do-registro-dos-toasts";
/// A direta com o Bruno e o grupo "Projeto", da *fixture* da lista.
const DIRETA: i64 = 42;
const GRUPO: i64 = 44;
const EU: i64 = 7;
const BRUNO: i64 = 8;

/// O nome de quem mandou: o do contato, o da mensagem e o do título do WS 2 (o toast mostra o do
/// contato).
const NOME: &str = "Bruno Quixotesco";
/// O começo do texto de cada mensagem do Bruno (`"<TEXTO> <id>"`), que vai no corpo do toast.
const TEXTO: &str = "texto-sigiloso-da-mensagem";
/// A prévia que o WS 2 traz.
const PREVIA: &str = "previa-sigilosa-do-ws2";
/// O texto do "Responder" do núcleo.
const RESPOSTA: &str = "resposta-sigilosa-do-toast";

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

/// O que o "Windows" recebeu: cada toast mostrado, os que estão na tela (pela etiqueta) e o toque
/// de cada um.
#[derive(Default)]
struct Registro {
    mostrados: Vec<PedidoDeToast>,
    na_tela: BTreeSet<u32>,
    toques: BTreeMap<u32, AoTocar>,
}

/// O `ToastsDoSistema` falso: só guarda os pedidos.
#[derive(Clone, Default)]
struct ToastsFalsos(Arc<Mutex<Registro>>);

impl ToastsFalsos {
    fn tirar_os_mostrados(&self) -> Vec<PedidoDeToast> {
        std::mem::take(&mut travar(&self.0).mostrados)
    }

    fn na_tela(&self) -> Vec<u32> {
        travar(&self.0).na_tela.iter().copied().collect()
    }

    /// A pessoa toca num botão do toast da `etiqueta`.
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
        registro.na_tela.insert(pedido.etiqueta);
        if let Some(ao_tocar) = ao_tocar {
            registro.toques.insert(pedido.etiqueta, ao_tocar);
        }
        Ok(())
    }

    fn esconder(&mut self, etiqueta: u32) -> Result<(), String> {
        let mut registro = travar(&self.0);
        registro.na_tela.remove(&etiqueta);
        registro.toques.remove(&etiqueta);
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

/// O servidor falso: a lista (da *fixture*, que o teste troca), os contatos com o [`NOME`], o
/// `/mensagens/novas` do lote, as mensagens de cada conversa (com o [`TEXTO`]) e o `PUT /mensagem`
/// do "Responder" do núcleo; o resto da ressincronização, vazio.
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
        let contatos = format!(
            r#"[{{"id":{EU},"nome":"Ana Souza","login":"ana.souza"}},{{"id":{BRUNO},"nome":"{NOME}","login":"bruno"}}]"#
        );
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
                ("PUT", "/api/mensagem") => Some(RespostaFalsa::json(
                    200,
                    &format!(
                        r#"{{"id":500,"usuario_id":{EU},"conversa_id":{GRUPO},"inserida":"2026-11-15T14:00:02.000Z","alterada":null,"visivel_em":null,"excluida_em":null,"excluida_por":null,"mensagem_referencia":null}}"#
                    ),
                )),
                ("POST", "/api/mensagem/visualizar") => Some(RespostaFalsa::json(200, r#"{"sucesso":true}"#)),
                ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, &contatos)),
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

    /// O Bruno mandou a `id` na `conversa`, com o [`TEXTO`]: ela é a nova do próximo
    /// `/mensagens/novas`.
    fn mensagem_nova(&self, conversa: i64, id: i64) {
        travar(&self.mensagens).push(serde_json::json!({
            "id": id,
            "remetente_id": BRUNO,
            "remetente": NOME,
            "conversa_id": conversa,
            "inserida": "2026-11-15T14:00:01.000Z",
            "recebida": true,
            "visualizada": false,
            "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": format!("{TEXTO} {id}")}],
        }));
        *travar(&self.novas) =
            format!(r#"[{{"conversa_id":{conversa},"mensagem_id":{id},"ate":"2026-11-15T14:00:01.000Z"}}]"#);
    }

    /// Os `POST /mensagem/visualizar` que chegaram, pela conversa.
    fn vistas_da(&self, conversa: i64) -> usize {
        self.http
            .recebidas_em("POST", "/api/mensagem/visualizar")
            .iter()
            .filter(|r| {
                serde_json::from_str::<serde_json::Value>(r.corpo_texto().unwrap_or_default())
                    .is_ok_and(|corpo| corpo["conversa"] == conversa)
            })
            .count()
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
    let config = ConfigDoNucleo {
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
    };
    let nucleo = Nucleo::montar(rt.handle().clone(), config).expect("núcleo");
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

/// Espera o "Windows" receber `quantos` toasts e os tira.
fn mostrados(ui: &mut Ui, falsos: &ToastsFalsos, quantos: usize) -> Vec<PedidoDeToast> {
    esperar(ui, "os toasts", |_| travar(&falsos.0).mostrados.len() >= quantos);
    sossegar(ui);
    falsos.tirar_os_mostrados()
}

/// O Bruno manda a `id` na `conversa`, e o WS 2 chega, com o [`NOME`] e a [`PREVIA`]; volta quando
/// o núcleo avisa o lote (e a tela teve as voltas dela).
fn chegou_pelo_ws2(
    ui: &mut Ui,
    servidor: &Servidor,
    conexao: &ConexaoFalsa,
    avisos: &mut broadcast::Receiver<Aviso>,
    conversa: i64,
    id: i64,
) {
    servidor.mensagem_nova(conversa, id);
    conexao.enviar(&format!(r#"{{"tipo":2,"titulo":"{NOME}","mensagem":"{PREVIA}"}}"#));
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

/// O Bruno respondeu à postagem 200 da `conversa` (WS 64).
fn respondeu_na_postagem(conexao: &ConexaoFalsa, conversa: i64) {
    conexao.enviar(&format!(
        r#"{{"tipo":64,"conversa_id":{conversa},"postagem_id":200,"usuario_id":{BRUNO}}}"#
    ));
}

/// Espera o núcleo pedir o toast da `conversa` e dá à tela as voltas dela: depois disto, a tela já
/// decidiu se ele sai.
fn o_nucleo_pediu(ui: &mut Ui, toasts: &mut broadcast::Receiver<AvisoDeToast>, conversa: i64) {
    let inicio = Instant::now();
    loop {
        ui.process_posted();
        match toasts.try_recv() {
            Ok(AvisoDeToast::Mostrar(toast)) if toast.conversa_id == conversa => break,
            Ok(_) | Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Lagged(_) | TryRecvError::Closed) => panic!("os toasts do núcleo pararam"),
        }
        assert!(
            inicio.elapsed() < PRAZO,
            "não aconteceu em 10 s: o núcleo pedir o toast da {conversa}"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    sossegar(ui);
}

// As mensagens do teste vêm depois das da *fixture* (a direta vai até a 105, o grupo até a 200).

#[test]
fn o_texto_das_mensagens_e_o_nome_de_quem_mandou_ficam_fora_do_registro_dos_toasts() {
    // Antes de tudo: nenhum ponto de registro passa sem a captura.
    let captura = RegistroCapturado::instalar_em_todas_as_threads().expect("o primeiro assinante do processo");
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let (nucleo, conexao) = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut avisos = nucleo.avisos().assinar();
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let falsos = ToastsFalsos::default();
    let servico = ToastsEmSilencio::novo(Box::new(falsos.clone()), ui.poster());
    ui.services_mut().notifications = Some(Box::new(servico));
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    sossegar(ui);

    // Mostrar (5.3): o nome e o texto vão ao toast, e só a ele.
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, DIRETA, 301);
    let primeiro = mostrados(ui, &falsos, 1);
    assert_eq!(primeiro.len(), 1);
    assert!(
        primeiro[0].titulo.starts_with(NOME),
        "o nome no título: {}",
        primeiro[0].titulo
    );
    assert_eq!(primeiro[0].corpo, format!("{TEXTO} 301"));
    // Trocar: a nova da direta troca o toast dela; o do grupo é outro.
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, DIRETA, 302);
    assert_eq!(mostrados(ui, &falsos, 1)[0].corpo, format!("{TEXTO} 302"));
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, GRUPO, 303);
    assert_eq!(mostrados(ui, &falsos, 1)[0].etiqueta, 1044);
    assert_eq!(falsos.na_tela(), [1042, 1044]);

    // Fechar (5.5): a direta lida em outro aparelho (a lista recarregada, com o contador zerado).
    servidor.trocar_a_lista(&[(DIRETA, 0)]);
    rt.block_on(nucleo.conversas().atualizar()).expect("a lista");
    esperar(ui, "o toast da direta fora da central", |_| falsos.na_tela() == [1044]);

    // As ações (5.4): "Marcar como lida" no grupo; "Responder" (abre a conversa) na direta.
    falsos.tocar(1044, ACAO_LIDA);
    esperar(ui, "a vista do grupo no servidor", |_| servidor.vistas_da(GRUPO) >= 1);
    esperar(ui, "o toast do grupo fora da central", |_| falsos.na_tela().is_empty());
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, DIRETA, 304);
    assert_eq!(mostrados(ui, &falsos, 1)[0].etiqueta, 1042);
    falsos.tocar(1042, ACAO_RESPONDER);
    esperar(ui, "a direta aberta", |ui| {
        conversa::telas::chat::ligacao::aberto(ui).is_some_and(|(_, id)| id == DIRETA)
    });
    esperar(ui, "o toast da direta fora da central", |_| falsos.na_tela().is_empty());
    // A resposta a uma postagem (5.9): o nome vai ao corpo do toast.
    respondeu_na_postagem(&conexao, GRUPO);
    let resposta = mostrados(ui, &falsos, 1);
    assert_eq!(resposta.len(), 1);
    assert_eq!(resposta[0].corpo, format!("{NOME} respondeu a uma postagem"));

    // Calado pelo "não perturbe" (5.10): a mensagem e a resposta a uma postagem. Os pedidos do
    // núcleo ouvidos só daqui (os de antes não contam).
    let mut pedidos = nucleo.toasts().expect("os toasts do núcleo").assinar();
    nucleo.nao_perturbe().ligar(PrazoDoNaoPerturbe::UmaHora, UtcOffset::UTC);
    chegou_pelo_ws2(ui, &servidor, &conexao, &mut avisos, GRUPO, 305);
    o_nucleo_pediu(ui, &mut pedidos, GRUPO);
    respondeu_na_postagem(&conexao, GRUPO);
    o_nucleo_pediu(ui, &mut pedidos, GRUPO);
    assert_eq!(falsos.tirar_os_mostrados(), [], "calado: nenhum toast");
    nucleo.nao_perturbe().desligar();

    // O "Responder" com o texto, o do núcleo (o app o usa quando a IR-19 der o campo do toast): o
    // texto vai pela fila de envio, e a conversa fica lida (o toast da resposta a uma postagem sai).
    // Depois das do Bruno: a minha mais nova deixa as de antes como lidas.
    let toasts = nucleo.toasts().expect("os toasts do núcleo").clone();
    rt.block_on(toasts.responder(GRUPO, RESPOSTA))
        .expect("a resposta foi para a fila");
    esperar(ui, "a resposta no servidor", |_| {
        servidor
            .http
            .recebidas_em("PUT", "/api/mensagem")
            .iter()
            .any(|r| r.corpo_texto().is_some_and(|c| c.contains(RESPOSTA)))
    });
    esperar(ui, "o toast do grupo fora da central", |_| falsos.na_tela().is_empty());

    // O fim da sessão: o toast aberto sai.
    respondeu_na_postagem(&conexao, GRUPO);
    assert_eq!(mostrados(ui, &falsos, 1)[0].etiqueta, 1044);
    rt.block_on(nucleo.sair_da_conta());
    esperar(ui, "nenhum toast na central", |_| falsos.na_tela().is_empty());

    // Cada caminho passou e deixou a linha dele, só com os ids.
    for prova in [
        "toast de mensagem",
        "o toast apareceu",
        "o toast fecha",
        "o botão do toast marca a conversa como lida",
        "o toast marcou a conversa como lida",
        "clique no toast",
        "a resposta do toast foi para a fila de envio",
        "resposta de postagem",
        "o não perturbe cala o toast",
        "os toasts da conta fecham",
    ] {
        assert!(!captura.com(prova).is_empty(), "a captura sem \"{prova}\"");
    }
    for (o_que, segredo) in [
        ("o texto das mensagens", TEXTO),
        ("a prévia do WS 2", PREVIA),
        ("o nome de quem mandou (o sobrenome, que só ele tem)", "Quixotesco"),
        ("o texto da resposta", RESPOSTA),
        ("a senha", SENHA),
    ] {
        let linhas = captura.com(segredo);
        assert!(linhas.is_empty(), "{o_que} no registro: {linhas:#?}");
    }
}
