//! Testes da 7.15 e da 7.16 (`TODO.md`, FC-516, FC-517, MSG-20, ENV-22; W `BolhaEnquete.vue`,
//! `EnqueteResumo.vue`, `EnqueteModal.vue` e `AnexoPopup.vue`; K `BolhaEnquete` e `NovaVotacao.kt`):
//! a votação no chat sem janela de verdade, com o banco em memória e o servidor e o socket falsos
//! (nada sai da máquina). O servidor falso guarda as votações e responde como o `src/enquetes.ts`.
//!
//! - a bolha no lugar do marcador: a pergunta, "Escolha uma opção", as opções com a contagem, a
//!   barra e os nomes, e "N pessoas votaram"; votar manda a lista inteira (a única troca e tira, a
//!   múltipla marca e desmarca), e a bolha muda com a resposta;
//! - o WS 62 relê a votação, e a bolha acompanha; o erro do servidor fica na bolha;
//! - "Encerrar votação" pede a confirmação de perigo; a encerrada tem o cadeado, o 🏆 e não vota;
//! - a data final: "Definir data final" abre a janela com a sugestão, "Salvar" manda o `PATCH`, e o
//!   prazo vencido com a bolha à mostra encerra (o `tmrPrazoEnquete`);
//! - a oculta revelada mostra o resumo;
//! - "+" › "Votação" (antes da "Postagem", só no grupo e com a permissão): a janela "Nova
//!   votação", o "Criar votação" só quando vale, o `PUT /enquete` e o erro do servidor à mostra.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::platform::{FileDialogOptions, FileDialogService};
use aylis::core::{ComponentId, EventArgs, Ui};
use conversa::componentes::dialogos;
use conversa::generated::{FrmChatComponents, FrmConfirmacao, PanelStyle};
use conversa::telas::chat::ligacao as chat;
use conversa::telas::chat::{enquete, nova_votacao, virada};
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_modelo::permissoes::codigo;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{
    ConexaoFalsa, RelogioControlado, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia,
};
use serde_json::{Value, json};
use time::OffsetDateTime;

const PRAZO: Duration = Duration::from_secs(10);
/// O tempo em que nada deve sair (a tela já teve as voltas dela).
const QUIETO: Duration = Duration::from_millis(300);
const SENHA: &str = "senha-do-teste-da-votacao";
/// A direta com o Bruno e o grupo "Projeto", da *fixture* da lista.
const DIRETA: i64 = 42;
const GRUPO: i64 = 44;
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;
/// A votação do Bruno (única), a minha (múltipla) e a oculta.
const DO_BRUNO: i64 = 5;
const MINHA: i64 = 6;
const OCULTA: i64 = 7;
/// A que o "Criar votação" cria.
const CRIADA: i64 = 77;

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

/// O diálogo de arquivos falso: conta as aberturas e não escolhe nada.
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

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime")
}

/// Uma votação do servidor falso.
#[derive(Clone)]
struct Votacao {
    pergunta: &'static str,
    multipla: bool,
    criado_por: i64,
    opcoes: Vec<(i64, &'static str)>,
    /// Os votos: (opção, pessoa, nome).
    votos: Vec<(i64, i64, &'static str)>,
    encerrada: bool,
    encerra_em: Option<String>,
}

impl Votacao {
    fn json(&self, id: i64) -> Value {
        let mut pessoas: Vec<i64> = self.votos.iter().map(|v| v.1).collect();
        pessoas.sort_unstable();
        pessoas.dedup();
        let minha = self.criado_por == EU;
        json!({
            "id": id, "conversa_id": GRUPO, "mensagem_id": 100 + id, "pergunta": self.pergunta,
            "multipla": self.multipla, "criado_por": self.criado_por,
            "encerra_em": self.encerra_em, "encerrada_em": null, "encerrada": self.encerrada,
            "pode_encerrar": minha && !self.encerrada, "pode_alterar_prazo": minha && !self.encerrada,
            "opcoes": self.opcoes.iter().map(|&(o, texto)| json!({
                "id": o, "texto": texto,
                "votantes": self.votos.iter().filter(|v| v.0 == o).map(|v| json!({"id": v.1, "nome": v.2})).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
            "total_votantes": pessoas.len(),
            "meus_votos": self.votos.iter().filter(|v| v.1 == EU).map(|v| v.0).collect::<Vec<_>>(),
        })
    }
}

/// O que o servidor guarda.
struct Guardado {
    fluxo: Vec<Value>,
    votacoes: HashMap<i64, Votacao>,
    codigos: Option<Vec<&'static str>>,
    /// O voto e o criar recusados com este texto (400).
    recusa: Option<&'static str>,
}

struct Servidor {
    http: ServidorHttpFalso,
    guardado: Arc<Mutex<Guardado>>,
}

fn erro(status: u16, texto: &str) -> RespostaFalsa {
    RespostaFalsa::json(status, &json!({ "error": texto }).to_string())
}

/// A data de inserção da mensagem `id`: cresce com o id, como no servidor.
fn inserida(id: i64) -> String {
    format!("2026-11-24T{:02}:{:02}:00.000Z", 10 + id / 60, id % 60)
}

/// Uma mensagem do `GET /mensagens`, vista, com os `conteudos`.
fn mensagem(id: i64, remetente_id: i64, nome: &str, conteudos: Value) -> Value {
    json!({
        "id": id,
        "remetente_id": remetente_id,
        "remetente": nome,
        "conversa_id": GRUPO,
        "inserida": inserida(id),
        "recebida": true,
        "visualizada": true,
        "conteudos": conteudos,
    })
}

fn de_votacao(id: i64, enquete: i64) -> Value {
    json!([{"id": 9000 + id, "ordem": 1, "tipo": 8, "conteudo": enquete.to_string()}])
}

impl Servidor {
    async fn subir(codigos: Option<Vec<&'static str>>) -> Self {
        let http = ServidorHttpFalso::subir().await;
        let mut oculta = mensagem(103, BRUNO, "Bruno", de_votacao(103, OCULTA));
        oculta["excluida_em"] = json!("2026-11-24T12:00:00.000Z");
        let votacoes = HashMap::from([
            (
                DO_BRUNO,
                Votacao {
                    pergunta: "Onde vamos almoçar?",
                    multipla: false,
                    criado_por: BRUNO,
                    opcoes: vec![(1, "Centro"), (2, "Shopping")],
                    votos: vec![(1, BRUNO, "Bruno")],
                    encerrada: false,
                    encerra_em: None,
                },
            ),
            (
                MINHA,
                Votacao {
                    pergunta: "Que dias vocês podem?",
                    multipla: true,
                    criado_por: EU,
                    opcoes: vec![(11, "Segunda"), (12, "Terça"), (13, "Quarta")],
                    votos: vec![(11, BRUNO, "Bruno"), (12, BRUNO, "Bruno"), (12, 9, "Carla")],
                    encerrada: false,
                    encerra_em: None,
                },
            ),
            (
                OCULTA,
                Votacao {
                    pergunta: "Pizza ou sushi?",
                    multipla: false,
                    criado_por: BRUNO,
                    opcoes: vec![(21, "Pizza"), (22, "Sushi")],
                    votos: vec![(21, BRUNO, "Bruno")],
                    encerrada: true,
                    encerra_em: None,
                },
            ),
        ]);
        let guardado = Arc::new(Mutex::new(Guardado {
            fluxo: vec![
                mensagem(
                    100,
                    BRUNO,
                    "Bruno",
                    json!([{"id": 9100, "ordem": 1, "tipo": 1, "conteudo": "Bom dia"}]),
                ),
                mensagem(101, BRUNO, "Bruno", de_votacao(101, DO_BRUNO)),
                mensagem(102, EU, "Ana", de_votacao(102, MINHA)),
                oculta,
            ],
            votacoes,
            codigos,
            recusa: None,
        }));
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        http.despachar({
            let guardado = Arc::clone(&guardado);
            move |r| {
                let mut g = guardado.lock().unwrap_or_else(PoisonError::into_inner);
                let corpo: Value = r
                    .corpo_texto()
                    .and_then(|t| serde_json::from_str(t).ok())
                    .unwrap_or(Value::Null);
                match (r.metodo.as_str(), r.caminho()) {
                    ("GET", "/api/enquete") => {
                        let id = r.parametro("id").and_then(|v| v.parse::<i64>().ok())?;
                        Some(match g.votacoes.get(&id) {
                            Some(v) => RespostaFalsa::json(200, &v.json(id).to_string()),
                            None => erro(404, "Votação não encontrada!"),
                        })
                    }
                    ("POST", "/api/enquete/votar") => {
                        let id = corpo["enquete_id"].as_i64()?;
                        if let Some(recusa) = g.recusa {
                            return Some(erro(400, recusa));
                        }
                        let opcoes: Vec<i64> = corpo["opcoes"].as_array()?.iter().filter_map(Value::as_i64).collect();
                        let v = g.votacoes.get_mut(&id)?;
                        v.votos.retain(|voto| voto.1 != EU);
                        v.votos.extend(opcoes.into_iter().map(|o| (o, EU, "Ana")));
                        Some(RespostaFalsa::json(200, &v.json(id).to_string()))
                    }
                    ("POST", "/api/enquete/encerrar") => {
                        let id = corpo["enquete_id"].as_i64()?;
                        let v = g.votacoes.get_mut(&id)?;
                        v.encerrada = true;
                        Some(RespostaFalsa::json(200, &v.json(id).to_string()))
                    }
                    ("PATCH", "/api/enquete") => {
                        let id = corpo["enquete_id"].as_i64()?;
                        let v = g.votacoes.get_mut(&id)?;
                        v.encerra_em = corpo["encerra_em"].as_str().map(str::to_owned);
                        Some(RespostaFalsa::json(200, &v.json(id).to_string()))
                    }
                    ("PUT", "/api/enquete") => {
                        if let Some(recusa) = g.recusa {
                            return Some(erro(400, recusa));
                        }
                        let pergunta: &'static str = Box::leak(corpo["pergunta"].as_str()?.to_owned().into_boxed_str());
                        let opcoes = corpo["opcoes"]
                            .as_array()?
                            .iter()
                            .zip(31..)
                            .map(|(o, id)| {
                                (
                                    id,
                                    &*Box::leak(o.as_str().unwrap_or_default().to_owned().into_boxed_str()),
                                )
                            })
                            .collect();
                        g.votacoes.insert(
                            CRIADA,
                            Votacao {
                                pergunta,
                                multipla: corpo["multipla"].as_bool().unwrap_or_default(),
                                criado_por: EU,
                                opcoes,
                                votos: Vec::new(),
                                encerrada: false,
                                encerra_em: corpo["encerra_em"].as_str().map(str::to_owned),
                            },
                        );
                        g.fluxo.push(mensagem(104, EU, "Ana", de_votacao(104, CRIADA)));
                        Some(RespostaFalsa::json(
                            200,
                            &json!({"id": 104, "conversa_id": GRUPO, "usuario_id": EU, "enquete_id": CRIADA})
                                .to_string(),
                        ))
                    }
                    ("GET", "/api/mensagens") => {
                        let conversa = r.parametro("conversa").and_then(|v| v.parse::<i64>().ok());
                        let referencia = r.parametro("mensagemreferencia").and_then(|v| v.parse::<i64>().ok());
                        let lista: Vec<Value> = g
                            .fluxo
                            .iter()
                            .filter(|m| Some(m["conversa_id"].as_i64().unwrap_or_default()) == conversa)
                            .filter(|m| match referencia {
                                Some(id) if id > 0 => m["id"] == id,
                                _ => true,
                            })
                            .cloned()
                            .collect();
                        Some(RespostaFalsa::json(200, &Value::from(lista).to_string()))
                    }
                    ("GET", "/api/usuario/permissoes") => g
                        .codigos
                        .as_ref()
                        .map(|lista| RespostaFalsa::json(200, &serde_json::to_string(lista).expect("json"))),
                    ("POST", "/api/conversa/digitando") => Some(RespostaFalsa::json(200, "{}")),
                    ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                    ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                    ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                    _ => sincronizacao_vazia(r),
                }
            }
        });
        Self { http, guardado }
    }

    fn guardado(&self) -> std::sync::MutexGuard<'_, Guardado> {
        self.guardado.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Os corpos de `metodo caminho` que chegaram, na ordem.
    fn corpos(&self, metodo: &str, caminho: &str) -> Vec<Value> {
        self.http
            .recebidas_em(metodo, caminho)
            .iter()
            .map(|r| serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("JSON"))
            .collect()
    }
}

/// O núcleo com o banco em memória, o servidor e o socket falsos e a sessão da Ana (7).
fn nucleo_na_conta(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    servidor: &Servidor,
    socket: &Arc<SocketFalso>,
) -> Nucleo {
    let com_permissoes = servidor.guardado().codigos.is_some();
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
            ler_as_permissoes: com_permissoes,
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
    while !nucleo.conversas().atuais().iter().any(|c| c.id == GRUPO) {
        assert!(inicio.elapsed() < PRAZO, "o grupo na lista");
        std::thread::sleep(Duration::from_millis(5));
    }
    nucleo
}

/// O que o teste guarda (o runtime e o socket vivem com ele).
struct Cenario {
    rt: tokio::runtime::Runtime,
    _pasta: tempfile::TempDir,
    socket: Arc<SocketFalso>,
    servidor: Servidor,
    nucleo: Nucleo,
}

/// O cenário: o servidor com as `permissoes` (`None`: tudo pode).
fn cenario(permissoes: Option<&[&'static str]>) -> Cenario {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(permissoes.map(<[_]>::to_vec)));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    if let Some(lista) = permissoes {
        let inicio = Instant::now();
        while lista.contains(&codigo::VOTACAO) != nucleo.permissoes().de_uso().atual().pode(codigo::VOTACAO)
            || nucleo.permissoes().de_uso().atual().pode(codigo::POSTAGEM) != lista.contains(&codigo::POSTAGEM)
        {
            assert!(inicio.elapsed() < PRAZO, "as permissões");
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    Cenario {
        rt,
        _pasta: pasta,
        socket,
        servidor,
        nucleo,
    }
}

impl Cenario {
    /// A conexão do socket, com o login dele lido.
    fn conexao(&self) -> ConexaoFalsa {
        self.rt.block_on(async {
            let mut conexao = tokio::time::timeout(PRAZO, self.socket.proxima())
                .await
                .expect("o socket abre");
            let _login = conexao.texto().await;
            conexao
        })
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

fn clicar(ui: &mut Ui, id: ComponentId) {
    assert!(ui.click(id), "o clique chegou");
    ui.process_posted();
    ui.update_layout();
}

/// A janela principal e o chat da `conversa` abertos, com `quantas` mensagens à mostra.
fn abrir_o_chat(
    ui: &mut Ui,
    nucleo: &Nucleo,
    conversa: i64,
    quantas: i64,
) -> (ComponentId, FrmChatComponents, DialogoFalso) {
    let dialogo = DialogoFalso::instalar(ui);
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, nucleo, conversa).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(
        esperar(ui, |ui| c.lstMensagens.item_count(ui) == quantas),
        "as mensagens: {}",
        c.lstMensagens.item_count(ui)
    );
    sossegar(ui);
    (principal, c, dialogo)
}

/// A bolha da votação da linha `indice` à mostra, e as linhas da lista no lugar.
fn bolha_a_mostra(ui: &Ui, c: &FrmChatComponents, indice: usize, minha: bool) -> bool {
    let modelo = if minha {
        c.pnlEnquetePropria.id
    } else {
        c.pnlEnqueteOutro.id
    };
    VirtualList::part(ui, c.lstMensagens.id, indice, modelo)
        .is_some_and(|id| ui.control(id).is_some_and(|cb| cb.visible()))
}

/// O texto de uma peça da linha `indice`.
fn texto(ui: &Ui, c: &FrmChatComponents, indice: usize, modelo: ComponentId) -> String {
    VirtualList::part(ui, c.lstMensagens.id, indice, modelo)
        .map(|id| conversa::generated::Label { id }.text(ui))
        .unwrap_or_default()
}

/// A peça `modelo` da linha `indice` está à mostra.
fn a_mostra(ui: &Ui, c: &FrmChatComponents, indice: usize, modelo: ComponentId) -> bool {
    VirtualList::part(ui, c.lstMensagens.id, indice, modelo)
        .is_some_and(|id| ui.control(id).is_some_and(|cb| cb.visible()))
}

/// As opções à mostra da bolha da linha `indice`: o texto, a contagem, o marcador e os nomes.
fn opcoes(ui: &Ui, c: &FrmChatComponents, indice: usize, minha: bool) -> Vec<enquete::OpcaoNaTela> {
    enquete::opcoes_na_linha(ui, c, indice, minha)
}

/// O diálogo de confirmação aberto: o título, a mensagem e os botões.
fn confirmar_o_dialogo(ui: &mut Ui, titulo: &str, mensagem: &str, botao: &str) {
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_some()), "o diálogo abre");
    let form = dialogos::aberto(ui).expect("o diálogo");
    let d = FrmConfirmacao::components_of(ui, form).expect("os componentes do diálogo");
    assert_eq!(d.lblTitulo.text(ui), titulo);
    assert_eq!(d.lblMensagem.text(ui), mensagem);
    assert_eq!(d.btnConfirmar.text(ui), botao);
    assert_eq!(
        d.btnConfirmar.style(ui),
        conversa::generated::ButtonStyle::Danger,
        "de perigo"
    );
    clicar(ui, d.btnConfirmar.id);
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_none()), "o diálogo fecha");
}

#[test]
fn a_bolha_mostra_a_votacao_e_votar_manda_a_lista_inteira() {
    let cenario = cenario(None);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (_, c, _) = abrir_o_chat(ui, &cenario.nucleo, GRUPO, 4);

    // A do Bruno (linha 1): a bolha dela, sem o marcador da 3.14.
    assert!(
        esperar(ui, |ui| bolha_a_mostra(ui, &c, 1, false)
            && texto(ui, &c, 1, c.lblPerguntaEnqueteOutro.id)
                == "📊 Onde vamos almoçar?"),
        "a bolha da votação: {:?}",
        texto(ui, &c, 1, c.lblCarregandoEnqueteOutro.id)
    );
    assert!(!a_mostra(ui, &c, 1, c.pnlBolhaOutro.id), "sem a bolha de texto");
    assert!(!a_mostra(ui, &c, 1, c.lblCarregandoEnqueteOutro.id));
    assert_eq!(texto(ui, &c, 1, c.lblSituacaoEnqueteOutro.id), "Escolha uma opção");
    assert_eq!(texto(ui, &c, 1, c.lblTotalEnqueteOutro.id), "1 pessoa votou");
    let antes = opcoes(ui, &c, 1, false);
    assert_eq!(antes.len(), 2);
    assert_eq!(
        (
            antes[0].texto.as_str(),
            antes[0].votos.as_str(),
            antes[0].barra,
            antes[0].votantes.as_str()
        ),
        ("Centro", "1", 100.0, "Bruno")
    );
    assert_eq!(
        (
            antes[1].texto.as_str(),
            antes[1].votos.as_str(),
            antes[1].barra,
            antes[1].votantes.as_str()
        ),
        ("Shopping", "0", 0.0, "")
    );
    assert_eq!(antes[1].dica, "Ninguém votou ainda");
    assert!(antes.iter().all(|o| o.marcador == PanelStyle::MarcaEnquete && !o.visto));
    // Quem não criou não muda a data nem encerra.
    assert!(!a_mostra(ui, &c, 1, c.lytAcoesEnqueteOutro.id));

    // Votar no "Shopping": vai [2], e a bolha marca com a resposta.
    clicar(ui, antes[1].painel);
    assert!(
        esperar(ui, |_| cenario.servidor.corpos("POST", "/api/enquete/votar").len() == 1),
        "o voto"
    );
    assert_eq!(
        cenario.servidor.corpos("POST", "/api/enquete/votar")[0],
        json!({"enquete_id": DO_BRUNO, "opcoes": [2]})
    );
    assert!(
        esperar(ui, |ui| opcoes(ui, &c, 1, false).get(1).is_some_and(|o| o.votos == "1"
            && o.marcador == PanelStyle::MarcaEnqueteMarcada
            && o.visto)),
        "o Shopping marcado"
    );
    assert_eq!(texto(ui, &c, 1, c.lblTotalEnqueteOutro.id), "2 pessoas votaram");
    assert_eq!(opcoes(ui, &c, 1, false)[1].votantes, "Ana");
    assert_eq!(opcoes(ui, &c, 1, false)[1].barra, 50.0);

    // Na única, outra opção troca, e a marcada tira.
    let centro = opcoes(ui, &c, 1, false)[0].painel;
    clicar(ui, centro);
    assert!(esperar(ui, |_| cenario
        .servidor
        .corpos("POST", "/api/enquete/votar")
        .len()
        == 2));
    assert_eq!(
        cenario.servidor.corpos("POST", "/api/enquete/votar")[1]["opcoes"],
        json!([1])
    );
    assert!(esperar(ui, |ui| opcoes(ui, &c, 1, false)[0].votos == "2"), "a troca");
    let centro = opcoes(ui, &c, 1, false)[0].painel;
    clicar(ui, centro);
    assert!(esperar(ui, |_| cenario
        .servidor
        .corpos("POST", "/api/enquete/votar")
        .len()
        == 3));
    assert_eq!(
        cenario.servidor.corpos("POST", "/api/enquete/votar")[2]["opcoes"],
        json!([])
    );
    assert!(
        esperar(ui, |ui| opcoes(ui, &c, 1, false)[0].votos == "1"),
        "o voto tirado"
    );

    // A minha (linha 2) é múltipla: o marcador quadrado, e marcar soma ao que já está.
    assert!(esperar(ui, |ui| bolha_a_mostra(ui, &c, 2, true)), "a minha");
    assert_eq!(
        texto(ui, &c, 2, c.lblSituacaoEnquetePropria.id),
        "Escolha uma ou mais opções"
    );
    let minhas = opcoes(ui, &c, 2, true);
    assert_eq!(minhas.len(), 3);
    assert!(minhas.iter().all(|o| o.marcador == PanelStyle::MarcaEnqueteMultipla));
    // Sobre quem votou: na múltipla, as barras somam mais de 100%.
    assert_eq!((minhas[0].barra, minhas[1].barra), (50.0, 100.0));
    clicar(ui, minhas[0].painel);
    assert!(esperar(ui, |_| cenario
        .servidor
        .corpos("POST", "/api/enquete/votar")
        .len()
        == 4));
    assert!(esperar(ui, |ui| opcoes(ui, &c, 2, true)[0].marcador
        == PanelStyle::MarcaEnqueteMultiplaMarcada));
    let terca = opcoes(ui, &c, 2, true)[1].painel;
    clicar(ui, terca);
    assert!(esperar(ui, |_| cenario
        .servidor
        .corpos("POST", "/api/enquete/votar")
        .len()
        == 5));
    assert_eq!(
        cenario.servidor.corpos("POST", "/api/enquete/votar")[4],
        json!({"enquete_id": MINHA, "opcoes": [11, 12]})
    );
    // A minha tem as ações de quem criou.
    assert!(a_mostra(ui, &c, 2, c.lytAcoesEnquetePropria.id));
    assert_eq!(texto(ui, &c, 2, c.btnPrazoEnquetePropria.id), "Definir data final");
    assert_eq!(texto(ui, &c, 2, c.btnEncerrarEnquetePropria.id), "Encerrar votação");
}

#[test]
fn o_ws_62_rele_a_votacao_e_o_erro_do_servidor_fica_na_bolha() {
    let cenario = cenario(None);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let conexao = cenario.conexao();
    let ui = &mut app.ui;
    let (_, c, _) = abrir_o_chat(ui, &cenario.nucleo, GRUPO, 4);
    assert!(esperar(ui, |ui| opcoes(ui, &c, 1, false).len() == 2), "a bolha");

    // A Carla votou no web: o 62 relê, e a bolha acompanha.
    cenario
        .servidor
        .guardado()
        .votacoes
        .get_mut(&DO_BRUNO)
        .expect("a do Bruno")
        .votos
        .push((2, 9, "Carla"));
    conexao.enviar(&format!(
        r#"{{"tipo":62,"enquete_id":{DO_BRUNO},"conversa_id":{GRUPO}}}"#
    ));
    assert!(
        esperar(ui, |ui| opcoes(ui, &c, 1, false)[1].votantes == "Carla"),
        "o voto da Carla"
    );
    assert_eq!(texto(ui, &c, 1, c.lblTotalEnqueteOutro.id), "2 pessoas votaram");

    // O servidor recusa: o texto dele na bolha, e nada muda.
    cenario.servidor.guardado().recusa = Some("Você não pode votar nesta votação.");
    let shopping = opcoes(ui, &c, 1, false)[1].painel;
    clicar(ui, shopping);
    assert!(
        esperar(ui, |ui| a_mostra(ui, &c, 1, c.lblErroEnqueteOutro.id)),
        "o erro na bolha"
    );
    assert_eq!(
        texto(ui, &c, 1, c.lblErroEnqueteOutro.id),
        "Você não pode votar nesta votação."
    );
    assert!(!opcoes(ui, &c, 1, false)[1].visto);

    // O próximo voto que vai apaga o erro.
    cenario.servidor.guardado().recusa = None;
    clicar(ui, shopping);
    assert!(
        esperar(ui, |ui| !a_mostra(ui, &c, 1, c.lblErroEnqueteOutro.id)
            && opcoes(ui, &c, 1, false)[1].visto),
        "o voto foi, e o erro saiu"
    );
}

#[test]
fn encerrar_pede_a_confirmacao_e_a_encerrada_tem_o_cadeado_e_o_trofeu() {
    let cenario = cenario(None);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (_, c, _) = abrir_o_chat(ui, &cenario.nucleo, GRUPO, 4);
    assert!(
        esperar(ui, |ui| a_mostra(ui, &c, 2, c.btnEncerrarEnquetePropria.id)),
        "a minha"
    );

    let encerrar = VirtualList::part(ui, c.lstMensagens.id, 2, c.btnEncerrarEnquetePropria.id).expect("o botão");
    // O "Cancelar" da confirmação: o diálogo fecha e nada vai ao servidor.
    clicar(ui, encerrar);
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_some()), "o diálogo abre");
    let form = dialogos::aberto(ui).expect("o diálogo");
    let d = FrmConfirmacao::components_of(ui, form).expect("os componentes do diálogo");
    clicar(ui, d.btnCancelar.id);
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_none()), "o diálogo fecha");
    sossegar(ui);
    assert!(
        cenario.servidor.corpos("POST", "/api/enquete/encerrar").is_empty(),
        "o Cancelar não encerra"
    );
    // O "Encerrar": a votação acaba.
    clicar(ui, encerrar);
    confirmar_o_dialogo(
        ui,
        "Encerrar votação",
        "Depois de encerrada, ninguém vota mais e o resultado fica como está.",
        "Encerrar",
    );
    assert!(
        esperar(ui, |_| cenario.servidor.corpos("POST", "/api/enquete/encerrar").len()
            == 1),
        "o encerrar"
    );
    assert_eq!(
        cenario.servidor.corpos("POST", "/api/enquete/encerrar")[0],
        json!({"enquete_id": MINHA})
    );
    assert!(
        esperar(ui, |ui| texto(ui, &c, 2, c.lblSituacaoEnquetePropria.id)
            .starts_with("🔒 Votação encerrada")),
        "o cadeado: {}",
        texto(ui, &c, 2, c.lblSituacaoEnquetePropria.id)
    );
    let fechada = opcoes(ui, &c, 2, true);
    // A Terça (2 votos) ganha o 🏆; as ações saem.
    assert_eq!(fechada[1].texto, "🏆 Terça");
    assert_eq!(fechada[0].texto, "Segunda");
    assert!(!a_mostra(ui, &c, 2, c.lytAcoesEnquetePropria.id));
    // A encerrada não vota.
    clicar(ui, fechada[2].painel);
    sossegar(ui);
    assert!(cenario.servidor.corpos("POST", "/api/enquete/votar").is_empty());
}

#[test]
fn a_data_final_vai_pela_janela_e_o_prazo_vencido_encerra_a_bolha() {
    let cenario = cenario(None);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    // O relógio da tela, parado: a sugestão e o prazo ficam conhecidos.
    let agora = OffsetDateTime::now_utc().replace_nanosecond(0).expect("sem nanos");
    let relogio = RelogioControlado::em(agora);
    virada::usar_o_relogio(ui, Arc::new(relogio.clone()));
    let (_, c, _) = abrir_o_chat(ui, &cenario.nucleo, GRUPO, 4);
    assert!(
        esperar(ui, |ui| a_mostra(ui, &c, 2, c.btnPrazoEnquetePropria.id)),
        "a minha"
    );

    // "Definir data final": a janela com amanhã na próxima hora cheia, e o "Tirar data" escondido.
    let prazo = VirtualList::part(ui, c.lstMensagens.id, 2, c.btnPrazoEnquetePropria.id).expect("o botão");
    clicar(ui, prazo);
    assert!(esperar(ui, |ui| enquete::janela_do_prazo(ui).is_some()), "a janela");
    let p = enquete::janela_do_prazo(ui).expect("a janela");
    assert_eq!(p.lblTituloPrazo.text(ui), "Data final");
    assert!(!p.btnTirarPrazo.visible(ui));
    assert!(p.btnSalvarPrazo.enabled(ui) && !p.lblErroNovoPrazo.visible(ui));
    let fuso = conversa_registro::fuso_local(agora);
    let sugestao = conversa_modelo::enquete::sugestao_prazo_enquete(agora, fuso);
    assert_eq!(
        enquete::ler_os_campos(p.dteNovoPrazo.date(ui), p.tmeNovoPrazo.time(ui)),
        Some(sugestao)
    );
    // Hoje, agora: o erro do web, e o "Salvar" desligado.
    let local = agora.to_offset(fuso);
    p.tmeNovoPrazo
        .set_time(ui, aylis::prelude::Time::new(local.hour(), local.minute(), 0));
    p.dteNovoPrazo.set_date(
        ui,
        aylis::prelude::Date::parse_iso(&format!(
            "{:04}-{:02}-{:02}",
            local.year(),
            u8::from(local.month()),
            local.day()
        )),
    );
    assert!(esperar(ui, |ui| p.lblErroNovoPrazo.visible(ui)), "o erro");
    assert_eq!(p.lblErroNovoPrazo.text(ui), "A data final precisa estar no futuro");
    assert!(!p.btnSalvarPrazo.enabled(ui));
    // Daqui a duas horas: vale, e vai.
    let daqui = local + time::Duration::hours(2);
    p.dteNovoPrazo.set_date(
        ui,
        aylis::prelude::Date::parse_iso(&format!(
            "{:04}-{:02}-{:02}",
            daqui.year(),
            u8::from(daqui.month()),
            daqui.day()
        )),
    );
    p.tmeNovoPrazo
        .set_time(ui, aylis::prelude::Time::new(daqui.hour(), daqui.minute(), 0));
    assert!(esperar(ui, |ui| p.btnSalvarPrazo.enabled(ui)), "vale");
    clicar(ui, p.btnSalvarPrazo.id);
    assert!(
        esperar(ui, |ui| enquete::janela_do_prazo(ui).is_none()),
        "a janela fecha"
    );
    assert!(
        esperar(ui, |_| cenario.servidor.corpos("PATCH", "/api/enquete").len() == 1),
        "o PATCH"
    );
    let instante = (agora + time::Duration::hours(2))
        .replace_second(0)
        .expect("sem segundos");
    let enviado = &cenario.servidor.corpos("PATCH", "/api/enquete")[0];
    assert_eq!(enviado["enquete_id"], json!(MINHA));
    let lido = time::OffsetDateTime::parse(
        enviado["encerra_em"].as_str().expect("a data"),
        &time::format_description::well_known::Rfc3339,
    )
    .expect("ISO");
    assert_eq!(lido, instante, "{enviado}");
    assert!(
        esperar(ui, |ui| texto(ui, &c, 2, c.lblSituacaoEnquetePropria.id)
            .contains("· encerra ")),
        "o prazo na bolha: {}",
        texto(ui, &c, 2, c.lblSituacaoEnquetePropria.id)
    );
    assert_eq!(texto(ui, &c, 2, c.btnPrazoEnquetePropria.id), "Alterar data final");
    // O temporizador arma para a hora do prazo.
    assert!(c.tmrPrazoEnquete.enabled(ui), "o temporizador do prazo");

    // A hora passa com a bolha à mostra: encerrada, sem o servidor avisar.
    relogio.avancar(time::Duration::hours(2) + time::Duration::minutes(1));
    ui.fire(c.tmrPrazoEnquete.id, "on_timer", &EventArgs::None);
    assert!(
        esperar(ui, |ui| texto(ui, &c, 2, c.lblSituacaoEnquetePropria.id)
            .starts_with("🔒 Votação encerrada")),
        "o prazo vencido encerra: {}",
        texto(ui, &c, 2, c.lblSituacaoEnquetePropria.id)
    );
    assert_eq!(opcoes(ui, &c, 2, true)[1].texto, "🏆 Terça");
    assert!(!a_mostra(ui, &c, 2, c.lytAcoesEnquetePropria.id));
}

#[test]
fn tirar_a_data_final_manda_nulo() {
    let cenario = cenario(None);
    cenario
        .servidor
        .guardado()
        .votacoes
        .get_mut(&MINHA)
        .expect("a minha")
        .encerra_em = Some("2099-01-01T12:00:00.000Z".into());
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (_, c, _) = abrir_o_chat(ui, &cenario.nucleo, GRUPO, 4);
    assert!(
        esperar(ui, |ui| texto(ui, &c, 2, c.btnPrazoEnquetePropria.id)
            == "Alterar data final"),
        "a minha com a data"
    );
    let prazo = VirtualList::part(ui, c.lstMensagens.id, 2, c.btnPrazoEnquetePropria.id).expect("o botão");
    clicar(ui, prazo);
    assert!(esperar(ui, |ui| enquete::janela_do_prazo(ui).is_some()), "a janela");
    let p = enquete::janela_do_prazo(ui).expect("a janela");
    assert!(p.btnTirarPrazo.visible(ui), "o Tirar data com a data");
    clicar(ui, p.btnTirarPrazo.id);
    assert!(
        esperar(ui, |_| cenario.servidor.corpos("PATCH", "/api/enquete").len() == 1),
        "o PATCH"
    );
    assert_eq!(
        cenario.servidor.corpos("PATCH", "/api/enquete")[0],
        json!({"enquete_id": MINHA, "encerra_em": null})
    );
    assert!(
        esperar(ui, |ui| texto(ui, &c, 2, c.btnPrazoEnquetePropria.id)
            == "Definir data final"),
        "sem a data"
    );
}

#[test]
fn a_oculta_revelada_mostra_o_resumo_da_votacao() {
    let cenario = cenario(None);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (_, c, _) = abrir_o_chat(ui, &cenario.nucleo, GRUPO, 4);
    let oculta = VirtualList::part(ui, c.lstMensagens.id, 3, c.pnlOcultaOutro.id).expect("a oculta");
    assert!(ui.control(oculta).is_some_and(|cb| cb.visible()), "a oculta fechada");
    clicar(ui, oculta);
    let revelado = |ui: &Ui| texto(ui, &c, 3, c.mdReveladaOutro.id);
    assert!(
        esperar(ui, |ui| revelado(ui).contains("Pizza ou sushi")),
        "o resumo: {}",
        revelado(ui)
    );
    let md = revelado(ui);
    for pedaco in ["📊 Pizza ou sushi\\?", "Votação encerrada", "Pizza — 1", "Sushi — 0"] {
        assert!(md.contains(pedaco), "{pedaco:?} em {md:?}");
    }
    // Só leitura: nada de bolha de votação na oculta.
    assert!(!bolha_a_mostra(ui, &c, 3, false));
}

#[test]
fn criar_votacao_pelo_mais_manda_o_put_e_a_votacao_aparece() {
    let cenario = cenario(None);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c, dialogo) = abrir_o_chat(ui, &cenario.nucleo, GRUPO, 4);

    // O "+" do grupo: "Votação" antes da "Postagem" (a ordem do `AnexoPopup.vue`).
    clicar(ui, c.btnAnexar.id);
    assert_eq!(dialogo.aberturas(), 0, "o menu, não o diálogo");
    assert!(c.mniVotacao.visible(ui) && c.mniPostagem.visible(ui));
    assert_eq!(c.mniVotacao.text(ui), "Votação");
    let itens = ui.children(c.pmnMais.id).to_vec();
    let posicao = |id: ComponentId| itens.iter().position(|&f| f == id).expect("no menu");
    assert!(posicao(c.mniFigurinha.id) < posicao(c.mniVotacao.id));
    assert!(posicao(c.mniVotacao.id) < posicao(c.mniPostagem.id));
    for camada in ui
        .children(principal)
        .iter()
        .copied()
        .filter(|&f| ui.class_name(f) == Some("MenuOverlay"))
        .collect::<Vec<_>>()
    {
        ui.free(camada);
    }
    ui.fire(c.mniVotacao.id, "on_click", &EventArgs::None);
    assert!(esperar(ui, |ui| nova_votacao::janela(ui).is_some()), "a janela");
    let v = nova_votacao::janela(ui).expect("a janela");
    assert_eq!(v.lblTituloVotacao.text(ui), "Nova votação");
    assert_eq!(v.edtPergunta.placeholder(ui), "Ex.: Onde vamos almoçar?");
    assert!(
        esperar(ui, |ui| ui.focused(v.form.id) == Some(v.edtPergunta.id)),
        "o foco na pergunta"
    );
    assert_eq!(nova_votacao::opcoes(ui, &v), ["", ""], "duas opções vazias");
    assert!(!v.btnRemoverOpcao1.visible(ui), "com duas, sem o ×");
    assert_eq!(v.edtOpcao2.placeholder(ui), "Opção 2");
    assert!(!v.btnCriarVotacao.enabled(ui), "sem nada, não cria");
    assert!(!v.lytPrazoVotacao.visible(ui));

    let digitar = |ui: &mut Ui, campo: ComponentId, texto: &str| {
        ui.set_focus(campo);
        ui.text_input(v.form.id, texto);
        ui.process_posted();
        ui.update_layout();
    };
    digitar(ui, v.edtPergunta.id, "  Qual filme?  ");
    digitar(ui, v.edtOpcao1.id, "Duna");
    sossegar(ui);
    assert!(!v.btnCriarVotacao.enabled(ui), "uma opção só");
    digitar(ui, v.edtOpcao2.id, " Matrix ");
    assert!(esperar(ui, |ui| v.btnCriarVotacao.enabled(ui)), "duas opções: vale");

    // "+ Adicionar opção" e o ×: a de baixo sobe.
    clicar(ui, v.btnAdicionarOpcao.id);
    assert!(esperar(ui, |ui| v.lytOpcao3.visible(ui)), "a terceira");
    assert!(v.btnRemoverOpcao1.visible(ui), "com três, o ×");
    digitar(ui, v.edtOpcao3.id, "Alien");
    clicar(ui, v.btnRemoverOpcao1.id);
    assert!(esperar(ui, |ui| !v.lytOpcao3.visible(ui)), "volta a duas");
    assert_eq!(nova_votacao::opcoes(ui, &v), [" Matrix ", "Alien"]);
    // Até 12.
    for _ in 0..12 {
        if v.lytAdicionarOpcao.visible(ui) {
            clicar(ui, v.btnAdicionarOpcao.id);
        }
    }
    assert!(esperar(ui, |ui| nova_votacao::opcoes(ui, &v).len() == 12
        && !v.lytAdicionarOpcao.visible(ui)));
    // O × da última, dez vezes.
    for n in (3..=12).rev() {
        let remover = nova_votacao::linhas(&v)[n - 1].2;
        clicar(ui, remover.id);
        assert!(esperar(ui, |ui| nova_votacao::opcoes(ui, &v).len() == n - 1), "{n} - 1");
    }
    assert!(esperar(ui, |ui| nova_votacao::opcoes(ui, &v).len() == 2));

    // "Permitir várias escolhas" e "Definir data final" (com a sugestão, que vale).
    clicar(ui, v.chkMultipla.id);
    clicar(ui, v.chkComPrazo.id);
    assert!(esperar(ui, |ui| v.lytPrazoVotacao.visible(ui)), "a data e a hora");
    assert!(!v.lblErroPrazoVotacao.visible(ui));
    assert!(v.btnCriarVotacao.enabled(ui));

    clicar(ui, v.btnCriarVotacao.id);
    assert!(esperar(ui, |ui| nova_votacao::janela(ui).is_none()), "a janela fecha");
    let enviados = cenario.servidor.corpos("PUT", "/api/enquete");
    assert_eq!(enviados.len(), 1);
    let corpo = &enviados[0];
    assert_eq!(corpo["conversa_id"], json!(GRUPO));
    assert_eq!(corpo["pergunta"], json!("Qual filme?"));
    assert_eq!(corpo["opcoes"], json!(["Matrix", "Alien"]));
    assert_eq!(corpo["multipla"], json!(true));
    assert!(
        corpo["encerra_em"].as_str().is_some_and(|d| d.ends_with('Z')),
        "{corpo}"
    );

    // As mensagens vêm de novo, e a votação criada aparece com a bolha.
    assert!(
        esperar(ui, |ui| c.lstMensagens.item_count(ui) == 5
            && texto(ui, &c, 4, c.lblPerguntaEnquetePropria.id) == "📊 Qual filme?"),
        "a votação criada no chat"
    );
}

#[test]
fn o_erro_do_servidor_aparece_na_janela_e_o_botao_volta() {
    let cenario = cenario(None);
    cenario.servidor.guardado().recusa = Some("Votação só pode ser criada em grupos.");
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (_, c, _) = abrir_o_chat(ui, &cenario.nucleo, GRUPO, 4);
    ui.fire(c.mniVotacao.id, "on_click", &EventArgs::None);
    assert!(esperar(ui, |ui| nova_votacao::janela(ui).is_some()), "a janela");
    let v = nova_votacao::janela(ui).expect("a janela");
    for (campo, texto) in [
        (v.edtPergunta.id, "Onde?"),
        (v.edtOpcao1.id, "Aqui"),
        (v.edtOpcao2.id, "Ali"),
    ] {
        ui.set_focus(campo);
        ui.text_input(v.form.id, texto);
        ui.process_posted();
    }
    assert!(esperar(ui, |ui| v.btnCriarVotacao.enabled(ui)), "vale");
    clicar(ui, v.btnCriarVotacao.id);
    assert!(esperar(ui, |ui| v.pnlErroVotacao.visible(ui)), "o erro");
    assert_eq!(v.lblErroVotacao.text(ui), "Votação só pode ser criada em grupos.");
    assert_eq!(v.btnCriarVotacao.text(ui), "Criar votação");
    assert!(v.btnCriarVotacao.enabled(ui), "o botão volta");
    assert!(nova_votacao::janela(ui).is_some(), "a janela fica");
}

#[test]
fn na_direta_e_sem_a_permissao_o_mais_nao_tem_votacao() {
    // A direta: o "+" abre o menu sem a "Votação", mesmo com a permissão `votacao` (o "Código" da
    // 7.29 está sempre nele: até a 7.29, ia direto ao diálogo).
    let direta = cenario(Some(&[codigo::ARQUIVO, codigo::IMAGEM, codigo::VOTACAO]));
    let mut app = conversa::app_com(direta.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (_, c, dialogo) = abrir_o_chat(ui, &direta.nucleo, DIRETA, 0);
    clicar(ui, c.btnAnexar.id);
    assert_eq!(dialogo.aberturas(), 0, "o menu, não o diálogo");
    assert!(!c.mniVotacao.visible(ui) && c.mniCodigo.visible(ui));
    ui.fire(c.mniVotacao.id, "on_click", &EventArgs::None);
    sossegar(ui);
    assert!(
        nova_votacao::janela(ui).is_none(),
        "o Votação chamado assim mesmo não abre"
    );

    // O grupo sem a `votacao`: o "+" sem ela.
    let sem = cenario(Some(&[codigo::ARQUIVO, codigo::IMAGEM, codigo::POSTAGEM]));
    let mut app = conversa::app_com(sem.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (_, c, dialogo) = abrir_o_chat(ui, &sem.nucleo, GRUPO, 4);
    clicar(ui, c.btnAnexar.id);
    assert_eq!(dialogo.aberturas(), 0, "o menu (a postagem)");
    assert!(!c.mniVotacao.visible(ui) && c.mniPostagem.visible(ui));
    ui.fire(c.mniVotacao.id, "on_click", &EventArgs::None);
    sossegar(ui);
    assert!(nova_votacao::janela(ui).is_none());

    // Só com a `votacao`: o "+" aparece, com ela sozinha.
    let so = cenario(Some(&[codigo::VOTACAO]));
    let mut app = conversa::app_com(so.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (_, c, dialogo) = abrir_o_chat(ui, &so.nucleo, GRUPO, 4);
    assert!(esperar(ui, |ui| c.btnAnexar.visible(ui)), "o \"+\" da votação");
    clicar(ui, c.btnAnexar.id);
    assert_eq!(dialogo.aberturas(), 0);
    assert!(c.mniVotacao.visible(ui));
    assert!(!c.mniArquivo.visible(ui) && !c.mniPostagem.visible(ui));
}

/// A pasta das fotos: `CONVERSA_FOTOS` ou `target/fotos` na raiz do *workspace*.
fn pasta_das_fotos() -> std::path::PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// As fotos da votação, desenhadas pelo renderizador da janela, fora da tela, com os servidores
/// falsos (para a comparação visual, 👤): as bolhas (a do Bruno votada, a minha múltipla com as
/// ações e a oculta revelada); a encerrada com o 🏆; a janela "Nova votação" preenchida; e a
/// janela da data final. Não roda com os outros testes:
/// `cargo test -p conversa --test votacao_no_chat fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_da_votacao() {
    let cenario = cenario(None);
    let mut h = conversa::app_com(cenario.nucleo.clone())
        .expect("o app abre")
        .headless();
    let _ = DialogoFalso::instalar(&mut h.ui);
    chat::abrir(&mut h.ui, &cenario.nucleo, GRUPO).expect("o chat abre");
    let c = chat::aberto(&h.ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(
        esperar(&mut h.ui, |ui| c.lstMensagens.item_count(ui) == 4
            && opcoes(ui, &c, 1, false).len() == 2
            && opcoes(ui, &c, 2, true).len() == 3),
        "as bolhas"
    );
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    let fotografar = |h: &mut aylis::headless::Headless, nome: &str| {
        for _ in 0..20 {
            h.ui.process_posted();
            h.settle();
            std::thread::sleep(Duration::from_millis(5));
        }
        let _ = h.render_png();
        h.advance(1.0);
        let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
        std::fs::write(fotos.join(nome), png).expect("a foto gravada");
    };
    // A janela modal, que a foto da principal não mostra: o form dela, no tamanho dele.
    let fotografar_o_form = |h: &mut aylis::headless::Headless, form: ComponentId, nome: &str| {
        for _ in 0..20 {
            h.ui.process_posted();
            h.settle();
            std::thread::sleep(Duration::from_millis(5));
        }
        let (largura, altura) = h.ui.control(form).map(|cb| (cb.width(), cb.height())).expect("o form");
        let png =
            h.ui.render_png(form, largura, altura, 1.5)
                .expect("o renderizador fora da tela");
        std::fs::write(fotos.join(nome), png).expect("a foto gravada");
    };

    // O voto na do Bruno e a oculta revelada.
    let shopping = opcoes(&h.ui, &c, 1, false)[1].painel;
    h.ui.fire(shopping, "on_click", &EventArgs::None);
    assert!(esperar(&mut h.ui, |ui| opcoes(ui, &c, 1, false)[1].visto), "o voto");
    let oculta = VirtualList::part(&h.ui, c.lstMensagens.id, 3, c.pnlOcultaOutro.id).expect("a oculta");
    h.ui.fire(oculta, "on_click", &EventArgs::None);
    assert!(esperar(&mut h.ui, |ui| texto(ui, &c, 3, c.mdReveladaOutro.id).contains("Pizza")));
    fotografar(&mut h, "chat-votacao.png");

    // A minha encerrada: o cadeado e o 🏆.
    let encerrar = VirtualList::part(&h.ui, c.lstMensagens.id, 2, c.btnEncerrarEnquetePropria.id).expect("o botão");
    h.ui.fire(encerrar, "on_click", &EventArgs::None);
    assert!(esperar(&mut h.ui, |ui| dialogos::aberto(ui).is_some()), "o diálogo");
    let form = dialogos::aberto(&h.ui).expect("o diálogo");
    fotografar_o_form(&mut h, form, "chat-votacao-encerrar.png");
    let d = FrmConfirmacao::components_of(&h.ui, form).expect("o diálogo");
    assert!(h.ui.click(d.btnConfirmar.id), "o Encerrar do diálogo");
    assert!(esperar(&mut h.ui, |ui| texto(
        ui,
        &c,
        2,
        c.lblSituacaoEnquetePropria.id
    )
    .starts_with("🔒")));
    fotografar(&mut h, "chat-votacao-encerrada.png");

    // A janela "Nova votação", preenchida, com a data final.
    h.ui.fire(c.mniVotacao.id, "on_click", &EventArgs::None);
    assert!(esperar(&mut h.ui, |ui| nova_votacao::janela(ui).is_some()), "a janela");
    let v = nova_votacao::janela(&h.ui).expect("a janela");
    for (campo, texto) in [
        (v.edtPergunta.id, "Qual filme vamos ver na sexta?"),
        (v.edtOpcao1.id, "Duna: Parte Dois"),
        (v.edtOpcao2.id, "Matrix"),
    ] {
        h.ui.set_focus(campo);
        h.ui.text_input(v.form.id, texto);
        h.ui.process_posted();
    }
    h.ui.fire(v.btnAdicionarOpcao.id, "on_click", &EventArgs::None);
    h.ui.process_posted();
    v.chkComPrazo.set_checked(&mut h.ui, true);
    h.ui.fire(v.chkComPrazo.id, "on_change", &EventArgs::Value(true.into()));
    assert!(esperar(&mut h.ui, |ui| v.lytPrazoVotacao.visible(ui)), "a data");
    fotografar_o_form(&mut h, v.form.id, "chat-nova-votacao.png");
    h.ui.set_modal_result(v.form.id, aylis::prelude::ModalResult::Cancel);
    assert!(esperar(&mut h.ui, |ui| nova_votacao::janela(ui).is_none()));

    // A janela da data final da minha (reaberta: a encerrada não tem o botão).
    cenario
        .servidor
        .guardado()
        .votacoes
        .get_mut(&DO_BRUNO)
        .expect("a do Bruno")
        .criado_por = EU;
    cenario
        .servidor
        .guardado()
        .votacoes
        .get_mut(&DO_BRUNO)
        .expect("a do Bruno")
        .encerra_em = Some("2099-01-01T12:00:00.000Z".into());
    let _ = cenario.rt.block_on(
        cenario
            .nucleo
            .sincronizacao()
            .expect("a sincronização")
            .enquetes()
            .carregar(DO_BRUNO),
    );
    assert!(
        esperar(&mut h.ui, |ui| a_mostra(ui, &c, 1, c.btnPrazoEnqueteOutro.id)),
        "o botão"
    );
    let prazo = VirtualList::part(&h.ui, c.lstMensagens.id, 1, c.btnPrazoEnqueteOutro.id).expect("o botão");
    h.ui.fire(prazo, "on_click", &EventArgs::None);
    assert!(
        esperar(&mut h.ui, |ui| enquete::janela_do_prazo(ui).is_some()),
        "a janela"
    );
    let p = enquete::janela_do_prazo(&h.ui).expect("a janela");
    fotografar_o_form(&mut h, p.form.id, "chat-votacao-data-final.png");
    h.ui.set_modal_result(p.form.id, aylis::prelude::ModalResult::Cancel);
}
