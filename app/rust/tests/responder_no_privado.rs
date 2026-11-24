//! Teste da 7.22 (`TODO.md`, FC-512, ENV-07; W `MensagemAcoes.vue` e `stores/chat.ts`
//! `responderNoPrivado`; K `feature/chat` `ChatViewModel.responderNoPrivado`): o "Responder no
//! privado" do menu da mensagem, sem janela de verdade, com o banco em memória e o servidor, os
//! downloads e o socket falsos (nada sai da máquina; o apoio é o do `encaminhar.rs`):
//! - o item fica no menu do grupo, depois do "Responder", só na mensagem de outra pessoa e com as
//!   permissões `responder` e `encaminhar`;
//! - o clique abre a direta com quem mandou (criada antes, se não existe), com a faixa
//!   "Encaminhando de <remetente>" e o foco no campo;
//! - o Enter manda a encaminhada (`tipo: 2`) com os conteúdos dela primeiro e o comentário depois;
//!   com o campo vazio, só os conteúdos dela;
//! - o Esc desiste, e a próxima vai sem a referência.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::controls::{Popover, VirtualList};
use aylis::core::{ComponentId, Key, KeyEvent, PointF, PointerButton, PointerEvent, RectF, Ui};
use conversa::generated::FrmChatComponents;
use conversa::telas::chat::gravacao::{ConfigDaGravacao, usar_na_gravacao};
use conversa::telas::chat::ligacao as chat;
use conversa_banco::Banco;
use conversa_dados::{COTA_PADRAO, CacheDeAnexos, ConfigDoEnvio, ConfigDoNucleo, Nucleo, resumir};
use conversa_midia::MicrofoneFalso;
use conversa_modelo::permissoes::codigo;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{
    AnexosFalsos, DownloadsFalsos, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia,
};
use serde_json::{Value, json};

const PRAZO: Duration = Duration::from_secs(10);
/// O tempo em que nada deve acontecer (a tela já teve as voltas dela).
const QUIETO: Duration = Duration::from_millis(300);
const SENHA: &str = "senha-do-teste-do-responder-no-privado";
/// A direta com o Bruno, da *fixture* da lista: a conversa das mensagens.
const DIRETA: i64 = 42;
/// O grupo "Projeto" da *fixture*.
const PROJETO: i64 = 44;
/// A direta que o `PUT /conversa` cria.
const CRIADA: i64 = 45;
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;
/// A Carla, sem direta, com o e-mail do "projeto".
const CARLA: i64 = 10;

/// As linhas do grupo: o texto do Bruno, a foto da Carla com a legenda (as ordens 4 e 9, fora de
/// 1..n) e a minha.
const DO_BRUNO: usize = 0;
const DA_CARLA: usize = 1;
const MINHA: usize = 2;

/// Os contatos do servidor: eu, o Bruno (que já tem a direta 42) e duas pessoas sem direta, uma
/// sem e-mail e outra com o e-mail do "projeto".
const CONTATOS: &str = r#"[
    {"id":7,"nome":"Ana Souza","login":"ana.souza","email":"ana@exemplo.test"},
    {"id":8,"nome":"Bruno Lima","login":"bruno"},
    {"id":9,"nome":"Conceição Dias","login":"conceicao"},
    {"id":10,"nome":"Carla Ávila","login":"carla","email":"carla@projeto.test"}
]"#;

/// As permissões de uso que o teste usa, todas ligadas.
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

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime")
}

/// Uma paisagem de `largura` × `altura` em BMP de 24 bits (o céu, o mar e o sol).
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
            let [r, g, bl] = if fy > 0.62 {
                [20, (90.0 + 60.0 * fx) as u8, (150.0 + 60.0 * (1.0 - fy)) as u8]
            } else {
                [(120.0 + 120.0 * fy) as u8, (170.0 + 60.0 * fy) as u8, 240]
            };
            b.extend_from_slice(&[bl, g, r]);
        }
        while b.len() - inicio < linha as usize {
            b.push(0);
        }
    }
    b
}

/// As mensagens da direta, no formato do `GET /mensagens`: o texto do Bruno e a foto dele com a
/// legenda, a foto na ordem 4 e a legenda na 9.
fn mensagens_da_direta(foto: &str) -> Value {
    json!([
        {
            "id": 400, "remetente_id": BRUNO, "remetente": "Bruno", "conversa_id": DIRETA,
            "inserida": "2026-11-15T13:40:00.000Z", "recebida": true, "visualizada": true,
            "conteudos": [{"id": 9400, "ordem": 1, "tipo": 1, "conteudo": "Você vem amanhã para a reunião das nove?"}],
        },
        {
            "id": 401, "remetente_id": BRUNO, "remetente": "Bruno", "conversa_id": DIRETA,
            "inserida": "2026-11-15T13:41:00.000Z", "recebida": true, "visualizada": true,
            "conteudos": [
                {"id": 9411, "ordem": 9, "tipo": 1, "conteudo": "A planta da sala nova"},
                {"id": 9410, "ordem": 4, "tipo": 2, "conteudo": foto, "nome": "planta.bmp", "extensao": "bmp"},
            ],
        },
    ])
}

/// A `mensagem_referencia` que o servidor monta para a citação de `citada`.
fn referencia(tipo: i64, citada: &Value) -> Value {
    json!({
        "tipo": tipo,
        "mensagem": {
            "id": citada["id"],
            "conversa_id": citada["conversa_id"],
            "remetente": citada["remetente"],
            "inserida": citada["inserida"],
            "excluida_em": Value::Null,
            "conteudos": citada["conteudos"],
            "mensagem_referencia": Value::Null,
        }
    })
}

/// O servidor falso: a lista da *fixture* (com a direta que o `PUT /conversa/usuario` cria), os
/// contatos, as permissões de uso, as mensagens de cada conversa e o `PUT /mensagem`, que grava a
/// nova na conversa do corpo, com a citação montada, como o servidor.
struct Servidor {
    http: ServidorHttpFalso,
    _anexos: AnexosFalsos,
    /// O identificador da foto da Carla (no grupo) e do Bruno (na direta).
    foto: String,
}

impl Servidor {
    async fn subir(pasta: &Path, permissoes: Vec<&'static str>) -> Self {
        let http = ServidorHttpFalso::subir().await;
        let downloads = DownloadsFalsos::novo(&http);
        let anexos = AnexosFalsos::novo(&http);
        let bytes = paisagem(480, 300);
        let caminho = pasta.join("planta.bmp");
        std::fs::write(&caminho, &bytes).expect("o arquivo do teste");
        let foto = resumir(&caminho).expect("o resumo").0;
        downloads.guardar(&foto, bytes);
        let listas: Arc<Mutex<HashMap<i64, Value>>> = Arc::new(Mutex::new(HashMap::from([
            (DIRETA, mensagens_da_direta(&foto)),
            (PROJETO, mensagens_do_grupo(&foto)),
        ])));
        let fixture: Value =
            serde_json::from_str(&fixtures::ler("conversas-casos.json")).expect("a fixture das conversas");
        let conversas = Arc::new(Mutex::new(fixture));
        let permissoes = serde_json::to_string(&permissoes).expect("as permissões");
        http.despachar({
            let anexos = anexos.clone();
            move |r| {
                if let Some(resposta) = downloads.responder(r).or_else(|| anexos.responder(r)) {
                    return Some(resposta);
                }
                match (r.metodo.as_str(), r.caminho()) {
                    ("GET", "/api/mensagens") => {
                        let conversa: i64 = r.parametro("conversa")?.parse().ok()?;
                        let listas = listas.lock().unwrap_or_else(PoisonError::into_inner);
                        let lista = listas.get(&conversa).cloned().unwrap_or_else(|| json!([]));
                        Some(RespostaFalsa::json(200, &lista.to_string()))
                    }
                    ("PUT", "/api/mensagem") => {
                        let corpo: Value = serde_json::from_str(r.corpo_texto().unwrap_or("{}")).ok()?;
                        let mut listas = listas.lock().unwrap_or_else(PoisonError::into_inner);
                        Some(RespostaFalsa::json(200, &gravar_a_nova(&mut listas, &corpo).to_string()))
                    }
                    ("GET", "/api/conversas") => Some(RespostaFalsa::json(
                        200,
                        &conversas.lock().unwrap_or_else(PoisonError::into_inner).to_string(),
                    )),
                    ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                    ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, CONTATOS)),
                    ("GET", "/api/usuario/permissoes") => Some(RespostaFalsa::json(200, &permissoes)),
                    ("PUT", "/api/conversa") => Some(RespostaFalsa::json(
                        200,
                        &format!(
                            r#"{{"id":{CRIADA},"descricao":"","tipo":1,"inserida":"2026-11-15T14:00:00.000Z","criado_por":7}}"#
                        ),
                    )),
                    ("PUT", "/api/conversa/usuario") => {
                        let corpo: Value = serde_json::from_str(r.corpo_texto().unwrap_or("{}")).ok()?;
                        let usuario = corpo["usuario_id"].as_i64()?;
                        if usuario != EU
                            && let Some(lista) = conversas
                                .lock()
                                .unwrap_or_else(PoisonError::into_inner)
                                .as_array_mut()
                        {
                            lista.push(json!({
                                "id": CRIADA, "descricao": null, "nome": "Carla Ávila", "tipo": 1,
                                "destinatario_id": usuario, "mensagens_sem_visualizar": 0,
                            }));
                        }
                        Some(RespostaFalsa::json(
                            200,
                            &format!(r#"{{"id":500,"conversa_id":{CRIADA},"usuario_id":{usuario}}}"#),
                        ))
                    }
                    ("POST", "/api/conversa/gravando" | "/api/conversa/digitando") => {
                        Some(RespostaFalsa::json(200, "{}"))
                    }
                    _ => sincronizacao_vazia(r),
                }
            }
        });
        Self {
            http,
            _anexos: anexos,
            foto,
        }
    }

    /// Os corpos dos `PUT /mensagem`, na ordem.
    fn enviadas(&self) -> Vec<Value> {
        self.http
            .recebidas_em("PUT", "/api/mensagem")
            .iter()
            .filter_map(|r| serde_json::from_str(r.corpo_texto()?).ok())
            .collect()
    }

    /// Os `usuario_id` dos `PUT /conversa/usuario`, na ordem.
    fn membros_incluidos(&self) -> Vec<i64> {
        self.http
            .recebidas_em("PUT", "/api/conversa/usuario")
            .iter()
            .filter_map(|r| serde_json::from_str::<Value>(r.corpo_texto()?).ok()?["usuario_id"].as_i64())
            .collect()
    }
}

/// O que o servidor faz com o `PUT /mensagem`: grava a nova na conversa do corpo (com a citação
/// montada a partir da `origem_mensagem_id`, procurada em todas) e devolve a criada.
fn gravar_a_nova(listas: &mut HashMap<i64, Value>, corpo: &Value) -> Value {
    let conversa_id = corpo["conversa_id"].as_i64().unwrap_or_default();
    let quantas: usize = listas.values().filter_map(Value::as_array).map(Vec::len).sum();
    let id = 600 + i64::try_from(quantas).unwrap_or(0);
    let conteudos: Vec<Value> = corpo["conteudos"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .enumerate()
        .map(|(i, mut c)| {
            c["id"] = (9600 + id * 10 + i64::try_from(i).unwrap_or(0)).into();
            c
        })
        .collect();
    let citacao = corpo["mensagem_referencia"]["origem_mensagem_id"]
        .as_i64()
        .and_then(|origem| {
            listas
                .values()
                .filter_map(Value::as_array)
                .flatten()
                .find(|m| m["id"].as_i64() == Some(origem))
                .cloned()
        })
        .map(|citada| referencia(corpo["mensagem_referencia"]["tipo"].as_i64().unwrap_or(1), &citada));
    let inserida = format!("2026-11-15T14:00:{:02}.000Z", id % 60);
    let mut nova = json!({
        "id": id, "remetente_id": EU, "remetente": "Ana", "conversa_id": conversa_id,
        "inserida": inserida, "recebida": false, "visualizada": false, "conteudos": conteudos,
    });
    if let Some(citacao) = &citacao {
        nova["mensagem_referencia"] = citacao.clone();
    }
    if let Some(lista) = listas.entry(conversa_id).or_insert_with(|| json!([])).as_array_mut() {
        lista.push(nova);
    }
    json!({
        "id": id, "usuario_id": EU, "conversa_id": conversa_id, "inserida": inserida, "alterada": null,
        "visivel_em": null, "excluida_em": null, "excluida_por": null, "mensagem_referencia": citacao,
    })
}

/// O núcleo com o banco em memória, o cache na `pasta`, o servidor e o socket falsos, as
/// permissões de uso do servidor e a sessão da Ana (7), com a lista e os contatos já chegados. A
/// fila espera uma hora para tentar de novo.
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
        && nucleo.contatos().is_some_and(|c| c.outros().len() >= 3)
        && nucleo.permissoes().de_uso().atual().carregou())
    {
        assert!(inicio.elapsed() < PRAZO, "a direta, os contatos e as permissões");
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

/// O cenário com as `permissoes` de uso que o servidor devolve.
fn cenario_com(permissoes: &[&'static str]) -> Cenario {
    let rt = runtime();
    let pasta = tempfile::tempdir().expect("pasta");
    let servidor = rt.block_on(Servidor::subir(pasta.path(), permissoes.to_vec()));
    let socket = SocketFalso::novo();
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

fn cenario() -> Cenario {
    cenario_com(&TODAS)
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

/// A janela principal e o chat da `conversa` abertos, com as `quantas` mensagens à mostra.
fn abrir_o_chat(ui: &mut Ui, cenario: &Cenario, conversa: i64, quantas: usize) -> (ComponentId, FrmChatComponents) {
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
    chat::abrir(ui, &cenario.nucleo, conversa).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    let lista = c.lstMensagens.id;
    assert!(
        esperar(ui, |ui| usize::try_from(c.lstMensagens.item_count(ui))
            .is_ok_and(|n| n == quantas)
            && (0..quantas).all(|i| VirtualList::visible(ui, lista).contains(&i))),
        "as mensagens à mostra"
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

fn chat_aberto(ui: &Ui) -> Option<(FrmChatComponents, i64)> {
    chat::aberto(ui)
}

/// A pasta das fotos: `CONVERSA_FOTOS` ou `target/fotos` na raiz do *workspace*.
fn pasta_das_fotos() -> PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// As mensagens do grupo "Projeto", no formato do `GET /mensagens`: o texto do Bruno (que tem a
/// direta 42 comigo), a foto da Carla com a legenda (ela não tem direta; a foto na ordem 4 e a
/// legenda na 9) e uma minha.
fn mensagens_do_grupo(foto: &str) -> Value {
    json!([
        {
            "id": 410, "remetente_id": BRUNO, "remetente": "Bruno", "conversa_id": PROJETO,
            "inserida": "2026-11-15T13:30:00.000Z", "recebida": true, "visualizada": true,
            "conteudos": [{"id": 9500, "ordem": 1, "tipo": 1, "conteudo": "Quem cuida da ata da reunião?"}],
        },
        {
            "id": 411, "remetente_id": CARLA, "remetente": "Carla", "conversa_id": PROJETO,
            "inserida": "2026-11-15T13:31:00.000Z", "recebida": true, "visualizada": true,
            "conteudos": [
                {"id": 9511, "ordem": 9, "tipo": 1, "conteudo": "O quadro da sprint"},
                {"id": 9510, "ordem": 4, "tipo": 2, "conteudo": foto, "nome": "quadro.bmp", "extensao": "bmp"},
            ],
        },
        {
            "id": 412, "remetente_id": EU, "remetente": "Ana", "conversa_id": PROJETO,
            "inserida": "2026-11-15T13:32:00.000Z", "recebida": true, "visualizada": true,
            "conteudos": [{"id": 9520, "ordem": 1, "tipo": 1, "conteudo": "Eu posso."}],
        },
    ])
}

/// O "Responder no privado" do menu da linha `indice` do grupo: o item está à mostra e é clicado.
fn responder_no_privado(ui: &mut Ui, principal: ComponentId, c: &FrmChatComponents, indice: usize) {
    abrir_o_menu(ui, principal, c, indice);
    assert!(c.btnResponderNoPrivado.visible(ui), "o Responder no privado no menu");
    assert!(ui.click(c.btnResponderNoPrivado.id), "o clique no Responder no privado");
    ui.process_posted();
}

/// O chat aberto passou para a conversa `conversa_id`, com a faixa "Encaminhando de …" à mostra.
fn esperar_a_direta(ui: &mut Ui, conversa_id: i64) -> FrmChatComponents {
    assert!(
        esperar(ui, |ui| chat_aberto(ui).is_some_and(
            |(d, id)| id == conversa_id && d.pnlRespondendoMensagem.visible(ui)
        )),
        "o chat passa para a direta {conversa_id}, com a faixa"
    );
    sossegar(ui);
    chat_aberto(ui).map(|(d, _)| d).expect("o chat da direta")
}

/// O item fica no menu do grupo, logo depois do "Responder", só na mensagem de outra pessoa; na
/// minha e na direta, não (W `isGroup && !isOwn`).
#[test]
fn o_item_fica_so_no_grupo_na_mensagem_de_outra_pessoa_depois_do_responder() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario, PROJETO, 3);

    abrir_o_menu(ui, principal, &c, DO_BRUNO);
    assert!(c.btnResponderNoPrivado.visible(ui), "na do Bruno, no grupo");
    assert_eq!(c.btnResponderNoPrivado.text(ui), "Responder no privado");
    let (responder, privado) = (
        lugar(ui, c.btnResponderMensagem.id),
        lugar(ui, c.btnResponderNoPrivado.id),
    );
    assert!(
        privado.y >= responder.bottom() - 0.5,
        "logo depois do Responder: {responder:?} {privado:?}"
    );
    let menu = lugar(ui, c.popAcoesMensagem.id);
    assert!(privado.bottom() <= menu.bottom() + 0.5, "o menu cresce com o item");
    tecla(ui, principal, Key::Escape);
    assert!(
        esperar(ui, |ui| !Popover::is_open(ui, c.popAcoesMensagem.id)),
        "o menu fecha"
    );

    abrir_o_menu(ui, principal, &c, MINHA);
    assert!(!c.btnResponderNoPrivado.visible(ui), "na minha, não");
    tecla(ui, principal, Key::Escape);
    assert!(
        esperar(ui, |ui| !Popover::is_open(ui, c.popAcoesMensagem.id)),
        "o menu fecha"
    );

    chat::abrir(ui, &cenario.nucleo, DIRETA).expect("a direta abre");
    let (d, _) = chat_aberto(ui).expect("o chat da direta");
    assert!(
        esperar(ui, |ui| d.lstMensagens.item_count(ui) == 2
            && VirtualList::visible(ui, d.lstMensagens.id).contains(&0)),
        "as mensagens da direta"
    );
    sossegar(ui);
    abrir_o_menu(ui, principal, &d, 0);
    assert!(!d.btnResponderNoPrivado.visible(ui), "na direta, não");
}

/// O clique abre a direta que já existe com o Bruno, com a faixa "Encaminhando de Bruno" e o foco
/// no campo; o Enter com o campo vazio manda a encaminhada (`tipo: 2`) só com os conteúdos dela,
/// e a faixa sai.
#[test]
fn o_clique_abre_a_direta_com_a_faixa_e_o_campo_vazio_manda_so_a_encaminhada() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario, PROJETO, 3);

    responder_no_privado(ui, principal, &c, DO_BRUNO);
    let d = esperar_a_direta(ui, DIRETA);
    assert!(
        cenario.servidor.http.recebidas_em("PUT", "/api/conversa").is_empty(),
        "a direta que já existe não é criada de novo"
    );
    assert_eq!(d.lblRespondendoMensagem.text(ui), "Encaminhando de Bruno");
    assert_eq!(d.lblResumoRespondendoMensagem.text(ui), "Quem cuida da ata da reunião?");
    assert_eq!(ui.focused(principal), Some(d.memMensagem.id), "o foco no campo");
    assert!(d.btnEnviar.visible(ui), "o enviar aparece com o campo vazio");

    ui.set_focus(d.memMensagem.id);
    tecla(ui, principal, Key::Enter);
    assert!(
        esperar(ui, |_| cenario.servidor.enviadas().len() == 1),
        "a encaminhada foi"
    );
    assert_eq!(
        cenario.servidor.enviadas()[0],
        json!({"conversa_id": DIRETA,
        "mensagem_referencia": {"tipo": 2, "origem_mensagem_id": 410},
        "conteudos": [{"ordem": 1, "tipo": 1, "conteudo": "Quem cuida da ata da reunião?"}]})
    );
    assert!(esperar(ui, |ui| !d.pnlRespondendoMensagem.visible(ui)), "a faixa sai");
}

/// Com a Carla, que não tem direta comigo, a direta é criada antes (`PUT /conversa` e os dois
/// membros); o comentário vai depois dos conteúdos dela (a foto pelo identificador, sem subir de
/// novo, e a legenda), renumerados.
#[test]
fn sem_a_direta_ela_e_criada_e_o_comentario_vai_depois_dos_conteudos_da_original() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario, PROJETO, 3);

    responder_no_privado(ui, principal, &c, DA_CARLA);
    let d = esperar_a_direta(ui, CRIADA);
    assert_eq!(cenario.servidor.membros_incluidos(), [EU, CARLA]);
    assert_eq!(d.lblRespondendoMensagem.text(ui), "Encaminhando de Carla");

    ui.set_focus(d.memMensagem.id);
    ui.text_input(principal, "Combinado, eu atualizo");
    ui.process_posted();
    tecla(ui, principal, Key::Enter);
    assert!(
        esperar(ui, |_| cenario.servidor.enviadas().len() == 1),
        "a encaminhada foi"
    );
    assert_eq!(
        cenario.servidor.enviadas()[0],
        json!({"conversa_id": CRIADA,
        "mensagem_referencia": {"tipo": 2, "origem_mensagem_id": 411},
        "conteudos": [
            {"ordem": 1, "tipo": 2, "conteudo": cenario.servidor.foto},
            {"ordem": 2, "tipo": 1, "conteudo": "O quadro da sprint"},
            {"ordem": 3, "tipo": 1, "conteudo": "Combinado, eu atualizo"},
        ]})
    );
    assert!(
        cenario.servidor.http.recebidas_em("PUT", "/api/anexo").is_empty(),
        "a foto não sobe de novo"
    );
}

/// O Esc com a faixa (como o × "Cancelar resposta") desiste: a faixa sai, o campo vazio não manda
/// nada, e o texto vai sem a referência.
#[test]
fn o_esc_desiste_e_a_mensagem_vai_sem_a_encaminhada() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario, PROJETO, 3);

    responder_no_privado(ui, principal, &c, DO_BRUNO);
    let d = esperar_a_direta(ui, DIRETA);
    ui.set_focus(d.memMensagem.id);
    tecla(ui, principal, Key::Escape);
    assert!(esperar(ui, |ui| !d.pnlRespondendoMensagem.visible(ui)), "a faixa sai");
    tecla(ui, principal, Key::Enter);
    sossegar(ui);
    assert!(cenario.servidor.enviadas().is_empty(), "o campo vazio não manda nada");

    ui.text_input(principal, "Oi");
    ui.process_posted();
    tecla(ui, principal, Key::Enter);
    assert!(
        esperar(ui, |_| cenario.servidor.enviadas().len() == 1),
        "a mensagem foi"
    );
    assert_eq!(
        cenario.servidor.enviadas()[0],
        json!({"conversa_id": DIRETA, "conteudos": [{"ordem": 1, "tipo": 1, "conteudo": "Oi"}]})
    );
}

/// Sem a permissão `encaminhar` (a resposta vai encaminhada), o item some.
#[test]
fn sem_a_permissao_de_encaminhar_o_item_some() {
    let cenario = cenario_com(&[codigo::REAGIR, codigo::RESPONDER, codigo::IMAGEM]);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario, PROJETO, 3);

    abrir_o_menu(ui, principal, &c, DO_BRUNO);
    assert!(c.btnResponderMensagem.visible(ui), "o Responder fica");
    assert!(!c.btnResponderNoPrivado.visible(ui), "o Responder no privado sai");
}

#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_do_responder_no_privado() {
    let cenario = cenario();
    let mut h = conversa::app_com(cenario.nucleo.clone())
        .expect("o app abre")
        .headless();
    let (principal, c) = abrir_o_chat(&mut h.ui, &cenario, PROJETO, 3);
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
        std::fs::write(fotos.join(format!("responder-no-privado-{nome}.png")), png).expect("a foto gravada");
    };

    abrir_o_menu(&mut h.ui, principal, &c, DA_CARLA);
    foto(&mut h, "menu");
    assert!(h.ui.click(c.btnResponderNoPrivado.id));
    let d = esperar_a_direta(&mut h.ui, CRIADA);
    foto(&mut h, "faixa");
    h.ui.set_focus(d.memMensagem.id);
    h.ui.text_input(principal, "Combinado, eu atualizo");
    h.ui.process_posted();
    tecla(&mut h.ui, principal, Key::Enter);
    assert!(
        esperar(&mut h.ui, |ui| d.lstMensagens.item_count(ui) == 1),
        "a encaminhada na direta"
    );
    foto(&mut h, "enviada");
}
