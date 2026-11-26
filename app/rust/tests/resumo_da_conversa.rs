//! Teste da 7.21 (`TODO.md`, FC-811, CON-14; W `ResumoConversaModal.vue`, K `ResumoConversa.kt`):
//! o "Resumir conversa" do cabeçalho do chat e a janela do resumo, sem janela de verdade, com o
//! banco em memória, o socket falso e um servidor falso que responde como o `src/resumos.ts`
//! (nada sai da máquina; nenhuma IA de verdade).
//!
//! - o botão só aparece com a IA do servidor ligada (o `GET /recursos` da 4.12);
//! - a janela abre com o convite e as pílulas do web; o "Resumir" leva o período escolhido, mostra
//!   "Resumindo N mensagens..." com as pílulas desligadas, consulta até ficar pronto e mostra os
//!   assuntos, a linha "Resumo de … · 7 dias · 37 mensagens" e o aviso da IA;
//! - o "Ver na conversa" fecha a janela; a janela que abre de novo mostra o último resumo da
//!   conversa, com o período dele, sem pedir de novo.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::Ui;
use conversa::generated::{Button, FrmChatComponents, FrmResumoConversaComponents, Label};
use conversa::telas::chat::ligacao as chat;
use conversa::telas::chat::resumo as janela;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, ConfigDosRecursos, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, ConfigTempoReal};
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{
    ConexaoFalsa, RequisicaoRecebida, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia,
};
use serde_json::{Value, json};

const PRAZO: Duration = Duration::from_secs(10);
/// Quanto esperar para ter certeza de que algo **não** aconteceu.
const NADA_ACONTECE: Duration = Duration::from_millis(400);
const SENHA: &str = "senha-do-teste-do-resumo";
/// A Ana, a conta da sessão.
const EU: i64 = 7;
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;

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

fn resumo(status: &str, assuntos: Value) -> Value {
    json!({
        "id": "9b2e-r1", "conversa_id": DIRETA, "periodo": "7d", "status": status,
        "mensagens": 37, "assuntos": assuntos, "erro": "",
    })
}

fn processando() -> Value {
    resumo("processando", json!([]))
}

fn pronto() -> Value {
    resumo(
        "concluido",
        json!([
            {"titulo": "Orçamento", "resumo": "Bruno fecha até quinta.",
             "pendencias": ["Fechar orçamento", "Mandar a planilha"], "mensagens": [101, 105]},
            {"titulo": "Almoço", "resumo": "Ficou para sexta, no lugar de sempre.", "pendencias": [], "mensagens": [110]},
        ]),
    )
}

/// O que o servidor falso responde.
struct Estado {
    ia: bool,
    pedir: (u16, Value),
    /// Cada `GET /conversa/resumo`, na ordem; o último se repete.
    consultas: Vec<(u16, Value)>,
}

impl Estado {
    fn responder(&mut self, r: &RequisicaoRecebida) -> Option<RespostaFalsa> {
        Some(match (r.metodo.as_str(), r.caminho()) {
            ("GET", "/api/recursos") => RespostaFalsa::json(
                200,
                &json!({"transcricao": false, "ia": self.ia, "conhecimento": false}).to_string(),
            ),
            ("POST", "/api/conversa/resumo") => {
                let (status, corpo) = self.pedir.clone();
                RespostaFalsa::json(status, &corpo.to_string())
            }
            ("GET", "/api/conversa/resumo") => {
                let (status, corpo) = if self.consultas.len() > 1 {
                    self.consultas.remove(0)
                } else {
                    self.consultas.first().cloned()?
                };
                RespostaFalsa::json(status, &corpo.to_string())
            }
            _ => return None,
        })
    }
}

struct Servidor {
    http: ServidorHttpFalso,
    estado: Arc<Mutex<Estado>>,
}

impl Servidor {
    async fn subir(ia: bool) -> Self {
        let http = ServidorHttpFalso::subir().await;
        let lista = fixtures::ler("conversas-casos.json");
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        let estado = Arc::new(Mutex::new(Estado {
            ia,
            pedir: (200, processando()),
            consultas: vec![(200, processando()), (200, pronto())],
        }));
        http.despachar({
            let estado = Arc::clone(&estado);
            move |r| {
                if let Some(resposta) = estado.lock().expect("o servidor").responder(r) {
                    return Some(resposta);
                }
                match (r.metodo.as_str(), r.caminho()) {
                    ("GET", "/api/mensagens") => Some(RespostaFalsa::json(200, "[]")),
                    ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                    ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &lista)),
                    ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                    ("GET", "/api/pastas") => Some(RespostaFalsa::json(200, "[]")),
                    _ => sincronizacao_vazia(r),
                }
            }
        });
        Self { http, estado }
    }

    fn mudar(&self, mudar: impl FnOnce(&mut Estado)) {
        mudar(&mut self.estado.lock().expect("o servidor"));
    }

    /// Os corpos do `POST /conversa/resumo`, na ordem.
    fn pedidos(&self) -> Vec<Value> {
        self.http
            .recebidas_em("POST", "/api/conversa/resumo")
            .iter()
            .map(|r| serde_json::from_str(r.corpo_texto().unwrap_or("null")).expect("o corpo"))
            .collect()
    }

    fn consultas(&self) -> usize {
        self.http.recebidas_em("GET", "/api/conversa/resumo").len()
    }
}

/// O núcleo com o banco em memória, os falsos, a leitura dos recursos ligada e a sessão da Ana.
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
            tempo_real: ConfigTempoReal {
                espera: |_| Duration::from_millis(50),
                ..ConfigTempoReal::default()
            },
            abrir_socket: Some(Arc::clone(socket) as Arc<dyn AbrirSocket>),
            recursos: ConfigDosRecursos {
                ler: true,
                repetir_apos: Duration::from_millis(100),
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
    while !nucleo.conversas().atuais().iter().any(|c| c.id == DIRETA) || nucleo.recursos().recursos().atual().is_none()
    {
        assert!(inicio.elapsed() < PRAZO, "as conversas e os recursos");
        std::thread::sleep(Duration::from_millis(5));
    }
    nucleo
}

/// A próxima conexão do socket, depois do login dela.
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

/// Deixa a tela andar um pouco, sem esperar nada (para conferir que algo **não** aconteceu).
fn deixar_andar(ui: &mut Ui, quanto: Duration) {
    let inicio = Instant::now();
    while inicio.elapsed() < quanto {
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn abrir_o_chat(ui: &mut Ui, nucleo: &Nucleo, conversa_id: i64) -> FrmChatComponents {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    if !ui.is_open(principal) {
        ui.show(principal).expect("abre");
        ui.process_posted();
    }
    chat::abrir(ui, nucleo, conversa_id).expect("o chat abre");
    let (c, aberta) = chat::aberto(ui).expect("o chat aberto");
    assert_eq!(aberta, conversa_id);
    ui.process_posted();
    ui.update_layout();
    c
}

/// O "Resumir conversa" do cabeçalho abre a janela.
fn abrir_a_janela(ui: &mut Ui, c: &FrmChatComponents) -> FrmResumoConversaComponents {
    assert!(esperar(ui, |ui| c.btnResumirConversa.visible(ui)), "o botão do resumo");
    assert_eq!(c.btnResumirConversa.hint(ui), "Resumir conversa");
    assert!(ui.click(c.btnResumirConversa.id));
    assert!(esperar(ui, |ui| janela::aberta(ui).is_some()), "a janela abre");
    janela::aberta(ui).expect("a janela")
}

/// As pílulas marcadas e se estão ligadas.
fn pilulas(ui: &Ui, j: &FrmResumoConversaComponents) -> Vec<(String, bool, bool)> {
    [j.btnPeriodo24h, j.btnPeriodo7d, j.btnPeriodo30d, j.btnPeriodoRecentes]
        .into_iter()
        .map(|b| (b.text(ui), b.checked(ui), b.enabled(ui)))
        .collect()
}

/// Os assuntos à vista: "título | resumo | pendências | ver".
fn assuntos(ui: &Ui, j: &FrmResumoConversaComponents) -> Vec<String> {
    if !j.lstAssuntos.visible(ui) {
        return Vec::new();
    }
    VirtualList::visible(ui, j.lstAssuntos.id)
        .into_iter()
        .filter_map(|i| {
            let linha = VirtualList::item(ui, j.lstAssuntos.id, i)?;
            let texto = |nome: &str| ui.find_in(linha, nome).map(|id| Label { id }.text(ui));
            let ver = ui.find_in(linha, "btnVerNaConversa").map(|id| Button { id }.text(ui))?;
            Some(format!(
                "{} | {} | {} | {}",
                texto("lblTituloAssunto")?,
                texto("lblResumoAssunto")?,
                texto("lblPendenciasAssunto")?,
                ver
            ))
        })
        .collect()
}

const ASSUNTOS: [&str; 2] = [
    "Orçamento | Bruno fecha até quinta. | • Fechar orçamento\n• Mandar a planilha | Ver na conversa (2 mensagens)",
    "Almoço | Ficou para sexta, no lugar de sempre. |  | Ver na conversa (1 mensagem)",
];

#[test]
fn sem_a_ia_no_servidor_o_botao_fica_escondido() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(false));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let _conexao = conexao(&rt, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &nucleo, DIRETA);
    deixar_andar(ui, NADA_ACONTECE);
    assert!(!c.btnResumirConversa.visible(ui), "sem a IA, sem o resumo");
}

#[test]
fn resumir_consulta_ate_ficar_pronto_mostra_os_assuntos_e_a_janela_de_novo_traz_o_ultimo() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(true));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let _conexao = conexao(&rt, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &nucleo, DIRETA);

    // A janela abre com o convite, a primeira pílula marcada e nada pedido.
    let j = abrir_a_janela(ui, &c);
    assert!(j.lblVazioResumo.visible(ui));
    assert_eq!(
        j.lblVazioResumo.text(ui),
        "Escolha o período e clique em Resumir. As mensagens são separadas por assunto."
    );
    assert_eq!(
        pilulas(ui, &j),
        [
            ("Últimas 24 horas".to_owned(), true, true),
            ("7 dias".to_owned(), false, true),
            ("30 dias".to_owned(), false, true),
            ("Últimas 400 mensagens".to_owned(), false, true),
        ]
    );
    assert_eq!(j.btnResumir.text(ui), "Resumir");
    assert!(servidor.pedidos().is_empty());

    // "7 dias" e "Resumir": o pedido leva a conversa e o período, e a janela espera a IA.
    assert!(ui.click(j.btnPeriodo7d.id));
    assert!(j.btnPeriodo7d.checked(ui) && !j.btnPeriodo24h.checked(ui));
    assert!(ui.click(j.btnResumir.id));
    assert!(esperar(ui, |ui| j.lytResumindo.visible(ui)), "resumindo");
    assert_eq!(j.lblResumindo.text(ui), "Resumindo 37 mensagens...");
    assert!(
        pilulas(ui, &j).iter().all(|(_, _, ligada)| !ligada),
        "as pílulas desligadas"
    );
    assert!(!j.btnResumir.enabled(ui));
    assert_eq!(servidor.pedidos(), [json!({"conversa_id": DIRETA, "periodo": "7d"})]);

    // A cada 2 s, a consulta; pronto, os assuntos.
    assert!(esperar(ui, |ui| j.lstAssuntos.visible(ui)), "os assuntos");
    assert!(esperar(ui, |ui| assuntos(ui, &j) == ASSUNTOS), "{:?}", assuntos(ui, &j));
    assert_eq!(servidor.consultas(), 2);
    assert!(!j.lytResumindo.visible(ui));
    assert!(
        j.lblGeradoEm.text(ui).ends_with("· 7 dias · 37 mensagens"),
        "{}",
        j.lblGeradoEm.text(ui)
    );
    assert!(j.lblGeradoEm.text(ui).starts_with("Resumo de "));
    assert_eq!(
        j.lblAvisoIa.text(ui),
        "Gerado por IA a partir de 37 mensagens. Confira na conversa antes de agir."
    );
    assert_eq!(j.btnResumir.text(ui), "Resumir de novo");
    assert!(pilulas(ui, &j).iter().all(|(_, _, ligada)| *ligada));

    // "Ver na conversa": a janela fecha (e o chat vai à mensagem, 7.8).
    let ver = VirtualList::item(ui, j.lstAssuntos.id, 0)
        .and_then(|linha| ui.find_in(linha, "btnVerNaConversa"))
        .expect("o ver do primeiro assunto");
    assert!(ui.click(ver));
    assert!(esperar(ui, |ui| janela::aberta(ui).is_none()), "a janela fecha");

    // A janela de novo: o último resumo volta na hora, com o período dele, sem pedir.
    let j = abrir_a_janela(ui, &c);
    assert!(esperar(ui, |ui| assuntos(ui, &j) == ASSUNTOS), "o guardado");
    assert!(j.btnPeriodo7d.checked(ui));
    deixar_andar(ui, NADA_ACONTECE);
    assert_eq!(servidor.pedidos().len(), 1, "nada pedido de novo");
    assert_eq!(servidor.consultas(), 2, "o pronto não é consultado");
}

#[test]
fn o_pedido_recusado_mostra_o_motivo_e_fechar_larga_a_consulta() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(true));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let _conexao = conexao(&rt, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &nucleo, DIRETA);

    servidor.mudar(|s| s.pedir = (400, json!({"error": "A IA não está configurada."})));
    let j = abrir_a_janela(ui, &c);
    assert!(ui.click(j.btnResumir.id));
    assert!(esperar(ui, |ui| j.lblErroResumo.visible(ui)), "o motivo");
    assert_eq!(j.lblErroResumo.text(ui), "A IA não está configurada.");
    assert_eq!(j.btnResumir.text(ui), "Resumir");

    // O em andamento: fechar a janela larga a consulta.
    servidor.mudar(|s| {
        s.pedir = (200, processando());
        s.consultas = vec![(200, processando())];
    });
    assert!(ui.click(j.btnResumir.id));
    assert!(esperar(ui, |_| servidor.consultas() == 1), "a primeira consulta");
    assert!(ui.click(j.btnFecharResumo.id));
    assert!(esperar(ui, |ui| janela::aberta(ui).is_none()), "a janela fecha");
    let depois = servidor.consultas();
    deixar_andar(ui, Duration::from_millis(2600));
    assert_eq!(servidor.consultas(), depois, "a janela fechada não consulta");
}

/// A pasta das fotos: `CONVERSA_FOTOS` ou `target/fotos` na raiz do *workspace*.
fn pasta_das_fotos() -> std::path::PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// As fotos da janela do resumo (resumindo, e com os assuntos), desenhadas pelo renderizador da
/// janela, fora da tela, com os servidores falsos (para a comparação visual, 👤). Não roda com os
/// outros testes: `cargo test -p conversa --test resumo_da_conversa fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_do_resumo() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(true));
    servidor.mudar(|s| s.consultas = vec![(200, processando())]);
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let _conexao = conexao(&rt, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    let c = abrir_o_chat(&mut h.ui, &nucleo, DIRETA);
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    let foto_da_janela = |h: &mut aylis::headless::Headless, nome: &str| {
        for _ in 0..20 {
            h.ui.process_posted();
            h.settle();
            std::thread::sleep(Duration::from_millis(5));
        }
        let form = janela::aberta(&h.ui).expect("a janela").form.id;
        let (largura, altura) =
            h.ui.control(form)
                .map(|cb| (cb.width(), cb.height()))
                .expect("o tamanho");
        let _ = h.ui.render_png(form, largura, altura, 1.5);
        h.advance(1.0);
        let png =
            h.ui.render_png(form, largura, altura, 1.5)
                .expect("o renderizador fora da tela");
        std::fs::write(fotos.join(nome), png).expect("a foto gravada");
    };
    let j = abrir_a_janela(&mut h.ui, &c);
    foto_da_janela(&mut h, "resumo-convite.png");
    assert!(h.ui.click(j.btnPeriodo7d.id));
    assert!(h.ui.click(j.btnResumir.id));
    assert!(esperar(&mut h.ui, |ui| j.lytResumindo.visible(ui)));
    foto_da_janela(&mut h, "resumo-resumindo.png");
    servidor.mudar(|s| s.consultas = vec![(200, pronto())]);
    assert!(esperar(&mut h.ui, |ui| assuntos(ui, &j) == ASSUNTOS));
    foto_da_janela(&mut h, "resumo-assuntos.png");
}
