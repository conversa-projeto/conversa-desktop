//! Teste da 4.24 (`TODO.md`, FC-426, ANX-20, ENV-21; W `CameraModal.vue`, `AnexoPopup.vue` e o
//! `onEnviarCamera` do `MessageInput.vue`; K `CameraDoCampo.kt`): a câmera do "+" no chat sem
//! janela de verdade, com o banco em memória, o servidor, o armazenamento e o socket falsos e a
//! **câmera falsa** (nenhum teste liga a webcam: o `CameraView` do form fica sempre desligado).
//!
//! - o "+" abre o menu com "Arquivo" e "Câmera"; sem a permissão de imagem ou sem câmera ligada,
//!   o "Câmera" não existe (o "+" abre o menu assim mesmo: o "Código" da 7.29 está sempre nele);
//! - **a câmera só liga pela ação** ("Câmera", "Refazer", "Trocar de câmera") e desliga ao tirar a
//!   foto, ao fechar e com o chat que fecha;
//! - a foto vai em JPEG (`foto-<ms>.jpg`) e, depois dela, a legenda aparada, numa mensagem só
//!   ([arquivo, legenda] do web); sem legenda, só a foto;
//! - "Refazer" apaga a foto e liga a câmera de novo; fechar (o "Fechar", o Esc) não manda nada e
//!   não deixa a foto no disco;
//! - a câmera que não abre mostra o texto no lugar do visor, e o botão fica desabilitado.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::core::platform::{FileDialogOptions, FileDialogService};
use aylis::core::{ComponentId, EventArgs, Key, KeyEvent, Ui};
use conversa::generated::{FrmCameraComponents, FrmChatComponents};
use conversa::telas::camera::ligacao::{aberta, cameras_conhecidas};
use conversa::telas::camera::{Camera, CameraDoComputador, ConfigDaCamera, usar_na_camera};
use conversa::telas::chat::ligacao as chat;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoEnvio, ConfigDoNucleo, Nucleo, resumir};
use conversa_modelo::permissoes::codigo;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{AnexosFalsos, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
/// O que não pode acontecer tem este tempo para (não) acontecer.
const QUIETO: Duration = Duration::from_millis(300);
const SENHA: &str = "senha-do-teste-da-camera";
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// A Ana, a conta da sessão.
const EU: i64 = 7;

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

// ---------------------------------------------------------------------------------------------
// A câmera falsa: nunca liga a webcam.
// ---------------------------------------------------------------------------------------------

#[derive(Default)]
struct EstadoDaCamera {
    cameras: Vec<CameraDoComputador>,
    /// A câmera ligada agora (o id).
    ligada: Option<String>,
    /// Os ids ligados, na ordem.
    ligacoes: Vec<String>,
    desligamentos: usize,
    fotos: usize,
    /// A câmera não abre (o `on_error`).
    nao_abre: bool,
}

/// A câmera falsa: guarda o que pediram, avisa o visor como o `CameraView` (o `on_ready` ou o
/// `on_error`, depois do handler) e grava um quadro PNG de 64×48 na foto.
#[derive(Clone, Default)]
struct CameraFalsa(Arc<Mutex<EstadoDaCamera>>);

impl CameraFalsa {
    fn com(cameras: &[&str]) -> Self {
        let falsa = Self::default();
        falsa.estado().cameras = cameras
            .iter()
            .map(|id| CameraDoComputador {
                id: (*id).to_owned(),
                nome: format!("Webcam {id}"),
            })
            .collect();
        falsa
    }

    fn estado(&self) -> std::sync::MutexGuard<'_, EstadoDaCamera> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn ligada(&self) -> bool {
        self.estado().ligada.is_some()
    }

    fn ligacoes(&self) -> Vec<String> {
        self.estado().ligacoes.clone()
    }

    fn desligamentos(&self) -> usize {
        self.estado().desligamentos
    }

    fn fotos(&self) -> usize {
        self.estado().fotos
    }

    fn nao_abrir(&self) {
        self.estado().nao_abre = true;
    }
}

impl Camera for CameraFalsa {
    fn cameras(&self) -> Vec<CameraDoComputador> {
        self.estado().cameras.clone()
    }

    fn ligar(&self, ui: &mut Ui, visor: ComponentId, id: &str) {
        let nao_abre = {
            let mut estado = self.estado();
            estado.ligacoes.push(id.to_owned());
            if !estado.nao_abre {
                estado.ligada = Some(id.to_owned());
            }
            estado.nao_abre
        };
        ui.poster().post(move |ui| {
            if nao_abre {
                ui.fire(visor, "on_error", &EventArgs::Text("a câmera está ocupada".into()));
            } else {
                ui.fire(visor, "on_ready", &EventArgs::None);
            }
        });
    }

    fn desligar(&self, _ui: &mut Ui, _visor: ComponentId) {
        let mut estado = self.estado();
        estado.ligada = None;
        estado.desligamentos += 1;
    }

    fn fotografar(&self, _ui: &Ui, _visor: ComponentId, destino: &Path) -> Result<(), String> {
        if !self.ligada() {
            return Err("a câmera está desligada".into());
        }
        let quadro = image::RgbaImage::from_fn(64, 48, |x, y| image::Rgba([(x * 4) as u8, (y * 5) as u8, 160, 255]));
        quadro.save(destino).map_err(|erro| erro.to_string())?;
        self.estado().fotos += 1;
        Ok(())
    }
}

// ---------------------------------------------------------------------------------------------
// O diálogo de arquivos falso: só conta as aberturas (cancela sempre).
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Default)]
struct DialogoFalso(Arc<Mutex<usize>>);

impl DialogoFalso {
    fn instalar(ui: &mut Ui) -> Self {
        let dialogo = Self::default();
        ui.services_mut().file_dialogs = Some(Box::new(dialogo.clone()));
        dialogo
    }

    fn aberturas(&self) -> usize {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl FileDialogService for DialogoFalso {
    fn show(&mut self, _options: FileDialogOptions, done: Box<dyn FnOnce(Vec<String>) + Send>) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) += 1;
        done(Vec::new());
    }
}

// ---------------------------------------------------------------------------------------------
// O servidor, o núcleo e o chat.
// ---------------------------------------------------------------------------------------------

/// O servidor falso: a lista da *fixture*, os contatos, a direta 42 com a mensagem do Bruno, os
/// anexos e o armazenamento ([`AnexosFalsos`]), o `PUT /mensagem`, que aceita, e as permissões.
struct Servidor {
    http: ServidorHttpFalso,
    anexos: AnexosFalsos,
    codigos: Arc<Mutex<Option<Vec<&'static str>>>>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let anexos = AnexosFalsos::novo(&http);
        let codigos: Arc<Mutex<Option<Vec<&'static str>>>> = Arc::default();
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
                    ("POST", "/api/conversa/digitando") => Some(RespostaFalsa::json(200, "{}")),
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

    fn com_permissoes(&self) -> bool {
        self.codigos.lock().unwrap_or_else(PoisonError::into_inner).is_some()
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

/// O núcleo com o banco em memória, o servidor e o socket falsos e a sessão da Ana (7). A fila
/// espera uma hora para tentar de novo.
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
    camera: CameraFalsa,
}

impl Cenario {
    /// A pasta das fotos da câmera.
    fn fotos(&self) -> PathBuf {
        self.pasta.path().join("camera")
    }

    /// Os arquivos que ficaram na pasta das fotos.
    fn sobras(&self) -> Vec<PathBuf> {
        std::fs::read_dir(self.fotos())
            .map(|l| l.flatten().map(|a| a.path()).collect())
            .unwrap_or_default()
    }
}

/// O cenário: o servidor com as `permissoes` (`None`: tudo pode) e a câmera falsa com as
/// `cameras`.
fn cenario(permissoes: Option<&[&'static str]>, cameras: &[&str]) -> Cenario {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    if let Some(lista) = permissoes {
        *servidor.codigos.lock().unwrap_or_else(PoisonError::into_inner) = Some(lista.to_vec());
    }
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    Cenario {
        _rt: rt,
        servidor,
        nucleo,
        pasta,
        _socket: socket,
        camera: CameraFalsa::com(cameras),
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

/// A janela principal e o chat da direta abertos, com a câmera falsa e o diálogo falso; as
/// câmeras já foram conferidas e as permissões chegaram.
fn abrir_o_chat(ui: &mut Ui, cenario: &Cenario) -> (ComponentId, FrmChatComponents, DialogoFalso) {
    usar_na_camera(
        ui,
        ConfigDaCamera {
            camera: Arc::new(cenario.camera.clone()),
            pasta: cenario.fotos(),
        },
    );
    let dialogo = DialogoFalso::instalar(ui);
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, &cenario.nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    let quantas = cenario.camera.estado().cameras.len();
    assert!(
        esperar(ui, |ui| c.lstMensagens.item_count(ui) == 1
            && cameras_conhecidas(ui).len() == quantas),
        "a mensagem do Bruno e as câmeras conferidas"
    );
    sossegar(ui);
    (principal, c, dialogo)
}

/// O menu do "+" está aberto (a camada do menu na janela).
fn menu_aberto(ui: &Ui, principal: ComponentId) -> bool {
    ui.children(principal)
        .iter()
        .any(|&filho| ui.class_name(filho) == Some("MenuOverlay"))
}

fn clicar(ui: &mut Ui, id: ComponentId) {
    assert!(ui.click(id), "o clique chegou");
    ui.process_posted();
    ui.update_layout();
}

/// Escolhe o `item` no menu aberto como o clique nele: o menu fecha e o item dispara.
fn escolher(ui: &mut Ui, principal: ComponentId, item: ComponentId) {
    let camadas: Vec<ComponentId> = ui
        .children(principal)
        .iter()
        .copied()
        .filter(|&filho| ui.class_name(filho) == Some("MenuOverlay"))
        .collect();
    assert!(!camadas.is_empty(), "o menu aberto");
    for camada in camadas {
        ui.free(camada);
    }
    ui.fire(item, "on_click", &EventArgs::None);
    ui.process_posted();
    ui.update_layout();
}

/// O "+" › "Câmera": a câmera abre por cima da janela e mostra a primeira imagem.
fn abrir_a_camera(ui: &mut Ui, principal: ComponentId, c: &FrmChatComponents) -> FrmCameraComponents {
    clicar(ui, c.btnAnexar.id);
    assert!(menu_aberto(ui, principal), "o menu do \"+\"");
    escolher(ui, principal, c.mniCamera.id);
    ui.process_posted();
    let k = aberta(ui).expect("a câmera aberta");
    assert!(esperar(ui, |ui| k.btnTirarFoto.enabled(ui)), "a câmera mostrou imagem");
    k
}

/// Tira a foto e espera a prévia.
fn tirar_a_foto(ui: &mut Ui, k: &FrmCameraComponents) {
    clicar(ui, k.btnTirarFoto.id);
    assert!(esperar(ui, |ui| k.lytPrevia.visible(ui)), "a prévia");
}

/// O `CameraView` do form nunca liga: quem liga é a câmera falsa.
fn visor_desligado(ui: &Ui, k: &FrmCameraComponents) -> bool {
    ui.get::<aylis::media::CameraView>(k.camVisor.id)
        .is_some_and(|visor| !visor.active)
}

fn eh_nome_de_foto(nome: &str) -> bool {
    nome.strip_prefix("foto-")
        .and_then(|resto| resto.strip_suffix(".jpg"))
        .is_some_and(|numero| !numero.is_empty() && numero.bytes().all(|b| b.is_ascii_digit()))
}

fn tecla(ui: &mut Ui, principal: ComponentId, key: Key) {
    ui.key_down(
        principal,
        KeyEvent {
            key,
            ..KeyEvent::default()
        },
    );
    ui.process_posted();
    ui.update_layout();
}

// ---------------------------------------------------------------------------------------------
// Os testes.
// ---------------------------------------------------------------------------------------------

#[test]
fn o_mais_tem_arquivo_e_camera_e_a_camera_so_liga_pelo_clique() {
    let cenario = cenario(None, &["webcam-1"]);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c, dialogo) = abrir_o_chat(ui, &cenario);
    assert!(cenario.camera.ligacoes().is_empty(), "abrir o chat não liga a câmera");

    // O "+": o menu com "Arquivo" e "Câmera", sem abrir o diálogo nem a câmera.
    assert_eq!(c.btnAnexar.hint(ui), "Anexar");
    clicar(ui, c.btnAnexar.id);
    assert!(menu_aberto(ui, principal));
    assert_eq!(dialogo.aberturas(), 0);
    assert_eq!(c.mniArquivo.text(ui), "Arquivo");
    assert_eq!(c.mniCamera.text(ui), "Câmera");
    assert!(c.mniCamera.visible(ui));
    assert!(cenario.camera.ligacoes().is_empty(), "o menu não liga a câmera");

    // "Arquivo": o diálogo dos arquivos (4.3).
    escolher(ui, principal, c.mniArquivo.id);
    ui.process_posted();
    assert_eq!(dialogo.aberturas(), 1);
    assert!(cenario.camera.ligacoes().is_empty());

    // "Câmera": por cima da janela, ligada só agora, com os textos do web.
    let k = abrir_a_camera(ui, principal, &c);
    assert_eq!(cenario.camera.ligacoes(), ["webcam-1"]);
    assert!(cenario.camera.ligada());
    assert!(visor_desligado(ui, &k), "a câmera de verdade não liga no teste");
    assert_eq!(k.lblTituloCamera.text(ui), "Câmera");
    assert_eq!(k.btnFecharCamera.hint(ui), "Fechar");
    assert_eq!(k.btnTirarFoto.hint(ui), "Clique para tirar uma foto");
    assert_eq!(k.lblDicaCamera.text(ui), "Clique para tirar uma foto");
    assert!(k.lytAoVivo.visible(ui) && !k.lytPrevia.visible(ui));
    assert!(!k.btnTrocarCamera.visible(ui), "uma câmera só: sem trocar");
    assert!(!k.lblErroCamera.visible(ui));
    assert_eq!(
        ui.focused(principal),
        Some(k.btnTirarFoto.id),
        "o foco no botão da foto"
    );
    assert_eq!(dialogo.aberturas(), 1);

    // Fechar desliga e não manda nada.
    clicar(ui, k.btnFecharCamera.id);
    assert!(aberta(ui).is_none(), "a câmera fechou");
    assert!(!cenario.camera.ligada(), "a câmera desligou");
    assert_eq!(cenario.camera.ligacoes().len(), 1);
    sossegar(ui);
    assert!(cenario.servidor.mensagens_enviadas().is_empty());
    assert_eq!(cenario.camera.fotos(), 0);
}

#[test]
fn a_foto_vai_em_jpeg_com_a_legenda_depois_numa_mensagem_so() {
    let cenario = cenario(None, &["webcam-1"]);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c, _) = abrir_o_chat(ui, &cenario);
    let k = abrir_a_camera(ui, principal, &c);

    // A foto: o quadro sai do visor, e a câmera desliga na hora.
    tirar_a_foto(ui, &k);
    assert_eq!(cenario.camera.fotos(), 1);
    assert!(!cenario.camera.ligada(), "a câmera desliga ao tirar a foto");
    assert_eq!(k.lblTituloCamera.text(ui), "Enviar");
    assert!(!k.lytAoVivo.visible(ui));
    assert!(
        ui.get::<aylis::controls::ImageView>(k.imgPrevia.id)
            .is_some_and(|imagem| imagem.picture().is_some()),
        "a foto na prévia"
    );
    assert_eq!(k.edtLegenda.placeholder(ui), "Adicione uma legenda...");
    assert_eq!(k.btnRefazer.text(ui), "Refazer");
    assert_eq!(k.btnEnviarFoto.hint(ui), "Enviar");
    assert_eq!(ui.focused(principal), Some(k.edtLegenda.id), "o foco na legenda");
    let sobras = cenario.sobras();
    assert_eq!(sobras.len(), 1, "só a foto, sem o quadro: {sobras:?}");
    let foto = sobras[0].clone();
    let bytes = std::fs::read(&foto).expect("a foto");
    assert_eq!(&bytes[..3], &[0xFF, 0xD8, 0xFF], "a foto é um JPEG");

    // "Enviar": a foto e, depois dela, a legenda aparada, numa mensagem só; a câmera fecha.
    k.edtLegenda.set_text(ui, "  olha isso  ");
    clicar(ui, k.btnEnviarFoto.id);
    assert!(esperar(ui, |ui| aberta(ui).is_none()), "a câmera fecha");
    assert!(
        esperar(ui, |_| cenario.servidor.mensagens_enviadas().len() == 1),
        "a mensagem foi"
    );
    let (identificador, _) = resumir(&foto).expect("o resumo da foto");
    assert_eq!(
        cenario.servidor.mensagens_enviadas()[0]["conteudos"],
        serde_json::json!([
            {"ordem": 1, "tipo": 2, "conteudo": identificador},
            {"ordem": 2, "tipo": 1, "conteudo": "olha isso"},
        ])
    );
    let anexo = cenario.servidor.anexos.pedido(&identificador).expect("o PUT /anexo");
    assert_eq!(anexo["tipo"], 2, "{anexo}");
    assert!(anexo["nome"].as_str().is_some_and(eh_nome_de_foto), "{anexo}");
    assert_eq!(anexo["extensao"], "jpg");
    assert_eq!(cenario.camera.ligacoes().len(), 1, "a câmera não ligou de novo");
    assert!(!cenario.camera.ligada());
    // A foto fica: a fila lê dela.
    assert!(foto.is_file());

    // Sem legenda, pelo Enter na legenda: só a foto.
    let k = abrir_a_camera(ui, principal, &c);
    tirar_a_foto(ui, &k);
    tecla(ui, principal, Key::Enter);
    assert!(esperar(ui, |ui| aberta(ui).is_none()), "o Enter na legenda envia");
    assert!(
        esperar(ui, |_| cenario.servidor.mensagens_enviadas().len() == 2),
        "a segunda mensagem foi"
    );
    let conteudos = cenario.servidor.mensagens_enviadas()[1]["conteudos"].clone();
    let conteudos = conteudos.as_array().expect("os conteúdos");
    assert_eq!(conteudos.len(), 1, "{conteudos:?}");
    assert_eq!(conteudos[0]["ordem"], 1);
    assert_eq!(conteudos[0]["tipo"], 2);
    assert_eq!(cenario.camera.ligacoes().len(), 2);
}

#[test]
fn refazer_apaga_a_foto_e_liga_de_novo_e_o_esc_fecha_sem_mandar_nada() {
    let cenario = cenario(None, &["webcam-1"]);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c, _) = abrir_o_chat(ui, &cenario);
    let k = abrir_a_camera(ui, principal, &c);
    tirar_a_foto(ui, &k);
    let foto = cenario.sobras().first().cloned().expect("a foto");
    k.edtLegenda.set_text(ui, "não vai");

    // "Refazer": a foto sai do disco, a legenda esvazia e a câmera liga de novo.
    clicar(ui, k.btnRefazer.id);
    assert!(k.lytAoVivo.visible(ui) && !k.lytPrevia.visible(ui));
    assert_eq!(k.lblTituloCamera.text(ui), "Câmera");
    assert_eq!(k.edtLegenda.text(ui), "");
    assert_eq!(cenario.camera.ligacoes().len(), 2, "o \"Refazer\" liga a câmera");
    assert!(cenario.camera.ligada());
    assert!(esperar(ui, |_| !foto.exists()), "a foto refeita sai do disco");
    assert!(esperar(ui, |ui| k.btnTirarFoto.enabled(ui)));

    // Outra foto, e o Esc fecha: nada vai, a foto sai do disco, a câmera fica desligada.
    tirar_a_foto(ui, &k);
    assert_eq!(cenario.sobras().len(), 1);
    tecla(ui, principal, Key::Escape);
    assert!(esperar(ui, |ui| aberta(ui).is_none()), "o Esc fecha");
    assert!(
        esperar(ui, |_| cenario.sobras().is_empty()),
        "a foto não enviada sai do disco"
    );
    assert!(!cenario.camera.ligada());
    sossegar(ui);
    assert!(cenario.servidor.mensagens_enviadas().is_empty(), "nada foi");
    assert_eq!(cenario.servidor.anexos.envios(), 0);
    assert_eq!(cenario.camera.ligacoes().len(), 2);
    assert_eq!(
        ui.focused(principal),
        Some(c.memMensagem.id),
        "o foco volta ao campo do chat"
    );
}

#[test]
fn sem_a_permissao_de_imagem_ou_sem_camera_o_mais_nao_tem_a_camera() {
    // Sem a permissão de imagem (o vídeo sozinho não basta: a câmera ainda não grava vídeo). O "+"
    // abre o menu, sem o "Câmera": o "Código" (7.29) está sempre nele (até a 7.29, com só o
    // "Arquivo", o "+" ia direto ao diálogo).
    let sem_imagem = cenario(Some(&[codigo::ARQUIVO, codigo::VIDEO]), &["webcam-1"]);
    let mut app = conversa::app_com(sem_imagem.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c, dialogo) = abrir_o_chat(ui, &sem_imagem);
    clicar(ui, c.btnAnexar.id);
    assert_eq!(dialogo.aberturas(), 0, "o menu, não o diálogo");
    assert!(menu_aberto(ui, principal));
    assert!(!c.mniCamera.visible(ui) && c.mniArquivo.visible(ui) && c.mniCodigo.visible(ui));
    escolher(ui, principal, c.mniArquivo.id);
    assert_eq!(dialogo.aberturas(), 1, "o Arquivo abre o diálogo");
    // O "Câmera" chamado assim mesmo (o menu aberto antes de a permissão sair) não liga nada.
    ui.fire(c.mniCamera.id, "on_click", &EventArgs::None);
    ui.process_posted();
    assert!(aberta(ui).is_none());
    assert!(sem_imagem.camera.ligacoes().is_empty());

    // Com a permissão, sem câmera ligada ao computador (e sem a de figurinha: com ela, o "+" abre
    // o menu com o "Figurinha", 7.13).
    let sem_camera = cenario(Some(&[codigo::ARQUIVO, codigo::IMAGEM]), &[]);
    let mut app = conversa::app_com(sem_camera.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c, dialogo) = abrir_o_chat(ui, &sem_camera);
    clicar(ui, c.btnAnexar.id);
    assert_eq!(dialogo.aberturas(), 0, "o menu, não o diálogo");
    assert!(menu_aberto(ui, principal));
    assert!(!c.mniCamera.visible(ui) && c.mniCodigo.visible(ui));
    escolher(ui, principal, c.mniArquivo.id);
    assert_eq!(dialogo.aberturas(), 1, "o Arquivo abre o diálogo");
    assert!(sem_camera.camera.ligacoes().is_empty());
}

#[test]
fn a_camera_que_nao_abre_avisa_no_lugar_do_visor() {
    let cenario = cenario(None, &["webcam-1"]);
    cenario.camera.nao_abrir();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c, _) = abrir_o_chat(ui, &cenario);
    clicar(ui, c.btnAnexar.id);
    escolher(ui, principal, c.mniCamera.id);
    let k = aberta(ui).expect("a câmera aberta");
    assert!(esperar(ui, |ui| k.lblErroCamera.visible(ui)), "o aviso");
    assert_eq!(
        k.lblErroCamera.text(ui),
        "Não foi possível abrir a câmera. Confira a permissão de câmera do Windows."
    );
    assert!(!k.camVisor.visible(ui), "o aviso no lugar do visor");
    assert!(!k.btnTirarFoto.enabled(ui));
    clicar(ui, k.btnTirarFoto.id);
    assert_eq!(cenario.camera.fotos(), 0);
    assert!(!cenario.camera.ligada());
    tecla(ui, principal, Key::Escape);
    assert!(esperar(ui, |ui| aberta(ui).is_none()));
}

#[test]
fn fechar_o_chat_fecha_a_camera_desligada() {
    let cenario = cenario(None, &["webcam-1"]);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c, _) = abrir_o_chat(ui, &cenario);
    let _k = abrir_a_camera(ui, principal, &c);
    assert!(cenario.camera.ligada());
    let desligamentos = cenario.camera.desligamentos();
    chat::fechar(ui);
    ui.process_posted();
    assert!(aberta(ui).is_none(), "a câmera fecha com o chat");
    assert!(!cenario.camera.ligada());
    assert_eq!(cenario.camera.desligamentos(), desligamentos + 1);
    sossegar(ui);
    assert!(cenario.servidor.mensagens_enviadas().is_empty());
}

#[test]
fn trocar_de_camera_anda_pelas_cameras_ligadas() {
    let cenario = cenario(None, &["webcam-1", "webcam-2"]);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c, _) = abrir_o_chat(ui, &cenario);
    let k = abrir_a_camera(ui, principal, &c);
    assert!(k.btnTrocarCamera.visible(ui));
    assert_eq!(k.btnTrocarCamera.hint(ui), "Trocar de câmera");
    clicar(ui, k.btnTrocarCamera.id);
    assert!(esperar(ui, |ui| k.btnTirarFoto.enabled(ui)));
    clicar(ui, k.btnTrocarCamera.id);
    assert!(esperar(ui, |ui| k.btnTirarFoto.enabled(ui)));
    assert_eq!(cenario.camera.ligacoes(), ["webcam-1", "webcam-2", "webcam-1"]);
}

/// A janela escondida (na bandeja ou minimizada; TODO Q.5, FC-959) fecha a câmera ao vivo, sem
/// mandar nada, e a volta não a liga de novo (só o clique liga). A prévia de uma foto tirada fica.
#[test]
fn a_janela_escondida_fecha_a_camera_ao_vivo_e_a_previa_fica() {
    let cenario = cenario(None, &["webcam-1"]);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c, _) = abrir_o_chat(ui, &cenario);
    let _k = abrir_a_camera(ui, principal, &c);
    assert!(cenario.camera.ligada());

    // O X: a câmera ao vivo desliga e fecha.
    conversa::telas::principal::ligacao::esconder_na_bandeja(ui, principal, &cenario.nucleo);
    assert!(aberta(ui).is_none(), "escondida, a câmera fecha");
    assert!(!cenario.camera.ligada(), "e desliga");
    conversa::telas::principal::ligacao::trazer_para_frente(ui, principal);
    sossegar(ui);
    assert!(aberta(ui).is_none(), "a volta não abre a câmera");
    assert_eq!(cenario.camera.ligacoes().len(), 1, "nem a liga");
    assert!(cenario.servidor.mensagens_enviadas().is_empty(), "nada foi");

    // Com a foto tirada (a câmera já desligada), minimizar deixa a prévia e a legenda.
    let k = abrir_a_camera(ui, principal, &c);
    tirar_a_foto(ui, &k);
    k.edtLegenda.set_text(ui, "olha isso");
    ui.fire(principal, "on_minimize", &EventArgs::None);
    ui.process_posted();
    assert!(aberta(ui).is_some(), "a prévia fica");
    assert_eq!(k.edtLegenda.text(ui), "olha isso");
    ui.fire(principal, "on_restore", &EventArgs::None);
    ui.process_posted();
    assert_eq!(cenario.camera.ligacoes().len(), 2, "a volta não liga a câmera");
    assert!(!cenario.camera.ligada());
}

#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_da_camera() {
    let cenario = cenario(None, &["webcam-1", "webcam-2"]);
    let mut h = conversa::app_com(cenario.nucleo.clone())
        .expect("o app abre")
        .headless();
    let (principal, c, _) = abrir_o_chat(&mut h.ui, &cenario);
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
    clicar(&mut h.ui, c.btnAnexar.id);
    foto(&mut h, "chat-mais.png");
    escolher(&mut h.ui, principal, c.mniCamera.id);
    let k = aberta(&h.ui).expect("a câmera aberta");
    assert!(esperar(&mut h.ui, |ui| k.btnTirarFoto.enabled(ui)));
    foto(&mut h, "camera-ao-vivo.png");
    tirar_a_foto(&mut h.ui, &k);
    k.edtLegenda.set_text(&mut h.ui, "Olha a vista daqui");
    foto(&mut h, "camera-previa.png");
}
