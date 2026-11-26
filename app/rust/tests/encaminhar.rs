//! Teste da 7.9 (`TODO.md`, FC-506, ENV-08; W `ForwardMessageModal.vue`, `MensagemAcoes.vue` e
//! `stores/chat.ts` `encaminharMensagemParaConversa`/`encaminharMensagemParaContato`; K
//! `feature/chat` `Encaminhar.kt` e `ChatViewModel.encaminhar`): o "Encaminhar" do menu da
//! mensagem, sem janela de verdade, com o banco em memória e o servidor, os downloads e o socket
//! falsos (nada sai da máquina):
//! - o item fica no menu, depois do "Responder", com a permissão `encaminhar`;
//! - a janela mostra a mensagem escolhida e os destinos do web: as conversas (menos a da mensagem)
//!   e os contatos sem a direta, com a etiqueta; a busca filtra no título e na descrição, e sem
//!   nada mostra "Nenhum destino encontrado.";
//! - escolher uma conversa (o clique) manda pela fila o `PUT /mensagem` com a referência de tipo 2
//!   e os conteúdos renumerados de 1 a n, e o chat passa para o destino, com a otimista já
//!   "Encaminhado de";
//! - escolher um contato (o Enter na linha) cria a direta antes e manda nela;
//! - sem a permissão de um tipo encaminhado (S28), o aviso, e nada vai; sem a `encaminhar`, o item
//!   some;
//! - o Esc e o × fecham sem mandar, e o foco volta para onde estava;
//! - com a janela aberta, o Ctrl+, não troca de seção, e o "Sair da conta" a fecha sem mandar.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::controls::{Popover, VirtualList};
use aylis::core::{ComponentId, Key, KeyEvent, Modifiers, PointF, PointerButton, PointerEvent, RectF, Ui};
use aylis::prelude::Markdown;
use conversa::componentes::dialogos;
use conversa::generated::{FrmChatComponents, FrmConfirmacao, FrmEncaminharComponents, Label};
use conversa::telas::chat::encaminhar as janela;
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
const SENHA: &str = "senha-do-teste-do-encaminhar";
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

/// As linhas do chat: o texto do Bruno e a foto dele com a legenda (as ordens 4 e 9, fora de 1..n).
const TEXTO: usize = 0;
const FOTO: usize = 1;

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
    /// O identificador da foto da linha [`FOTO`].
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
        let listas: Arc<Mutex<HashMap<i64, Value>>> =
            Arc::new(Mutex::new(HashMap::from([(DIRETA, mensagens_da_direta(&foto))])));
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

/// A janela principal e o chat da direta abertos, com as duas mensagens à mostra.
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
    let lista = c.lstMensagens.id;
    assert!(
        esperar(ui, |ui| c.lstMensagens.item_count(ui) == 2
            && (0..2).all(|i| VirtualList::visible(ui, lista).contains(&i))),
        "as duas mensagens à mostra"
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

/// O "Encaminhar" do menu da linha `indice`: a janela abre. Devolve os componentes dela.
fn encaminhar(ui: &mut Ui, principal: ComponentId, c: &FrmChatComponents, indice: usize) -> FrmEncaminharComponents {
    abrir_o_menu(ui, principal, c, indice);
    assert!(c.btnEncaminharMensagem.visible(ui), "o Encaminhar no menu");
    assert!(ui.click(c.btnEncaminharMensagem.id), "o clique no Encaminhar");
    assert!(esperar(ui, |ui| janela::aberta(ui).is_some()), "a janela abre");
    let e = janela::aberta(ui).expect("a janela");
    sossegar(ui);
    e
}

/// As linhas à mostra na janela: o título, a descrição e a etiqueta de cada uma.
fn linhas(ui: &Ui, e: &FrmEncaminharComponents) -> Vec<(String, String, String)> {
    let lista = e.lstDestinos.id;
    if !e.lstDestinos.visible(ui) {
        return Vec::new();
    }
    let quantas = usize::try_from(e.lstDestinos.item_count(ui)).unwrap_or(0);
    (0..quantas)
        .map(|i| {
            let linha = VirtualList::item(ui, lista, i).unwrap_or_else(|| panic!("a linha {i} à mostra"));
            let texto = |nome: &str| {
                let id = ui.find_in(linha, nome).unwrap_or_else(|| panic!("{nome} na linha {i}"));
                Label { id }.text(ui)
            };
            (
                texto("lblTituloDestino"),
                texto("lblDescricaoDestino"),
                texto("lblEtiquetaDestino"),
            )
        })
        .collect()
}

/// O texto à mostra da mensagem da linha `indice` (o `Markdown` da bolha).
fn texto_da_linha(ui: &Ui, c: &FrmChatComponents, indice: usize) -> ComponentId {
    [
        c.mdTextoOutro.id,
        c.mdTextoAntesOutro.id,
        c.mdTextoPropria.id,
        c.mdTextoAntesPropria.id,
    ]
    .into_iter()
    .map(|modelo| na_linha(ui, c, indice, modelo))
    .find(|&id| visivel(ui, id) && ui.get::<Markdown>(id).is_some_and(|m| !m.text.is_empty()))
    .unwrap_or_else(|| panic!("a linha {indice} tem texto"))
}

/// A etiqueta de cada linha à mostra na janela: o texto e a cor.
fn cores_das_etiquetas(ui: &Ui, e: &FrmEncaminharComponents) -> Vec<(String, String)> {
    let quantas = usize::try_from(e.lstDestinos.item_count(ui)).unwrap_or(0);
    (0..quantas)
        .map(|i| {
            let linha = VirtualList::item(ui, e.lstDestinos.id, i).unwrap_or_else(|| panic!("a linha {i} à mostra"));
            let etiqueta = Label {
                id: ui.find_in(linha, "lblEtiquetaDestino").expect("a etiqueta"),
            };
            (
                etiqueta.text(ui),
                ui.color_name(etiqueta.id, "text_color").unwrap_or_default().to_owned(),
            )
        })
        .collect()
}

/// O painel clicável da linha à mostra com o `titulo`.
fn linha_com(ui: &Ui, e: &FrmEncaminharComponents, titulo: &str) -> ComponentId {
    let indice = linhas(ui, e)
        .iter()
        .position(|(t, _, _)| t == titulo)
        .unwrap_or_else(|| panic!("a linha {titulo}"));
    let linha = VirtualList::item(ui, e.lstDestinos.id, indice).expect("a linha");
    ui.find_in(linha, "pnlDestino").expect("o painel da linha")
}

/// O texto no "Buscar destino" (com o foco nele, como quem digita).
fn buscar(ui: &mut Ui, e: &FrmEncaminharComponents, texto: &str) {
    ui.set_focus(e.edtBuscaDestino.id);
    ui.text_input(e.form.id, texto);
    ui.process_posted();
    ui.update_layout();
    sossegar(ui);
}

/// O título da citação na linha `indice` do chat (o lado de quem mandou), se ela está à mostra.
fn titulo_da_citacao(ui: &Ui, c: &FrmChatComponents, indice: usize) -> Option<String> {
    let minha = visivel(ui, na_linha(ui, c, indice, c.pnlBolhaPropria.id));
    let (painel, titulo) = if minha {
        (c.pnlCitacaoPropria.id, c.lblTituloCitacaoPropria.id)
    } else {
        (c.pnlCitacaoOutro.id, c.lblTituloCitacaoOutro.id)
    };
    visivel(ui, na_linha(ui, c, indice, painel)).then(|| {
        Label {
            id: na_linha(ui, c, indice, titulo),
        }
        .text(ui)
    })
}

/// O chat aberto agora: os componentes e a conversa.
fn chat_aberto(ui: &Ui) -> Option<(FrmChatComponents, i64)> {
    chat::aberto(ui)
}

/// A pasta das fotos: `CONVERSA_FOTOS` ou `target/fotos` na raiz do *workspace*.
fn pasta_das_fotos() -> PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// O "Encaminhar" fica no menu, depois do "Responder"; a janela mostra a mensagem e os destinos
/// do web (as conversas menos a da mensagem, depois os contatos sem a direta, com a etiqueta). A
/// busca filtra no título e na descrição (o e-mail do contato também), sem nada fica o "Nenhum
/// destino encontrado.", e o Esc fecha sem mandar, com o foco de volta onde estava.
#[test]
fn a_janela_mostra_a_mensagem_e_os_destinos_do_web_e_a_busca_filtra() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario);

    abrir_o_menu(ui, principal, &c, FOTO);
    let (responder, encaminhar_) = (
        lugar(ui, c.btnResponderMensagem.id),
        lugar(ui, c.btnEncaminharMensagem.id),
    );
    assert!(
        c.btnEncaminharMensagem.visible(ui) && encaminhar_.y >= responder.bottom() - 0.5,
        "o Encaminhar logo depois do Responder: {responder:?} {encaminhar_:?}"
    );
    assert_eq!(c.btnEncaminharMensagem.text(ui), "Encaminhar");
    let menu = lugar(ui, c.popAcoesMensagem.id);
    assert!(
        encaminhar_.bottom() <= menu.bottom() + 0.5,
        "o menu cresce com o item: {menu:?} {encaminhar_:?}"
    );
    assert!(ui.click(c.btnEncaminharMensagem.id));
    assert!(esperar(ui, |ui| janela::aberta(ui).is_some()), "a janela abre");
    let e = janela::aberta(ui).expect("a janela");
    sossegar(ui);
    assert!(!Popover::is_open(ui, c.popAcoesMensagem.id), "o menu fecha");

    assert_eq!(e.lblTitulo.text(ui), "Encaminhar mensagem");
    assert_eq!(
        e.lblSubtitulo.text(ui),
        "Escolha uma conversa ou contato para receber esta mensagem."
    );
    assert_eq!(e.lblResumoSelecionada.text(ui), "A planta da sala nova");
    assert_eq!(ui.focused(e.form.id), Some(e.edtBuscaDestino.id), "o foco na busca");
    let todas = linhas(ui, &e);
    let esperadas: Vec<(String, String, String)> = [
        ("Grupo sem nome", "Grupo existente", "Conversa"),
        ("Projeto", "Grupo existente", "Conversa"),
        ("Conceição Dias", "Novo chat direto", "Contato"),
        ("Carla Ávila", "carla@projeto.test", "Contato"),
    ]
    .iter()
    .map(|(t, d, k)| ((*t).to_owned(), (*d).to_owned(), (*k).to_owned()))
    .collect();
    let mut ordenadas = todas.clone();
    ordenadas.sort();
    let mut esperadas_ordenadas = esperadas.clone();
    esperadas_ordenadas.sort();
    assert_eq!(
        ordenadas, esperadas_ordenadas,
        "sem a direta da mensagem, sem mim e sem o Bruno"
    );
    let posicao = |titulo: &str| todas.iter().position(|(t, _, _)| t == titulo).expect("a linha");
    assert!(
        posicao("Projeto").max(posicao("Grupo sem nome")) < posicao("Carla Ávila").min(posicao("Conceição Dias")),
        "as conversas antes dos contatos: {todas:?}"
    );
    // A etiqueta do web: "Conversa" na cor primária e "Contato" no verde (o `online`).
    for (etiqueta, cor) in cores_das_etiquetas(ui, &e) {
        let esperada = if etiqueta == "Contato" { "online" } else { "primaria" };
        assert_eq!(cor, esperada, "a cor da etiqueta {etiqueta}");
    }
    assert!(!e.lblNenhumDestino.visible(ui));

    buscar(ui, &e, "PROJETO");
    let achadas: Vec<String> = linhas(ui, &e).into_iter().map(|(t, _, _)| t).collect();
    assert_eq!(
        achadas.len(),
        2,
        "o grupo pelo título e a Carla pelo e-mail: {achadas:?}"
    );
    assert!(achadas.contains(&"Projeto".to_owned()) && achadas.contains(&"Carla Ávila".to_owned()));
    buscar(ui, &e, " xyz");
    assert!(linhas(ui, &e).is_empty());
    assert!(e.lblNenhumDestino.visible(ui), "o Nenhum destino encontrado.");
    assert_eq!(e.lblNenhumDestino.text(ui), "Nenhum destino encontrado.");

    tecla(ui, e.form.id, Key::Escape);
    assert!(esperar(ui, |ui| janela::aberta(ui).is_none()), "o Esc fecha");
    sossegar(ui);
    // O foco volta para onde estava quando o menu abriu (o do Shift+F10, no texto, embaixo).
    assert_ne!(
        ui.focused(principal),
        Some(c.popAcoesMensagem.id),
        "o foco sai do menu fechado"
    );
    assert!(cenario.servidor.enviadas().is_empty(), "nada foi");

    // O × também fecha sem mandar.
    let e = encaminhar(ui, principal, &c, TEXTO);
    assert_eq!(
        e.lblResumoSelecionada.text(ui),
        "Você vem amanhã para a reunião das nove?"
    );
    assert_eq!(e.btnFechar.hint(ui), "Fechar");
    assert!(ui.click(e.btnFechar.id));
    assert!(esperar(ui, |ui| janela::aberta(ui).is_none()), "o × fecha");
    sossegar(ui);
    assert!(cenario.servidor.enviadas().is_empty(), "nada foi");

    // Pelo teclado, com o foco no texto da mensagem (o Shift+F10): o Esc devolve o foco ao texto.
    let texto = texto_da_linha(ui, &c, TEXTO);
    ui.set_focus(texto);
    ui.key_down(
        principal,
        KeyEvent {
            key: Key::F(10),
            modifiers: Modifiers {
                shift: true,
                ..Modifiers::default()
            },
            ..KeyEvent::default()
        },
    );
    assert!(
        esperar(ui, |ui| Popover::is_open(ui, c.popAcoesMensagem.id)),
        "o Shift+F10 abre o menu"
    );
    assert!(ui.click(c.btnEncaminharMensagem.id));
    assert!(esperar(ui, |ui| janela::aberta(ui).is_some()), "a janela abre");
    let e = janela::aberta(ui).expect("a janela");
    sossegar(ui);
    assert_eq!(ui.focused(e.form.id), Some(e.edtBuscaDestino.id), "o foco na busca");
    tecla(ui, e.form.id, Key::Escape);
    assert!(esperar(ui, |ui| janela::aberta(ui).is_none()), "o Esc fecha");
    sossegar(ui);
    assert_eq!(ui.focused(principal), Some(texto), "o foco volta ao texto");
}

/// O clique numa conversa: a janela fecha, o `PUT /mensagem` vai pela fila com a referência de
/// tipo 2 e os conteúdos da original na ordem, renumerados de 1 a n (a foto, que era a 4, e a
/// legenda, que era a 9), sem subir a foto de novo; o chat passa para o destino, e a minha mostra
/// o "Encaminhado de Bruno".
#[test]
fn escolher_a_conversa_manda_pela_fila_com_a_referencia_e_o_chat_passa_para_ela() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario);

    let e = encaminhar(ui, principal, &c, FOTO);
    let projeto = linha_com(ui, &e, "Projeto");
    clicar_com(ui, e.form.id, meio(ui, projeto), PointerButton::Primary);
    assert!(esperar(ui, |ui| janela::aberta(ui).is_none()), "a janela fecha");
    assert!(
        esperar(ui, |_| cenario.servidor.enviadas().len() == 1),
        "a encaminhada foi"
    );
    assert_eq!(
        cenario.servidor.enviadas()[0],
        json!({"conversa_id": PROJETO,
        "mensagem_referencia": {"tipo": 2, "origem_mensagem_id": 401},
        "conteudos": [
            {"ordem": 1, "tipo": 2, "conteudo": cenario.servidor.foto},
            {"ordem": 2, "tipo": 1, "conteudo": "A planta da sala nova"},
        ]})
    );
    assert!(
        cenario.servidor.http.recebidas_em("PUT", "/api/anexo").is_empty(),
        "a foto não sobe de novo"
    );
    assert!(
        esperar(ui, |ui| chat_aberto(ui).is_some_and(|(_, id)| id == PROJETO)),
        "o chat passa para o destino"
    );
    let (destino, _) = chat_aberto(ui).expect("o chat do destino");
    assert!(
        esperar(ui, |ui| destino.lstMensagens.item_count(ui) == 1
            && VirtualList::visible(ui, destino.lstMensagens.id).contains(&0)
            && titulo_da_citacao(ui, &destino, 0).is_some()),
        "a encaminhada no destino"
    );
    // O título da citação (7.7) leva a hora da original, no fuso do computador.
    let titulo = titulo_da_citacao(ui, &destino, 0).unwrap_or_default();
    assert!(
        titulo.starts_with("Encaminhado de Bruno · "),
        "o título da citação: {titulo}"
    );
}

/// O contato sem a direta (o Enter na linha, pelo teclado): a direta é criada antes (`PUT
/// /conversa` e os dois membros), e a encaminhada vai nela; o chat passa para ela.
#[test]
fn escolher_o_contato_cria_a_direta_antes_e_manda_nela() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario);

    let e = encaminhar(ui, principal, &c, TEXTO);
    buscar(ui, &e, "carla");
    assert_eq!(
        linhas(ui, &e),
        vec![(
            "Carla Ávila".to_owned(),
            "carla@projeto.test".to_owned(),
            "Contato".to_owned()
        )]
    );
    let carla = linha_com(ui, &e, "Carla Ávila");
    ui.set_focus(carla);
    tecla(ui, e.form.id, Key::Enter);
    assert!(esperar(ui, |ui| janela::aberta(ui).is_none()), "a janela fecha");
    assert!(
        esperar(ui, |_| cenario.servidor.enviadas().len() == 1),
        "a encaminhada foi"
    );
    assert_eq!(cenario.servidor.http.recebidas_em("PUT", "/api/conversa").len(), 1);
    assert_eq!(cenario.servidor.membros_incluidos(), vec![EU, CARLA]);
    assert_eq!(
        cenario.servidor.enviadas()[0],
        json!({"conversa_id": CRIADA,
            "mensagem_referencia": {"tipo": 2, "origem_mensagem_id": 400},
            "conteudos": [{"ordem": 1, "tipo": 1, "conteudo": "Você vem amanhã para a reunião das nove?"}]})
    );
    assert!(
        esperar(ui, |ui| chat_aberto(ui).is_some_and(|(_, id)| id == CRIADA)),
        "o chat passa para a direta nova"
    );
}

/// O texto e o título do aviso aberto, e o "OK".
fn fechar_o_aviso(ui: &mut Ui) -> (String, String) {
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_some()), "o aviso abre");
    let form = dialogos::aberto(ui).expect("o aviso");
    let d = FrmConfirmacao::components_of(ui, form).expect("os componentes do aviso");
    let textos = (d.lblTitulo.text(ui), d.lblMensagem.text(ui));
    assert!(ui.click(d.btnConfirmar.id));
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_none()), "o aviso fecha");
    textos
}

/// As permissões de uso (S28: o servidor só confere o `encaminhar`): sem a `encaminhar`, o item
/// some do menu; sem a `imagem`, a foto não se encaminha (o aviso com o tipo, e nada vai), e o
/// texto, sim.
#[test]
fn sem_a_permissao_o_item_some_e_sem_a_do_tipo_o_aviso_e_nada_vai() {
    let sem_encaminhar: Vec<&'static str> = TODAS.into_iter().filter(|&c| c != codigo::ENCAMINHAR).collect();
    let cenario = cenario_com(&sem_encaminhar);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario);
    abrir_o_menu(ui, principal, &c, TEXTO);
    assert!(!c.btnEncaminharMensagem.visible(ui), "sem a permissão, sem o item");
    assert!(c.btnResponderMensagem.visible(ui), "o resto fica");
    drop(app);

    let sem_imagem: Vec<&'static str> = TODAS.into_iter().filter(|&c| c != codigo::IMAGEM).collect();
    let cenario = cenario_com(&sem_imagem);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario);
    let e = encaminhar(ui, principal, &c, FOTO);
    let projeto = linha_com(ui, &e, "Projeto");
    clicar_com(ui, e.form.id, meio(ui, projeto), PointerButton::Primary);
    assert_eq!(
        fechar_o_aviso(ui),
        (
            "Erro ao encaminhar mensagem".to_owned(),
            "Você não tem permissão para enviar imagens.".to_owned()
        )
    );
    sossegar(ui);
    assert!(cenario.servidor.enviadas().is_empty(), "nada foi");
    assert_eq!(chat_aberto(ui).map(|(_, id)| id), Some(DIRETA), "o chat fica");

    let e = encaminhar(ui, principal, &c, TEXTO);
    let projeto = linha_com(ui, &e, "Projeto");
    clicar_com(ui, e.form.id, meio(ui, projeto), PointerButton::Primary);
    assert!(esperar(ui, |_| cenario.servidor.enviadas().len() == 1), "o texto vai");
}

/// As fotos do encaminhar (o menu com o item, a janela, a busca, a lista vazia e a encaminhada no
/// destino, com a faixa do responder, o menu do campo e o do "+"), desenhadas pelo renderizador da
/// janela, fora da tela. Não roda com os outros testes: `cargo test -p conversa --test encaminhar
/// fotos -- --ignored`.
/// A junção da rodada 6 (a janela de encaminhar da 7.9 com o Ctrl+, da 8.2 e o fim da sessão do
/// 2.4): com a janela aberta (modal), o Ctrl+, não troca de seção, nem pela principal nem por ela;
/// o "Sair da conta" fecha a janela sem encaminhar, junto com o chat, e nada fica por cima do login.
#[test]
fn com_a_janela_aberta_o_ctrl_virgula_nao_passa_e_o_sair_da_conta_a_fecha_sem_mandar() {
    use conversa::telas::principal::Secao;
    use conversa::telas::principal::ligacao::secao_atual;

    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario);
    let e = encaminhar(ui, principal, &c, TEXTO);
    let form = e.form.id;
    assert!(ui.input_blocked(principal), "a janela é modal");

    for (janela_, onde) in [(principal, "na principal"), (form, "na janela")] {
        ui.key_down(
            janela_,
            KeyEvent {
                key: Key::Char(','),
                modifiers: Modifiers {
                    ctrl: true,
                    ..Modifiers::default()
                },
                ..KeyEvent::default()
            },
        );
        sossegar(ui);
        assert_eq!(secao_atual(ui), Secao::Chat, "{onde}: o Ctrl+, não troca de seção");
        assert_eq!(
            janela::aberta(ui).map(|j| j.form.id),
            Some(form),
            "{onde}: a janela continua"
        );
    }

    cenario._rt.block_on(cenario.nucleo.sair_da_conta());
    assert!(esperar(ui, |ui| chat_aberto(ui).is_none()), "o chat fecha");
    assert!(esperar(ui, |ui| janela::aberta(ui).is_none()), "a janela fecha");
    sossegar(ui);
    assert!(!ui.contains(form), "a janela sai");
    assert!(!ui.input_blocked(principal), "o login recebe o mouse e o teclado");
    assert!(
        ui.open_forms().iter().all(|&f| !ui.is_modal(f)),
        "nenhum modal por cima do login"
    );
    assert!(cenario.servidor.enviadas().is_empty(), "nada foi");
}

#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_do_encaminhar() {
    let cenario = cenario();
    let mut h = conversa::app_com(cenario.nucleo.clone())
        .expect("o app abre")
        .headless();
    let (principal, c) = abrir_o_chat(&mut h.ui, &cenario);
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    let prefixo = std::env::var("CONVERSA_FOTOS_PREFIXO").unwrap_or_else(|_| "encaminhar-depois".to_owned());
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
    let foto_da_janela = |h: &mut aylis::headless::Headless, nome: &str| {
        for _ in 0..20 {
            h.ui.process_posted();
            h.settle();
            std::thread::sleep(Duration::from_millis(5));
        }
        let form = janela::aberta(&h.ui).expect("a janela").form.id;
        let (largura, altura) =
            h.ui.control(form)
                .map(|cb| (cb.width(), cb.height()))
                .expect("o tamanho");
        let _ = h.ui.render_png(form, largura, altura, 1.5);
        h.advance(1.0);
        let png =
            h.ui.render_png(form, largura, altura, 1.5)
                .expect("o renderizador fora da tela");
        std::fs::write(fotos.join(format!("{prefixo}-{nome}.png")), png).expect("a foto gravada");
    };

    abrir_o_menu(&mut h.ui, principal, &c, FOTO);
    foto(&mut h, "menu");
    assert!(h.ui.click(c.btnEncaminharMensagem.id));
    assert!(esperar(&mut h.ui, |ui| janela::aberta(ui).is_some()), "a janela abre");
    foto_da_janela(&mut h, "janela");
    let e = janela::aberta(&h.ui).expect("a janela");
    buscar(&mut h.ui, &e, "projeto");
    foto_da_janela(&mut h, "busca");
    buscar(&mut h.ui, &e, " xyz");
    foto_da_janela(&mut h, "nenhum-destino");
    tecla(&mut h.ui, e.form.id, Key::Escape);
    assert!(esperar(&mut h.ui, |ui| janela::aberta(ui).is_none()), "o Esc fecha");

    let e = encaminhar(&mut h.ui, principal, &c, FOTO);
    let projeto = meio(&h.ui, linha_com(&h.ui, &e, "Projeto"));
    clicar_com(&mut h.ui, e.form.id, projeto, PointerButton::Primary);
    assert!(
        esperar(&mut h.ui, |ui| chat_aberto(ui).is_some_and(|(d, id)| id == PROJETO
            && d.lstMensagens.item_count(ui) == 1
            && titulo_da_citacao(ui, &d, 0).is_some())),
        "a encaminhada no destino"
    );
    foto(&mut h, "no-destino");

    // A encaminhada com a faixa do responder, o menu do campo, o do "+" e a gravação: nada se cobre.
    let (d, _) = chat_aberto(&h.ui).expect("o chat do destino");
    abrir_o_menu(&mut h.ui, principal, &d, 0);
    assert!(h.ui.click(d.btnResponderMensagem.id));
    assert!(
        esperar(&mut h.ui, |ui| d.pnlRespondendoMensagem.visible(ui)),
        "a faixa da citação"
    );
    foto(&mut h, "faixa-do-responder");
    let campo = meio(&h.ui, d.memMensagem.id);
    clicar_com(&mut h.ui, principal, campo, PointerButton::Secondary);
    foto(&mut h, "menu-do-campo");
    tecla(&mut h.ui, principal, Key::Escape);
    let canto = lugar(&h.ui, d.btnAnexar.id);
    aylis::controls::PopupMenu::popup(&mut h.ui, d.pmnMais.id, PointF::new(canto.x, canto.y));
    foto(&mut h, "menu-do-mais");
    tecla(&mut h.ui, principal, Key::Escape);
    let p = meio(&h.ui, d.btnGravar.id);
    h.ui.pointer_down(principal, mouse(p, PointerButton::Primary));
    h.ui.process_posted();
    h.ui.advance(0.5);
    foto(&mut h, "gravando");
    h.ui.pointer_up(principal, mouse(p, PointerButton::Primary));
    h.ui.process_posted();
}
