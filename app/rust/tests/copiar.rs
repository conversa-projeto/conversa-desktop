//! Teste da 7.10 (`TODO.md`, FC-507, ENV-19; W `MessageBubble.vue` `copiarMensagem` e
//! `MensagemAcoes.vue`; K `ChatViewModel.copiar` e `AcoesMensagem.kt`; doc 03 §7.4): o "Copiar" do
//! menu da mensagem, sem janela de verdade, com o banco em memória e o servidor, os downloads e o
//! socket falsos, e as duas áreas de transferência falsas (a do Aylis, do texto, e a
//! `AreaFalsa`, da imagem): nada toca a área do Windows.
//! - o item fica no menu, depois do "Encaminhar", na mensagem com texto ou imagem;
//! - o que se copia depende de onde foi o clique: no texto, os textos como vieram; na imagem da
//!   bolha ou da citação, aquela imagem (o PNG, os pixels e o arquivo); no botão de ações, a
//!   primeira imagem e, sem ela, os textos;
//! - com uma parte do texto selecionada, só ela (a seleção do `Markdown`, IR-03), com o espaço
//!   fixo do recuo de volta a espaço comum;
//! - a área presa por outro programa não avisa nada (como o web).

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::controls::{Popover, VirtualList};
use aylis::core::platform::ClipboardService;
use aylis::core::{ComponentId, Key, KeyEvent, Modifiers, PointF, PointerButton, PointerEvent, RectF, Ui};
use aylis::prelude::Markdown;
use conversa::componentes::dialogos;
use conversa::generated::FrmChatComponents;
use conversa::telas::chat::colar;
use conversa::telas::chat::gravacao::{ConfigDaGravacao, usar_na_gravacao};
use conversa::telas::chat::ligacao as chat;
use conversa_banco::Banco;
use conversa_dados::{COTA_PADRAO, CacheDeAnexos, ConfigDoEnvio, ConfigDoNucleo, Nucleo, resumir};
use conversa_midia::MicrofoneFalso;
use conversa_modelo::permissoes::codigo;
use conversa_modelo::sistema::ImagemParaCopiar;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{
    AreaFalsa, DownloadsFalsos, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia,
};
use serde_json::{Value, json};

const PRAZO: Duration = Duration::from_secs(10);
/// O tempo em que nada deve acontecer (a tela já teve as voltas dela).
const QUIETO: Duration = Duration::from_millis(300);
const SENHA: &str = "senha-do-teste-do-copiar";
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;

/// As linhas do chat: o texto do Bruno (com o recuo e a linha vazia), a foto dele com a legenda,
/// o arquivo sozinho e a minha resposta à foto (a foto na citação).
const TEXTO: usize = 0;
const FOTO: usize = 1;
const ARQUIVO: usize = 2;
const RESPOSTA: usize = 3;

/// O texto da linha [`TEXTO`], como veio do servidor.
const O_TEXTO: &str = "Bom dia, Ana!\n\tPauta: orçamento\n\nAté já";
/// Um identificador de arquivo válido (o arquivo nunca baixa no teste).
const RELATORIO: &str = "abababababababababababababababababababababababababababababababab";

/// As permissões de uso, todas ligadas.
const TODAS: [&str; 8] = [
    codigo::REAGIR,
    codigo::RESPONDER,
    codigo::ENCAMINHAR,
    codigo::OCULTAR,
    codigo::IMAGEM,
    codigo::ARQUIVO,
    codigo::AUDIO,
    codigo::VIDEO,
];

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

/// A área de transferência do Aylis nos testes (a do texto): guarda o que foi copiado.
#[derive(Clone, Default)]
struct AreaDoAylis(Rc<RefCell<Option<String>>>);

impl AreaDoAylis {
    fn texto(&self) -> Option<String> {
        self.0.borrow().clone()
    }
}

impl ClipboardService for AreaDoAylis {
    fn get_text(&mut self) -> Option<String> {
        self.0.borrow().clone()
    }

    fn set_text(&mut self, text: &str) {
        *self.0.borrow_mut() = Some(text.to_owned());
    }
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime")
}

/// Uma paisagem de `largura` × `altura` em BMP de 24 bits (o céu em cima e o mar embaixo).
fn paisagem(largura: u32, altura: u32) -> Vec<u8> {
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
        for _ in 0..largura {
            let [r, g, bl] = if y * 100 / altura > 62 {
                [20, 90, 150]
            } else {
                [120, 170, 240]
            };
            b.extend_from_slice(&[bl, g, r]);
        }
        while b.len() - inicio < linha as usize {
            b.push(0);
        }
    }
    b
}

/// As mensagens da direta, no formato do `GET /mensagens` (veja [`TEXTO`] e as outras linhas).
fn mensagens_da_direta(foto: &str) -> Value {
    let da_foto = json!({
        "id": 401, "remetente_id": BRUNO, "remetente": "Bruno", "conversa_id": DIRETA,
        "inserida": "2026-11-15T13:41:00.000Z", "recebida": true, "visualizada": true,
        "conteudos": [
            {"id": 9411, "ordem": 9, "tipo": 1, "conteudo": "A planta da sala nova"},
            {"id": 9410, "ordem": 4, "tipo": 2, "conteudo": foto, "nome": "planta.bmp", "extensao": "bmp"},
        ],
    });
    json!([
        {
            "id": 400, "remetente_id": BRUNO, "remetente": "Bruno", "conversa_id": DIRETA,
            "inserida": "2026-11-15T13:40:00.000Z", "recebida": true, "visualizada": true,
            "conteudos": [{"id": 9400, "ordem": 1, "tipo": 1, "conteudo": O_TEXTO}],
        },
        da_foto,
        {
            "id": 402, "remetente_id": BRUNO, "remetente": "Bruno", "conversa_id": DIRETA,
            "inserida": "2026-11-15T13:42:00.000Z", "recebida": true, "visualizada": true,
            "conteudos": [
                {"id": 9420, "ordem": 1, "tipo": 3, "conteudo": RELATORIO, "nome": "relatorio.pdf", "extensao": "pdf"},
            ],
        },
        {
            "id": 403, "remetente_id": EU, "remetente": "Ana", "conversa_id": DIRETA,
            "inserida": "2026-11-15T13:43:00.000Z", "recebida": true, "visualizada": true,
            "conteudos": [{"id": 9430, "ordem": 1, "tipo": 1, "conteudo": "Linda!"}],
            "mensagem_referencia": {
                "tipo": 1,
                "mensagem": {
                    "id": 401, "conversa_id": DIRETA, "remetente": "Bruno",
                    "inserida": "2026-11-15T13:41:00.000Z", "excluida_em": null,
                    "conteudos": da_foto["conteudos"], "mensagem_referencia": null,
                },
            },
        },
    ])
}

/// O servidor falso: a lista da *fixture*, os contatos, as permissões de uso, as mensagens da
/// direta e o download da foto.
struct Servidor {
    http: ServidorHttpFalso,
}

impl Servidor {
    async fn subir(pasta: &Path) -> Self {
        let http = ServidorHttpFalso::subir().await;
        let downloads = DownloadsFalsos::novo(&http);
        let bytes = paisagem(480, 300);
        let caminho = pasta.join("planta.bmp");
        std::fs::write(&caminho, &bytes).expect("o arquivo do teste");
        let foto = resumir(&caminho).expect("o resumo").0;
        downloads.guardar(&foto, bytes);
        let listas: Arc<Mutex<HashMap<i64, Value>>> =
            Arc::new(Mutex::new(HashMap::from([(DIRETA, mensagens_da_direta(&foto))])));
        let conversas = fixtures::ler("conversas-casos.json");
        let permissoes = serde_json::to_string(&TODAS).expect("as permissões");
        http.despachar(move |r| {
            if let Some(resposta) = downloads.responder(r) {
                return Some(resposta);
            }
            match (r.metodo.as_str(), r.caminho()) {
                ("GET", "/api/mensagens") => {
                    let conversa: i64 = r.parametro("conversa")?.parse().ok()?;
                    let listas = listas.lock().unwrap_or_else(PoisonError::into_inner);
                    let lista = listas.get(&conversa).cloned().unwrap_or_else(|| json!([]));
                    Some(RespostaFalsa::json(200, &lista.to_string()))
                }
                ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &conversas)),
                ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(
                    200,
                    r#"[{"id":7,"nome":"Ana Souza","login":"ana.souza"},{"id":8,"nome":"Bruno Lima","login":"bruno"}]"#,
                )),
                ("GET", "/api/usuario/permissoes") => Some(RespostaFalsa::json(200, &permissoes)),
                ("POST", "/api/conversa/gravando" | "/api/conversa/digitando") => Some(RespostaFalsa::json(200, "{}")),
                _ => sincronizacao_vazia(r),
            }
        });
        Self { http }
    }
}

/// O núcleo com o banco em memória, o cache na `pasta`, o servidor e o socket falsos e a sessão da
/// Ana (7), com a lista e as permissões já chegadas.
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
            ler_as_permissoes: true,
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
    while !(nucleo.conversas().atuais().iter().any(|c| c.id == DIRETA)
        && nucleo.permissoes().de_uso().atual().carregou())
    {
        assert!(inicio.elapsed() < PRAZO, "a direta e as permissões");
        std::thread::sleep(Duration::from_millis(5));
    }
    nucleo
}

/// O que o teste guarda (o servidor e o socket ficam vivos até o fim).
struct Cenario {
    _rt: tokio::runtime::Runtime,
    _servidor: Servidor,
    _socket: Arc<SocketFalso>,
    pasta: tempfile::TempDir,
    nucleo: Nucleo,
    microfone: MicrofoneFalso,
}

fn cenario() -> Cenario {
    let rt = runtime();
    let pasta = tempfile::tempdir().expect("pasta");
    let servidor = rt.block_on(Servidor::subir(pasta.path()));
    let socket = SocketFalso::novo();
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let microfone = MicrofoneFalso::novo();
    microfone.com_trechos_de(2.0);
    Cenario {
        _rt: rt,
        _servidor: servidor,
        _socket: socket,
        pasta,
        nucleo,
        microfone,
    }
}

/// As duas áreas falsas no `Ui`: a do Aylis (o texto) e a do `conversa-sistema` (a imagem).
fn areas_falsas(ui: &mut Ui) -> (AreaDoAylis, Arc<AreaFalsa>) {
    let texto = AreaDoAylis::default();
    ui.services_mut().clipboard = Some(Box::new(texto.clone()));
    let imagem = Arc::new(AreaFalsa::default());
    colar::usar_a_area(ui, imagem.clone());
    (texto, imagem)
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

/// A janela principal e o chat da direta abertos, com as quatro mensagens carregadas e a primeira
/// à mostra.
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
    assert!(
        esperar(ui, |ui| c.lstMensagens.item_count(ui) == 4),
        "as quatro mensagens"
    );
    sossegar(ui);
    (principal, c)
}

/// A linha `indice` à mostra.
fn mostrar_a_linha(ui: &mut Ui, c: &FrmChatComponents, indice: usize) {
    let lista = c.lstMensagens.id;
    VirtualList::scroll_to(ui, lista, indice);
    assert!(
        esperar(ui, |ui| VirtualList::visible(ui, lista).contains(&indice)),
        "a linha {indice} à mostra"
    );
    sossegar(ui);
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

/// O texto à mostra da mensagem da linha `indice` (o `Markdown` da bolha ou, com o texto depois
/// da imagem, o trecho entre as peças: o último filho de cada cópia da peça).
fn texto_da_linha(ui: &Ui, c: &FrmChatComponents, indice: usize) -> ComponentId {
    let trechos: Vec<ComponentId> = [c.lytAnexosOutro.id, c.lytAnexosPropria.id]
        .into_iter()
        .map(|modelo| na_linha(ui, c, indice, modelo))
        .flat_map(|lugar| ui.children(lugar).to_vec())
        .filter_map(|copia| ui.children(copia).last().copied())
        .collect();
    [
        c.mdTextoOutro.id,
        c.mdTextoAntesOutro.id,
        c.mdTextoPropria.id,
        c.mdTextoAntesPropria.id,
    ]
    .into_iter()
    .map(|modelo| na_linha(ui, c, indice, modelo))
    .chain(trechos)
    .find(|&id| visivel(ui, id) && ui.get::<Markdown>(id).is_some_and(|m| !m.text.is_empty()))
    .unwrap_or_else(|| panic!("a linha {indice} tem texto"))
}

/// A primeira peça de imagem no lugar `lugar` (a cópia da peça da linha): o painel da foto.
fn primeira_foto(ui: &Ui, lugar: ComponentId) -> ComponentId {
    let copia = *ui.children(lugar).first().expect("a cópia da peça");
    *ui.children(copia).first().expect("o painel da foto")
}

/// A foto da bolha da linha `indice` (de outra pessoa).
fn foto_da_bolha(ui: &Ui, c: &FrmChatComponents, indice: usize) -> ComponentId {
    primeira_foto(ui, na_linha(ui, c, indice, c.lytAnexosOutro.id))
}

/// A foto da citação da linha `indice` (a minha).
fn foto_da_citacao(ui: &Ui, c: &FrmChatComponents, indice: usize) -> ComponentId {
    primeira_foto(ui, na_linha(ui, c, indice, c.lytAnexosCitacaoPropria.id))
}

fn lugar(ui: &Ui, id: ComponentId) -> RectF {
    ui.absolute_rect(id).expect("o componente tem lugar")
}

fn meio(ui: &Ui, id: ComponentId) -> PointF {
    let r = lugar(ui, id);
    PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0)
}

fn mouse(posicao: PointF, botao: PointerButton, cliques: u8) -> PointerEvent {
    PointerEvent {
        position: posicao,
        button: botao,
        click_count: cliques,
        ..PointerEvent::default()
    }
}

fn passar(ui: &mut Ui, form: ComponentId, posicao: PointF) {
    ui.pointer_move(form, mouse(posicao, PointerButton::Primary, 1));
    ui.process_posted();
    ui.update_layout();
}

fn clicar_com(ui: &mut Ui, form: ComponentId, posicao: PointF, botao: PointerButton) {
    passar(ui, form, posicao);
    ui.pointer_down(form, mouse(posicao, botao, 1));
    ui.pointer_up(form, mouse(posicao, botao, 1));
    ui.process_posted();
    ui.update_layout();
}

/// O clique duplo em `posicao`: a palavra fica selecionada no texto.
fn clique_duplo(ui: &mut Ui, form: ComponentId, posicao: PointF) {
    passar(ui, form, posicao);
    for cliques in [1, 2] {
        ui.pointer_down(form, mouse(posicao, PointerButton::Primary, cliques));
        ui.pointer_up(form, mouse(posicao, PointerButton::Primary, cliques));
    }
    ui.process_posted();
    ui.update_layout();
}

fn tecla(ui: &mut Ui, form: ComponentId, key: Key, shift: bool) {
    ui.key_down(
        form,
        KeyEvent {
            key,
            modifiers: Modifiers {
                shift,
                ..Modifiers::default()
            },
            ..KeyEvent::default()
        },
    );
    ui.process_posted();
    ui.update_layout();
}

/// O clique direito em `posicao` abre o menu da mensagem.
fn menu_pelo_clique_direito(ui: &mut Ui, principal: ComponentId, c: &FrmChatComponents, posicao: PointF) {
    clicar_com(ui, principal, posicao, PointerButton::Secondary);
    assert!(
        esperar(ui, |ui| Popover::is_open(ui, c.popAcoesMensagem.id)),
        "o menu abre"
    );
}

/// O botão de ações da linha `indice` (com o mouse sobre a bolha) abre o menu da mensagem.
fn menu_pelo_botao(ui: &mut Ui, principal: ComponentId, c: &FrmChatComponents, indice: usize) {
    let sobre = meio(ui, bolha(ui, c, indice));
    passar(ui, principal, sobre);
    let botao = na_linha(ui, c, indice, c.btnAcoesMensagem.id);
    assert!(esperar(ui, |ui| visivel(ui, botao)), "o botão de ações à mostra");
    let no_botao = meio(ui, botao);
    clicar_com(ui, principal, no_botao, PointerButton::Primary);
    assert!(
        esperar(ui, |ui| Popover::is_open(ui, c.popAcoesMensagem.id)),
        "o menu abre pelo botão"
    );
}

/// O "Copiar" do menu aberto: o menu fecha.
fn copiar(ui: &mut Ui, c: &FrmChatComponents) {
    assert!(c.btnCopiarMensagem.visible(ui), "o Copiar no menu");
    assert!(ui.click(c.btnCopiarMensagem.id), "o clique no Copiar");
    assert!(
        esperar(ui, |ui| !Popover::is_open(ui, c.popAcoesMensagem.id)),
        "o menu fecha"
    );
}

/// A cópia `n` da imagem (esperando o download e a conversão, fora da tela).
fn copiada(ui: &mut Ui, area: &AreaFalsa, n: usize) -> ImagemParaCopiar {
    assert!(
        esperar(ui, |_| area.copiadas().len() >= n),
        "a cópia {n} (há {})",
        area.copiadas().len()
    );
    area.copiadas().swap_remove(n - 1)
}

/// A planta inteira (480 × 300, não a miniatura), com o PNG dos mesmos pixels e o BMP como veio.
fn e_a_planta(imagem: &ImagemParaCopiar) -> bool {
    let png = image::load_from_memory_with_format(&imagem.png, image::ImageFormat::Png)
        .expect("o PNG da cópia")
        .to_rgba8();
    (imagem.imagem.largura, imagem.imagem.altura) == (480, 300)
        && png.dimensions() == (480, 300)
        && *png.as_raw() == imagem.imagem.rgba
        && imagem.original == paisagem(480, 300)
}

/// Os itens à mostra no menu da mensagem, na ordem.
fn itens(ui: &Ui, c: &FrmChatComponents) -> Vec<&'static str> {
    [
        (c.btnResponderMensagem.id, "Responder"),
        (c.btnEncaminharMensagem.id, "Encaminhar"),
        (c.btnCopiarMensagem.id, "Copiar"),
        (c.btnOcultarMensagem.id, "Ocultar"),
    ]
    .into_iter()
    .filter(|&(id, _)| visivel(ui, id))
    .map(|(_, nome)| nome)
    .collect()
}

/// A pasta das fotos: `CONVERSA_FOTOS` ou `target/fotos` na raiz do *workspace*.
fn pasta_das_fotos() -> PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// O "Copiar" fica no menu, depois do "Encaminhar". O clique direito no texto copia o texto como
/// veio (o recuo com o tab, a linha vazia); na legenda da foto, a legenda; na foto, a foto (o PNG
/// da imagem inteira); pelo botão de ações, a primeira imagem; na foto da citação, aquela foto, e
/// pelo botão de ações da resposta, o texto dela.
#[test]
fn o_copiar_copia_o_texto_ou_a_imagem_de_onde_foi_o_clique() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (texto, area) = areas_falsas(ui);
    let (principal, c) = abrir_o_chat(ui, &cenario);
    mostrar_a_linha(ui, &c, TEXTO);

    // No texto: o menu com o "Copiar" depois do "Encaminhar", e o texto como veio.
    let no_texto = meio(ui, texto_da_linha(ui, &c, TEXTO));
    menu_pelo_clique_direito(ui, principal, &c, no_texto);
    assert_eq!(itens(ui, &c), ["Responder", "Encaminhar", "Copiar"]);
    assert_eq!(c.btnCopiarMensagem.text(ui), "Copiar");
    let (encaminhar, copiar_) = (lugar(ui, c.btnEncaminharMensagem.id), lugar(ui, c.btnCopiarMensagem.id));
    assert!(
        copiar_.y >= encaminhar.bottom() - 0.5,
        "o Copiar logo depois do Encaminhar: {encaminhar:?} {copiar_:?}"
    );
    let menu = lugar(ui, c.popAcoesMensagem.id);
    assert!(
        copiar_.bottom() <= menu.bottom() + 0.5,
        "o menu cresce com o item: {menu:?} {copiar_:?}"
    );
    copiar(ui, &c);
    assert_eq!(texto.texto().as_deref(), Some(O_TEXTO), "o texto como veio");
    sossegar(ui);
    assert!(area.copiadas().is_empty(), "nenhuma imagem");

    // Na legenda da foto: a legenda.
    mostrar_a_linha(ui, &c, FOTO);
    let na_legenda = meio(ui, texto_da_linha(ui, &c, FOTO));
    menu_pelo_clique_direito(ui, principal, &c, na_legenda);
    copiar(ui, &c);
    assert_eq!(texto.texto().as_deref(), Some("A planta da sala nova"));
    sossegar(ui);
    assert!(area.copiadas().is_empty(), "nenhuma imagem");

    // Na foto: a foto inteira, e o texto da área não muda.
    let na_foto = meio(ui, foto_da_bolha(ui, &c, FOTO));
    menu_pelo_clique_direito(ui, principal, &c, na_foto);
    copiar(ui, &c);
    assert!(e_a_planta(&copiada(ui, &area, 1)), "a planta inteira");
    assert_eq!(texto.texto().as_deref(), Some("A planta da sala nova"));

    // Pelo botão de ações: a primeira imagem.
    menu_pelo_botao(ui, principal, &c, FOTO);
    copiar(ui, &c);
    assert!(e_a_planta(&copiada(ui, &area, 2)), "a primeira imagem");

    // Na foto da citação da resposta: aquela foto; pelo botão de ações dela, o texto dela.
    mostrar_a_linha(ui, &c, RESPOSTA);
    let na_citacao = meio(ui, foto_da_citacao(ui, &c, RESPOSTA));
    menu_pelo_clique_direito(ui, principal, &c, na_citacao);
    assert_eq!(itens(ui, &c), ["Responder", "Encaminhar", "Copiar", "Ocultar"]);
    copiar(ui, &c);
    assert!(e_a_planta(&copiada(ui, &area, 3)), "a foto da citação");
    menu_pelo_botao(ui, principal, &c, RESPOSTA);
    copiar(ui, &c);
    assert_eq!(texto.texto().as_deref(), Some("Linda!"), "o texto da resposta");
    sossegar(ui);
    assert_eq!(area.copiadas().len(), 3, "sem imagem nova");
}

/// Com uma parte do texto selecionada (o clique duplo numa palavra), o "Copiar" do botão de ações
/// copia só ela; com o texto todo selecionado (o Shift+F10 no texto), o texto como aparece, com o
/// espaço fixo do recuo de volta a espaço comum.
#[test]
fn com_o_texto_selecionado_vai_so_a_selecao() {
    let cenario = cenario();
    // Com o renderizador fora da tela: o `Markdown` só sabe onde está cada letra depois de
    // desenhado.
    let mut h = conversa::app_com(cenario.nucleo.clone())
        .expect("o app abre")
        .headless();
    let (texto, _area) = areas_falsas(&mut h.ui);
    let (principal, c) = abrir_o_chat(&mut h.ui, &cenario);
    mostrar_a_linha(&mut h.ui, &c, TEXTO);
    let _ = h.render_png();
    let ui = &mut h.ui;

    let md = texto_da_linha(ui, &c, TEXTO);
    let r = lugar(ui, md);
    clique_duplo(ui, principal, PointF::new(r.x + 12.0, r.y + 12.0));
    assert_eq!(
        ui.get::<Markdown>(md).map(Markdown::selected_text).as_deref(),
        Some("Bom"),
        "o clique duplo seleciona a palavra"
    );
    menu_pelo_botao(ui, principal, &c, TEXTO);
    copiar(ui, &c);
    assert_eq!(texto.texto().as_deref(), Some("Bom"), "só a seleção");

    let _ = h.render_png();
    let ui = &mut h.ui;
    if let Some(m) = ui.get_mut::<Markdown>(md) {
        m.select_all();
    }
    ui.set_focus(md);
    tecla(ui, principal, Key::F(10), true);
    assert!(
        esperar(ui, |ui| Popover::is_open(ui, c.popAcoesMensagem.id)),
        "o Shift+F10 abre o menu"
    );
    copiar(ui, &c);
    // A linha vazia não vem: o `Markdown` não tem trecho na linha só com o espaço fixo (IR-78).
    assert_eq!(
        texto.texto().as_deref(),
        Some("Bom dia, Ana!\n    Pauta: orçamento\nAté já"),
        "o texto como aparece, sem o espaço fixo"
    );
}

/// A mensagem só com o arquivo não tem o "Copiar". A área presa por outro programa: nada copiado,
/// sem aviso, como no web.
#[test]
fn sem_texto_nem_imagem_nao_ha_copiar_e_a_area_presa_nao_avisa() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (_texto, area) = areas_falsas(ui);
    let (principal, c) = abrir_o_chat(ui, &cenario);

    mostrar_a_linha(ui, &c, ARQUIVO);
    let no_arquivo = meio(ui, bolha(ui, &c, ARQUIVO));
    menu_pelo_clique_direito(ui, principal, &c, no_arquivo);
    assert_eq!(itens(ui, &c), ["Responder", "Encaminhar"], "sem o Copiar");
    tecla(ui, principal, Key::Escape, false);

    area.recusar_copias(Some("a área de transferência está com outro programa"));
    mostrar_a_linha(ui, &c, FOTO);
    let na_foto = meio(ui, foto_da_bolha(ui, &c, FOTO));
    menu_pelo_clique_direito(ui, principal, &c, na_foto);
    copiar(ui, &c);
    sossegar(ui);
    sossegar(ui);
    assert!(area.copiadas().is_empty(), "nada copiado");
    assert!(dialogos::aberto(ui).is_none(), "sem aviso");
}

/// As fotos do "Copiar" (o menu com o "Encaminhar" e o "Copiar", na mensagem de outra pessoa e na
/// minha, e com a faixa do responder, a barra da gravação e os menus do campo e do "+"), desenhadas
/// pelo renderizador da janela, fora da tela. Não roda com os outros testes: `cargo test -p
/// conversa --test copiar fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_do_copiar() {
    let cenario = cenario();
    let mut h = conversa::app_com(cenario.nucleo.clone())
        .expect("o app abre")
        .headless();
    let _areas = areas_falsas(&mut h.ui);
    let (principal, c) = abrir_o_chat(&mut h.ui, &cenario);
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    let prefixo = std::env::var("CONVERSA_FOTOS_PREFIXO").unwrap_or_else(|_| "copiar-depois".to_owned());
    let foto = |h: &mut aylis::headless::Headless, nome: &str| {
        for _ in 0..20 {
            h.ui.process_posted();
            h.settle();
            std::thread::sleep(Duration::from_millis(5));
        }
        let _ = h.render_png();
        h.advance(1.0);
        let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
        std::fs::write(fotos.join(format!("{prefixo}-{nome}.png")), png).expect("a foto gravada");
    };

    mostrar_a_linha(&mut h.ui, &c, FOTO);
    let na_foto = meio(&h.ui, foto_da_bolha(&h.ui, &c, FOTO));
    menu_pelo_clique_direito(&mut h.ui, principal, &c, na_foto);
    foto(&mut h, "menu");
    tecla(&mut h.ui, principal, Key::Escape, false);
    mostrar_a_linha(&mut h.ui, &c, RESPOSTA);
    menu_pelo_botao(&mut h.ui, principal, &c, RESPOSTA);
    foto(&mut h, "menu-da-minha");
    assert!(h.ui.click(c.btnResponderMensagem.id));
    assert!(
        esperar(&mut h.ui, |ui| c.pnlRespondendoMensagem.visible(ui)),
        "a faixa da citação"
    );
    foto(&mut h, "faixa-do-responder");
    let campo = meio(&h.ui, c.memMensagem.id);
    clicar_com(&mut h.ui, principal, campo, PointerButton::Secondary);
    foto(&mut h, "menu-do-campo");
    tecla(&mut h.ui, principal, Key::Escape, false);
    let canto = lugar(&h.ui, c.btnAnexar.id);
    aylis::controls::PopupMenu::popup(&mut h.ui, c.pmnMais.id, PointF::new(canto.x, canto.y));
    foto(&mut h, "menu-do-mais");
    tecla(&mut h.ui, principal, Key::Escape, false);
    let p = meio(&h.ui, c.btnGravar.id);
    h.ui.pointer_down(principal, mouse(p, PointerButton::Primary, 1));
    h.ui.process_posted();
    h.ui.advance(0.5);
    foto(&mut h, "gravando");
    h.ui.pointer_up(principal, mouse(p, PointerButton::Primary, 1));
    h.ui.process_posted();
}
