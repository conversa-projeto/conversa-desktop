//! Teste da 7.7 e da 7.25 (`TODO.md`, FC-504, FC-520, MSG-19; W `BolhaReferencia.vue`,
//! `ReferenciaRecursiva.vue` e `utils/messageReferences.ts`; K `BlocoCitacao` do `Bolhas.kt`): a
//! citação recursiva na bolha, sem janela de verdade, com o banco em memória, o cache numa pasta
//! temporária e o servidor, o armazenamento e o socket falsos (nada sai da máquina):
//!
//! - até 5 níveis, um dentro do outro, cada um com o título ("Bruno · 13:41", "Encaminhado de
//!   Ana · 13:41"), o nível de baixo e depois os conteúdos; o sexto não aparece;
//! - a encaminhada não repete, embaixo nem no nível de cima, o que o nível de baixo já mostra;
//! - a citada oculta, em qualquer nível, mostra só "Mensagem oculta", sem o conteúdo nem o nível
//!   de baixo;
//! - a imagem encaminhada fica na citação (a miniatura) e não se repete na bolha;
//! - a citada com o id ≤ 0 (a marca do id local) fica de fora, e o `local:` dela não abre.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::controls::{ImageView, ScrollAlign, VirtualList};
use aylis::core::{ComponentId, Key, KeyEvent, PointF, PointerButton, PointerEvent, RectF, Ui};
use conversa::generated::{FrmChatComponents, Label, Markdown};
use conversa::telas::chat::gravacao::{ConfigDaGravacao, usar_na_gravacao};
use conversa::telas::chat::ligacao as chat;
use conversa_banco::Banco;
use conversa_dados::{COTA_PADRAO, CacheDeAnexos, ConfigDoAudio, ConfigDoEnvio, ConfigDoNucleo, Nucleo, resumir};
use conversa_midia::{MedidorDoSistema, MicrofoneFalso};
use conversa_modelo::chat::hora_no_fuso;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{
    AnexosFalsos, DownloadsFalsos, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia,
};
use serde_json::{Value, json};
use time::OffsetDateTime;
use time::macros::datetime;

const PRAZO: Duration = Duration::from_secs(10);
const QUIETO: Duration = Duration::from_millis(300);
const SENHA: &str = "senha-do-teste-da-citacao";
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;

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

/// Um BMP de 24 bits com o céu, o sol e o mar (dá para ver na foto se a imagem saiu certa).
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
        for x in 0..largura {
            let (fx, fy) = (x as f32 / largura as f32, y as f32 / altura as f32);
            let (sx, sy) = (fx - 0.7, fy - 0.3);
            let [r, g, bl] = if sx * sx + sy * sy < 0.01 {
                [255, 210, 80]
            } else if fy > 0.62 {
                [20, (90.0 + 60.0 * fx) as u8, (150.0 + 60.0 * (1.0 - fy)) as u8]
            } else {
                [(120.0 + 120.0 * fy) as u8, (170.0 + 60.0 * fy) as u8, 240]
            };
            b.extend_from_slice(&[bl, g, r]);
        }
        b.resize(inicio + linha as usize, 0);
    }
    b
}

fn texto(ordem: i32, texto: &str) -> Value {
    json!({"ordem": ordem, "tipo": 1, "conteudo": texto})
}

fn imagem(ordem: i32, identificador: &str) -> Value {
    json!({"ordem": ordem, "tipo": 2, "conteudo": identificador, "nome": "praia.bmp", "extensao": "bmp"})
}

/// Uma mensagem no formato do `GET /mensagens` (e o da citada, com os mesmos campos), no `minuto`
/// das 13h de 2026-11-15.
fn mensagem(id: i64, remetente_id: i64, remetente: &str, minuto: i64, conteudos: Vec<Value>) -> Value {
    json!({
        "id": id,
        "remetente_id": remetente_id,
        "remetente": remetente,
        "conversa_id": DIRETA,
        "inserida": format!("2026-11-15T13:{minuto:02}:00.000Z"),
        "recebida": true,
        "visualizada": true,
        "conteudos": conteudos,
    })
}

/// A `mensagem_referencia` que o servidor monta para a citação de `citada`, com a citação dela
/// dentro (a cadeia).
fn referencia(tipo: i64, citada: &Value) -> Value {
    json!({
        "tipo": tipo,
        "mensagem": {
            "id": citada["id"],
            "conversa_id": citada["conversa_id"],
            "remetente": citada["remetente"],
            "inserida": citada["inserida"],
            "excluida_em": citada.get("excluida_em").cloned().unwrap_or(Value::Null),
            "conteudos": citada["conteudos"],
            "mensagem_referencia": citada.get("mensagem_referencia").cloned().unwrap_or(Value::Null),
        }
    })
}

/// `mensagem` citando `citada` (1, a resposta; 2, o encaminhamento).
fn citando(mut mensagem: Value, tipo: i64, citada: &Value) -> Value {
    mensagem["mensagem_referencia"] = referencia(tipo, citada);
    mensagem
}

fn oculta(mut mensagem: Value) -> Value {
    mensagem["excluida_em"] = "2026-11-15T13:59:00.000Z".into();
    mensagem
}

/// A resposta a uma resposta (2 níveis): a do Bruno cita a minha, que cita a dele.
fn dois_niveis() -> Value {
    let pergunta = mensagem(300, BRUNO, "Bruno", 1, vec![texto(1, "Que horas é a reunião amanhã?")]);
    let minha = citando(
        mensagem(301, EU, "Ana", 2, vec![texto(1, "Pode ser às dez?")]),
        1,
        &pergunta,
    );
    citando(
        mensagem(302, BRUNO, "Bruno", 3, vec![texto(1, "Combinado, às dez.")]),
        1,
        &minha,
    )
}

/// A cadeia de 6 citadas: a encaminhada do Bruno (a da lista) cita a encaminhada dele, que cita a
/// minha resposta, que cita a encaminhada da Carla, e assim até a original da Eva, no sexto nível
/// (fora do desenho). Cada encaminhada leva a cópia dos conteúdos da original, como o servidor.
fn seis_niveis() -> Value {
    let original = mensagem(
        310,
        12,
        "Eva",
        10,
        vec![texto(1, "A planilha nova está na pasta do projeto.")],
    );
    let davi = citando(
        mensagem(
            311,
            11,
            "Davi",
            11,
            vec![
                texto(1, "A planilha nova está na pasta do projeto."),
                texto(2, "Vejam isto."),
            ],
        ),
        2,
        &original,
    );
    let carla = citando(
        mensagem(312, 10, "Carla", 12, vec![texto(1, "Vi, obrigada!")]),
        1,
        &davi,
    );
    let bruno = citando(
        mensagem(313, BRUNO, "Bruno", 13, vec![texto(1, "Vi, obrigada!")]),
        2,
        &carla,
    );
    let ana = citando(mensagem(314, EU, "Ana", 14, vec![texto(1, "Quem mandou?")]), 1, &bruno);
    let de_novo = citando(
        mensagem(
            315,
            BRUNO,
            "Bruno",
            15,
            vec![texto(1, "Quem mandou?"), texto(2, "Encaminhando para você.")],
        ),
        2,
        &ana,
    );
    citando(
        mensagem(
            316,
            BRUNO,
            "Bruno",
            16,
            vec![texto(1, "Quem mandou?"), texto(2, "Encaminhando para você.")],
        ),
        2,
        &de_novo,
    )
}

/// A cadeia de respostas com a citada oculta no nível `nivel` (1 a 5), com mais um nível embaixo
/// dela (que não aparece).
fn oculta_no_nivel(id: i64, nivel: usize) -> Value {
    let mut citada = mensagem(
        id * 10,
        BRUNO,
        "Bruno",
        20,
        vec![texto(1, "O que fica embaixo da oculta")],
    );
    for n in (1..=nivel).rev() {
        let numero = i64::try_from(n).unwrap_or(0);
        let mut atual = mensagem(
            id * 10 + numero,
            EU,
            "Ana",
            20 + numero,
            vec![texto(1, &format!("Nível {n}"))],
        );
        if n == nivel {
            atual = oculta(atual);
        }
        citada = citando(atual, 1, &citada);
    }
    citando(
        mensagem(
            id,
            BRUNO,
            "Bruno",
            30,
            vec![texto(1, &format!("Cita a oculta do nível {nivel}"))],
        ),
        1,
        &citada,
    )
}

/// O servidor falso: a lista da *fixture*, os contatos, as `mensagens` da direta, o download
/// ([`DownloadsFalsos`]) e o armazenamento ([`AnexosFalsos`]).
struct Servidor {
    http: ServidorHttpFalso,
}

impl Servidor {
    async fn subir(downloads_e: impl FnOnce(&DownloadsFalsos) -> Vec<Value>) -> Self {
        let http = ServidorHttpFalso::subir().await;
        let downloads = DownloadsFalsos::novo(&http);
        let anexos = AnexosFalsos::novo(&http);
        let mensagens = Arc::new(Mutex::new(downloads_e(&downloads)));
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        http.despachar(move |r| {
            if let Some(resposta) = downloads.responder(r).or_else(|| anexos.responder(r)) {
                return Some(resposta);
            }
            match (r.metodo.as_str(), r.caminho()) {
                ("GET", "/api/mensagens") if r.parametro("conversa").as_deref() == Some("42") => {
                    let lista = mensagens.lock().unwrap_or_else(PoisonError::into_inner).clone();
                    Some(RespostaFalsa::json(200, &Value::from(lista).to_string()))
                }
                ("POST", "/api/conversa/digitando" | "/api/conversa/gravando") => Some(RespostaFalsa::json(200, "{}")),
                ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                _ => sincronizacao_vazia(r),
            }
        });
        Self { http }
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
    _servidor: Servidor,
    _socket: Arc<SocketFalso>,
    pasta: tempfile::TempDir,
    nucleo: Nucleo,
    quantas: usize,
    microfone: MicrofoneFalso,
}

/// O cenário com as mensagens que `mensagens` monta (com o download falso, para guardar as
/// imagens, e a pasta do teste).
fn cenario(mensagens: impl FnOnce(&DownloadsFalsos, &Path) -> Vec<Value>) -> Cenario {
    let rt = runtime();
    let pasta = tempfile::tempdir().expect("pasta");
    let caminho = pasta.path().to_owned();
    let mut quantas = 0;
    let servidor = rt.block_on(Servidor::subir(|downloads| {
        let lista = mensagens(downloads, &caminho);
        quantas = lista.len();
        lista
    }));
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
        quantas,
        microfone,
    }
}

/// Guarda a paisagem no download falso e devolve o identificador dela (o SHA-256).
fn guardar_a_paisagem(downloads: &DownloadsFalsos, pasta: &Path) -> String {
    guardar_a_paisagem_de(downloads, pasta, 400)
}

/// [`guardar_a_paisagem`] com a `largura` (a altura é 300).
fn guardar_a_paisagem_de(downloads: &DownloadsFalsos, pasta: &Path, largura: u32) -> String {
    let bytes = paisagem(largura, 300);
    let caminho = pasta.join("praia.bmp");
    std::fs::write(&caminho, &bytes).expect("o arquivo do teste");
    let (identificador, _) = resumir(&caminho).expect("o resumo");
    downloads.guardar(&identificador, bytes);
    identificador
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

fn sossegar(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < QUIETO {
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A janela principal e o chat da direta abertos, com as mensagens do cenário carregadas e o
/// microfone falso na gravação.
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
    let quantas = i64::try_from(cenario.quantas).unwrap_or(0);
    assert!(
        esperar(ui, |ui| c.lstMensagens.item_count(ui) == quantas),
        "as mensagens no chat"
    );
    sossegar(ui);
    (principal, c)
}

/// A linha `indice` à mostra, no alto da lista.
fn mostrar_a_linha(ui: &mut Ui, c: &FrmChatComponents, indice: usize) {
    VirtualList::scroll_to_item(ui, c.lstMensagens.id, indice, ScrollAlign::Start, 0.0);
    let lista = c.lstMensagens.id;
    assert!(
        esperar(ui, |ui| VirtualList::visible(ui, lista).contains(&indice)),
        "a linha {indice} à mostra"
    );
    sossegar(ui);
}

fn na_linha(ui: &Ui, c: &FrmChatComponents, indice: usize, modelo: ComponentId) -> ComponentId {
    VirtualList::part(ui, c.lstMensagens.id, indice, modelo).unwrap_or_else(|| panic!("a peça na linha {indice}"))
}

fn visivel(ui: &Ui, id: ComponentId) -> bool {
    ui.control(id).is_some_and(|cb| cb.visible())
}

fn lugar(ui: &Ui, id: ComponentId) -> RectF {
    ui.absolute_rect(id).expect("o componente tem lugar")
}

/// A linha `indice` é de uma minha?
fn minha(ui: &Ui, c: &FrmChatComponents, indice: usize) -> bool {
    visivel(ui, na_linha(ui, c, indice, c.pnlBolhaPropria.id))
}

/// Os modelos de cada nível da citação de um lado: o painel, o título, o texto e o lugar das
/// peças.
fn modelos_dos_niveis(c: &FrmChatComponents, minha: bool) -> [[ComponentId; 4]; 5] {
    if minha {
        [
            [
                c.pnlCitacaoPropria.id,
                c.lblTituloCitacaoPropria.id,
                c.lblTextoCitacaoPropria.id,
                c.lytAnexosCitacaoPropria.id,
            ],
            [
                c.pnlCitacao2Propria.id,
                c.lblTituloCitacao2Propria.id,
                c.lblTextoCitacao2Propria.id,
                c.lytAnexosCitacao2Propria.id,
            ],
            [
                c.pnlCitacao3Propria.id,
                c.lblTituloCitacao3Propria.id,
                c.lblTextoCitacao3Propria.id,
                c.lytAnexosCitacao3Propria.id,
            ],
            [
                c.pnlCitacao4Propria.id,
                c.lblTituloCitacao4Propria.id,
                c.lblTextoCitacao4Propria.id,
                c.lytAnexosCitacao4Propria.id,
            ],
            [
                c.pnlCitacao5Propria.id,
                c.lblTituloCitacao5Propria.id,
                c.lblTextoCitacao5Propria.id,
                c.lytAnexosCitacao5Propria.id,
            ],
        ]
    } else {
        [
            [
                c.pnlCitacaoOutro.id,
                c.lblTituloCitacaoOutro.id,
                c.lblTextoCitacaoOutro.id,
                c.lytAnexosCitacaoOutro.id,
            ],
            [
                c.pnlCitacao2Outro.id,
                c.lblTituloCitacao2Outro.id,
                c.lblTextoCitacao2Outro.id,
                c.lytAnexosCitacao2Outro.id,
            ],
            [
                c.pnlCitacao3Outro.id,
                c.lblTituloCitacao3Outro.id,
                c.lblTextoCitacao3Outro.id,
                c.lytAnexosCitacao3Outro.id,
            ],
            [
                c.pnlCitacao4Outro.id,
                c.lblTituloCitacao4Outro.id,
                c.lblTextoCitacao4Outro.id,
                c.lytAnexosCitacao4Outro.id,
            ],
            [
                c.pnlCitacao5Outro.id,
                c.lblTituloCitacao5Outro.id,
                c.lblTextoCitacao5Outro.id,
                c.lytAnexosCitacao5Outro.id,
            ],
        ]
    }
}

/// Um nível da citação à mostra: o título, o texto (vazio, se escondido), o itálico e quantas
/// peças (imagens, vídeos, arquivos) ele mostra.
#[derive(Debug, Clone, PartialEq)]
struct Nivel {
    titulo: String,
    texto: String,
    italico: bool,
    pecas: usize,
}

/// As peças à mostra no `lugar` de um nível (as cópias visíveis).
fn pecas_em(ui: &Ui, lugar: ComponentId) -> usize {
    if !visivel(ui, lugar) {
        return 0;
    }
    ui.children(lugar).iter().filter(|&&f| visivel(ui, f)).count()
}

/// Os níveis da citação à mostra na linha `indice`, de cima para baixo (o painel de cada um
/// dentro do de cima).
fn niveis_na_linha(ui: &Ui, c: &FrmChatComponents, indice: usize) -> Vec<Nivel> {
    let mut niveis = Vec::new();
    for [painel, titulo, texto, pecas] in modelos_dos_niveis(c, minha(ui, c, indice)) {
        if !visivel(ui, na_linha(ui, c, indice, painel)) {
            break;
        }
        let titulo = Label {
            id: na_linha(ui, c, indice, titulo),
        };
        let texto = Label {
            id: na_linha(ui, c, indice, texto),
        };
        niveis.push(Nivel {
            titulo: titulo.text(ui),
            texto: if visivel(ui, texto.id) {
                texto.text(ui)
            } else {
                String::new()
            },
            italico: texto.font_italic(ui),
            pecas: pecas_em(ui, na_linha(ui, c, indice, pecas)),
        });
    }
    niveis
}

/// O texto da própria bolha na linha `indice` (vazio, se escondido) e quantas peças ela mostra
/// fora da citação.
fn proprio_na_linha(ui: &Ui, c: &FrmChatComponents, indice: usize) -> (String, usize) {
    let (texto, anexos) = if minha(ui, c, indice) {
        (c.mdTextoPropria.id, c.lytAnexosPropria.id)
    } else {
        (c.mdTextoOutro.id, c.lytAnexosOutro.id)
    };
    let texto = Markdown {
        id: na_linha(ui, c, indice, texto),
    };
    let anexos = na_linha(ui, c, indice, anexos);
    let modelo = ui.children(anexos).first().copied();
    let pecas = if visivel(ui, anexos) {
        ui.children(anexos)
            .iter()
            .filter(|&&f| Some(f) != modelo && visivel(ui, f))
            .count()
    } else {
        0
    };
    // O texto da bolha vai escapado para o `Markdown` (sempre texto, nunca HTML: W1).
    let texto = if visivel(ui, texto.id) {
        texto.text(ui).replace('\\', "")
    } else {
        String::new()
    };
    (texto, pecas)
}

fn hora(minuto: u8) -> String {
    let inserida: OffsetDateTime = datetime!(2026-11-15 13:00:00 UTC)
        .replace_minute(minuto)
        .expect("o minuto");
    hora_no_fuso(inserida, conversa_registro::fuso_local(inserida))
}

fn nivel(titulo: String, texto: &str) -> Nivel {
    Nivel {
        titulo,
        texto: texto.to_owned(),
        italico: false,
        pecas: 0,
    }
}

fn oculto(titulo: String) -> Nivel {
    Nivel {
        titulo,
        texto: "Mensagem oculta".to_owned(),
        italico: true,
        pecas: 0,
    }
}

/// Cada nível da linha `indice` fica dentro do de cima, entre o título e o texto dele, e o
/// texto de cada um cabe no painel, sem cortar.
fn conferir_o_encaixe(ui: &Ui, c: &FrmChatComponents, indice: usize) {
    let modelos = modelos_dos_niveis(c, minha(ui, c, indice));
    let visiveis: Vec<[ComponentId; 4]> = modelos
        .iter()
        .map(|m| m.map(|peca| na_linha(ui, c, indice, peca)))
        .take_while(|[painel, ..]| visivel(ui, *painel))
        .collect();
    for par in visiveis.windows(2) {
        let [painel, titulo, texto, _] = par[0];
        let de_baixo = lugar(ui, par[1][0]);
        let (painel, titulo) = (lugar(ui, painel), lugar(ui, titulo));
        assert!(
            de_baixo.x >= painel.x && de_baixo.right() <= painel.right() + 0.5 && de_baixo.y >= titulo.bottom() - 0.5,
            "o nível de baixo dentro do de cima, depois do título: {de_baixo:?} {painel:?}"
        );
        if visivel(ui, texto) {
            assert!(
                lugar(ui, texto).y >= de_baixo.bottom() - 0.5,
                "o texto do nível de cima embaixo do de baixo"
            );
        }
    }
    for [painel, titulo, texto, _] in &visiveis {
        let painel = lugar(ui, *painel);
        for rotulo in [*titulo, *texto].into_iter().filter(|&r| visivel(ui, r)) {
            let r = lugar(ui, rotulo);
            assert!(
                r.right() <= painel.right() + 0.5,
                "o texto cabe na citação: {r:?} {painel:?}"
            );
            let rotulo = Label { id: rotulo };
            let todo = rotulo.text(ui);
            let medida = ui.measure_text(
                todo.lines().max_by_key(|l| l.len()).unwrap_or_default(),
                &aylis::core::TextStyle {
                    font: ui.font_of(rotulo.id),
                    ..aylis::core::TextStyle::default()
                },
            );
            assert!(medida.width <= r.width + 0.5 || rotulo.text(ui).contains('\n') || r.height > 20.0);
        }
    }
}

/// A resposta a uma resposta mostra os 2 níveis, um dentro do outro, cada um com o título (quem
/// mandou e a hora) e o texto; a bolha tem o texto dela embaixo.
#[test]
fn a_resposta_a_uma_resposta_mostra_os_2_niveis_um_dentro_do_outro() {
    let cenario = cenario(|_, _| vec![dois_niveis()]);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (_, c) = abrir_o_chat(ui, &cenario);
    mostrar_a_linha(ui, &c, 0);
    assert_eq!(
        niveis_na_linha(ui, &c, 0),
        [
            nivel(format!("Ana · {}", hora(2)), "Pode ser às dez?"),
            nivel(format!("Bruno · {}", hora(1)), "Que horas é a reunião amanhã?"),
        ]
    );
    assert_eq!(proprio_na_linha(ui, &c, 0).0, "Combinado, às dez.");
    conferir_o_encaixe(ui, &c, 0);
}

/// A cadeia de 6: só 5 níveis; os encaminhados com "Encaminhado de <nome>"; a cópia que cada
/// encaminhada leva do nível de baixo não se repete (nem na bolha, que fica só com a hora); no
/// quinto, sem o de baixo à mostra, o conteúdo vai inteiro.
#[test]
fn a_cadeia_vai_ate_5_niveis_com_o_encaminhado_de_e_sem_repetir_o_de_baixo() {
    let cenario = cenario(|_, _| vec![seis_niveis()]);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (_, c) = abrir_o_chat(ui, &cenario);
    mostrar_a_linha(ui, &c, 0);
    assert_eq!(
        niveis_na_linha(ui, &c, 0),
        [
            nivel(
                format!("Encaminhado de Bruno · {}", hora(15)),
                "Encaminhando para você."
            ),
            nivel(format!("Encaminhado de Ana · {}", hora(14)), "Quem mandou?"),
            nivel(format!("Bruno · {}", hora(13)), ""),
            nivel(format!("Encaminhado de Carla · {}", hora(12)), "Vi, obrigada!"),
            nivel(
                format!("Davi · {}", hora(11)),
                "A planilha nova está na pasta do projeto.\nVejam isto."
            ),
        ],
        "cinco níveis, sem o sexto, e cada encaminhada sem a cópia do de baixo"
    );
    assert_eq!(
        proprio_na_linha(ui, &c, 0),
        (String::new(), 0),
        "a encaminhada não repete na bolha o que a citação mostra"
    );
    conferir_o_encaixe(ui, &c, 0);
}

/// A citada oculta, no nível 1, 3 ou 5, mostra só "Mensagem oculta" em itálico: sem o conteúdo e
/// sem o nível de baixo.
#[test]
fn a_citada_oculta_mostra_so_a_marca_em_qualquer_nivel() {
    let cenario = cenario(|_, _| {
        vec![
            oculta_no_nivel(330, 1),
            oculta_no_nivel(340, 3),
            oculta_no_nivel(350, 5),
        ]
    });
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (_, c) = abrir_o_chat(ui, &cenario);
    for (indice, nivel_oculto) in [(0, 1), (1, 3), (2, 5)] {
        mostrar_a_linha(ui, &c, indice);
        let niveis = niveis_na_linha(ui, &c, indice);
        let mut esperado: Vec<Nivel> = (1..nivel_oculto)
            .map(|n| nivel(format!("Ana · {}", hora(20 + n)), &format!("Nível {n}")))
            .collect();
        esperado.push(oculto(format!("Ana · {}", hora(20 + nivel_oculto))));
        assert_eq!(niveis, esperado, "a oculta no nível {nivel_oculto}");
        conferir_o_encaixe(ui, &c, indice);
    }
}

/// A imagem encaminhada: "Encaminhado de Ana" com a miniatura na citação; a cópia dela não se
/// repete na bolha, que fica só com o que foi acrescentado (o texto).
#[test]
fn a_imagem_encaminhada_fica_na_citacao_e_nao_se_repete_na_bolha() {
    // A panorâmica: a largura da foto é a que a citação deixa.
    let cenario = cenario(|downloads, pasta| {
        let id = guardar_a_paisagem_de(downloads, pasta, 1600);
        let original = mensagem(360, EU, "Ana", 40, vec![imagem(1, &id)]);
        vec![citando(
            mensagem(361, BRUNO, "Bruno", 41, vec![imagem(1, &id), texto(2, "Olha a praia!")]),
            2,
            &original,
        )]
    });
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (_, c) = abrir_o_chat(ui, &cenario);
    mostrar_a_linha(ui, &c, 0);
    let niveis = niveis_na_linha(ui, &c, 0);
    assert_eq!(
        niveis,
        [Nivel {
            pecas: 1,
            ..nivel(format!("Encaminhado de Ana · {}", hora(40)), "")
        }]
    );
    assert_eq!(proprio_na_linha(ui, &c, 0), ("Olha a praia!".to_owned(), 0));
    // A miniatura chega e a foto da citação a mostra.
    let lugar_das_pecas = na_linha(ui, &c, 0, c.lytAnexosCitacaoOutro.id);
    let imagem_na_citacao = |ui: &Ui| {
        let copia = ui.children(lugar_das_pecas).first().copied();
        copia.is_some_and(|copia| {
            let mut pilha = vec![copia];
            while let Some(id) = pilha.pop() {
                if ui.get::<ImageView>(id).is_some_and(|v| v.picture().is_some()) {
                    return true;
                }
                pilha.extend(ui.children(id).iter().copied());
            }
            false
        })
    };
    assert!(esperar(ui, imagem_na_citacao), "a miniatura na citação");
    let citacao = lugar(ui, na_linha(ui, &c, 0, c.pnlCitacaoOutro.id));
    let (foto, _) = foto_da_citacao(ui, &c).expect("a foto da citação");
    let pecas = lugar(ui, foto);
    assert!(
        pecas.x >= citacao.x && pecas.right() <= citacao.right() + 0.5 && pecas.bottom() <= citacao.bottom() + 0.5,
        "a imagem dentro da citação: {pecas:?} {citacao:?}"
    );
    assert!(
        pecas.width > 300.0,
        "a panorâmica vai até onde a citação deixa: {pecas:?}"
    );
}

/// A foto da citação, na cópia da peça do nível 1 da linha 0, e se a miniatura já está nela.
fn foto_da_citacao(ui: &Ui, c: &FrmChatComponents) -> Option<(ComponentId, bool)> {
    let lugar_das_pecas = na_linha(ui, c, 0, c.lytAnexosCitacaoOutro.id);
    let copia = ui.children(lugar_das_pecas).first().copied()?;
    let foto = ui.children(copia).first().copied()?;
    let mut pilha = vec![foto];
    while let Some(id) = pilha.pop() {
        if ui.get::<ImageView>(id).is_some_and(|v| v.picture().is_some()) {
            return Some((foto, true));
        }
        pilha.extend(ui.children(id).iter().copied());
    }
    Some((foto, false))
}

/// Na resposta a uma imagem (a citada não está carregada no chat e a bolha só tem o texto), a
/// miniatura que chega aparece na citação, e o clique nela abre o visualizador com a imagem da
/// citada.
#[test]
fn a_imagem_da_citada_chega_na_resposta_e_o_clique_abre_o_visualizador() {
    let cenario = cenario(|downloads, pasta| {
        let id = guardar_a_paisagem(downloads, pasta);
        let original = mensagem(360, EU, "Ana", 40, vec![imagem(1, &id)]);
        vec![citando(
            mensagem(363, BRUNO, "Bruno", 43, vec![texto(1, "Que lugar lindo!")]),
            1,
            &original,
        )]
    });
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (_, c) = abrir_o_chat(ui, &cenario);
    mostrar_a_linha(ui, &c, 0);
    assert_eq!(
        niveis_na_linha(ui, &c, 0),
        [Nivel {
            pecas: 1,
            ..nivel(format!("Ana · {}", hora(40)), "")
        }]
    );
    assert_eq!(proprio_na_linha(ui, &c, 0), ("Que lugar lindo!".to_owned(), 0));
    assert!(
        esperar(ui, |ui| foto_da_citacao(ui, &c).is_some_and(|(_, pronta)| pronta)),
        "a miniatura chega na citação"
    );
    let (foto, _) = foto_da_citacao(ui, &c).expect("a foto da citação");
    assert!(ui.click(foto), "o clique na foto da citação");
    assert!(
        esperar(ui, |ui| conversa::telas::visualizador::ligacao::aberto(ui).is_some()),
        "o visualizador abre na imagem da citada"
    );
}

/// A citada com o id ≤ 0 (a marca da minha ainda saindo, que o servidor não manda) fica de fora:
/// a cadeia para no nível de cima, e o `local:` dela não vira arquivo nenhum (nem peça).
#[test]
fn a_citada_com_o_id_local_fica_de_fora_e_o_local_nao_abre() {
    let cenario = cenario(|_, pasta| {
        let caminho = pasta.join("segredo.bmp");
        std::fs::write(&caminho, paisagem(40, 30)).expect("o arquivo do teste");
        let local = mensagem(
            0,
            EU,
            "Ana",
            50,
            vec![json!({"ordem": 1, "tipo": 2, "conteudo": format!("local:{}", caminho.display())})],
        );
        let de_cima = citando(mensagem(370, BRUNO, "Bruno", 51, vec![texto(1, "De cima")]), 2, &local);
        vec![
            citando(
                mensagem(371, BRUNO, "Bruno", 52, vec![texto(1, "De cima")]),
                2,
                &de_cima,
            ),
            citando(mensagem(372, BRUNO, "Bruno", 53, vec![texto(1, "Direto")]), 2, &local),
        ]
    });
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (_, c) = abrir_o_chat(ui, &cenario);
    mostrar_a_linha(ui, &c, 0);
    assert_eq!(
        niveis_na_linha(ui, &c, 0),
        [nivel(format!("Encaminhado de Bruno · {}", hora(51)), "De cima")],
        "o nível 2, com o id 0, fica de fora"
    );
    assert_eq!(niveis_na_linha(ui, &c, 1), [], "a citada com o id 0 não vira citação");
    assert_eq!(proprio_na_linha(ui, &c, 1), ("Direto".to_owned(), 0));
    assert_eq!(miniaturas_de_arquivo(ui), 0, "o local: da citada não abre");
}

/// Quantas miniaturas a tela guardou (o `local:` da citada não pode virar uma).
fn miniaturas_de_arquivo(ui: &Ui) -> usize {
    ui.extension_ref::<conversa::telas::chat::miniaturas::Miniaturas>()
        .map_or(0, |m| m.quantas())
}

// --- As fotos ---

fn pasta_das_fotos() -> PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

fn mouse(posicao: PointF, botao: PointerButton) -> PointerEvent {
    PointerEvent {
        position: posicao,
        button: botao,
        click_count: 1,
        ..PointerEvent::default()
    }
}

fn meio(ui: &Ui, id: ComponentId) -> PointF {
    let r = lugar(ui, id);
    PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0)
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

fn foto(h: &mut aylis::headless::Headless, nome: &str) {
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

/// As fotos da citação recursiva (`citacao-<prefixo>-*.png`): os 2 níveis, os 5, a oculta, a
/// imagem encaminhada, e a faixa do "Responder", o menu do campo, o do "+" e a gravação com a
/// citação de 5 níveis na lista. `CONVERSA_FOTOS_PREFIXO` separa as de antes das de depois.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_da_citacao_recursiva() {
    let prefixo = std::env::var("CONVERSA_FOTOS_PREFIXO").unwrap_or_else(|_| "depois".to_owned());
    let nome = |n: &str| format!("citacao-{prefixo}-{n}.png");
    {
        let cenario = cenario(|_, _| vec![dois_niveis(), seis_niveis()]);
        let mut h = conversa::app_com(cenario.nucleo.clone())
            .expect("o app abre")
            .headless();
        let (principal, c) = abrir_o_chat(&mut h.ui, &cenario);
        mostrar_a_linha(&mut h.ui, &c, 0);
        foto(&mut h, &nome("2-e-5-niveis"));
        mostrar_a_linha(&mut h.ui, &c, 1);
        foto(&mut h, &nome("5-niveis"));
        // A faixa do "Responder" acima do campo, o menu do campo, o do "+" e a gravação.
        let bolha = [c.pnlBolhaOutro.id, c.pnlBolhaPropria.id]
            .into_iter()
            .map(|m| na_linha(&h.ui, &c, 1, m))
            .find(|&id| visivel(&h.ui, id))
            .expect("a bolha");
        let ponto = meio(&h.ui, bolha);
        clicar_com(&mut h.ui, principal, ponto, PointerButton::Secondary);
        if aylis::controls::Popover::is_open(&h.ui, c.popAcoesMensagem.id) {
            foto(&mut h, &nome("menu"));
            if h.ui.click(c.btnResponderMensagem.id) {
                h.ui.process_posted();
                let _ = esperar(&mut h.ui, |ui| c.pnlRespondendoMensagem.visible(ui));
            }
        }
        foto(&mut h, &nome("faixa-do-responder"));
        let campo = meio(&h.ui, c.memMensagem.id);
        clicar_com(&mut h.ui, principal, campo, PointerButton::Secondary);
        foto(&mut h, &nome("menu-do-campo"));
        tecla(&mut h.ui, principal, Key::Escape);
        let canto = lugar(&h.ui, c.btnAnexar.id);
        aylis::controls::PopupMenu::popup(&mut h.ui, c.pmnMais.id, PointF::new(canto.x, canto.y));
        foto(&mut h, &nome("menu-do-mais"));
        tecla(&mut h.ui, principal, Key::Escape);
        let p = meio(&h.ui, c.btnGravar.id);
        h.ui.pointer_down(principal, mouse(p, PointerButton::Primary));
        h.ui.process_posted();
        h.ui.advance(0.5);
        foto(&mut h, &nome("gravando"));
        h.ui.pointer_up(principal, mouse(p, PointerButton::Primary));
        h.ui.process_posted();
    }
    {
        let cenario = cenario(|_, _| {
            vec![
                oculta_no_nivel(330, 1),
                oculta_no_nivel(340, 3),
                oculta_no_nivel(350, 5),
            ]
        });
        let mut h = conversa::app_com(cenario.nucleo.clone())
            .expect("o app abre")
            .headless();
        let (_, c) = abrir_o_chat(&mut h.ui, &cenario);
        mostrar_a_linha(&mut h.ui, &c, 0);
        foto(&mut h, &nome("ocultas"));
    }
    {
        let cenario = cenario(|downloads, pasta| {
            let id = guardar_a_paisagem(downloads, pasta);
            let original = mensagem(360, EU, "Ana", 40, vec![imagem(1, &id)]);
            vec![
                citando(
                    mensagem(361, BRUNO, "Bruno", 41, vec![imagem(1, &id), texto(2, "Olha a praia!")]),
                    2,
                    &original,
                ),
                citando(mensagem(362, EU, "Ana", 42, vec![texto(1, "Que lugar lindo!")]), 1, &{
                    let mut m = mensagem(361, BRUNO, "Bruno", 41, vec![imagem(1, &id), texto(2, "Olha a praia!")]);
                    m["mensagem_referencia"] = referencia(2, &original);
                    m
                }),
            ]
        });
        let mut h = conversa::app_com(cenario.nucleo.clone())
            .expect("o app abre")
            .headless();
        let (_, c) = abrir_o_chat(&mut h.ui, &cenario);
        mostrar_a_linha(&mut h.ui, &c, 0);
        foto(&mut h, &nome("encaminhada-com-imagem"));
    }
}
