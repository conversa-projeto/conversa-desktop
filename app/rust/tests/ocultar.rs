//! Teste da 7.5 (`TODO.md`, FC-503, ENV-18; W `MessageList.excluirMensagem` e
//! `components/DialogoConfirmacao.vue`; K `ChatViewModel.ocultar` e `ConfirmarOcultar`): o
//! "Ocultar" do menu da minha mensagem, sem janela de verdade, com o banco em memória e o servidor
//! e o socket falsos (nada sai da máquina):
//! - a confirmação do web (a da 1.6), de perigo, com o foco no "Cancelar": o Enter e o
//!   "Cancelar" não ocultam, e o foco volta para onde estava;
//! - o "Ocultar" manda o `DELETE /mensagem?id=`, a bolha vira "Mensagem oculta" (sem o menu) e a
//!   lista das conversas é relida;
//! - na agendada que não saiu, a confirmação é a "Cancelar mensagem agendada", e ela some;
//! - a recusa do servidor vira o aviso "Não foi possível ocultar", com o texto dele.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::controls::{Popover, VirtualList};
use aylis::core::{ComponentId, Key, KeyEvent, Modifiers, PointF, PointerButton, PointerEvent, RectF, Ui};
use conversa::componentes::dialogos;
use conversa::generated::ButtonStyle;
use conversa::generated::{FrmChatComponents, FrmConfirmacao, FrmConfirmacaoComponents, Label};
use conversa::telas::chat::ligacao as chat;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

const PRAZO: Duration = Duration::from_secs(10);
/// O tempo em que nada deve acontecer (a tela já teve as voltas dela).
const QUIETO: Duration = Duration::from_millis(300);
const SENHA: &str = "senha-do-teste-do-ocultar";
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;
const RECUSA: &str = "Você não tem permissão para: ocultar as próprias mensagens.";

/// As linhas do chat, na ordem: a do Bruno, as minhas duas e a minha agendada para amanhã.
const DO_BRUNO: usize = 0;
const MINHA: usize = 1;
const OUTRA_MINHA: usize = 2;
const AGENDADA: usize = 3;
const ID_DA_MINHA: i64 = 501;
const ID_DA_OUTRA: i64 = 502;
const ID_DA_AGENDADA: i64 = 503;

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

/// Uma mensagem de texto vista, no formato do `GET /mensagens`.
fn mensagem(id: i64, remetente_id: i64, minuto: i64, conteudo: &str) -> serde_json::Value {
    let remetente = if remetente_id == EU { "Ana" } else { "Bruno" };
    serde_json::json!({
        "id": id,
        "remetente_id": remetente_id,
        "remetente": remetente,
        "conversa_id": DIRETA,
        "inserida": format!("2026-11-15T13:{minuto:02}:00.000Z"),
        "recebida": true,
        "visualizada": true,
        "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": conteudo}],
    })
}

/// Amanhã, nesta hora: a agendada ainda não saiu em nenhum momento do teste.
fn amanha() -> String {
    (OffsetDateTime::now_utc() + time::Duration::days(1))
        .format(&Rfc3339)
        .expect("a data")
}

fn mensagens() -> serde_json::Value {
    let mut agendada = mensagem(ID_DA_AGENDADA, EU, 45, "Lembrete: a reunião é às nove.");
    agendada["visivel_em"] = amanha().into();
    serde_json::json!([
        mensagem(500, BRUNO, 40, "Você vem amanhã para a reunião das nove?"),
        mensagem(ID_DA_MINHA, EU, 41, "Vou sim. Levo os números do trimestre."),
        mensagem(ID_DA_OUTRA, EU, 42, "Mando a pauta hoje à noite."),
        agendada,
    ])
}

/// O que o servidor faz com o `DELETE /mensagem` (§10.9): a agendada que não saiu é apagada, e a
/// resposta é a linha dela (sem `excluida_em`); a que saiu fica marcada, e a resposta é a marca.
fn ocultar_no_servidor(lista: &mut serde_json::Value, id: i64) -> Option<serde_json::Value> {
    let mensagens = lista.as_array_mut()?;
    let indice = mensagens.iter().position(|m| m["id"].as_i64() == Some(id))?;
    let agendada = mensagens[indice]["visivel_em"]
        .as_str()
        .and_then(|v| OffsetDateTime::parse(v, &Rfc3339).ok())
        .is_some_and(|v| v > OffsetDateTime::now_utc());
    if agendada {
        let apagada = mensagens.remove(indice);
        return Some(serde_json::json!({
            "id": id, "usuario_id": EU, "conversa_id": DIRETA, "inserida": apagada["inserida"],
            "alterada": null, "visivel_em": apagada["visivel_em"], "excluida_em": null, "excluida_por": null,
            "conteudo": {"id": 9000 + id, "mensagem_id": id, "ordem": 1, "tipo": 1, "conteudo": apagada["conteudos"][0]["conteudo"]}
        }));
    }
    let quando = "2026-11-15T14:00:00.000Z";
    mensagens[indice]["excluida_em"] = quando.into();
    Some(serde_json::json!({"id": id, "conversa_id": DIRETA, "excluida_em": quando}))
}

/// O servidor falso: a lista da *fixture*, os contatos, as mensagens da direta e o `DELETE
/// /mensagem` (que oculta ou apaga, como o servidor, ou recusa com o 403 da permissão).
struct Servidor {
    http: ServidorHttpFalso,
    recusar: Arc<AtomicBool>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let lista = Arc::new(Mutex::new(mensagens()));
        let recusar = Arc::new(AtomicBool::new(false));
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        http.despachar({
            let lista = Arc::clone(&lista);
            let recusar = Arc::clone(&recusar);
            move |r| match (r.metodo.as_str(), r.caminho()) {
                ("GET", "/api/mensagens") if r.parametro("conversa").as_deref() == Some("42") => {
                    Some(RespostaFalsa::json(200, &lista.lock().expect("a lista").to_string()))
                }
                ("DELETE", "/api/mensagem") if recusar.load(Ordering::SeqCst) => Some(RespostaFalsa::json(
                    403,
                    &serde_json::json!({"error": RECUSA}).to_string(),
                )),
                ("DELETE", "/api/mensagem") => {
                    let id: i64 = r.parametro("id")?.parse().ok()?;
                    let resposta = ocultar_no_servidor(&mut lista.lock().expect("a lista"), id)?;
                    Some(RespostaFalsa::json(200, &resposta.to_string()))
                }
                ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                ("POST", "/api/conversa/gravando" | "/api/conversa/digitando") => Some(RespostaFalsa::json(200, "{}")),
                _ => sincronizacao_vazia(r),
            }
        });
        Self { http, recusar }
    }

    /// Os ids dos `DELETE /mensagem` recebidos, na ordem.
    fn ocultadas(&self) -> Vec<i64> {
        self.http
            .recebidas_em("DELETE", "/api/mensagem")
            .iter()
            .filter_map(|r| r.parametro("id")?.parse().ok())
            .collect()
    }

    /// Quantas vezes a lista das conversas foi pedida.
    fn listas(&self) -> usize {
        self.http.recebidas_em("GET", "/api/conversas").len()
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
    while !nucleo.conversas().atuais().iter().any(|c| c.id == DIRETA) {
        assert!(inicio.elapsed() < PRAZO, "a direta na lista");
        std::thread::sleep(Duration::from_millis(5));
    }
    nucleo
}

/// O que o teste guarda (o servidor e o socket ficam vivos até o fim).
struct Cenario {
    _rt: tokio::runtime::Runtime,
    servidor: Servidor,
    _socket: Arc<SocketFalso>,
    _pasta: tempfile::TempDir,
    nucleo: Nucleo,
}

fn cenario() -> Cenario {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    Cenario {
        _rt: rt,
        servidor,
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

/// A janela principal e o chat da direta abertos, com as quatro mensagens à mostra.
fn abrir_o_chat(ui: &mut Ui, nucleo: &Nucleo) -> (ComponentId, FrmChatComponents) {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    let lista = c.lstMensagens.id;
    assert!(
        esperar(ui, |ui| c.lstMensagens.item_count(ui) == 4
            && (0..4).all(|i| VirtualList::visible(ui, lista).contains(&i))),
        "as quatro mensagens à mostra"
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

/// A bolha à mostra na linha `indice` (a de texto ou a oculta, de um lado ou do outro).
fn bolha(ui: &Ui, c: &FrmChatComponents, indice: usize) -> ComponentId {
    [
        c.pnlBolhaOutro.id,
        c.pnlBolhaPropria.id,
        c.pnlOcultaOutro.id,
        c.pnlOcultaPropria.id,
    ]
    .into_iter()
    .map(|modelo| na_linha(ui, c, indice, modelo))
    .find(|&id| visivel(ui, id))
    .unwrap_or_else(|| panic!("a linha {indice} tem bolha"))
}

/// A linha `indice` mostra a minha oculta: a bolha "Mensagem oculta", sem a de texto.
fn oculta_na_linha(ui: &Ui, c: &FrmChatComponents, indice: usize) -> bool {
    let texto = Label {
        id: na_linha(ui, c, indice, c.lblOcultaPropria.id),
    };
    visivel(ui, na_linha(ui, c, indice, c.pnlOcultaPropria.id))
        && !visivel(ui, na_linha(ui, c, indice, c.pnlBolhaPropria.id))
        && texto.text(ui) == "Mensagem oculta"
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

fn tecla_com(ui: &mut Ui, form: ComponentId, key: Key, modifiers: Modifiers) {
    ui.key_down(
        form,
        KeyEvent {
            key,
            modifiers,
            ..KeyEvent::default()
        },
    );
    ui.process_posted();
    ui.update_layout();
}

fn tecla(ui: &mut Ui, form: ComponentId, key: Key) {
    tecla_com(ui, form, key, Modifiers::default());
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

/// O "Ocultar" do menu aberto.
fn clicar_no_ocultar(ui: &mut Ui, c: &FrmChatComponents) {
    assert!(c.btnOcultarMensagem.visible(ui), "o Ocultar no menu");
    assert!(ui.click(c.btnOcultarMensagem.id), "o clique no Ocultar");
    ui.process_posted();
    ui.update_layout();
}

/// O diálogo aberto: o form e os componentes.
fn dialogo(ui: &mut Ui) -> (ComponentId, FrmConfirmacaoComponents) {
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_some()), "o diálogo abre");
    let form = dialogos::aberto(ui).expect("o diálogo");
    (
        form,
        FrmConfirmacao::components_of(ui, form).expect("os componentes do diálogo"),
    )
}

/// O que o diálogo aberto mostra: o título, a mensagem, o confirmar e o cancelar.
fn textos(ui: &Ui, d: &FrmConfirmacaoComponents) -> [String; 4] {
    [
        d.lblTitulo.text(ui),
        d.lblMensagem.text(ui),
        d.btnConfirmar.text(ui),
        d.btnCancelar.text(ui),
    ]
}

/// A pasta das fotos: `CONVERSA_FOTOS` ou `target/fotos` na raiz do *workspace*.
fn pasta_das_fotos() -> PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// O "Ocultar" da minha pede a confirmação do web (W `DialogoConfirmacao`, a da 1.6): de perigo,
/// com o botão vermelho e o foco no "Cancelar". O Enter sem pensar e o "Cancelar" não ocultam: nada
/// vai ao servidor, a bolha fica, e o foco volta ao texto da mensagem.
#[test]
fn o_ocultar_pede_a_confirmacao_do_web_e_cancelar_nao_oculta() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario.nucleo);

    // A do Bruno não tem o "Ocultar" (7.2).
    abrir_o_menu(ui, principal, &c, DO_BRUNO);
    assert!(!c.btnOcultarMensagem.visible(ui), "só na minha");
    tecla(ui, principal, Key::Escape);
    assert!(!Popover::is_open(ui, c.popAcoesMensagem.id), "o Esc fecha o menu");

    abrir_o_menu(ui, principal, &c, MINHA);
    clicar_no_ocultar(ui, &c);
    assert!(!Popover::is_open(ui, c.popAcoesMensagem.id), "o menu fecha");
    let (janela, d) = dialogo(ui);
    assert_eq!(
        textos(ui, &d),
        [
            "Ocultar mensagem",
            "Ela continua na conversa, marcada como oculta.",
            "Ocultar",
            "Cancelar"
        ]
    );
    assert_eq!(
        d.btnConfirmar.style(ui),
        ButtonStyle::Danger,
        "o botão de confirmar fica vermelho"
    );
    assert_eq!(ui.focused(janela), Some(d.btnCancelar.id), "o foco começa no Cancelar");
    tecla(ui, janela, Key::Enter);
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_none()), "o Enter cancela");

    // Pelo teclado (o Shift+F10 no texto): o "Cancelar" fecha, e o foco volta ao texto.
    let texto = na_linha(ui, &c, OUTRA_MINHA, c.mdTextoPropria.id);
    ui.set_focus(texto);
    let shift = Modifiers {
        shift: true,
        ..Modifiers::default()
    };
    tecla_com(ui, principal, Key::F(10), shift);
    assert!(Popover::is_open(ui, c.popAcoesMensagem.id), "o Shift+F10 abre o menu");
    clicar_no_ocultar(ui, &c);
    let (_, d) = dialogo(ui);
    assert!(ui.click(d.btnCancelar.id), "o clique no Cancelar");
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_none()), "o Cancelar fecha");
    assert_eq!(ui.focused(principal), Some(texto), "o foco volta ao texto");

    sossegar(ui);
    assert_eq!(cenario.servidor.ocultadas(), Vec::<i64>::new(), "nada foi ao servidor");
    assert!(!oculta_na_linha(ui, &c, MINHA) && !oculta_na_linha(ui, &c, OUTRA_MINHA));
    assert_eq!(c.lstMensagens.item_count(ui), 4);
}

/// O "Ocultar" confirmado manda o `DELETE /mensagem?id=`; com o `excluida_em` da resposta, a bolha
/// vira "Mensagem oculta" (sem o menu nem o botão de ações), e a lista das conversas é relida (a
/// prévia passa a dizer "Mensagem oculta").
#[test]
fn ocultar_manda_o_delete_e_a_bolha_vira_mensagem_oculta() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario.nucleo);
    let listas = cenario.servidor.listas();

    abrir_o_menu(ui, principal, &c, MINHA);
    clicar_no_ocultar(ui, &c);
    let (_, d) = dialogo(ui);
    assert!(ui.click(d.btnConfirmar.id), "o clique no Ocultar do diálogo");
    assert!(
        esperar(ui, |ui| dialogos::aberto(ui).is_none()
            && oculta_na_linha(ui, &c, MINHA)),
        "a bolha vira Mensagem oculta"
    );
    assert_eq!(cenario.servidor.ocultadas(), [ID_DA_MINHA]);
    assert!(
        esperar(ui, |_| cenario.servidor.listas() > listas),
        "a lista das conversas é relida"
    );
    assert_eq!(c.lstMensagens.item_count(ui), 4, "continua na conversa");
    assert!(!oculta_na_linha(ui, &c, OUTRA_MINHA), "a outra fica como estava");

    // A oculta não abre mais o menu.
    clicar_com(ui, principal, meio(ui, bolha(ui, &c, MINHA)), PointerButton::Secondary);
    sossegar(ui);
    assert!(!Popover::is_open(ui, c.popAcoesMensagem.id), "a oculta fica sem menu");
}

/// Na minha agendada que ainda não saiu, a confirmação é a de cancelar o envio (W: "Cancelar
/// mensagem agendada", "Cancelar envio" e "Voltar"), também de perigo; confirmada, a agendada some
/// da conversa.
#[test]
fn na_agendada_a_confirmacao_e_cancelar_o_envio_e_ela_some() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario.nucleo);

    abrir_o_menu(ui, principal, &c, AGENDADA);
    clicar_no_ocultar(ui, &c);
    let (janela, d) = dialogo(ui);
    assert_eq!(
        textos(ui, &d),
        [
            "Cancelar mensagem agendada",
            "Ela não será enviada.",
            "Cancelar envio",
            "Voltar"
        ]
    );
    assert_eq!(d.btnConfirmar.style(ui), ButtonStyle::Danger);
    assert_eq!(ui.focused(janela), Some(d.btnCancelar.id), "o foco começa no Voltar");
    assert!(ui.click(d.btnConfirmar.id), "o clique no Cancelar envio");
    assert!(
        esperar(ui, |ui| dialogos::aberto(ui).is_none()
            && c.lstMensagens.item_count(ui) == 3),
        "a agendada some"
    );
    assert_eq!(cenario.servidor.ocultadas(), [ID_DA_AGENDADA]);
    sossegar(ui);
    assert_eq!(c.lstMensagens.item_count(ui), 3);
    assert!((0..3).all(|i| !oculta_na_linha(ui, &c, i)), "nenhuma outra fica oculta");
}

/// A recusa do servidor (a permissão `ocultar`) vira o aviso do web, "Não foi possível ocultar",
/// com o texto dele; a bolha fica como estava.
#[test]
fn a_recusa_do_servidor_avisa_com_o_texto_dele() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario.nucleo);
    cenario.servidor.recusar.store(true, Ordering::SeqCst);

    abrir_o_menu(ui, principal, &c, OUTRA_MINHA);
    clicar_no_ocultar(ui, &c);
    let (_, d) = dialogo(ui);
    assert!(ui.click(d.btnConfirmar.id), "o clique no Ocultar do diálogo");
    let titulo = |ui: &Ui| {
        dialogos::aberto(ui)
            .and_then(|f| FrmConfirmacao::components_of(ui, f))
            .map(|d| d.lblTitulo.text(ui))
    };
    assert!(
        esperar(ui, |ui| titulo(ui).as_deref() == Some("Não foi possível ocultar")),
        "o aviso abre"
    );
    let (_, aviso) = dialogo(ui);
    assert_eq!(aviso.lblMensagem.text(ui), RECUSA);
    assert!(!aviso.btnCancelar.visible(ui), "só o OK");
    assert!(ui.click(aviso.btnConfirmar.id));
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_none()), "o OK fecha o aviso");
    assert_eq!(cenario.servidor.ocultadas(), [ID_DA_OUTRA]);
    assert!(!oculta_na_linha(ui, &c, OUTRA_MINHA), "a bolha fica como estava");
}

/// As fotos da 7.5 (o menu da minha com o "Ocultar", a confirmação, a bolha oculta e a
/// confirmação da agendada), desenhadas pelo renderizador da janela, fora da tela, com os
/// servidores falsos. Não roda com os outros testes: `cargo test -p conversa --test ocultar fotos
/// -- --ignored`. Antes da 7.5, o "Ocultar" não abre nada, e a foto do diálogo não sai.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_do_ocultar() {
    let cenario = cenario();
    let mut h = conversa::app_com(cenario.nucleo.clone())
        .expect("o app abre")
        .headless();
    let (principal, c) = abrir_o_chat(&mut h.ui, &cenario.nucleo);
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    let prefixo = std::env::var("CONVERSA_FOTOS_PREFIXO").unwrap_or_else(|_| "ocultar-depois".into());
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
    // O diálogo é uma janela dele: a foto é do form do diálogo.
    let foto_do_dialogo = |h: &mut aylis::headless::Headless, nome: &str| -> bool {
        for _ in 0..20 {
            h.ui.process_posted();
            h.settle();
            std::thread::sleep(Duration::from_millis(5));
        }
        let Some(form) = dialogos::aberto(&h.ui) else {
            return false;
        };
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
        true
    };
    let confirmar = |h: &mut aylis::headless::Headless| {
        if let Some(form) = dialogos::aberto(&h.ui) {
            let d = FrmConfirmacao::components_of(&h.ui, form).expect("os componentes do diálogo");
            h.ui.click(d.btnConfirmar.id);
            esperar(&mut h.ui, |ui| dialogos::aberto(ui).is_none());
        }
    };

    abrir_o_menu(&mut h.ui, principal, &c, MINHA);
    foto(&mut h, "menu");
    clicar_no_ocultar(&mut h.ui, &c);
    foto(&mut h, "depois-do-clique");
    if foto_do_dialogo(&mut h, "dialogo") {
        confirmar(&mut h);
        assert!(
            esperar(&mut h.ui, |ui| oculta_na_linha(ui, &c, MINHA)),
            "a bolha oculta"
        );
        foto(&mut h, "oculta");
    }

    abrir_o_menu(&mut h.ui, principal, &c, AGENDADA);
    clicar_no_ocultar(&mut h.ui, &c);
    if foto_do_dialogo(&mut h, "dialogo-da-agendada") {
        confirmar(&mut h);
        assert!(
            esperar(&mut h.ui, |ui| c.lstMensagens.item_count(ui) == 3),
            "a agendada some"
        );
        foto(&mut h, "agendada-cancelada");
    }
}
