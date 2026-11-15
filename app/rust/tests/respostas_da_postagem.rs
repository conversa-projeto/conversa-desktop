//! Teste da 3.18 (`TODO.md`, MSG-22; W `BolhaPostagem.vue` e a faixa do `MessageInput.vue`; K
//! `BolhaPostagem` e `RespostasDaPostagem`): o cartão da postagem com as respostas embaixo dele e a
//! resposta pelo campo de mensagem, no chat sem janela de verdade, com o banco em memória e o
//! servidor e o socket falsos (nada sai da máquina).
//!
//! - o cartão fica no lugar da bolha, na largura da linha: "Postagem · Bruno", o título, a
//!   contagem (sem as ocultas), o selo das novas e as 2 últimas respostas;
//! - o "Ver todas as N" busca todas (`GET /postagem/respostas`, de novo a cada vez que abre), com
//!   a oculta como "Mensagem apagada"; o "Mostrar menos" volta às 2 últimas; aberto, ele só busca
//!   de novo quando o resumo muda (a resposta nova do Bruno, pelo WS 64), não quando a linha volta à
//!   vista;
//! - o "Responder à postagem" põe a faixa "Respondendo à postagem de …" acima do campo e o foco no
//!   campo; a mensagem vai com o `postagem_id`, fica embaixo da postagem (com o relógio) e não
//!   entra no fluxo; quando o servidor aceita, a postagem relida mostra a minha; o × da faixa
//!   devolve a próxima ao fluxo;
//! - a resposta recusada fica com "Não enviada", "Reenviar" e "Apagar".

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::controls::{ScrollAlign, VirtualList};
use aylis::core::{ComponentId, Key, KeyEvent, Modifiers, PointF, PointerEvent, RectF, Ui};
use conversa::generated::{Button, FrmChatComponents, Icon, Label, Layout, Markdown};
use conversa::telas::chat::ligacao as chat;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{ConexaoFalsa, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
/// O tempo em que nada deve sair (a tela já teve as voltas dela).
const QUIETO: Duration = Duration::from_millis(300);
const SENHA: &str = "senha-do-teste-das-respostas";
/// O grupo "Projeto", da *fixture* da lista.
const GRUPO: i64 = 44;
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;
/// A postagem do Bruno no grupo.
const POSTAGEM: i64 = 200;
/// O primeiro id que o servidor dá às que chegam.
const PRIMEIRO_ID: i64 = 300;
/// O motivo do 403 (o texto do servidor).
const MOTIVO: &str = "Você não tem permissão para: enviar mensagens.";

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

/// Como o servidor falso responde ao `PUT /mensagem`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Modo {
    /// Grava e devolve a linha crua.
    Aceitar,
    /// Grava e devolve depois de 400 ms (o teste vê a minha na fila antes).
    Lento,
    /// O 403 de permissão, sem gravar.
    Recusar,
    /// Não grava e só responde depois de um minuto (a foto da que ainda sai, com o relógio).
    Parado,
}

/// O que o servidor guarda: as respostas da postagem (a 201 oculta) e as mensagens do fluxo.
struct Guardado {
    modo: Modo,
    respostas: Vec<serde_json::Value>,
    fluxo: Vec<serde_json::Value>,
}

/// O servidor falso: a lista da *fixture*, os contatos, o grupo com a postagem do Bruno (o resumo
/// contado das respostas), o `GET /postagem/respostas` e o `PUT /mensagem`, que grava a resposta
/// (com o `postagem_id`) ou a mensagem do fluxo.
struct Servidor {
    http: ServidorHttpFalso,
    guardado: Arc<Mutex<Guardado>>,
}

impl Servidor {
    async fn subir(modo: Modo) -> Self {
        let http = ServidorHttpFalso::subir().await;
        let mut apagada = mensagem(201, BRUNO, "Bruno", "Resposta 201");
        apagada["excluida_em"] = "2026-11-13T14:05:00.000Z".into();
        let respostas = vec![
            resposta(apagada),
            resposta(mensagem(202, BRUNO, "Bruno", "Resposta 202")),
            resposta(mensagem(203, BRUNO, "Bruno", "Resposta 203")),
            resposta(mensagem(204, BRUNO, "Bruno", "Resposta 204")),
        ];
        let guardado = Arc::new(Mutex::new(Guardado {
            modo,
            respostas,
            fluxo: Vec::new(),
        }));
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        http.despachar({
            let guardado = Arc::clone(&guardado);
            move |r| {
                let mut g = guardado.lock().unwrap_or_else(PoisonError::into_inner);
                match (r.metodo.as_str(), r.caminho()) {
                    ("PUT", "/api/mensagem") => {
                        match g.modo {
                            Modo::Recusar => {
                                return Some(RespostaFalsa::json(
                                    403,
                                    &serde_json::json!({ "error": MOTIVO }).to_string(),
                                ));
                            }
                            Modo::Parado => {
                                return Some(RespostaFalsa::json(200, "{}").com_atraso(Duration::from_secs(60)));
                            }
                            Modo::Aceitar | Modo::Lento => {}
                        }
                        let corpo: serde_json::Value =
                            serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("o corpo é JSON");
                        let texto = corpo["conteudos"][0]["conteudo"].as_str().unwrap_or_default().to_owned();
                        let id = PRIMEIRO_ID + (g.respostas.len() + g.fluxo.len()) as i64;
                        let nova = mensagem(id, EU, "Ana", &texto);
                        if corpo["postagem_id"] == POSTAGEM {
                            g.respostas.push(resposta(nova));
                        } else {
                            assert!(corpo["postagem_id"].is_null(), "outra postagem: {corpo}");
                            g.fluxo.push(nova);
                        }
                        let linha = RespostaFalsa::json(
                            200,
                            &format!(
                                r#"{{"id":{id},"usuario_id":{EU},"conversa_id":{GRUPO},"inserida":"2026-11-13T14:30:00.000Z","alterada":null,"visivel_em":null,"excluida_em":null,"excluida_por":null,"mensagem_referencia":null}}"#
                            ),
                        );
                        Some(if g.modo == Modo::Lento {
                            linha.com_atraso(Duration::from_millis(400))
                        } else {
                            linha
                        })
                    }
                    ("GET", "/api/mensagens") if r.parametro("conversa").as_deref() == Some("44") => {
                        let referencia = r.parametro("mensagemreferencia").and_then(|v| v.parse::<i64>().ok());
                        let lista: Vec<serde_json::Value> = match referencia {
                            Some(POSTAGEM) => vec![postagem(&g.respostas)],
                            Some(id) if id > 0 => g.fluxo.iter().filter(|m| m["id"] == id).cloned().collect(),
                            _ => std::iter::once(postagem(&g.respostas)).chain(g.fluxo.iter().cloned()).collect(),
                        };
                        Some(RespostaFalsa::json(200, &serde_json::Value::from(lista).to_string()))
                    }
                    ("GET", "/api/postagem/respostas") => {
                        assert_eq!(r.parametro("id").as_deref(), Some("200"), "só a postagem");
                        // A resposta de outra postagem, que o servidor não manda: o cliente a deixa
                        // de fora (defesa).
                        let mut de_outra = mensagem(299, BRUNO, "Bruno", "De outra postagem");
                        de_outra["postagem_id"] = 290.into();
                        let lista: Vec<serde_json::Value> =
                            g.respostas.iter().cloned().chain(std::iter::once(de_outra)).collect();
                        Some(RespostaFalsa::json(200, &serde_json::Value::from(lista).to_string()))
                    }
                    ("POST", "/api/postagem/visualizar") => Some(RespostaFalsa::json(200, r#"{"vistas":0}"#)),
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

    fn modo(&self, modo: Modo) {
        self.guardado.lock().unwrap_or_else(PoisonError::into_inner).modo = modo;
    }

    /// `quantas` mensagens do Bruno no fluxo do grupo, depois da postagem (ids a partir de 100).
    fn por_no_fluxo(&self, quantas: i64) {
        let mut g = self.guardado.lock().unwrap_or_else(PoisonError::into_inner);
        g.fluxo
            .extend((100..100 + quantas).map(|id| mensagem(id, BRUNO, "Bruno", &format!("Mensagem {id}"))));
    }

    /// O Bruno responde à postagem (o servidor guarda; o WS 64 é com o teste).
    fn bruno_responde(&self, id: i64, texto: &str) {
        let mut g = self.guardado.lock().unwrap_or_else(PoisonError::into_inner);
        g.respostas.push(resposta(mensagem(id, BRUNO, "Bruno", texto)));
    }

    /// Os corpos dos `PUT /mensagem` que chegaram, na ordem (os recusados também).
    fn enviados(&self) -> Vec<serde_json::Value> {
        self.http
            .recebidas_em("PUT", "/api/mensagem")
            .iter()
            .map(|r| serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("JSON"))
            .collect()
    }

    /// Quantas vezes as respostas da postagem foram buscadas.
    fn buscas(&self) -> usize {
        self.http.recebidas_em("GET", "/api/postagem/respostas").len()
    }
}

/// Uma mensagem de texto do grupo, vista, no formato do `GET /mensagens`.
fn mensagem(id: i64, remetente_id: i64, nome: &str, texto: &str) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "remetente_id": remetente_id,
        "remetente": nome,
        "conversa_id": GRUPO,
        "inserida": format!("2026-11-13T14:{:02}:00.000Z", id % 60),
        "recebida": true,
        "visualizada": true,
        "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": texto}],
    })
}

/// A `mensagem` como resposta da postagem.
fn resposta(mut mensagem: serde_json::Value) -> serde_json::Value {
    mensagem["postagem_id"] = POSTAGEM.into();
    mensagem
}

/// A postagem do Bruno com o resumo das `respostas` (§10.15): a contagem sem as ocultas, uma não
/// lida (a 204, enquanto ninguém respondeu) e as 2 últimas, ocultas ou não.
fn postagem(respostas: &[serde_json::Value]) -> serde_json::Value {
    let visiveis = respostas.iter().filter(|r| r["excluida_em"].is_null()).count();
    let ultimas: Vec<serde_json::Value> = respostas.iter().rev().take(2).rev().cloned().collect();
    let mut postagem = mensagem(POSTAGEM, BRUNO, "Bruno", "Reunião na sexta às 10h");
    postagem["inserida"] = "2026-11-13T13:00:00.000Z".into();
    postagem["postagem"] = serde_json::json!({
        "titulo": "Aviso",
        "respostas": visiveis,
        "nao_lidas": if respostas.len() == 4 { 1 } else { 0 },
        "ultimas": ultimas,
    });
    postagem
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
    while !nucleo.conversas().atuais().iter().any(|c| c.id == GRUPO) {
        assert!(inicio.elapsed() < PRAZO, "o grupo na lista");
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

/// As voltas da tela por [`QUIETO`]: o que tinha de sair, saiu.
fn sossegar(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < QUIETO {
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// O app com a janela principal e o chat do grupo aberto, com a postagem à mostra.
fn abrir_o_grupo(nucleo: &Nucleo) -> (aylis::Application, ComponentId, FrmChatComponents) {
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, nucleo, GRUPO).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    let lista = c.lstMensagens.id;
    assert!(
        esperar(ui, |ui| c.lstMensagens.item_count(ui) == 1
            && VirtualList::visible(ui, lista).contains(&0)
            && a_mostra(ui, &c, c.pnlPostagem.id)),
        "a postagem à mostra"
    );
    (app, principal, c)
}

/// Na linha da postagem (a 0), a cópia de `modelo`.
fn parte(ui: &Ui, c: &FrmChatComponents, modelo: ComponentId) -> ComponentId {
    VirtualList::part(ui, c.lstMensagens.id, 0, modelo).expect("a parte da linha")
}

/// A cópia de `modelo` na linha da postagem está à mostra.
fn a_mostra(ui: &Ui, c: &FrmChatComponents, modelo: ComponentId) -> bool {
    VirtualList::part(ui, c.lstMensagens.id, 0, modelo).is_some_and(|id| ui.control(id).is_some_and(|cb| cb.visible()))
}

fn rotulo(ui: &Ui, c: &FrmChatComponents, modelo: ComponentId) -> String {
    Label {
        id: parte(ui, c, modelo),
    }
    .text(ui)
}

fn botao(ui: &Ui, c: &FrmChatComponents, modelo: ComponentId) -> Button {
    Button {
        id: parte(ui, c, modelo),
    }
}

/// Em `copia` (uma linha de resposta do cartão), a peça que corresponde a `peca` do modelo da
/// linha de resposta: o mesmo caminho pelos índices dos filhos.
fn peca(ui: &Ui, c: &FrmChatComponents, peca: ComponentId, copia: ComponentId) -> ComponentId {
    let modelo = c.lytRespostaPostagem.id;
    let mut caminho = Vec::new();
    let mut atual = peca;
    while atual != modelo {
        let pai = ui.parent(atual).expect("a peça é do modelo");
        caminho.push(ui.children(pai).iter().position(|&f| f == atual).expect("filho"));
        atual = pai;
    }
    caminho.iter().rev().fold(copia, |em, &i| ui.children(em)[i])
}

/// As linhas de resposta à mostra no cartão.
fn linhas_das_respostas(ui: &Ui, c: &FrmChatComponents) -> Vec<ComponentId> {
    let modelo = parte(ui, c, c.lytRespostaPostagem.id);
    ui.children(parte(ui, c, c.lytRespostasPostagem.id))
        .iter()
        .copied()
        .filter(|&id| id != modelo && ui.control(id).is_some_and(|cb| cb.visible()))
        .collect()
}

/// As respostas à mostra no cartão, como "Nome: conteúdo" (a oculta, "Nome: Mensagem apagada").
fn respostas(ui: &Ui, c: &FrmChatComponents) -> Vec<String> {
    linhas_das_respostas(ui, c)
        .into_iter()
        .map(|linha| {
            let nome = Label {
                id: peca(ui, c, c.lblNomeResposta.id, linha),
            }
            .text(ui);
            let apagada = Label {
                id: peca(ui, c, c.lblApagadaResposta.id, linha),
            };
            let conteudo = if apagada.visible(ui) {
                apagada.text(ui)
            } else {
                Markdown {
                    id: peca(ui, c, c.mdTextoResposta.id, linha),
                }
                .text(ui)
            };
            format!("{nome}: {conteudo}")
        })
        .collect()
}

/// A última linha de resposta está saindo (o relógio) ou falhou (a linha "Não enviada").
fn a_ultima(ui: &Ui, c: &FrmChatComponents) -> (bool, bool) {
    let linha = *linhas_das_respostas(ui, c).last().expect("uma resposta");
    let enviando = Icon {
        id: peca(ui, c, c.icoEnviandoResposta.id, linha),
    }
    .visible(ui);
    let falhou = Layout {
        id: peca(ui, c, c.lytFalhaResposta.id, linha),
    }
    .visible(ui);
    (enviando, falhou)
}

fn lugar(ui: &Ui, id: ComponentId) -> RectF {
    ui.absolute_rect(id).expect("o controle tem lugar")
}

/// O clique (descer e subir) no meio do controle, como a pessoa faria.
fn clicar(ui: &mut Ui, form: ComponentId, id: ComponentId) {
    let r = lugar(ui, id);
    let evento = PointerEvent {
        position: PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0),
        click_count: 1,
        ..Default::default()
    };
    ui.pointer_down(form, evento);
    ui.pointer_up(form, evento);
    ui.process_posted();
}

/// Digita no campo (que fica com o foco) e manda com o Enter.
fn mandar(ui: &mut Ui, form: ComponentId, c: &FrmChatComponents, texto: &str) {
    ui.set_focus(c.memMensagem.id);
    ui.text_input(form, texto);
    ui.process_posted();
    ui.key_down(
        form,
        KeyEvent {
            key: Key::Enter,
            modifiers: Modifiers::default(),
            ..KeyEvent::default()
        },
    );
    ui.process_posted();
}

#[test]
fn o_cartao_mostra_a_postagem_e_o_ver_todas_traz_todas_as_respostas() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(Modo::Aceitar));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let (mut app, principal, c) = abrir_o_grupo(&nucleo);
    let ui = &mut app.ui;

    // O cartão no lugar da bolha, na largura da linha, sem o nome acima dele.
    assert!(!a_mostra(ui, &c, c.pnlBolhaOutro.id), "a bolha comum fica escondida");
    assert!(!a_mostra(ui, &c, c.lblRemetente.id), "o cartão diz de quem é");
    // A largura dos itens menos o padding da linha (16 de cada lado, no form).
    let cartao = lugar(ui, parte(ui, &c, c.pnlPostagem.id));
    let linha = VirtualList::item_extent(ui, c.lstMensagens.id) - 32.0;
    assert!(
        (cartao.width - linha).abs() < 1.0,
        "na largura da linha: {cartao:?} em {linha}"
    );
    assert_eq!(rotulo(ui, &c, c.lblAutorPostagem.id), "· Bruno");
    assert_eq!(rotulo(ui, &c, c.lblTituloPostagem.id), "Aviso");
    assert_eq!(rotulo(ui, &c, c.lblContagemPostagem.id), "3 respostas", "sem a oculta");
    assert!(a_mostra(ui, &c, c.pnlNovasPostagem.id));
    assert_eq!(rotulo(ui, &c, c.lblNovasPostagem.id), "1 nova");
    let ver_todas = botao(ui, &c, c.btnVerTodasPostagem.id);
    assert!(ver_todas.visible(ui));
    assert_eq!(ver_todas.text(ui), "Ver todas as 3");
    assert_eq!(respostas(ui, &c), ["Bruno: Resposta 203", "Bruno: Resposta 204"]);
    assert_eq!(servidor.buscas(), 0, "fechado, nada é buscado");

    // "Ver todas": todas, com a oculta como "Mensagem apagada".
    clicar(ui, principal, ver_todas.id);
    assert!(
        esperar(ui, |ui| respostas(ui, &c).len() == 4),
        "todas: {:?}",
        respostas(ui, &c)
    );
    assert_eq!(
        respostas(ui, &c),
        [
            "Bruno: Mensagem apagada",
            "Bruno: Resposta 202",
            "Bruno: Resposta 203",
            "Bruno: Resposta 204"
        ]
    );
    assert_eq!(ver_todas.text(ui), "Mostrar menos");
    sossegar(ui);
    assert_eq!(servidor.buscas(), 1, "uma busca só");
    // A linha cresceu com elas: o "Responder" continua embaixo das respostas.
    let ultima = *linhas_das_respostas(ui, &c).last().expect("a última");
    let responder = parte(ui, &c, c.btnResponderPostagem.id);
    assert!(lugar(ui, responder).y >= lugar(ui, ultima).y + lugar(ui, ultima).height - 0.5);

    // "Mostrar menos": as 2 últimas; abrir de novo busca de novo (W `alternarTodas`).
    clicar(ui, principal, ver_todas.id);
    assert!(esperar(ui, |ui| respostas(ui, &c).len() == 2), "as 2 últimas");
    assert_eq!(ver_todas.text(ui), "Ver todas as 3");
    clicar(ui, principal, ver_todas.id);
    assert!(esperar(ui, |_| servidor.buscas() == 2), "abrir de novo busca de novo");
    assert!(esperar(ui, |ui| respostas(ui, &c).len() == 4), "todas de novo");
}

#[test]
fn responder_poe_a_faixa_e_a_resposta_fica_embaixo_da_postagem_fora_do_fluxo() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(Modo::Lento));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let (mut app, principal, c) = abrir_o_grupo(&nucleo);
    let ui = &mut app.ui;

    // "Responder à postagem": a faixa acima do campo, o botão marcado e o foco no campo.
    assert!(!c.pnlRespondendoPostagem.visible(ui));
    let responder = botao(ui, &c, c.btnResponderPostagem.id);
    assert_eq!(responder.text(ui), "Responder à postagem");
    clicar(ui, principal, responder.id);
    assert!(esperar(ui, |ui| c.pnlRespondendoPostagem.visible(ui)), "a faixa");
    assert_eq!(c.lblRespondendoPostagem.text(ui), "Respondendo à postagem de Bruno");
    assert_eq!(c.lblResumoRespondendo.text(ui), "Aviso", "o título da postagem");
    assert!(
        esperar(ui, |ui| responder.text(ui) == "Respondendo no campo de mensagem"),
        "o botão marcado"
    );
    assert!(responder.checked(ui));
    assert_eq!(ui.focused(principal), Some(c.memMensagem.id), "o foco no campo");
    let campo = lugar(ui, c.memMensagem.id);
    let faixa = lugar(ui, c.pnlRespondendoPostagem.id);
    assert!(faixa.y + faixa.height <= campo.y + 0.5, "a faixa acima do campo");

    // A resposta vai com o `postagem_id`, fica embaixo da postagem com o relógio e não entra no
    // fluxo; a faixa sai.
    mandar(ui, principal, &c, "Estou dentro");
    assert!(esperar(ui, |ui| !c.pnlRespondendoPostagem.visible(ui)), "a faixa sai");
    assert!(
        esperar(ui, |ui| respostas(ui, &c).last().map(String::as_str)
            == Some("Você: Estou dentro")),
        "a minha embaixo da postagem: {:?}",
        respostas(ui, &c)
    );
    assert_eq!(a_ultima(ui, &c), (true, false), "saindo, com o relógio");
    assert_eq!(c.lstMensagens.item_count(ui), 1, "fora do fluxo do chat");
    assert_eq!(responder.text(ui), "Responder à postagem");
    assert!(!responder.checked(ui));
    assert!(esperar(ui, |_| servidor.enviados().len() == 1), "o PUT");
    assert_eq!(servidor.enviados()[0]["postagem_id"], POSTAGEM);

    // Aceita: a postagem relida conta a minha e a mostra entre as 2 últimas, sem o relógio.
    assert!(
        esperar(ui, |ui| rotulo(ui, &c, c.lblContagemPostagem.id) == "4 respostas"),
        "a postagem relida"
    );
    assert_eq!(respostas(ui, &c), ["Bruno: Resposta 204", "Você: Estou dentro"]);
    assert_eq!(a_ultima(ui, &c), (false, false));
    assert_eq!(c.lstMensagens.item_count(ui), 1);

    // O × da faixa: a próxima volta ao fluxo.
    clicar(ui, principal, responder.id);
    assert!(
        esperar(ui, |ui| c.pnlRespondendoPostagem.visible(ui)),
        "a faixa de novo"
    );
    clicar(ui, principal, c.btnNaoResponderPostagem.id);
    assert!(
        esperar(ui, |ui| !c.pnlRespondendoPostagem.visible(ui)),
        "o × tira a faixa"
    );
    assert!(esperar(ui, |ui| responder.text(ui) == "Responder à postagem"));
    mandar(ui, principal, &c, "Esta vai para o fluxo");
    assert!(esperar(ui, |ui| c.lstMensagens.item_count(ui) == 2), "no fluxo do chat");
    assert!(esperar(ui, |_| servidor.enviados().len() == 2), "o PUT");
    assert!(servidor.enviados()[1]["postagem_id"].is_null(), "sem a postagem");
    assert_eq!(respostas(ui, &c).len(), 2, "o cartão continua igual");
}

#[test]
fn a_resposta_recusada_fica_com_nao_enviada_reenviar_e_apagar() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(Modo::Recusar));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let (mut app, principal, c) = abrir_o_grupo(&nucleo);
    let ui = &mut app.ui;
    let responder = botao(ui, &c, c.btnResponderPostagem.id);

    // A recusada: o motivo acima do campo e a minha com "Não enviada", embaixo da postagem.
    clicar(ui, principal, responder.id);
    mandar(ui, principal, &c, "Nao vai");
    assert!(
        esperar(ui, |ui| c.bnrErroCampo.visible(ui)
            && respostas(ui, &c).last().map(String::as_str) == Some("Você: Nao vai")
            && a_ultima(ui, &c) == (false, true)),
        "a recusa na tela: {:?}",
        respostas(ui, &c)
    );
    assert_eq!(c.bnrErroCampo.title(ui), MOTIVO);
    sossegar(ui);
    assert_eq!(servidor.enviados().len(), 1, "o 403 não repete sozinho");

    // "Reenviar": vai de novo, agora aceita, e a postagem relida a mostra.
    servidor.modo(Modo::Aceitar);
    let linha = *linhas_das_respostas(ui, &c).last().expect("a recusada");
    clicar(ui, principal, peca(ui, &c, c.btnReenviarResposta.id, linha));
    assert!(
        esperar(ui, |ui| rotulo(ui, &c, c.lblContagemPostagem.id) == "4 respostas"),
        "a que foi"
    );
    assert_eq!(respostas(ui, &c), ["Bruno: Resposta 204", "Você: Nao vai"]);
    assert_eq!(a_ultima(ui, &c), (false, false));
    assert_eq!(servidor.enviados().len(), 2);
    assert!(servidor.enviados().iter().all(|e| e["postagem_id"] == POSTAGEM));

    // Outra recusada; o "Apagar" a tira (sem mandar nada).
    servidor.modo(Modo::Recusar);
    clicar(ui, principal, responder.id);
    mandar(ui, principal, &c, "Esta sai");
    assert!(
        esperar(ui, |ui| respostas(ui, &c).len() == 3
            && a_ultima(ui, &c) == (false, true)),
        "a outra recusada"
    );
    let linha = *linhas_das_respostas(ui, &c).last().expect("a recusada");
    clicar(ui, principal, peca(ui, &c, c.btnApagarResposta.id, linha));
    assert!(esperar(ui, |ui| respostas(ui, &c).len() == 2), "a apagada saiu");
    sossegar(ui);
    assert_eq!(servidor.enviados().len(), 3, "o \"Apagar\" não manda nada");
    assert_eq!(c.lstMensagens.item_count(ui), 1, "nada entrou no fluxo");
}

/// Com o "Ver todas" aberto, a busca é uma por resumo (K `LaunchedEffect(verTodas, respostas,
/// ultimas.lastOrNull()?.id)`): a linha que sai da vista e volta não busca de novo; a resposta nova
/// do Bruno (WS 64) relê a postagem, e o cartão aberto busca uma vez, com ela.
#[test]
fn com_o_ver_todas_aberto_so_a_resposta_nova_busca_de_novo() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(Modo::Aceitar));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let ws = conexao(&rt, &socket);
    servidor.por_no_fluxo(30);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, &nucleo, GRUPO).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    let lista = c.lstMensagens.id;
    assert!(
        esperar(ui, |ui| c.lstMensagens.item_count(ui) == 31),
        "a postagem e o fluxo"
    );
    VirtualList::scroll_to_item(ui, lista, 0, ScrollAlign::Start, 0.0);
    assert!(
        esperar(ui, |ui| a_mostra(ui, &c, c.pnlPostagem.id)),
        "a postagem no alto"
    );
    clicar(ui, principal, botao(ui, &c, c.btnVerTodasPostagem.id).id);
    assert!(
        esperar(ui, |ui| respostas(ui, &c).len() == 4),
        "todas, sem a de outra postagem: {:?}",
        respostas(ui, &c)
    );
    sossegar(ui);
    assert_eq!(servidor.buscas(), 1);

    // Até o fim e de volta: a linha da postagem é preenchida de novo, aberta, sem outra busca.
    VirtualList::scroll_to_item(ui, lista, 30, ScrollAlign::End, 0.0);
    assert!(
        esperar(ui, |ui| !VirtualList::visible(ui, lista).contains(&0)),
        "a postagem fora da vista"
    );
    VirtualList::scroll_to_item(ui, lista, 0, ScrollAlign::Start, 0.0);
    assert!(
        esperar(ui, |ui| VirtualList::visible(ui, lista).contains(&0)
            && a_mostra(ui, &c, c.pnlPostagem.id)
            && respostas(ui, &c).len() == 4),
        "a postagem de volta, aberta"
    );
    sossegar(ui);
    assert_eq!(servidor.buscas(), 1, "o mesmo resumo não busca de novo");

    // O Bruno responde: o WS 64 relê a postagem (outro resumo), e o cartão aberto busca de novo.
    servidor.bruno_responde(205, "Resposta 205");
    ws.enviar(&format!(
        r#"{{"tipo":64,"conversa_id":{GRUPO},"postagem_id":{POSTAGEM},"usuario_id":{BRUNO}}}"#
    ));
    assert!(
        esperar(ui, |ui| respostas(ui, &c).last().map(String::as_str)
            == Some("Bruno: Resposta 205")),
        "a nova no cartão aberto: {:?}",
        respostas(ui, &c)
    );
    assert_eq!(respostas(ui, &c).len(), 5, "todas, com a nova");
    assert_eq!(rotulo(ui, &c, c.lblContagemPostagem.id), "4 respostas");
    sossegar(ui);
    assert_eq!(servidor.buscas(), 2, "uma busca pelo resumo novo");
}

/// A pasta das fotos: `CONVERSA_FOTOS` ou `target/fotos` na raiz do *workspace*.
fn pasta_das_fotos() -> std::path::PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// As fotos do cartão, desenhadas pelo renderizador da janela, fora da tela, com os servidores
/// falsos (para a comparação visual, 👤): o cartão com as 2 últimas e o selo; e o cartão com o
/// "Ver todas" aberto (a oculta como "Mensagem apagada"), a minha resposta saindo (o relógio), o
/// "Responder" marcado e a faixa acima do campo. Não roda com os outros testes:
/// `cargo test -p conversa --test respostas_da_postagem fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_da_postagem() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(Modo::Parado));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    let principal = h.ui.find_path("frmPrincipal").expect("form principal");
    chat::abrir(&mut h.ui, &nucleo, GRUPO).expect("o chat abre");
    let c = chat::aberto(&h.ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(
        esperar(&mut h.ui, |ui| c.lstMensagens.item_count(ui) == 1
            && a_mostra(ui, &c, c.pnlPostagem.id)),
        "a postagem"
    );
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    let fotografar = |h: &mut aylis::headless::Headless, nome: &str| {
        for _ in 0..20 {
            h.ui.process_posted();
            h.settle();
            std::thread::sleep(Duration::from_millis(5));
        }
        // A transição de cor do tema (a do botão que acabou de ficar marcado) começa na primeira
        // pintura depois da mudança, e o relógio do Headless só anda pelo advance: uma pintura
        // para começar, o relógio adiante e a foto com a cor de chegada.
        let _ = h.render_png();
        h.advance(1.0);
        let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
        std::fs::write(fotos.join(nome), png).expect("a foto gravada");
    };
    fotografar(&mut h, "chat-postagem.png");

    let ui = &mut h.ui;
    clicar(ui, principal, botao(ui, &c, c.btnVerTodasPostagem.id).id);
    assert!(esperar(ui, |ui| respostas(ui, &c).len() == 4), "todas");
    let responder = botao(ui, &c, c.btnResponderPostagem.id);
    clicar(ui, principal, responder.id);
    mandar(ui, principal, &c, "Estou dentro, levo o projetor");
    assert!(
        esperar(ui, |ui| respostas(ui, &c).len() == 5
            && a_ultima(ui, &c) == (true, false)),
        "a minha saindo"
    );
    clicar(ui, principal, responder.id);
    assert!(esperar(ui, |ui| c.pnlRespondendoPostagem.visible(ui)), "a faixa");
    // Fora do botão, para a foto mostrar o marcado, não o mouse em cima.
    h.leave();
    fotografar(&mut h, "chat-postagem-respostas.png");
}

/// A faixa da postagem e a da citação (7.4) nunca ficam juntas (K `responder` tira a da postagem;
/// W `responderPostagem` tira a `mensagemRespondendo`): uma tira a outra, e a mensagem vai só com
/// a última escolhida.
#[test]
fn a_faixa_da_postagem_e_a_da_citacao_nunca_ficam_juntas() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(Modo::Aceitar));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let (mut app, principal, c) = abrir_o_grupo(&nucleo);
    let ui = &mut app.ui;
    let responder_a_postagem = botao(ui, &c, c.btnResponderPostagem.id);
    clicar(ui, principal, responder_a_postagem.id);
    assert!(
        esperar(ui, |ui| c.pnlRespondendoPostagem.visible(ui)),
        "a faixa da postagem"
    );

    // O "Responder" do menu do cartão (o clique direito nele): a citação tira a faixa da postagem.
    let cartao = lugar(ui, parte(ui, &c, c.pnlPostagem.id));
    let direito = PointerEvent {
        position: PointF::new(cartao.x + 12.0, cartao.y + 10.0),
        button: aylis::core::PointerButton::Secondary,
        click_count: 1,
        ..Default::default()
    };
    ui.pointer_down(principal, direito);
    ui.pointer_up(principal, direito);
    ui.process_posted();
    assert!(
        esperar(ui, |ui| aylis::controls::Popover::is_open(ui, c.popAcoesMensagem.id)),
        "o menu do cartão"
    );
    assert!(ui.click(c.btnResponderMensagem.id));
    ui.process_posted();
    assert!(
        esperar(ui, |ui| c.pnlRespondendoMensagem.visible(ui)
            && !c.pnlRespondendoPostagem.visible(ui)),
        "só a faixa da citação"
    );
    assert_eq!(c.lblRespondendoMensagem.text(ui), "Bruno");
    assert_eq!(c.lblResumoRespondendoMensagem.text(ui), "Reunião na sexta às 10h");

    // "Responder à postagem" de novo: a faixa da postagem tira a da citação.
    clicar(ui, principal, responder_a_postagem.id);
    assert!(
        esperar(ui, |ui| c.pnlRespondendoPostagem.visible(ui)
            && !c.pnlRespondendoMensagem.visible(ui)),
        "só a faixa da postagem"
    );
    mandar(ui, principal, &c, "Na sexta, então");
    assert!(esperar(ui, |_| servidor.enviados().len() == 1), "o PUT");
    let enviada = &servidor.enviados()[0];
    assert_eq!(enviada["postagem_id"], POSTAGEM, "{enviada}");
    assert!(enviada["mensagem_referencia"].is_null(), "sem a citação: {enviada}");
}
