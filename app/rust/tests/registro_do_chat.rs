//! Teste da 3.24 (`TODO.md`, fecho da Etapa 3; FC-958, Q.2): o conteúdo das mensagens fica fora do
//! registro. Uma sessão inteira sem janela de verdade (o login, o chat aberto, um arquivo pelo
//! "Anexar", o envio pelo Enter e uma mensagem que chega pelo WS 2), com o banco em memória e o
//! servidor, o armazenamento, o socket e o diálogo de arquivo falsos (nada sai da máquina), e o
//! registro de **todas** as threads capturado sem a redação do `conversa-registro`
//! ([`RegistroCapturado::instalar_em_todas_as_threads`]): nem o texto enviado, nem o recebido, nem
//! a prévia do WS 2, nem o nome do arquivo, nem a senha, nem o token aparecem em linha nenhuma.
//!
//! O assinante global é um só por processo: este binário tem um teste só, que começa pela captura
//! (o `CLAUDE.md`, "Uma linha some do `RegistroCapturado`").

use std::collections::VecDeque;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::core::platform::{FileDialogOptions, FileDialogService};
use aylis::core::{ComponentId, Key, KeyEvent, Ui};
use conversa::generated::FrmChatComponents;
use conversa::telas::chat::ligacao as chat;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoEnvio, ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{
    AnexosFalsos, ConexaoFalsa, RegistroCapturado, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures,
    sincronizacao_vazia,
};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-que-nao-vai-ao-registro";
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// A Ana, a conta da sessão.
const EU: i64 = 7;
/// O que a Ana escreve.
const ENVIADO: &str = "texto-enviado-que-nao-vai-ao-registro";
/// O que o Bruno manda, e a prévia do WS 2 (o servidor manda o começo do texto).
const RECEBIDO: &str = "texto-recebido-que-nao-vai-ao-registro";
const PREVIA: &str = "previa-do-ws2-que-nao-vai-ao-registro";
/// O nome do arquivo que a Ana anexa (vai na mensagem: é conteúdo dela).
const ARQUIVO: &str = "arquivo-que-nao-vai-ao-registro.txt";
/// A mensagem do Bruno que chega.
const CHEGOU: i64 = 600;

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

/// O servidor falso: a lista da *fixture*, os contatos, a direta 42 com a mensagem do Bruno, os
/// anexos e o armazenamento ([`AnexosFalsos`]), o `PUT /mensagem`, que aceita, e o
/// `GET /mensagens/novas`, que aponta a do Bruno depois que ela [chegou](Self::chegou).
struct Servidor {
    http: ServidorHttpFalso,
    mensagens: Arc<Mutex<Vec<serde_json::Value>>>,
    chegou: Arc<AtomicBool>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let anexos = AnexosFalsos::novo(&http);
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        let mensagens = Arc::new(Mutex::new(vec![mensagem(1, 8, "Bruno", "Oi, Ana!")]));
        let chegou = Arc::new(AtomicBool::new(false));
        http.despachar({
            let mensagens = Arc::clone(&mensagens);
            let chegou = Arc::clone(&chegou);
            move |r| {
                if let Some(resposta) = anexos.responder(r) {
                    return Some(resposta);
                }
                match (r.metodo.as_str(), r.caminho()) {
                    ("PUT", "/api/mensagem") => {
                        let mut mensagens = mensagens.lock().unwrap_or_else(PoisonError::into_inner);
                        let id = 500 + mensagens.len() as i64;
                        mensagens.push(mensagem(id, EU, "Ana", ENVIADO));
                        Some(RespostaFalsa::json(
                            200,
                            &format!(
                                r#"{{"id":{id},"usuario_id":{EU},"conversa_id":{DIRETA},"inserida":"2026-11-14T14:00:01.000Z","alterada":null,"visivel_em":null,"excluida_em":null,"excluida_por":null,"mensagem_referencia":null}}"#
                            ),
                        ))
                    }
                    ("GET", "/api/mensagens") if r.parametro("conversa").as_deref() == Some("42") => {
                        let lista = mensagens.lock().unwrap_or_else(PoisonError::into_inner).clone();
                        Some(RespostaFalsa::json(200, &serde_json::Value::from(lista).to_string()))
                    }
                    ("GET", "/api/mensagens/novas") if chegou.load(Ordering::SeqCst) => Some(RespostaFalsa::json(
                        200,
                        &format!(r#"[{{"conversa_id":{DIRETA},"mensagem_id":{CHEGOU},"ate":"2026-11-14T14:05:00.000Z"}}]"#),
                    )),
                    ("POST", "/api/conversa/digitando") => Some(RespostaFalsa::json(200, "{}")),
                    ("POST", "/api/mensagem/visualizar") => Some(RespostaFalsa::json(200, r#"{"sucesso":true}"#)),
                    ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                    ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                    ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                    _ => sincronizacao_vazia(r),
                }
            }
        });
        Self {
            http,
            mensagens,
            chegou,
        }
    }

    /// O Bruno mandou `texto`: ela entra na direta, e o `GET /mensagens/novas` passa a apontá-la.
    fn chegou(&self, texto: &str) {
        self.mensagens
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(mensagem(CHEGOU, 8, "Bruno", texto));
        self.chegou.store(true, Ordering::SeqCst);
    }
}

/// Uma mensagem de texto da direta, no formato do `GET /mensagens`.
fn mensagem(id: i64, remetente_id: i64, nome: &str, texto: &str) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "remetente_id": remetente_id,
        "remetente": nome,
        "conversa_id": DIRETA,
        "inserida": "2026-11-14T14:00:01.000Z",
        "recebida": true,
        "visualizada": remetente_id == EU,
        "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": texto}],
    })
}

/// O núcleo com o banco em memória, o servidor e o socket falsos e a sessão da Ana (7), pelo
/// login com a senha. A fila espera uma hora para tentar de novo.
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
            envio: ConfigDoEnvio {
                primeira_espera: Duration::from_secs(3600),
                espera_maxima: Duration::from_secs(3600),
            },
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

/// A conexão do socket da sessão, depois do login dela.
fn conexao(rt: &tokio::runtime::Runtime, socket: &SocketFalso) -> ConexaoFalsa {
    rt.block_on(async {
        let mut conexao = tokio::time::timeout(PRAZO, socket.proxima())
            .await
            .expect("o socket abre");
        let login = conexao.texto().await;
        assert!(login.contains(r#""tipo":1"#), "o login do socket: {login}");
        conexao
    })
}

/// O diálogo de arquivo do sistema, falso: devolve a escolha posta pelo teste.
#[derive(Clone, Default)]
struct DialogoFalso {
    escolhas: Arc<Mutex<VecDeque<Vec<String>>>>,
}

impl DialogoFalso {
    fn instalar(ui: &mut Ui) -> Self {
        let dialogo = Self::default();
        ui.services_mut().file_dialogs = Some(Box::new(dialogo.clone()));
        dialogo
    }

    fn escolher(&self, caminho: &Path) {
        self.escolhas
            .lock()
            .expect("as escolhas")
            .push_back(vec![caminho.display().to_string()]);
    }
}

impl FileDialogService for DialogoFalso {
    fn show(&mut self, _options: FileDialogOptions, done: Box<dyn FnOnce(Vec<String>) + Send>) {
        let escolha = self
            .escolhas
            .lock()
            .expect("as escolhas")
            .pop_front()
            .unwrap_or_default();
        done(escolha);
    }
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

fn quantas(ui: &Ui, c: &FrmChatComponents) -> usize {
    usize::try_from(c.lstMensagens.item_count(ui)).unwrap_or(0)
}

fn digitar_e_enviar(ui: &mut Ui, form: ComponentId, c: &FrmChatComponents, texto: &str) {
    ui.set_focus(c.memMensagem.id);
    ui.text_input(form, texto);
    ui.process_posted();
    ui.key_down(
        form,
        KeyEvent {
            key: Key::Enter,
            ..KeyEvent::default()
        },
    );
    ui.process_posted();
}

#[test]
fn o_texto_das_mensagens_o_nome_do_arquivo_a_senha_e_o_token_ficam_fora_do_registro() {
    // Antes de tudo: nenhum ponto de registro passa sem a captura.
    let captura = RegistroCapturado::instalar_em_todas_as_threads().expect("o primeiro assinante do processo");
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let ws = conexao(&rt, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let dialogo = DialogoFalso::instalar(ui);
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, &nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(esperar(ui, |ui| quantas(ui, &c) == 1), "a mensagem do Bruno");

    // O arquivo pelo "Anexar" e o texto pelo Enter: uma mensagem só, que sobe e vai.
    let arquivo = pasta.path().join(ARQUIVO);
    std::fs::write(&arquivo, b"o arquivo do teste do registro").expect("o arquivo do teste");
    dialogo.escolher(&arquivo);
    assert!(anexar(ui, &c));
    assert!(
        esperar(ui, |ui| c.lytAnexosDoCampo.visible(ui)
            && c.lstAnexosDoCampo.item_count(ui) == 1),
        "o arquivo na faixa"
    );
    digitar_e_enviar(ui, principal, &c, ENVIADO);
    assert!(
        esperar(ui, |_| servidor.http.recebidas_em("PUT", "/api/mensagem").len() == 1),
        "a mensagem foi"
    );
    let corpo = servidor.http.recebidas_em("PUT", "/api/mensagem")[0]
        .corpo_texto()
        .unwrap_or_default()
        .to_string();
    assert!(
        corpo.contains(ENVIADO) && corpo.contains(r#""tipo":3"#),
        "o texto e o arquivo: {corpo}"
    );
    // O nome do arquivo vai no `PUT /anexo`.
    assert!(
        servidor
            .http
            .recebidas_em("PUT", "/api/anexo")
            .iter()
            .any(|r| r.corpo_texto().is_some_and(|c| c.contains(ARQUIVO))),
        "o nome no PUT /anexo"
    );
    assert!(
        esperar(ui, |_| nucleo
            .envio()
            .is_some_and(|e| e.progresso().borrow().is_empty())
            && servidor.http.recebidas_em("GET", "/api/mensagens").len() >= 2),
        "o envio terminou"
    );

    // A do Bruno chega pelo WS 2 (com a prévia do texto) e aparece no chat aberto.
    servidor.chegou(RECEBIDO);
    ws.enviar(&format!(r#"{{"tipo":2,"titulo":"Bruno Lima","mensagem":"{PREVIA}"}}"#));
    assert!(
        esperar(ui, |ui| quantas(ui, &c) == 3),
        "a do Bruno no chat: {}",
        quantas(ui, &c)
    );

    // A captura pegou a sessão inteira, das threads do runtime também.
    for prova in ["mandando a fila de envio", "mensagem enviada"] {
        assert!(!captura.com(prova).is_empty(), "a captura sem \"{prova}\"");
    }
    let token = serde_json::from_str::<serde_json::Value>(&fixtures::ler("login.json")).expect("o login")["token"]
        .as_str()
        .expect("o token")
        .to_string();
    for (o_que, segredo) in [
        ("o texto enviado", ENVIADO),
        ("o texto recebido", RECEBIDO),
        ("a prévia do WS 2", PREVIA),
        ("o nome do arquivo", ARQUIVO),
        ("a senha", SENHA),
        ("o token", token.as_str()),
    ] {
        let linhas = captura.com(segredo);
        assert!(linhas.is_empty(), "{o_que} no registro: {linhas:#?}");
    }
}

/// O "Anexar" ("+") até o diálogo dos arquivos. Com a "Figurinha" (7.13) no "+", ele abre o menu
/// (como o do web), e o "Arquivo" dele abre o diálogo; com só o "Arquivo", o "+" vai direto.
fn anexar(ui: &mut Ui, c: &FrmChatComponents) -> bool {
    if !ui.click(c.btnAnexar.id) {
        return false;
    }
    ui.process_posted();
    let principal = ui.root_of(c.btnAnexar.id);
    let camadas: Vec<ComponentId> = ui
        .children(principal)
        .iter()
        .copied()
        .filter(|&filho| ui.class_name(filho) == Some("MenuOverlay"))
        .collect();
    if !camadas.is_empty() {
        for camada in camadas {
            ui.free(camada);
        }
        ui.fire(c.mniArquivo.id, "on_click", &aylis::core::EventArgs::None);
        ui.process_posted();
    }
    true
}
