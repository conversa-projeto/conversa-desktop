//! Teste da 7.18 (`TODO.md`, FC-519, ENV-23; W `MessageInput.vue` com o `services/rascunhos.ts`;
//! K o `rascunho` do `ChatViewModel`): o rascunho de cada conversa, sem janela de verdade, com o
//! banco em memória e o servidor e o socket falsos (nada sai da máquina; o texto do campo nunca vai
//! ao registro):
//!
//! - trocar de conversa e voltar mantém o rascunho: o texto com a menção destacada, a faixa do
//!   "Responder" e o arquivo da faixa voltam, sem avisar que estou digitando; a outra conversa
//!   abre com o campo dela;
//! - o envio leva a menção e a citação do rascunho, e o rascunho sai do banco; o campo esvaziado à
//!   mão também o apaga;
//! - a troca de conversa logo depois de digitar (ainda na espera dos 400 ms) grava o rascunho ao
//!   fechar o chat;
//! - o "Sair da conta" apaga os rascunhos, e a conta que entra de novo abre o campo vazio.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::{Duration, Instant};

use aylis::controls::{Popover, VirtualList};
use aylis::core::pages::RecordingCanvas;
use aylis::core::platform::{FileDialogOptions, FileDialogService};
use aylis::core::{ComponentId, EventArgs, Key, KeyEvent, Modifiers, PointF, PointerButton, PointerEvent, Ui};
use conversa::generated::{FrmChatComponents, FrmPrincipal, Label};
use conversa::telas::chat::ligacao as chat;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};
use serde_json::{Value, json};

const PRAZO: Duration = Duration::from_secs(10);
const QUIETO: Duration = Duration::from_millis(300);
/// Mais que a espera antes de gravar (400 ms).
const DEPOIS_DA_ESPERA: Duration = Duration::from_millis(700);
const SENHA: &str = "senha-do-teste-do-rascunho";
/// A direta com o Bruno e o grupo, da *fixture* da lista.
const DIRETA: i64 = 42;
const GRUPO: i64 = 44;
const EU: i64 = 7;
const BRUNO: i64 = 8;
/// A mensagem do Bruno na direta.
const DO_BRUNO: i64 = 1;
/// O primeiro id que o servidor dá às minhas.
const PRIMEIRO_ID: i64 = 500;
/// Menos que a espera antes de gravar: o que chega ao banco nesse tempo não veio dela.
const ANTES_DA_ESPERA: Duration = Duration::from_millis(350);

/// O rascunho como está no banco: o texto, os nomes dos arquivos e a citação (o tipo e o id).
type NoBanco = (String, Vec<String>, Option<(i32, i64)>);

const CONTATOS: &str = r#"[
    {"id":7,"nome":"Ana Souza","login":"ana.souza"},
    {"id":8,"nome":"Bruno Lima","login":"bruno"},
    {"id":9,"nome":"Carla Dias","login":"carla"}
]"#;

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

/// Uma mensagem de texto, no formato do `GET /mensagens`.
fn mensagem(id: i64, remetente_id: i64, nome: &str, conversa_id: i64, texto: &str) -> Value {
    json!({
        "id": id,
        "remetente_id": remetente_id,
        "remetente": nome,
        "conversa_id": conversa_id,
        "inserida": "2026-11-13T14:00:01.000Z",
        "recebida": true,
        "visualizada": true,
        "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": texto}],
    })
}

/// O servidor falso: a lista da *fixture*, os contatos, a direta com a do Bruno, o grupo com a
/// da Carla, o "digitando" e o `PUT /mensagem` que aceita.
struct Servidor {
    http: ServidorHttpFalso,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let proximo = Arc::new(AtomicI64::new(PRIMEIRO_ID));
        http.despachar(move |r| match (r.metodo.as_str(), r.caminho()) {
            ("PUT", "/api/mensagem") => {
                let id = proximo.fetch_add(1, Ordering::SeqCst);
                Some(RespostaFalsa::json(
                    200,
                    &format!(
                        r#"{{"id":{id},"usuario_id":{EU},"conversa_id":{DIRETA},"inserida":"2026-11-13T14:00:01.000Z","alterada":null,"visivel_em":null,"excluida_em":null,"excluida_por":null,"mensagem_referencia":null}}"#
                    ),
                ))
            }
            ("GET", "/api/mensagens") => match r.parametro("conversa").as_deref() {
                Some("42") => Some(RespostaFalsa::json(
                    200,
                    &json!([mensagem(DO_BRUNO, BRUNO, "Bruno Lima", DIRETA, "Vamos amanhã?")]).to_string(),
                )),
                Some("44") => Some(RespostaFalsa::json(
                    200,
                    &json!([mensagem(2, 9, "Carla Dias", GRUPO, "Bom dia, grupo!")]).to_string(),
                )),
                _ => sincronizacao_vazia(r),
            },
            ("POST", "/api/conversa/digitando") => Some(RespostaFalsa::json(200, "{}")),
            ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
            ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
            ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, CONTATOS)),
            _ => sincronizacao_vazia(r),
        });
        Self { http }
    }

    /// Os corpos que chegaram pelo `PUT /mensagem`, na ordem.
    fn enviadas(&self) -> Vec<Value> {
        self.http
            .recebidas_em("PUT", "/api/mensagem")
            .iter()
            .map(|r| serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("JSON"))
            .collect()
    }

    /// Quantos "digitando" chegaram.
    fn avisos_de_digitando(&self) -> usize {
        self.http.recebidas_em("POST", "/api/conversa/digitando").len()
    }
}

/// O diálogo de arquivo do sistema, falso: devolve os caminhos postos pelo teste, uma vez.
struct DialogoFalso(Vec<String>);

impl FileDialogService for DialogoFalso {
    fn show(&mut self, _options: FileDialogOptions, done: Box<dyn FnOnce(Vec<String>) + Send>) {
        done(std::mem::take(&mut self.0));
    }
}

/// O que o teste guarda (o servidor e o socket ficam vivos até o fim).
struct Cenario {
    rt: tokio::runtime::Runtime,
    servidor: Servidor,
    _socket: Arc<SocketFalso>,
    pasta: tempfile::TempDir,
    nucleo: Nucleo,
    banco: Arc<Banco>,
}

impl Cenario {
    /// O núcleo com o banco em memória, o servidor e o socket falsos e a sessão da Ana (7).
    fn novo() -> Self {
        let rt = runtime();
        let servidor = rt.block_on(Servidor::subir());
        let socket = SocketFalso::novo();
        let pasta = tempfile::tempdir().expect("pasta");
        let banco = Arc::new(Banco::em_memoria().expect("banco"));
        let nucleo = Nucleo::montar(
            rt.handle().clone(),
            ConfigDoNucleo {
                preferencias: Some(Arc::new(
                    PreferenciasStore::abrir(pasta.path().join("preferencias.json")).expect("preferências"),
                )),
                sessao: Some(Arc::new(SessaoStore::novo(
                    pasta.path().join("sessao.dat"),
                    CifradorFalso,
                ))),
                banco: Some(Arc::clone(&banco)),
                http: ConfigHttp {
                    repetir_apos: Vec::new(),
                    ..ConfigHttp::default()
                },
                abrir_socket: Some(Arc::clone(&socket) as Arc<dyn AbrirSocket>),
                ..ConfigDoNucleo::default()
            },
        )
        .expect("núcleo");
        let config = ServerConfig::a_partir_de(&servidor.http.url("/")).expect("endereço");
        nucleo.servidor().salvar(config).expect("servidor");
        let cenario = Self {
            rt,
            servidor,
            _socket: socket,
            pasta,
            nucleo,
            banco,
        };
        cenario.entrar();
        cenario
    }

    /// O login da Ana, com a lista das conversas e os contatos já carregados.
    fn entrar(&self) {
        self.servidor
            .http
            .responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
        self.rt
            .block_on(self.nucleo.autenticacao().entrar("ana.souza", SENHA))
            .expect("login aceito");
        self.rt.block_on(async {
            let mut usuario = self.nucleo.usuario();
            usuario.wait_for(|u| *u == Some(EU)).await.expect("o usuário da sessão");
        });
        let inicio = Instant::now();
        while ![DIRETA, GRUPO]
            .iter()
            .all(|id| self.nucleo.conversas().atuais().iter().any(|c| c.id == *id))
            || self.nucleo.contatos().map(|c| c.outros().len()) != Some(2)
        {
            assert!(inicio.elapsed() < PRAZO, "as conversas e os contatos");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// O rascunho da conversa `conversa_id` no banco: o texto, os nomes dos arquivos e a citação.
    fn no_banco(&self, conversa_id: i64) -> Option<NoBanco> {
        let salvo = self.banco.rascunho(EU, conversa_id).expect("lê o banco")?;
        let anexos: Vec<Value> = serde_json::from_str(&salvo.anexos_json).expect("os arquivos em JSON");
        let nomes = anexos
            .iter()
            .filter_map(|a| a["caminho"].as_str())
            .filter_map(|c| Path::new(c).file_name()?.to_str().map(str::to_owned))
            .collect();
        let citacao = salvo.referencia_tipo.zip(salvo.referencia_mensagem_id);
        // O campo rico: cada peça marcada no texto aparece aqui como ⟦nome⟧ (o arquivo) ou ⟦tipo⟧.
        let texto = conversa_modelo::campo_rico::partes_do_rascunho(&salvo.texto)
            .into_iter()
            .map(|parte| match parte {
                conversa_modelo::campo_rico::ParteDoCampo::Texto(t) => t,
                conversa_modelo::campo_rico::ParteDoCampo::Peca(conversa_modelo::campo_rico::PecaSalva::Arquivo(c)) => {
                    format!(
                        "⟦{}⟧",
                        Path::new(&c).file_name().and_then(|n| n.to_str()).unwrap_or_default()
                    )
                }
                conversa_modelo::campo_rico::ParteDoCampo::Peca(conversa_modelo::campo_rico::PecaSalva::Codigo {
                    linguagem,
                    ..
                }) => {
                    format!("⟦código {linguagem}⟧")
                }
                conversa_modelo::campo_rico::ParteDoCampo::Peca(conversa_modelo::campo_rico::PecaSalva::Figurinha(
                    f,
                )) => {
                    format!("⟦{f}⟧")
                }
            })
            .collect();
        Some((texto, nomes, citacao))
    }

    /// Um PDF de 2 KB na pasta do teste.
    fn um_pdf(&self) -> PathBuf {
        let pdf = self.pasta.path().join("pauta da reunião.pdf");
        let mut bytes = b"%PDF-1.7\n".to_vec();
        bytes.resize(2048, b'x');
        std::fs::write(&pdf, bytes).expect("o PDF do teste");
        pdf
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

/// Como o [`esperar`], mas só até [`ANTES_DA_ESPERA`] depois de `desde` (a última mudança do
/// campo): o que fica pronto nesse tempo não veio da gravação depois dos 400 ms.
fn antes_da_espera(ui: &mut Ui, desde: Instant, pronto: impl Fn() -> bool) -> bool {
    loop {
        ui.process_posted();
        if pronto() {
            return true;
        }
        if desde.elapsed() > ANTES_DA_ESPERA {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn sossegar_por(ui: &mut Ui, tempo: Duration) {
    let inicio = Instant::now();
    while inicio.elapsed() < tempo {
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn sossegar(ui: &mut Ui) {
    sossegar_por(ui, QUIETO);
}

fn principal(ui: &Ui) -> ComponentId {
    ui.find_path("frmPrincipal").expect("form principal")
}

/// Abre o chat da conversa `conversa_id`, com a mensagem dela à mostra.
fn abrir(ui: &mut Ui, nucleo: &Nucleo, conversa_id: i64) -> FrmChatComponents {
    chat::abrir(ui, nucleo, conversa_id).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(
        esperar(ui, |ui| c.lstMensagens.item_count(ui) >= 1),
        "a mensagem da conversa"
    );
    sossegar(ui);
    c
}

/// A janela principal à mostra e o chat da conversa `conversa_id`.
fn abrir_a_janela(ui: &mut Ui, nucleo: &Nucleo, conversa_id: i64) -> FrmChatComponents {
    let janela = principal(ui);
    ui.show(janela).expect("abre");
    ui.process_posted();
    abrir(ui, nucleo, conversa_id)
}

fn tecla(ui: &mut Ui, form: ComponentId, key: Key) {
    ui.key_down(
        form,
        KeyEvent {
            key,
            modifiers: Modifiers::default(),
            ..KeyEvent::default()
        },
    );
    ui.process_posted();
}

/// Digita no campo (que fica com o foco).
fn digitar(ui: &mut Ui, form: ComponentId, c: &FrmChatComponents, texto: &str) {
    ui.set_focus(c.memMensagem.id);
    ui.text_input(form, texto);
    ui.process_posted();
}

/// Os nomes na lista do "@", na ordem (vazia: a lista não está à mostra).
fn sugeridas(ui: &Ui, c: &FrmChatComponents) -> Vec<String> {
    ui.get::<aylis::controls::Memo>(c.memMensagem.id)
        .filter(|m| m.suggestions_visible())
        .map(|m| m.visible_suggestions().iter().map(|s| s.label.clone()).collect())
        .unwrap_or_default()
}

/// As palavras destacadas do campo (as menções escolhidas).
fn destaque(ui: &Ui, c: &FrmChatComponents) -> String {
    ui.get::<aylis::controls::Memo>(c.memMensagem.id)
        .map(|m| m.highlight_words.clone())
        .unwrap_or_default()
}

/// O cursor do campo está no fim do texto.
fn cursor_no_fim(ui: &Ui, c: &FrmChatComponents) -> bool {
    ui.get::<aylis::controls::Memo>(c.memMensagem.id)
        .is_some_and(|m| m.selection() == (m.text.chars().count(), m.text.chars().count()))
}

/// Os nomes dos arquivos no campo (o campo rico: as peças, na ordem do texto).
fn faixa(ui: &Ui, c: &FrmChatComponents) -> Vec<String> {
    conversa::telas::chat::pecas::partes_dos_arquivos(ui, c.form.id, c.lblNomeAnexo.id)
        .into_iter()
        .map(|id| Label { id }.text(ui))
        .collect()
}

/// O clique com o botão `button` em `p`, na janela já pintada.
fn clicar_com(ui: &mut Ui, form: ComponentId, p: PointF, button: PointerButton) {
    ui.paint(form, &mut RecordingCanvas::new(None));
    let evento = PointerEvent {
        position: p,
        button,
        click_count: 1,
        ..Default::default()
    };
    ui.pointer_down(form, evento);
    ui.pointer_up(form, evento);
    ui.process_posted();
}

/// O "Responder" do menu da mensagem do Bruno (7.4): a faixa da citação aparece.
fn responder_ao_bruno(ui: &mut Ui, janela: ComponentId, c: &FrmChatComponents) {
    let md = VirtualList::part(ui, c.lstMensagens.id, 0, c.mdTextoOutro.id).expect("a bolha do Bruno");
    let bolha = ui.absolute_rect(md).expect("a bolha tem lugar");
    clicar_com(
        ui,
        janela,
        PointF::new(bolha.x + bolha.width / 2.0, bolha.y + bolha.height / 2.0),
        PointerButton::Secondary,
    );
    assert!(
        esperar(ui, |ui| Popover::is_open(ui, c.popAcoesMensagem.id)),
        "o menu da mensagem abre"
    );
    assert!(ui.click(c.btnResponderMensagem.id), "o clique no Responder");
    assert!(
        esperar(ui, |ui| c.pnlRespondendoMensagem.visible(ui)),
        "a faixa da citação"
    );
}

/// O "Anexar" com o `arquivo` escolhido no diálogo: ele entra na faixa.
fn anexar(ui: &mut Ui, c: &FrmChatComponents, arquivo: &Path) {
    ui.services_mut().file_dialogs = Some(Box::new(DialogoFalso(vec![arquivo.display().to_string()])));
    assert!(abrir_os_arquivos(ui, c), "o clique no Anexar");
    let nome = arquivo
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
        .to_owned();
    assert!(
        esperar(ui, |ui| faixa(ui, c) == [nome.clone()]),
        "o arquivo na faixa: {:?}",
        faixa(ui, c)
    );
}

/// Escreve "Oi @Carla Dias tudo bem?" (a Carla escolhida na lista), responde ao Bruno e anexa o
/// `arquivo`: o rascunho completo da direta.
fn escrever_o_rascunho(ui: &mut Ui, janela: ComponentId, c: &FrmChatComponents, arquivo: &Path) {
    digitar(ui, janela, c, "Oi ");
    digitar(ui, janela, c, "@");
    digitar(ui, janela, c, "car");
    assert!(esperar(ui, |ui| sugeridas(ui, c) == ["Carla Dias"]), "a Carla");
    tecla(ui, janela, Key::Enter);
    assert!(esperar(ui, |ui| destaque(ui, c) == "@Carla Dias"), "a Carla escolhida");
    digitar(ui, janela, c, "tudo bem?");
    responder_ao_bruno(ui, janela, c);
    anexar(ui, c, arquivo);
}

/// O rascunho completo da direta, como fica no banco.
fn rascunho_completo() -> NoBanco {
    (
        // O arquivo no fim do texto, onde estava o cursor (o campo rico).
        "Oi @[Carla Dias](9) tudo bem?⟦pauta da reunião.pdf⟧".to_owned(),
        vec!["pauta da reunião.pdf".to_owned()],
        Some((1, DO_BRUNO)),
    )
}

/// O documento do campo em texto curto: os trechos e as peças pela chave (o tipo dela).
fn documento(ui: &Ui, c: &FrmChatComponents) -> String {
    let Some(memo) = ui.get::<aylis::controls::Memo>(c.memMensagem.id) else {
        return String::new();
    };
    memo.document()
        .into_iter()
        .map(|p| {
            if p.object.is_empty() {
                p.text
            } else {
                format!("[{}]", p.object.split(':').next().unwrap_or_default())
            }
        })
        .collect()
}

/// O campo rico no rascunho (7.18 com o ENV-21 e o ENV-28): o código e a figurinha no meio do
/// texto ficam no banco marcados no lugar deles e voltam ali, sem avisar que estou digitando.
#[test]
fn as_pecas_do_campo_ficam_no_rascunho_e_voltam_no_lugar_delas() {
    let cenario = Cenario::novo();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_a_janela(ui, &cenario.nucleo, DIRETA);
    let janela = principal(ui);
    digitar(ui, janela, &c, "antes ");
    conversa::telas::chat::pecas::inserir_codigo(
        ui,
        c.form.id,
        conversa_modelo::codigo_no_campo::CodigoNoCampo::new("rust", "fn main() {}"),
    );
    digitar(ui, janela, &c, "meio");
    conversa::telas::chat::pecas::inserir_figurinha(ui, c.form.id, "noto/fogo");
    digitar(ui, janela, &c, "fim");
    assert_eq!(documento(ui, &c), "antes [codigo]meio[figurinha]fim");
    let esperado = "antes ⟦código rust⟧meio⟦noto/fogo⟧fim".to_owned();
    assert!(
        esperar(ui, |_| cenario.no_banco(DIRETA).is_some_and(|(t, _, _)| t == esperado)),
        "as peças marcadas no rascunho: {:?}",
        cenario.no_banco(DIRETA)
    );

    let c = abrir(ui, &cenario.nucleo, GRUPO);
    assert_eq!(documento(ui, &c), "", "o grupo com o campo dele");
    let avisos = cenario.servidor.avisos_de_digitando();
    let c = abrir(ui, &cenario.nucleo, DIRETA);
    assert!(
        esperar(ui, |ui| documento(ui, &c) == "antes [codigo]meio[figurinha]fim"),
        "as peças voltam no lugar delas: {:?}",
        documento(ui, &c)
    );
    assert_eq!(
        conversa::telas::chat::codigo_no_campo::pecas(ui, c.form.id),
        [conversa_modelo::codigo_no_campo::CodigoNoCampo::new(
            "rust",
            "fn main() {}"
        )]
    );
    assert!(c.btnEnviar.visible(ui));
    sossegar_por(ui, DEPOIS_DA_ESPERA);
    assert_eq!(
        cenario.servidor.avisos_de_digitando(),
        avisos,
        "a volta não avisa que estou digitando"
    );
}

#[test]
fn trocar_de_conversa_e_voltar_mantem_o_rascunho_e_o_envio_o_apaga() {
    let cenario = Cenario::novo();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_a_janela(ui, &cenario.nucleo, DIRETA);
    let janela = principal(ui);
    let pdf = cenario.um_pdf();

    escrever_o_rascunho(ui, janela, &c, &pdf);
    assert!(
        esperar(ui, |_| cenario.no_banco(DIRETA) == Some(rascunho_completo())),
        "o rascunho no banco, com a menção no formato do servidor: {:?}",
        cenario.no_banco(DIRETA)
    );

    // O grupo abre com o campo dele (vazio), sem a faixa nem o arquivo da direta.
    let c = abrir(ui, &cenario.nucleo, GRUPO);
    assert_eq!(c.memMensagem.text(ui), "");
    assert!(!c.pnlRespondendoMensagem.visible(ui), "sem a citação da direta");
    assert!(faixa(ui, &c).is_empty(), "sem o arquivo da direta");
    sossegar_por(ui, DEPOIS_DA_ESPERA);
    assert_eq!(cenario.no_banco(GRUPO), None, "o grupo não tem rascunho");
    assert_eq!(cenario.no_banco(DIRETA), Some(rascunho_completo()), "o da direta fica");

    // De volta à direta: tudo volta, sem avisar que estou digitando.
    let avisos = cenario.servidor.avisos_de_digitando();
    let c = abrir(ui, &cenario.nucleo, DIRETA);
    assert!(
        esperar(ui, |ui| chat::texto_sem_pecas(ui, &c) == "Oi @Carla Dias tudo bem?"),
        "o texto volta: {:?}",
        chat::texto_sem_pecas(ui, &c)
    );
    assert_eq!(destaque(ui, &c), "@Carla Dias", "com a menção destacada");
    assert!(cursor_no_fim(ui, &c), "o cursor no fim do texto");
    assert!(c.btnEnviar.visible(ui), "o enviar à mostra");
    assert!(
        esperar(ui, |ui| c.pnlRespondendoMensagem.visible(ui)),
        "a faixa do Responder volta"
    );
    assert!(
        esperar(ui, |ui| faixa(ui, &c) == ["pauta da reunião.pdf"]),
        "o arquivo volta à faixa: {:?}",
        faixa(ui, &c)
    );
    sossegar_por(ui, DEPOIS_DA_ESPERA);
    assert_eq!(
        cenario.servidor.avisos_de_digitando(),
        avisos,
        "o texto que volta não avisa que estou digitando"
    );
    assert_eq!(cenario.no_banco(DIRETA), Some(rascunho_completo()), "nada mudou");

    // O arquivo sai da faixa: o rascunho acompanha.
    let remover = conversa::telas::chat::pecas::partes_dos_arquivos(ui, c.form.id, c.btnRemoverAnexo.id)[0];
    assert!(ui.click(remover), "o clique no Remover");
    assert!(
        esperar(ui, |_| cenario
            .no_banco(DIRETA)
            .is_some_and(|(_, anexos, _)| anexos.is_empty())),
        "o rascunho sem o arquivo: {:?}",
        cenario.no_banco(DIRETA)
    );

    // O Enter manda o rascunho, com a menção e a citação, e ele sai do banco na hora (W
    // `limparCampo`), sem esperar os 400 ms do campo vazio.
    tecla(ui, janela, Key::Enter);
    let enviado = Instant::now();
    assert!(
        antes_da_espera(ui, enviado, || cenario.no_banco(DIRETA).is_none()),
        "o envio apaga o rascunho: {:?}",
        cenario.no_banco(DIRETA)
    );
    assert!(
        esperar(ui, |_| cenario.servidor.enviadas().len() == 1),
        "a mensagem foi"
    );
    let corpo = &cenario.servidor.enviadas()[0];
    assert_eq!(corpo["conteudos"][0]["conteudo"], "Oi @[Carla Dias](9) tudo bem?");
    assert_eq!(
        corpo["mensagem_referencia"]["origem_mensagem_id"], DO_BRUNO,
        "com a citação"
    );
    assert_eq!(c.memMensagem.text(ui), "");

    // Ida e volta de novo: o campo fica vazio.
    abrir(ui, &cenario.nucleo, GRUPO);
    let c = abrir(ui, &cenario.nucleo, DIRETA);
    sossegar_por(ui, DEPOIS_DA_ESPERA);
    assert_eq!(c.memMensagem.text(ui), "", "nada volta depois do envio");
    assert!(!c.pnlRespondendoMensagem.visible(ui));
    assert_eq!(cenario.no_banco(DIRETA), None);
}

/// O campo esvaziado à mão apaga o rascunho: a conversa abre de novo com o campo vazio.
#[test]
fn o_campo_esvaziado_apaga_o_rascunho() {
    let cenario = Cenario::novo();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_a_janela(ui, &cenario.nucleo, DIRETA);
    let janela = principal(ui);

    digitar(ui, janela, &c, "até");
    assert!(
        esperar(ui, |_| cenario
            .no_banco(DIRETA)
            .is_some_and(|(texto, ..)| texto == "até")),
        "o rascunho no banco"
    );
    for _ in 0..3 {
        tecla(ui, janela, Key::Backspace);
    }
    assert_eq!(c.memMensagem.text(ui), "");
    assert!(
        esperar(ui, |_| cenario.no_banco(DIRETA).is_none()),
        "o campo vazio apaga o rascunho"
    );
    abrir(ui, &cenario.nucleo, GRUPO);
    let c = abrir(ui, &cenario.nucleo, DIRETA);
    sossegar_por(ui, DEPOIS_DA_ESPERA);
    assert_eq!(c.memMensagem.text(ui), "");
}

/// O que mudou ainda na espera dos 400 ms vai ao banco quando o chat fecha (K `onCleared`): a
/// troca de conversa logo depois de escolher uma menção não perde o rascunho, e a menção vai no
/// formato do servidor (a escolha muda o texto que vai, sem mudar o do campo).
#[test]
fn a_troca_de_conversa_na_espera_grava_o_rascunho() {
    let cenario = Cenario::novo();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_a_janela(ui, &cenario.nucleo, DIRETA);
    let janela = principal(ui);
    // O rascunho só grava depois de lido o guardado (nenhum, aqui).
    sossegar(ui);

    digitar(ui, janela, &c, "já volto, ");
    digitar(ui, janela, &c, "@");
    digitar(ui, janela, &c, "car");
    assert!(esperar(ui, |ui| sugeridas(ui, &c) == ["Carla Dias"]), "a Carla");
    sossegar(ui);
    tecla(ui, janela, Key::Enter);
    let escolhida = Instant::now();
    assert_eq!(destaque(ui, &c), "@Carla Dias", "a Carla escolhida");
    chat::abrir(ui, &cenario.nucleo, GRUPO).expect("o grupo abre");
    // Antes dos 400 ms da espera: só o fechamento do chat da direta gravou.
    assert!(
        antes_da_espera(ui, escolhida, || cenario
            .no_banco(DIRETA)
            .is_some_and(|(texto, ..)| texto == "já volto, @[Carla Dias](9) ")),
        "o rascunho gravado ao fechar, com a menção: {:?}",
        cenario.no_banco(DIRETA)
    );
    sossegar(ui);
    let c = abrir(ui, &cenario.nucleo, DIRETA);
    assert!(
        esperar(ui, |ui| c.memMensagem.text(ui) == "já volto, @Carla Dias "),
        "e volta: {:?}",
        c.memMensagem.text(ui)
    );
    assert_eq!(destaque(ui, &c), "@Carla Dias", "com a menção destacada");
}

#[test]
fn sair_da_conta_apaga_o_rascunho() {
    let cenario = Cenario::novo();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_a_janela(ui, &cenario.nucleo, DIRETA);
    let janela = principal(ui);
    digitar(ui, janela, &c, "até amanhã");
    assert!(
        esperar(ui, |_| cenario.no_banco(DIRETA).is_some()),
        "o rascunho no banco"
    );
    // O que mudou há pouco (ainda na espera) também sai.
    digitar(ui, janela, &c, "!");

    // O "Sair da conta" do pé das Configurações.
    let p = FrmPrincipal::components(ui).expect("principal");
    ui.fire(p.btnConfiguracoes.id, "on_click", &EventArgs::None);
    ui.process_posted();
    ui.fire(p.btnSairDaConta.id, "on_click", &EventArgs::None);
    assert!(esperar(ui, |ui| chat::aberto(ui).is_none()), "o chat fecha");
    assert!(
        esperar(ui, |_| cenario.nucleo.sessao().atual().is_none()),
        "a sessão acabou"
    );
    sossegar_por(ui, DEPOIS_DA_ESPERA);
    assert!(
        cenario.banco.rascunhos(EU).expect("lê o banco").is_empty(),
        "o sair apagou o rascunho"
    );

    // A conta entra de novo: o campo da direta abre vazio.
    cenario.entrar();
    ui.fire(p.btnChat.id, "on_click", &EventArgs::None);
    let c = abrir(ui, &cenario.nucleo, DIRETA);
    sossegar_por(ui, DEPOIS_DA_ESPERA);
    assert_eq!(c.memMensagem.text(ui), "", "nada volta");
    assert!(cenario.banco.rascunhos(EU).expect("lê o banco").is_empty());
}

/// A pasta das fotos: `CONVERSA_FOTOS` ou `target/fotos` na raiz do *workspace*.
fn pasta_das_fotos() -> PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// A foto do campo com o rascunho que voltou (o texto com a menção, a faixa do "Responder" e o
/// arquivo), desenhada pelo renderizador da janela, fora da tela, com os servidores falsos (para a
/// comparação visual, 👤). Não roda com os outros testes:
/// `cargo test -p conversa --test rascunho fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_do_rascunho() {
    let cenario = Cenario::novo();
    let mut h = conversa::app_com(cenario.nucleo.clone())
        .expect("o app abre")
        .headless();
    let janela = principal(&h.ui);
    let c = abrir(&mut h.ui, &cenario.nucleo, DIRETA);
    let pdf = cenario.um_pdf();
    escrever_o_rascunho(&mut h.ui, janela, &c, &pdf);
    assert!(esperar(&mut h.ui, |_| cenario.no_banco(DIRETA) == Some(rascunho_completo())));
    abrir(&mut h.ui, &cenario.nucleo, GRUPO);
    let c = abrir(&mut h.ui, &cenario.nucleo, DIRETA);
    assert!(esperar(&mut h.ui, |ui| c.pnlRespondendoMensagem.visible(ui)
        && faixa(ui, &c).len() == 1
        && !c.memMensagem.text(ui).is_empty()));
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    for _ in 0..20 {
        h.ui.process_posted();
        h.settle();
        std::thread::sleep(Duration::from_millis(5));
    }
    let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
    std::fs::write(fotos.join("rascunho-restaurado.png"), png).expect("a foto gravada");
}

/// O "Anexar" ("+") até o diálogo dos arquivos. Com a "Figurinha" (7.13) no "+", ele abre o menu
/// (como o do web), e o "Arquivo" dele abre o diálogo; com só o "Arquivo", o "+" vai direto.
fn abrir_os_arquivos(ui: &mut Ui, c: &FrmChatComponents) -> bool {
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
