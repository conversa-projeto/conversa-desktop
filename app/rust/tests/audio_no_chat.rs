//! Teste da 4.8 (`TODO.md`, FC-405, ANX-10; W `AudioPlayerGravacao.vue`, `AudioPlayerArquivo.vue`,
//! `useAudioPlayer.ts` e o `somenteAudio` do `BolhaPadrao.vue`; K o "Áudio" do `ChatViewModel.kt`):
//! os áudios no chat, sem janela de verdade e sem som, com o banco em memória, o servidor, o
//! armazenamento e o socket falsos (nada sai da máquina) e o player do `AbridorFalso` (o teste faz o
//! som andar e terminar; o `tmrAudio` é disparado à mão).
//!
//! - o áudio de outra pessoa não ouvido fica com o botão verde; o *play* baixa para o cache (a roda
//!   no lugar do botão), toca, e o `POST /mensagem/reproduzir` vai uma vez; depois, o botão de
//!   sempre. O meu nunca é verde nem manda o `POST`;
//! - o tempo: o total do servidor antes de tocar, "atual / total" tocando e parado no meio; pausar,
//!   continuar, e só o áudio do player busca;
//! - um por vez: o outro áudio toma o lugar; no fim, o botão volta ao "Ouvir" e o tempo ao total
//!   (o que o player achou, sem o do servidor), e o `tmrAudio` desliga;
//! - sair da conversa para o áudio;
//! - o que não baixa e o que não abre avisam na faixa do chat;
//! - a bolha só de áudio não leva o texto nem a hora dela (a hora vai na linha do áudio); a de áudio
//!   com texto mostra os dois, na ordem dos conteúdos (o texto que vem antes do áudio fica em cima
//!   dele, como no web), e a hora no player e embaixo da bolha; o arquivo de áudio mostra o nome;
//! - a minha gravação ainda saindo toca o arquivo dela, sem baixar.
//!
//! E a transcrição embaixo de cada áudio (4.13, FC-409, ANX-12; W `TranscricaoAudio.vue`), com o
//! `PUT`/`GET /anexo/transcricao` e o `GET /recursos` do servidor falso:
//! - "Transcrever" desliga enquanto o pedido está no ar; "Transcrevendo..." com a roda, e o texto
//!   chega embaixo do áudio pela consulta;
//! - sem o transcritor (4.12), o botão some, e o já transcrito e o "processando" continuam;
//! - o erro do transcritor dá o "Tentar de novo" com o motivo embaixo; o 400 tira o botão e deixa o
//!   texto do servidor; a minha ainda saindo não tem.
//!
//! E a onda (4.19, FC-421; W `OndaAudio.vue`): com a `intensidade` que quem enviou mediu, a barra é a
//! onda (as alturas de 0 a 1, com o mínimo de 12%), e a duração aparece antes de tocar, sem baixar;
//! sem ela, a barra fina com o polegar.
//!
//! E os áudios em sequência (4.20, FC-425, ANX-19; W `tocarProximo`): o que termina toca o seguinte
//! da mesma mensagem e depois o primeiro da de baixo, que baixa e é marcado como ouvido; a mensagem
//! sem áudio para a sequência; o áudio pedido, tocado de novo ou pausado antes do tique não perde a
//! vez.
//!
//! E a bolha com tudo (a junção da rodada 2: os áudios da 4.8 com as imagens da 4.7 e os arquivos da
//! 4.10; registro `2026-11-15-11`): o texto, a gravação, a imagem e o arquivo na mesma bolha, cada
//! um só no seu lugar (o áudio no player, a imagem e o arquivo nas peças, o texto sem os nomes), um
//! embaixo do outro, na ordem dos conteúdos, e dentro da bolha, na do outro e na minha.

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::controls::{ImageView, ScrollAlign, VirtualList};
use aylis::core::{ComponentId, EventArgs, PropValue, RectF, Ui};
use conversa::generated::ButtonStyle;
use conversa::generated::{ActivityIndicator, Button, FrmChatComponents, Label, Layout, Markdown, Panel, Waveform};
use conversa::telas::chat::audio::usar_o_player;
use conversa::telas::chat::ligacao as chat;
use conversa_banco::Banco;
use conversa_dados::{
    AnexoLocal, COTA_PADRAO, CacheDeAnexos, ConfigDoAudio, ConfigDoEnvio, ConfigDoNucleo, ConfigDosRecursos, Nucleo,
    resumir,
};
use conversa_midia::{AbridorFalso, PlayerAudio};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
/// O tempo em que nada deve sair (a tela já teve as voltas dela).
const QUIETO: Duration = Duration::from_millis(300);
const SENHA: &str = "senha-do-teste-dos-audios";
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;
/// Onde o armazenamento falso guarda os objetos.
const OBJETOS: &str = "/storage/conversa/2026/11/15/";

/// Os áudios do servidor falso: o conteúdo e o identificador (o SHA-256 dele, que o download
/// confere).
const AUDIO_1: (&str, &str) = (
    "audio falso 1",
    "037b83d34b5e23a0331cd070743c8e834eadf81c4d13f56b7fa08b5f41357cba",
);
const AUDIO_2: (&str, &str) = (
    "audio falso 2",
    "6e117b88bcc16e3db6837df1975919a1e7dd99f4164aaf53697e615b0ad3910a",
);
const AUDIO_3: (&str, &str) = (
    "audio falso 3",
    "fdd18aef0b9cec6f3ff6b3d725fa2af26d23d9c1c2da86ab0d8b6d285c3daff8",
);
const AUDIO_4: (&str, &str) = (
    "audio falso 4",
    "4ca96c219b8dddd8a342757aa364e8ff9d669da9bbfc6985a312e0a8279d9b13",
);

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

/// Um conteúdo de áudio (`tipo` 4 ou 5) no formato do `GET /mensagens`.
fn conteudo_de_audio(
    id: i64,
    ordem: i32,
    tipo: i32,
    audio: (&str, &str),
    nome: &str,
    duracao: Option<f64>,
) -> serde_json::Value {
    let extensao = nome.rsplit_once('.').map_or("", |(_, e)| e);
    serde_json::json!({
        "id": id, "ordem": ordem, "tipo": tipo, "conteudo": audio.1, "nome": nome, "extensao": extensao,
        "transcricao_status": 0, "transcricao": "", "duracao": duracao, "intensidade": null
    })
}

/// Uma mensagem da direta com os `conteudos`.
fn mensagem(id: i64, remetente_id: i64, ouvida: bool, conteudos: Vec<serde_json::Value>) -> serde_json::Value {
    let nome = if remetente_id == EU { "Ana" } else { "Bruno" };
    serde_json::json!({
        "id": id,
        "remetente_id": remetente_id,
        "remetente": nome,
        "conversa_id": DIRETA,
        "inserida": format!("2026-11-15T14:00:{id:02}.000Z"),
        "recebida": true,
        "visualizada": true,
        "reproduzida": ouvida,
        "conteudos": conteudos,
    })
}

/// A direta: (1) a gravação do Bruno, não ouvida, com a duração do envio (2,94 s); (2) o arquivo de
/// áudio do Bruno, já ouvido, sem a duração; (3) a minha gravação (12 s); (4) o texto do Bruno com
/// uma gravação dele (5 s), não ouvida.
fn mensagens_da_direta() -> Vec<serde_json::Value> {
    vec![
        mensagem(
            1,
            BRUNO,
            false,
            vec![conteudo_de_audio(9001, 1, 5, AUDIO_1, "audio.webm", Some(2.94))],
        ),
        mensagem(
            2,
            BRUNO,
            true,
            vec![conteudo_de_audio(9002, 1, 4, AUDIO_2, "reuniao.mp3", None)],
        ),
        mensagem(
            3,
            EU,
            false,
            vec![conteudo_de_audio(9003, 1, 5, AUDIO_3, "audio.webm", Some(12.0))],
        ),
        mensagem(
            4,
            BRUNO,
            false,
            vec![
                serde_json::json!({"id": 9004, "ordem": 1, "tipo": 1, "conteudo": "Ouve este"}),
                conteudo_de_audio(9005, 2, 5, AUDIO_4, "audio.webm", Some(5.0)),
            ],
        ),
    ]
}

/// O que o servidor falso responde na transcrição: as respostas do `PUT` e do `GET /anexo/transcricao`
/// (status e corpo), na ordem (a última se repete); o `PUT` pode demorar. E o `GET /recursos`.
#[derive(Default)]
struct RespostasDaTranscricao {
    put: VecDeque<(u16, String)>,
    get: VecDeque<(u16, String)>,
    put_lento: bool,
    recursos: Option<&'static str>,
}

/// A próxima resposta de `fila` (a última fica).
fn proxima(fila: &mut VecDeque<(u16, String)>) -> RespostaFalsa {
    let (status, corpo) = if fila.len() > 1 {
        fila.pop_front().unwrap_or_default()
    } else {
        fila.front()
            .cloned()
            .unwrap_or((500, r#"{"error":"fora do teste"}"#.to_owned()))
    };
    RespostaFalsa::json(status, &corpo)
}

/// O corpo `{status, texto, erro}` da transcrição.
fn transcricao(status: i32, texto: &str, erro: &str) -> (u16, String) {
    (
        200,
        serde_json::json!({"status": status, "texto": texto, "erro": erro}).to_string(),
    )
}

/// O `PUT` lento: o teste olha o botão desligado.
const PUT_LENTO: Duration = Duration::from_millis(400);
/// A consulta da transcrição, curta no teste (no app, 3 s).
const INTERVALO_DA_TRANSCRICAO: Duration = Duration::from_millis(100);
const COM_TRANSCRITOR: &str = r#"{"transcricao":true,"ia":false,"conhecimento":false}"#;
const SEM_TRANSCRITOR: &str = r#"{"transcricao":false,"ia":false,"conhecimento":false}"#;
const NAO_CONFIGURADA: &str = r#"{"error":"Transcrição não configurada: defina o parâmetro transcritor_url."}"#;

/// O servidor falso: a lista da *fixture*, os contatos, a direta, o `GET /anexo` e o armazenamento
/// (os objetos dos áudios), o `POST /mensagem/reproduzir` (que marca a mensagem), o `PUT /anexo`,
/// que demora (a minha com arquivo fica saindo), e a transcrição.
struct Servidor {
    http: ServidorHttpFalso,
    objetos: Arc<Mutex<HashMap<String, Vec<u8>>>>,
}

impl Servidor {
    /// Com as `mensagens` da direta e as respostas da transcrição.
    async fn subir_com(mensagens: Vec<serde_json::Value>, respostas: RespostasDaTranscricao) -> Self {
        let http = ServidorHttpFalso::subir().await;
        let base = http.url("");
        let objetos: Arc<Mutex<HashMap<String, Vec<u8>>>> = Arc::new(Mutex::new(
            [AUDIO_1, AUDIO_2, AUDIO_3, AUDIO_4]
                .into_iter()
                .map(|(conteudo, id)| (id.to_owned(), conteudo.as_bytes().to_vec()))
                .collect(),
        ));
        let mensagens = Arc::new(Mutex::new(mensagens));
        let transcricao = Arc::new(Mutex::new(respostas));
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        http.despachar({
            let objetos = Arc::clone(&objetos);
            let transcricao = Arc::clone(&transcricao);
            move |r| {
                if r.metodo == "GET"
                    && let Some(id) = r.caminho().strip_prefix(OBJETOS)
                {
                    let objeto = objetos
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .get(id)
                        .cloned()?;
                    return Some(RespostaFalsa::com_corpo(200, "application/octet-stream", objeto));
                }
                match (r.metodo.as_str(), r.caminho()) {
                    ("PUT", "/api/anexo/transcricao") => {
                        let mut respostas = transcricao.lock().unwrap_or_else(PoisonError::into_inner);
                        let resposta = proxima(&mut respostas.put);
                        Some(if respostas.put_lento {
                            resposta.com_atraso(PUT_LENTO)
                        } else {
                            resposta
                        })
                    }
                    ("GET", "/api/anexo/transcricao") => Some(proxima(
                        &mut transcricao.lock().unwrap_or_else(PoisonError::into_inner).get,
                    )),
                    ("GET", "/api/recursos") => transcricao
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .recursos
                        .map(|corpo| RespostaFalsa::json(200, corpo)),
                    ("GET", "/api/anexo") => {
                        let id = r.parametro("identificador")?;
                        if !objetos.lock().unwrap_or_else(PoisonError::into_inner).contains_key(&id) {
                            return Some(RespostaFalsa::json(404, r#"{"error":"Anexo não encontrado"}"#));
                        }
                        let url = format!("{base}{OBJETOS}{id}?X-Amz-Expires=600&X-Amz-Signature=s1");
                        Some(RespostaFalsa::json(200, &serde_json::json!({ "url": url }).to_string()))
                    }
                    ("PUT", "/api/anexo") => {
                        Some(RespostaFalsa::json(500, r#"{"error":"erro"}"#).com_atraso(Duration::from_secs(30)))
                    }
                    ("POST", "/api/mensagem/reproduzir") => {
                        let corpo: serde_json::Value =
                            serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("o corpo é JSON");
                        let id = corpo["mensagem"].as_i64();
                        let mut mensagens = mensagens.lock().unwrap_or_else(PoisonError::into_inner);
                        for m in mensagens.iter_mut().filter(|m| m["id"].as_i64() == id) {
                            m["reproduzida"] = true.into();
                        }
                        Some(RespostaFalsa::json(200, r#"{"sucesso":true}"#))
                    }
                    ("GET", "/api/mensagens") if r.parametro("conversa").as_deref() == Some("42") => {
                        let lista = mensagens.lock().unwrap_or_else(PoisonError::into_inner).clone();
                        Some(RespostaFalsa::json(200, &serde_json::Value::from(lista).to_string()))
                    }
                    ("GET", "/api/mensagens") => Some(RespostaFalsa::json(200, "[]")),
                    ("POST", "/api/conversa/digitando") => Some(RespostaFalsa::json(200, "{}")),
                    ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                    ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                    ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                    _ => sincronizacao_vazia(r),
                }
            }
        });
        Self { http, objetos }
    }

    /// Os identificadores dos `PUT /anexo/transcricao`, na ordem.
    fn pedidos_de_transcricao(&self) -> Vec<String> {
        self.http
            .recebidas_em("PUT", "/api/anexo/transcricao")
            .iter()
            .map(|r| {
                let corpo: serde_json::Value = serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("JSON");
                corpo["identificador"].as_str().unwrap_or_default().to_owned()
            })
            .collect()
    }

    /// As mensagens que chegaram ao `POST /mensagem/reproduzir`, na ordem, todas da direta.
    fn ouvidas(&self) -> Vec<i64> {
        self.http
            .recebidas_em("POST", "/api/mensagem/reproduzir")
            .iter()
            .map(|r| {
                let corpo: serde_json::Value = serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("JSON");
                assert_eq!(corpo["conversa"], DIRETA, "a conversa vai junto");
                corpo["mensagem"].as_i64().unwrap_or_default()
            })
            .collect()
    }

    /// Os downloads pedidos (o `GET /anexo` de cada um).
    fn baixados(&self) -> usize {
        self.http.recebidas_em("GET", "/api/anexo").len()
    }

    /// O armazenamento ganha o objeto (a imagem da bolha com tudo).
    fn guardar(&self, identificador: &str, bytes: Vec<u8>) {
        self.objetos
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(identificador.to_owned(), bytes);
    }

    /// Os `GET /anexo` do `identificador`.
    fn pedidos_de(&self, identificador: &str) -> usize {
        self.http
            .recebidas_em("GET", "/api/anexo")
            .iter()
            .filter(|r| r.parametro("identificador").as_deref() == Some(identificador))
            .count()
    }

    /// O armazenamento perde o objeto: o `GET /anexo` dele dá o 404.
    fn sumir(&self, identificador: &str) {
        self.objetos
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(identificador);
    }
}

/// O núcleo com o banco em memória, o cache dos anexos na `pasta`, o servidor e o socket falsos e
/// a sessão da Ana (7). A fila espera uma hora para tentar de novo.
fn nucleo_na_conta(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    servidor: &Servidor,
    socket: &Arc<SocketFalso>,
    ler_os_recursos: bool,
) -> Nucleo {
    let cache = CacheDeAnexos::abrir(pasta.join("cache"), COTA_PADRAO).expect("o cache");
    let nucleo = Nucleo::montar(
        rt.handle().clone(),
        ConfigDoNucleo {
            preferencias: Some(Arc::new(
                PreferenciasStore::abrir(pasta.join("preferencias.json")).expect("preferências"),
            )),
            sessao: Some(Arc::new(SessaoStore::novo(pasta.join("sessao.dat"), CifradorFalso))),
            banco: Some(Arc::new(Banco::em_memoria().expect("banco"))),
            cache_de_anexos: Some(Arc::new(cache)),
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            abrir_socket: Some(Arc::clone(socket) as Arc<dyn AbrirSocket>),
            envio: ConfigDoEnvio {
                primeira_espera: Duration::from_secs(3600),
                espera_maxima: Duration::from_secs(3600),
            },
            recursos: ConfigDosRecursos {
                ler: ler_os_recursos,
                ..ConfigDosRecursos::default()
            },
            audio: ConfigDoAudio {
                intervalo_da_transcricao: INTERVALO_DA_TRANSCRICAO,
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

/// O que o teste guarda: o servidor, o núcleo, a pasta, o player e o abridor falso dele.
struct Cenario {
    rt: tokio::runtime::Runtime,
    servidor: Servidor,
    nucleo: Nucleo,
    pasta: tempfile::TempDir,
    _socket: Arc<SocketFalso>,
    falso: AbridorFalso,
    player: PlayerAudio,
}

/// O cenário com o player falso (os arquivos abrem com `duracao`).
fn cenario(duracao: Option<f64>) -> Cenario {
    cenario_com(duracao, mensagens_da_direta(), RespostasDaTranscricao::default())
}

/// O cenário com as `mensagens` da direta e as respostas da transcrição (com os `recursos`, o
/// núcleo lê o `GET /recursos`, e o cenário espera chegarem).
fn cenario_com(duracao: Option<f64>, mensagens: Vec<serde_json::Value>, respostas: RespostasDaTranscricao) -> Cenario {
    let rt = runtime();
    let ler_os_recursos = respostas.recursos.is_some();
    let servidor = rt.block_on(Servidor::subir_com(mensagens, respostas));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket, ler_os_recursos);
    let inicio = Instant::now();
    while ler_os_recursos && nucleo.recursos().recursos().atual().is_none() {
        assert!(inicio.elapsed() < PRAZO, "os recursos do servidor");
        std::thread::sleep(Duration::from_millis(5));
    }
    let falso = AbridorFalso::com_duracao(duracao);
    let player = PlayerAudio::novo(Arc::new(falso.clone()));
    Cenario {
        rt,
        servidor,
        nucleo,
        pasta,
        _socket: socket,
        falso,
        player,
    }
}

/// O chat da direta aberto, com o player falso, e as `n` mensagens à mostra.
fn abrir_o_chat(ui: &mut Ui, cenario: &Cenario, n: usize) -> FrmChatComponents {
    usar_o_player(ui, cenario.player.clone());
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, &cenario.nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    let lista = c.lstMensagens.id;
    assert!(
        esperar(ui, |ui| {
            let visiveis = VirtualList::visible(ui, lista);
            usize::try_from(c.lstMensagens.item_count(ui)).unwrap_or(0) == n && (0..n).all(|i| visiveis.contains(&i))
        }),
        "as {n} à mostra"
    );
    // A última volta pode ter mudado a largura da lista: o `refresh` que o `lstMensagens_resize`
    // deixou para depois refaz as bolhas na largura nova (sem ele, a largura da bolha às vezes
    // ainda era a da lista mais estreita).
    for _ in 0..3 {
        ui.process_posted();
        ui.update_layout();
    }
    c
}

/// Um tique do `tmrAudio` (o teste é o relógio).
fn tique(ui: &mut Ui, c: &FrmChatComponents) {
    ui.fire(c.tmrAudio.id, "on_timer", &EventArgs::None);
    ui.process_posted();
    ui.update_layout();
}

fn parte(ui: &Ui, c: &FrmChatComponents, indice: usize, modelo: ComponentId) -> ComponentId {
    VirtualList::part(ui, c.lstMensagens.id, indice, modelo).expect("a linha está à vista")
}

/// Em `copia`, a peça que corresponde a `peca` do `modelo` (o mesmo caminho pelos filhos).
fn peca_da_copia(ui: &Ui, modelo: ComponentId, peca: ComponentId, copia: ComponentId) -> ComponentId {
    let mut caminho = Vec::new();
    let mut atual = peca;
    while atual != modelo {
        let pai = ui.parent(atual).expect("dentro do modelo");
        caminho.push(ui.children(pai).iter().position(|&f| f == atual).expect("filho"));
        atual = pai;
    }
    caminho
        .iter()
        .rev()
        .fold(copia, |em, &i| *ui.children(em).get(i).expect("a cópia tem a peça"))
}

/// As peças do áudio `n` (0, 1…) da linha do item `indice`.
#[derive(Clone, Copy)]
struct Pecas {
    lugar: Layout,
    nome: Label,
    botao: Button,
    carregando: ActivityIndicator,
    onda: Waveform,
    hora: Label,
    tempo: Label,
}

fn audio(ui: &Ui, c: &FrmChatComponents, indice: usize, minha: bool) -> Pecas {
    let (lugar, modelo, pecas) = if minha {
        (
            c.lytAudiosPropria.id,
            c.lytAudioPropria.id,
            [
                c.lblNomeAudioPropria.id,
                c.btnTocarPropria.id,
                c.actBaixandoAudioPropria.id,
                c.wavAudioPropria.id,
                c.lblHoraAudioPropria.id,
                c.lblTempoAudioPropria.id,
            ],
        )
    } else {
        (
            c.lytAudiosOutro.id,
            c.lytAudioOutro.id,
            [
                c.lblNomeAudioOutro.id,
                c.btnTocarOutro.id,
                c.actBaixandoAudioOutro.id,
                c.wavAudioOutro.id,
                c.lblHoraAudioOutro.id,
                c.lblTempoAudioOutro.id,
            ],
        )
    };
    let (lugar_da_linha, modelo_da_linha) = (parte(ui, c, indice, lugar), parte(ui, c, indice, modelo));
    let copia = ui
        .children(lugar_da_linha)
        .iter()
        .copied()
        .find(|&f| f != modelo_da_linha && ui.control(f).is_some_and(|cb| cb.visible()))
        .expect("a cópia do áudio à mostra");
    let [nome, botao, carregando, onda, hora, tempo] = pecas.map(|p| peca_da_copia(ui, modelo, p, copia));
    Pecas {
        lugar: Layout { id: lugar_da_linha },
        nome: Label { id: nome },
        botao: Button { id: botao },
        carregando: ActivityIndicator { id: carregando },
        onda: Waveform { id: onda },
        hora: Label { id: hora },
        tempo: Label { id: tempo },
    }
}

/// A cópia do áudio à mostra na linha do item `indice` e o modelo dela no form.
fn copia_a_mostra(ui: &Ui, c: &FrmChatComponents, indice: usize, minha: bool) -> (ComponentId, ComponentId) {
    let (lugar, modelo) = if minha {
        (c.lytAudiosPropria.id, c.lytAudioPropria.id)
    } else {
        (c.lytAudiosOutro.id, c.lytAudioOutro.id)
    };
    let (lugar_da_linha, modelo_da_linha) = (parte(ui, c, indice, lugar), parte(ui, c, indice, modelo));
    let copia = ui
        .children(lugar_da_linha)
        .iter()
        .copied()
        .find(|&f| f != modelo_da_linha && ui.control(f).is_some_and(|cb| cb.visible()))
        .expect("a cópia do áudio à mostra");
    (copia, modelo)
}

/// As peças da transcrição embaixo do áudio da linha do item `indice` (4.13).
#[derive(Clone, Copy)]
struct PecasDaTranscricao {
    lugar: Layout,
    texto: Label,
    transcrevendo: Layout,
    roda: ActivityIndicator,
    botao: Button,
    erro: Label,
}

fn transcricao_do_audio(ui: &Ui, c: &FrmChatComponents, indice: usize, minha: bool) -> PecasDaTranscricao {
    let pecas = if minha {
        [
            c.lytTranscricaoPropria.id,
            c.lblTranscricaoPropria.id,
            c.lytTranscrevendoPropria.id,
            c.actTranscrevendoPropria.id,
            c.btnTranscreverPropria.id,
            c.lblErroTranscricaoPropria.id,
        ]
    } else {
        [
            c.lytTranscricaoOutro.id,
            c.lblTranscricaoOutro.id,
            c.lytTranscrevendoOutro.id,
            c.actTranscrevendoOutro.id,
            c.btnTranscreverOutro.id,
            c.lblErroTranscricaoOutro.id,
        ]
    };
    let (copia, modelo) = copia_a_mostra(ui, c, indice, minha);
    let [lugar, texto, transcrevendo, roda, botao, erro] = pecas.map(|p| peca_da_copia(ui, modelo, p, copia));
    PecasDaTranscricao {
        lugar: Layout { id: lugar },
        texto: Label { id: texto },
        transcrevendo: Layout { id: transcrevendo },
        roda: ActivityIndicator { id: roda },
        botao: Button { id: botao },
        erro: Label { id: erro },
    }
}

/// Uma gravação do Bruno (tipo 5, já ouvida, 3 s) com a transcrição em `status` e `texto`.
fn gravacao_do_bruno(id: i64, audio: (&str, &str), status: i32, texto: &str) -> serde_json::Value {
    let mut conteudo = conteudo_de_audio(9000 + id, 1, 5, audio, "audio.webm", Some(3.0));
    conteudo["transcricao_status"] = status.into();
    conteudo["transcricao"] = texto.into();
    mensagem(id, BRUNO, true, vec![conteudo])
}

fn clicar(ui: &mut Ui, botao: Button) {
    ui.fire(botao.id, "on_click", &EventArgs::None);
    ui.process_posted();
}

/// A barra do áudio clicada em `segundos`: como o controle, o polegar vai até lá e o `on_seek` avisa.
fn buscar(ui: &mut Ui, onda: Waveform, segundos: f64) {
    onda.set_position(ui, segundos);
    ui.fire(onda.id, "on_seek", &EventArgs::Value(PropValue::Float(segundos)));
    ui.process_posted();
}

/// A hora `hh:mm`.
fn eh_hora(texto: &str) -> bool {
    let b = texto.as_bytes();
    b.len() == 5 && b[2] == b':' && [0, 1, 3, 4].iter().all(|&i| b[i].is_ascii_digit())
}

#[test]
fn o_do_bruno_baixa_toca_e_deixa_de_ser_verde_com_um_post_so() {
    let cenario = cenario(Some(2.94));
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &cenario, 4);

    // Antes de tocar: verde, o "Ouvir" e o total do envio.
    let p = audio(ui, &c, 0, false);
    assert_eq!(
        p.botao.style(ui),
        ButtonStyle::TocarAudioNaoOuvido,
        "o não ouvido é verde"
    );
    assert_eq!(p.botao.icon(ui), "play");
    assert_eq!(p.botao.hint(ui), "Ouvir");
    assert_eq!(p.tempo.text(ui), "00:02");
    assert!(!c.tmrAudio.enabled(ui), "parado, o tmrAudio fica desligado");

    // O play: baixa para o cache, com a roda no lugar do botão, e toca. (A roda é olhada antes da
    // volta da tela que traz o fim do download.)
    ui.fire(p.botao.id, "on_click", &EventArgs::None);
    let p = audio(ui, &c, 0, false);
    assert!(
        p.carregando.visible(ui) && !p.botao.visible(ui),
        "a roda enquanto baixa"
    );
    assert!(c.tmrAudio.enabled(ui), "baixando, o tmrAudio acompanha");
    assert!(esperar(ui, |_| cenario.falso.tocando()), "baixou e tocou");
    let abertos = cenario.falso.abertos();
    assert_eq!(
        abertos,
        [cenario.pasta.path().join("cache").join(AUDIO_1.1)],
        "o arquivo do cache"
    );
    assert_eq!(cenario.falso.extensoes(), ["webm"], "a extensão diz o formato");
    tique(ui, &c);
    let p = audio(ui, &c, 0, false);
    assert!(p.botao.visible(ui) && !p.carregando.visible(ui));
    assert_eq!(p.botao.icon(ui), "pause");
    assert_eq!(p.botao.hint(ui), "Pausar");
    assert_eq!(p.tempo.text(ui), "00:00 / 00:02");

    // Ouvido: um POST, e o botão de sempre (o banco marca, a lista refaz a linha).
    assert!(esperar(ui, |_| cenario.servidor.ouvidas() == [1]), "o POST vai");
    assert!(
        esperar(ui, |ui| audio(ui, &c, 0, false).botao.style(ui)
            == ButtonStyle::TocarAudio),
        "deixa de ser verde"
    );
    // Pausar e tocar de novo não manda outro, nem baixa de novo.
    let p = audio(ui, &c, 0, false);
    clicar(ui, p.botao);
    clicar(ui, p.botao);
    sossegar(ui);
    assert_eq!(cenario.servidor.ouvidas(), [1], "uma vez só");
    assert_eq!(cenario.servidor.baixados(), 1, "baixou uma vez");

    // O meu: nunca verde, e tocar não manda o POST.
    let minha = audio(ui, &c, 2, true);
    assert_eq!(minha.botao.style(ui), ButtonStyle::TocarAudio);
    clicar(ui, minha.botao);
    assert!(esperar(ui, |_| cenario.falso.abertos().len() == 2), "o meu tocou");
    sossegar(ui);
    assert_eq!(cenario.servidor.ouvidas(), [1], "o meu não vai");
}

#[test]
fn pausa_continua_e_so_o_audio_do_player_busca() {
    let cenario = cenario(Some(2.94));
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &cenario, 4);
    clicar(ui, audio(ui, &c, 0, false).botao);
    assert!(esperar(ui, |_| cenario.falso.tocando()), "tocou");

    // Tocando: o tempo anda e a barra acompanha.
    cenario.falso.avancar(1.5);
    tique(ui, &c);
    let p = audio(ui, &c, 0, false);
    assert_eq!(p.tempo.text(ui), "00:01 / 00:02");
    assert!((p.onda.position(ui) - 1.5).abs() < 1e-9);
    assert!((p.onda.duration(ui) - 2.94).abs() < 1e-9);
    assert!(!p.onda.paused(ui));

    // Pausado no meio: o "Ouvir", e o tempo fica.
    clicar(ui, p.botao);
    assert!(!cenario.falso.tocando());
    let p = audio(ui, &c, 0, false);
    assert_eq!(p.botao.icon(ui), "play");
    assert_eq!(p.tempo.text(ui), "00:01 / 00:02");
    assert!(p.onda.paused(ui));
    assert!(!c.tmrAudio.enabled(ui), "pausado, o tmrAudio desliga");

    // A barra do áudio do player busca, mesmo pausado.
    buscar(ui, p.onda, 0.5);
    assert!((cenario.falso.posicao() - 0.5).abs() < 1e-9);
    assert_eq!(audio(ui, &c, 0, false).tempo.text(ui), "00:00 / 00:02");
    // A de outro áudio não: volta ao começo, e o do player fica onde estava.
    let outro = audio(ui, &c, 3, false);
    buscar(ui, outro.onda, 3.0);
    assert!((cenario.falso.posicao() - 0.5).abs() < 1e-9);
    assert_eq!(outro.onda.position(ui), 0.0);

    // Continua de onde parou.
    clicar(ui, audio(ui, &c, 0, false).botao);
    assert!(cenario.falso.tocando());
    assert!((cenario.falso.posicao() - 0.5).abs() < 1e-9);
    assert_eq!(audio(ui, &c, 0, false).botao.icon(ui), "pause");
}

/// O botão da velocidade do áudio à mostra na linha do item `indice` (9.8).
fn botao_de_velocidade(ui: &Ui, c: &FrmChatComponents, indice: usize, minha: bool) -> Button {
    let (copia, modelo) = copia_a_mostra(ui, c, indice, minha);
    let peca = if minha {
        c.btnVelocidadePropria.id
    } else {
        c.btnVelocidadeOutro.id
    };
    Button {
        id: peca_da_copia(ui, modelo, peca, copia),
    }
}

#[test]
fn a_velocidade_passa_de_1x_a_3x_vale_para_todos_e_fica_guardada() {
    // 9.8 (FC-422, ANX-18; W `trocarVelocidade`): 1x → 1,5x → 2x → 3x → 1x, a mesma em todos os
    // áudios, na hora para o que toca, e guardada no computador (o núcleo grava nas preferências).
    let cenario = cenario(Some(2.94));
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &cenario, 4);
    let rotulos = |ui: &Ui| {
        [(0, false), (2, true), (3, false)].map(|(indice, minha)| botao_de_velocidade(ui, &c, indice, minha).text(ui))
    };
    assert_eq!(rotulos(ui), ["1x", "1x", "1x"], "1x até a pessoa trocar");
    assert_eq!(botao_de_velocidade(ui, &c, 0, false).hint(ui), "Velocidade");

    // Tocando, o clique vale na hora para o que toca, e todos os botões mostram a nova.
    clicar(ui, audio(ui, &c, 0, false).botao);
    assert!(esperar(ui, |_| cenario.falso.tocando()), "tocou");
    clicar(ui, botao_de_velocidade(ui, &c, 3, false));
    assert_eq!(rotulos(ui), ["1,5x", "1,5x", "1,5x"]);
    assert_eq!(cenario.falso.velocidade(), 1.5, "o que toca troca na hora");
    assert_eq!(cenario.nucleo.velocidade_do_audio(), 1.5, "o núcleo guarda");
    assert_eq!(audio(ui, &c, 0, false).botao.icon(ui), "pause", "continua tocando");

    // O tempo anda na velocidade: 1 s do relógio em 1,5x.
    cenario.falso.avancar(1.0);
    tique(ui, &c);
    assert_eq!(audio(ui, &c, 0, false).tempo.text(ui), "00:01 / 00:02");
    assert!((audio(ui, &c, 0, false).onda.position(ui) - 1.5).abs() < 1e-9);

    // Os outros cliques: 2x, 3x e de volta a 1x; o próximo áudio abre na de agora.
    clicar(ui, botao_de_velocidade(ui, &c, 2, true));
    assert_eq!(rotulos(ui), ["2x", "2x", "2x"]);
    clicar(ui, botao_de_velocidade(ui, &c, 0, false));
    assert_eq!(rotulos(ui), ["3x", "3x", "3x"]);
    clicar(ui, audio(ui, &c, 2, true).botao);
    assert!(esperar(ui, |_| cenario.falso.abertos().len() == 2), "o meu tocou");
    assert!(
        esperar(ui, |_| cenario.falso.velocidade() == 3.0),
        "o próximo abre em 3x"
    );
    clicar(ui, botao_de_velocidade(ui, &c, 0, false));
    assert_eq!(rotulos(ui), ["1x", "1x", "1x"]);
    assert_eq!(cenario.falso.velocidade(), 1.0);
    clicar(ui, botao_de_velocidade(ui, &c, 0, false));
    assert_eq!(cenario.nucleo.velocidade_do_audio(), 1.5);

    // Guardada nas preferências do computador: a próxima abertura começa nela (o teste do núcleo,
    // `velocidade_do_audio.rs` do `conversa-dados`, confere o arquivo; aqui, o que o app lê).
    let caminho = cenario.pasta.path().join("preferencias.json");
    let inicio = Instant::now();
    while !PreferenciasStore::abrir(caminho.clone()).is_ok_and(|p| p.ler().velocidade_do_audio == Some(1.5)) {
        assert!(inicio.elapsed() < PRAZO, "a velocidade não chegou às preferências");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn um_por_vez_e_no_fim_o_tempo_volta_ao_total_que_o_player_achou() {
    let cenario = cenario(Some(7.0));
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &cenario, 4);

    // O arquivo de áudio sem a duração do servidor: "--:--" antes de tocar.
    assert_eq!(audio(ui, &c, 1, false).tempo.text(ui), "--:--");
    clicar(ui, audio(ui, &c, 0, false).botao);
    assert!(esperar(ui, |_| cenario.falso.abertos().len() == 1), "o primeiro tocou");
    clicar(ui, audio(ui, &c, 1, false).botao);
    assert!(esperar(ui, |_| cenario.falso.abertos().len() == 2), "o segundo tocou");
    tique(ui, &c);
    // O primeiro saiu do player: o "Ouvir" e o total.
    let primeiro = audio(ui, &c, 0, false);
    assert_eq!(primeiro.botao.icon(ui), "play");
    assert_eq!(primeiro.tempo.text(ui), "00:02");
    let segundo = audio(ui, &c, 1, false);
    assert_eq!(segundo.botao.icon(ui), "pause");
    assert_eq!(segundo.tempo.text(ui), "00:00 / 00:07", "o total que o player achou");
    assert!(c.tmrAudio.enabled(ui));

    // O fim: o segundo volta ao começo, com o total que o player achou, e a sequência (4.20) passa
    // ao áudio de baixo, o meu. O fim da sequência, com o tmrAudio desligado, é dos testes da 4.20.
    cenario.falso.avancar(3.0);
    cenario.falso.terminar();
    tique(ui, &c);
    let segundo = audio(ui, &c, 1, false);
    assert_eq!(segundo.botao.icon(ui), "play");
    assert_eq!(segundo.tempo.text(ui), "00:07", "o total continua, sem o do servidor");
    assert_eq!(segundo.onda.position(ui), 0.0);
    assert!(esperar(ui, |_| cenario.falso.abertos().len() == 3), "o de baixo tocou");
    // Tocar de novo começa do início, sem baixar de novo (o arquivo já está no cache).
    clicar(ui, audio(ui, &c, 1, false).botao);
    assert!(esperar(ui, |_| cenario.falso.abertos().len() == 4), "o segundo de novo");
    assert!(cenario.falso.tocando());
    assert_eq!(cenario.falso.posicao(), 0.0);
    assert_eq!(cenario.servidor.baixados(), 3, "o segundo não baixou de novo");
}

#[test]
fn dois_pedidos_seguidos_so_o_ultimo_toca() {
    let cenario = cenario(Some(7.0));
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &cenario, 4);

    // O segundo pedido antes de o primeiro baixar (sem uma volta da tela entre os dois).
    let (primeiro, segundo) = (audio(ui, &c, 0, false).botao, audio(ui, &c, 1, false).botao);
    ui.fire(primeiro.id, "on_click", &EventArgs::None);
    ui.fire(segundo.id, "on_click", &EventArgs::None);
    assert!(
        esperar(ui, |_| cenario.servidor.baixados() == 2
            && !cenario.falso.abertos().is_empty()),
        "os dois baixaram e um tocou"
    );
    sossegar(ui);
    assert_eq!(cenario.falso.extensoes(), ["mp3"], "só o último pedido toca");
    // O primeiro não tocou: continua verde, sem o POST.
    assert_eq!(
        audio(ui, &c, 0, false).botao.style(ui),
        ButtonStyle::TocarAudioNaoOuvido
    );
    assert!(cenario.servidor.ouvidas().is_empty());
}

#[test]
fn sair_da_conversa_para_o_audio() {
    let cenario = cenario(Some(2.94));
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &cenario, 4);
    clicar(ui, audio(ui, &c, 0, false).botao);
    assert!(esperar(ui, |_| cenario.falso.tocando()), "tocou");
    chat::fechar(ui);
    assert!(cenario.player.estado().chave.is_none(), "o player largou o áudio");
    assert!(!cenario.player.estado().tocando);

    // O download pedido antes de fechar não toca depois.
    let c = abrir_o_chat(ui, &cenario, 4);
    clicar(ui, audio(ui, &c, 1, false).botao);
    chat::fechar(ui);
    sossegar(ui);
    assert_eq!(cenario.falso.abertos().len(), 1, "o do download não abriu");
    assert!(cenario.player.estado().chave.is_none());
}

#[test]
fn o_que_nao_baixa_e_o_que_nao_abre_avisam_na_faixa() {
    let cenario = cenario(Some(2.94));
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &cenario, 4);

    // O servidor não tem mais o anexo: o texto dele na faixa, e o botão volta.
    cenario.servidor.sumir(AUDIO_2.1);
    clicar(ui, audio(ui, &c, 1, false).botao);
    assert!(esperar(ui, |ui| c.bnrAvisoChat.visible(ui)), "a faixa do chat avisa");
    assert_eq!(c.bnrAvisoChat.title(ui), "Anexo não encontrado");
    let p = audio(ui, &c, 1, false);
    assert!(p.botao.visible(ui) && !p.carregando.visible(ui));
    assert!(cenario.falso.abertos().is_empty());

    // O arquivo que não abre (o formato): o aviso do player.
    c.bnrAvisoChat.set_visible(ui, false);
    cenario.falso.falhar(true);
    clicar(ui, audio(ui, &c, 0, false).botao);
    assert!(esperar(ui, |_| cenario.falso.abertos().len() == 1), "tentou abrir");
    // O aviso do player chega no tique seguinte.
    assert!(
        esperar(ui, |_| cenario.player.estado().chave.is_none()),
        "o player desistiu"
    );
    tique(ui, &c);
    assert!(c.bnrAvisoChat.visible(ui), "a faixa avisa");
    assert_eq!(c.bnrAvisoChat.title(ui), "Não foi possível tocar este áudio.");
    let p = audio(ui, &c, 0, false);
    assert_eq!(p.botao.icon(ui), "play");
    assert!(!c.tmrAudio.enabled(ui));
}

/// O `local:` é só da minha ainda saindo (o id local, negativo). O áudio que vem do servidor com
/// ele, apontando para um arquivo que existe no computador ou para outra máquina (`\\máquina\…`,
/// que faria o Windows mandar o login da pessoa), não abre arquivo nenhum nem pede download: a
/// faixa diz que não deu para tocar, como o identificador que não casa.
#[test]
fn o_audio_do_servidor_com_um_caminho_local_nao_abre_arquivo_do_computador() {
    let fora = tempfile::tempdir().expect("pasta");
    let arquivo = fora.path().join("som.webm");
    std::fs::write(&arquivo, AUDIO_1.0).expect("grava");
    let no_computador = format!("local:{}", arquivo.display());
    let mensagens = vec![
        mensagem(
            1,
            BRUNO,
            false,
            vec![conteudo_de_audio(
                9001,
                1,
                5,
                ("", &no_computador),
                "audio.webm",
                Some(2.0),
            )],
        ),
        mensagem(
            2,
            BRUNO,
            false,
            vec![conteudo_de_audio(
                9002,
                1,
                5,
                ("", r"local:\\maquina-de-fora\c$\som.webm"),
                "audio.webm",
                Some(2.0),
            )],
        ),
    ];
    let cenario = cenario_com(Some(2.0), mensagens, RespostasDaTranscricao::default());
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &cenario, 2);

    for indice in 0..2 {
        c.bnrAvisoChat.set_visible(ui, false);
        clicar(ui, audio(ui, &c, indice, false).botao);
        assert!(
            esperar(ui, |ui| c.bnrAvisoChat.visible(ui)),
            "a faixa do chat avisa ({indice})"
        );
        assert_eq!(c.bnrAvisoChat.title(ui), "Não foi possível tocar este áudio.");
        sossegar(ui);
        assert!(
            cenario.falso.abertos().is_empty(),
            "nenhum arquivo do computador abriu ({indice})"
        );
        assert!(cenario.player.estado().chave.is_none());
        let p = audio(ui, &c, indice, false);
        assert!(
            p.botao.visible(ui) && !p.carregando.visible(ui),
            "o botão volta ({indice})"
        );
    }
    assert_eq!(cenario.servidor.baixados(), 0, "nem o pedido do download");
}

/// O id ≤ 0 é a marca da minha ainda saindo, e só com ele o `local:` vira o arquivo do computador
/// (o player, a imagem e o arquivo; as sobras da rodada 4, registro `2026-11-15-39`). A mensagem do
/// servidor com esse id, com um áudio, uma imagem ou um arquivo apontando para arquivos que existem
/// no computador, não entra no chat: o mapeamento do núcleo a recusa. Nada abre, nada toca, nada
/// baixa; a do Bruno com o id do servidor continua.
#[test]
fn a_mensagem_do_servidor_com_o_id_negativo_nao_entra_e_o_local_dela_nao_abre_no_player_na_imagem_nem_no_arquivo() {
    let fora = tempfile::tempdir().expect("pasta");
    let local = |nome: &str| {
        let arquivo = fora.path().join(nome);
        std::fs::write(&arquivo, AUDIO_1.0).expect("grava");
        format!("local:{}", arquivo.display())
    };
    let (som, foto, documento) = (local("som.webm"), local("praia.bmp"), local("contrato.pdf"));
    let com_o_id = |id: i64, segundo: i64, conteudos: Vec<serde_json::Value>| {
        let mut m = mensagem(segundo, BRUNO, false, conteudos);
        m["id"] = serde_json::json!(id);
        m
    };
    let mensagens = vec![
        com_o_id(
            -3,
            1,
            vec![conteudo_de_audio(9001, 1, 5, ("", &som), "audio.webm", Some(2.0))],
        ),
        com_o_id(
            -4,
            2,
            vec![
                serde_json::json!({"id": 9002, "ordem": 1, "tipo": 2, "conteudo": foto, "nome": "praia.bmp", "extensao": "bmp"}),
            ],
        ),
        com_o_id(
            0,
            3,
            vec![
                serde_json::json!({"id": 9003, "ordem": 1, "tipo": 3, "conteudo": documento, "nome": "contrato.pdf", "extensao": "pdf"}),
            ],
        ),
        mensagem(
            4,
            BRUNO,
            false,
            vec![conteudo_de_audio(9004, 1, 5, AUDIO_2, "audio.webm", Some(2.0))],
        ),
    ];
    let cenario = cenario_com(Some(2.0), mensagens, RespostasDaTranscricao::default());
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &cenario, 1);
    sossegar(ui);

    assert_eq!(c.lstMensagens.item_count(ui), 1, "só a do Bruno com o id do servidor");
    let p = audio(ui, &c, 0, false);
    assert!(p.botao.visible(ui), "a que entrou é o áudio da mensagem 4");
    assert!(cenario.falso.abertos().is_empty(), "nenhum arquivo do computador abriu");
    assert!(cenario.player.estado().chave.is_none(), "nada toca");
    assert_eq!(cenario.servidor.baixados(), 0, "nada baixa");
}

#[test]
fn a_bolha_so_de_audio_nao_leva_o_texto_nem_a_hora_dela() {
    let cenario = cenario(Some(2.94));
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &cenario, 4);

    // Só de áudio: o player, com a hora na linha do tempo; o texto e a hora da bolha escondidos.
    for (indice, minha) in [(0, false), (1, false), (2, true)] {
        let p = audio(ui, &c, indice, minha);
        assert!(p.lugar.visible(ui), "o áudio da {indice} à mostra");
        assert!(eh_hora(&p.hora.text(ui)), "a hora no áudio: {:?}", p.hora.text(ui));
        let (texto, antes, hora) = if minha {
            (c.mdTextoPropria.id, c.mdTextoAntesPropria.id, c.lblHoraPropria.id)
        } else {
            (c.mdTextoOutro.id, c.mdTextoAntesOutro.id, c.lblHoraOutro.id)
        };
        for texto in [texto, antes] {
            assert!(
                !Markdown {
                    id: parte(ui, &c, indice, texto)
                }
                .visible(ui),
                "sem o texto na {indice}"
            );
        }
        assert!(
            !Label {
                id: parte(ui, &c, indice, hora)
            }
            .visible(ui),
            "sem a hora da bolha na {indice}"
        );
    }
    // A gravação não tem nome; o arquivo de áudio, o dele.
    assert_eq!(audio(ui, &c, 0, false).nome.text(ui), "");
    assert_eq!(audio(ui, &c, 1, false).nome.text(ui), "reuniao.mp3");
    // Com texto, que veio antes do áudio: o texto em cima, o áudio, e a hora da bolha embaixo.
    let p = audio(ui, &c, 3, false);
    assert!(p.lugar.visible(ui));
    assert_eq!(p.botao.style(ui), ButtonStyle::TocarAudioNaoOuvido);
    assert_eq!(p.tempo.text(ui), "00:05");
    let texto = Markdown {
        id: parte(ui, &c, 3, c.mdTextoAntesOutro.id),
    };
    assert!(texto.visible(ui));
    assert!(texto.text(ui).contains("Ouve este"), "o texto: {:?}", texto.text(ui));
    assert!(
        !Markdown {
            id: parte(ui, &c, 3, c.mdTextoOutro.id)
        }
        .visible(ui),
        "o texto de baixo fora"
    );
    assert!(
        Label {
            id: parte(ui, &c, 3, c.lblHoraOutro.id)
        }
        .visible(ui)
    );
    // A largura do player: a bolha tem pelo menos a dele.
    let bolha = parte(ui, &c, 0, c.pnlBolhaOutro.id);
    let largura = ui.control(bolha).map_or(0.0, |cb| cb.width());
    assert!(
        largura >= conversa::telas::chat::audio::LARGURA_DO_AUDIO,
        "a bolha: {largura}"
    );
}

/// O arquivo da bolha com tudo: um identificador válido que o teste nunca baixa.
const CONTRATO: &str = "5f3c1e0a9b8d7c6e5f4a3b2c1d0e9f8a7b6c5d4e3f2a1b0c9d8e7f6a5b4c3d2e";

/// Um BMP de 24 bits (o formato mais simples de escrever à mão): o céu em degradê sobre o mar, para
/// a foto mostrar se a imagem saiu certa.
fn praia(largura: u32, altura: u32) -> Vec<u8> {
    let linha = (largura * 3).div_ceil(4) * 4;
    let dados = linha * altura;
    let mut b = Vec::with_capacity(54 + dados as usize);
    b.extend_from_slice(b"BM");
    for valor in [54 + dados, 0, 54, 40] {
        b.extend_from_slice(&valor.to_le_bytes());
    }
    b.extend_from_slice(&(largura as i32).to_le_bytes());
    b.extend_from_slice(&(altura as i32).to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&24u16.to_le_bytes());
    for valor in [0, dados, 2835, 2835, 0, 0] {
        b.extend_from_slice(&valor.to_le_bytes());
    }
    for y in (0..altura).rev() {
        let inicio = b.len();
        let fy = y as f32 / altura as f32;
        let [r, g, azul] = if fy > 0.6 {
            [20, 110, (150.0 + 80.0 * (1.0 - fy)) as u8]
        } else {
            [(120.0 + 120.0 * fy) as u8, (170.0 + 60.0 * fy) as u8, 240]
        };
        for _ in 0..largura {
            b.extend_from_slice(&[azul, g, r]);
        }
        b.resize(inicio + linha as usize, 0);
    }
    b
}

/// A imagem da bolha com tudo: o identificador (o SHA-256, que o download confere) e os bytes.
fn imagem_da_praia(pasta: &Path) -> (String, Vec<u8>) {
    let bytes = praia(320, 200);
    let caminho = pasta.join("praia.bmp");
    std::fs::write(&caminho, &bytes).expect("a imagem do teste");
    let (identificador, _) = resumir(&caminho).expect("o resumo");
    (identificador, bytes)
}

/// A mensagem da bolha com tudo, de `remetente_id`: o texto, a gravação (`audio`, 4 s), a imagem e
/// o arquivo, nessa ordem.
fn mensagem_com_tudo(id: i64, remetente_id: i64, audio: (&str, &str), imagem: &str) -> serde_json::Value {
    let base = 9000 + id * 10;
    mensagem(
        id,
        remetente_id,
        true,
        vec![
            serde_json::json!({"id": base + 1, "ordem": 1, "tipo": 1, "conteudo": "Segue o áudio, a foto da praia e o contrato."}),
            conteudo_de_audio(base + 2, 2, 5, audio, "audio.webm", Some(4.0)),
            serde_json::json!({"id": base + 3, "ordem": 3, "tipo": 2, "conteudo": imagem, "nome": "praia.bmp", "extensao": "bmp"}),
            serde_json::json!({"id": base + 4, "ordem": 4, "tipo": 3, "conteudo": CONTRATO, "nome": "contrato.pdf", "extensao": "pdf"}),
        ],
    )
}

/// Uma peça à mostra embaixo do texto: a cópia, o painel da imagem e o do arquivo (só um aparece),
/// a imagem e o nome do arquivo.
struct PecaVista {
    copia: ComponentId,
    foto: Panel,
    imagem: ComponentId,
    arquivo: Panel,
    nome: Label,
}

/// O que a bolha da linha `indice` mostra, como a pessoa vê: a bolha, o texto de cima (o que vem
/// antes dos áudios), o lugar dos áudios e as cópias à mostra, o texto de baixo, as peças e a hora.
struct BolhaVista {
    bolha: ComponentId,
    texto_antes: Markdown,
    lugar_dos_audios: ComponentId,
    audios: Vec<ComponentId>,
    texto: Markdown,
    anexos: Layout,
    pecas: Vec<PecaVista>,
    hora: Label,
}

fn bolha_vista(ui: &Ui, c: &FrmChatComponents, indice: usize, minha: bool) -> BolhaVista {
    let [
        bolha,
        texto_antes,
        audios,
        audio,
        texto,
        anexos,
        peca,
        foto,
        imagem,
        arquivo,
        nome,
        hora,
    ] = if minha {
        [
            c.pnlBolhaPropria.id,
            c.mdTextoAntesPropria.id,
            c.lytAudiosPropria.id,
            c.lytAudioPropria.id,
            c.mdTextoPropria.id,
            c.lytAnexosPropria.id,
            c.lytPecaPropria.id,
            c.pnlFotoPropria.id,
            c.imgFotoPropria.id,
            c.pnlArquivoPropria.id,
            c.lblArquivoPropria.id,
            c.lblHoraPropria.id,
        ]
    } else {
        [
            c.pnlBolhaOutro.id,
            c.mdTextoAntesOutro.id,
            c.lytAudiosOutro.id,
            c.lytAudioOutro.id,
            c.mdTextoOutro.id,
            c.lytAnexosOutro.id,
            c.lytPecaOutro.id,
            c.pnlFotoOutro.id,
            c.imgFotoOutro.id,
            c.pnlArquivoOutro.id,
            c.lblArquivoOutro.id,
            c.lblHoraOutro.id,
        ]
    };
    let a_mostra = |lugar: ComponentId, modelo: ComponentId| -> Vec<ComponentId> {
        let modelo = parte(ui, c, indice, modelo);
        ui.children(lugar)
            .iter()
            .copied()
            .filter(|&f| f != modelo && ui.control(f).is_some_and(|cb| cb.visible()))
            .collect()
    };
    let lugar_dos_audios = parte(ui, c, indice, audios);
    let lugar_das_pecas = parte(ui, c, indice, anexos);
    let pecas = a_mostra(lugar_das_pecas, peca)
        .into_iter()
        .map(|copia| PecaVista {
            copia,
            foto: Panel {
                id: peca_da_copia(ui, peca, foto, copia),
            },
            imagem: peca_da_copia(ui, peca, imagem, copia),
            arquivo: Panel {
                id: peca_da_copia(ui, peca, arquivo, copia),
            },
            nome: Label {
                id: peca_da_copia(ui, peca, nome, copia),
            },
        })
        .collect();
    BolhaVista {
        bolha: parte(ui, c, indice, bolha),
        texto_antes: Markdown {
            id: parte(ui, c, indice, texto_antes),
        },
        lugar_dos_audios,
        audios: a_mostra(lugar_dos_audios, audio),
        texto: Markdown {
            id: parte(ui, c, indice, texto),
        },
        anexos: Layout { id: lugar_das_pecas },
        pecas,
        hora: Label {
            id: parte(ui, c, indice, hora),
        },
    }
}

fn com_imagem(ui: &Ui, id: ComponentId) -> bool {
    ui.get::<ImageView>(id).is_some_and(|i| i.picture().is_some())
}

/// `r` dentro de `fora` (com meio ponto de folga, o arredondamento do layout).
fn dentro(fora: RectF, r: RectF) -> bool {
    r.x >= fora.x - 0.5
        && r.y >= fora.y - 0.5
        && r.x + r.width <= fora.x + fora.width + 0.5
        && r.y + r.height <= fora.y + fora.height + 0.5
}

/// `de_cima` acaba antes de `de_baixo` começar (com meio ponto de folga).
fn em_cima(de_cima: RectF, de_baixo: RectF) -> bool {
    de_cima.y + de_cima.height <= de_baixo.y + 0.5
}

#[test]
fn a_bolha_com_texto_audio_imagem_e_arquivo_mostra_cada_um_no_seu_lugar() {
    let pasta = tempfile::tempdir().expect("pasta");
    let (imagem, bytes) = imagem_da_praia(pasta.path());
    let mensagens = vec![
        mensagem_com_tudo(1, BRUNO, AUDIO_1, &imagem),
        mensagem_com_tudo(2, EU, AUDIO_3, &imagem),
    ];
    let cenario = cenario_com(Some(4.0), mensagens, RespostasDaTranscricao::default());
    assert_eq!(cenario.servidor.pedidos_de(&imagem), 0, "a imagem ainda não foi pedida");
    cenario.servidor.guardar(&imagem, bytes);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &cenario, 2);

    for (indice, minha) in [(0, false), (1, true)] {
        assert!(
            esperar(ui, |ui| bolha_vista(ui, &c, indice, minha)
                .pecas
                .first()
                .is_some_and(|p| com_imagem(ui, p.imagem))),
            "a miniatura da {indice}"
        );
        let b = bolha_vista(ui, &c, indice, minha);
        // O áudio: um player só, o da gravação (sem nome), com o tempo do servidor.
        assert_eq!(b.audios.len(), 1, "um áudio na {indice}");
        let p = audio(ui, &c, indice, minha);
        assert_eq!(p.nome.text(ui), "", "a gravação não tem nome");
        assert_eq!(p.tempo.text(ui), "00:04");
        // O texto: só o texto, sem os marcadores (o "Anexo ou chamada" do áudio, o "Imagem") nem os
        // nomes do áudio, da imagem e do arquivo. Ele vem antes do áudio (a ordem 1): no `Markdown`
        // de cima, e o de baixo fora da bolha.
        assert!(b.texto_antes.visible(ui), "o texto da {indice}");
        assert!(
            !b.texto.visible(ui) && b.texto.text(ui).is_empty(),
            "o texto de baixo fora da {indice}"
        );
        let texto = b.texto_antes.text(ui);
        assert!(texto.contains("Segue o áudio"), "o texto da {indice}: {texto:?}");
        for fora in ["Anexo ou chamada", "Imagem", "audio.webm", "praia.bmp", "contrato.pdf"] {
            assert!(!texto.contains(fora), "{fora} no texto da {indice}: {texto:?}");
        }
        // As peças: a imagem e o arquivo, cada uma só com o seu painel.
        assert!(b.anexos.visible(ui), "as peças da {indice}");
        let [foto, arquivo] = b.pecas.as_slice() else {
            panic!("a imagem e o arquivo na {indice}, e só: {} peças", b.pecas.len());
        };
        assert!(
            foto.foto.visible(ui) && !foto.arquivo.visible(ui),
            "a imagem na {indice}"
        );
        assert!(
            arquivo.arquivo.visible(ui) && !arquivo.foto.visible(ui),
            "o arquivo na {indice}"
        );
        assert_eq!(arquivo.nome.text(ui), "contrato.pdf");
        // A hora da bolha (não é só de áudio).
        assert!(b.hora.visible(ui), "a hora da {indice}");
        assert!(eh_hora(&b.hora.text(ui)), "a hora: {:?}", b.hora.text(ui));
        // Um embaixo do outro, sem cobrir, e tudo dentro da bolha.
        let em = |id: ComponentId| ui.absolute_rect(id).expect("o lugar");
        let (bolha, audios, texto, anexos, hora) = (
            em(b.bolha),
            em(b.lugar_dos_audios),
            em(b.texto_antes.id),
            em(b.anexos.id),
            em(b.hora.id),
        );
        let (foto, arquivo) = (em(foto.copia), em(arquivo.copia));
        // Na ordem dos conteúdos, como o web: o texto, o áudio, a imagem e o arquivo; a hora no fim.
        assert!(
            em_cima(texto, audios),
            "o texto em cima do áudio na {indice}: {texto:?} {audios:?}"
        );
        assert!(
            em_cima(audios, anexos),
            "o áudio em cima das peças na {indice}: {audios:?} {anexos:?}"
        );
        assert!(
            em_cima(foto, arquivo),
            "a imagem em cima do arquivo na {indice}: {foto:?} {arquivo:?}"
        );
        assert!(
            em_cima(anexos, hora),
            "as peças em cima da hora na {indice}: {anexos:?} {hora:?}"
        );
        for (o_que, r) in [
            ("o áudio", audios),
            ("o texto", texto),
            ("a imagem", foto),
            ("o arquivo", arquivo),
            ("a hora", hora),
        ] {
            assert!(
                dentro(bolha, r),
                "{o_que} fora da bolha na {indice}: {r:?} em {bolha:?}"
            );
        }
        assert!(
            dentro(anexos, foto) && dentro(anexos, arquivo),
            "as peças no lugar delas na {indice}"
        );
    }
    // Só a imagem foi baixada: o áudio espera o play.
    assert_eq!(
        cenario.servidor.baixados(),
        cenario.servidor.pedidos_de(&imagem),
        "nenhum áudio antes do play"
    );
}

/// O texto e a gravação nas duas ordens, na do Bruno e na minha: (1) e (3) com o texto antes, (2)
/// e (4) com o áudio antes.
fn mensagens_do_texto_e_do_audio() -> Vec<serde_json::Value> {
    let texto = |id: i64, ordem: i32, conteudo: &str| serde_json::json!({"id": id, "ordem": ordem, "tipo": 1, "conteudo": conteudo});
    let gravacao =
        |id: i64, ordem: i32, audio: (&str, &str)| conteudo_de_audio(id, ordem, 5, audio, "audio.webm", Some(3.0));
    vec![
        mensagem(
            1,
            BRUNO,
            true,
            vec![
                texto(9101, 1, "Primeiro o texto, depois o áudio"),
                gravacao(9102, 2, AUDIO_1),
            ],
        ),
        mensagem(
            2,
            BRUNO,
            true,
            vec![
                gravacao(9103, 1, AUDIO_2),
                texto(9104, 2, "O áudio veio antes deste texto"),
            ],
        ),
        mensagem(
            3,
            EU,
            true,
            vec![texto(9105, 1, "O meu texto antes do áudio"), gravacao(9106, 2, AUDIO_3)],
        ),
        mensagem(
            4,
            EU,
            true,
            vec![
                gravacao(9107, 1, AUDIO_4),
                texto(9108, 2, "O meu texto depois do áudio"),
            ],
        ),
    ]
}

#[test]
fn o_texto_que_vem_antes_do_audio_fica_em_cima_dele_e_o_de_depois_embaixo_como_no_web() {
    let cenario = cenario_com(
        Some(3.0),
        mensagens_do_texto_e_do_audio(),
        RespostasDaTranscricao::default(),
    );
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &cenario, 4);

    for (indice, minha, antes, frase) in [
        (0, false, true, "Primeiro o texto"),
        (1, false, false, "O áudio veio antes"),
        (2, true, true, "O meu texto antes"),
        (3, true, false, "O meu texto depois"),
    ] {
        let b = bolha_vista(ui, &c, indice, minha);
        // O texto num `Markdown` só: o de cima quando vem antes do áudio, o de baixo quando vem
        // depois; o outro sai da bolha, vazio.
        let (usado, outro) = if antes {
            (b.texto_antes, b.texto)
        } else {
            (b.texto, b.texto_antes)
        };
        assert!(usado.visible(ui), "o texto da {indice}");
        assert!(
            usado.text(ui).contains(frase),
            "o texto da {indice}: {:?}",
            usado.text(ui)
        );
        assert!(
            !outro.visible(ui) && outro.text(ui).is_empty(),
            "o outro texto fora da {indice}: {:?}",
            outro.text(ui)
        );
        assert_eq!(b.audios.len(), 1, "um áudio na {indice}");
        // A hora duas vezes, como o web: no player (o `#audio-status` do `BolhaPadrao.vue`) e
        // embaixo da bolha (o `MensagemStatus`, que só a bolha só de áudio não leva).
        let p = audio(ui, &c, indice, minha);
        assert!(
            p.hora.visible(ui) && eh_hora(&p.hora.text(ui)),
            "a hora no áudio da {indice}: {:?}",
            p.hora.text(ui)
        );
        assert!(
            b.hora.visible(ui) && eh_hora(&b.hora.text(ui)),
            "a hora da bolha {indice}: {:?}",
            b.hora.text(ui)
        );
        // Na ordem dos conteúdos, e a hora no fim; tudo dentro da bolha.
        let em = |id: ComponentId| ui.absolute_rect(id).expect("o lugar");
        let (bolha, audios, texto, hora) = (em(b.bolha), em(b.lugar_dos_audios), em(usado.id), em(b.hora.id));
        let (primeiro, segundo) = if antes { (texto, audios) } else { (audios, texto) };
        assert!(
            em_cima(primeiro, segundo),
            "a ordem na {indice}: {primeiro:?} {segundo:?}"
        );
        assert!(
            em_cima(segundo, hora),
            "a hora embaixo na {indice}: {segundo:?} {hora:?}"
        );
        for (o_que, r) in [("o áudio", audios), ("o texto", texto), ("a hora", hora)] {
            assert!(
                dentro(bolha, r),
                "{o_que} fora da bolha na {indice}: {r:?} em {bolha:?}"
            );
        }
    }
}

#[test]
fn a_minha_gravacao_ainda_saindo_toca_o_arquivo_dela() {
    let cenario = cenario(Some(1.0));
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &cenario, 4);
    let arquivo: PathBuf = cenario.pasta.path().join("gravacao.webm");
    std::fs::write(&arquivo, b"\x1a\x45\xdf\xa3 gravacao falsa").expect("o arquivo da gravação");
    let anexo = AnexoLocal::descrever(&arquivo, true).expect("descreve");
    let envio = cenario.nucleo.envio().expect("com o banco, a fila").clone();
    cenario
        .rt
        .block_on(envio.enviar_com_anexos(DIRETA, "", vec![anexo]))
        .expect("na fila");
    assert!(
        esperar(ui, |ui| usize::try_from(c.lstMensagens.item_count(ui)).unwrap_or(0)
            == 5
            && VirtualList::visible(ui, c.lstMensagens.id).contains(&4)),
        "a minha saindo na lista"
    );
    let p = audio(ui, &c, 4, true);
    assert_eq!(p.botao.style(ui), ButtonStyle::TocarAudio);
    // Ainda saindo, não se transcreve (a minha que já foi, sim).
    assert!(!transcricao_do_audio(ui, &c, 4, true).lugar.visible(ui));
    assert!(transcricao_do_audio(ui, &c, 2, true).botao.visible(ui));
    clicar(ui, p.botao);
    assert!(esperar(ui, |_| cenario.falso.tocando()), "tocou");
    assert_eq!(cenario.falso.abertos(), [arquivo], "o arquivo escolhido, sem baixar");
    assert_eq!(cenario.servidor.baixados(), 0);
}

#[test]
fn transcrever_desliga_o_botao_mostra_a_roda_e_o_texto_chega_embaixo_do_audio() {
    let mut respostas = RespostasDaTranscricao {
        recursos: Some(COM_TRANSCRITOR),
        put_lento: true,
        ..RespostasDaTranscricao::default()
    };
    respostas.put.push_back(transcricao(1, "", ""));
    respostas.get.push_back(transcricao(1, "", ""));
    respostas.get.push_back(transcricao(2, "Bom dia, tudo bem?", ""));
    let cenario = cenario_com(Some(3.0), vec![gravacao_do_bruno(1, AUDIO_1, 0, "")], respostas);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &cenario, 1);

    let t = transcricao_do_audio(ui, &c, 0, false);
    assert!(t.lugar.visible(ui));
    assert!(t.botao.visible(ui) && t.botao.enabled(ui));
    assert_eq!(t.botao.text(ui), "Transcrever");
    assert!(!t.texto.visible(ui) && !t.transcrevendo.visible(ui) && !t.erro.visible(ui));

    // O pedido no ar: o botão desliga.
    clicar(ui, t.botao);
    assert!(
        esperar(ui, |ui| !transcricao_do_audio(ui, &c, 0, false).botao.enabled(ui)),
        "desligado com o pedido no ar"
    );
    // O botão desliga no clique, antes de o pedido chegar ao servidor falso: espera a chegada.
    assert!(
        esperar(ui, |_| cenario.servidor.pedidos_de_transcricao() == [AUDIO_1.1]),
        "o pedido chegou"
    );
    // Processando: a roda e "Transcrevendo...", sem o botão.
    assert!(
        esperar(ui, |ui| {
            let t = transcricao_do_audio(ui, &c, 0, false);
            t.transcrevendo.visible(ui) && t.roda.active(ui) && !t.botao.visible(ui)
        }),
        "transcrevendo"
    );
    // A consulta traz o texto, embaixo do áudio.
    assert!(
        esperar(ui, |ui| transcricao_do_audio(ui, &c, 0, false).texto.visible(ui)),
        "o texto chegou"
    );
    let t = transcricao_do_audio(ui, &c, 0, false);
    assert_eq!(t.texto.text(ui), "Bom dia, tudo bem?");
    assert!(!t.transcrevendo.visible(ui) && !t.botao.visible(ui));
    assert_eq!(
        cenario
            .servidor
            .http
            .recebidas_em("GET", "/api/anexo/transcricao")
            .len(),
        2
    );
}

#[test]
fn sem_transcritor_o_botao_some_e_o_ja_transcrito_continua() {
    let mut respostas = RespostasDaTranscricao {
        recursos: Some(SEM_TRANSCRITOR),
        ..RespostasDaTranscricao::default()
    };
    respostas.get.push_back(transcricao(1, "", ""));
    respostas.get.push_back(transcricao(1, "", ""));
    respostas.get.push_back(transcricao(2, "Chegou agora", ""));
    let mensagens = vec![
        gravacao_do_bruno(1, AUDIO_1, 0, ""),
        gravacao_do_bruno(2, AUDIO_2, 2, "Já transcrito"),
        gravacao_do_bruno(3, AUDIO_3, 2, ""),
        gravacao_do_bruno(4, AUDIO_4, 1, ""),
    ];
    let cenario = cenario_com(Some(3.0), mensagens, respostas);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &cenario, 4);

    // Nada transcrito: nada embaixo do áudio (sem o "Transcrever").
    assert!(!transcricao_do_audio(ui, &c, 0, false).lugar.visible(ui));
    // O já transcrito continua; o vazio diz que não houve fala.
    let t = transcricao_do_audio(ui, &c, 1, false);
    assert!(t.lugar.visible(ui) && t.texto.visible(ui) && !t.botao.visible(ui));
    assert_eq!(t.texto.text(ui), "Já transcrito");
    assert_eq!(
        transcricao_do_audio(ui, &c, 2, false).texto.text(ui),
        "(nenhuma fala reconhecida)"
    );
    // A pedida por outra pessoa, processando: a roda, e a consulta traz o texto.
    assert!(transcricao_do_audio(ui, &c, 3, false).transcrevendo.visible(ui));
    assert!(
        esperar(ui, |ui| transcricao_do_audio(ui, &c, 3, false).texto.visible(ui)),
        "o texto chegou"
    );
    assert_eq!(transcricao_do_audio(ui, &c, 3, false).texto.text(ui), "Chegou agora");
    assert!(cenario.servidor.pedidos_de_transcricao().is_empty(), "nada foi pedido");
}

#[test]
fn o_erro_do_transcritor_e_a_recusa_do_servidor_aparecem_embaixo() {
    // Sem ler os recursos: o "Transcrever" aparece até o servidor recusar.
    let mut respostas = RespostasDaTranscricao::default();
    respostas.put.push_back(transcricao(3, "", "Arquivo sem áudio"));
    respostas.put.push_back((400, NAO_CONFIGURADA.to_owned()));
    let cenario = cenario_com(Some(3.0), vec![gravacao_do_bruno(1, AUDIO_1, 0, "")], respostas);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &cenario, 1);

    // O erro do transcritor: o "Tentar de novo", com o motivo embaixo.
    clicar(ui, transcricao_do_audio(ui, &c, 0, false).botao);
    assert!(
        esperar(ui, |ui| transcricao_do_audio(ui, &c, 0, false).erro.visible(ui)),
        "o motivo embaixo"
    );
    let t = transcricao_do_audio(ui, &c, 0, false);
    assert_eq!(t.erro.text(ui), "Arquivo sem áudio");
    assert_eq!(t.botao.text(ui), "Não foi possível transcrever. Tentar de novo");
    assert!(t.botao.visible(ui) && t.botao.enabled(ui));

    // O servidor sem transcritor: o botão some, e o texto dele fica embaixo.
    clicar(ui, t.botao);
    assert!(
        esperar(ui, |ui| {
            let t = transcricao_do_audio(ui, &c, 0, false);
            !t.botao.visible(ui)
                && t.erro.visible(ui)
                && t.erro.text(ui) == "Transcrição não configurada: defina o parâmetro transcritor_url."
        }),
        "o botão some e o texto do servidor fica"
    );
    assert_eq!(cenario.servidor.pedidos_de_transcricao(), [AUDIO_1.1, AUDIO_1.1]);
}

/// A pasta das fotos: `CONVERSA_FOTOS` ou `target/fotos` na raiz do *workspace*.
fn pasta_das_fotos() -> PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// As fotos dos áudios no chat (para a comparação visual, 👤): parado (o do Bruno verde, o arquivo
/// com o nome, o meu, o com texto) e tocando (o meu no meio). Não rodam com os outros testes:
/// `cargo test -p conversa --test audio_no_chat fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_dos_audios() {
    let cenario = cenario(Some(12.0));
    let mut h = conversa::app_com(cenario.nucleo.clone())
        .expect("o app abre")
        .headless();
    let c = abrir_o_chat(&mut h.ui, &cenario, 4);
    foto(&mut h, "chat-audio-parado.png");
    let botao = audio(&h.ui, &c, 2, true).botao;
    clicar(&mut h.ui, botao);
    assert!(esperar(&mut h.ui, |_| cenario.falso.tocando()), "tocou");
    cenario.falso.avancar(4.2);
    tique(&mut h.ui, &c);
    foto(&mut h, "chat-audio-tocando.png");
}

/// A foto da transcrição (4.13): o texto embaixo do áudio, a que está transcrevendo, o
/// "Transcrever" na minha e o "Tentar de novo" depois do erro:
/// `cargo test -p conversa --test audio_no_chat fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_da_transcricao() {
    let mut respostas = RespostasDaTranscricao {
        recursos: Some(COM_TRANSCRITOR),
        ..RespostasDaTranscricao::default()
    };
    respostas.get.push_back(transcricao(1, "", ""));
    let mut minha = conteudo_de_audio(9003, 1, 5, AUDIO_3, "audio.webm", Some(8.0));
    minha["transcricao_status"] = 0.into();
    let mensagens = vec![
        gravacao_do_bruno(
            1,
            AUDIO_1,
            2,
            "Oi, Ana! Passei para lembrar da reunião de amanhã às 10h. Leva o relatório, por favor.",
        ),
        gravacao_do_bruno(2, AUDIO_2, 1, ""),
        mensagem(3, EU, false, vec![minha]),
        gravacao_do_bruno(4, AUDIO_4, 3, ""),
    ];
    let cenario = cenario_com(Some(3.0), mensagens, respostas);
    let mut h = conversa::app_com(cenario.nucleo.clone())
        .expect("o app abre")
        .headless();
    let _c = abrir_o_chat(&mut h.ui, &cenario, 4);
    foto(&mut h, "chat-audio-transcricao.png");
}

/// A tela de agora em `target/fotos/<nome>`, depois de sossegar.
fn foto(h: &mut aylis::headless::Headless, nome: &str) {
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    for _ in 0..20 {
        h.ui.process_posted();
        h.settle();
        std::thread::sleep(Duration::from_millis(5));
    }
    let _ = h.render_png();
    let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
    std::fs::write(fotos.join(nome), png).expect("a foto gravada");
}

/// O áudio com a `intensidade` gravada no envio.
fn com_a_onda(mut conteudo: serde_json::Value, intensidade: &[i32]) -> serde_json::Value {
    conteudo["intensidade"] = serde_json::json!(intensidade);
    conteudo
}

/// As alturas da onda de `onda` (0 a 1).
fn alturas(ui: &Ui, onda: Waveform) -> Vec<f32> {
    ui.get::<aylis::controls::Waveform>(onda.id)
        .map(|w| w.peaks().to_vec())
        .unwrap_or_default()
}

#[test]
fn com_a_onda_gravada_a_barra_e_a_onda_e_sem_ela_a_barra_fina() {
    let mensagens = vec![
        mensagem(
            1,
            BRUNO,
            false,
            vec![com_a_onda(
                conteudo_de_audio(9001, 1, 5, AUDIO_1, "audio.webm", Some(2.94)),
                &[0, 30, 100, 60, 5],
            )],
        ),
        mensagem(
            2,
            BRUNO,
            true,
            vec![conteudo_de_audio(9002, 1, 4, AUDIO_2, "reuniao.mp3", None)],
        ),
        mensagem(
            3,
            EU,
            false,
            vec![com_a_onda(
                conteudo_de_audio(9003, 1, 5, AUDIO_3, "audio.webm", Some(12.0)),
                &[40, 80],
            )],
        ),
    ];
    let cenario = cenario_com(Some(2.94), mensagens, RespostasDaTranscricao::default());
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &cenario, 3);

    // Com a onda: a barra é a onda (o mínimo de 12% do web), e a duração antes de tocar, sem baixar.
    let p = audio(ui, &c, 0, false);
    assert!(!p.onda.seek_bar(ui), "a onda é a barra");
    assert_eq!(alturas(ui, p.onda), [0.12, 0.3, 1.0, 0.6, 0.12]);
    assert_eq!(p.tempo.text(ui), "00:02");
    assert_eq!(alturas(ui, audio(ui, &c, 2, true).onda), [0.4, 0.8]);
    assert!(!audio(ui, &c, 2, true).onda.seek_bar(ui));
    // Sem a onda: a barra fina com o polegar, sem a onda de exemplo do modelo.
    let sem = audio(ui, &c, 1, false);
    assert!(sem.onda.seek_bar(ui));
    assert!(alturas(ui, sem.onda).is_empty());
    assert_eq!(cenario.servidor.baixados(), 0, "nada baixou");

    // Tocando, a onda pinta até a posição.
    clicar(ui, p.botao);
    assert!(esperar(ui, |_| cenario.falso.tocando()), "tocou");
    cenario.falso.avancar(1.5);
    tique(ui, &c);
    let p = audio(ui, &c, 0, false);
    assert!(!p.onda.paused(ui));
    assert!(
        (p.onda.position(ui) - 1.5).abs() < 1e-9,
        "a posição: {}",
        p.onda.position(ui)
    );
    assert!((p.onda.duration(ui) - 2.94).abs() < 1e-9);
    assert!(!p.onda.seek_bar(ui), "continua a onda");
}

/// A foto da onda (4.19): o áudio do Bruno com a onda, tocando no meio (a parte tocada em
/// destaque), o arquivo sem a onda (a barra fina) e o meu com a onda:
/// `cargo test -p conversa --test audio_no_chat fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_da_onda() {
    let fala = [
        8, 22, 46, 70, 88, 64, 40, 18, 30, 58, 92, 100, 76, 50, 26, 12, 34, 62, 84, 70, 44, 20, 10, 28, 54, 80, 96, 72,
        48, 24, 14, 36, 66, 90, 74, 52, 30, 16, 40, 68, 86, 60, 36, 18, 10, 24, 12, 6,
    ];
    let mensagens = vec![
        mensagem(
            1,
            BRUNO,
            false,
            vec![com_a_onda(
                conteudo_de_audio(9001, 1, 5, AUDIO_1, "audio.webm", Some(8.0)),
                &fala,
            )],
        ),
        mensagem(
            2,
            BRUNO,
            true,
            vec![conteudo_de_audio(9002, 1, 4, AUDIO_2, "reuniao.mp3", None)],
        ),
        mensagem(
            3,
            EU,
            false,
            vec![com_a_onda(
                conteudo_de_audio(9003, 1, 5, AUDIO_3, "audio.webm", Some(12.0)),
                &fala.iter().rev().copied().collect::<Vec<_>>(),
            )],
        ),
    ];
    let cenario = cenario_com(Some(8.0), mensagens, RespostasDaTranscricao::default());
    let mut h = conversa::app_com(cenario.nucleo.clone())
        .expect("o app abre")
        .headless();
    let c = abrir_o_chat(&mut h.ui, &cenario, 3);
    let botao = audio(&h.ui, &c, 0, false).botao;
    clicar(&mut h.ui, botao);
    assert!(esperar(&mut h.ui, |_| cenario.falso.tocando()), "tocou");
    cenario.falso.avancar(3.4);
    tique(&mut h.ui, &c);
    foto(&mut h, "chat-audio-onda.png");
}

/// A foto da sequência (4.20): o primeiro áudio da mensagem terminou (de volta ao total) e o
/// seguinte, o arquivo de áudio depois do texto, toca sozinho:
/// `cargo test -p conversa --test audio_no_chat fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_da_sequencia() {
    let mensagens = vec![
        mensagem(
            1,
            BRUNO,
            false,
            vec![
                conteudo_de_audio(9001, 1, 5, AUDIO_1, "audio.webm", Some(2.94)),
                serde_json::json!({"id": 9002, "ordem": 2, "tipo": 1, "conteudo": "E mais este, da reunião"}),
                conteudo_de_audio(9003, 3, 4, AUDIO_2, "reuniao.mp3", None),
            ],
        ),
        mensagem(
            2,
            BRUNO,
            false,
            vec![conteudo_de_audio(9004, 1, 5, AUDIO_3, "audio.webm", Some(12.0))],
        ),
    ];
    let cenario = cenario_com(Some(6.0), mensagens, RespostasDaTranscricao::default());
    let mut h = conversa::app_com(cenario.nucleo.clone())
        .expect("o app abre")
        .headless();
    let c = abrir_o_chat(&mut h.ui, &cenario, 2);
    let botao = audio(&h.ui, &c, 0, false).botao;
    clicar(&mut h.ui, botao);
    assert!(esperar(&mut h.ui, |_| cenario.falso.tocando()), "o primeiro tocou");
    cenario.falso.terminar();
    tique(&mut h.ui, &c);
    assert!(
        esperar(&mut h.ui, |_| cenario.falso.abertos().len() == 2
            && cenario.falso.tocando()),
        "o seguinte da mensagem tocou"
    );
    cenario.falso.avancar(2.0);
    tique(&mut h.ui, &c);
    foto(&mut h, "chat-audio-sequencia.png");
}

/// A foto da bolha com tudo (a junção da rodada 2): o texto, a gravação, a imagem e o arquivo, na
/// do Bruno e na minha: `cargo test -p conversa --test audio_no_chat fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_da_bolha_com_tudo() {
    let pasta = tempfile::tempdir().expect("pasta");
    let (imagem, bytes) = imagem_da_praia(pasta.path());
    let mensagens = vec![
        mensagem_com_tudo(1, BRUNO, AUDIO_1, &imagem),
        mensagem_com_tudo(2, EU, AUDIO_3, &imagem),
    ];
    let cenario = cenario_com(Some(4.0), mensagens, RespostasDaTranscricao::default());
    cenario.servidor.guardar(&imagem, bytes);
    let mut h = conversa::app_com(cenario.nucleo.clone())
        .expect("o app abre")
        .headless();
    let c = abrir_o_chat(&mut h.ui, &cenario, 2);
    for (indice, minha) in [(0, false), (1, true)] {
        assert!(
            esperar(&mut h.ui, |ui| bolha_vista(ui, &c, indice, minha)
                .pecas
                .first()
                .is_some_and(|p| com_imagem(ui, p.imagem))),
            "a miniatura da {indice}"
        );
    }
    // A minha, embaixo; depois, a do Bruno inteira, no alto.
    foto(&mut h, "chat-bolha-com-tudo.png");
    VirtualList::scroll_to_item(&mut h.ui, c.lstMensagens.id, 0, ScrollAlign::Start, 0.0);
    foto(&mut h, "chat-bolha-com-tudo-outro.png");
}

#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_do_texto_e_do_audio() {
    let cenario = cenario_com(
        Some(3.0),
        mensagens_do_texto_e_do_audio(),
        RespostasDaTranscricao::default(),
    );
    let mut h = conversa::app_com(cenario.nucleo.clone())
        .expect("o app abre")
        .headless();
    abrir_o_chat(&mut h.ui, &cenario, 4);
    // O texto antes e depois do áudio, na do Bruno e na minha.
    foto(&mut h, "chat-texto-e-audio.png");
}

/// A chave do áudio no player agora.
fn no_player(cenario: &Cenario) -> Option<String> {
    cenario.player.estado().chave
}

#[test]
fn o_audio_que_termina_toca_o_seguinte_da_mensagem_e_depois_o_de_baixo() {
    let mensagens = vec![
        mensagem(
            1,
            BRUNO,
            false,
            vec![
                conteudo_de_audio(9001, 1, 5, AUDIO_1, "audio.webm", Some(2.94)),
                serde_json::json!({"id": 9002, "ordem": 2, "tipo": 1, "conteudo": "E mais este"}),
                conteudo_de_audio(9003, 3, 4, AUDIO_2, "reuniao.mp3", None),
            ],
        ),
        mensagem(
            2,
            BRUNO,
            false,
            vec![conteudo_de_audio(9004, 1, 5, AUDIO_3, "audio.webm", Some(12.0))],
        ),
        mensagem(
            3,
            BRUNO,
            true,
            vec![serde_json::json!({"id": 9005, "ordem": 1, "tipo": 1, "conteudo": "Acabaram os áudios"})],
        ),
        mensagem(
            4,
            EU,
            false,
            vec![conteudo_de_audio(9006, 1, 5, AUDIO_4, "audio.webm", Some(5.0))],
        ),
    ];
    let cenario = cenario_com(Some(4.0), mensagens, RespostasDaTranscricao::default());
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &cenario, 4);

    clicar(ui, audio(ui, &c, 0, false).botao);
    assert!(esperar(ui, |_| cenario.falso.tocando()), "o primeiro tocou");
    assert_eq!(no_player(&cenario).as_deref(), Some("42:1:1"));
    // O fim do primeiro: o seguinte da mesma mensagem (o arquivo de áudio, depois do texto).
    cenario.falso.terminar();
    tique(ui, &c);
    assert!(
        esperar(ui, |_| cenario.falso.abertos().len() == 2 && cenario.falso.tocando()),
        "o seguinte da mensagem tocou"
    );
    assert_eq!(no_player(&cenario).as_deref(), Some("42:1:3"));
    assert_eq!(cenario.falso.extensoes().last().map(String::as_str), Some("mp3"));
    // O fim da mensagem: o primeiro da de baixo, que baixa e passa a ouvido (o POST dela).
    cenario.falso.terminar();
    tique(ui, &c);
    assert!(
        esperar(ui, |_| cenario.falso.abertos().len() == 3 && cenario.falso.tocando()),
        "o de baixo tocou"
    );
    assert_eq!(no_player(&cenario).as_deref(), Some("42:2:1"));
    assert!(esperar(ui, |_| cenario.servidor.ouvidas() == [1, 2]), "as duas ouvidas");
    assert!(
        esperar(ui, |ui| audio(ui, &c, 1, false).botao.style(ui)
            == ButtonStyle::TocarAudio),
        "a de baixo deixa de ser verde"
    );
    // A mensagem de baixo não tem áudio: a sequência para (a minha, mais abaixo, não toca).
    cenario.falso.terminar();
    tique(ui, &c);
    sossegar(ui);
    tique(ui, &c);
    assert_eq!(cenario.falso.abertos().len(), 3, "nada mais tocou");
    assert!(!cenario.falso.tocando());
    assert_eq!(cenario.servidor.baixados(), 3);
    assert!(!c.tmrAudio.enabled(ui), "parado, o tmrAudio desliga");
}

#[test]
fn a_sequencia_nao_passa_na_frente_do_audio_pedido_no_meio() {
    let cenario = cenario(Some(4.0));
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &cenario, 4);

    clicar(ui, audio(ui, &c, 0, false).botao);
    assert!(esperar(ui, |_| cenario.falso.tocando()), "o primeiro tocou");
    // O primeiro termina e, antes do tique, a pessoa pede o último (o com texto).
    cenario.falso.terminar();
    clicar(ui, audio(ui, &c, 3, false).botao);
    tique(ui, &c);
    assert!(
        esperar(ui, |_| cenario.falso.abertos().len() == 2 && cenario.falso.tocando()),
        "o pedido tocou"
    );
    sossegar(ui);
    assert_eq!(
        no_player(&cenario).as_deref(),
        Some("42:4:2"),
        "o pedido, não o de baixo"
    );
    assert_eq!(
        cenario.falso.extensoes(),
        ["webm", "webm"],
        "o arquivo de áudio (mp3) não tocou"
    );
}

#[test]
fn a_sequencia_nao_passa_na_frente_do_mesmo_tocado_de_novo_nem_do_outro_pausado() {
    let cenario = cenario(Some(4.0));
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &cenario, 4);

    clicar(ui, audio(ui, &c, 1, false).botao);
    assert!(esperar(ui, |_| cenario.falso.tocando()), "o arquivo de áudio tocou");
    // Ele termina e, antes do tique, a pessoa toca o mesmo de novo: continua ele.
    cenario.falso.terminar();
    clicar(ui, audio(ui, &c, 1, false).botao);
    tique(ui, &c);
    sossegar(ui);
    assert_eq!(no_player(&cenario).as_deref(), Some("42:2:1"));
    assert!(cenario.falso.tocando(), "o mesmo, de novo");
    assert_eq!(cenario.falso.abertos().len(), 1, "o de baixo não abriu");
    // Termina de novo e, antes do tique, a pessoa toca o de cima e o pausa: fica pausado nele.
    cenario.falso.terminar();
    clicar(ui, audio(ui, &c, 0, false).botao);
    assert!(
        esperar(ui, |_| cenario.falso.abertos().len() == 2 && cenario.falso.tocando()),
        "o de cima tocou"
    );
    clicar(ui, audio(ui, &c, 0, false).botao);
    assert!(!cenario.falso.tocando(), "pausado");
    tique(ui, &c);
    sossegar(ui);
    assert_eq!(
        no_player(&cenario).as_deref(),
        Some("42:1:1"),
        "o pausado, não o de baixo"
    );
    assert_eq!(cenario.falso.abertos().len(), 2, "nada mais abriu");
    assert_eq!(cenario.servidor.baixados(), 2);
}
