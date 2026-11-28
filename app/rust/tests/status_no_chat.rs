//! Teste da 3.11 (`TODO.md`, FC-309, MSG-08, MSG-10; W `MessageBubble.vue`, K `IconeStatus`): o
//! status de entrega das minhas, numa coluna à direita da bolha. Sem janela de verdade, com o banco
//! em memória e o servidor e o socket falsos (nada sai da máquina).
//!
//! - cada minha mostra o ícone do status dela: ✓ (enviada), ✓✓ cinza (recebida), ✓✓ na cor primária
//!   (vista), também a oculta; a de chamada fica com a coluna vazia, alinhada com as outras; a de
//!   outra pessoa não tem a coluna;
//! - o WS 3 (alguém leu, no web ou no celular) troca o ícone na hora;
//! - a que ainda sai mostra o relógio, e a recusada, o ícone de erro.

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::pages::{Op, RecordingCanvas};
use aylis::core::{Color, ComponentId, Key, KeyEvent, PointF, RectF, Ui};
use conversa::generated::{FrmChatComponents, Icon, Layout, Panel};
use conversa::telas::chat::ligacao as chat;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{ConexaoFalsa, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-do-status";
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;
/// O id da primeira que o servidor grava pelo `PUT`.
const PRIMEIRO_ID: i64 = 500;
/// A resposta lenta do `PUT`: o tempo de ver o relógio.
const LENTO: Duration = Duration::from_millis(800);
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

/// Como o `PUT /mensagem` responde.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Modo {
    /// Grava e devolve a linha depois de [`LENTO`].
    Lento,
    /// O 403 de permissão, sem gravar.
    Recusar,
}

/// O servidor falso: a lista da *fixture*, os contatos, as mensagens da direta, o `PUT /mensagem`
/// e o `GET /mensagem/status`, com o status de cada uma como está na lista dele.
struct Servidor {
    http: ServidorHttpFalso,
    modo: Arc<Mutex<Modo>>,
    mensagens: Arc<Mutex<Vec<serde_json::Value>>>,
}

impl Servidor {
    async fn com(mensagens: Vec<serde_json::Value>) -> Self {
        let http = ServidorHttpFalso::subir().await;
        let modo = Arc::new(Mutex::new(Modo::Lento));
        let mensagens = Arc::new(Mutex::new(mensagens));
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        http.despachar({
            let modo = Arc::clone(&modo);
            let mensagens = Arc::clone(&mensagens);
            move |r| match (r.metodo.as_str(), r.caminho()) {
                ("PUT", "/api/mensagem") => {
                    if *modo.lock().unwrap_or_else(PoisonError::into_inner) == Modo::Recusar {
                        return Some(RespostaFalsa::json(403, &serde_json::json!({ "error": MOTIVO }).to_string()));
                    }
                    let corpo: serde_json::Value =
                        serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("o corpo é JSON");
                    let texto = corpo["conteudos"][0]["conteudo"].as_str().unwrap_or_default().to_owned();
                    let mut mensagens = mensagens.lock().unwrap_or_else(PoisonError::into_inner);
                    let id = PRIMEIRO_ID
                        + mensagens
                            .iter()
                            .filter(|m| m["id"].as_i64() >= Some(PRIMEIRO_ID))
                            .count() as i64;
                    let mut nova = texto_de(id, EU, &texto);
                    nova["recebida"] = false.into();
                    nova["visualizada"] = false.into();
                    mensagens.push(nova);
                    Some(
                        RespostaFalsa::json(
                            200,
                            &format!(
                                r#"{{"id":{id},"usuario_id":{EU},"conversa_id":{DIRETA},"inserida":"2026-11-13T14:00:01.000Z","alterada":null,"visivel_em":null,"excluida_em":null,"excluida_por":null,"mensagem_referencia":null}}"#
                            ),
                        )
                        .com_atraso(LENTO),
                    )
                }
                ("GET", "/api/mensagem/status") => {
                    let pedidas: Vec<i64> = r
                        .parametro("mensagem")
                        .unwrap_or_default()
                        .split(',')
                        .filter_map(|id| id.trim().parse().ok())
                        .collect();
                    let lista: Vec<serde_json::Value> = mensagens
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .iter()
                        .filter(|m| m["id"].as_i64().is_some_and(|id| pedidas.contains(&id)))
                        .map(|m| {
                            serde_json::json!({
                                "conversa_id": DIRETA,
                                "mensagem_id": m["id"],
                                "recebida": m["recebida"],
                                "visualizada": m["visualizada"],
                                "reproduzida": false,
                                "excluida_em": m["excluida_em"],
                            })
                        })
                        .collect();
                    Some(RespostaFalsa::json(200, &serde_json::Value::from(lista).to_string()))
                }
                ("GET", "/api/mensagens") if r.parametro("conversa").as_deref() == Some("42") => {
                    let lista = mensagens.lock().unwrap_or_else(PoisonError::into_inner).clone();
                    Some(RespostaFalsa::json(200, &serde_json::Value::from(lista).to_string()))
                }
                ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                _ => sincronizacao_vazia(r),
            }
        });
        Self { http, modo, mensagens }
    }

    fn modo(&self, modo: Modo) {
        *self.modo.lock().unwrap_or_else(PoisonError::into_inner) = modo;
    }

    /// O Bruno leu a mensagem `id` (no web ou no celular): o servidor marca, e o WS 3 avisa.
    fn lida(&self, id: i64) {
        for m in self
            .mensagens
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter_mut()
            .filter(|m| m["id"].as_i64() == Some(id))
        {
            m["recebida"] = true.into();
            m["visualizada"] = true.into();
        }
    }
}

/// Uma mensagem de texto da direta, no formato do `GET /mensagens`, recebida e vista.
fn texto_de(id: i64, remetente_id: i64, texto: &str) -> serde_json::Value {
    let nome = if remetente_id == EU { "Ana" } else { "Bruno" };
    serde_json::json!({
        "id": id,
        "remetente_id": remetente_id,
        "remetente": nome,
        "conversa_id": DIRETA,
        "inserida": format!("2026-11-13T14:{:02}:00.000Z", id % 60),
        "recebida": true,
        "visualizada": true,
        "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": texto}],
    })
}

/// Uma minha, com o status dado.
fn minha(id: i64, recebida: bool, visualizada: bool) -> serde_json::Value {
    let mut m = texto_de(id, EU, &format!("Minha {id}"));
    m["recebida"] = recebida.into();
    m["visualizada"] = visualizada.into();
    m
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

fn quantas(ui: &Ui, c: &FrmChatComponents) -> usize {
    usize::try_from(c.lstMensagens.item_count(ui)).unwrap_or(0)
}

/// A coluna do status na linha do item `i`: `None` sem a coluna (a de outra pessoa); `Some("")`
/// com a coluna sem ícone (a de chamada); senão, o ícone à mostra (só um).
fn status(ui: &Ui, c: &FrmChatComponents, i: usize) -> Option<String> {
    let parte = |modelo: ComponentId| VirtualList::part(ui, c.lstMensagens.id, i, modelo);
    let linha = parte(c.lytLinhaPropria.id)?;
    if !(Layout { id: linha }).visible(ui) {
        return None;
    }
    let icones = [
        (c.icoEnviando.id, "relógio"),
        (c.icoEnviada.id, "✓"),
        (c.icoEntregue.id, "✓✓ cinza"),
        (c.icoLida.id, "✓✓ azul"),
        (c.icoFalhou.id, "erro"),
    ];
    let a_mostra: Vec<&str> = icones
        .iter()
        .filter(|(modelo, _)| parte(*modelo).is_some_and(|id| Icon { id }.visible(ui)))
        .map(|(_, nome)| *nome)
        .collect();
    assert!(a_mostra.len() <= 1, "um ícone por linha: {a_mostra:?}");
    Some(a_mostra.first().copied().unwrap_or_default().to_owned())
}

fn todos(ui: &Ui, c: &FrmChatComponents) -> Vec<Option<String>> {
    (0..quantas(ui, c)).map(|i| status(ui, c, i)).collect()
}

fn lugar(ui: &Ui, id: ComponentId) -> RectF {
    ui.absolute_rect(id).expect("o controle tem lugar")
}

/// A bolha minha à mostra na linha do item `i` (a de texto, a oculta ou a de chamada).
fn bolha_minha(ui: &Ui, c: &FrmChatComponents, i: usize) -> ComponentId {
    [c.pnlBolhaPropria.id, c.pnlOcultaPropria.id, c.pnlChamadaPropria.id]
        .into_iter()
        .filter_map(|modelo| VirtualList::part(ui, c.lstMensagens.id, i, modelo))
        .find(|&id| Panel { id }.visible(ui))
        .expect("a bolha minha")
}

fn digitar_e_enviar(ui: &mut Ui, form: ComponentId, c: &FrmChatComponents, texto: &str) {
    ui.set_focus(c.memMensagem.id);
    ui.text_input(form, texto);
    ui.process_posted();
    ui.key_down(
        form,
        KeyEvent {
            key: Key::Enter,
            ..KeyEvent::default()
        },
    );
    ui.process_posted();
}

#[test]
fn o_icone_segue_o_status_e_o_ws3_troca_na_hora() {
    let rt = runtime();
    let chamada = serde_json::json!({"chamada_id": 11, "tipo": 1, "status": 4, "duracao": 65,
        "iniciada": null, "finalizada": null, "participantes": []});
    let mut de_chamada = minha(5, true, true);
    de_chamada["conteudos"] = serde_json::json!([{"id": 9005, "ordem": 1, "tipo": 6, "conteudo": chamada.to_string()}]);
    let mut oculta = minha(6, true, false);
    oculta["excluida_em"] = "2026-11-13T15:00:00.000Z".into();
    let mut longa = minha(7, false, false);
    longa["conteudos"][0]["conteudo"] = "Uma minha comprida, que quebra em várias linhas. ".repeat(12).into();
    let servidor = rt.block_on(Servidor::com(vec![
        minha(1, false, false),
        minha(2, true, false),
        minha(3, true, true),
        texto_de(4, BRUNO, "Do Bruno"),
        de_chamada,
        oculta,
        longa,
    ]));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let ws = conexao(&rt, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, &nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    let ate = |s: &str| Some(s.to_owned());
    let esperado = vec![
        ate("✓"),
        ate("✓✓ cinza"),
        ate("✓✓ azul"),
        None,
        ate(""),
        ate("✓✓ cinza"),
        ate("✓"),
    ];
    assert!(
        esperar(ui, |ui| todos(ui, &c) == esperado),
        "o ícone de cada uma: {:?}",
        todos(ui, &c)
    );
    for _ in 0..10 {
        ui.process_posted();
        ui.update_layout();
    }

    // O desenho: o ✓ e o ✓✓ recebido na cor apagada da bolha enviada, o ✓✓ visto na cor cheia (os
    // nomes `_propria` da paleta, sobre o azul: registro `2026-11-28-01`), e o ✓✓ com mais traço
    // que o ✓.
    let (cinza, azul) = (cor(ui, "status_entregue_propria"), cor(ui, "status_lida_propria"));
    let (enviada, entregue, lida) = (icone(ui, &c, 0), icone(ui, &c, 1), icone(ui, &c, 2));
    assert_eq!((enviada.0, entregue.0, lida.0), (cinza, cinza, azul), "as cores");
    assert!(
        entregue.1 > enviada.1 && entregue.1 == lida.1,
        "o ✓✓ não é o ✓: {} {} {}",
        enviada.1,
        entregue.1,
        lida.1
    );

    // A longa: a bolha vai até a máxima da linha menos a coluna (as duas juntas, na fração).
    let disponivel = VirtualList::item_extent(ui, c.lstMensagens.id)
        - ui.control(c.pnlMensagem.id).map_or(0.0, |cb| cb.padding().horizontal());
    let largura = lugar(ui, bolha_minha(ui, &c, 6)).width;
    assert!(
        ((disponivel * 0.75).floor() - 18.0 - largura).abs() < 0.5,
        "a longa com {largura} em {disponivel}"
    );

    // A de chamada fica alinhada com as outras minhas (a coluna sem ícone), e a coluna fica entre
    // a bolha e a borda da linha.
    let direita = |ui: &Ui, i: usize| lugar(ui, bolha_minha(ui, &c, i)).right();
    assert!((direita(ui, 0) - direita(ui, 4)).abs() < 0.5, "a chamada alinhada");
    assert!((direita(ui, 0) - direita(ui, 5)).abs() < 0.5, "a oculta alinhada");
    let coluna = lugar(
        ui,
        VirtualList::part(ui, c.lstMensagens.id, 0, c.lytStatusPropria.id).expect("a coluna"),
    );
    let o_icone = lugar(
        ui,
        VirtualList::part(ui, c.lstMensagens.id, 0, c.icoEnviada.id).expect("o ✓"),
    );
    let bolha = lugar(ui, bolha_minha(ui, &c, 0));
    assert!(
        (coluna.x - bolha.right() - 4.0).abs() < 0.5,
        "4 entre a bolha e o ícone: {coluna:?} {bolha:?}"
    );
    assert!(
        (o_icone.width - 14.0).abs() < 0.5 && (o_icone.height - 14.0).abs() < 0.5,
        "o ícone de 14: {o_icone:?}"
    );
    assert!(
        (bolha.bottom() - o_icone.bottom() - 4.0).abs() < 0.5,
        "o ícone embaixo, 4 acima do fim da bolha: {o_icone:?} {bolha:?}"
    );

    // O Bruno leu a 1 e a 2 (no web): o WS 3 troca os ícones.
    servidor.lida(1);
    servidor.lida(2);
    ws.enviar(r#"{"tipo":3,"grupo":42,"mensagens":"1,2"}"#);
    let esperado = vec![
        ate("✓✓ azul"),
        ate("✓✓ azul"),
        ate("✓✓ azul"),
        None,
        ate(""),
        ate("✓✓ cinza"),
        ate("✓"),
    ];
    assert!(
        esperar(ui, |ui| todos(ui, &c) == esperado),
        "a lida no web: {:?}",
        todos(ui, &c)
    );

    // A que ainda sai: o relógio (cinza), até a resposta; depois, o ✓.
    digitar_e_enviar(ui, principal, &c, "Saindo agora");
    assert!(
        esperar(ui, |ui| quantas(ui, &c) == 8 && status(ui, &c, 7) == ate("relógio")),
        "o relógio: {:?}",
        todos(ui, &c)
    );
    ui.update_layout();
    assert_eq!(icone(ui, &c, 7).0, cinza, "o relógio em cinza");
    assert!(
        esperar(ui, |ui| quantas(ui, &c) == 8 && status(ui, &c, 7) == ate("✓")),
        "a enviada: {:?}",
        todos(ui, &c)
    );

    // A recusada: o ícone de erro, em vermelho, com o "Não enviada" embaixo.
    servidor.modo(Modo::Recusar);
    digitar_e_enviar(ui, principal, &c, "Esta não vai");
    assert!(
        esperar(ui, |ui| quantas(ui, &c) == 9 && status(ui, &c, 8) == ate("erro")),
        "a recusada: {:?}",
        todos(ui, &c)
    );
    ui.update_layout();
    assert_eq!(icone(ui, &c, 8).0, cor(ui, "erro"), "o erro em vermelho");
    let falha = VirtualList::part(ui, c.lstMensagens.id, 8, c.lytFalhaPropria.id).expect("a linha da falha");
    assert!(Layout { id: falha }.visible(ui), "o \"Não enviada\"");
}

fn cor(ui: &Ui, nome: &str) -> Color {
    ui.theme()
        .resolve_color(nome)
        .unwrap_or_else(|| panic!("{nome} na paleta"))
}

/// O ícone desenhado na coluna do status da linha `i`: a cor e quantos pontos o traço tem.
fn icone(ui: &mut Ui, c: &FrmChatComponents, i: usize) -> (Color, usize) {
    let coluna = lugar(
        ui,
        VirtualList::part(ui, c.lstMensagens.id, i, c.lytStatusPropria.id).expect("a coluna"),
    );
    let dentro = |p: &PointF| {
        p.x >= coluna.x - 0.5 && p.x <= coluna.right() + 0.5 && p.y >= coluna.y - 0.5 && p.y <= coluna.bottom() + 0.5
    };
    let mut canvas = RecordingCanvas::new(None);
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.paint(principal, &mut canvas);
    let tracos: Vec<(Color, usize)> = canvas
        .ops
        .iter()
        .filter_map(|op| match op {
            Op::FillPath { contours, color } | Op::StrokePath { contours, color, .. }
                if contours.iter().flat_map(|(pontos, _)| pontos).all(dentro) =>
            {
                Some((*color, contours.iter().map(|(pontos, _)| pontos.len()).sum()))
            }
            _ => None,
        })
        .collect();
    assert_eq!(tracos.len(), 1, "um ícone desenhado na coluna {i}: {tracos:?}");
    tracos[0]
}
