//! Testes da 7.19 e da 7.26 (`TODO.md`, FC-521, FC-525, MSG-21, ENV-24, ENV-27; W
//! `MessageBubble.vue`, `MensagemAcoes.vue` e `MessageList.vue`; K `ConfirmacaoNaBolha`): a
//! confirmação de leitura no chat, sem janela de verdade, com o banco em memória e o servidor e o
//! socket falsos (nada sai da máquina).
//!
//! - o chip embaixo da bolha: "Confirmar leitura" para quem a mensagem pede, "Aguardando
//!   confirmação" na minha que pede; a oculta fica sem;
//! - o clique no "Confirmar leitura" manda o `POST /mensagem/confirmar`, e o chip vira "Leitura
//!   confirmada" (com o destaque) quando a mensagem relida chega;
//! - o 403 de quem não está na lista (S25) avisa com o título do web e o texto do servidor;
//! - "Pedir confirmação de leitura" no menu da minha recente: o `POST
//!   /mensagem/pedir-confirmacao` sem lista (a direta) e o chip "Aguardando confirmação"; o item
//!   não aparece na mensagem de outra pessoa nem na minha que já pede.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::controls::{Popover, VirtualList};
use aylis::core::{ComponentId, Key, KeyEvent, Modifiers, PointF, PointerButton, PointerEvent, RectF, Ui};
use conversa::componentes::dialogos;
use conversa::generated::{Button, FrmChatComponents, FrmConfirmacao};
use conversa::telas::chat::ligacao as chat;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};
use time::OffsetDateTime;

const PRAZO: Duration = Duration::from_secs(10);
/// O tempo em que nada deve acontecer (a tela já teve as voltas dela).
const QUIETO: Duration = Duration::from_millis(300);
const SENHA: &str = "senha-do-teste-da-confirmacao";
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;
const FORA_DA_LISTA: &str = "Você não está entre quem precisa confirmar a leitura desta mensagem.";

/// As linhas do chat, na ordem: a do Bruno que me pede confirmação, a minha que já pede, a minha
/// oculta que pedia e a minha de agora há pouco, sem pedido.
const DO_BRUNO: usize = 0;
const MINHA_PEDINDO: usize = 1;
const OCULTA: usize = 2;
const RECENTE: usize = 3;
const ID_DO_BRUNO: i64 = 400;
const ID_RECENTE: i64 = 403;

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

/// `em` no formato do servidor.
fn iso(em: OffsetDateTime) -> String {
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.000Z",
        em.year(),
        u8::from(em.month()),
        em.day(),
        em.hour(),
        em.minute(),
        em.second()
    )
}

/// Uma mensagem vista, no formato do `GET /mensagens`.
fn mensagem(id: i64, remetente_id: i64, inserida: &str, conteudo: &str) -> serde_json::Value {
    let remetente = if remetente_id == EU { "Ana Souza" } else { "Bruno Lima" };
    serde_json::json!({
        "id": id,
        "remetente_id": remetente_id,
        "remetente": remetente,
        "conversa_id": DIRETA,
        "inserida": inserida,
        "recebida": true,
        "visualizada": true,
        "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": conteudo}],
    })
}

/// A `confirmacao` como o servidor a calcula para a Ana: `para_mim` = ela está na lista.
fn confirmacao(para_mim: bool, confirmei: bool) -> serde_json::Value {
    let (destinatario, nome) = if para_mim {
        (EU, "Ana Souza")
    } else {
        (BRUNO, "Bruno Lima")
    };
    let usuarios = if confirmei {
        serde_json::json!([{"usuario_id": EU, "nome": "Ana Souza", "avatar_url": null, "confirmada_em": "2026-11-15T13:30:00.000Z"}])
    } else {
        serde_json::json!([])
    };
    serde_json::json!({
        "total": 1,
        "confirmou": para_mim && confirmei,
        "pode_confirmar": para_mim && !confirmei,
        "destinatarios": [{"usuario_id": destinatario, "nome": nome}],
        "usuarios": usuarios,
    })
}

fn mensagens() -> serde_json::Value {
    let mut do_bruno = mensagem(400, BRUNO, "2026-11-15T13:00:00.000Z", "Leia o regulamento, por favor.");
    do_bruno["confirmacao"] = confirmacao(true, false);
    let mut pedindo = mensagem(401, EU, "2026-11-15T13:01:00.000Z", "Mandei a pauta.");
    pedindo["confirmacao"] = confirmacao(false, false);
    let mut oculta = mensagem(402, EU, "2026-11-15T13:02:00.000Z", "Mensagem que eu ocultei");
    oculta["confirmacao"] = confirmacao(false, false);
    oculta["excluida_em"] = "2026-11-15T13:03:00.000Z".into();
    // A de agora há pouco: ainda dá para pedir a confirmação (até 24 h).
    let recente = mensagem(
        403,
        EU,
        &iso(OffsetDateTime::now_utc() - time::Duration::hours(1)),
        "Chego às nove.",
    );
    serde_json::json!([do_bruno, pedindo, oculta, recente])
}

/// O servidor falso: a lista da *fixture*, os contatos, as mensagens da direta e as duas rotas da
/// confirmação, que mudam as mensagens (ou recusam).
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
                ("POST", "/api/mensagem/confirmar") if recusar.load(Ordering::SeqCst) => Some(RespostaFalsa::json(
                    403,
                    &serde_json::json!({"error": FORA_DA_LISTA}).to_string(),
                )),
                ("POST", "/api/mensagem/confirmar") => {
                    let mut lista = lista.lock().expect("a lista");
                    lista[0]["confirmacao"] = confirmacao(true, true);
                    Some(RespostaFalsa::json(200, r#"{"mensagem_id":400}"#))
                }
                ("POST", "/api/mensagem/pedir-confirmacao") => {
                    let mut lista = lista.lock().expect("a lista");
                    lista[3]["confirmacao"] = confirmacao(false, false);
                    Some(RespostaFalsa::json(200, &confirmacao(false, false).to_string()))
                }
                ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                _ => sincronizacao_vazia(r),
            }
        });
        Self { http, recusar }
    }

    /// Os corpos dos `POST` recebidos em `caminho`, na ordem.
    fn corpos(&self, caminho: &str) -> Vec<serde_json::Value> {
        self.http
            .recebidas_em("POST", caminho)
            .iter()
            .filter_map(|r| serde_json::from_str(r.corpo_texto()?).ok())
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

/// O chip da confirmação de um lado da linha `indice` (a cópia).
fn chip(ui: &Ui, c: &FrmChatComponents, indice: usize, propria: bool) -> Button {
    let modelo = if propria {
        c.btnConfirmacaoPropria.id
    } else {
        c.btnConfirmacaoOutro.id
    };
    Button {
        id: na_linha(ui, c, indice, modelo),
    }
}

/// O que o chip à mostra na linha `indice` diz, com `*` quando destacado; `None` sem chip.
fn o_chip(ui: &Ui, c: &FrmChatComponents, indice: usize) -> Option<String> {
    [false, true]
        .into_iter()
        .map(|propria| chip(ui, c, indice, propria))
        .find(|b| visivel(ui, b.id))
        .map(|b| {
            let marca = if b.style(ui) == conversa::generated::ButtonStyle::ReacaoReagiu {
                "*"
            } else {
                ""
            };
            format!("{}{marca}", b.text(ui))
        })
}

/// A bolha à mostra na linha `indice`.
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
        modifiers: Modifiers::default(),
        ..PointerEvent::default()
    }
}

fn clicar_com(ui: &mut Ui, form: ComponentId, posicao: PointF, botao: PointerButton) {
    ui.pointer_move(form, mouse(posicao, PointerButton::Primary));
    ui.process_posted();
    ui.update_layout();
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
    let na_bolha = meio(ui, bolha(ui, c, indice));
    clicar_com(ui, principal, na_bolha, PointerButton::Secondary);
    assert!(
        esperar(ui, |ui| Popover::is_open(ui, c.popAcoesMensagem.id)),
        "o menu da linha {indice} abre"
    );
}

/// O diálogo aberto: (o título, a mensagem).
fn dialogo(ui: &mut Ui) -> (String, String) {
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_some()), "o diálogo abre");
    let form = dialogos::aberto(ui).expect("o diálogo");
    let d = FrmConfirmacao::components_of(ui, form).expect("os componentes do diálogo");
    (d.lblTitulo.text(ui), d.lblMensagem.text(ui))
}

#[test]
fn o_chip_mostra_confirmar_para_mim_aguardando_na_minha_e_a_oculta_fica_sem() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (_, c) = abrir_o_chat(ui, &cenario.nucleo);

    assert_eq!(o_chip(ui, &c, DO_BRUNO).as_deref(), Some("Confirmar leitura"));
    assert!(visivel(ui, chip(ui, &c, DO_BRUNO, false).id), "do lado do Bruno");
    assert_eq!(o_chip(ui, &c, MINHA_PEDINDO).as_deref(), Some("Aguardando confirmação"));
    assert!(visivel(ui, chip(ui, &c, MINHA_PEDINDO, true).id), "do meu lado");
    // A dica diz quem falta.
    assert_eq!(
        chip(ui, &c, MINHA_PEDINDO, true).hint(ui),
        "Falta confirmar\nBruno Lima"
    );
    // Embaixo da bolha.
    let b = lugar(ui, bolha(ui, &c, DO_BRUNO));
    let o = lugar(ui, chip(ui, &c, DO_BRUNO, false).id);
    assert!(o.y >= b.bottom() - 0.5, "embaixo da bolha: {o:?} {b:?}");
    // A oculta e a sem pedido ficam sem.
    assert_eq!(o_chip(ui, &c, OCULTA), None);
    assert_eq!(o_chip(ui, &c, RECENTE), None);
}

#[test]
fn confirmar_manda_o_post_e_o_chip_vira_leitura_confirmada_com_a_resposta() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (_, c) = abrir_o_chat(ui, &cenario.nucleo);

    assert!(ui.click(chip(ui, &c, DO_BRUNO, false).id));
    assert!(
        esperar(ui, |ui| o_chip(ui, &c, DO_BRUNO).as_deref()
            == Some("Leitura confirmada*")),
        "o chip depois da resposta: {:?}",
        o_chip(ui, &c, DO_BRUNO)
    );
    assert_eq!(
        cenario.servidor.corpos("/api/mensagem/confirmar"),
        [serde_json::json!({"mensagem_id": ID_DO_BRUNO})]
    );
    // Confirmada, o clique não manda de novo.
    assert!(ui.click(chip(ui, &c, DO_BRUNO, false).id));
    sossegar(ui);
    assert_eq!(cenario.servidor.corpos("/api/mensagem/confirmar").len(), 1);
}

#[test]
fn o_403_de_quem_nao_esta_na_lista_avisa_com_o_texto_do_servidor() {
    let cenario = cenario();
    cenario.servidor.recusar.store(true, Ordering::SeqCst);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (_, c) = abrir_o_chat(ui, &cenario.nucleo);

    assert!(ui.click(chip(ui, &c, DO_BRUNO, false).id));

    assert_eq!(
        dialogo(ui),
        (
            "Não foi possível confirmar a leitura".to_owned(),
            FORA_DA_LISTA.to_owned()
        )
    );
    assert_eq!(o_chip(ui, &c, DO_BRUNO).as_deref(), Some("Confirmar leitura"));
}

#[test]
fn pedir_confirmacao_pelo_menu_da_minha_recente_mostra_o_aguardando() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario.nucleo);

    // Na do Bruno e na minha que já pede, o item não aparece.
    for indice in [DO_BRUNO, MINHA_PEDINDO] {
        abrir_o_menu(ui, principal, &c, indice);
        assert!(!visivel(ui, c.btnPedirConfirmacao.id), "sem o item na linha {indice}");
        tecla(ui, principal, Key::Escape);
        assert!(esperar(ui, |ui| !Popover::is_open(ui, c.popAcoesMensagem.id)));
    }

    abrir_o_menu(ui, principal, &c, RECENTE);
    assert!(visivel(ui, c.btnPedirConfirmacao.id), "o item na minha recente");
    assert_eq!(c.btnPedirConfirmacao.text(ui), "Pedir confirmação de leitura");
    assert!(ui.click(c.btnPedirConfirmacao.id));

    assert!(
        esperar(ui, |ui| o_chip(ui, &c, RECENTE).as_deref()
            == Some("Aguardando confirmação")),
        "o chip depois do pedido: {:?}",
        o_chip(ui, &c, RECENTE)
    );
    // Na direta, sem a lista: o servidor pede à outra pessoa.
    assert_eq!(
        cenario.servidor.corpos("/api/mensagem/pedir-confirmacao"),
        [serde_json::json!({"mensagem_id": ID_RECENTE})]
    );
}

fn pasta_das_fotos() -> PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// As fotos da confirmação de leitura (os chips e o menu com o "Pedir confirmação de leitura"),
/// desenhadas pelo renderizador da janela, fora da tela, com os servidores falsos. Não roda com
/// os outros testes: `cargo test -p conversa --test confirmacao_no_chat fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_da_confirmacao() {
    let cenario = cenario();
    let mut h = conversa::app_com(cenario.nucleo.clone())
        .expect("o app abre")
        .headless();
    let (principal, c) = abrir_o_chat(&mut h.ui, &cenario.nucleo);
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
    foto(&mut h, "confirmacao-chips.png");

    abrir_o_menu(&mut h.ui, principal, &c, RECENTE);
    foto(&mut h, "confirmacao-menu.png");
    tecla(&mut h.ui, principal, Key::Escape);

    assert!(h.ui.click(chip(&h.ui, &c, DO_BRUNO, false).id));
    assert!(esperar(&mut h.ui, |ui| o_chip(ui, &c, DO_BRUNO).as_deref()
        == Some("Leitura confirmada*")));
    foto(&mut h, "confirmacao-confirmada.png");
}
