//! Teste da 7.27 (`TODO.md`, FC-527, ENV-29), a parte do arraste (W
//! `composables/useSelecaoMensagens.ts`, `utils/pastas.ts`, o `MessageList.vue`, o
//! `PainelPastas.vue` e o `ChatDaPasta.vue`): o retângulo ao lado das bolhas, o arraste das
//! selecionadas (e da barra) até a pasta do painel e o retângulo na pasta aberta. Sem janela de
//! verdade, com o banco em memória, o socket falso e um servidor falso das pastas (nada sai da
//! máquina). Os eventos do ponteiro vão ao form pela posição (`pointer_down`, `pointer_move` e
//! `pointer_up`), como o mouse de verdade.
//!
//! - arrastar no vazio ao lado das bolhas seleciona as linhas que o retângulo cruza; com o Ctrl,
//!   soma; o fundo da lista também começa; na bolha, não; o clique no vazio limpa;
//! - a primeira seleção abre o painel das pastas;
//! - a linha selecionada e a barra arrastam até a pasta, que destaca e recebe pelo `PUT
//!   /pasta/mensagens`; deu certo, a seleção acaba;
//! - na pasta aberta, o retângulo seleciona, o clique no vazio limpa, e a pílula tira as
//!   selecionadas pelo `DELETE /pasta/mensagens`.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, Modifiers, PointF, PointerButton, PointerEvent, Ui};
use conversa::generated::{
    FrmChatComponents, FrmPastaAbertaComponents, FrmPastasComponents, Label, Markdown, Panel, PanelStyle,
};
use conversa::telas::chat::ligacao as chat;
use conversa::telas::chat::selecao;
use conversa::telas::pasta_aberta::ligacao as pasta_aberta;
use conversa::telas::pastas::ligacao as pastas;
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
const SENHA: &str = "senha-do-teste-do-arraste";
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// O grupo "Projeto", da *fixture* da lista.
const GRUPO: i64 = 44;
/// As pastas da direta com o Bruno.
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
fn mensagem_json(id: i64, pastas: &[i64]) -> Value {
    let (remetente_id, remetente) = if id % 2 == 1 {
        (EU, "Ana Souza")
    } else {
        (BRUNO, "Bruno Lima")
    };
    json!({
        "id": id, "remetente_id": remetente_id, "remetente": remetente, "conversa_id": DIRETA,
        "inserida": format!("2026-11-27T09:{:02}:00.000Z", id - 100), "recebida": true, "visualizada": true,
        "conteudos": [{"id": 10_000 + id, "ordem": 1, "tipo": 1, "conteudo": format!("Mensagem {id}: combinado")}],
        "pastas": pastas,
    })
}

/// As pastas do servidor falso (doc 01 §10.17) e o que está nelas.
struct Pastas {
    /// (pasta, mensagem).
    vinculos: Vec<(i64, i64)>,
}

impl Pastas {
    fn da_mensagem(&self, mensagem: i64) -> Vec<i64> {
        self.vinculos
            .iter()
            .filter(|(_, m)| *m == mensagem)
            .map(|(p, _)| *p)
            .collect()
    }

    fn lista(&self) -> Value {
        let pasta = |id: i64, nome: &str, cor: &str| {
            let mensagens = self.vinculos.iter().filter(|(p, _)| *p == id).count();
            json!({
                "id": id, "conversa_id": DIRETA, "dono_id": EU, "nome": nome, "cor": cor,
                "compartilhada": false, "mensagens": mensagens,
            })
        };
        json!([
            pasta(TRABALHO, "Trabalho", "#ef4444"),
            pasta(RECEITAS, "Receitas", ""),
            pasta(AGENDA, "agenda", ""),
        ])
    }

    fn ids(corpo: &Value) -> Option<Vec<i64>> {
        Some(
            corpo["mensagens"]
                .as_array()?
                .iter()
                .filter_map(Value::as_i64)
                .collect(),
        )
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
                let ids = Self::ids(&corpo)?;
                for &m in &ids {
                    if !self.vinculos.contains(&(id, m)) {
                        self.vinculos.push((id, m));
                    }
                }
                RespostaFalsa::json(200, &json!({ "pasta_id": id, "incluidas": ids.len() }).to_string())
            }
            ("GET", "/api/pasta/mensagens") => {
                let id = r.parametro("id")?.parse::<i64>().ok()?;
                let antes = r.parametro("antes")?.parse::<i64>().ok()?;
                let mut ids: Vec<i64> = self
                    .vinculos
                    .iter()
                    .filter(|(pasta, m)| *pasta == id && (antes == 0 || *m < antes))
                    .map(|(_, m)| *m)
                    .collect();
                ids.sort_unstable();
                let lista: Vec<Value> = ids.iter().map(|&m| mensagem_json(m, &self.da_mensagem(m))).collect();
                RespostaFalsa::json(200, &Value::Array(lista).to_string())
            }
            ("DELETE", "/api/pasta/mensagens") => {
                let id = corpo["pasta_id"].as_i64()?;
                let tirar = Self::ids(&corpo)?;
                let antes = self.vinculos.len();
                self.vinculos.retain(|(pasta, m)| !(*pasta == id && tirar.contains(m)));
                let tiradas = antes - self.vinculos.len();
                RespostaFalsa::json(200, &json!({ "pasta_id": id, "tiradas": tiradas }).to_string())
            }
            _ => return None,
        })
    }
}

/// O servidor falso: a lista da *fixture*, os contatos, as três mensagens da direta e as pastas.
struct Servidor {
    http: ServidorHttpFalso,
}

impl Servidor {
    /// `vinculos`: o que já está nas pastas ao começar.
    async fn subir(vinculos: Vec<(i64, i64)>) -> Self {
        let http = ServidorHttpFalso::subir().await;
        let lista = fixtures::ler("conversas-casos.json");
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        let pastas = Arc::new(Mutex::new(Pastas { vinculos }));
        http.despachar(move |r| {
            if let Some(resposta) = pastas.lock().expect("as pastas").responder(r) {
                return Some(resposta);
            }
            match (r.metodo.as_str(), r.caminho()) {
                ("GET", "/api/mensagens") => {
                    let da_direta = r.parametro("conversa").as_deref() == Some("42")
                        && r.parametro("mensagemreferencia").as_deref().is_none_or(|v| v == "0");
                    let lista: Vec<Value> = if da_direta {
                        NO_CHAT.iter().map(|&m| mensagem_json(m, &[])).collect()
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
        });
        Self { http }
    }

    /// Os pedidos `metodo /api/pasta/mensagens`, com o corpo lido: (pasta, mensagens).
    fn pedidos(&self, metodo: &str) -> Vec<(i64, Vec<i64>)> {
        self.http
            .recebidas_em(metodo, "/api/pasta/mensagens")
            .iter()
            .filter_map(|r| r.corpo_texto().and_then(|t| serde_json::from_str::<Value>(t).ok()))
            .filter_map(|corpo| Some((corpo["pasta_id"].as_i64()?, Pastas::ids(&corpo)?)))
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

/// O chat da direta com as três mensagens à vista e as pastas dela lidas.
fn abrir_a_direta(ui: &mut Ui, nucleo: &Nucleo) -> FrmChatComponents {
    let janela = principal(ui);
    if !ui.is_open(janela) {
        ui.show(janela).expect("abre");
        ui.process_posted();
    }
    chat::abrir(ui, nucleo, DIRETA).expect("o chat abre");
    let (c, aberta) = chat::aberto(ui).expect("o chat aberto");
    assert_eq!(aberta, DIRETA);
    ui.process_posted();
    ui.update_layout();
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

/// A linha (a cópia do `pnlMensagem`) da mensagem `id` do chat.
fn linha_no_chat(ui: &Ui, c: &FrmChatComponents, id: i64) -> ComponentId {
    let i = no_chat(ui, c, id).unwrap_or_else(|| panic!("a mensagem {id} à vista"));
    VirtualList::item(ui, c.lstMensagens.id, i).expect("a linha")
}

/// O texto da mensagem `id` (a cópia do `Markdown` à mostra).
fn texto_no_chat(ui: &Ui, c: &FrmChatComponents, id: i64) -> ComponentId {
    let i = no_chat(ui, c, id).unwrap_or_else(|| panic!("a mensagem {id} à vista"));
    [c.mdTextoOutro.id, c.mdTextoPropria.id]
        .into_iter()
        .filter_map(|modelo| VirtualList::part(ui, c.lstMensagens.id, i, modelo))
        .find(|&md| texto_da_bolha(ui, md).is_some())
        .expect("o texto da bolha")
}

/// O vazio da linha `linha`: no recuo da esquerda (fora da bolha, a minha fica à direita e a do
/// Bruno começa depois do recuo), no meio da altura.
fn vazio_da_linha(ui: &Ui, linha: ComponentId) -> PointF {
    let r = ui.absolute_rect(linha).expect("a linha tem lugar");
    PointF::new(r.x + 8.0, r.y + r.height / 2.0)
}

/// O meio de `id`.
fn centro(ui: &Ui, id: ComponentId) -> PointF {
    let r = ui.absolute_rect(id).expect("o componente tem lugar");
    PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0)
}

fn mouse(posicao: PointF, modifiers: Modifiers) -> PointerEvent {
    PointerEvent {
        position: posicao,
        button: PointerButton::Primary,
        modifiers,
        ..PointerEvent::default()
    }
}

fn ctrl() -> Modifiers {
    Modifiers {
        ctrl: true,
        ..Modifiers::default()
    }
}

/// Aperta o botão em `de`, anda até `ate` em passos (com a tela andando entre eles) e, com
/// `durante`, confere algo antes de soltar.
fn arrastar(ui: &mut Ui, de: PointF, ate: PointF, modifiers: Modifiers, durante: impl Fn(&mut Ui)) {
    arrastar_ate(ui, de, move |_| ate, modifiers, durante);
}

/// O [`arrastar`] com o destino lido a cada passo: com o arraste, o "Solte numa pasta" aparece no
/// alto do painel e desce as linhas das pastas, e a pessoa mira onde a pasta está agora.
fn arrastar_ate(ui: &mut Ui, de: PointF, ate: impl Fn(&Ui) -> PointF, modifiers: Modifiers, durante: impl Fn(&mut Ui)) {
    let janela = principal(ui);
    ui.pointer_move(janela, mouse(de, Modifiers::default()));
    ui.pointer_down(janela, mouse(de, modifiers));
    ui.process_posted();
    ui.update_layout();
    const PASSOS: usize = 6;
    for passo in 1..=PASSOS {
        let t = passo as f32 / PASSOS as f32;
        let alvo = ate(ui);
        let ponto = PointF::new(de.x + (alvo.x - de.x) * t, de.y + (alvo.y - de.y) * t);
        ui.pointer_move(janela, mouse(ponto, modifiers));
        ui.process_posted();
        ui.update_layout();
    }
    durante(ui);
    let alvo = ate(ui);
    ui.pointer_up(janela, mouse(alvo, modifiers));
    ui.process_posted();
    ui.update_layout();
}

/// Aperta e solta em `ponto`, sem andar.
fn clicar_em(ui: &mut Ui, ponto: PointF, modifiers: Modifiers) {
    let janela = principal(ui);
    ui.pointer_move(janela, mouse(ponto, Modifiers::default()));
    ui.pointer_down(janela, mouse(ponto, modifiers));
    ui.pointer_up(janela, mouse(ponto, modifiers));
    ui.process_posted();
    ui.update_layout();
}

/// O texto da barra à mostra ("" se ela não está).
fn texto_da_barra(ui: &Ui, c: &FrmChatComponents) -> String {
    selecao::barra(ui, c.form.id)
        .filter(|b| b.form.visible(ui))
        .map(|b| b.lblSelecionadasNoChat.text(ui))
        .unwrap_or_default()
}

/// O painel das pastas aberto, com as três pastas à vista.
fn painel_com_as_pastas(ui: &mut Ui) -> FrmPastasComponents {
    assert!(esperar(ui, |ui| pastas::aberto(ui).is_some()), "o painel abre");
    let (p, _) = pastas::aberto(ui).expect("o painel");
    assert!(
        esperar(ui, |ui| p.lstPastas.visible(ui)
            && VirtualList::visible(ui, p.lstPastas.id).len() == 3),
        "as pastas no painel"
    );
    p
}

/// A linha (o `pnlPasta`) da pasta `nome` no painel.
fn linha_do_painel(ui: &Ui, p: &FrmPastasComponents, nome: &str) -> ComponentId {
    VirtualList::visible(ui, p.lstPastas.id)
        .into_iter()
        .find_map(|i| {
            let row = VirtualList::item(ui, p.lstPastas.id, i)?;
            let rotulo = Label {
                id: ui.find_in(row, "lblNomePasta")?,
            };
            (rotulo.text(ui) == nome).then(|| ui.find_in(row, "pnlPasta"))?
        })
        .unwrap_or_else(|| panic!("a linha de {nome} no painel"))
}

#[test]
fn o_retangulo_ao_lado_das_bolhas_seleciona_o_ctrl_soma_e_o_clique_no_vazio_limpa() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(Vec::new()));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let _conexao = conexao(&rt, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_a_direta(ui, &nucleo);
    assert!(pastas::aberto(ui).is_none(), "sem seleção, o painel fica fechado");

    // Na bolha, o arraste não seleciona (o texto continua selecionável).
    let de = centro(ui, texto_no_chat(ui, &c, 100));
    let ate = centro(ui, texto_no_chat(ui, &c, 102));
    arrastar(ui, de, ate, Modifiers::default(), |_| {});
    deixar_andar(ui);
    assert!(selecao::selecionadas(ui, c.form.id).is_empty(), "da bolha, nada");
    assert!(!c.pnlRetanguloSelecao.visible(ui));

    // Do vazio da 100 ao da 101: as duas, com o retângulo à mostra no meio.
    let de = vazio_da_linha(ui, linha_no_chat(ui, &c, 100));
    let ate = vazio_da_linha(ui, linha_no_chat(ui, &c, 101));
    arrastar(ui, de, ate, Modifiers::default(), |ui| {
        assert!(c.pnlRetanguloSelecao.visible(ui), "o retângulo à mostra");
        let r = ui
            .absolute_rect(c.pnlRetanguloSelecao.id)
            .expect("o retângulo tem lugar");
        assert!(r.height > 0.0, "o retângulo cresce: {r:?}");
    });
    assert!(
        esperar(ui, |ui| texto_da_barra(ui, &c) == "2 selecionadas"),
        "a barra: {:?}",
        texto_da_barra(ui, &c)
    );
    assert_eq!(selecao::selecionadas(ui, c.form.id), [100, 101]);
    assert!(!c.pnlRetanguloSelecao.visible(ui), "soltou, o retângulo some");
    // A primeira seleção abre o painel das pastas.
    painel_com_as_pastas(ui);

    // Com o Ctrl, um retângulo só na 102 soma.
    let linha = linha_no_chat(ui, &c, 102);
    let de = vazio_da_linha(ui, linha);
    let ate = PointF::new(de.x + 40.0, de.y + 2.0);
    arrastar(ui, de, ate, ctrl(), |_| {});
    assert!(esperar(ui, |ui| texto_da_barra(ui, &c) == "3 selecionadas"));
    assert_eq!(selecao::selecionadas(ui, c.form.id), [100, 101, 102]);

    // O fundo da lista (acima das linhas, à esquerda da barra) também começa; sem o Ctrl, a
    // seleção passa a ser só a que o retângulo cruza.
    let lista = ui.absolute_rect(c.lstMensagens.id).expect("a lista tem lugar");
    let primeira = ui.absolute_rect(linha_no_chat(ui, &c, 100)).expect("a linha");
    assert!(
        primeira.y > lista.y + 20.0,
        "com três mensagens, sobra o fundo acima delas"
    );
    let de = PointF::new(lista.x + 8.0, lista.y + 10.0);
    let ate = vazio_da_linha(ui, linha_no_chat(ui, &c, 100));
    arrastar(ui, de, ate, Modifiers::default(), |_| {});
    assert!(esperar(ui, |ui| selecao::selecionadas(ui, c.form.id) == [100]));
    assert!(esperar(ui, |ui| texto_da_barra(ui, &c) == "1 selecionada"));

    // O clique no vazio (sem arrastar) de uma que não está selecionada limpa.
    let ponto = vazio_da_linha(ui, linha_no_chat(ui, &c, 102));
    clicar_em(ui, ponto, Modifiers::default());
    assert!(
        esperar(ui, |ui| texto_da_barra(ui, &c).is_empty()),
        "o clique no vazio limpa"
    );
    assert!(selecao::selecionadas(ui, c.form.id).is_empty());
    assert!(servidor.pedidos("PUT").is_empty(), "nada foi para a pasta");
}

#[test]
fn as_selecionadas_e_a_barra_arrastam_ate_a_pasta_do_painel() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(Vec::new()));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let _conexao = conexao(&rt, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_a_direta(ui, &nucleo);

    // O Ctrl + clique na 100 e na 102: a linha selecionada passa a arrastar.
    for id in [100, 102] {
        let ponto = centro(ui, texto_no_chat(ui, &c, id));
        clicar_em(ui, ponto, ctrl());
    }
    assert!(esperar(ui, |ui| texto_da_barra(ui, &c) == "2 selecionadas"));
    let p = painel_com_as_pastas(ui);
    assert!(
        esperar(ui, |ui| Panel {
            id: linha_no_chat(ui, &c, 100)
        }
        .draggable(ui)),
        "a selecionada arrasta"
    );
    assert!(
        !Panel {
            id: linha_no_chat(ui, &c, 101)
        }
        .draggable(ui),
        "a outra, não"
    );

    // Arrasta a 100 (do vazio da linha dela) até "Receitas": no caminho, "Solte numa pasta" e a
    // pasta destacada; ao soltar, as duas vão para ela, e a seleção acaba.
    let receitas = linha_do_painel(ui, &p, "Receitas");
    let de = vazio_da_linha(ui, linha_no_chat(ui, &c, 100));
    let ate = |ui: &Ui| centro(ui, linha_do_painel(ui, &p, "Receitas"));
    arrastar_ate(ui, de, ate, Modifiers::default(), |ui| {
        let dados = ui.drag_data(principal(ui)).map(str::to_owned);
        assert_eq!(
            dados.as_deref(),
            Some("conversa-mensagens:100,102"),
            "o arraste das selecionadas"
        );
        assert!(p.lblSolteNumaPasta.visible(ui), "Solte numa pasta");
        assert_eq!(Panel { id: receitas }.style(ui), PanelStyle::LinhaPastaSobOArraste);
        let trabalho = linha_do_painel(ui, &p, "Trabalho");
        assert_eq!(Panel { id: trabalho }.style(ui), PanelStyle::LinhaPastaNoArraste);
    });
    assert!(esperar(ui, |_| servidor.pedidos("PUT").len() == 1), "o PUT");
    assert_eq!(servidor.pedidos("PUT"), [(RECEITAS, vec![100, 102])]);
    assert!(
        esperar(ui, |ui| texto_da_barra(ui, &c).is_empty()),
        "deu certo, a seleção acaba"
    );
    assert!(!p.lblSolteNumaPasta.visible(ui));
    assert!(esperar(ui, |ui| Panel {
        id: linha_do_painel(ui, &p, "Receitas")
    }
    .style(ui)
        == PanelStyle::LinhaPasta));

    // A barra também arrasta: a 101 até "Trabalho".
    let ponto = centro(ui, texto_no_chat(ui, &c, 101));
    clicar_em(ui, ponto, ctrl());
    assert!(esperar(ui, |ui| texto_da_barra(ui, &c) == "1 selecionada"));
    let b = selecao::barra(ui, c.form.id).expect("a barra");
    let pilula = ui.absolute_rect(b.pnlSelecaoNoChat.id).expect("a pílula tem lugar");
    let de = PointF::new(pilula.x + 20.0, pilula.y + pilula.height / 2.0);
    let ate = |ui: &Ui| centro(ui, linha_do_painel(ui, &p, "Trabalho"));
    arrastar_ate(ui, de, ate, Modifiers::default(), |_| {});
    assert!(esperar(ui, |_| servidor.pedidos("PUT").len() == 2), "o PUT da barra");
    assert_eq!(servidor.pedidos("PUT")[1], (TRABALHO, vec![101]));
    assert!(esperar(ui, |ui| texto_da_barra(ui, &c).is_empty()));

    // Solto fora das pastas, nada vai.
    let ponto = centro(ui, texto_no_chat(ui, &c, 102));
    clicar_em(ui, ponto, ctrl());
    assert!(esperar(ui, |ui| texto_da_barra(ui, &c) == "1 selecionada"));
    let de = vazio_da_linha(ui, linha_no_chat(ui, &c, 102));
    let ate = vazio_da_linha(ui, linha_no_chat(ui, &c, 100));
    arrastar(ui, de, ate, Modifiers::default(), |_| {});
    deixar_andar(ui);
    assert_eq!(servidor.pedidos("PUT").len(), 2, "fora da pasta, nada");
    assert_eq!(texto_da_barra(ui, &c), "1 selecionada", "a seleção fica");
    assert!(!p.lblSolteNumaPasta.visible(ui));
}

/// A pasta aberta, se houver.
fn aberta(ui: &Ui) -> Option<FrmPastaAbertaComponents> {
    pasta_aberta::aberta(ui).map(|(a, _, _)| a)
}

/// A linha (a cópia do `pnlItemPasta`) da mensagem `id` na pasta aberta, se está à vista.
fn linha_na_pasta(ui: &Ui, a: &FrmPastaAbertaComponents, id: i64) -> Option<ComponentId> {
    let lista = a.lstPasta.id;
    let prefixo = format!("Mensagem {id}:");
    VirtualList::visible(ui, lista).into_iter().find_map(|i| {
        let achou = [a.mdTextoOutraPasta.id, a.mdTextoPropriaPasta.id]
            .into_iter()
            .filter_map(|m| VirtualList::part(ui, lista, i, m))
            .any(|md| texto_da_bolha(ui, md).is_some_and(|t| t.starts_with(&prefixo)));
        achou.then(|| VirtualList::item(ui, lista, i))?
    })
}

#[test]
fn na_pasta_aberta_o_retangulo_seleciona_e_a_pilula_tira_varias() {
    let rt = runtime();
    let ja_na_pasta = NO_CHAT.iter().map(|&m| (RECEITAS, m)).collect();
    let servidor = rt.block_on(Servidor::subir(ja_na_pasta));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let _conexao = conexao(&rt, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let _c = abrir_a_direta(ui, &nucleo);
    pasta_aberta::abrir(ui, &nucleo, DIRETA, RECEITAS).expect("a pasta abre");
    assert!(esperar(ui, |ui| aberta(ui).is_some_and(|a| NO_CHAT
        .iter()
        .all(|&m| linha_na_pasta(ui, &a, m).is_some()))));
    let a = aberta(ui).expect("a pasta aberta");
    let linha = |ui: &Ui, id: i64| linha_na_pasta(ui, &a, id).expect("a linha na pasta");

    // Do vazio da 100 ao da 101: as duas, e a pílula.
    let de = vazio_da_linha(ui, linha(ui, 100));
    let ate = vazio_da_linha(ui, linha(ui, 101));
    arrastar(ui, de, ate, Modifiers::default(), |ui| {
        assert!(a.pnlRetanguloPasta.visible(ui), "o retângulo à mostra na pasta");
    });
    assert!(
        esperar(ui, |ui| a.lytSelecaoPasta.visible(ui)
            && a.lblSelecionadas.text(ui) == "2 selecionadas"),
        "a pílula: {:?}",
        a.lblSelecionadas.text(ui)
    );
    assert!(!a.pnlRetanguloPasta.visible(ui));

    // O clique no vazio limpa.
    let ponto = vazio_da_linha(ui, linha(ui, 102));
    clicar_em(ui, ponto, Modifiers::default());
    assert!(
        esperar(ui, |ui| !a.lytSelecaoPasta.visible(ui)),
        "o clique no vazio limpa"
    );

    // De novo, e com o Ctrl a 102 soma; a pílula tira as três de uma vez.
    let de = vazio_da_linha(ui, linha(ui, 100));
    let ate = vazio_da_linha(ui, linha(ui, 101));
    arrastar(ui, de, ate, Modifiers::default(), |_| {});
    assert!(esperar(ui, |ui| a.lblSelecionadas.text(ui) == "2 selecionadas"));
    let de = vazio_da_linha(ui, linha(ui, 102));
    let ate = PointF::new(de.x + 40.0, de.y + 2.0);
    arrastar(ui, de, ate, ctrl(), |_| {});
    assert!(esperar(ui, |ui| a.lblSelecionadas.text(ui) == "3 selecionadas"));
    assert!(ui.click(a.btnTirarSelecionadas.id));
    assert!(esperar(ui, |_| servidor.pedidos("DELETE").len() == 1), "o DELETE");
    let (pasta_id, mut tiradas) = servidor.pedidos("DELETE").remove(0);
    tiradas.sort_unstable();
    assert_eq!((pasta_id, tiradas), (RECEITAS, NO_CHAT.to_vec()));
    assert!(
        esperar(ui, |ui| !a.lytSelecaoPasta.visible(ui)
            && NO_CHAT.iter().all(|&m| linha_na_pasta(ui, &a, m).is_none())),
        "as três saem da pasta"
    );
}
