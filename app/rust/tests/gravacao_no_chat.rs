//! Teste da 4.9 e da linha da 4.19 (`TODO.md`, FC-406, ANX-11, FC-421; W `MessageInput.vue`, o
//! "Hold-to-send mic logic", `BarraGravacao.vue` e `useAudioRecording.ts`; K `Gravacao.kt` e
//! `GravacaoTest.kt`): a gravação de voz no chat sem janela de verdade, com o banco em memória, o
//! servidor, o armazenamento e o socket falsos, o **microfone falso** (nenhum teste abre o
//! microfone de verdade) e o player falso (nada toca no alto-falante).
//!
//! - **a regra dos 300 ms:** segurar o "Gravar áudio" 0,35 s e soltar envia; o clique curto (0,1
//!   s) trava a barra; sair de cima do botão segurando também trava; o teclado começa travado;
//! - a gravação vai como conteúdo tipo 5, `audio-<ms>.wav`, sozinha na mensagem, com a duração e
//!   a onda medidas no `PUT /anexo` (a linha da 4.19);
//! - o `POST /conversa/gravando` sai enquanto a gravação está aberta e para quando ela fecha;
//! - a barra tem "Descartar", "Pausar gravação", "Ouvir gravação" (pausada) e "Enviar áudio", com
//!   os textos do web; pausar e continuar juntam os trechos; descartar não manda nada;
//! - **o microfone só abre pela ação e só enquanto grava**: fecha ao pausar, enviar, descartar e
//!   fechar o chat; o que não abre avisa na faixa do campo;
//! - o botão só aparece com o campo vazio e a permissão `audio`.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::core::{ComponentId, EventArgs, PointF, PointerButton, PointerEvent, RectF, Ui};
use conversa::componentes::dialogos;
use conversa::generated::FrmConfirmacao;
use conversa::generated::PanelStyle;
use conversa::generated::{FrmChatComponents, FrmGravacaoComponents};
use conversa::telas::chat::audio::usar_o_player;
use conversa::telas::chat::barra_de_gravacao::{barra, barra_a_mostra, estado_da_gravacao};
use conversa::telas::chat::gravacao::{ConfigDaGravacao, EstadoGravacao, usar_na_gravacao};
use conversa::telas::chat::ligacao as chat;
use conversa::telas::permissoes;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoAudio, ConfigDoEnvio, ConfigDoNucleo, Nucleo};
use conversa_midia::{AbridorFalso, MedidorDoSistema, MicrofoneFalso, PlayerAudio};
use conversa_modelo::audio::BARRAS_ONDA;
use conversa_modelo::permissoes::codigo;
use conversa_modelo::permissoes_do_windows::AcessoAoAparelho;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::PermissoesFalsas;
use conversa_testes::{AnexosFalsos, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
/// O que não pode acontecer tem este tempo para (não) acontecer.
const QUIETO: Duration = Duration::from_millis(300);
const SENHA: &str = "senha-do-teste-da-gravacao";
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// A Ana, a conta da sessão.
const EU: i64 = 7;
/// O aviso de gravando, mais rápido no teste.
const INTERVALO_DO_AVISO: Duration = Duration::from_millis(50);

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

/// As permissões que o servidor falso devolve (`None`: o núcleo não as lê, e tudo pode).
type Codigos = Arc<Mutex<Option<Vec<&'static str>>>>;

/// O servidor falso: a lista da *fixture*, os contatos, a direta 42 com a mensagem do Bruno, os
/// anexos e o armazenamento ([`AnexosFalsos`]), o `PUT /mensagem`, que aceita, e o
/// `POST /conversa/gravando`.
struct Servidor {
    http: ServidorHttpFalso,
    anexos: AnexosFalsos,
    codigos: Codigos,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let anexos = AnexosFalsos::novo(&http);
        let codigos = Codigos::default();
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        let do_bruno = serde_json::json!([{
            "id": 1, "remetente_id": 8, "remetente": "Bruno", "conversa_id": DIRETA,
            "inserida": "2026-11-15T14:00:01.000Z", "recebida": true, "visualizada": true,
            "conteudos": [{"id": 9001, "ordem": 1, "tipo": 1, "conteudo": "Oi, Ana!"}],
        }])
        .to_string();
        http.despachar({
            let anexos = anexos.clone();
            let codigos = Arc::clone(&codigos);
            move |r| {
                if let Some(resposta) = anexos.responder(r) {
                    return Some(resposta);
                }
                match (r.metodo.as_str(), r.caminho()) {
                    ("PUT", "/api/mensagem") => Some(RespostaFalsa::json(
                        200,
                        &format!(
                            r#"{{"id":500,"usuario_id":{EU},"conversa_id":{DIRETA},"inserida":"2026-11-15T14:00:02.000Z","alterada":null,"visivel_em":null,"excluida_em":null,"excluida_por":null,"mensagem_referencia":null}}"#
                        ),
                    )),
                    ("GET", "/api/mensagens") if r.parametro("conversa").as_deref() == Some("42") => {
                        Some(RespostaFalsa::json(200, &do_bruno))
                    }
                    ("POST", "/api/conversa/gravando" | "/api/conversa/digitando") => Some(RespostaFalsa::json(200, "{}")),
                    ("GET", "/api/usuario/permissoes") => codigos
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .as_ref()
                        .map(|lista| RespostaFalsa::json(200, &serde_json::to_string(lista).expect("json"))),
                    ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                    ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                    ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                    _ => sincronizacao_vazia(r),
                }
            }
        });
        Self { http, anexos, codigos }
    }

    /// As permissões da conta (antes de montar o núcleo, que então as lê).
    fn permitir(&self, lista: &[&'static str]) {
        *self.codigos.lock().unwrap_or_else(PoisonError::into_inner) = Some(lista.to_vec());
    }

    fn com_permissoes(&self) -> bool {
        self.codigos.lock().unwrap_or_else(PoisonError::into_inner).is_some()
    }

    /// Quantos `POST /conversa/gravando` da direta chegaram.
    fn avisos_de_gravando(&self) -> usize {
        self.http
            .recebidas_em("POST", "/api/conversa/gravando")
            .iter()
            .filter(|r| {
                r.corpo_texto()
                    .and_then(|c| serde_json::from_str::<serde_json::Value>(c).ok())
                    .is_some_and(|c| c["id"] == DIRETA)
            })
            .count()
    }

    /// Os corpos dos `PUT /mensagem`.
    fn mensagens_enviadas(&self) -> Vec<serde_json::Value> {
        self.http
            .recebidas_em("PUT", "/api/mensagem")
            .iter()
            .filter_map(|r| serde_json::from_str(r.corpo_texto()?).ok())
            .collect()
    }
}

/// O núcleo com o banco em memória, o servidor e o socket falsos, a sessão da Ana (7) e o medidor
/// dos áudios que saem (4.19). A fila espera uma hora para tentar de novo.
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
            ler_as_permissoes: servidor.com_permissoes(),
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

/// O que o teste guarda.
struct Cenario {
    _rt: tokio::runtime::Runtime,
    servidor: Servidor,
    nucleo: Nucleo,
    pasta: tempfile::TempDir,
    _socket: Arc<SocketFalso>,
    microfone: MicrofoneFalso,
    tocador: AbridorFalso,
    player: PlayerAudio,
}

impl Cenario {
    /// A pasta onde cada gravação ganha a sua.
    fn gravacoes(&self) -> PathBuf {
        self.pasta.path().join("gravacoes")
    }

    /// O que ficou na pasta das gravações (as pastas e os arquivos delas).
    fn sobras(&self) -> Vec<PathBuf> {
        let Ok(pastas) = std::fs::read_dir(self.gravacoes()) else {
            return Vec::new();
        };
        pastas
            .flatten()
            .flat_map(|p| {
                let mut dentro: Vec<PathBuf> = std::fs::read_dir(p.path())
                    .map(|l| l.flatten().map(|a| a.path()).collect())
                    .unwrap_or_default();
                dentro.push(p.path());
                dentro
            })
            .collect()
    }
}

/// O cenário: o servidor com as `permissoes` (`None`: tudo pode), o microfone falso com trechos de
/// `segundos` e o player falso.
fn cenario(permissoes: Option<&[&'static str]>, segundos: f64) -> Cenario {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    if let Some(lista) = permissoes {
        servidor.permitir(lista);
    }
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let microfone = MicrofoneFalso::novo();
    microfone.com_trechos_de(segundos);
    let tocador = AbridorFalso::com_duracao(None);
    let player = PlayerAudio::novo(Arc::new(tocador.clone()));
    Cenario {
        _rt: rt,
        servidor,
        nucleo,
        pasta,
        _socket: socket,
        microfone,
        tocador,
        player,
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

/// As voltas da tela por [`QUIETO`]: o que tinha de sair, saiu.
fn sossegar(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < QUIETO {
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A janela principal e o chat da direta abertos, com o microfone e o player falsos; o "Gravar
/// áudio" já decidiu se aparece (as permissões chegaram).
fn abrir_o_chat(ui: &mut Ui, cenario: &Cenario) -> (ComponentId, FrmChatComponents, FrmGravacaoComponents) {
    usar_o_player(ui, cenario.player.clone());
    usar_na_gravacao(
        ui,
        ConfigDaGravacao {
            microfone: Arc::new(cenario.microfone.clone()),
            pasta: cenario.gravacoes(),
            intervalo_do_aviso: INTERVALO_DO_AVISO,
        },
    );
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, &cenario.nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(
        esperar(ui, |ui| c.lstMensagens.item_count(ui) == 1),
        "a mensagem do Bruno"
    );
    sossegar(ui);
    let g = barra(ui).expect("a barra da gravação no chat");
    (principal, c, g)
}

fn mouse(posicao: PointF) -> PointerEvent {
    PointerEvent {
        position: posicao,
        button: PointerButton::Primary,
        click_count: 1,
        ..PointerEvent::default()
    }
}

fn lugar(ui: &Ui, id: ComponentId) -> RectF {
    ui.absolute_rect(id).expect("o controle tem lugar")
}

fn centro(r: RectF) -> PointF {
    PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0)
}

/// Aperta o "Gravar áudio", segura `segundos` (o relógio da tela) e solta no mesmo lugar.
fn segurar_e_soltar(ui: &mut Ui, principal: ComponentId, c: &FrmChatComponents, segundos: f64) {
    let p = centro(lugar(ui, c.btnGravar.id));
    ui.pointer_down(principal, mouse(p));
    ui.process_posted();
    ui.advance(segundos);
    ui.pointer_up(principal, mouse(p));
    ui.process_posted();
}

/// O clique de um botão da barra.
fn clicar(ui: &mut Ui, id: ComponentId) {
    ui.click(id);
    ui.process_posted();
    ui.update_layout();
}

/// O único anexo que subiu: o corpo do `PUT /anexo` dele.
fn o_anexo_enviado(cenario: &Cenario) -> serde_json::Value {
    let identificadores = cenario.servidor.anexos.identificadores();
    assert_eq!(identificadores.len(), 1, "um anexo só: {identificadores:?}");
    cenario
        .servidor
        .anexos
        .pedido(&identificadores[0])
        .expect("o PUT /anexo")
}

fn eh_nome_de_gravacao(nome: &str) -> bool {
    nome.strip_prefix("audio-")
        .and_then(|resto| resto.strip_suffix(".wav"))
        .is_some_and(|numero| !numero.is_empty() && numero.bytes().all(|b| b.is_ascii_digit()))
}

#[test]
fn segurar_e_soltar_envia_a_gravacao_tipo_5_com_a_duracao_e_a_onda_e_para_o_aviso() {
    let cenario = cenario(None, 2.0);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c, g) = abrir_o_chat(ui, &cenario);
    assert!(c.btnGravar.visible(ui), "o campo vazio mostra o \"Gravar áudio\"");
    assert_eq!(c.btnGravar.hint(ui), "Gravar áudio");
    assert!(!c.btnEnviar.visible(ui));
    assert_eq!(cenario.microfone.aberturas(), 0, "abrir o chat não abre o microfone");
    assert_eq!(cenario.servidor.avisos_de_gravando(), 0);

    // Apertou: grava, com a barra no lugar do campo, e avisa que está gravando.
    let p = centro(lugar(ui, c.btnGravar.id));
    ui.pointer_down(principal, mouse(p));
    ui.process_posted();
    assert_eq!(
        estado_da_gravacao(ui),
        Some(EstadoGravacao::Gravando { travada: false })
    );
    assert!(cenario.microfone.aberto(), "o microfone abre ao apertar");
    assert!(barra_a_mostra(ui) && !c.memMensagem.visible(ui) && !c.lytEnviar.visible(ui));
    assert!(g.tmrGravacao.enabled(ui));
    assert!(
        esperar(ui, |_| cenario.servidor.avisos_de_gravando() >= 2),
        "o aviso repete"
    );

    // Segurou 0,35 s e soltou: vai.
    ui.advance(0.35);
    ui.pointer_up(principal, mouse(p));
    ui.process_posted();
    assert_eq!(estado_da_gravacao(ui), Some(EstadoGravacao::Parada));
    assert!(!cenario.microfone.aberto(), "o microfone fecha ao enviar");
    assert!(!barra_a_mostra(ui) && c.memMensagem.visible(ui) && c.lytEnviar.visible(ui));
    assert!(!g.tmrGravacao.enabled(ui));
    assert!(
        esperar(ui, |_| !cenario.servidor.mensagens_enviadas().is_empty()),
        "a mensagem foi"
    );

    // O anexo: a gravação (tipo 5), com o nome do web em WAV, a duração e as 48 barras (4.19).
    let anexo = o_anexo_enviado(&cenario);
    assert_eq!(anexo["tipo"], 5, "{anexo}");
    let nome = anexo["nome"].as_str().expect("o nome");
    assert!(eh_nome_de_gravacao(nome), "{nome}");
    assert_eq!(anexo["extensao"], "wav");
    assert_eq!(anexo["duracao"].as_f64(), Some(2.0), "{anexo}");
    let onda = anexo["intensidade"].as_array().expect("a onda");
    assert_eq!(onda.len(), BARRAS_ONDA);
    assert!(onda.iter().all(|n| n.as_i64().is_some_and(|n| n > 0)), "{onda:?}");

    // A mensagem: só a gravação, sem texto.
    let mensagem = &cenario.servidor.mensagens_enviadas()[0];
    let conteudos = mensagem["conteudos"].as_array().expect("os conteúdos");
    assert_eq!(conteudos.len(), 1, "{mensagem}");
    assert_eq!(conteudos[0]["tipo"], 5);
    assert_eq!(conteudos[0]["conteudo"], anexo["identificador"]);

    // O aviso parou; os trechos saíram, e fica só o arquivo que a fila lê.
    let avisos = cenario.servidor.avisos_de_gravando();
    sossegar(ui);
    assert_eq!(
        cenario.servidor.avisos_de_gravando(),
        avisos,
        "o aviso para com a gravação"
    );
    let sobras = cenario.sobras();
    let arquivos: Vec<&PathBuf> = sobras.iter().filter(|p| p.is_file()).collect();
    assert_eq!(arquivos.len(), 1, "{sobras:?}");
    assert!(arquivos[0].file_name().is_some_and(|n| n.to_string_lossy() == nome));
    assert_eq!((cenario.microfone.aberturas(), cenario.microfone.fechamentos()), (1, 1));
}

#[test]
fn o_clique_curto_trava_e_a_barra_pausa_ouve_continua_e_envia_os_trechos_juntos() {
    let cenario = cenario(None, 1.0);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c, g) = abrir_o_chat(ui, &cenario);

    // O clique curto (0,1 s): a barra fica, travada, e nada vai.
    segurar_e_soltar(ui, principal, &c, 0.1);
    assert_eq!(estado_da_gravacao(ui), Some(EstadoGravacao::Gravando { travada: true }));
    assert!(barra_a_mostra(ui) && cenario.microfone.aberto());
    assert_eq!(cenario.microfone.aberturas(), 1, "o soltar não vira outro clique");
    assert_eq!(g.btnDescartarGravacao.hint(ui), "Descartar");
    assert_eq!(g.btnPausarGravacao.hint(ui), "Pausar gravação");
    assert_eq!(g.btnEnviarGravacao.hint(ui), "Enviar áudio");
    assert!(!g.btnOuvirGravacao.visible(ui), "gravando, não há o que ouvir");
    assert_eq!(g.pnlBarraGravacao.style(ui), PanelStyle::BarraGravacao);
    for _ in 0..10 {
        ui.advance(0.1);
    }
    assert_eq!(g.lblTempoGravacao.text(ui), "0:01", "o tempo anda no relógio da tela");
    // A onda corre com o nível do microfone, um por tique, os mais novos à direita (o começo
    // ainda vazio).
    let picos = ui
        .get::<aylis::controls::Waveform>(g.wavGravacao.id)
        .map(|onda| onda.peaks().to_vec())
        .expect("a onda");
    assert_eq!(picos.len(), BARRAS_ONDA);
    assert_eq!(picos[0], 0.0, "{picos:?}");
    assert!(picos[BARRAS_ONDA - 8..].iter().all(|&nivel| nivel >= 0.2), "{picos:?}");

    // Pausar: o microfone fecha; dá para ouvir.
    clicar(ui, g.btnPausarGravacao.id);
    assert_eq!(estado_da_gravacao(ui), Some(EstadoGravacao::Pausada));
    assert!(!cenario.microfone.aberto(), "pausada, o microfone fica fechado");
    assert!(g.btnOuvirGravacao.visible(ui));
    assert_eq!(g.btnOuvirGravacao.hint(ui), "Ouvir gravação");
    assert_eq!(g.btnPausarGravacao.hint(ui), "Continuar gravação");
    assert_eq!(g.pnlBarraGravacao.style(ui), PanelStyle::BarraGravacaoPausada);
    assert_eq!(g.lblTempoGravacao.text(ui), "0:01");
    assert!(
        esperar(ui, |_| cenario.servidor.avisos_de_gravando() >= 2),
        "pausada também avisa"
    );

    // Ouvir: os trechos juntos tocam no player (o falso); de novo, pausa.
    clicar(ui, g.btnOuvirGravacao.id);
    assert_eq!(g.btnOuvirGravacao.hint(ui), "Parar preview", "abrindo para tocar");
    // O player abre o arquivo na thread dele.
    assert!(esperar(ui, |_| !cenario.tocador.abertos().is_empty()), "a prévia abre");
    let abertos = cenario.tocador.abertos();
    assert_eq!(abertos.len(), 1, "{abertos:?}");
    assert!(abertos[0].ends_with("ouvir.wav"));
    assert!(esperar(ui, |_| cenario.player.estado().tocando), "a prévia toca");
    assert!(cenario.tocador.tocando());
    ui.advance(0.1);
    assert_eq!(g.btnOuvirGravacao.hint(ui), "Parar preview");
    assert_eq!(g.btnOuvirGravacao.icon(ui), "stop");
    clicar(ui, g.btnOuvirGravacao.id);
    assert!(!cenario.tocador.tocando());
    assert_eq!(g.btnOuvirGravacao.hint(ui), "Ouvir gravação");

    // Continuar: a prévia sai do player e outro trecho abre o microfone.
    clicar(ui, g.btnPausarGravacao.id);
    assert_eq!(estado_da_gravacao(ui), Some(EstadoGravacao::Gravando { travada: true }));
    assert!(cenario.microfone.aberto() && cenario.microfone.aberturas() == 2);
    assert!(cenario.player.estado().chave.is_none(), "a prévia parou");

    // Enviar: os dois trechos de 1 s juntos.
    clicar(ui, g.btnEnviarGravacao.id);
    assert_eq!(estado_da_gravacao(ui), Some(EstadoGravacao::Parada));
    assert!(!cenario.microfone.aberto());
    assert!(
        esperar(ui, |_| !cenario.servidor.mensagens_enviadas().is_empty()),
        "a mensagem foi"
    );
    let anexo = o_anexo_enviado(&cenario);
    assert_eq!(
        (anexo["tipo"].as_i64(), anexo["duracao"].as_f64()),
        (Some(5), Some(2.0)),
        "{anexo}"
    );
}

#[test]
fn descartar_nao_manda_nada_e_apaga_os_trechos() {
    let cenario = cenario(None, 1.0);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c, g) = abrir_o_chat(ui, &cenario);
    segurar_e_soltar(ui, principal, &c, 0.1);
    clicar(ui, g.btnPausarGravacao.id);
    clicar(ui, g.btnPausarGravacao.id);
    assert_eq!(cenario.microfone.aberturas(), 2);
    assert!(!cenario.sobras().is_empty(), "o trecho pausado está no disco");

    clicar(ui, g.btnDescartarGravacao.id);
    assert_eq!(estado_da_gravacao(ui), Some(EstadoGravacao::Parada));
    assert!(!cenario.microfone.aberto(), "descartar fecha o microfone");
    assert!(!barra_a_mostra(ui) && c.memMensagem.visible(ui));
    assert!(cenario.sobras().is_empty(), "nada fica: {:?}", cenario.sobras());
    let avisos = cenario.servidor.avisos_de_gravando();
    sossegar(ui);
    assert_eq!(cenario.servidor.avisos_de_gravando(), avisos, "o aviso parou");
    assert!(cenario.servidor.mensagens_enviadas().is_empty(), "nada vai");
    assert!(cenario.servidor.anexos.identificadores().is_empty());
}

#[test]
fn fechar_o_chat_gravando_fecha_o_microfone_e_nada_vai() {
    let cenario = cenario(None, 1.0);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c, _) = abrir_o_chat(ui, &cenario);
    segurar_e_soltar(ui, principal, &c, 0.1);
    assert!(cenario.microfone.aberto());

    chat::fechar(ui);
    ui.process_posted();
    assert!(!cenario.microfone.aberto(), "o chat fechado não fica com o microfone");
    assert!(cenario.sobras().is_empty(), "{:?}", cenario.sobras());
    let avisos = cenario.servidor.avisos_de_gravando();
    sossegar(ui);
    assert_eq!(cenario.servidor.avisos_de_gravando(), avisos, "o aviso parou");
    assert!(cenario.servidor.mensagens_enviadas().is_empty());
}

#[test]
fn sair_de_cima_do_botao_segurando_trava_e_o_teclado_comeca_travado() {
    let cenario = cenario(None, 1.0);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c, g) = abrir_o_chat(ui, &cenario);

    let r = lugar(ui, c.btnGravar.id);
    let p = centro(r);
    ui.pointer_down(principal, mouse(p));
    ui.process_posted();
    // Dentro do botão, o segurar continua; fora, acaba.
    ui.pointer_move(principal, mouse(PointF::new(p.x + 2.0, p.y)));
    ui.pointer_move(principal, mouse(PointF::new(r.x - 60.0, r.y - 40.0)));
    ui.advance(0.6);
    ui.pointer_up(principal, mouse(PointF::new(r.x - 60.0, r.y - 40.0)));
    ui.process_posted();
    assert_eq!(estado_da_gravacao(ui), Some(EstadoGravacao::Gravando { travada: true }));
    sossegar(ui);
    assert!(
        cenario.servidor.mensagens_enviadas().is_empty(),
        "saiu de cima: não vai"
    );
    clicar(ui, g.btnDescartarGravacao.id);
    assert!(!cenario.microfone.aberto());

    // O Enter ou o Espaço no botão (o clique sem o apertar do mouse): já travada.
    ui.advance(0.5);
    clicar(ui, c.btnGravar.id);
    assert_eq!(estado_da_gravacao(ui), Some(EstadoGravacao::Gravando { travada: true }));
    assert!(cenario.microfone.aberto() && cenario.microfone.aberturas() == 2);
}

#[test]
fn o_microfone_que_nao_abre_avisa_na_faixa_e_nao_fica_gravando() {
    let cenario = cenario(None, 1.0);
    cenario.microfone.falhar(true);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c, _) = abrir_o_chat(ui, &cenario);
    segurar_e_soltar(ui, principal, &c, 0.5);
    assert_eq!(estado_da_gravacao(ui), Some(EstadoGravacao::Parada));
    assert!(!barra_a_mostra(ui) && c.memMensagem.visible(ui) && c.btnGravar.visible(ui));
    assert!(c.bnrErroCampo.visible(ui), "o aviso na faixa do campo");
    assert_eq!(c.bnrErroCampo.title(ui), "Não foi possível iniciar a gravação");
    assert!(cenario.sobras().is_empty(), "{:?}", cenario.sobras());
    sossegar(ui);
    assert_eq!(cenario.servidor.avisos_de_gravando(), 0, "sem gravação, sem aviso");

    // O microfone volta: a gravação seguinte começa e tira o aviso.
    cenario.microfone.falhar(false);
    ui.advance(0.5);
    segurar_e_soltar(ui, principal, &c, 0.1);
    assert_eq!(estado_da_gravacao(ui), Some(EstadoGravacao::Gravando { travada: true }));
    assert!(!c.bnrErroCampo.visible(ui));
}

/// O serviço de links falso: guarda os endereços pedidos (nenhum abre de verdade).
struct LinksFalsos(Arc<Mutex<Vec<String>>>);

impl aylis::core::platform::LinkService for LinksFalsos {
    fn open_url(&mut self, url: &str) -> Result<(), String> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(url.to_owned());
        Ok(())
    }
}

/// TODO 8.9, com o leitor falso (o microfone de verdade bloqueado no Windows é do responsável):
/// com o microfone bloqueado, apertar "Gravar áudio" não abre o microfone e mostra o aviso, e o
/// "Abrir no Windows" abre a página da Privacidade do microfone. Desbloqueado, grava.
#[test]
fn com_o_microfone_bloqueado_no_windows_gravar_avisa_e_abre_a_pagina_certa() {
    let cenario = cenario(None, 1.0);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let abertos = Arc::new(Mutex::new(Vec::new()));
    ui.services_mut().links = Some(Box::new(LinksFalsos(Arc::clone(&abertos))));
    let permissoes = PermissoesFalsas::todas_permitidas();
    permissoes.definir(|p| p.microfone = AcessoAoAparelho::BloqueadoParaAreaDeTrabalho);
    permissoes::usar_o_leitor(ui, Some(Arc::new(permissoes.clone())));
    let (principal, c, _) = abrir_o_chat(ui, &cenario);
    assert!(
        esperar(ui, |ui| permissoes::conhecidas(ui).microfone.bloqueado()),
        "a leitura chegou (fora da tela)"
    );

    segurar_e_soltar(ui, principal, &c, 0.5);
    assert_eq!(estado_da_gravacao(ui), Some(EstadoGravacao::Parada));
    assert_eq!(cenario.microfone.aberturas(), 0, "o microfone nem abriu");
    assert!(!barra_a_mostra(ui));
    let form = dialogos::aberto(ui).expect("o aviso");
    let d = FrmConfirmacao::components_of(ui, form).expect("os componentes do aviso");
    assert_eq!(d.lblTitulo.text(ui), "O Windows está bloqueando o microfone");
    assert!(
        d.lblMensagem
            .text(ui)
            .ends_with("os aplicativos da área de trabalho não podem acessar."),
        "{}",
        d.lblMensagem.text(ui)
    );
    assert_eq!(d.btnConfirmar.text(ui), "Abrir no Windows");
    let leituras = permissoes.leituras();
    clicar(ui, d.btnConfirmar.id);
    assert_eq!(
        *abertos.lock().unwrap_or_else(PoisonError::into_inner),
        ["ms-settings:privacy-microphone"]
    );

    // O aviso, ao fechar, já leu de novo (ainda bloqueado: a pessoa está nas Configurações).
    assert!(
        esperar(ui, |_| permissoes.leituras() > leituras),
        "o aviso confere de novo ao fechar"
    );
    sossegar(ui);
    assert!(permissoes::conhecidas(ui).microfone.bloqueado());
    // A pessoa desbloqueou no Windows e voltou ao Conversa: a janela focada lê de novo, e o
    // próximo apertar grava.
    permissoes.definir(|p| p.microfone = AcessoAoAparelho::Permitido);
    ui.fire(principal, "on_activate", &EventArgs::None);
    assert!(
        esperar(ui, |ui| !permissoes::conhecidas(ui).microfone.bloqueado()),
        "a volta à janela confere de novo"
    );
    ui.advance(0.5);
    segurar_e_soltar(ui, principal, &c, 0.1);
    assert_eq!(estado_da_gravacao(ui), Some(EstadoGravacao::Gravando { travada: true }));
    assert!(dialogos::aberto(ui).is_none());
}

#[test]
fn o_botao_so_aparece_com_o_campo_vazio_e_a_permissao_de_audio() {
    let cenario = cenario(None, 1.0);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (_, c, _) = abrir_o_chat(ui, &cenario);
    assert!(c.btnGravar.visible(ui) && !c.btnEnviar.visible(ui));
    c.memMensagem.set_text(ui, "Oi");
    ui.process_posted();
    assert!(
        !c.btnGravar.visible(ui) && c.btnEnviar.visible(ui),
        "com texto, o \"Enviar\""
    );
    c.memMensagem.set_text(ui, "   ");
    ui.process_posted();
    assert!(c.btnGravar.visible(ui), "só espaços conta como vazio");
    c.memMensagem.set_text(ui, "");
    ui.process_posted();
    assert!(c.btnGravar.visible(ui));
    drop(app);

    // Sem a permissão `audio`, o botão não aparece (os outros anexos continuam).
    let cenario = self::cenario(Some(&[codigo::IMAGEM, codigo::ARQUIVO]), 1.0);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (_, c, _) = abrir_o_chat(ui, &cenario);
    assert!(c.btnAnexar.visible(ui));
    assert!(!c.btnGravar.visible(ui), "sem a permissão, sem o botão");
    ui.fire(c.btnGravar.id, "on_click", &EventArgs::None);
    ui.process_posted();
    assert_eq!(cenario.microfone.aberturas(), 0);
}

/// Pausada, o tique da barra (o `tmrGravacao`) só anda com a prévia tocando (TODO Q.5, FC-959):
/// a barra pausada não muda sozinha.
#[test]
fn pausada_o_tique_da_barra_so_anda_com_a_previa_tocando() {
    let cenario = cenario(None, 1.0);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c, g) = abrir_o_chat(ui, &cenario);
    segurar_e_soltar(ui, principal, &c, 0.1);
    assert!(g.tmrGravacao.enabled(ui), "gravando, o tique anda");

    clicar(ui, g.btnPausarGravacao.id);
    assert_eq!(estado_da_gravacao(ui), Some(EstadoGravacao::Pausada));
    assert!(!g.tmrGravacao.enabled(ui), "pausada, sem a prévia, o tique para");

    // A prévia toca: o tique acompanha a posição; pausada a prévia, para de novo.
    clicar(ui, g.btnOuvirGravacao.id);
    assert!(g.tmrGravacao.enabled(ui), "abrindo a prévia, o tique anda");
    assert!(esperar(ui, |_| cenario.player.estado().tocando), "a prévia toca");
    ui.advance(0.1);
    assert!(g.tmrGravacao.enabled(ui));
    clicar(ui, g.btnOuvirGravacao.id);
    assert_eq!(g.btnOuvirGravacao.icon(ui), "play");
    assert!(!g.tmrGravacao.enabled(ui), "a prévia pausada, o tique para");

    // Continuar: grava de novo, e o tique volta.
    clicar(ui, g.btnPausarGravacao.id);
    assert_eq!(estado_da_gravacao(ui), Some(EstadoGravacao::Gravando { travada: true }));
    assert!(g.tmrGravacao.enabled(ui));
}

/// A janela escondida (na bandeja ou minimizada; TODO Q.5, FC-959) pausa a gravação, como o
/// `ON_STOP` do Kotlin: o microfone fecha, o aviso de gravando para e a barra não anda. A volta
/// retoma só o aviso: o microfone abre de novo pelo "Continuar gravação".
#[test]
fn a_janela_escondida_pausa_a_gravacao_e_o_aviso_e_a_volta_retoma_so_o_aviso() {
    let cenario = cenario(None, 1.0);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c, g) = abrir_o_chat(ui, &cenario);
    segurar_e_soltar(ui, principal, &c, 0.1);
    assert!(cenario.microfone.aberto());
    assert!(
        esperar(ui, |_| cenario.servidor.avisos_de_gravando() >= 2),
        "gravando, avisa"
    );

    // O X: a janela vai para a bandeja.
    conversa::telas::principal::ligacao::esconder_na_bandeja(ui, principal, &cenario.nucleo);
    assert!(conversa::telas::janela_escondida::escondida(ui));
    assert_eq!(estado_da_gravacao(ui), Some(EstadoGravacao::Pausada));
    assert!(!cenario.microfone.aberto(), "escondida, o microfone fecha");
    assert!(!g.tmrGravacao.enabled(ui), "e o tique da barra para");
    assert_eq!(g.pnlPontoGravacao.style(ui), PanelStyle::PontoPausado);
    sossegar(ui);
    let avisos = cenario.servidor.avisos_de_gravando();
    sossegar(ui);
    assert_eq!(
        cenario.servidor.avisos_de_gravando(),
        avisos,
        "escondida, o aviso de gravando para"
    );
    let tempo = g.lblTempoGravacao.text(ui);
    ui.advance(2.0);
    assert_eq!(g.lblTempoGravacao.text(ui), tempo, "o tempo não anda");

    // A janela volta: o aviso também (a barra continua aberta), e o microfone segue fechado.
    conversa::telas::principal::ligacao::trazer_para_frente(ui, principal);
    assert!(!conversa::telas::janela_escondida::escondida(ui));
    assert!(
        esperar(ui, |_| cenario.servidor.avisos_de_gravando() >= avisos + 2),
        "a volta retoma o aviso"
    );
    assert_eq!(estado_da_gravacao(ui), Some(EstadoGravacao::Pausada));
    assert!(!cenario.microfone.aberto() && cenario.microfone.aberturas() == 1);

    // Minimizada, a mesma coisa; e o "Continuar gravação" abre o microfone de novo.
    clicar(ui, g.btnPausarGravacao.id);
    assert!(cenario.microfone.aberto() && cenario.microfone.aberturas() == 2);
    ui.fire(principal, "on_minimize", &EventArgs::None);
    ui.process_posted();
    assert_eq!(estado_da_gravacao(ui), Some(EstadoGravacao::Pausada));
    assert!(!cenario.microfone.aberto(), "minimizada, o microfone fecha");
    ui.fire(principal, "on_restore", &EventArgs::None);
    ui.process_posted();
    assert!(!conversa::telas::janela_escondida::escondida(ui));
    assert!(!cenario.microfone.aberto() && cenario.microfone.aberturas() == 2);

    // A gravação continua inteira: os dois trechos vão juntos.
    clicar(ui, g.btnEnviarGravacao.id);
    assert!(
        esperar(ui, |_| !cenario.servidor.mensagens_enviadas().is_empty()),
        "a mensagem foi"
    );
    assert_eq!(o_anexo_enviado(&cenario)["duracao"].as_f64(), Some(2.0));
}

/// As fotos da barra da gravação (gravando, com a onda dos níveis, e pausada), desenhadas pelo
/// renderizador da janela, fora da tela. Não roda com os outros testes:
/// `cargo test -p conversa --test gravacao_no_chat fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_da_gravacao() {
    let cenario = cenario(None, 3.0);
    let mut h = conversa::app_com(cenario.nucleo.clone())
        .expect("o app abre")
        .headless();
    let (principal, c, g) = abrir_o_chat(&mut h.ui, &cenario);
    let fotos = std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"));
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    let foto = |h: &mut aylis::headless::Headless, nome: &str| {
        for _ in 0..20 {
            h.ui.process_posted();
            h.settle();
            std::thread::sleep(Duration::from_millis(5));
        }
        let _ = h.render_png();
        let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
        std::fs::write(fotos.join(nome), png).expect("a foto gravada");
    };
    foto(&mut h, "chat-gravar.png");
    segurar_e_soltar(&mut h.ui, principal, &c, 0.1);
    // Um tique por vez: cada um mede o nível do microfone e acrescenta uma barra na onda.
    for _ in 0..32 {
        h.advance(0.1);
    }
    foto(&mut h, "chat-gravacao.png");
    clicar(&mut h.ui, g.btnPausarGravacao.id);
    foto(&mut h, "chat-gravacao-pausada.png");
}
