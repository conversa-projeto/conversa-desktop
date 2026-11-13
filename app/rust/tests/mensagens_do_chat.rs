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
//!   que falham vão para a faixa, e a pílula do topo oferece "Tentar de novo".

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::pages::{Op, RecordingCanvas};
use aylis::core::{ComponentId, FontWeight, Key, KeyEvent, PointF, PointerEvent, RectF, TextMode, Ui, WheelEvent};
use conversa::generated::{FrmChatComponents, FrmPrincipal, Markdown, Panel};
use conversa::telas::chat::ligacao as chat;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo, PAGINA, RECENTES};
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
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, nucleo, DIRETA).expect("o chat abre");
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

/// A mensagem no topo da lista (o primeiro item à vista) e o y da linha dela na tela.
fn topo(ui: &Ui, c: &FrmChatComponents) -> Option<(i64, f32)> {
    let lista = c.lstMensagens.id;
    let i = *VirtualList::visible(ui, lista).first()?;
    let (_, texto) = bolha(ui, c, i)?;
    let linha = VirtualList::item(ui, lista, i)?;
    Some((numero(&texto)?, ui.absolute_rect(linha)?.y))
}

/// O y na tela da linha da mensagem `n`, se ela está à vista.
fn y_da_mensagem(ui: &Ui, c: &FrmChatComponents, n: i64) -> Option<f32> {
    let lista = c.lstMensagens.id;
    VirtualList::visible(ui, lista).into_iter().find_map(|i| {
        let (_, texto) = bolha(ui, c, i)?;
        (numero(&texto)? == n).then(|| ui.absolute_rect(VirtualList::item(ui, lista, i)?).map(|r| r.y))?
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
    assert!(
        esperar(ui, |ui| VirtualList::visible(ui, lista).contains(&i994)),
        "a 994 à vista"
    );
    let alta = VirtualList::item_span(ui, lista, i994).expect("a 994").1;
    let baixa = VirtualList::item_span(ui, lista, i995).expect("a 995").1;
    assert!(alta > baixa + 10.0, "a comprida mais alta: {alta} contra {baixa}");
    let comprida = lado(ui, i994, c.pnlBolhaPropria.id);
    assert!(
        comprida.width <= fim.width * 0.75 + 1.0 && comprida.width > fim.width * 0.6,
        "a comprida vai até 75% da largura: {comprida:?}"
    );
    // A janela mais estreita e de volta: a bolha acompanha a largura da lista (a largura dela é
    // do `on_bind`, que a lista chama de novo quando as linhas mudam de largura).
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
        };
        assert!(
            esperar(ui, dentro),
            "com a janela de {nova}: a comprida {:?} na lista {:?}",
            VirtualList::part(ui, lista, i994, c.pnlBolhaPropria.id).and_then(|p| ui.absolute_rect(p)),
            ui.absolute_rect(lista)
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
    // A menção em seminegrito; o marcador em itálico; a legenda, normal.
    assert_eq!(achar("@Maria").font.weight, FontWeight::SemiBold);
    assert!(achar("Imagem").font.italic, "o marcador em itálico");
    assert!(!achar("legenda").font.italic);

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
        (altura(ui, 2) - duas).abs() < 1.0,
        "o marcador e a legenda, duas linhas"
    );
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
