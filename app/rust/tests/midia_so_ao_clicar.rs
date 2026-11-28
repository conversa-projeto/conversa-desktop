//! Teste da 4.22 (`TODO.md`, FC-414, MSG-18; doc 03 §7.10; W `MessageContent.vue`, o
//! `deveBloquear`/`liberar`; K `rede/EconomiaDados.kt`): com a mídia só ao clicar ligada, as imagens
//! e os vídeos recebidos não baixam até o clique, sem janela de verdade, com o banco em memória, o
//! cache numa pasta temporária, o decodificador de vídeo falso do `conversa-midia` e o servidor, o
//! armazenamento e o socket falsos (nada sai da máquina).
//!
//! - a imagem sozinha e a da bolha com texto mostram "Clique para abrir"; o vídeo, "Clique para
//!   carregar", sem o "play"; nenhum download até o clique;
//! - o clique baixa e mostra (sem abrir o visualizador); o clique seguinte abre;
//! - sem a opção, tudo baixa ao aparecer, como antes; a mídia que já está na memória não espera o
//!   clique quando a opção liga;
//! - a chave "Baixar imagens e vídeos só ao clicar" das Configurações (Servidor › Dados deste
//!   computador) liga e desliga a opção no núcleo, que vale na hora no chat e fica gravada nas
//!   preferências para a próxima abertura.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::controls::{ImageView, ScrollAlign, VirtualList};
use aylis::core::{ComponentId, Key, KeyEvent, Modifiers, Ui};
use conversa::generated::{FrmChatComponents, FrmConfiguracoesComponents, Icon, Label, Layout, Panel};
use conversa::telas::chat::ligacao as chat;
use conversa::telas::configuracoes::ligacao as configuracoes;
use conversa::telas::visualizador::ligacao as visualizador;
use conversa::telas::visualizador_video::ligacao as visualizador_video;
use conversa_banco::Banco;
use conversa_dados::{AnexoLocal, COTA_PADRAO, CacheDeAnexos, ConfigDoEnvio, ConfigDoNucleo, Nucleo, resumir};
use conversa_midia::{registrar_o_video_falso, video_falso};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{
    AnexosFalsos, DownloadsFalsos, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia,
};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-da-midia-so-ao-clicar";
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;
/// As mensagens da direta, uma por linha da lista (na ordem dos ids).
const QUANTAS: usize = 3;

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

/// Um BMP de 24 bits de uma cor só, com uma faixa (o formato mais simples de escrever à mão).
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
    for y in 0..altura {
        let inicio = b.len();
        for x in 0..largura {
            let [r, g, bl] = if (x / 40 + y / 40) % 2 == 0 {
                cor
            } else {
                [240, 240, 240]
            };
            b.extend_from_slice(&[bl, g, r]);
        }
        b.resize(inicio + linha as usize, 0);
    }
    b
}

fn identificador_de(pasta: &Path, nome: &str, bytes: &[u8]) -> String {
    let caminho = pasta.join(nome);
    std::fs::write(&caminho, bytes).expect("o arquivo do teste");
    resumir(&caminho).expect("o resumo").0
}

fn texto(id: i64, ordem: i32, texto: &str) -> serde_json::Value {
    serde_json::json!({"id": id, "ordem": ordem, "tipo": 1, "conteudo": texto})
}

fn imagem(id: i64, ordem: i32, identificador: &str, nome: &str) -> serde_json::Value {
    serde_json::json!({"id": id, "ordem": ordem, "tipo": 2, "conteudo": identificador, "nome": nome, "extensao": "bmp"})
}

fn video(id: i64, ordem: i32, identificador: &str, nome: &str) -> serde_json::Value {
    serde_json::json!({"id": id, "ordem": ordem, "tipo": 3, "conteudo": identificador, "nome": nome, "extensao": "mp4"})
}

/// Uma mensagem do Bruno na direta no formato do `GET /mensagens`, no minuto `id` da hora.
fn mensagem(id: i64, conteudos: Vec<serde_json::Value>) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "remetente_id": BRUNO,
        "remetente": "Bruno",
        "conversa_id": DIRETA,
        "inserida": format!("2026-11-15T11:{:02}:00.000Z", id),
        "recebida": true,
        "visualizada": true,
        "conteudos": conteudos,
    })
}

/// A mídia do teste, no armazenamento falso.
struct Midia {
    /// A imagem sozinha (a mensagem 1).
    praia: String,
    /// A imagem com o texto (a 2).
    mata: String,
    /// O vídeo com o texto (a 3).
    gol: String,
}

struct Servidor {
    http: ServidorHttpFalso,
    midia: Midia,
}

impl Servidor {
    async fn subir(pasta: &Path) -> Self {
        let http = ServidorHttpFalso::subir().await;
        let downloads = DownloadsFalsos::novo(&http);
        let anexos = AnexosFalsos::novo(&http);
        let guardar = |nome: &str, bytes: Vec<u8>| {
            let id = identificador_de(pasta, nome, &bytes);
            downloads.guardar(&id, bytes);
            id
        };
        let midia = Midia {
            praia: guardar("praia.bmp", bmp(400, 300, [40, 120, 200])),
            mata: guardar("mata.bmp", bmp(300, 400, [40, 150, 70])),
            gol: guardar("gol.mp4", video_falso(1280, 720, 12.5).into_bytes()),
        };
        let lista = serde_json::Value::from(vec![
            mensagem(1, vec![imagem(9001, 1, &midia.praia, "praia.bmp")]),
            mensagem(
                2,
                vec![texto(9002, 1, "Olha a mata"), imagem(9012, 2, &midia.mata, "mata.bmp")],
            ),
            mensagem(
                3,
                vec![texto(9003, 1, "E o gol"), video(9013, 2, &midia.gol, "gol.mp4")],
            ),
        ])
        .to_string();
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        http.despachar({
            let downloads = downloads.clone();
            move |r| {
                // O envio da minha fica parado: a otimista fica (o arquivo do computador).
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
                        Some(RespostaFalsa::json(200, &lista))
                    }
                    ("POST", "/api/conversa/digitando") => Some(RespostaFalsa::json(200, "{}")),
                    ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                    ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                    ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                    _ => sincronizacao_vazia(r),
                }
            }
        });
        Self { http, midia }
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

/// Tudo o que um teste usa. Os campos saem na ordem em que estão: o núcleo antes do runtime.
struct Cenario {
    nucleo: Nucleo,
    _socket: Arc<SocketFalso>,
    servidor: Servidor,
    pasta: tempfile::TempDir,
    rt: tokio::runtime::Runtime,
}

impl Cenario {
    /// Com a mídia só ao clicar `ligada` (pelo núcleo, como a tela das Configurações vai fazer).
    fn montar(ligada: bool) -> Self {
        registrar_o_video_falso();
        let rt = runtime();
        let pasta = tempfile::tempdir().expect("pasta");
        let servidor = rt.block_on(Servidor::subir(pasta.path()));
        let socket = SocketFalso::novo();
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
                banco: Some(Arc::new(Banco::em_memoria().expect("banco"))),
                cache_de_anexos: Some(Arc::new(
                    CacheDeAnexos::abrir(pasta.path().join("cache"), COTA_PADRAO).expect("o cache"),
                )),
                http: ConfigHttp {
                    repetir_apos: Vec::new(),
                    ..ConfigHttp::default()
                },
                abrir_socket: Some(Arc::clone(&socket) as Arc<dyn AbrirSocket>),
                envio: ConfigDoEnvio {
                    primeira_espera: Duration::from_secs(3600),
                    espera_maxima: Duration::from_secs(3600),
                },
                ..ConfigDoNucleo::default()
            },
        )
        .expect("núcleo");
        nucleo.definir_midia_so_ao_clicar(ligada);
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
        Self {
            nucleo,
            _socket: socket,
            servidor,
            pasta,
            rt,
        }
    }

    /// Nenhum download da mídia ainda.
    fn nada_baixado(&self) -> bool {
        let m = &self.servidor.midia;
        [&m.praia, &m.mata, &m.gol]
            .iter()
            .all(|id| self.servidor.pedidos_de(id) == 0)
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

/// Espera a linha `i` ficar `pronto`, rolando até ela a cada volta (a lista só faz as linhas que
/// aparecem).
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

/// Deixa o que está no caminho chegar à tela (para conferir que algo **não** acontece).
fn deixar_andar(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < Duration::from_millis(300) {
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn abrir_o_chat(ui: &mut Ui, nucleo: &Nucleo) -> FrmChatComponents {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(
        esperar(ui, |ui| usize::try_from(c.lstMensagens.item_count(ui)).unwrap_or(0)
            == QUANTAS),
        "as três mensagens"
    );
    c
}

fn parte(ui: &Ui, c: &FrmChatComponents, i: usize, modelo: ComponentId) -> Option<ComponentId> {
    VirtualList::part(ui, c.lstMensagens.id, i, modelo)
}

fn com_imagem(ui: &Ui, id: ComponentId) -> bool {
    ui.get::<ImageView>(id).is_some_and(|i| i.picture().is_some())
}

fn visivel(ui: &Ui, id: ComponentId) -> bool {
    Layout { id }.visible(ui)
}

/// A imagem sozinha da linha 0: o painel, a imagem, o ícone e o "Clique para abrir".
#[derive(Debug, Clone, Copy)]
struct Sozinha {
    painel: ComponentId,
    imagem: ComponentId,
    icone: ComponentId,
    clique: ComponentId,
}

fn sozinha(ui: &Ui, c: &FrmChatComponents) -> Option<Sozinha> {
    Some(Sozinha {
        painel: parte(ui, c, 0, c.pnlImagemOutro.id)?,
        imagem: parte(ui, c, 0, c.imgImagemOutro.id)?,
        icone: parte(ui, c, 0, c.icoImagemOutro.id)?,
        clique: parte(ui, c, 0, c.lblCliqueImagemOutro.id)?,
    })
    .filter(|s| Panel { id: s.painel }.visible(ui))
}

/// A foto da bolha com texto na linha `i` (a primeira cópia da peça à mostra): o painel, a imagem,
/// o ícone, o "play" e o rótulo do clique.
#[derive(Debug, Clone, Copy)]
struct Foto {
    painel: ComponentId,
    imagem: ComponentId,
    icone: ComponentId,
    play: ComponentId,
    clique: ComponentId,
}

fn foto(ui: &Ui, c: &FrmChatComponents, i: usize) -> Option<Foto> {
    let lugar = parte(ui, c, i, c.lytAnexosOutro.id)?;
    let modelo = parte(ui, c, i, c.lytPecaOutro.id)?;
    let copia = ui
        .children(lugar)
        .iter()
        .copied()
        .find(|&copia| copia != modelo && Layout { id: copia }.visible(ui))?;
    let painel = *ui.children(copia).first()?;
    let filhos = ui.children(painel);
    Some(Foto {
        painel,
        imagem: *filhos.first()?,
        icone: *filhos.get(1)?,
        play: *filhos.get(2)?,
        clique: *filhos.get(3)?,
    })
}

fn clicar(ui: &mut Ui, id: ComponentId) {
    assert!(ui.click(id), "o clique chegou");
    ui.process_posted();
    ui.update_layout();
}

#[test]
fn com_a_opcao_a_imagem_e_o_video_esperam_o_clique_e_o_clique_baixa() {
    let s = Cenario::montar(true);
    assert!(s.nucleo.midia_so_ao_clicar());
    let mut app = conversa::app_com(s.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &s.nucleo);
    let m = &s.servidor.midia;

    // A imagem sozinha: o ícone e "Clique para abrir", sem a imagem.
    assert!(
        esperar_na_linha(ui, &c, 0, |ui| sozinha(ui, &c).is_some_and(|s| visivel(ui, s.clique))),
        "a imagem sozinha espera o clique"
    );
    let imagem = sozinha(ui, &c).expect("a imagem sozinha");
    assert_eq!(Label { id: imagem.clique }.text(ui), "Clique para abrir");
    assert!(Icon { id: imagem.icone }.visible(ui) && !com_imagem(ui, imagem.imagem));
    assert_eq!(Panel { id: imagem.painel }.hint(ui), "Clique para abrir");

    // A da bolha com texto: o mesmo.
    assert!(
        esperar_na_linha(ui, &c, 1, |ui| foto(ui, &c, 1).is_some_and(|f| visivel(ui, f.clique))),
        "a imagem com o texto espera o clique"
    );
    let mata = foto(ui, &c, 1).expect("a foto");
    assert_eq!(Label { id: mata.clique }.text(ui), "Clique para abrir");
    assert!(!com_imagem(ui, mata.imagem) && !visivel(ui, mata.play));

    // O vídeo: "Clique para carregar", sem o "play" e sem o quadro.
    assert!(
        esperar_na_linha(ui, &c, 2, |ui| foto(ui, &c, 2).is_some_and(|f| visivel(ui, f.clique))),
        "o vídeo espera o clique"
    );
    let gol = foto(ui, &c, 2).expect("a foto do vídeo");
    assert_eq!(Label { id: gol.clique }.text(ui), "Clique para carregar");
    assert_eq!(Panel { id: gol.painel }.hint(ui), "Clique para carregar");
    assert!(!com_imagem(ui, gol.imagem) && !visivel(ui, gol.play) && Icon { id: gol.icone }.visible(ui));

    // Nada baixou só por mostrar.
    deixar_andar(ui);
    assert!(s.nada_baixado(), "nada baixa antes do clique");

    // O clique na imagem sozinha baixa e mostra, sem abrir o visualizador; o seguinte abre.
    assert!(esperar_na_linha(ui, &c, 0, |ui| sozinha(ui, &c).is_some()));
    clicar(ui, sozinha(ui, &c).expect("a imagem sozinha").painel);
    assert!(
        esperar_na_linha(ui, &c, 0, |ui| sozinha(ui, &c).is_some_and(|s| com_imagem(
            ui, s.imagem
        ) && !visivel(
            ui, s.clique
        ))),
        "o clique traz a imagem"
    );
    deixar_andar(ui);
    assert!(visualizador::aberto(ui).is_none(), "o primeiro clique só baixa");
    assert_eq!(s.servidor.pedidos_de(&m.praia), 1);
    assert_eq!(
        s.servidor.pedidos_de(&m.mata) + s.servidor.pedidos_de(&m.gol),
        0,
        "só a clicada"
    );

    // O clique na da bolha com texto.
    assert!(esperar_na_linha(ui, &c, 1, |ui| foto(ui, &c, 1).is_some()));
    clicar(ui, foto(ui, &c, 1).expect("a foto").painel);
    assert!(
        esperar_na_linha(ui, &c, 1, |ui| foto(ui, &c, 1).is_some_and(|f| com_imagem(
            ui, f.imagem
        ) && !visivel(
            ui, f.clique
        ))),
        "o clique traz a imagem com o texto"
    );
    assert_eq!(s.servidor.pedidos_de(&m.mata), 1);

    // O clique no vídeo: o primeiro quadro e o "play", sem abrir o visualizador de vídeo.
    assert!(esperar_na_linha(ui, &c, 2, |ui| foto(ui, &c, 2).is_some()));
    clicar(ui, foto(ui, &c, 2).expect("a foto do vídeo").painel);
    assert!(
        esperar_na_linha(ui, &c, 2, |ui| foto(ui, &c, 2).is_some_and(|f| com_imagem(
            ui, f.imagem
        ) && visivel(
            ui, f.play
        ) && !visivel(
            ui, f.clique
        ))),
        "o clique traz o primeiro quadro"
    );
    deixar_andar(ui);
    assert!(visualizador_video::aberto(ui).is_none(), "o primeiro clique só carrega");
    assert_eq!(s.servidor.pedidos_de(&m.gol), 1);

    // O segundo clique na imagem liberada abre o visualizador (a galeria dele mostra as
    // miniaturas, como no web: o bloqueio é só da bolha).
    assert!(esperar_na_linha(ui, &c, 0, |ui| sozinha(ui, &c).is_some()));
    clicar(ui, sozinha(ui, &c).expect("a imagem sozinha").painel);
    assert!(
        esperar(ui, |ui| visualizador::aberto(ui).is_some()),
        "o segundo clique abre o visualizador"
    );
    visualizador::fechar(ui);
}

#[test]
fn sem_a_opcao_baixa_ao_aparecer_e_o_que_esta_na_memoria_nao_espera() {
    let s = Cenario::montar(false);
    let mut app = conversa::app_com(s.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &s.nucleo);

    // Sem a opção (o padrão): a imagem e o vídeo chegam sem clique, sem o rótulo.
    assert!(
        esperar_na_linha(ui, &c, 0, |ui| sozinha(ui, &c).is_some_and(|s| com_imagem(
            ui, s.imagem
        ) && !visivel(
            ui, s.clique
        ))),
        "a imagem sozinha sem clique"
    );
    assert!(
        esperar_na_linha(ui, &c, 2, |ui| foto(ui, &c, 2).is_some_and(|f| com_imagem(
            ui, f.imagem
        ) && visivel(
            ui, f.play
        ) && !visivel(
            ui, f.clique
        ))),
        "o vídeo sem clique"
    );
    assert_eq!(
        Panel {
            id: sozinha(ui, &c).map_or(c.pnlImagemOutro.id, |s| s.painel)
        }
        .hint(ui),
        "Abrir a imagem"
    );

    // A opção ligada agora: o que já está na memória não gasta a rede e fica à mostra, no chat
    // aberto de novo (as linhas feitas do zero).
    s.nucleo.definir_midia_so_ao_clicar(true);
    chat::fechar(ui);
    chat::abrir(ui, &s.nucleo, DIRETA).expect("o chat de novo");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(esperar(ui, |ui| usize::try_from(c.lstMensagens.item_count(ui))
        .unwrap_or(0)
        == QUANTAS));
    assert!(
        esperar_na_linha(ui, &c, 0, |ui| sozinha(ui, &c).is_some_and(|s| com_imagem(
            ui, s.imagem
        ) && !visivel(
            ui, s.clique
        ))),
        "a da memória fica à mostra"
    );
    assert!(
        esperar_na_linha(ui, &c, 2, |ui| foto(ui, &c, 2).is_some_and(|f| com_imagem(
            ui, f.imagem
        ) && visivel(
            ui, f.play
        ) && !visivel(
            ui, f.clique
        ))),
        "o quadro do vídeo na memória fica à mostra"
    );
    deixar_andar(ui);
    let m = &s.servidor.midia;
    assert_eq!(s.servidor.pedidos_de(&m.praia), 1, "sem baixar de novo");
    assert_eq!(s.servidor.pedidos_de(&m.gol), 1, "nem o vídeo");
}

#[test]
fn a_minha_otimista_nao_espera_o_clique() {
    let s = Cenario::montar(true);
    let mut app = conversa::app_com(s.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &s.nucleo);

    // A imagem que sai do computador (o `localUrl` do web): não gasta a rede, e por isso não espera.
    let caminho = s.pasta.path().join("nova.bmp");
    std::fs::write(&caminho, bmp(320, 200, [200, 90, 40])).expect("a imagem do computador");
    let anexo = AnexoLocal::descrever(&caminho, false).expect("descreve");
    let envio = s.nucleo.envio().expect("com o banco, a fila").clone();
    s.rt.block_on(envio.enviar_com_anexos(DIRETA, "", vec![anexo]))
        .expect("na fila");
    assert!(
        esperar(ui, |ui| usize::try_from(c.lstMensagens.item_count(ui)).unwrap_or(0)
            == QUANTAS + 1),
        "a otimista na lista"
    );
    let i = QUANTAS;
    assert!(
        esperar_na_linha(ui, &c, i, |ui| {
            parte(ui, &c, i, c.imgImagemPropria.id).is_some_and(|img| com_imagem(ui, img))
                && parte(ui, &c, i, c.lblCliqueImagemPropria.id).is_some_and(|l| !visivel(ui, l))
        }),
        "a do computador à mostra, sem o clique"
    );

    // As recebidas continuam esperando.
    assert!(
        esperar_na_linha(ui, &c, 0, |ui| sozinha(ui, &c).is_some_and(|s| visivel(ui, s.clique))),
        "a recebida espera o clique"
    );
    deixar_andar(ui);
    assert!(s.nada_baixado(), "nada baixa");
}

/// As Configurações pelo Ctrl+, na janela principal, na aba Servidor (o quadro "Dados deste
/// computador").
fn abrir_o_servidor_das_configuracoes(ui: &mut Ui) -> FrmConfiguracoesComponents {
    let janela = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(janela).expect("abre");
    if let Some(base) = ui.control_mut(janela) {
        base.set_size(1100.0, 860.0);
    }
    ui.process_posted();
    ui.update_layout();
    ui.key_down(
        janela,
        KeyEvent {
            key: Key::Char(','),
            modifiers: Modifiers {
                ctrl: true,
                ..Modifiers::default()
            },
            ..KeyEvent::default()
        },
    );
    assert!(
        esperar(ui, |ui| configuracoes::aberto(ui).is_some()),
        "as Configurações abrem"
    );
    let c = configuracoes::aberto(ui).expect("as Configurações");
    clicar(ui, c.btnGrupoServidor.id);
    assert!(c.lytAbaServidor.visible(ui), "a aba Servidor à mostra");
    assert!(c.swtMidiaSoAoClicar.visible(ui), "a chave à mostra");
    c
}

/// A preferência gravada no disco (o arquivo que a próxima abertura lê).
fn gravada(pasta: &Path) -> bool {
    PreferenciasStore::abrir(pasta.join("preferencias.json"))
        .expect("preferências")
        .ler()
        .midia_so_ao_clicar
}

/// MSG-18: a chave das Configurações (Servidor › Dados deste computador) liga a mídia só ao
/// clicar no núcleo, que vale na hora no chat (nada baixa até o clique) e fica gravada para a
/// próxima abertura; a chave mostra o que está no núcleo a cada vez que a aba aparece.
#[test]
fn a_chave_das_configuracoes_liga_a_midia_so_ao_clicar_e_fica_gravada() {
    let s = Cenario::montar(false);
    let mut app = conversa::app_com(s.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_servidor_das_configuracoes(ui);
    assert_eq!(c.swtMidiaSoAoClicar.text(ui), "Baixar imagens e vídeos só ao clicar");
    assert!(!c.swtMidiaSoAoClicar.checked(ui), "desligada, como o núcleo");
    assert!(!s.nucleo.midia_so_ao_clicar());

    // Ligar: vale na hora no núcleo e chega ao arquivo das preferências (fora da tela).
    clicar(ui, c.swtMidiaSoAoClicar.id);
    assert!(c.swtMidiaSoAoClicar.checked(ui));
    assert!(s.nucleo.midia_so_ao_clicar(), "a chave liga no núcleo");
    let inicio = Instant::now();
    while !gravada(s.pasta.path()) {
        assert!(inicio.elapsed() < PRAZO, "a escolha não chegou às preferências");
        std::thread::sleep(Duration::from_millis(10));
    }

    // O comportamento mudou: no chat, a imagem espera o clique e nada baixa.
    let chat = abrir_o_chat(ui, &s.nucleo);
    assert!(
        esperar_na_linha(ui, &chat, 0, |ui| sozinha(ui, &chat)
            .is_some_and(|s| visivel(ui, s.clique))),
        "a imagem sozinha espera o clique"
    );
    assert_eq!(
        Label {
            id: sozinha(ui, &chat).expect("a imagem").clique
        }
        .text(ui),
        "Clique para abrir"
    );
    deixar_andar(ui);
    assert!(s.nada_baixado(), "nada baixa antes do clique");

    // A próxima abertura: outro núcleo com o mesmo arquivo começa com a chave ligada.
    let reaberto = Nucleo::montar(
        s.rt.handle().clone(),
        ConfigDoNucleo {
            preferencias: Some(Arc::new(
                PreferenciasStore::abrir(s.pasta.path().join("preferencias.json")).expect("preferências"),
            )),
            banco: Some(Arc::new(Banco::em_memoria().expect("banco"))),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("o núcleo reaberto");
    assert!(reaberto.midia_so_ao_clicar(), "volta ligada na próxima abertura");
    drop(reaberto);

    // A aba mostra o núcleo de novo a cada vez que aparece; desligar pela chave também grava.
    let c = abrir_o_servidor_das_configuracoes(ui);
    assert!(c.swtMidiaSoAoClicar.checked(ui), "ligada, como o núcleo");
    clicar(ui, c.swtMidiaSoAoClicar.id);
    assert!(!s.nucleo.midia_so_ao_clicar(), "a chave desliga no núcleo");
    let inicio = Instant::now();
    while gravada(s.pasta.path()) {
        assert!(inicio.elapsed() < PRAZO, "o desligado não chegou às preferências");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn pasta_das_fotos() -> PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// A foto das bolhas que esperam o clique (a imagem sozinha, a com o texto e o vídeo), desenhada
/// pelo renderizador da janela, fora da tela, com os servidores falsos (para a comparação visual,
/// 👤). Não roda com os outros testes:
/// `cargo test -p conversa --test midia_so_ao_clicar fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_da_midia_so_ao_clicar() {
    let s = Cenario::montar(true);
    let mut h = conversa::app_com(s.nucleo.clone()).expect("o app abre").headless();
    let c = abrir_o_chat(&mut h.ui, &s.nucleo);
    assert!(esperar_na_linha(&mut h.ui, &c, 2, |ui| foto(ui, &c, 2)
        .is_some_and(|f| visivel(ui, f.clique))));
    assert!(esperar(&mut h.ui, |ui| foto(ui, &c, 1).is_some_and(|f| visivel(ui, f.clique))));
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
    std::fs::write(fotos.join("midia-so-ao-clicar.png"), png).expect("a foto gravada");
}
