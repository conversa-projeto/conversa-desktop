//! O chat da chamada (TODO 6.21, FC-719, CHA-18; 6.24, FC-723, CHA-24; 6.29, FC-727, CHA-26; W
//! `ChatChamada.vue`, `ChatDaChamada.vue`, `BolhaChamada.vue`, `ChamadaHistorico.vue`), sem
//! janela: o gerenciador do núcleo com a mídia falsa, o toque sobre o `LacoFalso` (nada toca) e o
//! servidor e o socket falsos (nenhuma chamada nem mensagem de verdade).
//!
//! - na ativa, a pílula do chat abre o painel ao lado, sem pedir nada ao servidor; sem o grupo, o
//!   texto do web e o campo;
//! - o **primeiro envio** cria o grupo (`PUT /chamada/chat {id}`, um só) e abre no painel o
//!   próprio chat do app (o `frmChat`), por onde a mensagem vai (`PUT /mensagem` no grupo);
//! - o WS 57 `{acao:"chat"}` de quem criou, com o painel aberto, abre o chat sem o `PUT`;
//! - fechar o painel solta o chat e a janela volta à largura; o fim da chamada também o solta;
//! - a bolha da ligação com o `chat_chamada_id` e a linha do histórico com o `conversa_chat_id`
//!   mostram o "Ver chat da chamada", que expande o chat dentro da bolha e da linha, só para ler
//!   (a linha cresce; "Esconder o chat da chamada" volta), com "Ninguém escreveu no chat da
//!   chamada." no vazio e "Abrir o chat completo"; sem o identificador, nada (registro
//!   `2026-11-28-30`). A janela só de leitura de antes continua (o último teste).

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, Ui};
use conversa::generated::{Button, ButtonStyle, FrmChamadaRecebida, FrmChamandoComponents, FrmChat, FrmPrincipal};
use conversa::telas::chamada::{chamando, chat as chat_da_chamada, ligacao, usar_o_gerenciador};
use conversa::telas::chamadas::ligacao as historico;
use conversa::telas::chat::ligacao as chat;
use conversa::telas::chat_da_ligacao::ligacao as chat_da_ligacao;
use conversa_banco::Banco;
use conversa_chamada::falsos::{Diario, MidiaFalsa};
use conversa_chamada::{FaseChamada, GerenciadorChamadas, ToqueDoComputador};
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_midia::LacoFalso;
use conversa_modelo::RelogioDoSistema;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, EstadoConexao};
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{
    ConexaoFalsa, RequisicaoRecebida, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia,
};

const PRAZO: Duration = Duration::from_secs(10);
/// O bastante para algo que não devia acontecer aparecer.
const QUIETO: Duration = Duration::from_millis(400);
const SENHA: &str = "senha-do-teste-do-chat-da-chamada";
const RECEBIDA_DO_BRUNO: &str = r#"{"tipo":51,"chamada_id":20,"usuario_id":8}"#;
const CHAT: &str = "/api/chamada/chat";
/// O grupo do chat da chamada (o `15` do `conversas-atuais.json`, "Ana Souza, Bruno Lima").
const GRUPO: i64 = 15;
/// A direta com o Bruno, onde está a bolha da ligação com o `chat_chamada_id` 15.
const DIRETA: i64 = 42;

fn travar<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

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

/// As mensagens da direta 42 com a 1180 só com o conteúdo da ligação (no fixture ela leva também
/// a localização e o áudio, e aí é uma bolha comum, sem as peças da chamada).
fn so_a_ligacao(fixture: &str) -> String {
    let mut lista: serde_json::Value = serde_json::from_str(fixture).expect("o fixture");
    for m in lista.as_array_mut().into_iter().flatten() {
        if m["id"] == 1180
            && let Some(conteudos) = m["conteudos"].as_array_mut()
        {
            conteudos.retain(|c| c["tipo"] == 6);
        }
    }
    lista.to_string()
}

/// O servidor falso:as conversas da conta (com o grupo 15 e a direta 42), as mensagens da direta
/// (a bolha da ligação), o grupo vazio, os dados da chamada 20 do Bruno, as ações da chamada, o
/// `PUT /chamada/chat` (o grupo 15) e o envio. `falhar_o_chat` faz o `PUT /chamada/chat` falhar.
fn servidor(rt: &tokio::runtime::Runtime) -> (ServidorHttpFalso, Arc<Mutex<bool>>, Arc<Mutex<String>>) {
    let http = rt.block_on(ServidorHttpFalso::subir());
    let falhar_o_chat = Arc::new(Mutex::new(false));
    let do_grupo = Arc::new(Mutex::new("[]".to_owned()));
    let conversas = fixtures::ler("conversas-atuais.json");
    let mensagens = so_a_ligacao(&fixtures::ler("mensagens-atuais.json"));
    http.despachar({
        let falhar_o_chat = Arc::clone(&falhar_o_chat);
        let do_grupo = Arc::clone(&do_grupo);
        move |r: &RequisicaoRecebida| match (r.metodo.as_str(), r.caminho()) {
            ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &conversas)),
            ("GET", "/api/mensagens") if r.parametro("conversa").as_deref() == Some("42") => {
                Some(RespostaFalsa::json(200, &mensagens))
            }
            ("GET", "/api/mensagens") if r.parametro("conversa").as_deref() == Some("15") => {
                Some(RespostaFalsa::json(200, &travar(&do_grupo)))
            }
            ("GET", "/api/mensagens") => Some(RespostaFalsa::json(200, "[]")),
            ("GET", "/api/chamada/dados") => Some(RespostaFalsa::json(200, &fixtures::ler("chamada-recebida.json"))),
            ("GET", "/api/chamadas/pendentes") => Some(RespostaFalsa::json(200, "[]")),
            ("GET", "/api/chamadas") => Some(RespostaFalsa::json(200, &fixtures::ler("chamadas-historico-atual.json"))),
            ("PUT", CHAT) => Some(if *travar(&falhar_o_chat) {
                RespostaFalsa::json(500, r#"{"erro":"falhou"}"#)
            } else {
                RespostaFalsa::json(200, &format!(r#"{{"conversa_id":{GRUPO}}}"#))
            }),
            ("PUT", "/api/mensagem") => Some(RespostaFalsa::json(
                200,
                &format!(
                    r#"{{"id":500,"usuario_id":7,"conversa_id":{GRUPO},"inserida":"2026-11-27T14:00:01.000Z","alterada":null,"visivel_em":null,"excluida_em":null,"excluida_por":null,"mensagem_referencia":null}}"#
                ),
            )),
            ("POST", "/api/conversa/digitando") => Some(RespostaFalsa::json(200, "{}")),
            ("POST", caminho) if caminho.starts_with("/api/chamada/") => {
                Some(RespostaFalsa::json(200, &fixtures::ler("chamada-acao.json")))
            }
            ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
            _ => sincronizacao_vazia(r),
        }
    });
    (http, falhar_o_chat, do_grupo)
}

/// O núcleo com o banco em memória e a sessão da Ana (7), com o socket conectado.
fn nucleo_na_conta(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    http: &ServidorHttpFalso,
    socket: &Arc<SocketFalso>,
) -> (Nucleo, ConexaoFalsa) {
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
    let config = ServerConfig::a_partir_de(&http.url("/")).expect("endereço");
    nucleo.servidor().salvar(config).expect("servidor");
    http.responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
    rt.block_on(nucleo.autenticacao().entrar("ana.souza", SENHA))
        .expect("login aceito");
    let conexao = rt.block_on(async {
        let mut conexao = socket.proxima().await;
        let _login_do_socket = conexao.texto().await;
        let mut estado = nucleo.tempo_real().assinar_estado();
        tokio::time::timeout(PRAZO, estado.wait_for(|e| *e == EstadoConexao::Conectado))
            .await
            .expect("o socket conectou")
            .expect("o cliente existe");
        let mut usuario = nucleo.usuario();
        usuario.wait_for(|u| *u == Some(7)).await.expect("o usuário da sessão");
        conexao
    });
    (nucleo, conexao)
}

/// O app de cada teste. A ordem dos campos é a do fim: o app (e o gerenciador dele) sai antes do
/// núcleo e do runtime.
struct Cena {
    app: aylis::Application,
    gerenciador: GerenciadorChamadas,
    _diario: Diario,
    conexao: ConexaoFalsa,
    nucleo: Nucleo,
    http: ServidorHttpFalso,
    falhar_o_chat: Arc<Mutex<bool>>,
    /// As mensagens do grupo 15 no `GET /mensagens` (vazio de início).
    do_grupo: Arc<Mutex<String>>,
    _socket: Arc<SocketFalso>,
    _pasta: tempfile::TempDir,
    _rt: tokio::runtime::Runtime,
}

impl Cena {
    fn montar() -> Self {
        let rt = runtime();
        let (http, falhar_o_chat, do_grupo) = servidor(&rt);
        let pasta = tempfile::tempdir().expect("pasta");
        let socket = SocketFalso::novo();
        let (nucleo, conexao) = nucleo_na_conta(&rt, pasta.path(), &http, &socket);
        let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
        let ui = &mut app.ui;
        let laco = LacoFalso::default();
        let toque = ToqueDoComputador::novo(Arc::new(laco), None, Some(nucleo.nao_perturbe().clone()));
        let diario = Diario::default();
        let gerenciador = usar_o_gerenciador(
            ui,
            Arc::new(toque),
            Arc::new(MidiaFalsa::new(diario.clone())),
            Arc::new(RelogioDoSistema),
        )
        .expect("o gerenciador liga");
        let principal = ui.find_path("frmPrincipal").expect("form principal");
        ui.show(principal).expect("abre");
        if let Some(base) = ui.control_mut(principal) {
            base.set_size(1100.0, 760.0);
        }
        ui.process_posted();
        ui.update_layout();
        let mut cena = Self {
            app,
            gerenciador,
            _diario: diario,
            conexao,
            nucleo,
            http,
            falhar_o_chat,
            do_grupo,
            _socket: socket,
            _pasta: pasta,
            _rt: rt,
        };
        let nucleo = cena.nucleo.clone();
        esperar(cena.ui(), "o grupo da chamada na lista", move |_| {
            nucleo.conversas().atuais().iter().any(|c| c.id == GRUPO)
        });
        cena
    }

    fn ui(&mut self) -> &mut Ui {
        &mut self.app.ui
    }

    /// O Bruno liga, eu atendo pelo botão da recebida, e a janela da chamada fica na ativa.
    fn atendida(&mut self) -> FrmChamandoComponents {
        self.conexao.enviar(RECEBIDA_DO_BRUNO);
        esperar(self.ui(), "a janela da recebida", |ui| ligacao::aberta(ui).is_some());
        let form = ligacao::aberta(self.ui()).map(|(form, _)| form).expect("a janela");
        let atender = FrmChamadaRecebida::components_of(self.ui(), form)
            .expect("a recebida")
            .btnAtender
            .id;
        assert!(self.ui().click(atender));
        let gerenciador = self.gerenciador.clone();
        esperar(self.ui(), "a chamada ativa com a janela", move |ui| {
            gerenciador.atual().fase == FaseChamada::Ativa
                && chamando::componentes(ui).is_some_and(|c| c.lblEstadoChamando.text(ui) == "Em chamada")
        });
        chamando::componentes(self.ui()).expect("a janela da chamada")
    }

    /// Os `PUT /chamada/chat` que chegaram, com o corpo.
    fn pedidos_do_chat(&self) -> Vec<String> {
        self.http
            .recebidas_em("PUT", CHAT)
            .iter()
            .map(|r| r.corpo_texto().unwrap_or_default().to_owned())
            .collect()
    }
}

fn esperar(ui: &mut Ui, descricao: &str, pronto: impl Fn(&Ui) -> bool) {
    let inicio = Instant::now();
    loop {
        ui.process_posted();
        ui.process_events();
        ui.update_layout();
        if pronto(ui) {
            return;
        }
        assert!(inicio.elapsed() < PRAZO, "não aconteceu em 10 s: {descricao}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// As voltas da tela por [`QUIETO`].
fn sossegar(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < QUIETO {
        ui.process_posted();
        ui.process_events();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// O Enter no campo do primeiro envio (o `on_submit` do `Memo` com o `submit_on_enter`).
fn enviar_pelo_campo(ui: &mut Ui, c: &FrmChamandoComponents, texto: &str) {
    c.memPrimeiraDaChamada.set_text(ui, texto);
    ui.fire(
        c.memPrimeiraDaChamada.id,
        "on_submit",
        &aylis::core::EventArgs::Text(texto.to_owned()),
    );
    ui.process_posted();
}

#[test]
fn na_ativa_a_pilula_abre_o_painel_sem_pedir_o_grupo() {
    let mut cena = Cena::montar();
    let c = cena.atendida();
    let ui = cena.ui();
    assert!(c.btnChatDaChamada.visible(ui) && c.btnChatDaChamada.enabled(ui));
    let largura = c.form.width(ui);

    assert!(ui.click(c.btnChatDaChamada.id));
    esperar(ui, "o painel aberto", move |ui| c.pnlChatDaChamada.visible(ui));
    assert!(chat_da_chamada::aberto(ui, c.form.id));
    assert_eq!(c.btnChatDaChamada.style(ui), ButtonStyle::PilulaLigada, "azul aberto");
    assert_eq!(c.btnChatDaChamada.accessible_name(ui), "Fechar o chat da chamada");
    assert!((c.form.width(ui) - largura - chat_da_chamada::LARGURA_DO_PAINEL).abs() < 1.0);
    // Sem o grupo: o texto do web e o campo, com o foco.
    assert!(c.lytSemChatDaChamada.visible(ui) && !c.lytChatDaChamada.visible(ui));
    assert_eq!(
        c.lblSemChatDaChamada.text(ui),
        "As mensagens enviadas aqui ficam num grupo com quem está na chamada."
    );
    assert_eq!(ui.focused(c.form.id), Some(c.memPrimeiraDaChamada.id));
    sossegar(ui);
    assert!(cena.pedidos_do_chat().is_empty(), "abrir não cria o grupo");

    // A pílula de novo fecha, e a janela volta à largura.
    let ui = cena.ui();
    assert!(ui.click(c.btnChatDaChamada.id));
    esperar(ui, "o painel fechado", move |ui| !c.pnlChatDaChamada.visible(ui));
    assert!((c.form.width(ui) - largura).abs() < 1.0);
    assert_eq!(c.btnChatDaChamada.style(ui), ButtonStyle::Pilula);
}

#[test]
fn o_primeiro_envio_cria_o_grupo_e_manda_pelo_chat_do_app() {
    let mut cena = Cena::montar();
    let c = cena.atendida();
    let ui = cena.ui();
    assert!(ui.click(c.btnChatDaChamada.id));
    esperar(ui, "o painel aberto", move |ui| c.pnlChatDaChamada.visible(ui));

    // O vazio não manda nada.
    enviar_pelo_campo(ui, &c, "   ");
    sossegar(ui);
    assert!(cena.pedidos_do_chat().is_empty(), "o vazio não cria o grupo");

    enviar_pelo_campo(cena.ui(), &c, "Oi, gente");
    esperar(cena.ui(), "o chat do grupo no painel", |ui| {
        chat_da_chamada::chat_no_painel(ui).is_some_and(|(_, id)| id == GRUPO)
    });
    let pedidos = cena.pedidos_do_chat();
    assert_eq!(pedidos.len(), 1, "um pedido só");
    let pedido: serde_json::Value = serde_json::from_str(&pedidos[0]).expect("o JSON do pedido");
    assert_eq!(pedido["id"], 20, "a chamada");
    let ui = cena.ui();
    let (chat_id, _) = chat_da_chamada::chat_no_painel(ui).expect("o chat");
    assert!(FrmChat::components_of(ui, chat_id).is_some(), "o próprio chat do app");
    assert_eq!(
        chat::chat_de(ui, chat_id).map(|(_, id)| id),
        Some(GRUPO),
        "os handlers acham a conversa"
    );
    assert!(chat::separado(ui, chat_id), "sem o que só a principal tem");
    assert!(c.lytChatDaChamada.visible(ui) && !c.lytSemChatDaChamada.visible(ui));
    assert_eq!(c.memPrimeiraDaChamada.text(ui), "", "o campo esvaziou");
    let gerenciador = cena.gerenciador.clone();
    assert_eq!(gerenciador.atual().conversa_chat_id, Some(GRUPO));

    // A mensagem vai pelo chat do grupo.
    let inicio = Instant::now();
    while cena.http.recebidas_em("PUT", "/api/mensagem").is_empty() {
        cena.ui().process_posted();
        assert!(inicio.elapsed() < PRAZO, "a mensagem não foi");
        std::thread::sleep(Duration::from_millis(5));
    }
    let envio = cena.http.recebidas_em("PUT", "/api/mensagem");
    let corpo: serde_json::Value =
        serde_json::from_str(envio[0].corpo_texto().unwrap_or_default()).expect("o JSON do envio");
    assert_eq!(corpo["conversa_id"], GRUPO);
    assert!(corpo.to_string().contains("Oi, gente"), "{corpo}");

    // Fechar e abrir de novo: o mesmo grupo, sem outro pedido.
    let ui = cena.ui();
    assert!(ui.click(c.btnFecharChatDaChamada.id));
    esperar(ui, "o painel fechado", move |ui| !c.pnlChatDaChamada.visible(ui));
    assert!(chat_da_chamada::chat_no_painel(ui).is_none());
    assert!(chat::chat_de(ui, chat_id).is_none(), "o chat saiu");
    assert!(ui.click(c.btnChatDaChamada.id));
    esperar(ui, "o chat de volta", |ui| {
        chat_da_chamada::chat_no_painel(ui).is_some()
    });
    sossegar(cena.ui());
    assert_eq!(cena.pedidos_do_chat().len(), 1, "o grupo já existe");
}

#[test]
fn o_grupo_criado_por_outro_abre_no_painel_sem_o_pedido() {
    let mut cena = Cena::montar();
    let c = cena.atendida();
    let ui = cena.ui();
    assert!(ui.click(c.btnChatDaChamada.id));
    esperar(ui, "o painel aberto", move |ui| c.pnlChatDaChamada.visible(ui));

    // O Bruno mandou a primeira: o servidor avisa a todos pelo WS 57.
    cena.conexao.enviar(&format!(
        r#"{{"tipo":57,"chamada_id":20,"usuario_id":8,"dados":{{"acao":"chat","conversa_id":{GRUPO}}}}}"#
    ));
    esperar(cena.ui(), "o chat do grupo no painel", |ui| {
        chat_da_chamada::chat_no_painel(ui).is_some_and(|(_, id)| id == GRUPO)
    });
    sossegar(cena.ui());
    assert!(cena.pedidos_do_chat().is_empty(), "sem o PUT /chamada/chat");
}

#[test]
fn a_falha_ao_criar_o_grupo_avisa_e_o_campo_volta() {
    let mut cena = Cena::montar();
    *travar(&cena.falhar_o_chat) = true;
    let c = cena.atendida();
    let ui = cena.ui();
    assert!(ui.click(c.btnChatDaChamada.id));
    esperar(ui, "o painel aberto", move |ui| c.pnlChatDaChamada.visible(ui));
    enviar_pelo_campo(ui, &c, "Oi");
    esperar(cena.ui(), "o aviso", move |ui| c.lblErroChatDaChamada.visible(ui));
    let ui = cena.ui();
    assert_eq!(
        c.lblErroChatDaChamada.text(ui),
        "Não foi possível abrir o chat da chamada."
    );
    assert!(!c.memPrimeiraDaChamada.read_only(ui), "o campo volta");
    assert!(chat_da_chamada::chat_no_painel(ui).is_none());
    assert!(cena.http.recebidas_em("PUT", "/api/mensagem").is_empty(), "nada foi");
}

#[test]
fn o_fim_da_chamada_solta_o_chat_do_painel() {
    let mut cena = Cena::montar();
    let c = cena.atendida();
    let ui = cena.ui();
    assert!(ui.click(c.btnChatDaChamada.id));
    enviar_pelo_campo(ui, &c, "Oi");
    esperar(cena.ui(), "o chat no painel", |ui| {
        chat_da_chamada::chat_no_painel(ui).is_some()
    });
    let (chat_id, _) = chat_da_chamada::chat_no_painel(cena.ui()).expect("o chat");

    // O Bruno encerra (WS 52): a janela fecha, e o chat sai antes dela.
    cena.conexao.enviar(r#"{"tipo":52,"chamada_id":20,"usuario_id":8}"#);
    esperar(cena.ui(), "a janela fechou", |ui| chamando::aberta(ui).is_none());
    let ui = cena.ui();
    assert!(chat_da_chamada::chat_no_painel(ui).is_none());
    assert!(chat::embutidos(ui).is_empty(), "nenhum chat embutido sobrou");
    assert!(!ui.contains(chat_id));
}

/// O chat do grupo 15 com duas mensagens (o Bruno escreveu e mandou um arquivo; a Ana respondeu).
const CHAT_DO_GRUPO: &str = r#"[
  {"id":2001,"remetente_id":8,"remetente":"Bruno Lima","conversa_id":15,"inserida":"2026-10-16T22:41:00.000Z","alterada":null,"visivel_em":null,"excluida_em":null,"recebida":true,"visualizada":true,"reproduzida":false,
   "conteudos":[{"id":3001,"ordem":1,"tipo":1,"conteudo":"Segue a pauta","nome":"","extensao":"","transcricao_status":0,"transcricao":""},
                {"id":3002,"ordem":2,"tipo":3,"conteudo":"0f343b0931126a20f133d67c2b018a3b5f3bd3b1d9c0d0a3e0b1c2a3b4c5d6e7","nome":"pauta.pdf","extensao":"pdf","transcricao_status":0,"transcricao":""}],
   "reacoes":[]},
  {"id":2002,"remetente_id":7,"remetente":"Ana Souza","conversa_id":15,"inserida":"2026-10-16T22:42:00.000Z","alterada":null,"visivel_em":null,"excluida_em":null,"recebida":true,"visualizada":true,"reproduzida":false,
   "conteudos":[{"id":3003,"ordem":1,"tipo":1,"conteudo":"Recebi, obrigada","nome":"","extensao":"","transcricao_status":0,"transcricao":""}],
   "reacoes":[]}
]"#;

/// O "Ver chat da chamada" à mostra na bolha da ligação (a minha, a 1180) e as peças dela.
#[derive(Clone, Copy)]
struct BolhaDaLigacao {
    indice: usize,
    bolha: ComponentId,
    ver: ComponentId,
    chat: ComponentId,
    abrir: ComponentId,
}

fn bolha_da_ligacao(ui: &Ui, c: &conversa::generated::FrmChatComponents) -> Option<BolhaDaLigacao> {
    let lista = c.lstMensagens.id;
    VirtualList::visible(ui, lista).into_iter().find_map(|i| {
        let ver = VirtualList::part(ui, lista, i, c.lblVerChatChamadaPropria.id)?;
        ui.control(ver).is_some_and(|b| b.visible()).then_some(())?;
        Some(BolhaDaLigacao {
            indice: i,
            bolha: VirtualList::part(ui, lista, i, c.pnlChamadaPropria.id)?,
            ver,
            chat: VirtualList::part(ui, lista, i, c.lblChatLigacaoPropria.id)?,
            abrir: VirtualList::part(ui, lista, i, c.lblAbrirChatCompletoPropria.id)?,
        })
    })
}

fn texto(ui: &Ui, id: ComponentId) -> String {
    conversa::generated::Label { id }.text(ui)
}

fn visivel(ui: &Ui, id: ComponentId) -> bool {
    ui.control(id).is_some_and(|b| b.visible())
}

#[test]
fn a_bolha_da_ligacao_expande_o_chat_e_a_linha_cresce() {
    let mut cena = Cena::montar();
    *travar(&cena.do_grupo) = CHAT_DO_GRUPO.to_owned();
    let nucleo = cena.nucleo.clone();
    let ui = cena.ui();
    chat::abrir(ui, &nucleo, DIRETA).expect("a direta abre");
    let (c, _) = chat::aberto(ui).expect("o chat da direta");
    let lista = c.lstMensagens.id;
    esperar(ui, "o Ver chat da chamada na bolha", move |ui| {
        bolha_da_ligacao(ui, &c).is_some()
    });
    let b = bolha_da_ligacao(ui, &c).expect("a bolha");
    assert_eq!(texto(ui, b.ver), "Ver chat da chamada");
    assert!(!visivel(ui, b.chat) && !visivel(ui, b.abrir), "recolhido de início");
    let (_, altura) = VirtualList::item_span(ui, lista, b.indice).expect("a linha");
    let largura = ui.control(b.bolha).map(|cb| cb.width()).unwrap_or_default();

    // Expandir: as mensagens dentro da bolha, a linha mais alta e a bolha mais larga.
    assert!(ui.click(b.ver));
    esperar(ui, "as mensagens do chat na bolha", move |ui| {
        bolha_da_ligacao(ui, &c).is_some_and(|b| texto(ui, b.chat).contains("Recebi, obrigada"))
    });
    sossegar(cena.ui());
    let ui = cena.ui();
    let b = bolha_da_ligacao(ui, &c).expect("a bolha");
    let mostrado = texto(ui, b.chat);
    assert!(mostrado.contains("Segue a pauta"), "{mostrado}");
    assert!(mostrado.contains("Arquivo · pauta.pdf"), "{mostrado}");
    assert!(mostrado.contains("Bruno"), "{mostrado}");
    assert!(visivel(ui, b.chat) && visivel(ui, b.abrir));
    assert_eq!(texto(ui, b.ver), "Esconder o chat da chamada");
    assert_eq!(texto(ui, b.abrir), "Abrir o chat completo");
    let (_, expandida) = VirtualList::item_span(ui, lista, b.indice).expect("a linha");
    assert!(expandida > altura + 30.0, "a linha cresceu: {altura} → {expandida}");
    // A bolha mostra o chat inteiro: a altura dela é a que o conteúdo pede.
    let caixa = ui.control(b.bolha).map(|cb| cb.bounds()).unwrap_or_default();
    let pede = ui.content_height(b.bolha, caixa.width).unwrap_or_default();
    assert!(
        caixa.height + 1.0 >= pede,
        "o chat cabe na bolha: {} de {pede}",
        caixa.height
    );
    let mais_larga = ui.control(b.bolha).map(|cb| cb.width()).unwrap_or_default();
    assert!(mais_larga >= largura, "a bolha não encolheu: {largura} → {mais_larga}");
    assert!(chamando::aberta(ui).is_none(), "nenhuma chamada saiu do clique");
    assert_eq!(
        cena.http
            .recebidas_em("GET", "/api/mensagens")
            .iter()
            .filter(|r| r.parametro("conversa").as_deref() == Some("15"))
            .count(),
        1,
        "o chat foi lido uma vez"
    );

    // Esconder: volta ao tamanho de antes, sem ler de novo.
    let ui = cena.ui();
    assert!(ui.click(b.ver));
    esperar(ui, "o chat recolhido", move |ui| {
        bolha_da_ligacao(ui, &c).is_some_and(|b| !visivel(ui, b.chat))
    });
    sossegar(cena.ui());
    let ui = cena.ui();
    let b = bolha_da_ligacao(ui, &c).expect("a bolha");
    assert_eq!(texto(ui, b.ver), "Ver chat da chamada");
    assert!(!visivel(ui, b.abrir));
    let (_, recolhida) = VirtualList::item_span(ui, lista, b.indice).expect("a linha");
    assert!(
        (recolhida - altura).abs() < 1.0,
        "a linha voltou: {altura} → {recolhida}"
    );

    // De novo aberto, as mensagens já estão (sem outro pedido), e o "Abrir o chat completo" abre o
    // grupo na principal.
    assert!(ui.click(b.ver));
    ui.process_posted();
    esperar(ui, "o chat de novo", move |ui| {
        bolha_da_ligacao(ui, &c).is_some_and(|b| texto(ui, b.chat).contains("Recebi, obrigada"))
    });
    let lidas = cena
        .http
        .recebidas_em("GET", "/api/mensagens")
        .iter()
        .filter(|r| r.parametro("conversa").as_deref() == Some("15"))
        .count();
    assert_eq!(lidas, 1, "o expandido não leu de novo");
    let ui = cena.ui();
    let b = bolha_da_ligacao(ui, &c).expect("a bolha");
    assert!(ui.click(b.abrir));
    esperar(ui, "o grupo na principal", |ui| {
        chat::aberto(ui).is_some_and(|(_, id)| id == GRUPO)
    });
    assert!(chat_da_ligacao::aberta(ui, GRUPO).is_none(), "nenhuma janela pequena");
}

#[test]
fn o_chat_vazio_diz_que_ninguem_escreveu() {
    let mut cena = Cena::montar();
    let nucleo = cena.nucleo.clone();
    let ui = cena.ui();
    chat::abrir(ui, &nucleo, DIRETA).expect("a direta abre");
    let (c, _) = chat::aberto(ui).expect("o chat da direta");
    esperar(ui, "o Ver chat da chamada na bolha", move |ui| {
        bolha_da_ligacao(ui, &c).is_some()
    });
    let b = bolha_da_ligacao(ui, &c).expect("a bolha");
    assert!(ui.click(b.ver));
    esperar(ui, "o vazio na bolha", move |ui| {
        bolha_da_ligacao(ui, &c).is_some_and(|b| texto(ui, b.chat) == "Ninguém escreveu no chat da chamada.")
    });
}

/// As linhas do histórico à vista com o "Ver chat da chamada", com o índice.
fn com_o_ver_chat(ui: &Ui, lista: ComponentId) -> Vec<(usize, ComponentId)> {
    VirtualList::visible(ui, lista)
        .into_iter()
        .filter_map(|i| Some((i, VirtualList::item(ui, lista, i)?)))
        .filter(|&(_, linha)| {
            ui.find_in(linha, "btnVerChatHistorico")
                .is_some_and(|id| visivel(ui, id))
        })
        .collect()
}

fn peca(ui: &Ui, linha: ComponentId, nome: &str) -> ComponentId {
    ui.find_in(linha, nome).expect(nome)
}

#[test]
fn o_historico_expande_o_chat_so_na_ligacao_com_chat_e_a_linha_cresce() {
    let mut cena = Cena::montar();
    *travar(&cena.do_grupo) = CHAT_DO_GRUPO.to_owned();
    let ui = cena.ui();
    let p = FrmPrincipal::components(ui).expect("o principal");
    assert!(ui.click(p.btnChamadas.id), "o botão Chamadas");
    esperar(ui, "o histórico", |ui| {
        historico::aberto(ui).is_some_and(|c| c.lstHistorico.visible(ui))
    });
    let h = historico::aberto(ui).expect("o histórico");
    let lista = h.lstHistorico.id;
    esperar(ui, "o Ver chat da chamada no histórico", move |ui| {
        !com_o_ver_chat(ui, lista).is_empty()
    });
    let achados = com_o_ver_chat(ui, lista);
    assert_eq!(achados.len(), 1, "a chamada 61 não tem chat");
    let (indice, linha) = achados[0];
    let ver = Button {
        id: peca(ui, linha, "btnVerChatHistorico"),
    };
    assert_eq!(ver.hint(ui), "Ver chat da chamada");
    assert!(!visivel(ui, peca(ui, linha, "pnlChatHistorico")));
    let (_, altura) = VirtualList::item_span(ui, lista, indice).expect("a linha");

    // Expandir: as mensagens embaixo da chamada e a linha mais alta.
    assert!(ui.click(ver.id));
    esperar(ui, "as mensagens na linha", move |ui| {
        VirtualList::item(ui, lista, indice).is_some_and(|l| {
            ui.find_in(l, "lblChatHistorico")
                .is_some_and(|id| visivel(ui, id) && texto(ui, id).contains("Recebi, obrigada"))
        }) && VirtualList::item_span(ui, lista, indice).is_some_and(|(_, h)| h > altura + 30.0)
    });
    sossegar(cena.ui());
    let ui = cena.ui();
    let linha = VirtualList::item(ui, lista, indice).expect("a linha");
    assert!(texto(ui, peca(ui, linha, "lblChatHistorico")).contains("Arquivo · pauta.pdf"));
    assert_eq!(
        Button {
            id: peca(ui, linha, "btnVerChatHistorico")
        }
        .hint(ui),
        "Esconder o chat da chamada"
    );
    assert!(visivel(ui, peca(ui, linha, "lblAbrirChatCompletoHistorico")));
    // O chat inteiro cabe na linha: o painel dele termina dentro dela.
    let (_, expandida) = VirtualList::item_span(ui, lista, indice).expect("a linha");
    let painel = ui
        .control(peca(ui, linha, "pnlChatHistorico"))
        .map(|cb| cb.bounds())
        .unwrap_or_default();
    let precisa = ui
        .content_height(peca(ui, linha, "pnlChatHistorico"), painel.width)
        .unwrap_or_default();
    assert!(precisa > 30.0, "o chat tem altura: {precisa}");
    assert!(
        painel.height + 1.0 >= precisa,
        "o chat cabe: {} de {precisa} (linha {expandida})",
        painel.height
    );

    // Esconder: a linha volta.
    let ver = peca(ui, linha, "btnVerChatHistorico");
    assert!(ui.click(ver));
    esperar(ui, "a linha recolhida", move |ui| {
        VirtualList::item_span(ui, lista, indice).is_some_and(|(_, h)| (h - altura).abs() < 1.0)
    });
    let ui = cena.ui();
    let linha = VirtualList::item(ui, lista, indice).expect("a linha");
    assert!(!visivel(ui, peca(ui, linha, "pnlChatHistorico")));
    assert_eq!(
        Button {
            id: peca(ui, linha, "btnVerChatHistorico")
        }
        .hint(ui),
        "Ver chat da chamada"
    );

    // Aberto de novo, o "Abrir o chat completo" abre o grupo na principal.
    assert!(ui.click(peca(ui, linha, "btnVerChatHistorico")));
    esperar(ui, "o chat de novo", move |ui| {
        VirtualList::item(ui, lista, indice)
            .and_then(|l| ui.find_in(l, "lblAbrirChatCompletoHistorico"))
            .is_some_and(|id| visivel(ui, id))
    });
    let linha = VirtualList::item(ui, lista, indice).expect("a linha");
    assert!(ui.click(peca(ui, linha, "lblAbrirChatCompletoHistorico")));
    esperar(ui, "o grupo na principal", |ui| {
        chat::aberto(ui).is_some_and(|(_, id)| id == GRUPO)
    });
}

#[test]
fn o_mesmo_chat_nao_abre_duas_janelas_e_o_fim_da_sessao_fecha() {
    let mut cena = Cena::montar();
    let ui = cena.ui();
    let primeira = chat_da_ligacao::abrir(ui, GRUPO).expect("abre");
    let segunda = chat_da_ligacao::abrir(ui, GRUPO).expect("traz a mesma");
    assert_eq!(primeira, segunda);
    assert_eq!(chat::embutidos(ui).len(), 1);
    // O identificador inválido não abre nada.
    assert!(chat_da_ligacao::abrir(ui, 0).is_err());

    chat_da_ligacao::fechar_todas(ui);
    assert!(chat_da_ligacao::aberta(ui, GRUPO).is_none());
    assert!(chat::embutidos(ui).is_empty());
}
