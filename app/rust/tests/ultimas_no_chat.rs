//! Teste da 3.15 (`TODO.md`, MSG-03 e MSG-05; doc 03 §7.11; W `MessageList.vue` e
//! `useScrollManager.ts`): a linha "Últimas" e a rolagem do chat. Sem janela de verdade, com o
//! banco em memória e o servidor e o socket falsos (nada sai da máquina). O foco é o aviso que a
//! plataforma daria (`on_activate`, `on_deactivate`).
//!
//! - ao abrir com não lidas, a linha fica acima da primeira, e ela no alto da lista; sem não
//!   lidas, nenhuma linha, e a lista no fim;
//! - sem o foco, a que chega cria a linha acima dela, e as seguintes não a movem; depois de perder
//!   o foco, a próxima a leva;
//! - com a pessoa olhando perto do fim, a que chega não cria a linha, e a lista vai ao fim;
//! - longe do fim, o "Ir para o final" aparece, e a que chega fica no "Há novas mensagens"; os
//!   dois levam ao fim, e o aviso sai com a lista de volta perto do fim;
//! - a linha à mostra segura a lista quando ir ao fim a tiraria da tela;
//! - o chip de quem digita (3.17) só aparece com a lista no fim (até 56 px dele, W
//!   `usuarioNoFimDoChat`); longe, fica só a linha na borda do campo.

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::controls::{ScrollAlign, VirtualList};
use aylis::core::{ComponentId, EventArgs, Ui};
use conversa::generated::FrmChatComponents;
use conversa::telas::chat::ligacao as chat;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
/// O tempo em que nada deve mudar (a tela já teve as voltas dela).
const QUIETO: Duration = Duration::from_millis(300);
const SENHA: &str = "senha-do-teste-das-ultimas";
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;
/// O respiro acima da primeira não lida, na abertura.
const RESPIRO: f32 = 8.0;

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

/// O servidor falso: a lista da *fixture* (com as não lidas da direta contadas das mensagens dela),
/// os contatos, as mensagens da direta e o `POST /mensagem/visualizar`, que marca a vista.
struct Servidor {
    http: ServidorHttpFalso,
    mensagens: Arc<Mutex<Vec<serde_json::Value>>>,
}

impl Servidor {
    async fn com(mensagens: Vec<serde_json::Value>) -> Self {
        let http = ServidorHttpFalso::subir().await;
        let mensagens = Arc::new(Mutex::new(mensagens));
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        http.despachar({
            let mensagens = Arc::clone(&mensagens);
            move |r| match (r.metodo.as_str(), r.caminho()) {
                ("POST", "/api/mensagem/visualizar") => {
                    let corpo: serde_json::Value =
                        serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("o corpo é JSON");
                    let id = corpo["mensagem"].as_i64();
                    let mut mensagens = mensagens.lock().unwrap_or_else(PoisonError::into_inner);
                    for m in mensagens.iter_mut().filter(|m| m["id"].as_i64() == id) {
                        m["visualizada"] = true.into();
                    }
                    Some(RespostaFalsa::json(200, r#"{"sucesso":true}"#))
                }
                ("GET", "/api/mensagens") if r.parametro("conversa").as_deref() == Some("42") => {
                    let lista = mensagens.lock().unwrap_or_else(PoisonError::into_inner).clone();
                    Some(RespostaFalsa::json(200, &serde_json::Value::from(lista).to_string()))
                }
                ("GET", "/api/conversas") => {
                    let nao_lidas = mensagens
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .iter()
                        .filter(|m| m["remetente_id"] != EU && m["visualizada"] == false)
                        .count();
                    let mut lista: serde_json::Value =
                        serde_json::from_str(&fixtures::ler("conversas-casos.json")).expect("a fixture");
                    for c in lista.as_array_mut().into_iter().flatten() {
                        if c["id"] == DIRETA {
                            c["mensagens_sem_visualizar"] = nao_lidas.into();
                        }
                    }
                    Some(RespostaFalsa::json(200, &lista.to_string()))
                }
                ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                _ => sincronizacao_vazia(r),
            }
        });
        Self { http, mensagens }
    }

    /// Chegaram mais estas (o Bruno mandou).
    fn chegaram(&self, novas: impl IntoIterator<Item = serde_json::Value>) {
        self.mensagens
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .extend(novas);
    }
}

/// Uma mensagem de texto da direta, no formato do `GET /mensagens`, com o `texto` dado e a hora
/// `minuto` minutos depois das 14h de 2026-11-13.
fn mensagem_com(id: i64, remetente_id: i64, vista: bool, minuto: i64, texto: &str) -> serde_json::Value {
    let nome = if remetente_id == EU { "Ana" } else { "Bruno" };
    let quando = format!("2026-11-13T{:02}:{:02}:00.000Z", 14 + minuto / 60, minuto % 60);
    serde_json::json!({
        "id": id,
        "remetente_id": remetente_id,
        "remetente": nome,
        "conversa_id": DIRETA,
        "inserida": quando,
        "recebida": true,
        "visualizada": vista,
        "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": texto}],
    })
}

/// Uma do Bruno, com o texto "Mensagem {id}".
fn do_bruno(id: i64, vista: bool) -> serde_json::Value {
    mensagem_com(id, BRUNO, vista, id, &format!("Mensagem {id}"))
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

/// Tudo pronto para o teste: o servidor com as `mensagens`, o núcleo na conta e o *runtime*.
struct Cena {
    rt: tokio::runtime::Runtime,
    servidor: Servidor,
    nucleo: Nucleo,
    _socket: Arc<SocketFalso>,
    _pasta: tempfile::TempDir,
}

impl Cena {
    fn com(mensagens: Vec<serde_json::Value>) -> Self {
        let rt = runtime();
        let servidor = rt.block_on(Servidor::com(mensagens));
        let socket = SocketFalso::novo();
        let pasta = tempfile::tempdir().expect("pasta");
        let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
        Self {
            rt,
            servidor,
            nucleo,
            _socket: socket,
            _pasta: pasta,
        }
    }

    /// Chegaram estas do Bruno e já estão na tela (a carga das recentes, como depois do WS 2).
    fn chegaram(&self, ui: &mut Ui, c: &FrmChatComponents, novas: Vec<serde_json::Value>) {
        let antes = quantas(ui, c);
        let n = novas.len();
        self.servidor.chegaram(novas);
        self.rt
            .block_on(self.nucleo.mensagens().expect("com banco").carregar_recentes(DIRETA))
            .expect("as recentes");
        assert!(esperar(ui, |ui| quantas(ui, c) == antes + n), "as {n} na tela");
        sossegar(ui);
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

/// As voltas da tela por [`QUIETO`]: o que tinha de mudar, mudou.
fn sossegar(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < QUIETO {
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// O app com a janela principal (sem o foco ainda) e o chat da direta aberto, com as `n`
/// mensagens na lista e a `a_vista` à mostra.
fn abrir_o_chat(nucleo: &Nucleo, n: usize, a_vista: usize) -> (aylis::Application, ComponentId, FrmChatComponents) {
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    let lista = c.lstMensagens.id;
    assert!(
        esperar(ui, |ui| quantas(ui, &c) == n
            && VirtualList::visible(ui, lista).contains(&a_vista)),
        "as {n}, com a {a_vista} à mostra"
    );
    sossegar(ui);
    (app, principal, c)
}

fn quantas(ui: &Ui, c: &FrmChatComponents) -> usize {
    usize::try_from(c.lstMensagens.item_count(ui)).unwrap_or(0)
}

/// O aviso da plataforma à janela (`on_activate`, `on_deactivate`).
fn avisar(ui: &mut Ui, principal: ComponentId, evento: &str) {
    ui.fire(principal, evento, &EventArgs::None);
    ui.process_posted();
}

/// As linhas à vista com a "Últimas".
fn com_a_linha(ui: &Ui, c: &FrmChatComponents) -> Vec<usize> {
    let lista = c.lstMensagens.id;
    VirtualList::visible(ui, lista)
        .into_iter()
        .filter(|&i| {
            VirtualList::part(ui, lista, i, c.lytUltimas.id)
                .and_then(|p| ui.control(p))
                .is_some_and(|p| p.visible())
        })
        .collect()
}

/// Onde o item `i` começa na área da lista (0: no alto).
fn topo_na_lista(ui: &Ui, c: &FrmChatComponents, i: usize) -> Option<f32> {
    let lista = c.lstMensagens.id;
    VirtualList::item_span(ui, lista, i).map(|(inicio, _)| inicio - VirtualList::scroll_offset(ui, lista))
}

/// O item `i` à vista e inteiro na lista.
fn inteira(ui: &Ui, c: &FrmChatComponents, i: usize) -> bool {
    let lista = c.lstMensagens.id;
    let altura = ui.absolute_rect(lista).map_or(0.0, |r| r.height);
    VirtualList::visible(ui, lista).contains(&i)
        && VirtualList::item_span(ui, lista, i).is_some_and(|(inicio, tamanho)| {
            let topo = inicio - VirtualList::scroll_offset(ui, lista);
            topo >= -0.5 && topo + tamanho <= altura + 0.5
        })
}

fn no_fim(ui: &Ui, c: &FrmChatComponents) -> bool {
    inteira(ui, c, quantas(ui, c).saturating_sub(1))
}

#[test]
fn ao_abrir_com_nao_lidas_a_linha_fica_acima_da_primeira_e_ela_no_alto() {
    // Da 11 em diante, não lidas: muito mais que cabe na tela (o fim fica a mais de 1000 px).
    let cena = Cena::com((1..=60).map(|id| do_bruno(id, id <= 10)).collect());
    let (mut app, _principal, c) = abrir_o_chat(&cena.nucleo, 60, 10);
    let ui = &mut app.ui;
    assert_eq!(com_a_linha(ui, &c), [10], "a linha só na primeira não lida (a 11)");
    let topo = topo_na_lista(ui, &c, 10).expect("a 11 na lista");
    assert!((topo - RESPIRO).abs() <= 1.0, "a 11 no alto, com o respiro: {topo}");
    assert!(!no_fim(ui, &c), "a lista não foi ao fim");
    assert!(
        esperar(ui, |ui| c.btnIrAoFinal.visible(ui)),
        "longe do fim, o \"Ir para o final\""
    );
}

#[test]
fn ao_abrir_sem_nao_lidas_nenhuma_linha_e_a_lista_no_fim() {
    let cena = Cena::com((1..=40).map(|id| do_bruno(id, true)).collect());
    let (mut app, _principal, c) = abrir_o_chat(&cena.nucleo, 40, 39);
    let ui = &mut app.ui;
    assert_eq!(com_a_linha(ui, &c), [] as [usize; 0], "sem não lidas, nenhuma linha");
    assert!(no_fim(ui, &c), "a lista no fim");
    assert!(!c.btnIrAoFinal.visible(ui) && !c.btnNovasMensagens.visible(ui));
}

#[test]
fn sem_o_foco_a_que_chega_cria_a_linha_e_so_depois_de_perder_o_foco_a_proxima_a_leva() {
    let cena = Cena::com((1..=10).map(|id| do_bruno(id, true)).collect());
    let (mut app, principal, c) = abrir_o_chat(&cena.nucleo, 10, 9);
    let ui = &mut app.ui;
    assert_eq!(com_a_linha(ui, &c), [] as [usize; 0]);

    // Sem o foco: a 11 chega com a linha acima dela, e a lista vai até ela (perto do fim).
    cena.chegaram(ui, &c, vec![do_bruno(11, false)]);
    assert_eq!(com_a_linha(ui, &c), [10], "a linha acima da 11");
    assert!(no_fim(ui, &c), "a lista foi ao fim");
    // A 12 não move a linha.
    cena.chegaram(ui, &c, vec![do_bruno(12, false)]);
    assert_eq!(com_a_linha(ui, &c), [10], "a linha continua acima da 11");
    assert!(no_fim(ui, &c));

    // A janela perdeu o foco: a 13 leva a linha.
    avisar(ui, principal, "on_deactivate");
    cena.chegaram(ui, &c, vec![do_bruno(13, false)]);
    assert_eq!(com_a_linha(ui, &c), [12], "a linha acima da 13");
    // E a seguinte não a move de novo.
    cena.chegaram(ui, &c, vec![do_bruno(14, false)]);
    assert_eq!(com_a_linha(ui, &c), [12], "a linha continua acima da 13");
}

#[test]
fn olhando_perto_do_fim_a_que_chega_nao_cria_a_linha_e_a_lista_vai_ao_fim() {
    let cena = Cena::com((1..=30).map(|id| do_bruno(id, true)).collect());
    let (mut app, principal, c) = abrir_o_chat(&cena.nucleo, 30, 29);
    let ui = &mut app.ui;
    avisar(ui, principal, "on_activate");
    sossegar(ui);
    cena.chegaram(ui, &c, vec![do_bruno(31, false)]);
    assert_eq!(com_a_linha(ui, &c), [] as [usize; 0], "olhando, nenhuma linha");
    assert!(no_fim(ui, &c), "a lista foi ao fim");
    assert!(!c.btnNovasMensagens.visible(ui), "nada de aviso");
}

#[test]
fn longe_do_fim_o_ir_para_o_final_e_o_ha_novas_mensagens_levam_ao_fim() {
    let cena = Cena::com((1..=60).map(|id| do_bruno(id, true)).collect());
    let (mut app, _principal, c) = abrir_o_chat(&cena.nucleo, 60, 59);
    let ui = &mut app.ui;
    let lista = c.lstMensagens.id;
    assert!(!c.btnIrAoFinal.visible(ui), "no fim, sem o \"Ir para o final\"");
    // O texto e a seta do "Há novas mensagens" cabem no botão (no meio da faixa de baixo, ele
    // fica na largura do form, e não na do conteúdo).
    let pedida = ui.preferred_size(c.btnNovasMensagens.id).width;
    let declarada = c.btnNovasMensagens.width(ui) as f32;
    assert!(pedida <= declarada, "o texto cabe no botão: {pedida} > {declarada}");

    // Lá em cima: o "Ir para o final" aparece; o clique leva ao fim, e ele some.
    VirtualList::scroll_to_item(ui, lista, 0, ScrollAlign::Start, 0.0);
    assert!(esperar(ui, |ui| c.btnIrAoFinal.visible(ui)), "longe do fim, o botão");
    assert!(!c.btnNovasMensagens.visible(ui), "sem nada novo, sem o aviso");
    assert!(ui.click(c.btnIrAoFinal.id), "o clique no \"Ir para o final\"");
    assert!(
        esperar(ui, |ui| no_fim(ui, &c) && !c.btnIrAoFinal.visible(ui)),
        "foi ao fim, e o botão sumiu"
    );

    // Lá em cima de novo, chega a 61: a lista fica, e o "Há novas mensagens" aparece.
    VirtualList::scroll_to_item(ui, lista, 0, ScrollAlign::Start, 0.0);
    assert!(esperar(ui, |ui| inteira(ui, &c, 0)), "no alto");
    cena.chegaram(ui, &c, vec![do_bruno(61, false)]);
    assert!(inteira(ui, &c, 0), "a lista ficou onde estava");
    assert!(
        esperar(ui, |ui| c.btnNovasMensagens.visible(ui)),
        "longe do fim, o \"Há novas mensagens\""
    );
    // O clique leva ao fim, e os dois somem.
    assert!(ui.click(c.btnNovasMensagens.id), "o clique no \"Há novas mensagens\"");
    assert!(
        esperar(ui, |ui| no_fim(ui, &c)
            && !c.btnNovasMensagens.visible(ui)
            && !c.btnIrAoFinal.visible(ui)),
        "foi ao fim, e os botões sumiram"
    );

    // O aviso também sai com a lista de volta perto do fim, sem o clique.
    VirtualList::scroll_to_item(ui, lista, 0, ScrollAlign::Start, 0.0);
    assert!(esperar(ui, |ui| inteira(ui, &c, 0)), "no alto");
    cena.chegaram(ui, &c, vec![do_bruno(62, false)]);
    assert!(esperar(ui, |ui| c.btnNovasMensagens.visible(ui)), "o aviso");
    VirtualList::scroll_to_item(ui, lista, 61, ScrollAlign::End, 0.0);
    assert!(
        esperar(ui, |ui| no_fim(ui, &c) && !c.btnNovasMensagens.visible(ui)),
        "perto do fim, o aviso sai"
    );
}

#[test]
fn o_chip_de_quem_digita_so_aparece_com_a_lista_no_fim() {
    let cena = Cena::com((1..=60).map(|id| do_bruno(id, true)).collect());
    let (mut app, _principal, c) = abrir_o_chat(&cena.nucleo, 60, 59);
    let ui = &mut app.ui;
    let lista = c.lstMensagens.id;
    let presenca = cena.nucleo.sincronizacao().expect("a sincronização").presenca();
    let chip = |ui: &Ui| c.pnlChipAtividade.visible(ui);
    let linha = |ui: &Ui| c.lytLinhaAtividade.visible(ui);

    // No fim, o Bruno digitando: a linha e o chip (W `usuarioNoFimDoChat`).
    presenca.marcar(false, DIRETA, BRUNO);
    assert!(esperar(ui, |ui| linha(ui) && chip(ui)), "no fim, a linha e o chip");
    assert_eq!(c.lblChipAtividade.text(ui), "Digitando...");
    // Lá em cima, só a linha: o chip ficaria por cima de mensagens que não são as últimas.
    VirtualList::scroll_to_item(ui, lista, 0, ScrollAlign::Start, 0.0);
    presenca.marcar(false, DIRETA, BRUNO);
    assert!(
        esperar(ui, |ui| inteira(ui, &c, 0) && !chip(ui)),
        "longe do fim, sem o chip"
    );
    assert!(linha(ui), "a linha continua");
    // De volta ao fim, o chip volta.
    presenca.marcar(false, DIRETA, BRUNO);
    assert!(ui.click(c.btnIrAoFinal.id), "o clique no \"Ir para o final\"");
    assert!(esperar(ui, |ui| no_fim(ui, &c) && chip(ui)), "no fim, o chip de novo");
    // Uns 40 px acima do fim ainda é o fim (o web conta até 56); a uns 120, não.
    VirtualList::scroll_to_item(ui, lista, 59, ScrollAlign::End, -40.0);
    presenca.marcar(false, DIRETA, BRUNO);
    sossegar(ui);
    assert!(chip(ui), "a 40 px do fim, o chip fica");
    VirtualList::scroll_to_item(ui, lista, 59, ScrollAlign::End, -120.0);
    presenca.marcar(false, DIRETA, BRUNO);
    assert!(esperar(ui, |ui| !chip(ui)), "a 120 px do fim, sem o chip");
    assert!(linha(ui));
}

#[test]
fn a_linha_a_mostra_segura_a_lista_quando_ir_ao_fim_a_tiraria_da_tela() {
    // As três últimas não lidas: a linha acima da 38, à mostra, com a lista no fim.
    let cena = Cena::com((1..=40).map(|id| do_bruno(id, id < 38)).collect());
    let (mut app, _principal, c) = abrir_o_chat(&cena.nucleo, 40, 39);
    let ui = &mut app.ui;
    let lista = c.lstMensagens.id;
    assert_eq!(com_a_linha(ui, &c), [37], "a linha acima da 38");
    assert!(no_fim(ui, &c), "a lista no fim (a 38 não sobe além dele)");
    let antes = VirtualList::scroll_offset(ui, lista);

    // Chegam mais do que cabe na tela de uma vez: ir ao fim tiraria a linha por cima.
    let altura = ui.absolute_rect(lista).expect("a lista").height;
    let linha = VirtualList::item_span(ui, lista, 10).expect("uma linha").1;
    let k = i64::try_from((altura / linha).ceil() as usize + 2).expect("poucas");
    cena.chegaram(ui, &c, (41..41 + k).map(|id| do_bruno(id, false)).collect());
    let depois = VirtualList::scroll_offset(ui, lista);
    assert!((depois - antes).abs() <= 1.0, "a lista ficou: {antes} → {depois}");
    assert_eq!(com_a_linha(ui, &c), [37], "a linha à mostra, no mesmo lugar");
    assert!(!no_fim(ui, &c), "a lista não foi ao fim");
}

/// A pasta das fotos: `CONVERSA_FOTOS` ou `target/fotos` na raiz do *workspace*.
fn pasta_das_fotos() -> std::path::PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// As voltas da tela sem janela, até a medida das linhas e o resto da fila passarem.
fn assentar(h: &mut aylis::headless::Headless) {
    for _ in 0..20 {
        h.ui.process_posted();
        h.settle();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// As fotos da 3.15, desenhadas pelo renderizador da janela, fora da tela, com os servidores
/// falsos (para a comparação visual com o web, 👤): a abertura com a linha "Últimas" acima da
/// primeira não lida, e a lista longe do fim com o "Ir para o final" e o "Há novas mensagens".
/// Não roda com os outros testes: `cargo test -p conversa --test ultimas_no_chat fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos das telas em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_da_linha_e_dos_botoes() {
    let textos = [
        (BRUNO, "Bom dia! Conseguiu ver a proposta que mandei ontem?"),
        (EU, "Bom dia! Vi, sim. Tenho umas dúvidas sobre o prazo."),
        (BRUNO, "Pode falar."),
        (EU, "A entrega em duas semanas cabe na equipe?"),
        (BRUNO, "Cabe, se a revisão for na sexta."),
        (EU, "Combinado, então."),
        (BRUNO, "Ótimo. Vou marcar a reunião."),
        (EU, "Obrigada!"),
        (BRUNO, "Marquei para as 10h."),
        (BRUNO, "Mandei o convite agora há pouco."),
        (BRUNO, "Se não der, me avise que eu troco."),
        (BRUNO, "E o relatório: você revisa até quinta?"),
    ];
    let mensagens: Vec<serde_json::Value> = (0_i64..)
        .zip(textos)
        .map(|(i, (quem, texto))| {
            let id = i + 1;
            // As quatro últimas do Bruno, não lidas.
            mensagem_com(id, quem, id <= 8, id * 3, texto)
        })
        .collect();
    let n = mensagens.len();
    let cena = Cena::com(mensagens);
    let mut h = conversa::app_com(cena.nucleo.clone()).expect("o app abre").headless();
    chat::abrir(&mut h.ui, &cena.nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(&h.ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(
        esperar(&mut h.ui, |ui| quantas(ui, &c) == n && com_a_linha(ui, &c) == [8]),
        "as {n} mensagens, com a linha acima da 9"
    );
    assentar(&mut h);
    let pasta = pasta_das_fotos();
    std::fs::create_dir_all(&pasta).expect("a pasta das fotos");
    let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
    std::fs::write(pasta.join("chat-ultimas.png"), png).expect("a foto gravada");

    // Longe do fim, com mais que chegou: os dois botões.
    let mais: Vec<serde_json::Value> = (13..=60)
        .map(|id| {
            mensagem_com(
                id,
                if id % 3 == 0 { EU } else { BRUNO },
                true,
                40 + id,
                &format!("Mensagem {id}"),
            )
        })
        .collect();
    cena.chegaram(&mut h.ui, &c, mais);
    let lista = c.lstMensagens.id;
    VirtualList::scroll_to_item(&mut h.ui, lista, 0, ScrollAlign::Start, 0.0);
    assert!(
        esperar(&mut h.ui, |ui| c.btnIrAoFinal.visible(ui)),
        "o \"Ir para o final\""
    );
    cena.chegaram(
        &mut h.ui,
        &c,
        vec![mensagem_com(61, BRUNO, false, 120, "Chegou agora!")],
    );
    assert!(
        esperar(&mut h.ui, |ui| c.btnNovasMensagens.visible(ui)),
        "o \"Há novas mensagens\""
    );
    assentar(&mut h);
    // Com a métrica do desenho, o texto e a seta cabem no botão.
    let pedida = h.ui.preferred_size(c.btnNovasMensagens.id).width;
    let declarada = c.btnNovasMensagens.width(&h.ui) as f32;
    assert!(pedida <= declarada, "o texto cabe no botão: {pedida} > {declarada}");
    let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
    std::fs::write(pasta.join("chat-botoes.png"), png).expect("a foto gravada");
}
