//! Teste da 7.23 (`TODO.md`, FC-513, MSG-09; W `DetalheStatusMensagem.vue` e o `abrirStatus` do
//! `MessageBubble.vue`; K `StatusEAgendamento.kt`): o painel do detalhe do status no ✓ da minha
//! mensagem, sem janela de verdade, com o banco em memória e o servidor e o socket falsos (nada sai
//! da máquina). O mouse e o teclado são os do Aylis (`pointer_move`, `pointer_down`, `pointer_up`,
//! `key_down`), e os 300 ms são o relógio falso do `Ui` (`advance`).
//!
//! - o mouse parado 300 ms no ✓ abre o painel (antes, não), com "Carregando..." e depois as etapas
//!   da direta com a hora ou "Aguardando"; o foco continua onde estava; o painel fica acima do ✓;
//! - o mouse que sai do ✓ fecha; o que sai antes dos 300 ms não abre;
//! - o clique abre na hora, o clique de novo fecha, e o Esc fecha;
//! - a recusa do servidor vira "Não foi possível carregar o status.";
//! - no grupo, as seções com quantos e quem, com a hora.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::controls::{Popover, VirtualList};
use aylis::core::{ComponentId, Key, KeyEvent, PointF, PointerButton, PointerEvent, RectF, Ui};
use conversa::generated::FrmChatComponents;
use conversa::telas::chat::detalhe_do_status::{detalhe_aberto, linhas_a_mostra};
use conversa::telas::chat::ligacao as chat;
use conversa_banco::Banco;
use conversa_dados::{COTA_PADRAO, CacheDeAnexos, ConfigDoNucleo, Nucleo};
use conversa_modelo::detalhe_do_status::hora_do_status;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};
use time::OffsetDateTime;
use time::macros::datetime;

const PRAZO: Duration = Duration::from_secs(10);
/// O tempo em que nada deve acontecer (a tela já teve as voltas dela).
const QUIETO: Duration = Duration::from_millis(300);
const SENHA: &str = "senha-do-teste-do-detalhe";
/// A direta com o Bruno e o grupo "Projeto", da *fixture* da lista.
const DIRETA: i64 = 42;
const GRUPO: i64 = 44;
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;

/// As mensagens da direta: a do Bruno, a minha (recebida, não vista) e a minha que o servidor não
/// detalha; no grupo, a minha.
const DO_BRUNO: i64 = 300;
const MINHA: i64 = 301;
const RECUSADA: i64 = 302;
const NO_GRUPO: i64 = 400;
/// As linhas delas na lista da direta.
const LINHA_DO_BRUNO: usize = 0;
const LINHA_MINHA: usize = 1;
const LINHA_RECUSADA: usize = 2;

const INSERIDA: &str = "2026-11-27T13:01:00.000Z";
const RECEBIDA: &str = "2026-11-27T13:02:00.000Z";
const VISTA: &str = "2026-11-27T13:05:00.000Z";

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

/// Uma mensagem, no formato do `GET /mensagens`.
fn mensagem(id: i64, conversa_id: i64, remetente_id: i64, conteudo: &str) -> serde_json::Value {
    let remetente = if remetente_id == EU { "Ana Souza" } else { "Bruno Lima" };
    serde_json::json!({
        "id": id,
        "remetente_id": remetente_id,
        "remetente": remetente,
        "conversa_id": conversa_id,
        "inserida": INSERIDA,
        "recebida": true,
        "visualizada": false,
        "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": conteudo}],
        "reacoes": [],
    })
}

/// O servidor falso: a lista da *fixture*, os contatos, as mensagens e o detalhe do status (a
/// direta com o Bruno, que recebeu e não viu; o grupo com o Bruno, que viu, e a Carla, que não
/// recebeu; a recusada, com o 403).
async fn servidor() -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    let direta = serde_json::json!([
        mensagem(DO_BRUNO, DIRETA, BRUNO, "Oi, Ana! Chegou a pauta?"),
        mensagem(MINHA, DIRETA, EU, "Chegou, já estou lendo."),
        mensagem(RECUSADA, DIRETA, EU, "Te respondo à tarde."),
    ])
    .to_string();
    let grupo = serde_json::json!([mensagem(NO_GRUPO, GRUPO, EU, "Bom dia, pessoal.")]).to_string();
    let contatos = r#"[
        {"id":7,"nome":"Ana Souza","login":"ana.souza"},
        {"id":8,"nome":"Bruno Lima","login":"bruno"},
        {"id":9,"nome":"Carla Dias","login":"carla"}
    ]"#;
    let detalhe_da_direta = serde_json::json!([
        {"usuario_id": BRUNO, "nome": "Bruno Lima", "recebida": RECEBIDA, "visualizada": null, "reproduzida": null}
    ])
    .to_string();
    let detalhe_do_grupo = serde_json::json!([
        {"usuario_id": BRUNO, "nome": "Bruno Lima", "recebida": RECEBIDA, "visualizada": VISTA, "reproduzida": null},
        {"usuario_id": 9, "nome": "Carla Dias", "recebida": null, "visualizada": null, "reproduzida": null}
    ])
    .to_string();
    http.despachar(move |r| match (r.metodo.as_str(), r.caminho()) {
        ("GET", "/api/mensagens") => match r.parametro("conversa").as_deref() {
            Some("42") => Some(RespostaFalsa::json(200, &direta)),
            Some("44") => Some(RespostaFalsa::json(200, &grupo)),
            _ => Some(RespostaFalsa::json(200, "[]")),
        },
        ("GET", "/api/mensagem/status/detalhe") => match r.parametro("id")?.parse::<i64>().ok()? {
            MINHA => Some(RespostaFalsa::json(200, &detalhe_da_direta)),
            NO_GRUPO => Some(RespostaFalsa::json(200, &detalhe_do_grupo)),
            _ => Some(RespostaFalsa::json(
                403,
                r#"{"error":"Só quem enviou a mensagem vê o detalhe."}"#,
            )),
        },
        ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
        ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
        ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
        ("POST", "/api/conversa/gravando") => Some(RespostaFalsa::json(200, "{}")),
        _ => sincronizacao_vazia(r),
    });
    http
}

/// Os `GET /mensagem/status/detalhe` recebidos: o id de cada um.
fn pedidos_do_detalhe(http: &ServidorHttpFalso) -> Vec<i64> {
    http.recebidas_em("GET", "/api/mensagem/status/detalhe")
        .iter()
        .filter_map(|r| r.parametro("id")?.parse().ok())
        .collect()
}

/// O núcleo com o banco em memória, o cache dos anexos, o servidor e o socket falsos e a sessão da
/// Ana (7).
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

/// O que o teste guarda (o servidor e o socket ficam vivos até o fim).
struct Cenario {
    _rt: tokio::runtime::Runtime,
    http: ServidorHttpFalso,
    _socket: Arc<SocketFalso>,
    _pasta: tempfile::TempDir,
    nucleo: Nucleo,
}

fn cenario() -> Cenario {
    let rt = runtime();
    let http = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &http, &socket);
    Cenario {
        _rt: rt,
        http,
        _socket: socket,
        _pasta: pasta,
        nucleo,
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

/// As voltas da tela por [`QUIETO`]: o que tinha de acontecer, aconteceu.
fn sossegar(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < QUIETO {
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A janela principal e o chat da conversa `conversa_id` abertos, com as `quantas` mensagens à
/// mostra.
fn abrir_o_chat(ui: &mut Ui, nucleo: &Nucleo, conversa_id: i64, quantas: i64) -> (ComponentId, FrmChatComponents) {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, nucleo, conversa_id).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    let lista = c.lstMensagens.id;
    let todas = usize::try_from(quantas).expect("quantas");
    assert!(
        esperar(ui, |ui| c.lstMensagens.item_count(ui) == quantas
            && (0..todas).all(|i| VirtualList::visible(ui, lista).contains(&i))),
        "as mensagens à mostra"
    );
    sossegar(ui);
    (principal, c)
}

/// A coluna do status (o ✓) da linha `indice`.
fn status_da_linha(ui: &Ui, c: &FrmChatComponents, indice: usize) -> ComponentId {
    VirtualList::part(ui, c.lstMensagens.id, indice, c.lytStatusPropria.id)
        .unwrap_or_else(|| panic!("a coluna do status na linha {indice}"))
}

fn bolha_do_outro(ui: &Ui, c: &FrmChatComponents, indice: usize) -> ComponentId {
    VirtualList::part(ui, c.lstMensagens.id, indice, c.pnlBolhaOutro.id)
        .unwrap_or_else(|| panic!("a bolha na linha {indice}"))
}

fn lugar(ui: &Ui, id: ComponentId) -> RectF {
    ui.absolute_rect(id).expect("o componente tem lugar")
}

fn meio(ui: &Ui, id: ComponentId) -> PointF {
    let r = lugar(ui, id);
    PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0)
}

fn mouse(posicao: PointF) -> PointerEvent {
    PointerEvent {
        position: posicao,
        button: PointerButton::Primary,
        click_count: 1,
        ..PointerEvent::default()
    }
}

/// O mouse passa para `posicao`, sem botão apertado.
fn passar(ui: &mut Ui, form: ComponentId, posicao: PointF) {
    ui.pointer_move(form, mouse(posicao));
    ui.process_posted();
    ui.update_layout();
}

fn clicar(ui: &mut Ui, form: ComponentId, posicao: PointF) {
    passar(ui, form, posicao);
    ui.pointer_down(form, mouse(posicao));
    ui.pointer_up(form, mouse(posicao));
    ui.process_posted();
    ui.update_layout();
}

/// O relógio da tela anda `segundos` (os `Timer` que venceram disparam).
fn andar(ui: &mut Ui, segundos: f64) {
    ui.advance(segundos);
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

/// Um horário como o painel mostra (o fuso da máquina; hoje, só a hora).
fn hora(em: OffsetDateTime) -> String {
    hora_do_status(em, OffsetDateTime::now_utc(), conversa_registro::fuso_local(em))
}

fn par(a: &str, b: &str) -> (String, String) {
    (a.to_owned(), b.to_owned())
}

#[test]
fn o_mouse_parado_300_ms_no_status_abre_o_detalhe_e_sair_dele_fecha() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario.nucleo, DIRETA, 3);
    let foco = ui.focused(principal);
    let status = status_da_linha(ui, &c, LINHA_MINHA);

    // Antes dos 300 ms, nada; com eles, o painel abre e pede o detalhe.
    passar(ui, principal, meio(ui, status));
    andar(ui, 0.2);
    sossegar(ui);
    assert_eq!(detalhe_aberto(ui, &c), None, "antes dos 300 ms, não abre");
    assert!(pedidos_do_detalhe(&cenario.http).is_empty(), "nem pede");
    andar(ui, 0.15);
    assert!(esperar(ui, |ui| detalhe_aberto(ui, &c) == Some(MINHA)), "o painel abre");
    assert!(Popover::is_open(ui, c.popDetalheStatus.id));
    // As etapas da direta, com a hora, e o "Aguardando" na que ainda não houve.
    assert!(
        esperar(ui, |ui| linhas_a_mostra(ui, &c).len() == 3),
        "as etapas: {:?} (aviso: {:?})",
        linhas_a_mostra(ui, &c),
        c.lblAvisoDetalheStatus.text(ui)
    );
    assert_eq!(
        linhas_a_mostra(ui, &c),
        [
            par("Enviada", &hora(datetime!(2026-11-27 13:01 UTC))),
            par("Recebida", &hora(datetime!(2026-11-27 13:02 UTC))),
            par("Visualizada", "Aguardando"),
        ]
    );
    assert!(!c.lblAvisoDetalheStatus.visible(ui), "sem o \"Carregando...\"");
    assert_eq!(pedidos_do_detalhe(&cenario.http), [MINHA]);
    // Acima do ✓, pela direita dele; o foco continua onde estava (o campo).
    let painel = lugar(ui, c.popDetalheStatus.id);
    let check = lugar(ui, status);
    assert!(painel.bottom() <= check.y + 0.5, "acima do ✓: {painel:?} {check:?}");
    assert!(
        (painel.right() - check.right()).abs() < 0.5 || painel.x <= lugar(ui, c.lstMensagens.id).x + 4.5,
        "pela direita do ✓: {painel:?} {check:?}"
    );
    assert_eq!(ui.focused(principal), foco, "o foco não foi para o painel");

    // O mouse sai do ✓ (para a bolha do Bruno): o painel fecha.
    passar(ui, principal, meio(ui, bolha_do_outro(ui, &c, LINHA_DO_BRUNO)));
    assert!(esperar(ui, |ui| detalhe_aberto(ui, &c).is_none()), "fora do ✓, fecha");
    assert!(!Popover::is_open(ui, c.popDetalheStatus.id));

    // O mouse que sai antes dos 300 ms não abre.
    passar(ui, principal, meio(ui, status));
    andar(ui, 0.2);
    passar(ui, principal, meio(ui, bolha_do_outro(ui, &c, LINHA_DO_BRUNO)));
    sossegar(ui);
    andar(ui, 0.2);
    sossegar(ui);
    assert_eq!(detalhe_aberto(ui, &c), None, "saiu antes: não abre");
    assert_eq!(pedidos_do_detalhe(&cenario.http), [MINHA], "nem pede de novo");
}

#[test]
fn o_clique_no_status_abre_e_fecha_e_o_esc_fecha() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario.nucleo, DIRETA, 3);
    let status = status_da_linha(ui, &c, LINHA_MINHA);

    // O clique abre na hora, sem esperar os 300 ms.
    clicar(ui, principal, meio(ui, status));
    assert!(esperar(ui, |ui| detalhe_aberto(ui, &c) == Some(MINHA)), "o clique abre");
    assert!(esperar(ui, |ui| linhas_a_mostra(ui, &c).len() == 3));
    // O clique de novo fecha, e o mouse parado nele não o abre de novo.
    clicar(ui, principal, meio(ui, status));
    assert!(
        esperar(ui, |ui| detalhe_aberto(ui, &c).is_none()),
        "o clique de novo fecha"
    );
    andar(ui, 0.5);
    sossegar(ui);
    assert_eq!(detalhe_aberto(ui, &c), None, "fechado pelo clique, fica fechado");

    // Aberto pelo clique, o Esc fecha.
    andar(ui, 1.0);
    clicar(ui, principal, meio(ui, status));
    assert!(esperar(ui, |ui| detalhe_aberto(ui, &c) == Some(MINHA)), "abre de novo");
    tecla(ui, principal, Key::Escape);
    assert!(esperar(ui, |ui| detalhe_aberto(ui, &c).is_none()), "o Esc fecha");
    assert!(!Popover::is_open(ui, c.popDetalheStatus.id));
    // Cada abertura pede o detalhe de agora (W `onMounted`).
    assert_eq!(pedidos_do_detalhe(&cenario.http), [MINHA, MINHA]);
}

#[test]
fn a_recusa_do_servidor_mostra_o_aviso_do_web() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario.nucleo, DIRETA, 3);

    clicar(ui, principal, meio(ui, status_da_linha(ui, &c, LINHA_RECUSADA)));
    assert!(
        esperar(ui, |ui| detalhe_aberto(ui, &c) == Some(RECUSADA)),
        "o clique abre"
    );
    assert!(
        esperar(ui, |ui| c.lblAvisoDetalheStatus.text(ui)
            == "Não foi possível carregar o status."),
        "o aviso: {:?}",
        c.lblAvisoDetalheStatus.text(ui)
    );
    assert!(c.lblAvisoDetalheStatus.visible(ui));
    assert!(linhas_a_mostra(ui, &c).is_empty(), "sem linhas");
    assert_eq!(pedidos_do_detalhe(&cenario.http), [RECUSADA]);
}

#[test]
fn no_grupo_o_detalhe_mostra_quem_viu_e_quem_aguarda() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario.nucleo, GRUPO, 1);

    passar(ui, principal, meio(ui, status_da_linha(ui, &c, 0)));
    andar(ui, 0.35);
    assert!(
        esperar(ui, |ui| detalhe_aberto(ui, &c) == Some(NO_GRUPO)),
        "o painel abre"
    );
    assert!(
        esperar(ui, |ui| linhas_a_mostra(ui, &c).len() == 4),
        "as seções: {:?}",
        linhas_a_mostra(ui, &c)
    );
    assert_eq!(
        linhas_a_mostra(ui, &c),
        [
            par("Visualizada por (1)", ""),
            par("Bruno Lima", &hora(datetime!(2026-11-27 13:05 UTC))),
            par("Aguardando (1)", ""),
            par("Carla Dias", ""),
        ]
    );
}
