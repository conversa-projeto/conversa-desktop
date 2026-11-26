//! Teste da 3.3 (`TODO.md`, FC-301, MSG-01; ≈ K `core/ui` `ManterNoTopo.kt` e o teste dele; W
//! `composables/useScrollManager.ts`): as mensagens do chat sem janela de verdade, com o banco em
//! memória, o servidor falso e a [`ConversaFalsa`] de 1.000 mensagens (nada sai da máquina).
//!
//! - abrir traz as 80 mais recentes e a lista abre no fim, cada bolha do lado de quem mandou e da
//!   altura do texto (a comprida quebra em várias linhas);
//! - rolar até o começo com a roda traz as anteriores, 60 de cada vez, até a mensagem 1, **sem a
//!   tela pular**: enquanto a pessoa não rola, a mensagem do topo não sai do pixel dela (nem quando
//!   as anteriores entram, nem quando as bolhas novas são medidas); no começo, não pede mais nada;
//! - a primeira carga que falha com a lista vazia mostra o erro com "Tentar de novo"; as anteriores
//!   que falham vão para a faixa, e a pílula do topo oferece "Tentar de novo";
//! - os *links* da bolha (3.16) abrem no navegador só com `http`/`https` (o serviço de *links* da
//!   plataforma é falso: nenhum navegador abre), também na oculta revelada.

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::pages::{Op, RecordingCanvas};
use aylis::core::platform::LinkService;
use aylis::core::{
    ComponentId, EventArgs, FontWeight, Key, KeyEvent, PointF, PointerEvent, RectF, TextMode, Ui, WheelEvent,
};
use conversa::generated::{FrmChatComponents, FrmPrincipal, Label, Markdown, Panel};
use conversa::telas::chat::ligacao as chat;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo, PAGINA, RECENTES};
use conversa_modelo::chat::{RotuloDia, formatar_dia, hora_no_fuso, rotulo_dia};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{ConversaFalsa, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
/// Rolar 1.000 mensagens, com as cargas, no debug.
const PRAZO_DA_ROLAGEM: Duration = Duration::from_secs(120);
const SENHA: &str = "senha-do-teste-das-mensagens";
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// O grupo "Projeto", da *fixture* da lista.
const GRUPO: i64 = 44;
const TOTAL: i64 = 1000;
/// O passo da roda (para cima).
const RODA: f32 = 240.0;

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

/// O servidor falso: a lista da *fixture*, os contatos e a direta 42 com as 1.000 mensagens da
/// [`ConversaFalsa`]. Com `falhar` ligado, o `GET /mensagens` responde 500; com `fixas`, responde
/// sempre aquelas mensagens (o JSON da lista); com `status`, o `GET /mensagem/status` responde
/// aquele JSON.
struct Servidor {
    http: ServidorHttpFalso,
    falhar: Arc<AtomicBool>,
    fixas: Arc<Mutex<Option<String>>>,
    status: Arc<Mutex<Option<String>>>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let falhar = Arc::new(AtomicBool::new(false));
        let fixas = Arc::new(Mutex::new(None::<String>));
        let status = Arc::new(Mutex::new(None::<String>));
        let conversa = ConversaFalsa::new(DIRETA, TOTAL);
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        http.despachar({
            let falhar = Arc::clone(&falhar);
            let fixas = Arc::clone(&fixas);
            let status = Arc::clone(&status);
            move |r| {
                if r.metodo == "GET" && r.caminho() == "/api/mensagens" && falhar.load(Ordering::SeqCst) {
                    return Some(RespostaFalsa::json(500, r#"{"error":"Erro interno"}"#));
                }
                if r.metodo == "GET"
                    && r.caminho() == "/api/mensagem/status"
                    && let Some(json) = status.lock().unwrap_or_else(PoisonError::into_inner).as_deref()
                {
                    return Some(RespostaFalsa::json(200, json));
                }
                if r.metodo == "GET"
                    && r.caminho() == "/api/mensagens"
                    && let Some(lista) = fixas.lock().unwrap_or_else(PoisonError::into_inner).as_deref()
                {
                    return Some(RespostaFalsa::json(200, lista));
                }
                if let Some(resposta) = conversa.responder(r) {
                    return Some(resposta);
                }
                match (r.metodo.as_str(), r.caminho()) {
                    ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                    ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                    ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                    _ => sincronizacao_vazia(r),
                }
            }
        });
        Self {
            http,
            falhar,
            fixas,
            status,
        }
    }

    /// Os pedidos do `GET /mensagens` da direta: (referência, prévias, seguintes).
    fn pedidos(&self) -> Vec<(i64, i64, i64)> {
        let numero = |r: &conversa_testes::RequisicaoRecebida, nome: &str| {
            r.parametro(nome).and_then(|v| v.parse().ok()).unwrap_or(0)
        };
        self.http
            .recebidas_em("GET", "/api/mensagens")
            .iter()
            .filter(|r| r.parametro("conversa").as_deref() == Some("42"))
            .map(|r| {
                (
                    numero(r, "mensagemreferencia"),
                    numero(r, "mensagensprevias"),
                    numero(r, "mensagensseguintes"),
                )
            })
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
        usuario.wait_for(|u| *u == Some(7)).await.expect("o usuário da sessão");
    });
    nucleo
}

fn esperar(ui: &mut Ui, pronto: impl Fn(&Ui) -> bool) -> bool {
    let inicio = Instant::now();
    loop {
        ui.process_posted();
        ui.update_layout();
        // O que o layout desta volta postou roda antes de olhar: a primeira volta dá à lista a
        // largura de verdade, e o `on_resize` dela só posta o `refresh` que preenche as linhas de
        // novo nessa largura (as que chegaram antes do primeiro layout foram preenchidas na do
        // form no designer). Sem isso, a tela era olhada no meio, com as bolhas estreitas.
        let mut voltas = 0;
        while ui.process_posted() > 0 && voltas < 20 {
            ui.update_layout();
            voltas += 1;
        }
        if pronto(ui) {
            return true;
        }
        if inicio.elapsed() > PRAZO {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// O app com a janela principal e o chat da direta aberto.
fn abrir_o_chat(nucleo: &Nucleo) -> (aylis::Application, ComponentId, FrmChatComponents) {
    abrir_a_conversa(nucleo, DIRETA)
}

/// O app com a janela principal e o chat da conversa `conversa` aberto.
fn abrir_a_conversa(nucleo: &Nucleo, conversa: i64) -> (aylis::Application, ComponentId, FrmChatComponents) {
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, nucleo, conversa).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    (app, principal, c)
}

fn quantas(ui: &Ui, c: &FrmChatComponents) -> usize {
    usize::try_from(c.lstMensagens.item_count(ui)).unwrap_or(0)
}

/// O texto (o `Markdown`) da bolha à mostra na linha do item `i`: (minha, o texto dela).
fn texto_da_bolha(ui: &Ui, c: &FrmChatComponents, i: usize) -> Option<(bool, Markdown)> {
    let lista = c.lstMensagens.id;
    let parte = |p: ComponentId| VirtualList::part(ui, lista, i, p);
    let propria = Panel {
        id: parte(c.pnlBolhaPropria.id)?,
    };
    let outra = Panel {
        id: parte(c.pnlBolhaOutro.id)?,
    };
    match (propria.visible(ui), outra.visible(ui)) {
        (true, false) => Some((
            true,
            Markdown {
                id: parte(c.mdTextoPropria.id)?,
            },
        )),
        (false, true) => Some((
            false,
            Markdown {
                id: parte(c.mdTextoOutro.id)?,
            },
        )),
        _ => None,
    }
}

/// A bolha à mostra na linha do item `i` e o texto dela (o Markdown escapado): (minha, texto).
fn bolha(ui: &Ui, c: &FrmChatComponents, i: usize) -> Option<(bool, String)> {
    texto_da_bolha(ui, c, i).map(|(minha, md)| (minha, md.text(ui)))
}

/// O número da mensagem no texto da bolha ("Mensagem 12" ou "Mensagem 14\. Este é...").
fn numero(texto: &str) -> Option<i64> {
    let resto = texto.strip_prefix("Mensagem ")?;
    let fim = resto.find(|c: char| !c.is_ascii_digit()).unwrap_or(resto.len());
    resto[..fim].parse().ok()
}

/// A mensagem no topo da lista (o primeiro item à vista) e o y da bolha dela na tela.
fn topo(ui: &Ui, c: &FrmChatComponents) -> Option<(i64, f32)> {
    let lista = c.lstMensagens.id;
    let i = *VirtualList::visible(ui, lista).first()?;
    let (_, texto) = bolha(ui, c, i)?;
    Some((numero(&texto)?, lugar_da_bolha(ui, c, i)?.y))
}

/// O y na tela da bolha da mensagem `n`, se ela está à vista. A bolha, não a linha: a linha que
/// era a primeira perde o separador quando as anteriores entram (3.8) e encolhe por cima.
fn y_da_mensagem(ui: &Ui, c: &FrmChatComponents, n: i64) -> Option<f32> {
    let lista = c.lstMensagens.id;
    VirtualList::visible(ui, lista).into_iter().find_map(|i| {
        let (_, texto) = bolha(ui, c, i)?;
        (numero(&texto)? == n).then(|| lugar_da_bolha(ui, c, i).map(|r| r.y))?
    })
}

fn roda(ui: &mut Ui, form: ComponentId, c: &FrmChatComponents, dy: f32) {
    let r = ui.absolute_rect(c.lstMensagens.id).expect("a lista tem lugar");
    ui.wheel(
        form,
        WheelEvent {
            position: PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0),
            delta: PointF::new(0.0, dy),
            ..Default::default()
        },
    );
}

#[test]
fn abrir_traz_as_recentes_no_fim_e_rolar_ate_o_comeco_nao_pula() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let (mut app, principal, c) = abrir_o_chat(&nucleo);
    let ui = &mut app.ui;
    let lista = c.lstMensagens.id;
    let recentes = RECENTES as usize;

    // Abrir: as 80 mais recentes (921 a 1000), e a lista no fim, com a mais nova embaixo.
    assert!(
        esperar(ui, |ui| quantas(ui, &c) == recentes
            && VirtualList::visible(ui, lista).last() == Some(&(recentes - 1))),
        "as recentes: {} itens, à vista {:?}",
        quantas(ui, &c),
        VirtualList::visible(ui, lista)
    );
    assert_eq!(servidor.pedidos(), [(0, i64::from(RECENTES), 0)]);
    assert!(
        !c.pnlEstadoMensagens.visible(ui),
        "com mensagens, sem o painel de estado"
    );
    let fim = ui.absolute_rect(lista).expect("a lista");
    let ultima = ui
        .absolute_rect(VirtualList::item(ui, lista, recentes - 1).expect("a última à vista"))
        .expect("a linha");
    assert!(
        (ultima.y + ultima.height - (fim.y + fim.height)).abs() < 1.0,
        "a mais nova encostada no fim: {ultima:?} na lista {fim:?}"
    );
    // Cada uma do lado de quem mandou: a 1000 é minha (a Ana), a 999 é do Bruno.
    assert_eq!(bolha(ui, &c, recentes - 1), Some((true, "Mensagem 1000".into())));
    assert_eq!(bolha(ui, &c, recentes - 2), Some((false, "Mensagem 999".into())));
    // Na direta, nunca o nome de quem mandou (3.8), nem com o remetente mudando.
    assert!(
        !mostra(ui, &c, recentes - 2, c.lblRemetente.id),
        "na direta, sem o nome"
    );
    // A bolha minha fica à direita e a do Bruno à esquerda, da largura do texto.
    let lado = |ui: &Ui, i: usize, p: ComponentId| {
        let parte = VirtualList::part(ui, lista, i, p).expect("a bolha");
        ui.absolute_rect(parte).expect("o lugar da bolha")
    };
    let minha = lado(ui, recentes - 1, c.pnlBolhaPropria.id);
    let dele = lado(ui, recentes - 2, c.pnlBolhaOutro.id);
    assert!(minha.x > fim.x + fim.width / 2.0, "a minha à direita: {minha:?}");
    assert!(dele.x < fim.x + fim.width / 4.0, "a dele à esquerda: {dele:?}");
    assert!(minha.width < fim.width * 0.5, "a curta encolhe ao texto: {minha:?}");
    // A 994 (múltipla de 7) tem o texto comprido: quebra, e a linha dela é mais alta que a da 995.
    let (i994, i995) = (994 - 921, 995 - 921);
    // As linhas são medidas depois do `on_bind` (na fila da lista): até lá, a altura é a estimada.
    let alturas = |ui: &Ui| {
        let altura = |i| VirtualList::item_span(ui, lista, i).map_or(0.0, |(_, h)| h);
        (altura(i994), altura(i995))
    };
    assert!(
        esperar(ui, |ui| VirtualList::visible(ui, lista).contains(&i994) && {
            let (alta, baixa) = alturas(ui);
            alta > baixa + 10.0
        }),
        "a comprida mais alta: {:?}",
        alturas(ui)
    );
    let comprida = lado(ui, i994, c.pnlBolhaPropria.id);
    assert!(
        comprida.width <= fim.width * 0.75 + 1.0 && comprida.width > fim.width * 0.6,
        "a comprida vai até 75% da largura: {comprida:?}"
    );
    // A janela mais estreita e de volta: a bolha acompanha a largura da lista (a largura dela é
    // do `on_bind`, que a lista chama de novo quando as linhas mudam de largura), e cada linha
    // fica do tamanho da bolha (medida depois de preenchida na largura nova).
    let janela = FrmPrincipal::components(ui).expect("principal").form;
    let largura = janela.width(ui);
    for nova in [largura - 300.0, largura] {
        janela.set_width(ui, nova);
        ui.invalidate();
        let dentro = |ui: &Ui| {
            let Some(l) = ui.absolute_rect(lista) else {
                return false;
            };
            VirtualList::visible(ui, lista).contains(&i994)
                && VirtualList::part(ui, lista, i994, c.pnlBolhaPropria.id)
                    .and_then(|p| ui.absolute_rect(p))
                    .is_some_and(|b| b.width <= l.width * 0.75 + 1.0 && b.width > l.width * 0.6)
                && sobras(ui, &c).is_empty()
        };
        assert!(
            esperar(ui, dentro),
            "com a janela de {nova}: a comprida {:?} na lista {:?}; as linhas que sobram {:?}",
            VirtualList::part(ui, lista, i994, c.pnlBolhaPropria.id).and_then(|p| ui.absolute_rect(p)),
            ui.absolute_rect(lista),
            sobras(ui, &c)
        );
    }

    // A roda sobre o texto de uma bolha rola a lista: o `Markdown` da bolha (3.5) tem a altura do
    // texto e não rola por dentro, então não fica com a roda.
    let meio = VirtualList::visible(ui, lista)[VirtualList::visible(ui, lista).len() / 2];
    let (_, md) = texto_da_bolha(ui, &c, meio).expect("a bolha do meio");
    let r = ui.absolute_rect(md.id).expect("o texto da bolha");
    let antes = VirtualList::scroll_offset(ui, lista);
    ui.wheel(
        principal,
        WheelEvent {
            position: PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0),
            delta: PointF::new(0.0, RODA),
            ..Default::default()
        },
    );
    ui.process_posted();
    ui.update_layout();
    assert!(
        (VirtualList::scroll_offset(ui, lista) - antes).abs() > 1.0,
        "a roda sobre o texto da bolha {r:?} rola a lista (de {antes})"
    );

    // Rolar até o começo: a roda sobe; entre uma volta e outra, a mensagem do topo não sai do
    // pixel dela (as anteriores entram por cima, e as bolhas novas são medidas).
    let inicio = Instant::now();
    let mut voltas = 0;
    loop {
        assert!(
            inicio.elapsed() < PRAZO_DA_ROLAGEM,
            "a rolagem travou: {} itens, topo {:?}, pedidos {:?}",
            quantas(ui, &c),
            topo(ui, &c),
            servidor.pedidos()
        );
        roda(ui, principal, &c, RODA);
        voltas += 1;
        ui.process_posted();
        ui.update_layout();
        let Some((n, y)) = topo(ui, &c) else {
            panic!("sem a mensagem do topo à vista");
        };
        // Deixa as cargas e as medidas andarem sem rolar: a do topo fica no mesmo pixel.
        let pedidos = servidor.pedidos().len();
        let antes = quantas(ui, &c);
        let parado = Instant::now();
        loop {
            ui.process_posted();
            ui.update_layout();
            let agora = y_da_mensagem(ui, &c, n);
            assert!(
                agora.is_some_and(|a| (a - y).abs() < 0.5),
                "a tela pulou na volta {voltas}: a mensagem {n} estava em {y} e foi para {agora:?} ({} itens)",
                quantas(ui, &c)
            );
            // Um pedido no caminho: espera as anteriores entrarem (ou a carga terminar).
            let esperando = servidor.pedidos().len() > pedidos || quantas(ui, &c) > antes;
            if parado.elapsed() > Duration::from_millis(if esperando { 40 } else { 10 })
                && (!esperando || quantas(ui, &c) > antes || parado.elapsed() > PRAZO)
            {
                break;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        if quantas(ui, &c) == TOTAL as usize
            && VirtualList::scroll_offset(ui, lista) < 0.5
            && topo(ui, &c).map(|(n, _)| n) == Some(1)
        {
            break;
        }
    }
    // Chegou à mensagem 1, com todas as 1.000 na lista, em ordem.
    assert_eq!(bolha(ui, &c, 0), Some((false, "Mensagem 1".into())));
    for i in VirtualList::visible(ui, lista) {
        let (_, texto) = bolha(ui, &c, i).expect("a bolha");
        assert_eq!(numero(&texto), Some(i as i64 + 1), "o item {i}");
    }
    // Os pedidos: as recentes e, de 60 em 60, as anteriores até o começo (a referência é a
    // primeira salva, e cada página traz 59 novas).
    let pedidos = servidor.pedidos();
    let mut esperados = vec![(0, i64::from(RECENTES), 0)];
    let mut primeira = TOTAL - i64::from(RECENTES) + 1;
    while primeira > 1 {
        esperados.push((primeira, i64::from(PAGINA), 0));
        primeira = (primeira - i64::from(PAGINA) + 1).max(1);
    }
    assert_eq!(pedidos, esperados);
    // No começo, rolar mais não pede nada.
    for _ in 0..5 {
        roda(ui, principal, &c, RODA);
    }
    for _ in 0..20 {
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(
        servidor.pedidos().len(),
        esperados.len(),
        "no começo, nenhum pedido a mais"
    );
    assert!(!c.lytAnteriores.visible(ui), "sem a pílula no começo");
}

/// A parte `modelo` da linha do item `i` está à mostra.
fn mostra(ui: &Ui, c: &FrmChatComponents, i: usize, modelo: ComponentId) -> bool {
    VirtualList::part(ui, c.lstMensagens.id, i, modelo).is_some_and(|p| ui.control(p).is_some_and(|cb| cb.visible()))
}

/// Onde está na tela a bolha de texto à mostra na linha do item `i`.
fn lugar_da_bolha(ui: &Ui, c: &FrmChatComponents, i: usize) -> Option<RectF> {
    let (minha, _) = texto_da_bolha(ui, c, i)?;
    let modelo = if minha {
        c.pnlBolhaPropria.id
    } else {
        c.pnlBolhaOutro.id
    };
    ui.absolute_rect(VirtualList::part(ui, c.lstMensagens.id, i, modelo)?)
}

/// TODO 3.8 (FC-306): as anteriores do mesmo dia tiram o separador da que era a primeira (a de
/// antes dela agora é do mesmo dia), e a linha encolhe. A bolha dela não sai do pixel: a linha de
/// baixo fica onde estava, em todas as voltas da tela.
#[test]
fn as_anteriores_do_mesmo_dia_tiram_o_separador_sem_a_bolha_pular() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let (mut app, principal, c) = abrir_o_chat(&nucleo);
    let ui = &mut app.ui;
    let lista = c.lstMensagens.id;
    let recentes = RECENTES as usize;
    assert!(
        esperar(ui, |ui| quantas(ui, &c) == recentes
            && VirtualList::visible(ui, lista).last() == Some(&(recentes - 1))),
        "as recentes"
    );
    // No topo, com as anteriores falhando: a primeira (a 921) tem o separador, por ser a primeira.
    servidor.falhar.store(true, Ordering::SeqCst);
    VirtualList::scroll_to(ui, lista, 0);
    assert!(
        esperar(ui, |ui| c.btnAnteriores.visible(ui)
            && VirtualList::visible(ui, lista).first() == Some(&0)
            && VirtualList::scroll_offset(ui, lista) < 0.5),
        "as anteriores não vieram, e a lista está no topo"
    );
    assert_eq!(bolha(ui, &c, 0).map(|(_, t)| numero(&t)), Some(Some(921)));
    assert!(mostra(ui, &c, 0, c.lytDia.id), "a primeira tem o separador");
    let onde = lugar_da_bolha(ui, &c, 0).expect("a bolha da 921");

    // De novo, agora vindo: as 59 de antes (do mesmo dia) entram por cima.
    servidor.falhar.store(false, Ordering::SeqCst);
    let botao = ui.absolute_rect(c.btnAnteriores.id).expect("o botão");
    let evento = PointerEvent {
        position: PointF::new(botao.x + botao.width / 2.0, botao.y + botao.height / 2.0),
        click_count: 1,
        ..Default::default()
    };
    ui.pointer_down(principal, evento);
    ui.pointer_up(principal, evento);
    let antes = PAGINA as usize - 1;
    let inicio = Instant::now();
    let mut paradas = 0;
    loop {
        assert!(
            inicio.elapsed() < PRAZO,
            "as anteriores não entraram: {} itens",
            quantas(ui, &c)
        );
        ui.process_posted();
        ui.update_layout();
        let i = if quantas(ui, &c) == recentes + antes { antes } else { 0 };
        let agora = lugar_da_bolha(ui, &c, i);
        assert!(
            agora.is_some_and(|a| (a.y - onde.y).abs() < 0.5),
            "a bolha da 921 pulou: estava em {} e foi para {agora:?} ({} itens)",
            onde.y,
            quantas(ui, &c)
        );
        if i == antes && !mostra(ui, &c, antes, c.lytDia.id) {
            paradas += 1;
            if paradas > 20 {
                break;
            }
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(bolha(ui, &c, antes).map(|(_, t)| numero(&t)), Some(Some(921)));
}

/// Uma mensagem de texto do grupo, no momento `quando` (em UTC).
fn do_grupo(id: i64, remetente_id: i64, nome: &str, quando: time::OffsetDateTime, texto: &str) -> serde_json::Value {
    mensagem_em(GRUPO, (id, remetente_id, nome), quando, so_texto(id, texto))
}

/// Uma mensagem da conversa `conversa` no momento `quando` (em UTC), com os `conteudos`.
fn mensagem_em(
    conversa: i64,
    (id, remetente_id, nome): (i64, i64, &str),
    quando: time::OffsetDateTime,
    conteudos: serde_json::Value,
) -> serde_json::Value {
    let inserida = format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.000Z",
        quando.year(),
        u8::from(quando.month()),
        quando.day(),
        quando.hour(),
        quando.minute(),
        quando.second()
    );
    serde_json::json!({
        "id": id,
        "remetente_id": remetente_id,
        "remetente": nome,
        "conversa_id": conversa,
        "inserida": inserida,
        "recebida": true,
        "visualizada": true,
        "conteudos": conteudos,
    })
}

/// O conteúdo de texto da mensagem `id`.
fn so_texto(id: i64, texto: &str) -> serde_json::Value {
    serde_json::json!([{"id": 100 + id, "ordem": 1, "tipo": 1, "conteudo": texto}])
}

/// O rótulo do separador do dia de `quando` (em UTC), no fuso desta máquina, como o app.
fn rotulo_do_dia(quando: time::OffsetDateTime) -> String {
    let local = |m: time::OffsetDateTime| m.to_offset(conversa_registro::fuso_local(m)).date();
    let agora = time::OffsetDateTime::now_utc();
    match rotulo_dia(local(quando), local(agora)) {
        RotuloDia::Hoje => "Hoje".into(),
        RotuloDia::Ontem => "Ontem".into(),
        RotuloDia::Data(data) => formatar_dia(data),
    }
}

/// O texto e o lugar na tela do rótulo `modelo` da linha do item `i`, se à mostra.
fn rotulo_da_linha(ui: &Ui, c: &FrmChatComponents, i: usize, modelo: ComponentId) -> Option<(String, RectF)> {
    let id = VirtualList::part(ui, c.lstMensagens.id, i, modelo)?;
    let rotulo = Label { id };
    rotulo
        .visible(ui)
        .then(|| Some((rotulo.text(ui), ui.absolute_rect(id)?)))
        .flatten()
}

/// TODO 3.8 (FC-306, MSG-02; W `MessageList.vue`, K `Chat.kt` `montarItensChat` e `ChatTela.kt`):
/// no grupo, o separador vem na primeira mensagem de cada dia, no fuso local ("Hoje", "Ontem" ou
/// "sáb., 07/11/2026", numa pílula no meio); o nome de quem mandou vai acima da bolha dos outros
/// quando o remetente muda (nunca nas minhas), com um espaço a mais na troca; a hora fica ao lado
/// do texto curto e embaixo, à direita, do comprido.
#[test]
fn o_grupo_tem_o_separador_de_dia_o_nome_quando_muda_quem_manda_e_a_hora() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let agora = time::OffsetDateTime::now_utc().replace_nanosecond(0).expect("agora");
    let dia = time::Duration::days(1);
    let mensagens = [
        (1, 8, "Bruno", agora - dia * 3, "oi"),
        (2, 8, "Bruno", agora - dia * 3, "tudo bem?\ncomo vão as coisas por aí"),
        (3, 9, "Carla", agora - dia * 3, "olá"),
        (4, 7, "Ana", agora - dia, "bom dia"),
        (5, 8, "Bruno", agora - dia, "e aí"),
        (6, 8, "Bruno", agora, "hoje sim"),
    ];
    let json: Vec<_> = mensagens
        .iter()
        .map(|&(id, de, nome, quando, texto)| do_grupo(id, de, nome, quando, texto))
        .collect();
    *servidor.fixas.lock().unwrap_or_else(PoisonError::into_inner) = Some(serde_json::Value::from(json).to_string());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    // O chat sabe que é grupo pela lista das conversas.
    let inicio = Instant::now();
    while !nucleo.conversas().atuais().iter().any(|c| c.id == GRUPO) {
        assert!(inicio.elapsed() < PRAZO, "o grupo na lista");
        std::thread::sleep(Duration::from_millis(5));
    }
    let (mut app, principal, c) = abrir_a_conversa(&nucleo, GRUPO);
    let ui = &mut app.ui;
    ui.set_text_mode(TextMode::Native);
    let lista = c.lstMensagens.id;
    assert!(
        esperar(ui, |ui| quantas(ui, &c) == 6
            && VirtualList::visible(ui, lista).len() == 6),
        "as 6 mensagens: {}",
        quantas(ui, &c)
    );

    // O esperado, pelo dia local de cada uma (o dia muda no fuso desta máquina, não no UTC).
    let data = |m: time::OffsetDateTime| m.to_offset(conversa_registro::fuso_local(m)).date();
    let mesmo_dia = |i: usize| i > 0 && data(mensagens[i].3) == data(mensagens[i - 1].3);
    let mesmo_remetente = |i: usize| mesmo_dia(i) && mensagens[i].1 == mensagens[i - 1].1;
    let ops = pintar(ui, principal);
    let estilo_de = |texto: &str| {
        ops.iter().find_map(|op| match op {
            Op::Text { text, style, .. } if text == texto => Some(style.clone()),
            _ => None,
        })
    };
    let primaria = ui.theme().resolve_color("primaria").expect("primaria na paleta");
    let fim = ui.absolute_rect(lista).expect("a lista tem lugar");
    for (i, &(id, de, nome, quando, texto)) in mensagens.iter().enumerate() {
        let bolha = lugar_da_bolha(ui, &c, i).unwrap_or_else(|| panic!("a bolha da {id}"));
        // O separador: na primeira de cada dia, com o rótulo do dia numa pílula no meio.
        let separador = mostra(ui, &c, i, c.lytDia.id)
            .then(|| rotulo_da_linha(ui, &c, i, c.lblDia.id))
            .flatten();
        if mesmo_dia(i) {
            assert!(separador.is_none(), "a {id} sem o separador: {separador:?}");
        } else {
            let (rotulo, lugar) = separador.unwrap_or_else(|| panic!("a {id} com o separador"));
            assert_eq!(rotulo, rotulo_do_dia(quando), "o dia da {id}");
            let pilula = VirtualList::part(ui, lista, i, c.pnlDia.id)
                .and_then(|p| ui.absolute_rect(p))
                .expect("a pílula");
            // No meio da linha (a linha não vai embaixo da calha da barra de rolagem).
            let na_linha = linha(ui, &c, i).expect("a linha");
            assert!(
                (pilula.x + pilula.width / 2.0 - (na_linha.x + na_linha.width / 2.0)).abs() < 1.0,
                "a pílula no meio: {pilula:?} na linha {na_linha:?}"
            );
            let estilo = estilo_de(&rotulo).unwrap_or_else(|| panic!("\"{rotulo}\" desenhado"));
            assert!(
                ui.measure_text(&rotulo, &estilo).width <= lugar.width + 0.5,
                "\"{rotulo}\" cabe na pílula: {lugar:?}"
            );
            assert!(
                pilula.y + pilula.height <= bolha.y,
                "o separador acima da bolha da {id}"
            );
        }
        // O nome: só nas dos outros, quando muda quem manda (ou o dia), acima da bolha.
        let rotulo = rotulo_da_linha(ui, &c, i, c.lblRemetente.id);
        if de == 7 || mesmo_remetente(i) {
            assert!(rotulo.is_none(), "a {id} sem o nome: {rotulo:?}");
        } else {
            let (texto_do_nome, lugar) = rotulo.unwrap_or_else(|| panic!("a {id} com o nome"));
            assert_eq!(texto_do_nome, nome);
            assert!(
                lugar.y + lugar.height <= bolha.y + 0.5 && (lugar.x - bolha.x).abs() <= 12.0,
                "o nome acima da bolha da {id}: {lugar:?} × {bolha:?}"
            );
            let estilo = estilo_de(nome).unwrap_or_else(|| panic!("\"{nome}\" desenhado"));
            assert_eq!(estilo.color, primaria, "o nome na cor primária");
            assert_eq!(estilo.font.weight, FontWeight::Medium, "o nome em médio");
        }
        // O espaço a mais quando muda quem manda, no mesmo dia.
        assert_eq!(
            mostra(ui, &c, i, c.lytVaoRemetente.id),
            mesmo_dia(i) && !mesmo_remetente(i),
            "o espaço na troca de remetente, na {id}"
        );
        // A hora: ao lado do texto curto (na linha dele), embaixo do comprido; à direita.
        let modelo = if de == 7 {
            c.lblHoraPropria.id
        } else {
            c.lblHoraOutro.id
        };
        let (hora, lugar) = rotulo_da_linha(ui, &c, i, modelo).unwrap_or_else(|| panic!("a hora da {id}"));
        assert_eq!(hora, hora_local_de(quando), "a hora da {id}");
        let (_, md) = texto_da_bolha(ui, &c, i).expect("o texto da bolha");
        let do_texto = ui.absolute_rect(md.id).expect("o lugar do texto");
        if texto.contains('\n') {
            assert!(
                lugar.y >= do_texto.y + do_texto.height - 0.5,
                "a hora embaixo do texto comprido da {id}: {lugar:?} × {do_texto:?}"
            );
        } else {
            assert!(
                (lugar.y + lugar.height - (do_texto.y + do_texto.height)).abs() <= 1.0,
                "a hora na linha do texto curto da {id}: {lugar:?} × {do_texto:?}"
            );
        }
        assert!(
            (bolha.x + bolha.width - (lugar.x + lugar.width) - 10.0).abs() <= 1.0,
            "a hora encostada no padding da direita da {id}: {lugar:?} × {bolha:?}"
        );
    }
    assert_eq!(sobras(ui, &c), [], "cada linha do tamanho da bolha");
    // A de hoje diz "Hoje", e as minhas ficam à direita, sem nome.
    assert!(mostra(ui, &c, 5, c.lytDia.id));
    assert_eq!(
        rotulo_da_linha(ui, &c, 5, c.lblDia.id).map(|(t, _)| t).as_deref(),
        Some("Hoje")
    );
    assert!(lugar_da_bolha(ui, &c, 3).is_some_and(|b| b.x > fim.x + fim.width / 2.0));
}

/// Onde está na tela a bolha à mostra na linha do item `i`, de qualquer tipo (texto, oculta,
/// chamada).
fn ultima_bolha(ui: &Ui, c: &FrmChatComponents, i: usize) -> Option<RectF> {
    [
        c.pnlBolhaOutro.id,
        c.pnlBolhaPropria.id,
        c.pnlOcultaOutro.id,
        c.pnlOcultaPropria.id,
        c.pnlChamadaOutro.id,
        c.pnlChamadaPropria.id,
    ]
    .into_iter()
    .find(|&modelo| mostra(ui, c, i, modelo))
    .and_then(|modelo| ui.absolute_rect(VirtualList::part(ui, c.lstMensagens.id, i, modelo)?))
}

/// As linhas à vista que não têm o tamanho da bolha: (o item, o que a linha passa da bolha
/// embaixo). A linha termina na bolha mais a margem dela (3); mais que isso (ou menos que zero) é
/// uma medida velha da lista (feita com o conteúdo de antes ou em outra largura).
fn sobras(ui: &Ui, c: &FrmChatComponents) -> Vec<(usize, f32)> {
    VirtualList::visible(ui, c.lstMensagens.id)
        .into_iter()
        .filter_map(|i| {
            let (na_linha, fundo) = (linha(ui, c, i)?, ultima_bolha(ui, c, i)?);
            let sobra = na_linha.y + na_linha.height - (fundo.y + fundo.height);
            (!(-0.5..=8.0).contains(&sobra)).then_some((i, sobra))
        })
        .collect()
}

/// A pasta das fotos: `CONVERSA_FOTOS` ou `target/fotos` na raiz do *workspace*.
fn pasta_das_fotos() -> std::path::PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// Abre a conversa com as `mensagens` fixas no servidor falso e grava a foto da janela em
/// `arquivo` (na [`pasta_das_fotos`]).
fn fotografar(conversa: i64, mensagens: Vec<serde_json::Value>, arquivo: &str) {
    fotografar_com(conversa, mensagens, arquivo, &[], |_, _| true);
}

/// O [`fotografar`] com os `eventos` do socket falso antes da foto, que espera o `pronto`.
fn fotografar_com(
    conversa: i64,
    mensagens: Vec<serde_json::Value>,
    arquivo: &str,
    eventos: &[&str],
    pronto: impl Fn(&Ui, &FrmChatComponents) -> bool,
) {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let quantas_sao = mensagens.len();
    *servidor.fixas.lock().unwrap_or_else(PoisonError::into_inner) =
        Some(serde_json::Value::from(mensagens).to_string());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let inicio = Instant::now();
    while !nucleo.conversas().atuais().iter().any(|c| c.id == conversa) {
        assert!(inicio.elapsed() < PRAZO, "a conversa {conversa} na lista");
        std::thread::sleep(Duration::from_millis(5));
    }
    // Sem janela, com o texto e o desenho do renderizador da janela desde o começo: as linhas são
    // medidas com a mesma métrica que desenha (a medida guardada antes ficaria na foto).
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    chat::abrir(&mut h.ui, &nucleo, conversa).expect("o chat abre");
    let c = chat::aberto(&h.ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(
        esperar(&mut h.ui, |ui| quantas(ui, &c) == quantas_sao
            && VirtualList::visible(ui, c.lstMensagens.id).len() == quantas_sao),
        "as {quantas_sao} mensagens: {}",
        quantas(&h.ui, &c)
    );
    // A medida das linhas e o que mais estiver na fila, antes da foto.
    for _ in 0..20 {
        h.ui.process_posted();
        h.settle();
        std::thread::sleep(Duration::from_millis(5));
    }
    // A linha não sobra além da bolha (e do separador e do nome): a medida é a do desenho.
    assert_eq!(sobras(&h.ui, &c), [], "as linhas da foto do tamanho das bolhas");
    if !eventos.is_empty() {
        let mut ws = rt.block_on(async {
            tokio::time::timeout(PRAZO, socket.proxima())
                .await
                .expect("o socket abre")
        });
        let login = rt.block_on(ws.texto());
        assert!(login.contains(r#""tipo":1"#), "o login do socket: {login}");
        for evento in eventos {
            ws.enviar(evento);
        }
        assert!(esperar(&mut h.ui, |ui| pronto(ui, &c)), "a tela com os eventos");
        for _ in 0..10 {
            h.ui.process_posted();
            h.settle();
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
    let pasta = pasta_das_fotos();
    std::fs::create_dir_all(&pasta).expect("a pasta das fotos");
    std::fs::write(pasta.join(arquivo), png).expect("a foto gravada");
}

/// As fotos do chat, desenhadas pelo renderizador da janela, fora da tela, com os servidores
/// falsos (para a comparação visual com o web, 👤): o grupo da 3.8 e uma direta com as bolhas da
/// 3.3 à 3.8 (o texto com Markdown, as chamadas, a oculta, os separadores e a hora). Não roda com
/// os outros testes: `cargo test -p conversa --test mensagens_do_chat fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos das telas em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_do_chat() {
    let agora = time::OffsetDateTime::now_utc().replace_nanosecond(0).expect("agora");
    let dia = time::Duration::days(1);
    let minuto = time::Duration::minutes(1);
    let (bruno, ana, carla) = ((8, "Bruno"), (7, "Ana"), (9, "Carla"));
    let de = |id: i64, (quem, nome): (i64, &'static str)| (id, quem, nome);

    // O grupo: três dias, três pessoas, os nomes na troca de remetente e a hora de cada uma.
    let grupo = [
        (
            de(1, bruno),
            agora - dia * 3,
            "Bom dia, pessoal! A reunião de amanhã continua às 10h?",
        ),
        (
            de(2, bruno),
            agora - dia * 3 + minuto,
            "Eu levo o relatório impresso.\nQuem puder, leia o resumo antes.",
        ),
        (de(3, carla), agora - dia * 3 + minuto * 5, "Continua, sim."),
        (de(4, ana), agora - dia, "Li o resumo, ficou ótimo!"),
        (de(5, bruno), agora - dia + minuto * 2, "Obrigado, Ana!"),
        (de(6, carla), agora - minuto * 30, "Alguém tem o link da sala?"),
        (de(7, ana), agora - minuto * 28, "Mando já."),
    ];
    // E a votação que a Carla criou no web (3.14): o marcador, até a bolha da Etapa 7.
    let mut no_grupo: Vec<serde_json::Value> = grupo
        .iter()
        .map(|&(quem, quando, texto)| mensagem_em(GRUPO, quem, quando, so_texto(quem.0, texto)))
        .collect();
    no_grupo.push(mensagem_em(
        GRUPO,
        de(8, carla),
        agora - minuto * 20,
        serde_json::json!([{"id": 108, "ordem": 1, "tipo": 8, "conteudo": "5"}]),
    ));
    fotografar(GRUPO, no_grupo, "chat-grupo.png");

    // A direta: o texto curto e o comprido (com negrito), as chamadas, a oculta e a minha.
    let dois = serde_json::json!([
        {"usuario_id": 7, "nome": "Ana", "status": 4, "duracao": 125},
        {"usuario_id": 8, "nome": "Bruno", "status": 4, "duracao": 125}
    ]);
    let chamada = |id: i64, dados: serde_json::Value| serde_json::json!([{"id": 100 + id, "ordem": 1, "tipo": 6, "conteudo": dados.to_string()}]);
    let com_status = |mut m: serde_json::Value, recebida: bool, visualizada: bool| {
        m["recebida"] = recebida.into();
        m["visualizada"] = visualizada.into();
        m
    };
    let mut oculta = mensagem_em(
        DIRETA,
        de(6, bruno),
        agora - minuto * 40,
        so_texto(6, "o conteúdo da oculta"),
    );
    oculta["excluida_em"] = "2026-11-13T12:00:00.000Z".into();
    let direta = vec![
        mensagem_em(DIRETA, de(1, bruno), agora - dia * 2, so_texto(1, "Oi, Ana! Tudo bem?")),
        mensagem_em(
            DIRETA,
            de(2, ana),
            agora - dia * 2 + minuto,
            so_texto(2, "Tudo ótimo, e você?"),
        ),
        mensagem_em(
            DIRETA,
            de(3, bruno),
            agora - dia * 2 + minuto * 3,
            so_texto(
                3,
                "Viu o **relatório** que mandei? Ficou com 12 páginas, mas o resumo está logo no começo e dá \
                 para ler em cinco minutos.",
            ),
        ),
        mensagem_em(
            DIRETA,
            de(4, bruno),
            agora - dia,
            chamada(
                4,
                serde_json::json!({"chamada_id": 10, "tipo": 2, "status": 4, "duracao": 125,
                    "iniciada": null, "finalizada": null, "participantes": dois}),
            ),
        ),
        mensagem_em(
            DIRETA,
            de(5, ana),
            agora - dia + minuto * 10,
            chamada(
                5,
                serde_json::json!({"chamada_id": 11, "tipo": 1, "status": 5, "duracao": null,
                    "iniciada": null, "finalizada": null, "participantes": dois}),
            ),
        ),
        oculta,
        // Os status das minhas (3.11): a 2 e a chamada vistas (✓✓ azul; a chamada sem ícone), a 7
        // recebida (✓✓ cinza) e a 8 só enviada (✓).
        com_status(
            mensagem_em(
                DIRETA,
                de(7, ana),
                agora - minuto * 3,
                so_texto(7, "Combinado, às 10h então."),
            ),
            true,
            false,
        ),
        com_status(
            mensagem_em(DIRETA, de(8, ana), agora - minuto * 2, so_texto(8, "Até amanhã!")),
            false,
            false,
        ),
    ];
    fotografar(DIRETA, direta, "chat-direta.png");
}

/// A foto dos *links* da 3.16 (o link dos dois lados, o `www.`, a pontuação do fim, o parêntese
/// do próprio link, o link comprido e o `javascript:` que fica texto). Não roda com os outros
/// testes: `cargo test -p conversa --test mensagens_do_chat fotos -- --ignored`.
#[test]
#[ignore = "gera a foto dos links em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_dos_links() {
    let agora = time::OffsetDateTime::now_utc().replace_nanosecond(0).expect("agora");
    let minuto = time::Duration::minutes(1);
    let (bruno, ana) = ((8, "Bruno"), (7, "Ana"));
    let mensagens = [
        (
            bruno,
            "Olha o documento: https://docs.exemplo.com.br/relatorio/2026?aba=resumo",
        ),
        (ana, "Vi! E o site novo é www.exemplo.com.br."),
        (
            bruno,
            "A página (https://pt.wikipedia.org/wiki/Java_(linguagem)) explica bem.",
        ),
        (
            bruno,
            "https://exemplo.com/um/caminho/bem/comprido/que/nao/cabe/numa/linha/so?com=parametros&e=mais",
        ),
        (ana, "Isto não vira link: javascript:alert(1)"),
    ];
    let direta = mensagens
        .into_iter()
        .enumerate()
        .map(|(i, ((quem, nome), texto))| {
            let id = i64::try_from(i).expect("poucas") + 1;
            let quando = agora - minuto * (10 - i32::try_from(i).expect("poucas"));
            mensagem_em(DIRETA, (id, quem, nome), quando, so_texto(id, texto))
        })
        .collect();
    fotografar(DIRETA, direta, "chat-links.png");
}

/// A foto do digitando e do gravando (3.17): o grupo aberto com o Bruno digitando (o nome e os
/// pontinhos no cabeçalho, os pontinhos na linha do grupo, o chip e a linha azul acima do campo)
/// e, na linha da direta, os pontinhos vermelhos de quem grava. Os avisos valem 4 s: a foto sai
/// antes. Não roda com os outros testes.
#[test]
#[ignore = "gera a foto em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_do_digitando() {
    let agora = time::OffsetDateTime::now_utc().replace_nanosecond(0).expect("agora");
    let minuto = time::Duration::minutes(1);
    let grupo = vec![
        do_grupo(1, 8, "Bruno", agora - minuto * 6, "Pessoal, o relatório saiu?"),
        do_grupo(2, 7, "Ana", agora - minuto * 4, "Saiu hoje cedo. Já mando o resumo."),
        do_grupo(3, 8, "Bruno", agora - minuto * 2, "Ótimo, aguardo."),
    ];
    fotografar_com(
        GRUPO,
        grupo,
        "chat-digitando.png",
        &[
            r#"{"tipo":4,"conversa_id":44,"usuario_id":8}"#,
            r#"{"tipo":5,"conversa_id":42,"usuario_id":8}"#,
        ],
        |ui, c| {
            c.actDigitando.visible(ui)
                && c.lblDigitando.text(ui) == "Bruno Lima está digitando..."
                && c.pnlChipAtividade.visible(ui)
                && c.lytLinhaDigitando.visible(ui)
        },
    );
}

/// A foto de quem grava na direta (3.17): o cabeçalho, a linha e o chip em vermelho, e a linha
/// da direta na lista com os pontinhos vermelhos.
#[test]
#[ignore = "gera a foto em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_do_gravando() {
    let agora = time::OffsetDateTime::now_utc().replace_nanosecond(0).expect("agora");
    let minuto = time::Duration::minutes(1);
    let direta = vec![
        mensagem_em(
            DIRETA,
            (1, 8, "Bruno"),
            agora - minuto * 5,
            so_texto(1, "Te mando um áudio explicando."),
        ),
        mensagem_em(DIRETA, (2, 7, "Ana"), agora - minuto * 3, so_texto(2, "Pode mandar!")),
    ];
    fotografar_com(
        DIRETA,
        direta,
        "chat-gravando.png",
        &[r#"{"tipo":5,"conversa_id":42,"usuario_id":8}"#],
        |ui, c| {
            c.actGravando.visible(ui)
                && c.lblGravando.text(ui) == "Gravando áudio..."
                && c.pnlChipAtividade.visible(ui)
                && c.lytLinhaGravando.visible(ui)
        },
    );
}

fn pintar(ui: &mut Ui, id: ComponentId) -> Vec<Op> {
    let mut canvas = RecordingCanvas::new(None);
    ui.paint(id, &mut canvas);
    canvas.ops
}

/// O clique onde o texto `texto` foi desenhado no form `form`.
fn clicar_no_texto(ui: &mut Ui, form: ComponentId, texto: &str) {
    let ops = pintar(ui, form);
    let r: RectF = ops
        .iter()
        .find_map(|op| match op {
            Op::Text { text, rect, .. } if text == texto => Some(*rect),
            _ => None,
        })
        .unwrap_or_else(|| panic!("\"{texto}\" foi desenhado"));
    let evento = PointerEvent {
        position: PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0),
        click_count: 1,
        ..Default::default()
    };
    ui.pointer_down(form, evento);
    ui.pointer_up(form, evento);
    ui.process_posted();
}

/// TODO 3.5 (W1): o texto da mensagem aparece como foi escrito, nunca como HTML nem formatação; a
/// menção sai como `@Nome` em seminegrito; o marcador, em itálico; e a bolha de uma linha não
/// quebra (a largura medida é a do desenho).
#[test]
fn as_bolhas_mostram_o_texto_como_foi_escrito() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let mensagem = mensagem_json;
    let lista = serde_json::json!([
        mensagem(
            1,
            8,
            serde_json::json!([{"id": 101, "ordem": 1, "tipo": 1,
                "conteudo": "<b>negrito?</b> **não** # nem título\n  recuado"}])
        ),
        mensagem(
            2,
            7,
            // O nome comprido: em seminegrito, passa da folga da largura medida.
            serde_json::json!([{"id": 102, "ordem": 1, "tipo": 1,
                "conteudo": "oi @[Maria Eduarda Albuquerque Figueiredo dos Santos](8)"}])
        ),
        mensagem(
            3,
            8,
            serde_json::json!([
                {"id": 103, "ordem": 1, "tipo": 2, "conteudo": "abc", "nome": "foto", "extensao": "png"},
                {"id": 104, "ordem": 2, "tipo": 1, "conteudo": "legenda"}
            ])
        ),
    ]);
    *servidor.fixas.lock().unwrap_or_else(PoisonError::into_inner) = Some(lista.to_string());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let (mut app, principal, c) = abrir_o_chat(&nucleo);
    let ui = &mut app.ui;
    ui.set_text_mode(TextMode::Native);
    assert!(
        esperar(ui, |ui| quantas(ui, &c) == 3
            && VirtualList::visible(ui, c.lstMensagens.id).len() == 3),
        "as 3 mensagens: {}",
        quantas(ui, &c)
    );

    // O texto vai escapado para o `Markdown`.
    let (minha, texto) = bolha(ui, &c, 0).expect("a primeira");
    assert!(!minha);
    assert!(
        texto.starts_with("\\<b\\>negrito\\?\\<\\/b\\>"),
        "o texto vai escapado: {texto:?}"
    );

    // O desenho: o HTML e os asteriscos literais, sem negrito; o recuo fica.
    let ops = pintar(ui, principal);
    let desenhado: Vec<(&str, &aylis::core::TextStyle)> = ops
        .iter()
        .filter_map(|op| match op {
            Op::Text { text, style, .. } => Some((text.as_str(), style)),
            _ => None,
        })
        .collect();
    let achar = |pedaco: &str| {
        desenhado
            .iter()
            .find(|(t, _)| t.contains(pedaco))
            .unwrap_or_else(|| panic!("{pedaco:?} desenhado em {desenhado:?}"))
            .1
    };
    for literal in ["<b>negrito?</b>", "**não**", "#", "\u{A0}\u{A0}recuado"] {
        let estilo = achar(literal);
        assert!(
            estilo.font.weight == FontWeight::Normal && !estilo.font.italic,
            "{literal:?} sem formatação: {estilo:?}"
        );
    }
    // A menção em seminegrito; a legenda, normal. A imagem não é mais um marcador no texto: vai
    // embaixo dele, fora do `Markdown` (4.7).
    assert_eq!(achar("@Maria").font.weight, FontWeight::SemiBold);
    assert!(!achar("legenda").font.italic);
    assert!(desenhado.iter().all(|(t, _)| !t.contains("Imagem")), "sem o marcador");

    // A bolha de uma linha (a menção, mais larga em seminegrito) não quebra: tem metade da
    // altura da de duas linhas.
    let altura = |ui: &Ui, i: usize| {
        let (_, md) = texto_da_bolha(ui, &c, i).expect("a bolha");
        ui.absolute_rect(md.id).expect("o texto").height
    };
    let (duas, uma) = (altura(ui, 0), altura(ui, 1));
    assert!(
        (duas - 2.0 * uma).abs() < 2.0,
        "uma linha ({uma}) é metade de duas ({duas})"
    );
    assert!(
        (altura(ui, 2) - uma).abs() < 1.0,
        "a legenda, uma linha (a imagem fica fora do texto)"
    );
}

/// TODO 3.14 (FC-315, MSG-20): a votação criada no web (o conteúdo tipo 8, com o id da enquete)
/// aparece, até a bolha dela (7.12), com o marcador e onde votar: duas linhas em itálico, nunca a
/// bolha vazia.
#[test]
fn a_votacao_aparece_com_o_marcador_e_onde_votar() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let lista = serde_json::json!([
        mensagem_json(
            1,
            8,
            serde_json::json!([{"id": 101, "ordem": 1, "tipo": 8, "conteudo": "5"}])
        ),
        mensagem_json(
            2,
            8,
            serde_json::json!([{"id": 102, "ordem": 1, "tipo": 1, "conteudo": "Votem!"}])
        ),
    ]);
    *servidor.fixas.lock().unwrap_or_else(PoisonError::into_inner) = Some(lista.to_string());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let (mut app, _principal, c) = abrir_o_chat(&nucleo);
    let ui = &mut app.ui;
    ui.set_text_mode(TextMode::Native);
    assert!(
        esperar(ui, |ui| quantas(ui, &c) == 2
            && VirtualList::visible(ui, c.lstMensagens.id).len() == 2),
        "as 2 mensagens: {}",
        quantas(ui, &c)
    );

    let (minha, texto) = bolha(ui, &c, 0).expect("a votação");
    assert!(!minha);
    assert_eq!(texto, "*📊 Votação*\\\n*Abra a votação no web*");

    // O desenho da bolha (a prévia da lista também diz "Votação"): as duas linhas em itálico.
    let (_, md) = texto_da_bolha(ui, &c, 0).expect("a bolha da votação");
    let ops = pintar(ui, md.id);
    for pedaco in ["Votação", "Abra a votação no web"] {
        let estilo = ops
            .iter()
            .find_map(|op| match op {
                Op::Text { text, style, .. } if text.contains(pedaco) => Some(style),
                _ => None,
            })
            .unwrap_or_else(|| panic!("{pedaco:?} desenhado"));
        assert!(estilo.font.italic, "{pedaco:?} em itálico");
    }

    // Duas linhas: a bolha da votação tem o dobro da altura da de uma linha.
    let altura = |ui: &Ui, i: usize| {
        let (_, md) = texto_da_bolha(ui, &c, i).expect("a bolha");
        ui.absolute_rect(md.id).expect("o texto").height
    };
    let (votacao, uma) = (altura(ui, 0), altura(ui, 1));
    assert!(
        votacao > 1.8 * uma,
        "a votação em duas linhas ({votacao}) e a de uma ({uma})"
    );
}

/// Os endereços que o app mandou abrir no navegador (pelo `AppLink`).
type Abertos = Rc<RefCell<Vec<String>>>;

/// O serviço de *links* da plataforma, falso: só anota o endereço (nenhum navegador abre).
struct LinksFalsos(Abertos);

impl LinkService for LinksFalsos {
    fn open_url(&mut self, url: &str) -> Result<(), String> {
        self.0.borrow_mut().push(url.to_string());
        Ok(())
    }
}

/// O clique no meio do primeiro texto desenhado em `form` que contém `pedaco`.
fn clicar_no_que_tem(ui: &mut Ui, form: ComponentId, pedaco: &str) {
    let ops = pintar(ui, form);
    let r: RectF = ops
        .iter()
        .find_map(|op| match op {
            Op::Text { text, rect, .. } if text.contains(pedaco) => Some(*rect),
            _ => None,
        })
        .unwrap_or_else(|| panic!("algo com \"{pedaco}\" foi desenhado"));
    let evento = PointerEvent {
        position: PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0),
        click_count: 1,
        ..Default::default()
    };
    ui.pointer_down(form, evento);
    ui.pointer_up(form, evento);
    ui.process_posted();
}

/// TODO 3.16 (FC-311, MSG-11): os *links* da bolha, de outra pessoa e da própria, aparecem
/// inteiros, na cor do *link* e sublinhados, e o clique abre no navegador o destino (o `www.` com
/// o `https://`, sem a pontuação do fim). O `javascript:` e o *link* do Markdown ficam texto, e o
/// clique neles não abre nada; o `on_link` com um endereço que não é `http`/`https` também não.
#[test]
fn os_links_da_bolha_abrem_no_navegador_so_com_http_ou_https() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let texto = |id: i64, t: &str| serde_json::json!([{"id": 100 + id, "ordem": 1, "tipo": 1, "conteudo": t}]);
    let lista = serde_json::json!([
        mensagem_json(1, 8, texto(1, "veja https://a.com/x_(y) e www.b.com.")),
        mensagem_json(2, 7, texto(2, "o meu: http://c.com/d")),
        mensagem_json(3, 8, texto(3, "javascript:alert(1) [abrir](javascript:z)")),
    ]);
    *servidor.fixas.lock().unwrap_or_else(PoisonError::into_inner) = Some(lista.to_string());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let (mut app, principal, c) = abrir_o_chat(&nucleo);
    let ui = &mut app.ui;
    ui.set_text_mode(TextMode::Native);
    let abertos = Abertos::default();
    ui.services_mut().links = Some(Box::new(LinksFalsos(Rc::clone(&abertos))));
    assert!(
        esperar(ui, |ui| quantas(ui, &c) == 3
            && VirtualList::visible(ui, c.lstMensagens.id).len() == 3),
        "as 3 mensagens: {}",
        quantas(ui, &c)
    );

    // O desenho: cada link inteiro, na cor do link do Markdown (a `primaria`, como o web), com o
    // sublinhado embaixo; o resto do texto na cor da bolha.
    let ops = pintar(ui, principal);
    let cor_do_link = ui.theme().color("primary");
    assert_eq!(
        cor_do_link,
        ui.theme().color("primaria"),
        "a cor do link é a primária do projeto"
    );
    for link in ["https://a.com/x_(y)", "www.b.com", "http://c.com/d"] {
        let (rect, cor) = ops
            .iter()
            .find_map(|op| match op {
                Op::Text { text, rect, style } if text == link => Some((*rect, style.color)),
                _ => None,
            })
            .unwrap_or_else(|| panic!("{link:?} desenhado inteiro"));
        assert_eq!(cor, cor_do_link, "{link:?} na cor do link");
        assert!(
            ops.iter().any(|op| matches!(op, Op::Line { from, to, .. }
                if from.y == to.y && from.x == rect.x && to.x == rect.right()
                    && from.y > rect.y + rect.height / 2.0 && from.y < rect.bottom())),
            "{link:?} sublinhado"
        );
    }
    for texto in ["veja", "javascript:alert(1)", "[abrir](javascript:z)"] {
        let cor = ops
            .iter()
            .find_map(|op| match op {
                Op::Text { text, style, .. } if text.contains(texto) => Some(style.color),
                _ => None,
            })
            .unwrap_or_else(|| panic!("{texto:?} desenhado"));
        assert_ne!(cor, cor_do_link, "{texto:?} é texto, não link");
    }

    // O clique abre o destino no navegador; nos dois lados da conversa.
    for link in ["https://a.com/x_(y)", "www.b.com", "http://c.com/d"] {
        clicar_no_texto(ui, principal, link);
    }
    assert_eq!(
        *abertos.borrow(),
        ["https://a.com/x_(y)", "https://www.b.com", "http://c.com/d"],
        "os três abriram, com o https:// no www."
    );

    // O que não é link não abre nada: nem o clique no texto, nem o `on_link` de outro esquema.
    clicar_no_que_tem(ui, principal, "javascript:alert(1)");
    clicar_no_que_tem(ui, principal, "[abrir](javascript:z)");
    let (_, md) = texto_da_bolha(ui, &c, 0).expect("a bolha com os links");
    for endereco in [
        "javascript:alert(1)",
        "file:///C:/Windows/System32/calc.exe",
        "mention:8",
        "",
    ] {
        ui.fire(md.id, "on_link", &EventArgs::Text(endereco.into()));
        ui.process_posted();
    }
    assert_eq!(abertos.borrow().len(), 3, "nada além dos três: {:?}", abertos.borrow());
}

/// Uma mensagem da direta no JSON do `GET /mensagens`.
fn mensagem_json(id: i64, remetente_id: i64, conteudos: serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "remetente_id": remetente_id,
        "remetente": if remetente_id == 7 { "Ana" } else { "Bruno" },
        "conversa_id": DIRETA,
        "inserida": format!("2026-11-01T10:0{id}:00.000Z"),
        "recebida": true,
        "visualizada": true,
        "conteudos": conteudos,
    })
}

/// O momento em UTC (o `inserida` das mensagens do teste).
fn utc(ano: i32, mes: u8, dia: u8, hora: u8, minuto: u8) -> time::OffsetDateTime {
    let mes = time::Month::try_from(mes).expect("mês");
    time::Date::from_calendar_date(ano, mes, dia)
        .and_then(|d| d.with_hms(hora, minuto, 0))
        .expect("data")
        .assume_utc()
}

/// A hora (HH:mm) que a bolha mostra para o momento em UTC: no fuso desta máquina, como o app.
fn hora_local(ano: i32, mes: u8, dia: u8, hora: u8, minuto: u8) -> String {
    hora_local_de(utc(ano, mes, dia, hora, minuto))
}

/// A hora (HH:mm) que a bolha mostra para `momento`, no fuso desta máquina.
fn hora_local_de(momento: time::OffsetDateTime) -> String {
    hora_no_fuso(momento, conversa_registro::fuso_local(momento))
}

/// A bolha da oculta à mostra na linha do item `i`, se for a de uma oculta: (minha, o painel).
fn oculta(ui: &Ui, c: &FrmChatComponents, i: usize) -> Option<(bool, Panel)> {
    let lista = c.lstMensagens.id;
    let parte = |p: ComponentId| VirtualList::part(ui, lista, i, p);
    let propria = Panel {
        id: parte(c.pnlOcultaPropria.id)?,
    };
    let outra = Panel {
        id: parte(c.pnlOcultaOutro.id)?,
    };
    match (propria.visible(ui), outra.visible(ui)) {
        (true, false) => Some((true, propria)),
        (false, true) => Some((false, outra)),
        _ => None,
    }
}

/// Onde está na tela a linha do item `i`.
fn linha(ui: &Ui, c: &FrmChatComponents, i: usize) -> Option<RectF> {
    ui.absolute_rect(VirtualList::item(ui, c.lstMensagens.id, i)?)
}

/// O conteúdo revelado da oculta do outro na linha do item `i` (o texto do `Markdown`), se à mostra.
fn revelado(ui: &Ui, c: &FrmChatComponents, i: usize) -> Option<String> {
    let md = Markdown {
        id: VirtualList::part(ui, c.lstMensagens.id, i, c.mdReveladaOutro.id)?,
    };
    md.visible(ui).then(|| md.text(ui))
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
}

/// TODO 3.6 (FC-304, MSG-16; W `BolhaExcluida.vue`): ocultar a mensagem em outro lugar troca a
/// bolha daqui pelo WS 3 (o `excluida_em` vem do `GET /mensagem/status`). A oculta é tracejada, com
/// "Mensagem oculta" em itálico e sem o texto; o clique revela o conteúdo original (ainda marcado
/// como oculto), e o Enter e o Espaço com o foco nela ocultam e revelam de novo. Revelada, ela
/// continua assim quando a lista é refeita.
#[test]
fn ocultar_em_outro_lugar_troca_a_bolha_pelo_ws_3_e_o_clique_revela() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let lista = |excluida_em: Option<&str>| {
        let mut do_bruno = mensagem_json(
            1,
            8,
            serde_json::json!([{"id": 101, "ordem": 1, "tipo": 1, "conteudo": "segredo do Bruno"}]),
        );
        if let Some(quando) = excluida_em {
            do_bruno["excluida_em"] = quando.into();
        }
        let minha = mensagem_json(
            2,
            7,
            serde_json::json!([{"id": 102, "ordem": 1, "tipo": 1, "conteudo": "oi"}]),
        );
        serde_json::json!([do_bruno, minha]).to_string()
    };
    *servidor.fixas.lock().unwrap_or_else(PoisonError::into_inner) = Some(lista(None));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let conexao = rt.block_on(async {
        let mut conexao = tokio::time::timeout(PRAZO, socket.proxima())
            .await
            .expect("o socket abre");
        let login = conexao.texto().await;
        assert!(login.contains(r#""tipo":1"#), "o login do socket: {login}");
        conexao
    });
    let (mut app, principal, c) = abrir_o_chat(&nucleo);
    let ui = &mut app.ui;
    ui.set_text_mode(TextMode::Native);
    assert!(
        esperar(ui, |ui| quantas(ui, &c) == 2
            && VirtualList::visible(ui, c.lstMensagens.id).len() == 2),
        "as 2 mensagens: {}",
        quantas(ui, &c)
    );
    assert_eq!(bolha(ui, &c, 0), Some((false, "segredo do Bruno".into())));
    assert!(oculta(ui, &c, 0).is_none());

    // Ocultada no web: o servidor manda o WS 3, e o status traz o `excluida_em`.
    let quando = "2026-11-01T11:00:00.000Z";
    *servidor.fixas.lock().unwrap_or_else(PoisonError::into_inner) = Some(lista(Some(quando)));
    *servidor.status.lock().unwrap_or_else(PoisonError::into_inner) = Some(
        serde_json::json!([{"conversa_id": DIRETA, "mensagem_id": 1, "recebida": true,
            "visualizada": true, "reproduzida": false, "excluida_em": quando}])
        .to_string(),
    );
    conexao.enviar(r#"{"tipo":3,"grupo":42,"mensagens":"1"}"#);
    assert!(
        esperar(ui, |ui| oculta(ui, &c, 0).is_some()),
        "a bolha vira a da oculta"
    );
    let (minha, painel) = oculta(ui, &c, 0).expect("a oculta");
    assert!(!minha, "do lado de quem mandou");
    assert!(bolha(ui, &c, 0).is_none(), "sem a bolha de texto");
    assert_eq!(
        bolha(ui, &c, 1),
        Some((true, "oi".into())),
        "a outra mensagem fica como está"
    );

    // Fechada: "Mensagem oculta" em itálico, na borda tracejada, e o texto não aparece.
    let desenhado = |ui: &mut Ui, pedaco: &str| {
        pintar(ui, principal).into_iter().find_map(|op| match op {
            Op::Text { text, style, rect } if text.contains(pedaco) => Some((rect, style)),
            _ => None,
        })
    };
    let desenhou = |ui: &mut Ui, pedaco: &str| desenhado(ui, pedaco).map(|(_, estilo)| estilo);
    let (onde, rotulo) = desenhado(ui, "Mensagem oculta").expect("\"Mensagem oculta\" desenhado");
    assert!(rotulo.font.italic, "em itálico");
    // A bolha é larga o bastante para o ícone e o rótulo inteiro.
    let precisa = ui.measure_text("Mensagem oculta", &rotulo).width;
    assert!(
        precisa <= onde.width + 0.5,
        "o rótulo cabe: precisa {precisa}, tem {}",
        onde.width
    );
    assert!(desenhou(ui, "segredo").is_none(), "fechada, o texto não aparece");
    let fechada = ui.absolute_rect(painel.id).expect("a oculta tem lugar");
    // A hora vai na mesma linha, depois do rótulo e do vão de 12 (3.8); a bolha não é mais larga:
    // termina na hora mais o padding (10), sem sobra.
    let (lugar_da_hora, estilo_da_hora) =
        desenhado(ui, &hora_local(2026, 11, 1, 10, 1)).expect("a hora desenhada na oculta");
    let fim_do_rotulo = onde.x + precisa;
    let fim_da_hora = lugar_da_hora.x + lugar_da_hora.width;
    let comeco_da_hora = fim_da_hora - ui.measure_text(&hora_local(2026, 11, 1, 10, 1), &estilo_da_hora).width;
    assert!(
        (11.5..=15.0).contains(&(comeco_da_hora - fim_do_rotulo)),
        "o vão até a hora: rótulo até {fim_do_rotulo}, hora de {comeco_da_hora}"
    );
    assert!(
        (lugar_da_hora.y + lugar_da_hora.height - (onde.y + onde.height)).abs() <= 3.0,
        "a hora na linha do rótulo: {lugar_da_hora:?} × {onde:?}"
    );
    let sobra = fechada.x + fechada.width - fim_da_hora;
    assert!(
        (10.0..=13.0).contains(&sobra),
        "a oculta fechada sem sobra: {fechada:?}, sobra {sobra}"
    );
    assert!(
        pintar(ui, principal).iter().any(|op| matches!(op,
            Op::StrokeRect { rect, dash, .. } if !dash.is_empty() && (rect.width - fechada.width).abs() < 1.0)),
        "a borda tracejada da oculta"
    );
    assert_eq!(painel.hint(ui), "Clique para ver o conteúdo");

    // O clique revela o conteúdo original, ainda marcado como oculto; a linha cresce.
    let centro = PointF::new(fechada.x + fechada.width / 2.0, fechada.y + fechada.height / 2.0);
    let evento = PointerEvent {
        position: centro,
        click_count: 1,
        ..Default::default()
    };
    let linha_fechada = linha(ui, &c, 0).expect("a linha da oculta");
    ui.pointer_down(principal, evento);
    ui.pointer_up(principal, evento);
    // A bolha e a linha dela crescem juntas, e a linha de baixo não fica por cima.
    let cresceu = |ui: &Ui| {
        let bolha = ui
            .absolute_rect(painel.id)
            .is_some_and(|r| r.height > fechada.height + 8.0);
        let (Some(oculta), Some(seguinte)) = (linha(ui, &c, 0), linha(ui, &c, 1)) else {
            return false;
        };
        bolha && oculta.height > linha_fechada.height + 8.0 && oculta.y + oculta.height <= seguinte.y + 0.5
    };
    assert!(
        esperar(ui, |ui| revelado(ui, &c, 0).as_deref() == Some("segredo do Bruno")
            && cresceu(ui)),
        "o clique revela: {:?}",
        revelado(ui, &c, 0)
    );
    assert!(desenhou(ui, "segredo do Bruno").is_some(), "o texto aparece");
    let cabecalho = desenhou(ui, "Mensagem oculta").expect("ainda marcada como oculta");
    assert!(
        cabecalho.font.italic && cabecalho.font.size < rotulo.font.size,
        "o cabeçalho pequeno: {cabecalho:?}"
    );
    assert_eq!(painel.hint(ui), "Clique para ocultar o conteúdo");

    // Revelada, continua assim quando a lista é refeita.
    VirtualList::refresh(ui, c.lstMensagens.id);
    assert!(esperar(ui, |ui| VirtualList::visible(ui, c.lstMensagens.id).len() == 2));
    assert_eq!(revelado(ui, &c, 0).as_deref(), Some("segredo do Bruno"));

    // O Enter com o foco nela oculta de novo; o Espaço revela.
    let painel = oculta(ui, &c, 0).expect("a oculta").1;
    ui.set_focus(painel.id);
    tecla(ui, principal, Key::Enter);
    assert!(
        esperar(ui, |ui| revelado(ui, &c, 0).is_none()
            && ui
                .absolute_rect(painel.id)
                .is_some_and(|r| (r.height - fechada.height).abs() < 1.0)),
        "o Enter oculta de novo"
    );
    assert!(desenhou(ui, "segredo").is_none());
    tecla(ui, principal, Key::Space);
    assert!(esperar(ui, |ui| revelado(ui, &c, 0).is_some()), "o Espaço revela");
}

/// O texto revelado da oculta da linha do item `i` (o da própria ou o da de outra pessoa), se à
/// mostra.
fn revelado_de(ui: &Ui, c: &FrmChatComponents, i: usize, minha: bool) -> Option<String> {
    let modelo = if minha {
        c.mdReveladaPropria.id
    } else {
        c.mdReveladaOutro.id
    };
    let md = Markdown {
        id: VirtualList::part(ui, c.lstMensagens.id, i, modelo)?,
    };
    md.visible(ui).then(|| md.text(ui))
}

/// TODO 3.16 com a 3.6 (W `BolhaExcluida.vue`, o `CONTROLES`): na oculta revelada, dos dois lados,
/// o clique no *link* abre no navegador e não oculta; o clique no texto fora dele oculta, como o
/// da bolha.
#[test]
fn na_oculta_revelada_o_link_abre_e_nao_oculta() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let oculta_de = |id: i64, remetente_id: i64, texto: &str| {
        let mut m = mensagem_json(
            id,
            remetente_id,
            serde_json::json!([{"id": 100 + id, "ordem": 1, "tipo": 1, "conteudo": texto}]),
        );
        m["excluida_em"] = "2026-11-01T11:00:00.000Z".into();
        m
    };
    let lista = serde_json::json!([
        oculta_de(1, 8, "segredo em https://a.com/s"),
        oculta_de(2, 7, "meu segredo www.b.com"),
    ]);
    *servidor.fixas.lock().unwrap_or_else(PoisonError::into_inner) = Some(lista.to_string());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let (mut app, principal, c) = abrir_o_chat(&nucleo);
    let ui = &mut app.ui;
    ui.set_text_mode(TextMode::Native);
    let abertos = Abertos::default();
    ui.services_mut().links = Some(Box::new(LinksFalsos(Rc::clone(&abertos))));
    assert!(
        esperar(ui, |ui| oculta(ui, &c, 0).is_some() && oculta(ui, &c, 1).is_some()),
        "as duas ocultas"
    );

    for (i, minha, link, destino, fora) in [
        (0, false, "https://a.com/s", "https://a.com/s", "segredo em"),
        (1, true, "www.b.com", "https://www.b.com", "meu segredo"),
    ] {
        // O clique na bolha fechada revela.
        let (lado, painel) = oculta(ui, &c, i).expect("a oculta");
        assert_eq!(lado, minha);
        let r = ui.absolute_rect(painel.id).expect("a oculta tem lugar");
        let evento = PointerEvent {
            position: PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0),
            click_count: 1,
            ..Default::default()
        };
        ui.pointer_down(principal, evento);
        ui.pointer_up(principal, evento);
        assert!(
            esperar(ui, |ui| revelado_de(ui, &c, i, minha).is_some()),
            "{i}: o clique revela"
        );

        // O link abre e a bolha continua revelada.
        let antes = abertos.borrow().len();
        clicar_no_texto(ui, principal, link);
        for _ in 0..5 {
            ui.process_posted();
            ui.update_layout();
        }
        assert_eq!(abertos.borrow()[antes..], [destino.to_string()], "{i}: o link abriu");
        assert!(
            revelado_de(ui, &c, i, minha).is_some(),
            "{i}: o clique no link não oculta"
        );

        // Um `on_link` sem o clique depois (o toque longo) não deixa a marca presa: o clique no
        // texto fora do link oculta.
        let modelo = if minha {
            c.mdReveladaPropria.id
        } else {
            c.mdReveladaOutro.id
        };
        let texto = VirtualList::part(ui, c.lstMensagens.id, i, modelo).expect("o texto revelado");
        ui.fire(texto, "on_link", &EventArgs::Text(destino.into()));
        ui.process_posted();
        clicar_no_que_tem(ui, principal, fora);
        assert!(
            esperar(ui, |ui| revelado_de(ui, &c, i, minha).is_none()),
            "{i}: o clique no texto oculta"
        );
        assert_eq!(abertos.borrow().len(), antes + 2, "{i}: o texto não abre nada");
    }
}

/// A bolha de chamada à mostra na linha do item `i`, se for a de uma chamada: (minha, o painel, o
/// círculo do ícone).
fn chamada(ui: &Ui, c: &FrmChatComponents, i: usize) -> Option<(bool, Panel, Panel)> {
    let lista = c.lstMensagens.id;
    let parte = |p: ComponentId| VirtualList::part(ui, lista, i, p);
    let propria = Panel {
        id: parte(c.pnlChamadaPropria.id)?,
    };
    let outra = Panel {
        id: parte(c.pnlChamadaOutro.id)?,
    };
    match (propria.visible(ui), outra.visible(ui)) {
        (true, false) => Some((
            true,
            propria,
            Panel {
                id: parte(c.pnlIconeChamadaPropria.id)?,
            },
        )),
        (false, true) => Some((
            false,
            outra,
            Panel {
                id: parte(c.pnlIconeChamadaOutro.id)?,
            },
        )),
        _ => None,
    }
}

/// Um conteúdo de chamada (tipo 6) no JSON do `GET /mensagens`.
fn conteudo_de_chamada(id: i64, chamada: serde_json::Value) -> serde_json::Value {
    serde_json::json!([{"id": id, "ordem": 1, "tipo": 6, "conteudo": chamada.to_string()}])
}

/// TODO 3.7 (FC-305, MSG-13; W `BolhaChamada.vue`, K `BolhaChamada` em `Bolhas.kt`): a chamada
/// tem a bolha dela, do lado de quem ligou: o ícone do tipo num círculo da cor da situação, o
/// título em peso médio e, fora do grupo, o nome com a duração (`mm:ss`) ou o status, em vermelho
/// quando a chamada falhou; no grupo, uma linha por participante. A largura fica entre 220 e 320 e
/// cabe o texto mais largo.
#[test]
fn a_chamada_tem_a_bolha_com_o_tipo_a_situacao_e_os_participantes() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let dois = serde_json::json!([
        {"usuario_id": 7, "nome": "Ana", "status": 3, "duracao": null},
        {"usuario_id": 8, "nome": "Bruno", "status": 3, "duracao": 120}
    ]);
    let lista = serde_json::json!([
        // Vídeo, do Bruno, encerrada: 125 s.
        mensagem_json(
            1,
            8,
            conteudo_de_chamada(
                101,
                serde_json::json!({"chamada_id": 10, "tipo": 2, "status": 4, "duracao": 125,
                    "iniciada": "2026-11-01T10:00:05", "finalizada": "2026-11-01T10:02:10",
                    "participantes": dois}),
            )
        ),
        // Áudio, minha, perdida.
        mensagem_json(
            2,
            7,
            conteudo_de_chamada(
                102,
                serde_json::json!({"chamada_id": 11, "tipo": 1, "status": 5, "duracao": null,
                    "iniciada": null, "finalizada": null, "participantes": dois}),
            )
        ),
        // Vídeo em grupo, do Bruno: cada participante com a duração ou o status.
        mensagem_json(
            3,
            8,
            conteudo_de_chamada(
                103,
                serde_json::json!({"chamada_id": 12, "tipo": 2, "status": 4, "duracao": 300,
                "iniciada": "2026-11-01T10:00:05", "finalizada": "2026-11-01T10:05:05",
                "participantes": [
                    {"usuario_id": 7, "nome": "Ana", "status": 4, "duracao": 60},
                    {"usuario_id": 8, "nome": "Bruno", "status": 1, "duracao": null},
                    {"usuario_id": 9, "nome": "Maria Eduarda Albuquerque", "status": 2,
                        "duracao": null}
                ]}),
            )
        ),
    ]);
    *servidor.fixas.lock().unwrap_or_else(PoisonError::into_inner) = Some(lista.to_string());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let (mut app, principal, c) = abrir_o_chat(&nucleo);
    let ui = &mut app.ui;
    ui.set_text_mode(TextMode::Native);
    assert!(
        esperar(ui, |ui| quantas(ui, &c) == 3
            && VirtualList::visible(ui, c.lstMensagens.id).len() == 3),
        "as 3 mensagens: {}",
        quantas(ui, &c)
    );
    // As três com a bolha de chamada, do lado de quem ligou, e nenhuma de texto.
    let lados: Vec<_> = (0..3).map(|i| chamada(ui, &c, i).map(|(minha, ..)| minha)).collect();
    assert_eq!(lados, [Some(false), Some(true), Some(false)]);
    assert!((0..3).all(|i| bolha(ui, &c, i).is_none()), "sem a bolha de texto");

    let cor = |ui: &Ui, nome: &str| {
        ui.theme()
            .resolve_color(nome)
            .unwrap_or_else(|| panic!("{nome} na paleta"))
    };
    let ops = pintar(ui, principal);
    let lugar_da_bolha = |ui: &Ui, i: usize| {
        let (_, painel, _) = chamada(ui, &c, i).expect("a chamada");
        ui.absolute_rect(painel.id).expect("a bolha tem lugar")
    };
    // O texto que contém `pedaco` desenhado a partir de dentro da bolha `i`.
    let desenhado = |ui: &Ui, i: usize, pedaco: &str| {
        let bolha = lugar_da_bolha(ui, i);
        ops.iter().find_map(|op| match op {
            Op::Text { text, style, rect }
                if text.contains(pedaco)
                    && (bolha.x..bolha.x + bolha.width).contains(&rect.x)
                    && (bolha.y..bolha.y + bolha.height).contains(&rect.y) =>
            {
                Some((*rect, style.clone()))
            }
            _ => None,
        })
    };
    // O texto cabe no lugar dele, sem quebrar, e não passa da borda da bolha.
    let cabe = |ui: &Ui, i: usize, texto: &str| {
        let (onde, estilo) = desenhado(ui, i, texto).unwrap_or_else(|| panic!("{texto:?} desenhado na bolha {i}"));
        let precisa = ui.measure_text(texto, &estilo).width;
        let bolha = lugar_da_bolha(ui, i);
        assert!(
            precisa <= onde.width + 0.5 && onde.x + precisa <= bolha.x + bolha.width + 0.5,
            "{texto:?} cabe: precisa {precisa}, tem {onde:?} na bolha {bolha:?}"
        );
        estilo
    };

    // O título em peso médio; o nome com a duração, na cor da hora da bolha.
    for (i, titulo) in ["Chamada de vídeo", "Chamada de áudio", "Chamada de vídeo em grupo"]
        .into_iter()
        .enumerate()
    {
        let estilo = cabe(ui, i, titulo);
        assert_eq!(estilo.font.weight, FontWeight::Medium, "{titulo:?} em peso médio");
    }
    assert_eq!(cabe(ui, 0, "Bruno · 02:05").color, cor(ui, "hora_bolha"));
    // A perdida: o status em vermelho.
    assert_eq!(cabe(ui, 1, "Ana · Perdida").color, cor(ui, "chamada_perdida"));
    // No grupo, as linhas dos participantes, e não o nome de quem ligou.
    for participante in ["Ana · 01:00", "Bruno · Perdida", "Maria Eduarda Albuquerque · Recusou"] {
        cabe(ui, 2, participante);
    }
    assert!(
        desenhado(ui, 2, "Bruno · 05:00").is_none(),
        "no grupo, sem o detalhe de quem ligou"
    );

    // O círculo do ícone e o ícone na cor da situação: verde na encerrada, vermelho na perdida.
    let dentro = |r: RectF, p: &PointF| {
        p.x >= r.x - 0.5 && p.x <= r.x + r.width + 0.5 && p.y >= r.y - 0.5 && p.y <= r.y + r.height + 0.5
    };
    let pintou = |ui: &Ui, i: usize, situacao: &str| {
        let (_, _, circulo) = chamada(ui, &c, i).expect("a chamada");
        let r = ui.absolute_rect(circulo.id).expect("o círculo tem lugar");
        let (fundo, traco) = (cor(ui, &format!("{situacao}/15")), cor(ui, situacao));
        let tem_fundo = ops.iter().any(|op| {
            matches!(op, Op::FillRect { rect, color, .. }
                if *color == fundo && (rect.width - r.width).abs() < 1.0 && dentro(r, &PointF::new(rect.x, rect.y)))
        });
        let tem_icone = ops.iter().any(|op| match op {
            Op::FillPath { contours, color } | Op::StrokePath { contours, color, .. } => {
                *color == traco && contours.iter().flat_map(|(pontos, _)| pontos).all(|p| dentro(r, p))
            }
            _ => false,
        });
        (tem_fundo, tem_icone)
    };
    assert_eq!(pintou(ui, 0, "chamada_recebida"), (true, true), "a encerrada");
    assert_eq!(pintou(ui, 1, "chamada_perdida"), (true, true), "a perdida");

    // A largura entre 220 e 320; a do grupo cresce para a linha mais larga (que coube acima).
    let largura = |ui: &Ui, i: usize| lugar_da_bolha(ui, i).width;
    for i in 0..3 {
        let l = largura(ui, i);
        assert!((220.0..=320.0).contains(&l), "a bolha {i} com {l}");
    }
    // As diretas, com menos conteúdo que o mínimo, ficam no mínimo.
    assert_eq!((largura(ui, 0), largura(ui, 1)), (220.0, 220.0));
    // A do grupo termina na linha mais larga mais o padding (12), sem sobra.
    let linha = "Maria Eduarda Albuquerque · Recusou";
    let (onde, estilo) = desenhado(ui, 2, linha).expect("a linha mais larga");
    let fim_do_texto = onde.x + ui.measure_text(linha, &estilo).width;
    let bolha = lugar_da_bolha(ui, 2);
    let sobra = bolha.x + bolha.width - fim_do_texto;
    assert!(
        bolha.width > 220.0 && (12.0..=15.0).contains(&sobra),
        "o grupo cresce até a linha mais larga: {bolha:?}, sobra {sobra}"
    );
}

#[test]
fn as_falhas_mostram_o_erro_e_tentar_de_novo_traz_as_mensagens() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    servidor.falhar.store(true, Ordering::SeqCst);
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let (mut app, principal, c) = abrir_o_chat(&nucleo);
    let ui = &mut app.ui;
    // O texto desenhado como texto, para achar o "Tentar de novo" (como em `componentes.rs`).
    ui.set_text_mode(TextMode::Native);

    // A primeira carga falha com a lista vazia: o erro no lugar dela, com "Tentar de novo".
    assert!(
        esperar(ui, |ui| c.pnlEstadoMensagens.visible(ui)
            && !servidor.pedidos().is_empty()),
        "o painel de estado"
    );
    let desenhou = |ui: &mut Ui, texto: &str| {
        pintar(ui, principal)
            .iter()
            .any(|op| matches!(op, Op::Text { text, .. } if text == texto))
    };
    let inicio = Instant::now();
    while !desenhou(ui, "Tentar de novo") {
        assert!(inicio.elapsed() < PRAZO, "o \"Tentar de novo\" do erro");
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(quantas(ui, &c), 0);
    assert!(
        !c.bnrAvisoChat.visible(ui),
        "com a lista vazia, o erro fica no painel, não na faixa"
    );

    // De volta o servidor, o "Tentar de novo" traz as recentes.
    servidor.falhar.store(false, Ordering::SeqCst);
    clicar_no_texto(ui, principal, "Tentar de novo");
    assert!(
        esperar(ui, |ui| quantas(ui, &c) == RECENTES as usize
            && !c.pnlEstadoMensagens.visible(ui)),
        "as recentes depois do \"Tentar de novo\": {}",
        quantas(ui, &c)
    );
    assert_eq!(servidor.pedidos().len(), 2);

    // As anteriores falham: o erro na faixa e o "Tentar de novo" na pílula do topo.
    servidor.falhar.store(true, Ordering::SeqCst);
    for _ in 0..60 {
        roda(ui, principal, &c, 2000.0);
        ui.process_posted();
        ui.update_layout();
        if servidor.pedidos().len() > 2 {
            break;
        }
    }
    assert!(
        esperar(ui, |ui| c.bnrAvisoChat.visible(ui) && c.btnAnteriores.visible(ui)),
        "a faixa e o \"Tentar de novo\" da pílula"
    );
    assert!(!c.bnrAvisoChat.title(ui).is_empty(), "a faixa diz o erro");
    assert!(c.lytAnteriores.visible(ui) && !c.lblAnteriores.visible(ui));
    assert_eq!(quantas(ui, &c), RECENTES as usize);
    assert_eq!(servidor.pedidos().len(), 3, "uma carga só, sem repetir sozinha");

    // De volta o servidor, o "Tentar de novo" da pílula traz as anteriores.
    servidor.falhar.store(false, Ordering::SeqCst);
    assert!(ui.click(c.btnAnteriores.id));
    let com_as_anteriores = RECENTES as usize + PAGINA as usize - 1;
    assert!(
        esperar(ui, |ui| quantas(ui, &c) >= com_as_anteriores
            && !c.lytAnteriores.visible(ui)),
        "as anteriores depois do \"Tentar de novo\": {}",
        quantas(ui, &c)
    );
}
