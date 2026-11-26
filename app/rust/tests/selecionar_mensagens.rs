//! Teste da 7.27 (`TODO.md`, FC-527, ENV-29; W `composables/useSelecaoMensagens.ts`, a barra do
//! `MessageList.vue`, o `porMensagens` do `stores/pastas.ts` e o `repassarCliqueDireito` do
//! `utils/pastas.ts`, `d244fc8`; K `PastasViewModel.selecionar` e a `BarraDeSelecao`): selecionar
//! mensagens no chat da direta e pô-las numa pasta, sem janela de verdade, com o banco em memória, o
//! socket falso e um servidor falso que guarda as pastas como o `src/pastas.ts` (nada sai da
//! máquina).
//!
//! - o "Selecionar" do menu da mensagem (só na direta, só na que não está selecionada) e o Ctrl +
//!   clique (soma e tira) mostram a barra "N selecionadas" no alto das mensagens, e a linha
//!   selecionada fica com o fundo da seleção;
//! - "Pôr na pasta" lista as pastas da conversa em ordem, e a escolhida recebe as selecionadas pelo
//!   `PUT /pasta/mensagens`; deu certo, a seleção acaba;
//! - a recusa vira o aviso do web e a seleção fica; o "×", o Esc no campo e a pasta aberta limpam;
//! - o clique direito fora da bolha, na linha selecionada, abre o menu da mensagem dela; na que não
//!   está selecionada, não;
//! - no grupo, nada de seleção.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::controls::{Popover, VirtualList};
use aylis::core::{ComponentId, Key, KeyEvent, Modifiers, PointF, PointerButton, PointerEvent, Ui};
use conversa::componentes::dialogos;
use conversa::generated::{FrmChatComponents, FrmConfirmacao, FrmSelecaoNoChatComponents, Label, Markdown, Panel};
use conversa::telas::chat::ligacao as chat;
use conversa::telas::chat::selecao;
use conversa::telas::pasta_aberta::ligacao as pasta_aberta;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{
    ConexaoFalsa, RequisicaoRecebida, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia,
};
use serde_json::{Value, json};

const PRAZO: Duration = Duration::from_secs(10);
/// Quanto esperar para ter certeza de que algo **não** aconteceu.
const NADA_ACONTECE: Duration = Duration::from_millis(400);
const SENHA: &str = "senha-do-teste-da-selecao";
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// O grupo "Projeto", da *fixture* da lista.
const GRUPO: i64 = 44;
/// As pastas da direta com o Bruno: duas minhas e a que ele compartilhou.
const TRABALHO: i64 = 1;
const RECEITAS: i64 = 2;
const AGENDA: i64 = 3;
/// As mensagens do chat (a 100 do Bruno, a 101 minha, a 102 do Bruno).
const NO_CHAT: [i64; 3] = [100, 101, 102];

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

/// A mensagem `id` como o servidor manda: as ímpares são minhas. Todas de hoje.
fn mensagem_json(id: i64) -> Value {
    let (remetente_id, remetente) = if id % 2 == 1 {
        (EU, "Ana Souza")
    } else {
        (BRUNO, "Bruno Lima")
    };
    json!({
        "id": id, "remetente_id": remetente_id, "remetente": remetente, "conversa_id": DIRETA,
        "inserida": format!("2026-11-24T09:{:02}:00.000Z", id - 100), "recebida": true, "visualizada": true,
        "conteudos": [{"id": 10_000 + id, "ordem": 1, "tipo": 1, "conteudo": format!("Mensagem {id}: combinado")}],
        "pastas": [],
    })
}

/// As pastas do servidor falso (doc 01 §10.17) e o que chegou nelas. Com `recusar_por`, o `PUT
/// /pasta/mensagens` volta o 404 da pasta que sumiu.
struct Pastas {
    /// (pasta, mensagem).
    vinculos: Vec<(i64, i64)>,
    recusar_por: bool,
}

impl Pastas {
    fn lista(&self) -> Value {
        let pasta = |id: i64, dono_id: i64, nome: &str, cor: &str, compartilhada: bool| {
            let mensagens = self.vinculos.iter().filter(|(p, _)| *p == id).count();
            json!({
                "id": id, "conversa_id": DIRETA, "dono_id": dono_id, "nome": nome, "cor": cor,
                "compartilhada": compartilhada, "mensagens": mensagens,
            })
        };
        // Fora de ordem, como pode vir: a tela mostra pelo nome.
        json!([
            pasta(TRABALHO, EU, "Trabalho", "#ef4444", false),
            pasta(RECEITAS, BRUNO, "Receitas", "", true),
            pasta(AGENDA, EU, "agenda", "", false),
        ])
    }

    fn responder(&mut self, r: &RequisicaoRecebida) -> Option<RespostaFalsa> {
        let corpo: Value = r
            .corpo_texto()
            .and_then(|t| serde_json::from_str(t).ok())
            .unwrap_or(Value::Null);
        Some(match (r.metodo.as_str(), r.caminho()) {
            ("GET", "/api/pastas") => {
                let lista = if r.parametro("conversa").as_deref() == Some("42") {
                    self.lista()
                } else {
                    json!([])
                };
                RespostaFalsa::json(200, &lista.to_string())
            }
            ("PUT", "/api/pasta/mensagens") => {
                let id = corpo["pasta_id"].as_i64()?;
                if self.recusar_por {
                    return Some(RespostaFalsa::json(
                        404,
                        &json!({ "error": "Pasta não encontrada!" }).to_string(),
                    ));
                }
                let ids: Vec<i64> = corpo["mensagens"]
                    .as_array()?
                    .iter()
                    .filter_map(Value::as_i64)
                    .collect();
                for &m in &ids {
                    if !self.vinculos.contains(&(id, m)) {
                        self.vinculos.push((id, m));
                    }
                }
                RespostaFalsa::json(200, &json!({ "pasta_id": id, "incluidas": ids.len() }).to_string())
            }
            _ => return None,
        })
    }
}

/// O servidor falso: a lista da *fixture*, os contatos, as três mensagens da direta (as outras
/// conversas sem mensagens) e as pastas.
struct Servidor {
    http: ServidorHttpFalso,
    pastas: Arc<Mutex<Pastas>>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let lista = fixtures::ler("conversas-casos.json");
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        let pastas = Arc::new(Mutex::new(Pastas {
            vinculos: Vec::new(),
            recusar_por: false,
        }));
        http.despachar({
            let pastas = Arc::clone(&pastas);
            move |r| {
                if let Some(resposta) = pastas.lock().expect("as pastas").responder(r) {
                    return Some(resposta);
                }
                match (r.metodo.as_str(), r.caminho()) {
                    ("GET", "/api/mensagens") => {
                        let da_direta = r.parametro("conversa").as_deref() == Some("42")
                            && r.parametro("mensagemreferencia").as_deref().is_none_or(|v| v == "0");
                        let lista: Vec<Value> = if da_direta {
                            NO_CHAT.iter().map(|&m| mensagem_json(m)).collect()
                        } else {
                            Vec::new()
                        };
                        Some(RespostaFalsa::json(200, &Value::Array(lista).to_string()))
                    }
                    ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                    ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &lista)),
                    ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                    _ => sincronizacao_vazia(r),
                }
            }
        });
        Self { http, pastas }
    }

    /// Os corpos dos `PUT /api/pasta/mensagens`, na ordem.
    fn postas(&self) -> Vec<String> {
        self.http
            .recebidas_em("PUT", "/api/pasta/mensagens")
            .iter()
            .filter_map(|r| r.corpo_texto().map(str::to_owned))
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
    while ![DIRETA, GRUPO]
        .iter()
        .all(|id| nucleo.conversas().atuais().iter().any(|c| c.id == *id))
    {
        assert!(inicio.elapsed() < PRAZO, "as conversas na lista");
        std::thread::sleep(Duration::from_millis(5));
    }
    nucleo
}

/// A conexão do socket da sessão, depois do login dela.
fn conexao(rt: &tokio::runtime::Runtime, socket: &SocketFalso) -> ConexaoFalsa {
    rt.block_on(async {
        let mut conexao = tokio::time::timeout(PRAZO, socket.proxima())
            .await
            .expect("o socket abre");
        let login = conexao.texto().await;
        assert!(login.contains(r#""tipo":1"#), "o login do socket: {login}");
        conexao
    })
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

/// Deixa a tela andar um pouco, sem esperar nada (para conferir que algo **não** aconteceu).
fn deixar_andar(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < NADA_ACONTECE {
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn principal(ui: &Ui) -> ComponentId {
    ui.find_path("frmPrincipal").expect("form principal")
}

/// A janela aberta, com o chat da conversa `conversa_id`.
fn abrir_o_chat(ui: &mut Ui, nucleo: &Nucleo, conversa_id: i64) -> FrmChatComponents {
    let janela = principal(ui);
    if !ui.is_open(janela) {
        ui.show(janela).expect("abre");
        ui.process_posted();
    }
    chat::abrir(ui, nucleo, conversa_id).expect("o chat abre");
    let (c, aberta) = chat::aberto(ui).expect("o chat aberto");
    assert_eq!(aberta, conversa_id);
    ui.process_posted();
    ui.update_layout();
    c
}

/// O chat da direta com as três mensagens à vista e as pastas dela lidas.
fn abrir_a_direta(ui: &mut Ui, nucleo: &Nucleo) -> FrmChatComponents {
    let c = abrir_o_chat(ui, nucleo, DIRETA);
    assert!(
        esperar(ui, |ui| NO_CHAT.iter().all(|&m| no_chat(ui, &c, m).is_some())),
        "as mensagens do chat"
    );
    let repositorio = nucleo.pastas().expect("as pastas");
    let inicio = Instant::now();
    while repositorio.da_conversa(DIRETA).is_none_or(|l| l.len() != 3) {
        assert!(inicio.elapsed() < PRAZO, "as pastas da direta lidas");
        std::thread::sleep(Duration::from_millis(5));
    }
    c
}

/// O texto do `Markdown` `md`, se ele e a bolha dele estão à mostra, sem as barras.
fn texto_da_bolha(ui: &Ui, md: ComponentId) -> Option<String> {
    let texto = Markdown { id: md };
    let bolha = ui.parent(md)?;
    (texto.visible(ui) && Panel { id: bolha }.visible(ui)).then(|| texto.text(ui).replace('\\', ""))
}

/// O índice da mensagem `id` do chat na lista, se ela está à vista.
fn no_chat(ui: &Ui, c: &FrmChatComponents, id: i64) -> Option<usize> {
    let lista = c.lstMensagens.id;
    let prefixo = format!("Mensagem {id}:");
    VirtualList::visible(ui, lista).into_iter().find(|&i| {
        [c.mdTextoOutro.id, c.mdTextoPropria.id].into_iter().any(|modelo| {
            VirtualList::part(ui, lista, i, modelo)
                .and_then(|md| texto_da_bolha(ui, md))
                .is_some_and(|t| t.starts_with(&prefixo))
        })
    })
}

/// O texto da mensagem `id` (a cópia do `Markdown` à mostra): onde o clique cai na bolha.
fn texto_no_chat(ui: &Ui, c: &FrmChatComponents, id: i64) -> ComponentId {
    let i = no_chat(ui, c, id).unwrap_or_else(|| panic!("a mensagem {id} à vista"));
    [c.mdTextoOutro.id, c.mdTextoPropria.id]
        .into_iter()
        .filter_map(|modelo| VirtualList::part(ui, c.lstMensagens.id, i, modelo))
        .find(|&md| texto_da_bolha(ui, md).is_some())
        .expect("o texto da bolha")
}

/// O estilo da linha (o `pnlMensagem`) da mensagem `id` do chat.
fn estilo_no_chat(ui: &Ui, c: &FrmChatComponents, id: i64) -> conversa::generated::PanelStyle {
    let i = no_chat(ui, c, id).unwrap_or_else(|| panic!("a mensagem {id} à vista"));
    let linha = VirtualList::part(ui, c.lstMensagens.id, i, c.pnlMensagem.id).expect("a linha");
    Panel { id: linha }.style(ui)
}

fn mouse(posicao: PointF, botao: PointerButton, modifiers: Modifiers) -> PointerEvent {
    PointerEvent {
        position: posicao,
        button: botao,
        modifiers,
        ..PointerEvent::default()
    }
}

/// Aperta e solta `botao` em `posicao` (na janela).
fn clicar_em(ui: &mut Ui, posicao: PointF, botao: PointerButton, modifiers: Modifiers) {
    let janela = principal(ui);
    ui.pointer_move(janela, mouse(posicao, PointerButton::Primary, Modifiers::default()));
    ui.pointer_down(janela, mouse(posicao, botao, modifiers));
    ui.pointer_up(janela, mouse(posicao, botao, modifiers));
    ui.process_posted();
    ui.update_layout();
}

/// Perto da borda esquerda, no meio da altura de `id`.
fn meio(ui: &Ui, id: ComponentId) -> PointF {
    let r = ui.absolute_rect(id).expect("o componente tem lugar");
    PointF::new(r.x + 4.0, r.y + r.height / 2.0)
}

fn ctrl() -> Modifiers {
    Modifiers {
        ctrl: true,
        ..Modifiers::default()
    }
}

/// O Ctrl + clique no texto da mensagem `id`.
fn ctrl_clique(ui: &mut Ui, c: &FrmChatComponents, id: i64) {
    let ponto = meio(ui, texto_no_chat(ui, c, id));
    clicar_em(ui, ponto, PointerButton::Primary, ctrl());
}

/// O clique direito no texto da mensagem `id`: o menu dela abre.
fn menu_da_mensagem(ui: &mut Ui, c: &FrmChatComponents, id: i64) {
    let ponto = meio(ui, texto_no_chat(ui, c, id));
    clicar_em(ui, ponto, PointerButton::Secondary, Modifiers::default());
    assert!(
        esperar(ui, |ui| Popover::is_open(ui, c.popAcoesMensagem.id)),
        "o menu da {id} abre"
    );
}

/// A barra da seleção do chat `c`, se já foi criada.
fn barra(ui: &Ui, c: &FrmChatComponents) -> Option<FrmSelecaoNoChatComponents> {
    selecao::barra(ui, c.form.id)
}

/// O texto da barra à mostra ("" se ela não está).
fn texto_da_barra(ui: &Ui, c: &FrmChatComponents) -> String {
    barra(ui, c)
        .filter(|b| b.form.visible(ui))
        .map(|b| b.lblSelecionadasNoChat.text(ui))
        .unwrap_or_default()
}

/// Os nomes da lista "Pôr na pasta" aberta, na ordem.
fn pastas_da_lista(ui: &Ui, b: &FrmSelecaoNoChatComponents) -> Vec<String> {
    let lista = b.lstPastasDaSelecao.id;
    VirtualList::visible(ui, lista)
        .into_iter()
        .filter_map(|i| VirtualList::part(ui, lista, i, b.lblPastaDaSelecao.id))
        .map(|id| Label { id }.text(ui))
        .collect()
}

/// "Pôr na pasta" e a pasta `nome` na lista.
fn por_na_pasta(ui: &mut Ui, b: &FrmSelecaoNoChatComponents, nome: &str) {
    assert!(ui.click(b.btnPorNaPasta.id));
    assert!(
        esperar(ui, |ui| Popover::is_open(ui, b.popPastasDaSelecao.id)
            && pastas_da_lista(ui, b).len() == 3),
        "a lista das pastas abre"
    );
    let lista = b.lstPastasDaSelecao.id;
    let linha = VirtualList::visible(ui, lista)
        .into_iter()
        .find(|&i| {
            VirtualList::part(ui, lista, i, b.lblPastaDaSelecao.id).is_some_and(|id| Label { id }.text(ui) == nome)
        })
        .and_then(|i| VirtualList::item(ui, lista, i))
        .unwrap_or_else(|| panic!("a pasta {nome} na lista"));
    assert!(ui.click(linha));
}

#[test]
fn o_selecionar_do_menu_e_o_ctrl_clique_mostram_a_barra_e_a_pasta_recebe_as_tres() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let _conexao = conexao(&rt, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_a_direta(ui, &nucleo);
    assert!(barra(ui, &c).is_none(), "sem seleção, sem barra");

    // O "Selecionar" do menu: a 100 entra, a barra aparece e a linha fica com o fundo da seleção.
    menu_da_mensagem(ui, &c, 100);
    assert!(c.btnSelecionarMensagem.visible(ui), "o Selecionar na direta");
    assert_eq!(c.btnSelecionarMensagem.text(ui), "Selecionar");
    assert!(ui.click(c.btnSelecionarMensagem.id));
    assert!(
        esperar(ui, |ui| texto_da_barra(ui, &c) == "1 selecionada"),
        "a barra: {:?}",
        texto_da_barra(ui, &c)
    );
    assert!(!Popover::is_open(ui, c.popAcoesMensagem.id), "o menu fecha");
    assert_eq!(estilo_no_chat(ui, &c, 100), selecao::SELECIONADA);
    assert_ne!(estilo_no_chat(ui, &c, 101), selecao::SELECIONADA);
    let b = barra(ui, &c).expect("a barra");
    assert_eq!(b.btnPorNaPasta.text(ui), "Pôr na pasta");
    assert_eq!(b.btnLimparSelecaoNoChat.hint(ui), "Limpar seleção (Esc)");
    // Selecionada, o menu dela não tem o "Selecionar"; a 101 tem.
    assert!(!selecao::pode_selecionar(ui, c.form.id, 100));
    assert!(selecao::pode_selecionar(ui, c.form.id, 101));
    assert!(!selecao::pode_selecionar(ui, c.form.id, -4), "a de id local não");

    // O Ctrl + clique soma a 101 e a 102; de novo na 102, ela sai; mais uma vez, volta.
    ctrl_clique(ui, &c, 101);
    ctrl_clique(ui, &c, 102);
    assert!(esperar(ui, |ui| texto_da_barra(ui, &c) == "3 selecionadas"));
    ctrl_clique(ui, &c, 102);
    assert!(esperar(ui, |ui| texto_da_barra(ui, &c) == "2 selecionadas"));
    assert_ne!(estilo_no_chat(ui, &c, 102), selecao::SELECIONADA);
    ctrl_clique(ui, &c, 102);
    assert!(esperar(ui, |ui| texto_da_barra(ui, &c) == "3 selecionadas"));
    assert_eq!(selecao::selecionadas(ui, c.form.id), [100, 101, 102]);
    // O clique sem o Ctrl não seleciona.
    let ponto = meio(ui, texto_no_chat(ui, &c, 101));
    clicar_em(ui, ponto, PointerButton::Primary, Modifiers::default());
    deixar_andar(ui);
    assert_eq!(texto_da_barra(ui, &c), "3 selecionadas");

    // "Pôr na pasta": as pastas em ordem, pelo nome; a escolhida recebe as três de uma vez.
    assert!(ui.click(b.btnPorNaPasta.id));
    assert!(esperar(ui, |ui| pastas_da_lista(ui, &b) == ["agenda", "Receitas", "Trabalho"]));
    // O botão de novo fecha a lista.
    assert!(ui.click(b.btnPorNaPasta.id));
    assert!(esperar(ui, |ui| !Popover::is_open(ui, b.popPastasDaSelecao.id)));
    por_na_pasta(ui, &b, "Receitas");
    assert!(esperar(ui, |_| servidor.postas().len() == 1), "o PUT");
    assert_eq!(
        servidor.postas(),
        [format!(r#"{{"pasta_id":{RECEITAS},"mensagens":[100,101,102]}}"#)]
    );
    assert!(
        esperar(ui, |ui| texto_da_barra(ui, &c).is_empty()),
        "deu certo, a seleção acaba"
    );
    assert!(selecao::selecionadas(ui, c.form.id).is_empty());
    assert!(esperar(ui, |ui| NO_CHAT
        .iter()
        .all(|&m| estilo_no_chat(ui, &c, m) != selecao::SELECIONADA)));
    assert!(dialogos::aberto(ui).is_none(), "sem aviso");
}

#[test]
fn a_recusa_vira_o_aviso_e_o_x_o_esc_e_a_pasta_aberta_limpam_a_selecao() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let _conexao = conexao(&rt, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_a_direta(ui, &nucleo);

    // A recusa: o aviso do web com o texto do servidor, e a seleção fica.
    servidor.pastas.lock().expect("as pastas").recusar_por = true;
    ctrl_clique(ui, &c, 100);
    ctrl_clique(ui, &c, 102);
    assert!(esperar(ui, |ui| texto_da_barra(ui, &c) == "2 selecionadas"));
    let b = barra(ui, &c).expect("a barra");
    por_na_pasta(ui, &b, "Trabalho");
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_some()), "o aviso abre");
    let d = FrmConfirmacao::components_of(ui, dialogos::aberto(ui).expect("o aviso")).expect("o aviso");
    assert_eq!(d.lblTitulo.text(ui), "Não foi possível pôr na pasta");
    assert_eq!(d.lblMensagem.text(ui), "Pasta não encontrada!");
    assert!(ui.click(d.btnConfirmar.id));
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_none()));
    assert_eq!(texto_da_barra(ui, &c), "2 selecionadas", "a seleção fica");
    assert_eq!(
        servidor.postas(),
        [format!(r#"{{"pasta_id":{TRABALHO},"mensagens":[100,102]}}"#)]
    );
    servidor.pastas.lock().expect("as pastas").recusar_por = false;

    // O "×" limpa.
    assert!(ui.click(b.btnLimparSelecaoNoChat.id));
    assert!(esperar(ui, |ui| texto_da_barra(ui, &c).is_empty()), "o × limpa");
    assert!(
        esperar(ui, |ui| ui.focused(principal(ui)) == Some(c.memMensagem.id)),
        "o foco volta ao campo"
    );

    // O Esc no campo limpa a seleção primeiro (e só ela).
    ctrl_clique(ui, &c, 101);
    assert!(esperar(ui, |ui| texto_da_barra(ui, &c) == "1 selecionada"));
    ui.set_focus(c.memMensagem.id);
    ui.key_down(
        principal(ui),
        KeyEvent {
            key: Key::Escape,
            ..KeyEvent::default()
        },
    );
    assert!(esperar(ui, |ui| texto_da_barra(ui, &c).is_empty()), "o Esc limpa");

    // A pasta aberta limpa a seleção do chat (W `abrirPasta`).
    ctrl_clique(ui, &c, 100);
    assert!(esperar(ui, |ui| texto_da_barra(ui, &c) == "1 selecionada"));
    pasta_aberta::abrir(ui, &nucleo, DIRETA, TRABALHO).expect("a pasta abre");
    assert!(esperar(ui, |ui| selecao::selecionadas(ui, c.form.id).is_empty()));
    assert!(esperar(ui, |ui| texto_da_barra(ui, &c).is_empty()));
    assert_eq!(servidor.postas().len(), 1, "nada mais foi para a pasta");
}

#[test]
fn o_clique_direito_fora_da_bolha_so_na_selecionada_abre_o_menu_dela() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let _conexao = conexao(&rt, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_a_direta(ui, &nucleo);
    // O vazio à direita da linha da 100 (a bolha do Bruno fica à esquerda).
    let vazio_da = |ui: &Ui, id: i64| {
        let i = no_chat(ui, &c, id).expect("à vista");
        let linha = VirtualList::part(ui, c.lstMensagens.id, i, c.pnlMensagem.id).expect("a linha");
        let r = ui.absolute_rect(linha).expect("lugar");
        PointF::new(r.x + r.width - 24.0, r.y + r.height / 2.0)
    };

    // Sem seleção, o vazio não abre o menu (como antes).
    let ponto = vazio_da(ui, 100);
    clicar_em(ui, ponto, PointerButton::Secondary, Modifiers::default());
    deixar_andar(ui);
    assert!(!Popover::is_open(ui, c.popAcoesMensagem.id), "fora da bolha, sem menu");

    // Selecionada, o vazio da linha abre o menu da mensagem dela.
    ctrl_clique(ui, &c, 100);
    assert!(esperar(ui, |ui| texto_da_barra(ui, &c) == "1 selecionada"));
    let ponto = vazio_da(ui, 100);
    clicar_em(ui, ponto, PointerButton::Secondary, Modifiers::default());
    assert!(
        esperar(ui, |ui| Popover::is_open(ui, c.popAcoesMensagem.id)),
        "o menu da selecionada abre"
    );
    // Ela já está selecionada: o menu não tem o "Selecionar".
    assert!(!c.btnSelecionarMensagem.visible(ui));
}

#[test]
fn no_grupo_nao_ha_selecao() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let _conexao = conexao(&rt, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &nucleo, GRUPO);
    assert!(
        !selecao::pode_selecionar(ui, c.form.id, 100),
        "o Selecionar só na direta"
    );
    selecao::selecionar(ui, c.form.id, 100);
    selecao::alternar(ui, c.form.id, 101);
    deixar_andar(ui);
    assert!(selecao::selecionadas(ui, c.form.id).is_empty());
    assert!(barra(ui, &c).is_none(), "sem barra no grupo");
}

/// A pasta das fotos: `CONVERSA_FOTOS` ou `target/fotos` na raiz do *workspace*.
fn pasta_das_fotos() -> std::path::PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// As fotos da seleção no chat (a barra e as linhas selecionadas) e da lista "Pôr na pasta",
/// desenhadas pelo renderizador da janela, fora da tela, com os servidores falsos.
/// Não roda com os outros testes: `cargo test -p conversa --test selecionar_mensagens fotos --
/// --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_da_selecao_no_chat() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    let c = abrir_a_direta(&mut h.ui, &nucleo);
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
        std::fs::write(fotos.join(nome), png).expect("a foto gravada");
    };
    ctrl_clique(&mut h.ui, &c, 100);
    ctrl_clique(&mut h.ui, &c, 101);
    assert!(esperar(&mut h.ui, |ui| texto_da_barra(ui, &c) == "2 selecionadas"));
    foto(&mut h, "chat-selecao.png");
    let b = barra(&h.ui, &c).expect("a barra");
    assert!(h.ui.click(b.btnPorNaPasta.id));
    assert!(esperar(&mut h.ui, |ui| pastas_da_lista(ui, &b).len() == 3));
    foto(&mut h, "chat-selecao-pastas.png");
    assert!(h.ui.click(b.btnPorNaPasta.id));
    assert!(esperar(&mut h.ui, |ui| !Popover::is_open(ui, b.popPastasDaSelecao.id)));
    menu_da_mensagem(&mut h.ui, &c, 102);
    foto(&mut h, "chat-selecao-menu.png");
}
