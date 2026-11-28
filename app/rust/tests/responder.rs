//! Teste da 7.4 (`TODO.md`, FC-502, ENV-06; W `MessageInput.vue`, `stores/chat.ts`
//! `responderMensagem` e `utils/messageReferences.ts`; K `ChatViewModel.responder` e
//! `BarraResposta`): o "Responder" do menu da mensagem, sem janela de verdade, com o banco em
//! memória e o servidor, o armazenamento, o socket e o microfone falsos (nada sai da máquina):
//! - a bolha que responde mostra a citação (quem mandou e a hora, o texto; a oculta, "Mensagem
//!   oculta"), dentro da bolha e sem cortar;
//! - o "Responder" mostra a faixa acima do campo e foca o campo; o Enter manda a
//!   `mensagem_referencia {tipo: 1, origem_mensagem_id}`, a otimista já cita e a faixa sai;
//! - o × e o Esc do campo cancelam (o Esc do menu do campo, não), e a próxima vai sem citação;
//! - a gravação e os arquivos da faixa vão citando.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::controls::{Popover, VirtualList};
use aylis::core::platform::{FileDialogOptions, FileDialogService};
use aylis::core::{ComponentId, Key, KeyEvent, PointF, PointerButton, PointerEvent, RectF, Ui};
use conversa::generated::{FrmChatComponents, Label};
use conversa::telas::chat::gravacao::{ConfigDaGravacao, usar_na_gravacao};
use conversa::telas::chat::ligacao as chat;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoAudio, ConfigDoEnvio, ConfigDoNucleo, Nucleo};
use conversa_midia::{MedidorDoSistema, MicrofoneFalso};
use conversa_modelo::chat::hora_no_fuso;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{AnexosFalsos, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};
use time::macros::datetime;

const PRAZO: Duration = Duration::from_secs(10);
/// O tempo em que nada deve acontecer (a tela já teve as voltas dela).
const QUIETO: Duration = Duration::from_millis(300);
/// A espera do `PUT /mensagem` lento: o bastante para olhar a otimista antes da resposta.
const LENTO: Duration = Duration::from_millis(800);
const SENHA: &str = "senha-do-teste-do-responder";
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;

/// As linhas do chat, na ordem: a pergunta do Bruno, a minha resposta, a do Bruno que cita a
/// minha e a do Bruno que cita uma minha que eu ocultei.
const PERGUNTA: usize = 0;
const MINHA: usize = 1;
const CITA_A_MINHA: usize = 2;
const CITA_A_OCULTA: usize = 3;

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

/// Uma mensagem de texto vista, no formato do `GET /mensagens`.
fn mensagem(id: i64, remetente_id: i64, minuto: i64, conteudo: &str) -> serde_json::Value {
    let remetente = if remetente_id == EU { "Ana" } else { "Bruno" };
    serde_json::json!({
        "id": id,
        "remetente_id": remetente_id,
        "remetente": remetente,
        "conversa_id": DIRETA,
        "inserida": format!("2026-11-15T13:{minuto:02}:00.000Z"),
        "recebida": true,
        "visualizada": true,
        "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": conteudo}],
    })
}

/// A `mensagem_referencia` que o servidor monta para a citação de `citada` (W `MensagemReferencia`).
fn referencia(tipo: i64, citada: &serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "tipo": tipo,
        "mensagem": {
            "id": citada["id"],
            "conversa_id": citada["conversa_id"],
            "remetente": citada["remetente"],
            "inserida": citada["inserida"],
            "excluida_em": citada.get("excluida_em").cloned().unwrap_or(serde_json::Value::Null),
            "conteudos": citada["conteudos"],
            "mensagem_referencia": citada.get("mensagem_referencia").cloned().unwrap_or(serde_json::Value::Null),
        }
    })
}

fn mensagens() -> serde_json::Value {
    let pergunta = mensagem(400, BRUNO, 40, "Você vem amanhã para a reunião das nove?");
    let minha = mensagem(401, EU, 41, "Vou sim. Levo os números do trimestre.");
    let mut cita_a_minha = mensagem(402, BRUNO, 42, "Ótimo, até lá!");
    cita_a_minha["mensagem_referencia"] = referencia(1, &minha);
    let mut oculta = mensagem(399, EU, 30, "O que eu escrevi e ocultei");
    oculta["excluida_em"] = "2026-11-15T13:31:00.000Z".into();
    let mut cita_a_oculta = mensagem(403, BRUNO, 43, "Era sobre o relatório?");
    cita_a_oculta["mensagem_referencia"] = referencia(1, &oculta);
    serde_json::json!([pergunta, minha, cita_a_minha, cita_a_oculta])
}

/// O servidor falso: a lista da *fixture*, os contatos, as mensagens da direta, o `PUT /mensagem`
/// (que grava a nova na lista com a citação montada, como o servidor; lento, se pedido), os anexos
/// e o armazenamento ([`AnexosFalsos`]) e o `POST /conversa/gravando`.
struct Servidor {
    http: ServidorHttpFalso,
    lento: Arc<AtomicBool>,
    anexos: AnexosFalsos,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let lista = Arc::new(Mutex::new(mensagens()));
        let lento = Arc::new(AtomicBool::new(false));
        let anexos = AnexosFalsos::novo(&http);
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        http.despachar({
            let lista = Arc::clone(&lista);
            let lento = Arc::clone(&lento);
            let anexos = anexos.clone();
            move |r| {
                if let Some(resposta) = anexos.responder(r) {
                    return Some(resposta);
                }
                match (r.metodo.as_str(), r.caminho()) {
                    ("GET", "/api/mensagens") if r.parametro("conversa").as_deref() == Some("42") => {
                        Some(RespostaFalsa::json(200, &lista.lock().expect("a lista").to_string()))
                    }
                    ("PUT", "/api/mensagem") => {
                        let corpo: serde_json::Value = serde_json::from_str(r.corpo_texto().unwrap_or("{}")).ok()?;
                        let criada = gravar_a_nova(&mut lista.lock().expect("a lista"), &corpo);
                        let resposta = RespostaFalsa::json(200, &criada.to_string());
                        Some(if lento.load(Ordering::SeqCst) {
                            resposta.com_atraso(LENTO)
                        } else {
                            resposta
                        })
                    }
                    ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                    ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                    ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                    ("POST", "/api/conversa/gravando" | "/api/conversa/digitando") => {
                        Some(RespostaFalsa::json(200, "{}"))
                    }
                    _ => sincronizacao_vazia(r),
                }
            }
        });
        Self { http, lento, anexos }
    }

    /// Os corpos dos `PUT /mensagem`, na ordem.
    fn enviadas(&self) -> Vec<serde_json::Value> {
        self.http
            .recebidas_em("PUT", "/api/mensagem")
            .iter()
            .filter_map(|r| serde_json::from_str(r.corpo_texto()?).ok())
            .collect()
    }
}

/// O que o servidor faz com o `PUT /mensagem`: grava a nova (com a citação montada a partir da
/// `origem_mensagem_id`) e devolve a criada.
fn gravar_a_nova(lista: &mut serde_json::Value, corpo: &serde_json::Value) -> serde_json::Value {
    let mensagens = lista.as_array_mut().expect("a lista é um array");
    let id = 500 + i64::try_from(mensagens.len()).unwrap_or(0);
    let conteudos: Vec<serde_json::Value> = corpo["conteudos"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .enumerate()
        .map(|(i, mut c)| {
            c["id"] = (9500 + id * 10 + i64::try_from(i).unwrap_or(0)).into();
            c
        })
        .collect();
    let citacao = corpo["mensagem_referencia"]["origem_mensagem_id"]
        .as_i64()
        .and_then(|origem| mensagens.iter().find(|m| m["id"].as_i64() == Some(origem)).cloned())
        .map(|citada| referencia(corpo["mensagem_referencia"]["tipo"].as_i64().unwrap_or(1), &citada));
    let inserida = format!("2026-11-15T14:00:{:02}.000Z", id % 60);
    let mut nova = serde_json::json!({
        "id": id,
        "remetente_id": EU,
        "remetente": "Ana",
        "conversa_id": DIRETA,
        "inserida": inserida,
        "recebida": false,
        "visualizada": false,
        "conteudos": conteudos,
    });
    if let Some(citacao) = &citacao {
        nova["mensagem_referencia"] = citacao.clone();
    }
    mensagens.push(nova);
    serde_json::json!({
        "id": id, "usuario_id": EU, "conversa_id": DIRETA, "inserida": inserida, "alterada": null,
        "visivel_em": null, "excluida_em": null, "excluida_por": null,
        "mensagem_referencia": citacao,
    })
}

/// O núcleo com o banco em memória, o servidor e o socket falsos, a sessão da Ana (7) e o medidor
/// dos áudios que saem. A fila espera uma hora para tentar de novo.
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
            audio: ConfigDoAudio {
                medidor: Some(Arc::new(MedidorDoSistema)),
                ..ConfigDoAudio::default()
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

/// O que o teste guarda (o servidor e o socket ficam vivos até o fim).
struct Cenario {
    _rt: tokio::runtime::Runtime,
    servidor: Servidor,
    _socket: Arc<SocketFalso>,
    pasta: tempfile::TempDir,
    nucleo: Nucleo,
    microfone: MicrofoneFalso,
}

fn cenario() -> Cenario {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let microfone = MicrofoneFalso::novo();
    microfone.com_trechos_de(2.0);
    Cenario {
        _rt: rt,
        servidor,
        _socket: socket,
        pasta,
        nucleo,
        microfone,
    }
}

/// O diálogo de arquivo do sistema, falso: devolve as escolhas postas pelo teste, na ordem (sem
/// escolha, o cancelar).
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

    fn escolher(&self, caminhos: &[&Path]) {
        let escolha = caminhos.iter().map(|c| c.display().to_string()).collect();
        self.escolhas.lock().expect("as escolhas").push_back(escolha);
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

/// As voltas da tela por [`QUIETO`]: o que tinha de acontecer, aconteceu.
fn sossegar(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < QUIETO {
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A janela principal e o chat da direta abertos, com as quatro mensagens à mostra e o microfone
/// falso na gravação.
fn abrir_o_chat(ui: &mut Ui, cenario: &Cenario) -> (ComponentId, FrmChatComponents) {
    usar_na_gravacao(
        ui,
        ConfigDaGravacao {
            microfone: Arc::new(cenario.microfone.clone()),
            pasta: cenario.pasta.path().join("gravacoes"),
            intervalo_do_aviso: Duration::from_secs(3600),
        },
    );
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, &cenario.nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    let lista = c.lstMensagens.id;
    assert!(
        esperar(ui, |ui| c.lstMensagens.item_count(ui) == 4
            && (0..4).all(|i| VirtualList::visible(ui, lista).contains(&i))),
        "as quatro mensagens à mostra"
    );
    sossegar(ui);
    (principal, c)
}

/// A cópia de `modelo` na linha `indice`.
fn na_linha(ui: &Ui, c: &FrmChatComponents, indice: usize, modelo: ComponentId) -> ComponentId {
    VirtualList::part(ui, c.lstMensagens.id, indice, modelo).unwrap_or_else(|| panic!("a peça na linha {indice}"))
}

fn visivel(ui: &Ui, id: ComponentId) -> bool {
    ui.control(id).is_some_and(|cb| cb.visible())
}

/// A bolha à mostra na linha `indice`.
fn bolha(ui: &Ui, c: &FrmChatComponents, indice: usize) -> ComponentId {
    [c.pnlBolhaOutro.id, c.pnlBolhaPropria.id]
        .into_iter()
        .map(|modelo| na_linha(ui, c, indice, modelo))
        .find(|&id| visivel(ui, id))
        .unwrap_or_else(|| panic!("a linha {indice} tem bolha"))
}

fn lugar(ui: &Ui, id: ComponentId) -> RectF {
    ui.absolute_rect(id).expect("o componente tem lugar")
}

fn meio(ui: &Ui, id: ComponentId) -> PointF {
    let r = lugar(ui, id);
    PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0)
}

fn mouse(posicao: PointF, botao: PointerButton) -> PointerEvent {
    PointerEvent {
        position: posicao,
        button: botao,
        click_count: 1,
        ..PointerEvent::default()
    }
}

fn clicar_com(ui: &mut Ui, form: ComponentId, posicao: PointF, botao: PointerButton) {
    ui.pointer_move(form, mouse(posicao, PointerButton::Primary));
    ui.process_posted();
    ui.pointer_down(form, mouse(posicao, botao));
    ui.pointer_up(form, mouse(posicao, botao));
    ui.process_posted();
    ui.update_layout();
}

fn tecla(ui: &mut Ui, form: ComponentId, key: Key) {
    ui.key_down(
        form,
        KeyEvent {
            key,
            ..KeyEvent::default()
        },
    );
    ui.process_posted();
    ui.update_layout();
}

/// O clique direito na bolha da linha `indice` abre o menu da mensagem.
fn abrir_o_menu(ui: &mut Ui, principal: ComponentId, c: &FrmChatComponents, indice: usize) {
    let ponto = meio(ui, bolha(ui, c, indice));
    clicar_com(ui, principal, ponto, PointerButton::Secondary);
    assert!(
        esperar(ui, |ui| Popover::is_open(ui, c.popAcoesMensagem.id)),
        "o menu abre"
    );
}

/// A pasta das fotos: `CONVERSA_FOTOS` ou `target/fotos` na raiz do *workspace*.
fn pasta_das_fotos() -> PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// O menu do sistema (o `PopupMenu` do campo e o do "+") aberto na janela.
fn menu_de_sistema(ui: &Ui, form: ComponentId) -> bool {
    ui.children(form)
        .iter()
        .any(|&filho| ui.class_name(filho) == Some("MenuOverlay"))
}

/// O "Responder" do menu da mensagem da linha `indice`.
fn responder(ui: &mut Ui, principal: ComponentId, c: &FrmChatComponents, indice: usize) {
    abrir_o_menu(ui, principal, c, indice);
    assert!(ui.click(c.btnResponderMensagem.id), "o clique no Responder");
    ui.process_posted();
    assert!(
        esperar(ui, |ui| c.pnlRespondendoMensagem.visible(ui)),
        "a faixa da citação aparece"
    );
}

/// O texto no campo e o Enter.
fn mandar(ui: &mut Ui, principal: ComponentId, c: &FrmChatComponents, texto: &str) {
    ui.set_focus(c.memMensagem.id);
    ui.text_input(principal, texto);
    ui.process_posted();
    tecla(ui, principal, Key::Enter);
}

/// O título e o texto da citação na linha `indice` (o lado de quem mandou), se ela está à mostra.
fn citacao_na_linha(ui: &Ui, c: &FrmChatComponents, indice: usize) -> Option<(String, String, bool)> {
    let minha = visivel(ui, na_linha(ui, c, indice, c.pnlBolhaPropria.id));
    let (painel, titulo, texto) = if minha {
        (
            c.pnlCitacaoPropria.id,
            c.lblTituloCitacaoPropria.id,
            c.lblTextoCitacaoPropria.id,
        )
    } else {
        (
            c.pnlCitacaoOutro.id,
            c.lblTituloCitacaoOutro.id,
            c.lblTextoCitacaoOutro.id,
        )
    };
    if !visivel(ui, na_linha(ui, c, indice, painel)) {
        return None;
    }
    let titulo = Label {
        id: na_linha(ui, c, indice, titulo),
    };
    let texto = Label {
        id: na_linha(ui, c, indice, texto),
    };
    Some((titulo.text(ui), texto.text(ui), texto.font_italic(ui)))
}

/// A hora de `inserida` (ISO, UTC) no fuso do computador, como a citação a mostra.
fn hora(inserida: time::OffsetDateTime) -> String {
    hora_no_fuso(inserida, conversa_registro::fuso_local(inserida))
}

/// A bolha que responde mostra a citação em cima do conteúdo (W `BolhaReferencia.vue`): quem
/// mandou a citada e a hora dela, e o texto dela; a citada oculta, "Mensagem oculta" em itálico. A
/// que não responde não tem citação.
#[test]
fn a_bolha_que_responde_mostra_a_citacao_com_quem_mandou_e_a_hora() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (_, c) = abrir_o_chat(ui, &cenario);

    assert_eq!(citacao_na_linha(ui, &c, PERGUNTA), None);
    assert_eq!(citacao_na_linha(ui, &c, MINHA), None);
    assert_eq!(
        citacao_na_linha(ui, &c, CITA_A_MINHA),
        Some((
            format!("Ana · {}", hora(datetime!(2026-11-15 13:41:00 UTC))),
            "Vou sim. Levo os números do trimestre.".to_owned(),
            false
        ))
    );
    assert_eq!(
        citacao_na_linha(ui, &c, CITA_A_OCULTA),
        Some((
            format!("Ana · {}", hora(datetime!(2026-11-15 13:30:00 UTC))),
            "Mensagem oculta".to_owned(),
            true
        )),
        "a citada oculta não mostra o conteúdo"
    );

    // A citação fica dentro da bolha, em cima do texto, e a bolha cabe nela.
    let bolha = lugar(ui, bolha(ui, &c, CITA_A_MINHA));
    let citacao = lugar(ui, na_linha(ui, &c, CITA_A_MINHA, c.pnlCitacaoOutro.id));
    let texto = lugar(ui, na_linha(ui, &c, CITA_A_MINHA, c.mdTextoOutro.id));
    assert!(
        citacao.x >= bolha.x
            && citacao.right() <= bolha.right() + 0.5
            && citacao.y >= bolha.y
            && citacao.bottom() <= texto.y + 0.5,
        "a citação em cima do texto, dentro da bolha: {citacao:?} {texto:?} {bolha:?}"
    );
    let titulo = Label {
        id: na_linha(ui, &c, CITA_A_MINHA, c.lblTituloCitacaoOutro.id),
    };
    let corpo = Label {
        id: na_linha(ui, &c, CITA_A_MINHA, c.lblTextoCitacaoOutro.id),
    };
    for rotulo in [titulo, corpo] {
        let r = lugar(ui, rotulo.id);
        assert!(
            r.right() <= citacao.right() + 0.5,
            "o texto cabe na citação: {r:?} {citacao:?}"
        );
        let medida = ui.measure_text(
            &rotulo.text(ui),
            &aylis::core::TextStyle {
                font: ui.font_of(rotulo.id),
                ..aylis::core::TextStyle::default()
            },
        );
        assert!(
            medida.width <= r.width + 0.5,
            "sem cortar: {} em {r:?}",
            rotulo.text(ui)
        );
    }
}

/// O "Responder" (W `responderMensagem`): a faixa acima do campo com quem mandou e o resumo, o ×
/// "Cancelar resposta" e o foco no campo. O Enter manda a `mensagem_referencia {tipo: 1,
/// origem_mensagem_id}`; a otimista já mostra a citação, antes de o servidor responder, e a faixa
/// sai.
#[test]
fn o_responder_mostra_a_faixa_e_o_enter_manda_citando_com_a_otimista_ja_citando() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario);
    assert!(!c.pnlRespondendoMensagem.visible(ui), "sem resposta, sem a faixa");

    responder(ui, principal, &c, PERGUNTA);
    assert!(!Popover::is_open(ui, c.popAcoesMensagem.id), "o menu fecha");
    assert_eq!(c.lblRespondendoMensagem.text(ui), "Bruno");
    assert_eq!(
        c.lblResumoRespondendoMensagem.text(ui),
        "Você vem amanhã para a reunião das nove?"
    );
    assert_eq!(c.btnCancelarResposta.hint(ui), "Cancelar resposta");
    assert_eq!(ui.focused(principal), Some(c.memMensagem.id), "o foco no campo");
    let (faixa, campo) = (lugar(ui, c.pnlRespondendoMensagem.id), lugar(ui, c.memMensagem.id));
    assert!(
        faixa.bottom() <= campo.y + 0.5 && faixa.width >= campo.width,
        "a faixa acima do campo: {faixa:?} {campo:?}"
    );
    assert!(
        !c.pnlRespondendoPostagem.visible(ui),
        "a faixa da postagem não aparece junto"
    );

    // O Enter: a otimista aparece com a citação antes de o servidor responder (lento).
    cenario.servidor.lento.store(true, Ordering::SeqCst);
    mandar(ui, principal, &c, "Sim, às nove.");
    let enviou = Instant::now();
    assert!(
        esperar(ui, |ui| c.lstMensagens.item_count(ui) == 5
            && VirtualList::visible(ui, c.lstMensagens.id).contains(&4)
            && citacao_na_linha(ui, &c, 4).is_some()),
        "a otimista com a citação"
    );
    assert!(enviou.elapsed() < LENTO, "antes da resposta do servidor");
    assert_eq!(
        citacao_na_linha(ui, &c, 4),
        Some((
            format!("Bruno · {}", hora(datetime!(2026-11-15 13:40:00 UTC))),
            "Você vem amanhã para a reunião das nove?".to_owned(),
            false
        ))
    );
    assert!(!c.pnlRespondendoMensagem.visible(ui), "a faixa sai ao mandar");
    assert!(c.memMensagem.text(ui).is_empty());

    // O PUT /mensagem com a referência.
    assert!(
        esperar(ui, |_| cenario.servidor.enviadas().len() == 1),
        "a mensagem foi"
    );
    assert_eq!(
        cenario.servidor.enviadas()[0],
        serde_json::json!({"conversa_id": DIRETA,
            "mensagem_referencia": {"tipo": 1, "origem_mensagem_id": 400},
            "conteudos": [{"ordem": 1, "tipo": 1, "conteudo": "Sim, às nove."}]})
    );
    // A real fica no lugar, com a citação.
    std::thread::sleep(LENTO);
    sossegar(ui);
    assert_eq!(c.lstMensagens.item_count(ui), 5);
    assert_eq!(
        citacao_na_linha(ui, &c, 4).map(|(_, texto, _)| texto).as_deref(),
        Some("Você vem amanhã para a reunião das nove?")
    );
}

/// O × "Cancelar resposta" e o Esc do campo cancelam a resposta, e a próxima vai sem a citação. O
/// Esc que fecha o menu do campo não cancela: o menu fica com ele.
#[test]
fn o_x_e_o_esc_cancelam_e_a_proxima_vai_sem_citacao() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario);

    // A minha também se responde.
    responder(ui, principal, &c, MINHA);
    assert_eq!(c.lblRespondendoMensagem.text(ui), "Ana");
    assert_eq!(
        c.lblResumoRespondendoMensagem.text(ui),
        "Vou sim. Levo os números do trimestre."
    );
    // O clique do mouse no ×, com o foco fora do campo (no texto de uma bolha, que o clique foca).
    ui.set_focus(na_linha(ui, &c, MINHA, c.mdTextoPropria.id));
    assert_ne!(ui.focused(principal), Some(c.memMensagem.id));
    let x = meio(ui, c.btnCancelarResposta.id);
    clicar_com(ui, principal, x, PointerButton::Primary);
    assert!(
        esperar(ui, |ui| !c.pnlRespondendoMensagem.visible(ui)),
        "o × tira a faixa"
    );
    assert_eq!(ui.focused(principal), Some(c.memMensagem.id), "o foco volta ao campo");

    // O Esc que fecha o menu do campo fica com o menu; o Esc no campo cancela.
    responder(ui, principal, &c, PERGUNTA);
    clicar_com(ui, principal, meio(ui, c.memMensagem.id), PointerButton::Secondary);
    sossegar(ui);
    assert!(menu_de_sistema(ui, principal), "o menu do campo");
    tecla(ui, principal, Key::Escape);
    assert!(!menu_de_sistema(ui, principal), "o Esc fecha o menu");
    assert!(c.pnlRespondendoMensagem.visible(ui), "e não cancela a resposta");
    ui.set_focus(c.memMensagem.id);
    tecla(ui, principal, Key::Escape);
    assert!(
        esperar(ui, |ui| !c.pnlRespondendoMensagem.visible(ui)),
        "o Esc no campo tira a faixa"
    );
    // Sem a faixa, o Esc no campo não faz nada.
    tecla(ui, principal, Key::Escape);
    assert!(!c.pnlRespondendoMensagem.visible(ui));

    mandar(ui, principal, &c, "Sem citação");
    assert!(
        esperar(ui, |_| cenario.servidor.enviadas().len() == 1),
        "a mensagem foi"
    );
    assert_eq!(
        cenario.servidor.enviadas()[0],
        serde_json::json!({"conversa_id": DIRETA,
            "conteudos": [{"ordem": 1, "tipo": 1, "conteudo": "Sem citação"}]})
    );
}

/// A gravação de voz e os arquivos da faixa respondem como o texto (a fila de envio, 3.9): o `PUT
/// /mensagem` leva a referência, e a faixa sai. A faixa da citação fica acima da dos arquivos.
#[test]
fn a_gravacao_e_os_arquivos_vao_citando() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let dialogo = DialogoFalso::instalar(ui);
    let (principal, c) = abrir_o_chat(ui, &cenario);

    // A gravação: segurar o "Gravar áudio" 0,35 s e soltar.
    responder(ui, principal, &c, PERGUNTA);
    assert!(c.btnGravar.visible(ui), "o campo vazio mostra o Gravar áudio");
    let p = meio(ui, c.btnGravar.id);
    ui.pointer_down(principal, mouse(p, PointerButton::Primary));
    ui.process_posted();
    ui.update_layout();
    assert!(c.pnlRespondendoMensagem.visible(ui), "a faixa fica enquanto grava");
    ui.advance(0.35);
    ui.pointer_up(principal, mouse(p, PointerButton::Primary));
    ui.process_posted();
    assert!(
        esperar(ui, |_| cenario.servidor.enviadas().len() == 1),
        "a gravação foi"
    );
    let gravacao = &cenario.servidor.enviadas()[0];
    assert_eq!(
        gravacao["mensagem_referencia"],
        serde_json::json!({"tipo": 1, "origem_mensagem_id": 400}),
        "{gravacao}"
    );
    assert_eq!(gravacao["conteudos"][0]["tipo"], 5, "{gravacao}");
    assert!(
        esperar(ui, |ui| !c.pnlRespondendoMensagem.visible(ui)),
        "a faixa sai com a gravação"
    );

    // O arquivo: a faixa da citação acima do campo, com o arquivo nele (o campo rico), e o Enter
    // com o texto vazio manda.
    responder(ui, principal, &c, MINHA);
    let nota = cenario.pasta.path().join("nota.txt");
    std::fs::write(&nota, b"os numeros do trimestre").expect("o arquivo");
    dialogo.escolher(&[&nota]);
    assert!(anexar(ui, &c));
    assert!(
        esperar(ui, |ui| conversa::telas::chat::pecas::tem_pecas(ui, c.form.id)),
        "o arquivo no campo"
    );
    let (citando, arquivos) = (lugar(ui, c.pnlRespondendoMensagem.id), lugar(ui, c.memMensagem.id));
    assert!(
        citando.bottom() <= arquivos.y + 0.5,
        "a citação acima do campo com o arquivo: {citando:?} {arquivos:?}"
    );
    ui.set_focus(c.memMensagem.id);
    tecla(ui, principal, Key::Enter);
    assert!(esperar(ui, |_| cenario.servidor.enviadas().len() == 2), "o arquivo foi");
    let arquivo = &cenario.servidor.enviadas()[1];
    assert_eq!(
        arquivo["mensagem_referencia"],
        serde_json::json!({"tipo": 1, "origem_mensagem_id": 401}),
        "{arquivo}"
    );
    assert_eq!(arquivo["conteudos"][0]["tipo"], 3, "{arquivo}");
    assert_eq!(cenario.servidor.anexos.envios(), 2, "a gravação e o arquivo subiram");
    assert!(!c.pnlRespondendoMensagem.visible(ui) && !conversa::telas::chat::pecas::tem_pecas(ui, c.form.id));
}

/// As fotos do responder (as citações nas bolhas, a faixa com a citação, a faixa com o menu do
/// campo, com o menu do "+" e com a barra da gravação, e a otimista já citando), desenhadas pelo
/// renderizador da janela, fora da tela, com os servidores e o microfone falsos. Não roda com os
/// outros testes: `cargo test -p conversa --test responder fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_do_responder() {
    let cenario = cenario();
    let mut h = conversa::app_com(cenario.nucleo.clone())
        .expect("o app abre")
        .headless();
    let (principal, c) = abrir_o_chat(&mut h.ui, &cenario);
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    let foto = |h: &mut aylis::headless::Headless, nome: &str| {
        for _ in 0..20 {
            h.ui.process_posted();
            h.settle();
            std::thread::sleep(Duration::from_millis(5));
        }
        let _ = h.render_png();
        h.advance(1.0);
        let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
        std::fs::write(fotos.join(nome), png).expect("a foto gravada");
    };
    foto(&mut h, "responder-depois-citacoes.png");
    responder(&mut h.ui, principal, &c, PERGUNTA);
    foto(&mut h, "responder-depois-faixa.png");

    // O menu do campo e o do "+" com a faixa.
    let campo = meio(&h.ui, c.memMensagem.id);
    clicar_com(&mut h.ui, principal, campo, PointerButton::Secondary);
    foto(&mut h, "responder-depois-menu-do-campo.png");
    tecla(&mut h.ui, principal, Key::Escape);
    let canto = lugar(&h.ui, c.btnAnexar.id);
    aylis::controls::PopupMenu::popup(&mut h.ui, c.pmnMais.id, PointF::new(canto.x, canto.y));
    foto(&mut h, "responder-depois-menu-do-mais.png");
    tecla(&mut h.ui, principal, Key::Escape);
    assert!(c.pnlRespondendoMensagem.visible(&h.ui), "a faixa continua");

    // A barra da gravação com a faixa: segurando o "Gravar áudio".
    let p = meio(&h.ui, c.btnGravar.id);
    h.ui.pointer_down(principal, mouse(p, PointerButton::Primary));
    h.ui.process_posted();
    h.ui.advance(0.5);
    foto(&mut h, "responder-depois-gravando.png");
    h.ui.pointer_up(principal, mouse(p, PointerButton::Primary));
    h.ui.process_posted();
    assert!(
        esperar(&mut h.ui, |_| cenario.servidor.enviadas().len() == 1),
        "a gravação foi"
    );

    // A otimista já citando (o servidor lento).
    responder(&mut h.ui, principal, &c, CITA_A_OCULTA);
    cenario.servidor.lento.store(true, Ordering::SeqCst);
    mandar(&mut h.ui, principal, &c, "Era, sim. Mando de novo amanhã.");
    assert!(
        esperar(&mut h.ui, |ui| c.lstMensagens.item_count(ui) == 6
            && VirtualList::visible(ui, c.lstMensagens.id).contains(&5)
            && citacao_na_linha(ui, &c, 5).is_some()),
        "a otimista com a citação"
    );
    foto(&mut h, "responder-depois-otimista.png");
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
