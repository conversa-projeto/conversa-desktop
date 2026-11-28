//! Teste da ordem dos conteúdos na bolha (registro `2026-11-27-H0`; W `BolhaPadrao.vue` e
//! `MessageContent.vue`, que mostram os conteúdos um depois do outro): a mensagem com o texto
//! entre as imagens mostra os blocos na ordem do `ordem`, intercalados, e não junta os textos em
//! cima. Sem janela de verdade, com o banco em memória e o servidor, o armazenamento e o socket
//! falsos (nada sai da máquina).
//!
//! - a do Bruno, [imagem, "Algo aqui", imagem] (como a mensagem 23 do banco de desenvolvimento);
//! - a minha, ["MENSAGEM 1", imagem, "MENSAGEM", imagem] (como a 24).

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, Ui};
use conversa::generated::{FrmChatComponents, Layout, Markdown, Panel};
use conversa::telas::chat::ligacao as chat;
use conversa_banco::Banco;
use conversa_dados::{COTA_PADRAO, CacheDeAnexos, ConfigDoNucleo, Nucleo, resumir};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{DownloadsFalsos, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-da-ordem";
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

/// Um BMP de 24 bits de uma cor só.
fn bmp(largura: u32, altura: u32, cor: [u8; 3]) -> Vec<u8> {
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
    for _ in 0..altura {
        let inicio = b.len();
        for _ in 0..largura {
            b.extend_from_slice(&[cor[2], cor[1], cor[0]]);
        }
        b.resize(inicio + linha as usize, 0);
    }
    b
}

fn texto(id: i64, ordem: i32, texto: &str) -> serde_json::Value {
    serde_json::json!({"id": id, "ordem": ordem, "tipo": 1, "conteudo": texto})
}

fn imagem(id: i64, ordem: i32, identificador: &str) -> serde_json::Value {
    serde_json::json!({"id": id, "ordem": ordem, "tipo": 2, "conteudo": identificador, "nome": "foto.bmp", "extensao": "bmp"})
}

/// Uma mensagem da direta no formato do `GET /mensagens`, no minuto `id` da hora.
fn mensagem(id: i64, remetente_id: i64, conteudos: Vec<serde_json::Value>) -> serde_json::Value {
    let nome = if remetente_id == EU { "Ana" } else { "Bruno" };
    serde_json::json!({
        "id": id,
        "remetente_id": remetente_id,
        "remetente": nome,
        "conversa_id": DIRETA,
        "inserida": format!("2026-11-27T14:{:02}:00.000Z", id),
        "recebida": true,
        "visualizada": true,
        "conteudos": conteudos,
    })
}

/// O servidor falso: a lista da *fixture*, os contatos, a direta 42 com as duas mensagens e o
/// download das imagens ([`DownloadsFalsos`]).
async fn subir(pasta: &Path) -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    let downloads = DownloadsFalsos::novo(&http);
    let guardar = |nome: &str, bytes: Vec<u8>| {
        let caminho = pasta.join(nome);
        std::fs::write(&caminho, &bytes).expect("o arquivo do teste");
        let (id, _) = resumir(&caminho).expect("o resumo");
        downloads.guardar(&id, bytes);
        id
    };
    let azul = guardar("azul.bmp", bmp(200, 120, [40, 90, 220]));
    let verde = guardar("verde.bmp", bmp(160, 160, [40, 180, 90]));
    let mensagens = Arc::new(Mutex::new(vec![
        mensagem(
            1,
            BRUNO,
            vec![
                imagem(9011, 1, &azul),
                texto(9012, 2, "Algo aqui"),
                imagem(9013, 3, &verde),
            ],
        ),
        mensagem(
            2,
            EU,
            vec![
                texto(9021, 1, "MENSAGEM 1"),
                imagem(9022, 2, &azul),
                texto(9023, 3, "MENSAGEM"),
                imagem(9024, 4, &verde),
            ],
        ),
    ]));
    let contatos = r#"[
        {"id":7,"nome":"Ana Souza","login":"ana.souza"},
        {"id":8,"nome":"Bruno Lima","login":"bruno"}
    ]"#;
    http.despachar(move |r| {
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
    });
    http
}

/// O núcleo com o banco em memória, o cache na `pasta`, o servidor e o socket falsos e a sessão
/// da Ana (7).
fn nucleo_na_conta(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    http: &ServidorHttpFalso,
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
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    let config = ServerConfig::a_partir_de(&http.url("/")).expect("endereço");
    nucleo.servidor().salvar(config).expect("servidor");
    http.responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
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

fn parte(ui: &Ui, c: &FrmChatComponents, i: usize, modelo: ComponentId) -> Option<ComponentId> {
    VirtualList::part(ui, c.lstMensagens.id, i, modelo)
}

/// Um bloco da bolha, como aparece.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Bloco {
    Texto(String),
    Imagem,
}

/// Os blocos da bolha da linha `i`, de cima para baixo: o texto de cima (o `Markdown` da bolha), se
/// estiver à mostra, e as cópias da peça à mostra (o modelo fica escondido), cada uma com o trecho
/// de texto (o último filho da peça) ou a imagem (o primeiro). Confere também que cada bloco fica
/// embaixo do de antes.
fn blocos(ui: &Ui, c: &FrmChatComponents, i: usize, minha: bool) -> Vec<Bloco> {
    let (texto, anexos, modelo) = if minha {
        (c.mdTextoPropria.id, c.lytAnexosPropria.id, c.lytPecaPropria.id)
    } else {
        (c.mdTextoOutro.id, c.lytAnexosOutro.id, c.lytPecaOutro.id)
    };
    let (Some(texto), Some(lugar), Some(modelo)) =
        (parte(ui, c, i, texto), parte(ui, c, i, anexos), parte(ui, c, i, modelo))
    else {
        return Vec::new();
    };
    let mut achados: Vec<(f32, Bloco)> = Vec::new();
    let md = Markdown { id: texto };
    if md.visible(ui) && !md.text(ui).is_empty() {
        let y = ui.absolute_rect(texto).map_or(0.0, |r| r.y);
        achados.push((y, Bloco::Texto(md.text(ui))));
    }
    if (Layout { id: lugar }).visible(ui) {
        for copia in ui.children(lugar).iter().copied() {
            if copia == modelo || !(Layout { id: copia }).visible(ui) {
                continue;
            }
            let filhos = ui.children(copia).to_vec();
            let (Some(&foto), Some(&trecho)) = (filhos.first(), filhos.last()) else {
                continue;
            };
            let trecho = Markdown { id: trecho };
            let (id, bloco) = if trecho.visible(ui) {
                (trecho.id, Bloco::Texto(trecho.text(ui)))
            } else if (Panel { id: foto }).visible(ui) {
                (foto, Bloco::Imagem)
            } else {
                continue;
            };
            let y = ui.absolute_rect(id).map_or(0.0, |r| r.y);
            achados.push((y, bloco));
        }
    }
    for par in achados.windows(2) {
        assert!(par[1].0 > par[0].0, "cada bloco embaixo do de antes: {achados:?}");
    }
    achados.into_iter().map(|(_, b)| b).collect()
}

#[test]
fn os_conteudos_aparecem_na_ordem_intercalados() {
    let rt = runtime();
    let pasta = tempfile::tempdir().expect("pasta");
    let http = rt.block_on(subir(pasta.path()));
    let socket = SocketFalso::novo();
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &http, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, &nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(
        esperar(ui, |ui| c.lstMensagens.item_count(ui) == 2),
        "as duas mensagens"
    );

    // A do Bruno: a imagem, o texto e a outra imagem, nessa ordem.
    let esperado = vec![Bloco::Imagem, Bloco::Texto("Algo aqui".into()), Bloco::Imagem];
    assert!(
        esperar(ui, |ui| blocos(ui, &c, 0, false) == esperado),
        "a [imagem, texto, imagem] na ordem: {:?}",
        blocos(ui, &c, 0, false)
    );

    // A minha: cada texto no lugar dele, entre as imagens (não "MENSAGEM 1\nMENSAGEM" em cima).
    let esperado = vec![
        Bloco::Texto("MENSAGEM 1".into()),
        Bloco::Imagem,
        Bloco::Texto("MENSAGEM".into()),
        Bloco::Imagem,
    ];
    assert!(
        esperar(ui, |ui| blocos(ui, &c, 1, true) == esperado),
        "a [texto, imagem, texto, imagem] na ordem: {:?}",
        blocos(ui, &c, 1, true)
    );
}
