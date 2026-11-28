//! Teste da 4.7 (`TODO.md`, FC-404, ANX-04; W `BolhaImagem.vue`, `MessageContent.vue`,
//! `ImageViewerModal.vue` e `useImageViewer.ts`; doc 03 §7.1): as imagens no chat e o visualizador,
//! sem janela de verdade, com o banco em memória, o cache numa pasta temporária e o servidor, o
//! armazenamento e o socket falsos (nada sai da máquina).
//!
//! - a imagem sozinha vira a bolha de imagem: a miniatura gerada no app, no tamanho dela, e a hora
//!   por cima, embaixo à direita; a imagem com texto fica embaixo do texto, na bolha;
//! - o identificador inválido não vira pedido nem caminho: a imagem quebrada;
//! - a minha otimista (`local:`) mostra o arquivo do computador, sem download;
//! - o clique abre o visualizador com a galeria da conversa (sem as ocultas), a legenda, o zoom
//!   pelos botões, pelas teclas (+, = e −) e pela roda (no ponto do ponteiro), o duplo clique que
//!   volta a 100%, o arrasto com zoom, ← e → (que param nas pontas), as letras que não vão ao campo
//!   do chat, o Esc e o clique no fundo, que fecham;
//! - o "Copiar imagem (Ctrl+C)": o Ctrl+C, o botão e o menu do clique direito põem a imagem à
//!   mostra, inteira, na área de transferência **falsa** ([`AreaFalsa`]; nenhum teste escreve na
//!   do Windows); a quebrada não copia.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::controls::{ImageView, ScrollAlign, VirtualList};
use aylis::core::{ComponentId, Key, KeyEvent, Modifiers, PointF, PointerButton, PointerEvent, RectF, Ui, WheelEvent};
use conversa::generated::PanelStyle;
use conversa::generated::{FrmChatComponents, FrmVisualizadorComponents, Icon, Label, Layout, Markdown, Panel};
use conversa::telas::chat::colar;
use conversa::telas::chat::ligacao as chat;
use conversa::telas::chat::midia::tamanho_na_bolha;
use conversa::telas::visualizador::ligacao as visualizador;
use conversa_banco::Banco;
use conversa_dados::{AnexoLocal, COTA_PADRAO, CacheDeAnexos, ConfigDoEnvio, ConfigDoNucleo, Nucleo, resumir};
use conversa_modelo::sistema::ImagemParaCopiar;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{
    AnexosFalsos, AreaFalsa, DownloadsFalsos, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures,
    sincronizacao_vazia,
};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-das-imagens";
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;
/// O identificador que não é um SHA-256: nem pedido nem caminho.
const INVALIDO: &str = "../../Windows/win.ini";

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

/// Um BMP de 24 bits (o formato mais simples de escrever à mão), com a cor de cada ponto.
fn bmp(largura: u32, altura: u32, cor: impl Fn(u32, u32) -> [u8; 3]) -> Vec<u8> {
    let linha = (largura * 3).div_ceil(4) * 4;
    let dados = linha * altura;
    let mut b = Vec::with_capacity(54 + dados as usize);
    b.extend_from_slice(b"BM");
    b.extend_from_slice(&(54 + dados).to_le_bytes());
    b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(&54u32.to_le_bytes());
    b.extend_from_slice(&40u32.to_le_bytes());
    b.extend_from_slice(&(largura as i32).to_le_bytes());
    b.extend_from_slice(&(altura as i32).to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&24u16.to_le_bytes());
    b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(&dados.to_le_bytes());
    b.extend_from_slice(&2835u32.to_le_bytes());
    b.extend_from_slice(&2835u32.to_le_bytes());
    b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(&0u32.to_le_bytes());
    for y in (0..altura).rev() {
        let inicio = b.len();
        for x in 0..largura {
            let [r, g, bl] = cor(x, y);
            b.extend_from_slice(&[bl, g, r]);
        }
        b.resize(inicio + linha as usize, 0);
    }
    b
}

/// Uma "paisagem": o céu em degradê, o sol e o mar (dá para ver na foto se a imagem saiu certa).
fn paisagem(largura: u32, altura: u32) -> Vec<u8> {
    bmp(largura, altura, |x, y| {
        let (fx, fy) = (x as f32 / largura as f32, y as f32 / altura as f32);
        let (sx, sy) = (fx - 0.7, fy - 0.3);
        if sx * sx + sy * sy < 0.01 {
            [255, 210, 80]
        } else if fy > 0.62 {
            [20, (90.0 + 60.0 * fx) as u8, (150.0 + 60.0 * (1.0 - fy)) as u8]
        } else {
            [(120.0 + 120.0 * fy) as u8, (170.0 + 60.0 * fy) as u8, 240]
        }
    })
}

/// Um "retrato": listras verticais em tons de verde.
fn retrato(largura: u32, altura: u32) -> Vec<u8> {
    bmp(largura, altura, |x, y| {
        let faixa = (x / 30) % 2 == 0;
        let tom = (200.0 * (1.0 - y as f32 / altura as f32)) as u8;
        if faixa {
            [30, 120 + tom / 2, 60]
        } else {
            [60, 160, 90 + tom / 3]
        }
    })
}

/// Grava `bytes` na `pasta` e devolve o caminho e o identificador (o SHA-256).
fn arquivo(pasta: &Path, nome: &str, bytes: &[u8]) -> (PathBuf, String) {
    let caminho = pasta.join(nome);
    std::fs::write(&caminho, bytes).expect("o arquivo do teste");
    let (identificador, _) = resumir(&caminho).expect("o resumo");
    (caminho, identificador)
}

/// Um conteúdo de texto (1) ou de imagem (2) no formato do `GET /mensagens`.
fn texto(id: i64, ordem: i32, texto: &str) -> serde_json::Value {
    serde_json::json!({"id": id, "ordem": ordem, "tipo": 1, "conteudo": texto})
}

fn imagem(id: i64, ordem: i32, identificador: &str, nome: &str) -> serde_json::Value {
    serde_json::json!({"id": id, "ordem": ordem, "tipo": 2, "conteudo": identificador, "nome": nome, "extensao": "bmp"})
}

/// Uma mensagem da direta no formato do `GET /mensagens`, no segundo `id` da hora.
fn mensagem(id: i64, remetente_id: i64, conteudos: Vec<serde_json::Value>) -> serde_json::Value {
    let nome = if remetente_id == EU { "Ana" } else { "Bruno" };
    serde_json::json!({
        "id": id,
        "remetente_id": remetente_id,
        "remetente": nome,
        "conversa_id": DIRETA,
        "inserida": format!("2026-11-14T14:{:02}:00.000Z", id),
        "recebida": true,
        "visualizada": true,
        "conteudos": conteudos,
    })
}

/// As imagens do teste, guardadas no armazenamento falso.
struct Imagens {
    /// A paisagem de 400×300 (a imagem sozinha do Bruno, a mensagem 2).
    paisagem: String,
    /// O retrato de 300×400 (a minha, com o texto, a mensagem 3).
    retrato: String,
    /// A da oculta (a mensagem 4): fora da galeria.
    oculta: String,
}

/// O servidor falso: a lista da *fixture*, os contatos, a direta 42 com as mensagens das imagens,
/// o download ([`DownloadsFalsos`]) e o envio ([`AnexosFalsos`], com o `PUT /anexo` parado: a
/// minha otimista fica).
struct Servidor {
    http: ServidorHttpFalso,
    downloads: DownloadsFalsos,
    imagens: Imagens,
}

impl Servidor {
    async fn subir(pasta: &Path) -> Self {
        let http = ServidorHttpFalso::subir().await;
        let downloads = DownloadsFalsos::novo(&http);
        let anexos = AnexosFalsos::novo(&http);
        let guardar = |nome: &str, bytes: Vec<u8>| {
            let (_, id) = arquivo(pasta, nome, &bytes);
            downloads.guardar(&id, bytes);
            id
        };
        let imagens = Imagens {
            paisagem: guardar("praia.bmp", paisagem(400, 300)),
            retrato: guardar("mata.bmp", retrato(300, 400)),
            oculta: guardar("oculta.bmp", retrato(120, 90)),
        };
        let mut oculta = mensagem(4, BRUNO, vec![imagem(9004, 1, &imagens.oculta, "oculta.bmp")]);
        oculta["excluida_em"] = serde_json::json!("2026-11-14T14:05:00.000Z");
        let mensagens = Arc::new(Mutex::new(vec![
            mensagem(1, BRUNO, vec![texto(9001, 1, "Oi, Ana! Olha a praia.")]),
            mensagem(2, BRUNO, vec![imagem(9002, 1, &imagens.paisagem, "praia.bmp")]),
            mensagem(
                3,
                EU,
                vec![
                    texto(9003, 1, "E a trilha na mata"),
                    imagem(9013, 2, &imagens.retrato, "mata.bmp"),
                ],
            ),
            oculta,
            mensagem(5, BRUNO, vec![imagem(9005, 1, INVALIDO, "estranha.bmp")]),
        ]));
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        http.despachar({
            let downloads = downloads.clone();
            move |r| {
                if r.metodo == "PUT" && r.caminho() == "/api/anexo" {
                    return anexos
                        .responder(r)
                        .map(|resposta| resposta.com_atraso(Duration::from_secs(60)));
                }
                if let Some(resposta) = downloads.responder(r).or_else(|| anexos.responder(r)) {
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
        Self {
            http,
            downloads,
            imagens,
        }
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

/// O núcleo com o banco em memória, o cache na `pasta`, o servidor e o socket falsos e a sessão
/// da Ana (7).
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

/// A janela principal aberta e o chat da direta, com as cinco mensagens.
fn abrir_o_chat(ui: &mut Ui, nucleo: &Nucleo) -> (ComponentId, FrmChatComponents) {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(esperar(ui, |ui| quantas(ui, &c) == 5), "as cinco mensagens");
    (principal, c)
}

fn quantas(ui: &Ui, c: &FrmChatComponents) -> usize {
    usize::try_from(c.lstMensagens.item_count(ui)).unwrap_or(0)
}

fn lugar(ui: &Ui, id: ComponentId) -> RectF {
    ui.absolute_rect(id).expect("o controle tem lugar")
}

fn parte(ui: &Ui, c: &FrmChatComponents, i: usize, modelo: ComponentId) -> Option<ComponentId> {
    VirtualList::part(ui, c.lstMensagens.id, i, modelo)
}

fn com_imagem(ui: &Ui, id: ComponentId) -> bool {
    ui.get::<ImageView>(id).is_some_and(|i| i.picture().is_some())
}

/// O item da mensagem `id` na lista do chat: as do teste estão na ordem dos ids, de 1 a 5 (a
/// otimista vem depois).
fn item_de(id: i64) -> usize {
    usize::try_from(id - 1).expect("o item")
}

/// As imagens embaixo do texto da minha bolha na linha `i`: as cópias da peça à mostra (o modelo
/// fica escondido), com o painel e a imagem de cada uma.
fn pecas(ui: &Ui, c: &FrmChatComponents, i: usize) -> Vec<(ComponentId, ComponentId)> {
    let (Some(lugar), Some(modelo)) = (
        parte(ui, c, i, c.lytAnexosPropria.id),
        parte(ui, c, i, c.lytPecaPropria.id),
    ) else {
        return Vec::new();
    };
    ui.children(lugar)
        .iter()
        .copied()
        .filter(|&copia| copia != modelo && Layout { id: copia }.visible(ui))
        .filter_map(|copia| {
            let painel = *ui.children(copia).first()?;
            let imagem = *ui.children(painel).first()?;
            Some((painel, imagem))
        })
        .collect()
}

/// O retrato embaixo do texto da minha (a mensagem 3), com a miniatura.
fn retrato_pronto(ui: &Ui, c: &FrmChatComponents, i: usize) -> bool {
    matches!(pecas(ui, c, i).as_slice(), [(_, imagem)] if com_imagem(ui, *imagem))
}

/// A bolha de imagem da mensagem do Bruno (a 2), com a miniatura.
fn bolha_da_paisagem(ui: &mut Ui, c: &FrmChatComponents) -> ComponentId {
    let i = item_de(2);
    assert!(
        esperar(ui, |ui| parte(ui, c, i, c.imgImagemOutro.id)
            .is_some_and(|img| com_imagem(ui, img))),
        "a miniatura da paisagem"
    );
    parte(ui, c, i, c.pnlImagemOutro.id).expect("a bolha de imagem")
}

fn mouse(posicao: PointF, click_count: u8) -> PointerEvent {
    PointerEvent {
        position: posicao,
        button: PointerButton::Primary,
        click_count,
        ..PointerEvent::default()
    }
}

fn clicar_em(ui: &mut Ui, janela: ComponentId, ponto: PointF) {
    ui.pointer_down(janela, mouse(ponto, 1));
    ui.pointer_up(janela, mouse(ponto, 1));
    ui.process_posted();
}

fn tecla(ui: &mut Ui, janela: ComponentId, key: Key, modifiers: Modifiers) {
    ui.key_down(
        janela,
        KeyEvent {
            key,
            modifiers,
            ..KeyEvent::default()
        },
    );
    ui.process_posted();
    ui.update_layout();
}

fn nada() -> Modifiers {
    Modifiers::default()
}

/// O Ctrl (com o Shift, se `shift`).
fn ctrl(shift: bool) -> Modifiers {
    Modifiers {
        ctrl: true,
        shift,
        ..Modifiers::default()
    }
}

/// O clique direito em `ponto` (abre o menu do controle embaixo dele).
fn clique_direito(ui: &mut Ui, janela: ComponentId, ponto: PointF) {
    let botao = PointerEvent {
        position: ponto,
        button: PointerButton::Secondary,
        click_count: 1,
        ..PointerEvent::default()
    };
    ui.pointer_down(janela, botao);
    ui.pointer_up(janela, botao);
    ui.process_posted();
    ui.update_layout();
}

/// Espera a `n`-ésima imagem copiada na área falsa e a devolve.
fn copiada(ui: &mut Ui, area: &AreaFalsa, n: usize) -> ImagemParaCopiar {
    assert!(
        esperar(ui, |_| area.copiadas().len() >= n),
        "a cópia {n} (há {})",
        area.copiadas().len()
    );
    area.copiadas().swap_remove(n - 1)
}

/// O pixel (`x`, `y`) da imagem copiada, em RGBA.
fn pixel(imagem: &ImagemParaCopiar, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * imagem.imagem.largura + x) * 4) as usize;
    imagem.imagem.rgba[i..i + 4].try_into().expect("4 bytes")
}

/// O PNG da cópia tem os mesmos pixels.
fn png_confere(imagem: &ImagemParaCopiar) -> bool {
    let png = image::load_from_memory_with_format(&imagem.png, image::ImageFormat::Png)
        .expect("o PNG da cópia")
        .to_rgba8();
    png.dimensions() == (imagem.imagem.largura, imagem.imagem.altura) && *png.as_raw() == imagem.imagem.rgba
}

/// Deixa a fila e as tarefas andarem um pouco (para conferir que nada mais chegou).
fn assentar(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < Duration::from_millis(300) {
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// O visualizador aberto, com a imagem à mostra carregada (a imagem cheia, não a miniatura).
fn aberto(ui: &mut Ui) -> FrmVisualizadorComponents {
    assert!(
        esperar(ui, |ui| visualizador::aberto(ui).is_some()),
        "o visualizador abre"
    );
    let v = visualizador::aberto(ui).expect("o visualizador");
    assert!(
        esperar(ui, |ui| v.imgFoto.visible(ui) && com_imagem(ui, v.imgFoto.id)),
        "a imagem no palco"
    );
    v
}

fn zoom(ui: &Ui, v: &FrmVisualizadorComponents) -> String {
    v.lblZoom.text(ui)
}

/// A miniatura da galeria que está marcada como a à mostra.
fn atual_na_galeria(ui: &Ui, v: &FrmVisualizadorComponents) -> Option<usize> {
    let lista = v.lstGaleria.id;
    let quantas = usize::try_from(v.lstGaleria.item_count(ui)).unwrap_or(0);
    (0..quantas).find(|&i| {
        VirtualList::part(ui, lista, i, v.pnlMolduraMiniatura.id)
            .is_some_and(|m| Panel { id: m }.style(ui) == PanelStyle::MiniaturaAtual)
    })
}

#[test]
fn a_imagem_sozinha_vira_a_bolha_de_imagem_com_a_hora_por_cima_e_a_com_texto_fica_embaixo_dele() {
    let rt = runtime();
    let pasta = tempfile::tempdir().expect("pasta");
    let servidor = rt.block_on(Servidor::subir(pasta.path()));
    let socket = SocketFalso::novo();
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (_, c) = abrir_o_chat(ui, &nucleo);

    // A paisagem do Bruno: a bolha de imagem, sem a bolha de texto, no tamanho da imagem.
    let i = item_de(2);
    let bolha = bolha_da_paisagem(ui, &c);
    assert!(Panel { id: bolha }.visible(ui));
    let texto_da_linha = parte(ui, &c, i, c.pnlBolhaOutro.id).expect("a bolha de texto");
    assert!(
        !Panel { id: texto_da_linha }.visible(ui),
        "a imagem sozinha não tem a bolha de texto"
    );
    let icone = parte(ui, &c, i, c.icoImagemOutro.id).expect("o ícone");
    assert!(!Icon { id: icone }.visible(ui), "com a imagem, o ícone some");
    let r = lugar(ui, bolha);
    let (largura, altura) = tamanho_na_bolha(Some((400, 300)), 10_000.0);
    assert!(
        (r.width - (largura + 4.0)).abs() < 1.0 && (r.height - (altura + 4.0)).abs() < 1.0,
        "a bolha no tamanho da imagem ({largura}×{altura} com a moldura): {r:?}"
    );
    // A hora por cima da imagem, embaixo à direita, numa pílula.
    let pilula = lugar(ui, parte(ui, &c, i, c.pnlHoraImagemOutro.id).expect("a pílula"));
    assert!(
        pilula.x > r.x + r.width / 2.0
            && pilula.y > r.y + r.height / 2.0
            && pilula.x + pilula.width <= r.x + r.width + 0.5
            && pilula.y + pilula.height <= r.y + r.height + 0.5,
        "a hora embaixo à direita, dentro da imagem: {pilula:?} em {r:?}"
    );
    let hora = Label {
        id: parte(ui, &c, i, c.lblHoraImagemOutro.id).expect("a hora"),
    }
    .text(ui);
    assert!(
        hora.len() == 5 && hora.as_bytes()[2] == b':',
        "a hora da mensagem: {hora:?}"
    );
    // A miniatura veio do servidor uma vez e ficou no cache.
    assert_eq!(servidor.downloads.entregues(&servidor.imagens.paisagem), 1);

    // A minha com texto: o texto na bolha e a imagem embaixo dele, na mesma bolha.
    let i = item_de(3);
    assert!(esperar(ui, |ui| retrato_pronto(ui, &c, i)), "a miniatura do retrato");
    let bolha = lugar(ui, parte(ui, &c, i, c.pnlBolhaPropria.id).expect("a minha bolha"));
    let md = parte(ui, &c, i, c.mdTextoPropria.id).expect("o texto");
    assert_eq!(Markdown { id: md }.text(ui), "E a trilha na mata");
    let texto = lugar(ui, md);
    let foto = lugar(ui, pecas(ui, &c, i)[0].0);
    assert!(
        foto.y >= texto.y + texto.height - 0.5,
        "a imagem embaixo do texto: {texto:?} {foto:?}"
    );
    assert!(
        foto.x >= bolha.x && foto.x + foto.width <= bolha.x + bolha.width + 0.5,
        "a imagem dentro da bolha: {foto:?} {bolha:?}"
    );
    let (largura, altura) = tamanho_na_bolha(Some((300, 400)), 10_000.0);
    assert!(
        (foto.width - largura).abs() < 1.0 && (foto.height - altura).abs() < 1.0,
        "o retrato no tamanho dele ({largura}×{altura}): {foto:?}"
    );

    // O identificador inválido: a imagem quebrada, sem pedido ao servidor.
    let i = item_de(5);
    assert!(
        esperar(ui, |ui| parte(ui, &c, i, c.icoImagemOutro.id).is_some_and(|ic| Icon {
            id: ic
        }
        .icon(ui)
            == "material:broken_image"
            && Icon { id: ic }.visible(ui))),
        "a imagem quebrada"
    );
    assert_eq!(servidor.pedidos_de(INVALIDO), 0, "o inválido não vira pedido");
    assert!(
        !parte(ui, &c, i, c.imgImagemOutro.id).is_some_and(|img| com_imagem(ui, img)),
        "nem imagem"
    );
}

#[test]
fn a_minha_otimista_mostra_o_arquivo_do_computador_sem_download() {
    let rt = runtime();
    let pasta = tempfile::tempdir().expect("pasta");
    let servidor = rt.block_on(Servidor::subir(pasta.path()));
    let socket = SocketFalso::novo();
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (janela, c) = abrir_o_chat(ui, &nucleo);

    // A imagem sai do computador (o `PUT /anexo` fica parado: a otimista fica).
    let (caminho, identificador) = arquivo(pasta.path(), "nova.bmp", &paisagem(320, 200));
    let anexo = AnexoLocal::descrever(&caminho, false).expect("descreve");
    let envio = nucleo.envio().expect("com o banco, a fila").clone();
    rt.block_on(envio.enviar_com_anexos(DIRETA, "", vec![anexo]))
        .expect("na fila");
    assert!(esperar(ui, |ui| quantas(ui, &c) == 6), "a otimista na lista");
    let i = 5;
    assert!(
        esperar(ui, |ui| parte(ui, &c, i, c.imgImagemPropria.id)
            .is_some_and(|img| com_imagem(ui, img))),
        "a miniatura do arquivo do computador"
    );
    let bolha = lugar(ui, parte(ui, &c, i, c.pnlImagemPropria.id).expect("a bolha de imagem"));
    let (largura, altura) = tamanho_na_bolha(Some((320, 200)), 10_000.0);
    assert!(
        (bolha.width - (largura + 4.0)).abs() < 1.0 && (bolha.height - (altura + 4.0)).abs() < 1.0,
        "no tamanho do arquivo: {bolha:?}"
    );
    assert_eq!(servidor.pedidos_de(&identificador), 0, "nada de download da otimista");

    // O "Copiar imagem" da otimista copia o arquivo do computador, também sem download.
    let area = Arc::new(AreaFalsa::default());
    colar::usar_a_area(ui, area.clone());
    assert!(ui.click(parte(ui, &c, i, c.pnlImagemPropria.id).expect("a bolha de imagem")));
    let v = aberto(ui);
    assert!(v.btnCopiar.enabled(ui));
    tecla(ui, janela, Key::Char('c'), ctrl(false));
    let copiada = copiada(ui, &area, 1);
    assert_eq!((copiada.imagem.largura, copiada.imagem.altura), (320, 200));
    assert_eq!(
        copiada.original,
        std::fs::read(&caminho).expect("o arquivo"),
        "o arquivo como está"
    );
    assert!(png_confere(&copiada));
    assert_eq!(servidor.pedidos_de(&identificador), 0, "nada de download para copiar");
}

#[test]
fn o_visualizador_abre_na_imagem_com_a_galeria_sem_as_ocultas_e_as_teclas_e_o_mouse() {
    let rt = runtime();
    let pasta = tempfile::tempdir().expect("pasta");
    let servidor = rt.block_on(Servidor::subir(pasta.path()));
    let socket = SocketFalso::novo();
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (janela, c) = abrir_o_chat(ui, &nucleo);
    let bolha = bolha_da_paisagem(ui, &c);

    // O clique na imagem abre o visualizador nela, com a galeria da conversa sem a oculta: a
    // paisagem, o retrato e a quebrada.
    assert!(ui.click(bolha));
    let v = aberto(ui);
    assert_eq!(v.lstGaleria.item_count(ui), 3, "sem a oculta");
    assert_eq!(
        servidor.pedidos_de(&servidor.imagens.oculta),
        0,
        "a oculta nem é pedida"
    );
    assert!(
        esperar(ui, |ui| atual_na_galeria(ui, &v) == Some(0)),
        "a paisagem marcada"
    );
    assert_eq!(zoom(ui, &v), "100%");
    assert!(!Layout { id: v.lytLegenda.id }.visible(ui), "sem texto, sem legenda");
    // A imagem cheia veio do cache: o servidor não entregou de novo.
    assert_eq!(servidor.downloads.entregues(&servidor.imagens.paisagem), 1);
    assert_eq!(ui.focused(janela), Some(v.lytPalco.id), "o foco no palco");
    let foto = lugar(ui, v.imgFoto.id);
    assert!(
        (foto.width - 400.0).abs() < 1.0 && (foto.height - 300.0).abs() < 1.0,
        "a imagem no tamanho dela (cabe no palco): {foto:?}"
    );

    // O zoom: + e = aproximam, − afasta, como os botões; o duplo clique volta a 100%.
    tecla(ui, janela, Key::Char('+'), nada());
    assert_eq!(zoom(ui, &v), "120%");
    tecla(ui, janela, Key::Char('='), nada());
    assert_eq!(zoom(ui, &v), "140%");
    tecla(ui, janela, Key::Char('-'), nada());
    assert_eq!(zoom(ui, &v), "120%");
    assert!(ui.click(v.btnAproximar.id));
    assert_eq!(zoom(ui, &v), "140%");
    assert!(ui.click(v.btnAfastar.id));
    ui.process_posted();
    ui.update_layout();
    assert_eq!(zoom(ui, &v), "120%");
    let foto = lugar(ui, v.imgFoto.id);
    assert!((foto.width - 480.0).abs() < 1.0, "a imagem acompanha o zoom: {foto:?}");
    // Com zoom, arrastar move a imagem (e não fecha).
    let meio = PointF::new(foto.x + foto.width / 2.0, foto.y + foto.height / 2.0);
    ui.pointer_down(janela, mouse(meio, 1));
    ui.pointer_move(janela, mouse(PointF::new(meio.x + 50.0, meio.y + 30.0), 0));
    ui.pointer_up(janela, mouse(PointF::new(meio.x + 50.0, meio.y + 30.0), 0));
    ui.process_posted();
    ui.update_layout();
    let arrastada = lugar(ui, v.imgFoto.id);
    assert!(
        (arrastada.x - foto.x - 50.0).abs() < 1.0 && (arrastada.y - foto.y - 30.0).abs() < 1.0,
        "a imagem foi junto: {foto:?} → {arrastada:?}"
    );
    assert!(visualizador::aberto(ui).is_some(), "o arrasto não fecha");
    let centro = PointF::new(
        arrastada.x + arrastada.width / 2.0,
        arrastada.y + arrastada.height / 2.0,
    );
    ui.pointer_down(janela, mouse(centro, 1));
    ui.pointer_up(janela, mouse(centro, 1));
    ui.pointer_down(janela, mouse(centro, 2));
    ui.pointer_up(janela, mouse(centro, 2));
    ui.process_posted();
    ui.update_layout();
    assert_eq!(zoom(ui, &v), "100%", "o duplo clique volta a 100%");
    assert!(visualizador::aberto(ui).is_some(), "o clique na imagem não fecha");
    let foto = lugar(ui, v.imgFoto.id);

    // A roda: o zoom no ponto do ponteiro (o ponto da imagem embaixo dele fica parado).
    let ponto = PointF::new(foto.x + foto.width * 0.25, foto.y + foto.height * 0.25);
    ui.wheel(
        janela,
        WheelEvent {
            position: ponto,
            delta: PointF::new(0.0, 100.0),
            lines: true,
            ..Default::default()
        },
    );
    ui.process_posted();
    ui.update_layout();
    assert_eq!(zoom(ui, &v), "120%", "a roda para cima aproxima");
    let depois = lugar(ui, v.imgFoto.id);
    let antes_rel = ((ponto.x - foto.x) / foto.width, (ponto.y - foto.y) / foto.height);
    let depois_rel = (
        (ponto.x - depois.x) / depois.width,
        (ponto.y - depois.y) / depois.height,
    );
    assert!(
        (antes_rel.0 - depois_rel.0).abs() < 0.005 && (antes_rel.1 - depois_rel.1).abs() < 0.005,
        "o ponto sob o ponteiro fica: {antes_rel:?} → {depois_rel:?}"
    );
    ui.wheel(
        janela,
        WheelEvent {
            position: ponto,
            delta: PointF::new(0.0, -100.0),
            lines: true,
            ..Default::default()
        },
    );
    ui.process_posted();
    assert_eq!(zoom(ui, &v), "100%", "a roda para baixo afasta");

    // → e ←: a próxima e a anterior; param nas pontas. Trocar de imagem volta o zoom a 100%.
    tecla(ui, janela, Key::Char('+'), nada());
    tecla(ui, janela, Key::Right, nada());
    assert!(esperar(ui, |ui| atual_na_galeria(ui, &v) == Some(1)), "o retrato");
    assert_eq!(zoom(ui, &v), "100%");
    assert!(
        Layout { id: v.lytLegenda.id }.visible(ui),
        "o texto da mensagem é a legenda"
    );
    assert_eq!(v.lblLegenda.text(ui), "E a trilha na mata");
    assert!(
        esperar(ui, |ui| com_imagem(ui, v.imgFoto.id)
            && (lugar(ui, v.imgFoto.id).height - 400.0).abs() < 1.0),
        "o retrato no palco: {:?}",
        lugar(ui, v.imgFoto.id)
    );
    tecla(ui, janela, Key::Right, nada());
    assert!(esperar(ui, |ui| atual_na_galeria(ui, &v) == Some(2)), "a quebrada");
    assert!(
        esperar(ui, |ui| v.lblCarregando.text(ui)
            == "Não foi possível carregar a imagem"),
        "a que não abre avisa: {:?}",
        v.lblCarregando.text(ui)
    );
    assert!(!v.imgFoto.visible(ui));
    tecla(ui, janela, Key::Right, nada());
    assert_eq!(atual_na_galeria(ui, &v), Some(2), "a última fica");
    tecla(ui, janela, Key::Left, nada());
    tecla(ui, janela, Key::Left, nada());
    tecla(ui, janela, Key::Left, nada());
    assert!(esperar(ui, |ui| atual_na_galeria(ui, &v) == Some(0)), "a primeira fica");

    // O clique numa miniatura vai até ela.
    let miniatura = VirtualList::part(ui, v.lstGaleria.id, 1, v.pnlMiniatura.id).expect("a miniatura");
    assert!(ui.click(miniatura));
    assert!(
        esperar(ui, |ui| atual_na_galeria(ui, &v) == Some(1)),
        "o clique na miniatura"
    );

    // O Ctrl+C (sem a área, aqui: o copiar tem o teste dele) não fecha o visualizador nem vai ao
    // "Copiar" do campo; as letras não vão para o campo do chat, por baixo.
    tecla(ui, janela, Key::Char('c'), ctrl(false));
    assert!(visualizador::aberto(ui).is_some());
    tecla(ui, janela, Key::Char('a'), nada());
    ui.text_input(janela, "a");
    ui.process_posted();
    assert_eq!(ui.focused(janela), Some(v.lytPalco.id), "a letra não leva ao campo");
    assert_eq!(c.memMensagem.text(ui), "", "nem escreve nele");

    // O Esc fecha, e o foco volta ao campo.
    tecla(ui, janela, Key::Escape, nada());
    assert!(esperar(ui, |ui| visualizador::aberto(ui).is_none()), "o Esc fecha");
    assert!(!ui.contains(v.form.id));
    assert_eq!(ui.focused(janela), Some(c.memMensagem.id));

    // O clique no fundo (fora da imagem) também fecha.
    let bolha = bolha_da_paisagem(ui, &c);
    assert!(ui.click(bolha));
    let v = aberto(ui);
    let palco = lugar(ui, v.lytPalco.id);
    clicar_em(ui, janela, PointF::new(palco.x + 8.0, palco.y + 8.0));
    assert!(
        esperar(ui, |ui| visualizador::aberto(ui).is_none()),
        "o clique no fundo fecha"
    );
}

#[test]
fn copiar_imagem_pelo_ctrl_c_pelo_botao_e_pelo_menu_poe_a_imagem_inteira_na_area() {
    let rt = runtime();
    let pasta = tempfile::tempdir().expect("pasta");
    let servidor = rt.block_on(Servidor::subir(pasta.path()));
    let socket = SocketFalso::novo();
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    // A área falsa: nada vai para a área de transferência do Windows.
    let area = Arc::new(AreaFalsa::default());
    colar::usar_a_area(ui, area.clone());
    let (janela, c) = abrir_o_chat(ui, &nucleo);
    let bolha = bolha_da_paisagem(ui, &c);
    assert!(ui.click(bolha));
    let v = aberto(ui);
    assert!(v.btnCopiar.enabled(ui), "a imagem que abriu pode ser copiada");
    assert_eq!(v.btnCopiar.hint(ui), "Copiar imagem (Ctrl+C)");

    // O Ctrl+C: a paisagem inteira (400 × 300, não a do palco nem a miniatura), de cima para
    // baixo, com o PNG dos mesmos pixels e o BMP como veio (o HTML do web leva o original).
    tecla(ui, janela, Key::Char('c'), ctrl(false));
    let primeira = copiada(ui, &area, 1);
    assert_eq!((primeira.imagem.largura, primeira.imagem.altura), (400, 300));
    assert_eq!(primeira.mime, "image/bmp");
    assert_eq!(primeira.original, paisagem(400, 300));
    assert_eq!(pixel(&primeira, 0, 0), [120, 170, 240, 255], "o céu em cima");
    assert_eq!(pixel(&primeira, 0, 299), [20, 90, 150, 255], "o mar embaixo");
    assert!(png_confere(&primeira));
    assert_eq!(
        servidor.downloads.entregues(&servidor.imagens.paisagem),
        1,
        "a cópia sai do cache"
    );
    assert!(visualizador::aberto(ui).is_some(), "copiar não fecha");
    assert_eq!(c.memMensagem.text(ui), "", "nem vai ao campo");
    // O Ctrl+Shift+C não é o copiar (o `key === 'c'` do web).
    tecla(ui, janela, Key::Char('C'), ctrl(true));

    // O botão dos controles.
    assert!(ui.click(v.btnCopiar.id));
    assert_eq!(copiada(ui, &area, 2), primeira);

    // O menu do clique direito no palco (no fundo também: o clique direito não fecha).
    let palco = lugar(ui, v.lytPalco.id);
    clique_direito(ui, janela, PointF::new(palco.x + 8.0, palco.y + 8.0));
    assert!(visualizador::aberto(ui).is_some(), "o clique direito não fecha");
    assert!(v.mniCopiarImagem.enabled(ui), "o item habilitado");
    assert_eq!(v.mniCopiarImagem.text(ui), "Copiar imagem");
    tecla(ui, janela, Key::Down, nada());
    tecla(ui, janela, Key::Enter, nada());
    assert_eq!(copiada(ui, &area, 3), primeira);
    assert!(visualizador::aberto(ui).is_some());
    // O menu fechado devolve o foco ao palco (o contorno da IR-66): as teclas continuam.
    assert_eq!(ui.focused(janela), Some(v.lytPalco.id), "o foco de volta ao palco");

    // O retrato (→): o Ctrl+C copia a imagem à mostra.
    tecla(ui, janela, Key::Right, nada());
    assert!(esperar(ui, |ui| atual_na_galeria(ui, &v) == Some(1)), "o retrato");
    tecla(ui, janela, Key::Char('c'), ctrl(false));
    let retrato_copiado = copiada(ui, &area, 4);
    assert_eq!(
        (retrato_copiado.imagem.largura, retrato_copiado.imagem.altura),
        (300, 400)
    );
    assert_eq!(retrato_copiado.original, retrato(300, 400));
    // A área presa por outro programa: nada copiado, sem aviso (como o web), e o visualizador fica.
    area.recusar_copias(Some("a área de transferência está com outro programa"));
    tecla(ui, janela, Key::Char('c'), ctrl(false));
    assentar(ui);
    area.recusar_copias(None);
    assert!(visualizador::aberto(ui).is_some());

    // A quebrada (o identificador inválido): o botão e o item desabilitados, e o Ctrl+C não copia.
    tecla(ui, janela, Key::Right, nada());
    assert!(esperar(ui, |ui| atual_na_galeria(ui, &v) == Some(2)), "a quebrada");
    assert!(
        esperar(ui, |ui| v.lblCarregando.text(ui)
            == "Não foi possível carregar a imagem"),
        "a quebrada não abre"
    );
    assert!(!v.btnCopiar.enabled(ui), "a quebrada não copia");
    tecla(ui, janela, Key::Char('c'), ctrl(false));
    clique_direito(ui, janela, PointF::new(palco.x + 8.0, palco.y + 8.0));
    assert!(!v.mniCopiarImagem.enabled(ui), "nem pelo menu");
    tecla(ui, janela, Key::Escape, nada());
    assentar(ui);
    assert_eq!(
        area.copiadas().len(),
        4,
        "o Ctrl+Shift+C, a área presa e a quebrada não copiaram"
    );
    assert!(visualizador::aberto(ui).is_some(), "o Esc fechou só o menu");
    assert_eq!(ui.focused(janela), Some(v.lytPalco.id), "e o foco voltou ao palco");
}

#[test]
fn fechar_pelo_botao_e_abrir_na_imagem_da_bolha_com_texto() {
    let rt = runtime();
    let pasta = tempfile::tempdir().expect("pasta");
    let servidor = rt.block_on(Servidor::subir(pasta.path()));
    let socket = SocketFalso::novo();
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (_, c) = abrir_o_chat(ui, &nucleo);
    let i = item_de(3);
    assert!(esperar(ui, |ui| retrato_pronto(ui, &c, i)), "a miniatura do retrato");
    let foto = pecas(ui, &c, i)[0].0;
    assert!(ui.click(foto));
    let v = aberto(ui);
    assert!(esperar(ui, |ui| atual_na_galeria(ui, &v) == Some(1)), "abre no retrato");
    assert_eq!(v.lblLegenda.text(ui), "E a trilha na mata");
    assert!(ui.click(v.btnFechar.id));
    assert!(esperar(ui, |ui| visualizador::aberto(ui).is_none()), "o Fechar fecha");
}

/// Um GIF animado de `lado` × `lado`, com um quadro de cada cor e a espera dele (ms).
fn gif_animado(lado: u32, quadros: &[([u8; 4], u32)]) -> Vec<u8> {
    use image::codecs::gif::{GifEncoder, Repeat};
    use image::{Delay, Frame, Rgba, RgbaImage};
    let mut bytes = Vec::new();
    {
        let mut codificador = GifEncoder::new(&mut bytes);
        codificador.set_repeat(Repeat::Infinite).expect("repete");
        for &(cor, espera) in quadros {
            let quadro = Frame::from_parts(
                RgbaImage::from_pixel(lado, lado, Rgba(cor)),
                0,
                0,
                Delay::from_numer_denom_ms(espera, 1),
            );
            codificador.encode_frame(quadro).expect("o quadro");
        }
    }
    bytes
}

/// O id da imagem no palco (cada quadro do GIF é uma imagem).
fn no_palco(ui: &Ui, v: &FrmVisualizadorComponents) -> Option<u64> {
    ui.get::<ImageView>(v.imgFoto.id)
        .and_then(|i| i.picture().map(aylis::core::Image::id))
}

/// O palco já mostra um quadro do GIF (os pixels prontos, e não o arquivo parado).
fn com_os_quadros(ui: &Ui, v: &FrmVisualizadorComponents) -> bool {
    ui.get::<ImageView>(v.imgFoto.id)
        .and_then(|i| i.picture().cloned())
        .is_some_and(|p| matches!(p.source(), aylis::core::ImageSource::Rgba { .. }))
}

/// IR-11 e IR-12 (ANX-04): o GIF animado troca de quadro com o tempo, com a espera de cada um, e
/// volta ao primeiro; a pinça (o gesto e o Ctrl+roda do touchpad) muda o zoom da imagem, e não o do
/// app, que volta a ter as teclas e a roda dele ao fechar.
#[test]
fn o_gif_anima_no_visualizador_e_a_pinca_muda_o_zoom_da_imagem() {
    use aylis::core::{GestureEvent, GesturePhase};
    use conversa::telas::chat::midia::{ImagemDaConversa, OrigemDoAnexo};

    let rt = runtime();
    let pasta = tempfile::tempdir().expect("pasta");
    let servidor = rt.block_on(Servidor::subir(pasta.path()));
    let socket = SocketFalso::novo();
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (janela, _c) = abrir_o_chat(ui, &nucleo);
    let teclas_antes = ui.zoom_keys();
    let zoom_do_app = ui.zoom();
    let caminho = pasta.path().join("pisca.gif");
    let bytes = gif_animado(
        120,
        &[
            ([220, 40, 40, 255], 200),
            ([40, 40, 220, 255], 0),
            ([40, 200, 40, 255], 500),
        ],
    );
    std::fs::write(&caminho, bytes).expect("o GIF");
    visualizador::abrir(
        ui,
        vec![ImagemDaConversa {
            mensagem_id: 99,
            ordem: 1,
            origem: Some(OrigemDoAnexo::Local(caminho)),
            nome: "pisca.gif".into(),
            legenda: String::new(),
        }],
        0,
    )
    .expect("o visualizador abre");
    let v = aberto(ui);
    assert!(!ui.zoom_keys(), "o Ctrl+roda é do visualizador");

    assert!(esperar(ui, |ui| com_os_quadros(ui, &v)), "os quadros do GIF chegam");
    // O GIF: o primeiro quadro fica 200 ms, o segundo (0 ms) 100 ms, o terceiro 500 ms, e volta.
    let primeiro = no_palco(ui, &v).expect("o primeiro quadro");
    ui.advance(0.15);
    assert_eq!(no_palco(ui, &v), Some(primeiro), "ainda o primeiro");
    ui.advance(0.06);
    let segundo = no_palco(ui, &v).expect("o segundo");
    assert_ne!(segundo, primeiro, "trocou de quadro com o tempo");
    ui.advance(0.11);
    let terceiro = no_palco(ui, &v).expect("o terceiro");
    assert!(terceiro != segundo && terceiro != primeiro);
    ui.advance(0.3);
    assert_eq!(no_palco(ui, &v), Some(terceiro), "o terceiro fica 500 ms");
    ui.advance(0.21);
    assert_eq!(
        no_palco(ui, &v),
        Some(primeiro),
        "do último, o primeiro (a mesma imagem)"
    );
    let foto = lugar(ui, v.imgFoto.id);
    assert!(
        (foto.width - 120.0).abs() < 1.0 && (foto.height - 120.0).abs() < 1.0,
        "no tamanho do GIF: {foto:?}"
    );

    // A pinça (a tela de toque, o touchpad do macOS): o gesto de 1,5× dá 150%, com o ponto
    // entre os dedos parado.
    let ponto = PointF::new(foto.x + foto.width * 0.25, foto.y + foto.height * 0.25);
    for (phase, escala) in [
        (GesturePhase::Begin, 1.0),
        (GesturePhase::Update, 1.5),
        (GesturePhase::End, 1.0),
    ] {
        ui.gesture(
            janela,
            GestureEvent {
                phase,
                center: ponto,
                scale: if phase == GesturePhase::End { 1.5 } else { escala },
                delta_scale: escala,
                ..Default::default()
            },
        );
        ui.process_posted();
    }
    ui.update_layout();
    assert_eq!(zoom(ui, &v), "150%", "a pinça amplia a imagem");
    let depois = lugar(ui, v.imgFoto.id);
    let relativo = |r: RectF| ((ponto.x - r.x) / r.width, (ponto.y - r.y) / r.height);
    let (antes_rel, depois_rel) = (relativo(foto), relativo(depois));
    assert!(
        (antes_rel.0 - depois_rel.0).abs() < 0.005 && (antes_rel.1 - depois_rel.1).abs() < 0.005,
        "o ponto entre os dedos fica: {antes_rel:?} → {depois_rel:?}"
    );

    // O Ctrl+roda (a pinça do touchpad do Windows chega assim): meio dente, a raiz de 1,2.
    let passo = ui.scroll_options().wheel_step;
    ui.wheel(
        janela,
        WheelEvent {
            position: ponto,
            delta: PointF::new(0.0, passo / 2.0),
            modifiers: ctrl(false),
            lines: true,
            ..Default::default()
        },
    );
    ui.process_posted();
    ui.update_layout();
    assert_eq!(zoom(ui, &v), "164%", "150% × √1,2");
    ui.wheel(
        janela,
        WheelEvent {
            position: ponto,
            delta: PointF::new(0.0, -passo / 2.0),
            modifiers: ctrl(false),
            lines: true,
            ..Default::default()
        },
    );
    ui.process_posted();
    assert_eq!(zoom(ui, &v), "150%", "e de volta");
    assert_eq!(ui.zoom(), zoom_do_app, "o zoom do app não mudou");

    // O Ctrl+= e o Ctrl+0 continuam sendo do app.
    tecla(ui, janela, Key::Char('='), ctrl(false));
    assert!((ui.zoom() - (zoom_do_app + 0.1)).abs() < 0.001, "o Ctrl+= no app");
    tecla(ui, janela, Key::Char('0'), ctrl(false));
    assert_eq!(ui.zoom(), 1.0, "o Ctrl+0 volta a 100%");
    assert_eq!(zoom(ui, &v), "150%", "a imagem não mudou");

    // Fechado, o relógio para e as teclas do zoom do app voltam.
    tecla(ui, janela, Key::Escape, nada());
    assert!(esperar(ui, |ui| visualizador::aberto(ui).is_none()), "o Esc fecha");
    assert_eq!(ui.zoom_keys(), teclas_antes);
    ui.advance(1.0);
    ui.process_posted();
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
        std::thread::sleep(Duration::from_millis(5));
    }
    let _ = h.render_png();
    h.advance(1.0);
    let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
    std::fs::write(fotos.join(nome), png).expect("a foto gravada");
}

/// As fotos das imagens no chat (a bolha de imagem, a imagem embaixo do texto e a quebrada) e do
/// visualizador (na imagem com legenda e na sem), desenhadas pelo renderizador da janela, fora da
/// tela, com os servidores falsos (para a comparação visual, 👤). Não roda com os outros testes:
/// `cargo test -p conversa --test imagens_no_chat fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_das_imagens() {
    let rt = runtime();
    let pasta = tempfile::tempdir().expect("pasta");
    let servidor = rt.block_on(Servidor::subir(pasta.path()));
    let socket = SocketFalso::novo();
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    let (janela, c) = abrir_o_chat(&mut h.ui, &nucleo);
    let bolha = bolha_da_paisagem(&mut h.ui, &c);
    let i = item_de(3);
    assert!(esperar(&mut h.ui, |ui| retrato_pronto(ui, &c, i)));
    // A paisagem inteira à mostra, no alto.
    VirtualList::scroll_to_item(&mut h.ui, c.lstMensagens.id, item_de(2), ScrollAlign::Start, 0.0);
    fotografar(&mut h, "imagens-no-chat.png");
    assert!(h.ui.click(bolha));
    let v = aberto(&mut h.ui);
    fotografar(&mut h, "visualizador.png");
    // O menu do clique direito, em cima da imagem (o "Copiar imagem" com o atalho).
    let foto = lugar(&h.ui, v.imgFoto.id);
    clique_direito(&mut h.ui, janela, PointF::new(foto.x + 40.0, foto.y + 40.0));
    fotografar(&mut h, "visualizador-menu-copiar.png");
    tecla(&mut h.ui, janela, Key::Escape, nada());
    tecla(&mut h.ui, janela, Key::Right, nada());
    assert!(esperar(&mut h.ui, |ui| atual_na_galeria(ui, &v) == Some(1)
        && (lugar(ui, v.imgFoto.id).height - 400.0).abs() < 1.0));
    fotografar(&mut h, "visualizador-com-legenda.png");
}
