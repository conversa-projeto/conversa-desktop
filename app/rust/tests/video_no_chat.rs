//! Teste da 4.11 (`TODO.md`, FC-408, ANX-05; W `PlayerVideo.vue`, `MessageContent.vue` e
//! `ImageViewerModal.vue`; K `ReprodutorVideo.kt`): o vídeo no chat e o visualizador de vídeo, sem
//! janela de verdade, **sem som e sem o Media Foundation**: o decodificador falso do
//! `conversa-midia` (`registrar_o_video_falso`) abre todo vídeo, e o "vídeo" é um texto que diz o
//! tamanho e a duração. O banco fica em memória, o cache numa pasta temporária, e o servidor, o
//! armazenamento e o socket são falsos (nada sai da máquina). O programa do sistema também é falso
//! (nenhum programa abre).
//!
//! - o vídeo vai na bolha como a imagem: o primeiro quadro (reduzido), no tamanho da proporção do
//!   vídeo, com o "play" por cima; a cópia com o nome que o decodificador lê leva a marca da
//!   internet;
//! - o clique toca o vídeo na própria bolha (ANX-05), com a barra (o tempo, "Pausar"/"Reproduzir");
//!   o "Abrir no visualizador" pausa a bolha e continua de onde ela estava, por cima da janela: o
//!   nome, o "Baixar vídeo", o "Abrir", o player tocando, o tempo "mm:ss / mm:ss",
//!   "Pausar"/"Reproduzir", "Silenciar"/"Ativar som", o volume até 200% (o "%" em vermelho acima de
//!   100%), a velocidade do web (de 0,25x a 3x), a tela cheia (a janela, e o Esc sai antes de
//!   fechar), a posição que busca e o Espaço; o "Abrir" entrega a cópia com a marca; o "Baixar
//!   vídeo" salva; o Esc fecha e para o player; o duplo clique na bolha abre em tela cheia;
//! - o WebM sem o codec mostra o aviso claro (com o "Abrir"), o anexo que não baixa mostra o texto
//!   do "Baixar", o identificador que não casa fica com o ícone quebrado e não abre;
//! - a minha otimista toca o arquivo do computador, sem baixar nem copiar, e para o áudio do chat
//!   (um som por vez); o fim da sessão fecha o visualizador.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::controls::{ImageView, ScrollAlign, VirtualList};
use aylis::core::WindowCommand as W;
use aylis::core::pages::RecordingCanvas;
use aylis::core::platform::LinkService;
use aylis::core::{ComponentId, EventArgs, Key, KeyEvent, PropValue, Ui};
use conversa::generated::{
    Button, FrmArquivoSalvo, FrmChatComponents, FrmPrincipal, FrmVisualizadorVideoComponents, Icon, Label, Layout,
    Panel,
};
use conversa::telas::arquivos::ligacao::aviso_aberto;
use conversa::telas::chat::audio::usar_o_player;
use conversa::telas::chat::ligacao as chat;
use conversa::telas::chat::midia::tamanho_na_bolha;
use conversa::telas::visualizador_video::ligacao::{self as visualizador, FonteDoVideo};
use conversa_banco::Banco;
use conversa_dados::{COTA_PADRAO, CacheDeAnexos, ConfigDoNucleo, Nucleo, resumir};
use conversa_midia::{
    AbridorFalso, PlayerAudio, VideoFalso, registrar_o_video_falso, video_falso, video_falso_sem_codec,
};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_sistema::arquivos::marca_da_internet;
use conversa_testes::{DownloadsFalsos, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-dos-videos";
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;
/// O identificador que não é um SHA-256: nem pedido nem caminho.
const INVALIDO: &str = "../../Windows/win.ini";
/// Um identificador certo que o armazenamento não tem (o download falha).
const SUMIDO: &str = "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff";
/// O aviso do WebM sem as extensões de vídeo do Windows.
const SEM_O_VP9: &str = "Para tocar este vídeo, instale as Extensões de Vídeo VP9 da Microsoft Store.";
/// O nome do vídeo do Bruno, como o servidor manda (com o `:`, que o Windows não aceita).
const NOME_DO_GOL: &str = "Gol: final.mp4";
/// O nome com que a cópia fica (saneado).
const NOME_DA_COPIA: &str = "Gol_ final.mp4";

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

/// O que o app mandou o sistema abrir (pelo `AppLink`).
type Abertos = Rc<RefCell<Vec<String>>>;

/// O programa do sistema, falso: só anota (nenhum programa abre).
struct ProgramaFalso(Abertos);

impl LinkService for ProgramaFalso {
    fn open_url(&mut self, url: &str) -> Result<(), String> {
        Err(format!("o teste não abre endereços ({url})"))
    }

    fn open_app(&mut self, app: &str) -> Result<(), String> {
        self.0.borrow_mut().push(app.to_string());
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

fn texto(id: i64, ordem: i32, texto: &str) -> serde_json::Value {
    serde_json::json!({"id": id, "ordem": ordem, "tipo": 1, "conteudo": texto})
}

/// Um arquivo (3) com a extensão de vídeo, no formato do `GET /mensagens`.
fn video(id: i64, ordem: i32, identificador: &str, nome: &str, extensao: &str) -> serde_json::Value {
    serde_json::json!({
        "id": id, "ordem": ordem, "tipo": 3, "conteudo": identificador, "nome": nome, "extensao": extensao
    })
}

fn mensagem(id: i64, remetente_id: i64, conteudos: Vec<serde_json::Value>) -> serde_json::Value {
    let nome = if remetente_id == EU { "Ana" } else { "Bruno" };
    serde_json::json!({
        "id": id,
        "remetente_id": remetente_id,
        "remetente": nome,
        "conversa_id": DIRETA,
        "inserida": format!("2026-11-15T14:{:02}:00.000Z", id),
        "recebida": true,
        "visualizada": true,
        "conteudos": conteudos,
    })
}

/// O identificador (o SHA-256) de `bytes`.
fn identificador_de(pasta: &Path, nome: &str, bytes: &[u8]) -> String {
    let caminho = pasta.join(nome);
    std::fs::write(&caminho, bytes).expect("o arquivo do teste");
    resumir(&caminho).expect("o resumo").0
}

/// Os vídeos do teste, no armazenamento falso.
struct Videos {
    /// O MP4 de 1280×720 com 12,5 s do Bruno, com o texto (a mensagem 1).
    gol: String,
    /// O WebM da câmera do web que não decodifica (a mensagem 2).
    camera: String,
}

/// O servidor falso: a lista da *fixture*, os contatos, a direta 42 com as mensagens dos vídeos e o
/// download ([`DownloadsFalsos`]).
struct Servidor {
    http: ServidorHttpFalso,
    videos: Videos,
}

impl Servidor {
    async fn subir(pasta: &Path) -> Self {
        let http = ServidorHttpFalso::subir().await;
        let downloads = DownloadsFalsos::novo(&http);
        let guardar = |nome: &str, conteudo: String| {
            let bytes = conteudo.into_bytes();
            let id = identificador_de(pasta, nome, &bytes);
            downloads.guardar(&id, bytes);
            id
        };
        let videos = Videos {
            gol: guardar("gol.mp4", video_falso(1280, 720, 12.5)),
            camera: guardar("camera.webm", video_falso_sem_codec()),
        };
        let mensagens = Arc::new(Mutex::new(vec![
            mensagem(
                1,
                BRUNO,
                vec![
                    texto(9001, 1, "Olha o gol!"),
                    video(9011, 2, &videos.gol, NOME_DO_GOL, "mp4"),
                ],
            ),
            mensagem(2, BRUNO, vec![video(9002, 1, &videos.camera, "camera.webm", "webm")]),
            mensagem(3, EU, vec![video(9003, 1, INVALIDO, "estranho.mp4", "mp4")]),
            mensagem(4, BRUNO, vec![video(9004, 1, SUMIDO, "sumiu.mp4", "mp4")]),
        ]));
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        http.despachar({
            let downloads = downloads.clone();
            move |r| {
                if let Some(resposta) = downloads.responder(r) {
                    return Some(resposta);
                }
                match (r.metodo.as_str(), r.caminho()) {
                    ("GET", "/api/mensagens") if r.parametro("conversa").as_deref() == Some("42") => {
                        let lista = mensagens.lock().unwrap_or_else(PoisonError::into_inner).clone();
                        Some(RespostaFalsa::json(200, &serde_json::Value::from(lista).to_string()))
                    }
                    ("POST", "/api/conversa/digitando") => Some(RespostaFalsa::json(200, "{}")),
                    ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                    ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                    ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                    _ => sincronizacao_vazia(r),
                }
            }
        });
        Self { http, videos }
    }

    /// Os pedidos de download (`GET /api/anexo`) do `identificador`.
    fn pedidos_de(&self, identificador: &str) -> usize {
        self.http
            .recebidas_em("GET", "/api/anexo")
            .iter()
            .filter(|r| r.parametro("identificador").as_deref() == Some(identificador))
            .count()
    }
}

/// O núcleo com o banco em memória, o cache e a pasta do "Baixar" na `pasta`, o servidor e o
/// socket falsos e a sessão da Ana (7).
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
            cache_de_anexos: Some(Arc::new(
                CacheDeAnexos::abrir(pasta.join("cache"), COTA_PADRAO).expect("o cache"),
            )),
            pasta_de_downloads: Some(pasta.join("Downloads")),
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

/// Espera `pronto` com a linha `i` à mostra, no alto da lista (a lista só monta as linhas à mostra,
/// e a altura delas muda quando o quadro chega).
fn esperar_na_linha(ui: &mut Ui, c: &FrmChatComponents, i: usize, pronto: impl Fn(&Ui) -> bool) -> bool {
    let inicio = Instant::now();
    loop {
        VirtualList::scroll_to_item(ui, c.lstMensagens.id, i, ScrollAlign::Start, 0.0);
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

/// A janela principal aberta e o chat da direta, com as quatro mensagens.
fn abrir_o_chat(ui: &mut Ui, nucleo: &Nucleo) -> (ComponentId, FrmChatComponents) {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(
        esperar(ui, |ui| c.lstMensagens.item_count(ui) == 4),
        "as quatro mensagens"
    );
    (principal, c)
}

/// A foto da peça da linha `i` (as cópias à mostra do modelo): o painel, a imagem, o ícone e o
/// "play".
#[derive(Debug, Clone, Copy)]
struct Foto {
    painel: ComponentId,
    imagem: ComponentId,
    icone: ComponentId,
    play: ComponentId,
    /// O player da bolha (ANX-05) e a barra dele: o tocar, o tempo, o "Tela cheia" e o "Abrir no
    /// visualizador".
    player: ComponentId,
    barra: ComponentId,
    tocar: ComponentId,
    tempo: ComponentId,
    tela_cheia: ComponentId,
    expandir: ComponentId,
}

fn foto(ui: &Ui, c: &FrmChatComponents, i: usize, minha: bool) -> Option<Foto> {
    let lista = c.lstMensagens.id;
    let (lugar, modelo) = if minha {
        (c.lytAnexosPropria.id, c.lytPecaPropria.id)
    } else {
        (c.lytAnexosOutro.id, c.lytPecaOutro.id)
    };
    let lugar = VirtualList::part(ui, lista, i, lugar)?;
    let modelo = VirtualList::part(ui, lista, i, modelo)?;
    let copia = ui
        .children(lugar)
        .iter()
        .copied()
        .find(|&copia| copia != modelo && Layout { id: copia }.visible(ui))?;
    let painel = *ui.children(copia).first()?;
    let filhos = ui.children(painel);
    let barra = *filhos.get(5)?;
    let da_barra = ui.children(barra);
    Some(Foto {
        painel,
        imagem: *filhos.first()?,
        icone: *filhos.get(1)?,
        play: *filhos.get(2)?,
        player: *filhos.get(4)?,
        barra,
        tocar: *da_barra.first()?,
        tempo: *da_barra.get(1)?,
        tela_cheia: *da_barra.get(2)?,
        expandir: *da_barra.get(3)?,
    })
}

/// O tamanho da imagem posta na foto, se há imagem.
fn imagem_da_foto(ui: &Ui, foto: Foto) -> Option<(f32, f32)> {
    let imagem = ui.get::<ImageView>(foto.imagem)?.picture()?.clone();
    imagem.known_size().map(|s| (s.width, s.height))
}

fn clicar(ui: &mut Ui, id: ComponentId) {
    assert!(ui.click(id), "o clique chegou");
    ui.process_posted();
    ui.update_layout();
}

fn tecla(ui: &mut Ui, janela: ComponentId, key: Key) {
    ui.key_down(
        janela,
        KeyEvent {
            key,
            ..KeyEvent::default()
        },
    );
    ui.process_posted();
    ui.update_layout();
}

/// O relógio anda `segundos` (o player e o `Timer` da barra seguem), com uma pintura.
fn andar(ui: &mut Ui, janela: ComponentId, segundos: f64) {
    ui.advance(segundos);
    let mut canvas = RecordingCanvas::new(None);
    ui.paint(janela, &mut canvas);
    ui.process_posted();
    ui.update_layout();
}

/// O visualizador aberto, com o player pronto ou com o aviso.
fn esperar_o_visualizador(ui: &mut Ui) -> FrmVisualizadorVideoComponents {
    assert!(
        esperar(ui, |ui| visualizador::aberto(ui).is_some()),
        "o visualizador abre"
    );
    let v = visualizador::aberto(ui).expect("o visualizador");
    assert!(
        esperar(ui, |ui| (v.vidVideo.visible(ui)
            && aylis::media::VideoPlayer::is_ready(ui, v.vidVideo.id))
            || (v.lytEstadoVideo.visible(ui)
                && v.lblEstadoVideo.text(ui) != "Carregando vídeo")),
        "o vídeo pronto, ou o aviso"
    );
    v
}

/// O nome da paleta no `text_color` de `id` (o que o código pôs, antes do tema resolver).
fn cor_do_texto(ui: &Ui, id: ComponentId) -> String {
    let valor = format!("{:?}", ui.get_prop(id, "text_color").expect("o text_color"));
    ["texto_titulo", "erro"]
        .into_iter()
        .find(|nome| valor.contains(nome))
        .unwrap_or("outra")
        .to_string()
}

fn cache_de(nucleo: &Nucleo) -> PathBuf {
    nucleo.downloads().cache().expect("o cache").pasta().to_path_buf()
}

#[test]
fn o_video_vai_na_bolha_com_o_primeiro_quadro_e_toca_no_visualizador() {
    let falso: VideoFalso = registrar_o_video_falso();
    let rt = runtime();
    let pasta = tempfile::tempdir().expect("pasta");
    let servidor = rt.block_on(Servidor::subir(pasta.path()));
    let socket = SocketFalso::novo();
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let abertos: Abertos = Rc::default();
    ui.services_mut().links = Some(Box::new(ProgramaFalso(Rc::clone(&abertos))));
    let (janela, c) = abrir_o_chat(ui, &nucleo);

    // A bolha: o primeiro quadro (o decodificador reduz a 640 × 360), na proporção do vídeo, com o
    // "play" por cima e a dica do web.
    assert!(
        esperar_na_linha(ui, &c, 0, |ui| foto(ui, &c, 0, false)
            .and_then(|f| imagem_da_foto(ui, f))
            .is_some()),
        "o primeiro quadro na bolha"
    );
    let f = foto(ui, &c, 0, false).expect("a foto do vídeo");
    assert_eq!(
        imagem_da_foto(ui, f),
        Some((640.0, 360.0)),
        "a miniatura, não o vídeo inteiro"
    );
    assert!(Panel { id: f.play }.visible(ui), "o play");
    assert!(!Icon { id: f.icone }.visible(ui), "sem o ícone, com o quadro");
    assert_eq!(Panel { id: f.painel }.hint(ui), "Reproduzir vídeo");
    let lugar = ui.absolute_rect(f.painel).expect("o lugar da foto");
    let (largura, altura) = tamanho_na_bolha(Some((1280, 720)), lugar.width);
    assert!(
        (lugar.width - largura).abs() < 1.0 && (lugar.height - altura).abs() < 1.0,
        "na proporção do vídeo: {lugar:?}"
    );
    assert!((lugar.width / lugar.height - 16.0 / 9.0).abs() < 0.02, "{lugar:?}");
    // O decodificador leu a cópia com o nome saneado, com a marca da internet do "Baixar".
    let copia = cache_de(&nucleo)
        .join("abertos")
        .join(&servidor.videos.gol)
        .join(NOME_DA_COPIA);
    assert!(
        falso.abertos().contains(&copia),
        "o primeiro quadro pela cópia com o nome"
    );
    let marca = marca_da_internet(&copia).expect("a cópia com a marca da internet");
    assert!(marca.contains("ZoneId=3") && !marca.contains("HostUrl"), "{marca}");
    assert_eq!(servidor.pedidos_de(&servidor.videos.gol), 1, "baixou uma vez");

    // O clique toca na própria bolha (ANX-05): o player por cima do quadro, com a barra, sem o
    // "play" do quadro, e sem baixar de novo.
    clicar(ui, f.painel);
    assert!(
        esperar(ui, |ui| aylis::media::VideoPlayer::is_ready(ui, f.player)),
        "o vídeo abre na bolha"
    );
    let na_bolha = |ui: &Ui| aylis::media::VideoPlayer::is_playing(ui, f.player);
    assert!(na_bolha(ui), "tocando na bolha");
    assert!(visualizador::aberto(ui).is_none(), "sem abrir o visualizador");
    assert!(Panel { id: f.barra }.visible(ui) && !Panel { id: f.play }.visible(ui));
    let tocar = Button { id: f.tocar };
    let tempo = Label { id: f.tempo };
    assert_eq!(tocar.hint(ui), "Pausar");
    assert_eq!(servidor.pedidos_de(&servidor.videos.gol), 1, "sem baixar de novo");
    andar(ui, janela, 2.25);
    assert_eq!(tempo.text(ui), "00:02 / 00:12", "o tempo da bolha segue");
    // O clique de novo pausa; o "Reproduzir" da barra continua.
    clicar(ui, f.painel);
    assert!(!na_bolha(ui), "pausou");
    assert_eq!(tocar.hint(ui), "Reproduzir");
    clicar(ui, f.tocar);
    assert!(na_bolha(ui), "continua pela barra");

    // "Abrir no visualizador": a bolha pausa e o visualizador continua de onde ela estava, por cima
    // da janela.
    clicar(ui, f.expandir);
    let v = esperar_o_visualizador(ui);
    assert!(!na_bolha(ui), "a bolha pausou");
    andar(ui, janela, 0.0);
    assert_eq!(v.lblTempoVideo.text(ui), "00:02 / 00:12", "de onde a bolha estava");
    assert_eq!(ui.children(janela).last(), Some(&v.form.id), "por cima de tudo");
    assert_eq!(
        ui.absolute_rect(v.form.id),
        ui.absolute_rect(janela),
        "a janela inteira"
    );
    assert_eq!(v.lblNomeVideo.text(ui), NOME_DO_GOL, "o nome, como veio");
    assert!(v.vidVideo.visible(ui) && !v.lytEstadoVideo.visible(ui));
    assert!(v.pnlControlesVideo.visible(ui) && v.btnBaixarVideo.visible(ui) && v.btnAbrirVideo.visible(ui));
    assert_eq!(PathBuf::from(v.vidVideo.file(ui)), copia, "o player toca a mesma cópia");
    assert_eq!(servidor.pedidos_de(&servidor.videos.gol), 1, "sem baixar de novo");
    assert_eq!(
        (v.btnTocarVideo.icon(ui), v.btnTocarVideo.hint(ui)),
        ("pause".to_string(), "Pausar".to_string()),
        "tocando"
    );
    assert_eq!(v.trkVideo.max(ui), 12.5, "a posição vai até a duração");
    assert_eq!(ui.focused(janela), Some(v.trkVideo.id), "o foco na posição");
    // Do começo, para o resto do teste.
    ui.fire(v.trkVideo.id, "on_change", &EventArgs::Value(PropValue::Float(0.0)));
    andar(ui, janela, 0.25);
    assert_eq!(v.lblTempoVideo.text(ui), "00:00 / 00:12");

    // O relógio anda: o tempo e a posição seguem.
    andar(ui, janela, 2.25);
    assert_eq!(v.lblTempoVideo.text(ui), "00:02 / 00:12");
    assert!((v.trkVideo.value(ui) - 2.5).abs() < 0.01, "0,25 s + 2,25 s");

    // "Pausar": o tempo para; "Reproduzir" volta.
    clicar(ui, v.btnTocarVideo.id);
    assert_eq!(
        (v.btnTocarVideo.icon(ui), v.btnTocarVideo.hint(ui)),
        ("play".to_string(), "Reproduzir".to_string())
    );
    andar(ui, janela, 3.0);
    assert_eq!(v.lblTempoVideo.text(ui), "00:02 / 00:12", "pausado");
    // O Espaço (com o foco na posição) toca de novo.
    ui.set_focus(v.trkVideo.id);
    tecla(ui, janela, Key::Space);
    assert_eq!(v.btnTocarVideo.icon(ui), "pause", "o Espaço toca");

    // A posição que a pessoa muda busca; a que o Timer põe, não.
    ui.fire(v.trkVideo.id, "on_change", &EventArgs::Value(PropValue::Float(10.0)));
    ui.process_posted();
    andar(ui, janela, 0.25);
    assert_eq!(v.lblTempoVideo.text(ui), "00:10 / 00:12", "a busca");

    // "Silenciar" e "Ativar som".
    clicar(ui, v.btnSomVideo.id);
    assert!(v.vidVideo.muted(ui));
    assert_eq!(
        (v.btnSomVideo.icon(ui), v.btnSomVideo.hint(ui)),
        ("volume-off".to_string(), "Ativar som".to_string())
    );
    clicar(ui, v.btnSomVideo.id);
    assert!(!v.vidVideo.muted(ui));
    assert_eq!(v.btnSomVideo.hint(ui), "Silenciar");

    // O volume até 200% (W `aplicarVolume`): de 5 em 5%, o "%" em vermelho acima de 100%; o
    // "Silenciar" volta ao mesmo volume, e o zero é o mudo, que volta a 100%.
    assert_eq!(v.lblVolumeVideo.text(ui), "100%");
    assert_eq!(v.trkVolumeVideo.max(ui), 2.0, "até 200%");
    ui.fire(
        v.trkVolumeVideo.id,
        "on_change",
        &EventArgs::Value(PropValue::Float(1.52)),
    );
    ui.process_posted();
    assert_eq!(v.vidVideo.volume(ui), 1.5, "o ganho no player");
    assert_eq!(v.lblVolumeVideo.text(ui), "150%");
    assert_eq!(
        cor_do_texto(ui, v.lblVolumeVideo.id),
        "erro",
        "acima de 100%, em vermelho"
    );
    clicar(ui, v.btnSomVideo.id);
    assert!(v.vidVideo.muted(ui));
    assert_eq!(v.lblVolumeVideo.text(ui), "0%");
    assert_eq!(v.trkVolumeVideo.value(ui), 0.0);
    clicar(ui, v.btnSomVideo.id);
    assert_eq!(v.lblVolumeVideo.text(ui), "150%", "volta ao volume de antes");
    assert!(!v.vidVideo.muted(ui) && v.vidVideo.volume(ui) == 1.5);
    ui.fire(
        v.trkVolumeVideo.id,
        "on_change",
        &EventArgs::Value(PropValue::Float(0.0)),
    );
    assert!(v.vidVideo.muted(ui), "o zero é o mudo");
    assert_eq!(v.btnSomVideo.hint(ui), "Ativar som");
    clicar(ui, v.btnSomVideo.id);
    assert_eq!(v.lblVolumeVideo.text(ui), "100%", "o zero volta a 100%");
    assert_eq!(cor_do_texto(ui, v.lblVolumeVideo.id), "texto_titulo");

    // A velocidade (W `VELOCIDADES`): o menu marca a escolhida, e o relógio anda nela.
    assert_eq!(v.btnVelocidadeVideo.text(ui), "1x");
    assert!(v.mniVelocidade100.checked(ui));
    ui.fire(v.mniVelocidade150.id, "on_click", &EventArgs::None);
    ui.process_posted();
    assert_eq!(v.vidVideo.rate(ui), 1.5);
    assert_eq!(v.btnVelocidadeVideo.text(ui), "1,5x");
    assert!(v.mniVelocidade150.checked(ui) && !v.mniVelocidade100.checked(ui));
    ui.fire(v.trkVideo.id, "on_change", &EventArgs::Value(PropValue::Float(4.0)));
    andar(ui, janela, 2.0);
    assert_eq!(v.lblTempoVideo.text(ui), "00:07 / 00:12", "4 s, mais 2 s a 1,5x");
    ui.fire(v.mniVelocidade100.id, "on_click", &EventArgs::None);
    assert_eq!(v.btnVelocidadeVideo.text(ui), "1x");

    // A tela cheia: a janela inteira, sem a barra de cima; o Esc sai dela antes de fechar.
    ui.take_window_commands();
    clicar(ui, v.btnTelaCheiaVideo.id);
    assert!(ui.take_window_commands().contains(&(janela, W::SetFullscreen(true))));
    assert!(!v.pnlTopoVideo.visible(ui), "sem a barra de cima");
    assert_eq!(v.btnTelaCheiaVideo.hint(ui), "Sair da tela cheia");
    ui.set_focus(v.trkVideo.id);
    tecla(ui, janela, Key::Escape);
    assert!(
        visualizador::aberto(ui).is_some(),
        "o Esc sai da tela cheia, sem fechar"
    );
    assert!(ui.take_window_commands().contains(&(janela, W::SetFullscreen(false))));
    assert!(v.pnlTopoVideo.visible(ui));
    assert_eq!(v.btnTelaCheiaVideo.hint(ui), "Tela cheia");
    // O duplo clique no vídeo entra e sai.
    ui.fire(v.vidVideo.id, "on_dbl_click", &EventArgs::None);
    assert!(ui.take_window_commands().contains(&(janela, W::SetFullscreen(true))));
    ui.fire(v.vidVideo.id, "on_dbl_click", &EventArgs::None);
    assert!(ui.take_window_commands().contains(&(janela, W::SetFullscreen(false))));

    // "Abrir": a cópia com a marca no programa do sistema (o falso).
    clicar(ui, v.btnAbrirVideo.id);
    assert_eq!(*abertos.borrow(), [copia.to_string_lossy().into_owned()]);

    // "Baixar vídeo": o "Baixar" da 4.10 (a cópia na pasta do Conversa e o aviso).
    clicar(ui, v.btnBaixarVideo.id);
    assert!(esperar(ui, |ui| aviso_aberto(ui).is_some()), "o aviso de salvo");
    let salvo = pasta.path().join("Downloads").join(NOME_DA_COPIA);
    assert!(salvo.is_file(), "salvo na pasta do Conversa");
    let aviso = aviso_aberto(ui).expect("o aviso");
    let a = FrmArquivoSalvo::components_of(ui, aviso).expect("os componentes do aviso");
    assert!(ui.click(a.btnFechar.id));
    assert!(esperar(ui, |ui| aviso_aberto(ui).is_none()), "o aviso fecha");

    // As letras não vão ao campo do chat; o Esc fecha e para o player.
    ui.set_focus(v.trkVideo.id);
    tecla(ui, janela, Key::Char('a'));
    assert_eq!(c.memMensagem.text(ui), "", "nada no campo");
    let player = v.vidVideo.id;
    tecla(ui, janela, Key::Escape);
    assert!(visualizador::aberto(ui).is_none(), "fechou");
    assert!(!ui.contains(v.form.id) && !ui.contains(player));

    // O duplo clique na bolha abre em tela cheia; o Esc sai dela, o outro fecha.
    ui.take_window_commands();
    let f = foto(ui, &c, 0, false).expect("a foto do vídeo");
    assert_eq!(Button { id: f.tela_cheia }.hint(ui), "Tela cheia");
    ui.fire(f.painel, "on_dbl_click", &EventArgs::None);
    let v = esperar_o_visualizador(ui);
    assert!(ui.take_window_commands().contains(&(janela, W::SetFullscreen(true))));
    assert!(!v.pnlTopoVideo.visible(ui), "em tela cheia");
    ui.set_focus(v.trkVideo.id);
    tecla(ui, janela, Key::Escape);
    tecla(ui, janela, Key::Escape);
    assert!(visualizador::aberto(ui).is_none(), "fechou");
    assert!(ui.take_window_commands().contains(&(janela, W::SetFullscreen(false))));
}

/// A linha da bolha reaproveitada (ANX-05): o vídeo tocando na bolha para quando outro começa, e
/// o áudio do chat que começa o pausa (um som por vez).
#[test]
fn um_video_por_vez_na_bolha_e_o_audio_do_chat_o_pausa() {
    let _falso = registrar_o_video_falso();
    let rt = runtime();
    let pasta = tempfile::tempdir().expect("pasta");
    let servidor = rt.block_on(Servidor::subir(pasta.path()));
    let socket = SocketFalso::novo();
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (janela, c) = abrir_o_chat(ui, &nucleo);
    assert!(
        esperar_na_linha(ui, &c, 0, |ui| foto(ui, &c, 0, false)
            .and_then(|f| imagem_da_foto(ui, f))
            .is_some()),
        "o primeiro quadro na bolha"
    );
    let f = foto(ui, &c, 0, false).expect("a foto do vídeo");
    clicar(ui, f.painel);
    assert!(esperar(ui, |ui| aylis::media::VideoPlayer::is_playing(ui, f.player)));

    // O áudio do chat que começa pausa o vídeo da bolha (o player continua ali, pausado).
    conversa::telas::chat::video::pausar_na_bolha(ui);
    assert!(!aylis::media::VideoPlayer::is_playing(ui, f.player), "pausou");
    assert!(Panel { id: f.barra }.visible(ui), "a barra fica");
    assert_eq!(Button { id: f.tocar }.hint(ui), "Reproduzir");

    // O WebM que não decodifica (a linha 1) não toca na bolha: vai ao visualizador, que diz o
    // motivo, e o da bolha para (um vídeo por vez).
    clicar(ui, f.tocar);
    assert!(aylis::media::VideoPlayer::is_playing(ui, f.player));
    let webm = foto(ui, &c, 1, false).expect("a foto do WebM");
    assert!(esperar(ui, |ui| imagem_da_foto(ui, webm).is_none()
        && Panel { id: webm.play }.visible(ui)));
    let inicio = Instant::now();
    while inicio.elapsed() < Duration::from_millis(200) {
        ui.process_posted();
    }
    clicar(ui, webm.painel);
    let v = esperar_o_visualizador(ui);
    assert_eq!(v.lblEstadoVideo.text(ui), SEM_O_VP9);
    assert!(
        !aylis::media::VideoPlayer::is_playing(ui, webm.player),
        "não tocou na bolha"
    );
    visualizador::fechar(ui);

    // O fim do vídeo na bolha volta ao "Reproduzir", e o clique começa do início.
    andar(ui, janela, 20.0);
    assert!(
        esperar(ui, |ui| Button { id: f.tocar }.hint(ui) == "Reproduzir"),
        "o fim"
    );
    clicar(ui, f.painel);
    andar(ui, janela, 1.0);
    assert_eq!(Label { id: f.tempo }.text(ui), "00:01 / 00:12", "do início");
}

#[test]
fn o_webm_sem_o_codec_o_que_nao_baixa_e_o_invalido_nao_tocam() {
    let falso = registrar_o_video_falso();
    let rt = runtime();
    let pasta = tempfile::tempdir().expect("pasta");
    let servidor = rt.block_on(Servidor::subir(pasta.path()));
    let socket = SocketFalso::novo();
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let abertos: Abertos = Rc::default();
    ui.services_mut().links = Some(Box::new(ProgramaFalso(Rc::clone(&abertos))));
    let (janela, c) = abrir_o_chat(ui, &nucleo);
    let copia = cache_de(&nucleo)
        .join("abertos")
        .join(&servidor.videos.camera)
        .join("camera.webm");

    // O WebM que não decodifica: só o "play" no fundo da foto (o clique diz o motivo).
    assert!(
        esperar(ui, |_| falso.abertos().contains(&copia)),
        "o primeiro quadro foi tentado"
    );
    let depois = Instant::now() + Duration::from_millis(200);
    esperar(ui, |_| Instant::now() > depois);
    let f = foto(ui, &c, 1, false).expect("a foto do WebM");
    assert!(Panel { id: f.play }.visible(ui) && imagem_da_foto(ui, f).is_none());
    assert!(!Icon { id: f.icone }.visible(ui), "sem o ícone por baixo do play");
    clicar(ui, f.painel);
    let v = esperar_o_visualizador(ui);
    assert_eq!(v.lblEstadoVideo.text(ui), SEM_O_VP9, "o aviso claro");
    assert!(
        !v.vidVideo.visible(ui) && !v.pnlControlesVideo.visible(ui),
        "sem o player"
    );
    assert!(v.btnAbrirVideo.visible(ui), "outro programa pode ter o codec");
    assert_eq!(ui.focused(janela), Some(v.btnFecharVideo.id), "o foco no Fechar");
    clicar(ui, v.btnAbrirVideo.id);
    assert_eq!(*abertos.borrow(), [copia.to_string_lossy().into_owned()]);
    let marca = marca_da_internet(&copia).expect("com a marca");
    assert!(marca.contains("ZoneId=3"), "{marca}");

    // O que não baixa: o texto do "Baixar", sem o player e sem o "Abrir".
    let f = foto(ui, &c, 3, false).expect("a foto do sumido");
    clicar(ui, f.painel);
    let anterior = v.form.id;
    assert!(esperar(ui, |ui| !ui.contains(anterior)), "o novo no lugar do anterior");
    let v = esperar_o_visualizador(ui);
    assert!(!v.vidVideo.visible(ui) && !v.btnAbrirVideo.visible(ui));
    assert_ne!(v.lblEstadoVideo.text(ui), SEM_O_VP9);
    assert!(!v.lblEstadoVideo.text(ui).is_empty());

    // O identificador que não casa (a minha, a mensagem 3): o ícone quebrado, sem o "play", e o
    // clique não abre nada (nem pede).
    clicar(ui, v.btnFecharVideo.id);
    assert!(visualizador::aberto(ui).is_none());
    let f = foto(ui, &c, 2, true).expect("a foto do inválido");
    assert_eq!(Icon { id: f.icone }.icon(ui), "material:broken_image");
    assert!(!Panel { id: f.play }.visible(ui));
    clicar(ui, f.painel);
    assert!(visualizador::aberto(ui).is_none(), "nada abre");
    assert!(
        servidor
            .http
            .recebidas_em("GET", "/api/anexo")
            .iter()
            .all(|r| r.parametro("identificador").as_deref() != Some(INVALIDO)),
        "nem pede"
    );
}

#[test]
fn a_minha_otimista_toca_o_arquivo_do_computador_e_o_fim_da_sessao_fecha() {
    let falso = registrar_o_video_falso();
    let rt = runtime();
    let pasta = tempfile::tempdir().expect("pasta");
    let servidor = rt.block_on(Servidor::subir(pasta.path()));
    let socket = SocketFalso::novo();
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();

    // Um áudio do chat tocando (o player com o abridor falso): o vídeo o para (um som por vez).
    let player = PlayerAudio::novo(Arc::new(AbridorFalso::com_duracao(Some(30.0))));
    usar_o_player(ui, player.clone());
    let audio = pasta.path().join("audio.webm");
    std::fs::write(&audio, b"o som").expect("o audio");
    player.tocar("42:9:1", &audio, "webm");
    let inicio = Instant::now();
    while !player.estado().tocando {
        assert!(inicio.elapsed() < PRAZO, "o áudio toca");
        std::thread::sleep(Duration::from_millis(5));
    }

    // O arquivo do computador vai como está (sem download, sem cópia), sem o "Baixar vídeo".
    let meu = pasta.path().join("meu.mov");
    std::fs::write(&meu, video_falso(720, 1280, 4.0)).expect("o vídeo");
    visualizador::abrir(ui, &nucleo, FonteDoVideo::Local(meu.clone()), "meu.mov", "mov", None).expect("abre");
    let v = esperar_o_visualizador(ui);
    assert!(v.vidVideo.visible(ui), "toca");
    let som = player.estado();
    assert!(!som.tocando && som.chave.is_none(), "o áudio do chat parou: {som:?}");
    assert_eq!(PathBuf::from(v.vidVideo.file(ui)), meu);
    assert!(falso.abertos().contains(&meu));
    assert!(!v.btnBaixarVideo.visible(ui), "sem o Baixar");
    assert_eq!(v.lblTempoVideo.text(ui), "00:00 / 00:04");
    assert!(!cache_de(&nucleo).join("abertos").exists(), "nada copiado");

    // O fim da sessão fecha o visualizador.
    let p = FrmPrincipal::components(ui).expect("principal");
    ui.fire(p.btnSairDaConta.id, "on_click", &EventArgs::None);
    assert!(
        esperar(ui, |ui| visualizador::aberto(ui).is_none()),
        "o visualizador fechou com a sessão"
    );
    assert!(!ui.contains(v.form.id));
    assert_eq!(
        servidor.pedidos_de(&servidor.videos.gol),
        0,
        "nada baixado pelo visualizador"
    );
}

/// A janela escondida (na bandeja ou minimizada; TODO Q.5, FC-959): o vídeo que tocava pausa
/// (ninguém o vê) e a barra para de olhar o player (o `tmrVideo`); a volta religa a barra, e o
/// vídeo fica pausado onde parou, para a pessoa continuar.
#[test]
fn a_janela_escondida_pausa_o_video_e_a_barra_e_a_volta_religa_so_a_barra() {
    let _falso = registrar_o_video_falso();
    let rt = runtime();
    let pasta = tempfile::tempdir().expect("pasta");
    let servidor = rt.block_on(Servidor::subir(pasta.path()));
    let socket = SocketFalso::novo();
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    let meu = pasta.path().join("meu.mov");
    std::fs::write(&meu, video_falso(720, 1280, 4.0)).expect("o vídeo");
    visualizador::abrir(ui, &nucleo, FonteDoVideo::Local(meu), "meu.mov", "mov", None).expect("abre");
    let v = esperar_o_visualizador(ui);
    assert!(v.vidVideo.visible(ui) && v.tmrVideo.enabled(ui));
    assert_eq!(v.btnTocarVideo.icon(ui), "pause", "tocando");
    andar(ui, principal, 1.25);
    assert_eq!(v.lblTempoVideo.text(ui), "00:01 / 00:04");

    // O X: o vídeo pausa, e a barra para.
    conversa::telas::principal::ligacao::esconder_na_bandeja(ui, principal, &nucleo);
    let tocando =
        |ui: &Ui| aylis::media::VideoPlayer::clock_state(ui, v.vidVideo.id).is_some_and(|(_, tocando, _)| tocando);
    assert!(!tocando(ui), "escondida, o vídeo pausa");
    assert_eq!(v.btnTocarVideo.icon(ui), "play");
    assert!(!v.tmrVideo.enabled(ui), "e a barra para");
    andar(ui, principal, 2.0);

    // A volta: a barra olha de novo, e o vídeo continua pausado onde estava.
    conversa::telas::principal::ligacao::trazer_para_frente(ui, principal);
    assert!(v.tmrVideo.enabled(ui), "a volta religa a barra");
    assert!(!tocando(ui), "o vídeo fica pausado");
    andar(ui, principal, 0.5);
    assert_eq!(v.lblTempoVideo.text(ui), "00:01 / 00:04", "pausado onde parou");

    // Minimizada e pausada: nada a pausar, e a barra para e volta do mesmo jeito.
    ui.fire(principal, "on_minimize", &EventArgs::None);
    assert!(!v.tmrVideo.enabled(ui));
    ui.fire(principal, "on_restore", &EventArgs::None);
    assert!(v.tmrVideo.enabled(ui));
    assert!(!tocando(ui));
}

fn pasta_das_fotos() -> PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

fn fotografar(h: &mut aylis::headless::Headless, nome: &str) {
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    for _ in 0..20 {
        h.ui.process_posted();
        h.settle();
        let _ = h.render_png();
        std::thread::sleep(Duration::from_millis(10));
    }
    h.advance(0.5);
    let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
    std::fs::write(fotos.join(nome), png).expect("a foto gravada");
}

/// As fotos do vídeo no chat (a bolha com o primeiro quadro e o "play", o WebM sem o quadro e o
/// inválido) e do visualizador (tocando, e o aviso do WebM), desenhadas pelo renderizador da
/// janela, fora da tela, com o decodificador e os servidores falsos (para a comparação visual, 👤).
/// Não roda com os outros testes: `cargo test -p conversa --test video_no_chat fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_do_video() {
    registrar_o_video_falso();
    let rt = runtime();
    let pasta = tempfile::tempdir().expect("pasta");
    let servidor = rt.block_on(Servidor::subir(pasta.path()));
    let socket = SocketFalso::novo();
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    let (_, c) = abrir_o_chat(&mut h.ui, &nucleo);
    assert!(esperar_na_linha(&mut h.ui, &c, 0, |ui| foto(ui, &c, 0, false)
        .and_then(|f| imagem_da_foto(ui, f))
        .is_some()));
    fotografar(&mut h, "video-no-chat.png");
    let f = foto(&h.ui, &c, 0, false).expect("a foto");
    assert!(h.ui.click(f.painel));
    assert!(esperar(&mut h.ui, |ui| aylis::media::VideoPlayer::is_ready(
        ui, f.player
    )));
    fotografar(&mut h, "video-tocando-na-bolha.png");
    assert!(h.ui.click(f.expandir));
    h.ui.process_posted();
    let v = esperar_o_visualizador(&mut h.ui);
    h.ui.fire(
        v.trkVolumeVideo.id,
        "on_change",
        &EventArgs::Value(PropValue::Float(1.5)),
    );
    fotografar(&mut h, "visualizador-video.png");
    let f = foto(&h.ui, &c, 1, false).expect("a foto do WebM");
    visualizador::fechar(&mut h.ui);
    assert!(h.ui.click(f.painel));
    h.ui.process_posted();
    esperar_o_visualizador(&mut h.ui);
    fotografar(&mut h, "visualizador-video-sem-codec.png");
}
