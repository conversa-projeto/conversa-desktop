//! Teste da 3.9 (`TODO.md`, FC-307, ENV-01; K `feature/chat` `CampoMensagem.kt` e `Bolhas.kt`; W
//! `components/MessageInput.vue`): o campo de mensagem e a bolha que não foi, no chat sem janela de
//! verdade, com o banco em memória e o servidor e o socket falsos (nada sai da máquina).
//!
//! - o Enter envia; o Shift+Enter quebra a linha, e só espaços não vai. O campo fica vazio, e a
//!   minha aparece no fim antes da resposta, e depois fica a real, uma vez só;
//! - o botão de enviar só aparece com texto e manda do mesmo jeito; o clique no campo, ao lado do
//!   botão, chega ao campo (a camada do botão deixa passar);
//! - a recusada (o 403 de permissão) mostra o motivo acima do campo e a bolha com "Não enviada",
//!   "Reenviar" e "Apagar"; o "Reenviar" manda de novo, e o "Apagar" tira a mensagem;
//! - digitar avisa os outros (3.17, ENV-15): o `POST /conversa/digitando` no máximo a cada 2,5 s,
//!   o último adiado; só espaços e o campo vazio não avisam, e depois do envio o aviso sai na hora.

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::controls::{ScrollAlign, VirtualList};
use aylis::core::{ComponentId, Key, KeyEvent, Modifiers, PointF, PointerEvent, RectF, Ui};
use conversa::generated::{FrmChatComponents, Layout, Markdown, Panel};
use conversa::telas::chat::ligacao as chat;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-do-envio";
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// A Ana, a conta da sessão.
const EU: i64 = 7;
/// O primeiro id que o servidor dá às que chegam.
const PRIMEIRO_ID: i64 = 500;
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
    /// Grava e devolve depois de 400 ms (o teste vê a otimista antes).
    Lento,
    /// O 403 de permissão, sem gravar.
    Recusar,
    /// Não grava e só responde depois de um minuto (a foto da que ainda sai, com o relógio).
    Parado,
}

/// O servidor falso: a lista da *fixture*, os contatos e a direta 42 com a mensagem do Bruno e as
/// que chegaram pelo `PUT`.
struct Servidor {
    http: ServidorHttpFalso,
    modo: Arc<Mutex<Modo>>,
    mensagens: Arc<Mutex<Vec<serde_json::Value>>>,
}

impl Servidor {
    async fn subir(modo: Modo) -> Self {
        Self::com(modo, vec![mensagem(1, 8, "Bruno", "Oi, Ana!")]).await
    }

    /// O servidor com as `mensagens` da direta no começo.
    async fn com(modo: Modo, mensagens: Vec<serde_json::Value>) -> Self {
        let http = ServidorHttpFalso::subir().await;
        let modo = Arc::new(Mutex::new(modo));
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
                    let modo = *modo.lock().unwrap_or_else(PoisonError::into_inner);
                    if modo == Modo::Recusar {
                        return Some(RespostaFalsa::json(403, &serde_json::json!({ "error": MOTIVO }).to_string()));
                    }
                    if modo == Modo::Parado {
                        return Some(RespostaFalsa::json(200, "{}").com_atraso(Duration::from_secs(60)));
                    }
                    let corpo: serde_json::Value =
                        serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("o corpo é JSON");
                    let texto = corpo["conteudos"][0]["conteudo"].as_str().unwrap_or_default().to_owned();
                    let mut mensagens = mensagens.lock().unwrap_or_else(PoisonError::into_inner);
                    let id = PRIMEIRO_ID + mensagens.len() as i64 - 1;
                    mensagens.push(mensagem(id, EU, "Ana", &texto));
                    let linha = RespostaFalsa::json(
                        200,
                        &format!(
                            r#"{{"id":{id},"usuario_id":{EU},"conversa_id":{DIRETA},"inserida":"2026-11-13T14:00:01.000Z","alterada":null,"visivel_em":null,"excluida_em":null,"excluida_por":null,"mensagem_referencia":null}}"#
                        ),
                    );
                    Some(if modo == Modo::Lento {
                        linha.com_atraso(Duration::from_millis(400))
                    } else {
                        linha
                    })
                }
                ("GET", "/api/mensagens") if r.parametro("conversa").as_deref() == Some("42") => {
                    let lista = mensagens.lock().unwrap_or_else(PoisonError::into_inner).clone();
                    Some(RespostaFalsa::json(200, &serde_json::Value::from(lista).to_string()))
                }
                ("POST", "/api/conversa/digitando") => Some(RespostaFalsa::json(200, "{}")),
                ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                _ => sincronizacao_vazia(r),
            }
        });
        Self { http, modo, mensagens }
    }

    fn modo(&self, modo: Modo) {
        *self.modo.lock().unwrap_or_else(PoisonError::into_inner) = modo;
    }

    /// Os textos que chegaram pelo `PUT /mensagem`, na ordem (os recusados também).
    fn enviados(&self) -> Vec<String> {
        self.http
            .recebidas_em("PUT", "/api/mensagem")
            .iter()
            .map(|r| {
                let corpo: serde_json::Value = serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("JSON");
                corpo["conteudos"][0]["conteudo"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned()
            })
            .collect()
    }

    /// Os corpos dos `POST /conversa/digitando` que chegaram, na ordem.
    fn avisos_de_digitando(&self) -> Vec<String> {
        self.http
            .recebidas_em("POST", "/api/conversa/digitando")
            .iter()
            .map(|r| r.corpo_texto().unwrap_or_default().to_owned())
            .collect()
    }

    /// Quantas mensagens o servidor guardou (a do Bruno e as aceitas).
    fn guardadas(&self) -> usize {
        self.mensagens.lock().unwrap_or_else(PoisonError::into_inner).len()
    }
}

/// Uma mensagem de texto da direta, no formato do `GET /mensagens`.
fn mensagem(id: i64, remetente_id: i64, nome: &str, texto: &str) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "remetente_id": remetente_id,
        "remetente": nome,
        "conversa_id": DIRETA,
        "inserida": "2026-11-13T14:00:01.000Z",
        "recebida": true,
        "visualizada": true,
        "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": texto}],
    })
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

/// O app com a janela principal e o chat da direta aberto, com a mensagem do Bruno à mostra.
fn abrir_o_chat(nucleo: &Nucleo) -> (aylis::Application, ComponentId, FrmChatComponents) {
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(esperar(ui, |ui| quantas(ui, &c) == 1), "a mensagem do Bruno");
    (app, principal, c)
}

fn quantas(ui: &Ui, c: &FrmChatComponents) -> usize {
    usize::try_from(c.lstMensagens.item_count(ui)).unwrap_or(0)
}

/// A bolha minha à mostra na linha do item `i`, com o texto dela (sem os escapes do Markdown).
fn minha(ui: &Ui, c: &FrmChatComponents, i: usize) -> Option<String> {
    let lista = c.lstMensagens.id;
    let bolha = Panel {
        id: VirtualList::part(ui, lista, i, c.pnlBolhaPropria.id)?,
    };
    let texto = Markdown {
        id: VirtualList::part(ui, lista, i, c.mdTextoPropria.id)?,
    };
    bolha.visible(ui).then(|| sem_escapes(&texto.text(ui)))
}

/// O texto do Markdown da bolha como foi escrito: a barra tira o escape da pontuação e, antes
/// da quebra, é a quebra de linha.
fn sem_escapes(markdown: &str) -> String {
    let mut saida = String::new();
    let mut letras = markdown.chars();
    while let Some(c) = letras.next() {
        match c {
            '\\' => saida.extend(letras.next()),
            c => saida.push(c),
        }
    }
    saida
}

/// Os ids da direta no banco, na ordem do chat.
fn ids_no_banco(rt: &tokio::runtime::Runtime, nucleo: &Nucleo) -> Vec<i64> {
    rt.block_on(async {
        let observacao = nucleo.mensagens().expect("com banco").observar(DIRETA);
        let mut lista = observacao.assinar();
        let atual = tokio::time::timeout(PRAZO, lista.wait_for(Option::is_some))
            .await
            .expect("a lista do banco")
            .expect("a observação");
        atual
            .as_ref()
            .map(|l| l.iter().map(|m| m.id).collect())
            .unwrap_or_default()
    })
}

/// A linha "Não enviada" da linha do item `i` está à mostra.
fn falhou(ui: &Ui, c: &FrmChatComponents, i: usize) -> bool {
    VirtualList::part(ui, c.lstMensagens.id, i, c.lytFalhaPropria.id).is_some_and(|id| Layout { id }.visible(ui))
}

/// O que a linha do item `i` mostra dela (a parte que veio do modelo `modelo`).
fn parte(ui: &Ui, c: &FrmChatComponents, i: usize, modelo: ComponentId) -> ComponentId {
    VirtualList::part(ui, c.lstMensagens.id, i, modelo).expect("a parte da linha")
}

fn lugar(ui: &Ui, id: ComponentId) -> RectF {
    ui.absolute_rect(id).expect("o controle tem lugar")
}

/// O clique (descer e subir) em `p`, como a pessoa faria.
fn clicar_em(ui: &mut Ui, form: ComponentId, p: PointF) {
    let evento = PointerEvent {
        position: p,
        click_count: 1,
        ..Default::default()
    };
    ui.pointer_down(form, evento);
    ui.pointer_up(form, evento);
    ui.process_posted();
}

/// O clique no meio do controle.
fn clicar(ui: &mut Ui, form: ComponentId, id: ComponentId) {
    let r = lugar(ui, id);
    clicar_em(ui, form, PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0));
}

fn tecla(ui: &mut Ui, form: ComponentId, key: Key, shift: bool) {
    ui.key_down(
        form,
        KeyEvent {
            key,
            modifiers: Modifiers {
                shift,
                ..Modifiers::default()
            },
            ..KeyEvent::default()
        },
    );
    ui.process_posted();
}

/// Digita no campo (que fica com o foco).
fn digitar(ui: &mut Ui, form: ComponentId, c: &FrmChatComponents, texto: &str) {
    ui.set_focus(c.memMensagem.id);
    ui.text_input(form, texto);
    ui.process_posted();
}

#[test]
fn o_enter_envia_a_minha_aparece_antes_da_resposta_e_fica_a_real_uma_vez() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(Modo::Lento));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let (mut app, principal, c) = abrir_o_chat(&nucleo);
    let ui = &mut app.ui;

    // O campo vazio: sem o botão; só espaços, também sem ele, e o Enter não manda nada.
    assert!(!c.btnEnviar.visible(ui), "o botão só com texto");
    digitar(ui, principal, &c, "   ");
    assert!(esperar(ui, |ui| !c.btnEnviar.visible(ui)), "só espaços: sem o botão");
    tecla(ui, principal, Key::Enter, false);
    assert_eq!(
        c.memMensagem.text(ui),
        "   ",
        "só espaços não vai, e o campo fica como está"
    );

    // O Shift+Enter quebra a linha (o campo cresce, e a lista encolhe em cima dele); o Enter manda
    // as duas linhas, e o campo fica vazio, com uma linha de novo.
    c.memMensagem.set_text(ui, "");
    let uma_linha = lugar(ui, c.memMensagem.id).height;
    digitar(ui, principal, &c, "Oi, Bruno!");
    assert!(esperar(ui, |ui| c.btnEnviar.visible(ui)), "com texto, o botão aparece");
    tecla(ui, principal, Key::Enter, true);
    digitar(ui, principal, &c, "Tudo bem?");
    assert!(
        esperar(ui, |ui| lugar(ui, c.memMensagem.id).height > uma_linha + 10.0),
        "duas linhas: o campo cresce"
    );
    let (lista, campo) = (lugar(ui, c.lstMensagens.id), lugar(ui, c.pnlCampo.id));
    assert!(
        lista.y + lista.height <= campo.y + 0.5,
        "a lista acima do campo: {lista:?} {campo:?}"
    );
    tecla(ui, principal, Key::Enter, false);
    assert_eq!(c.memMensagem.text(ui), "", "o campo fica vazio");
    assert!(!c.btnEnviar.visible(ui), "e o botão some");
    assert!(
        esperar(ui, |ui| (lugar(ui, c.memMensagem.id).height - uma_linha).abs() < 0.5),
        "uma linha de novo"
    );

    // A minha aparece no fim antes da resposta (a lenta) e, depois, fica a real: uma só.
    assert!(
        esperar(ui, |ui| quantas(ui, &c) == 2
            && minha(ui, &c, 1).as_deref() == Some("Oi, Bruno!\nTudo bem?")),
        "a minha no fim: {:?}",
        minha(ui, &c, 1)
    );
    assert_eq!(
        ids_no_banco(&rt, &nucleo),
        [1, -1],
        "a otimista, antes da resposta lenta"
    );
    assert!(!falhou(ui, &c, 1), "saindo não é \"Não enviada\"");
    // A resposta: a real no lugar da otimista, de uma vez (a lista nunca tem as duas).
    let inicio = Instant::now();
    while ids_no_banco(&rt, &nucleo) != [1, PRIMEIRO_ID] {
        assert!(inicio.elapsed() < PRAZO, "a real no lugar da otimista");
        assert!(
            esperar(ui, |ui| quantas(ui, &c) == 2),
            "a otimista e a real nunca juntas"
        );
    }
    assert!(esperar(ui, |ui| minha(ui, &c, 1).as_deref() == Some("Oi, Bruno!\nTudo bem?")));
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(
        servidor.enviados(),
        ["Oi, Bruno!\nTudo bem?"],
        "um PUT só, com a quebra"
    );
    assert_eq!(servidor.guardadas(), 2);
    assert!(!falhou(ui, &c, 1), "a que foi não tem o \"Não enviada\"");
}

#[test]
fn o_botao_manda_e_o_clique_ao_lado_dele_chega_ao_campo() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(Modo::Aceitar));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let (mut app, principal, c) = abrir_o_chat(&nucleo);
    let ui = &mut app.ui;

    // O clique no campo (à esquerda do botão, embaixo da camada dele) põe o foco no campo.
    ui.set_focus(c.lstMensagens.id);
    let campo = lugar(ui, c.memMensagem.id);
    clicar_em(ui, principal, PointF::new(campo.x + 40.0, campo.y + campo.height / 2.0));
    assert_eq!(
        ui.focused(principal),
        Some(c.memMensagem.id),
        "o clique chegou ao campo"
    );
    ui.text_input(principal, "pelo botão");
    assert!(esperar(ui, |ui| c.btnEnviar.visible(ui)), "o botão aparece");
    // O botão fica dentro do campo, no canto de baixo, à direita.
    let botao = lugar(ui, c.btnEnviar.id);
    assert!(
        botao.x > campo.x + campo.width - 44.0 && botao.x + botao.width <= campo.x + campo.width,
        "à direita do campo: {botao:?} em {campo:?}"
    );
    assert!(
        botao.y + botao.height <= campo.y + campo.height && botao.y >= campo.y,
        "dentro do campo: {botao:?} em {campo:?}"
    );
    clicar(ui, principal, c.btnEnviar.id);
    assert_eq!(c.memMensagem.text(ui), "", "o campo fica vazio");
    assert!(
        esperar(ui, |ui| quantas(ui, &c) == 2
            && minha(ui, &c, 1).as_deref() == Some("pelo botão")),
        "a minha no fim"
    );
    assert!(esperar(ui, |_| servidor.guardadas() == 2), "o servidor guardou");
    assert_eq!(servidor.enviados(), ["pelo botão"]);

    // Dois Enter antes de a tela voltar (o campo ainda com o texto): vai uma vez.
    ui.set_focus(c.memMensagem.id);
    ui.text_input(principal, "uma vez");
    let enter = KeyEvent {
        key: Key::Enter,
        ..KeyEvent::default()
    };
    ui.key_down(principal, enter);
    ui.key_down(principal, enter);
    ui.process_posted();
    assert!(esperar(ui, |_| servidor.guardadas() == 3), "o servidor guardou");
    std::thread::sleep(Duration::from_millis(300));
    assert!(esperar(ui, |ui| quantas(ui, &c) == 3), "uma bolha a mais");
    assert_eq!(servidor.enviados(), ["pelo botão", "uma vez"], "um PUT só");
}

#[test]
fn a_recusada_mostra_o_motivo_e_a_bolha_oferece_reenviar_e_apagar() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(Modo::Recusar));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let (mut app, principal, c) = abrir_o_chat(&nucleo);
    let ui = &mut app.ui;

    digitar(ui, principal, &c, "não vai");
    tecla(ui, principal, Key::Enter, false);
    // O motivo do servidor acima do campo, e a minha com "Não enviada", "Reenviar" e "Apagar".
    assert!(
        esperar(ui, |ui| c.bnrErroCampo.visible(ui)
            && quantas(ui, &c) == 2
            && falhou(ui, &c, 1)),
        "a recusa na tela"
    );
    assert_eq!(c.bnrErroCampo.title(ui), MOTIVO);
    assert_eq!(minha(ui, &c, 1).as_deref(), Some("não vai"));
    assert_eq!(servidor.enviados().len(), 1, "o 403 não repete sozinho");
    // A linha cresce com o "Não enviada": os botões ficam embaixo da bolha, à direita.
    let bolha = lugar(ui, parte(ui, &c, 1, c.pnlBolhaPropria.id));
    let reenviar = parte(ui, &c, 1, c.btnReenviarPropria.id);
    let apagar = parte(ui, &c, 1, c.btnApagarPropria.id);
    assert!(lugar(ui, reenviar).y >= bolha.y + bolha.height, "embaixo da bolha");
    assert!(
        lugar(ui, apagar).x > lugar(ui, reenviar).x,
        "o \"Apagar\" depois do \"Reenviar\""
    );

    // "Reenviar": vai de novo. O servidor aceita agora, e a minha fica sem o "Não enviada".
    servidor.modo(Modo::Aceitar);
    clicar(ui, principal, reenviar);
    assert!(esperar(ui, |_| servidor.guardadas() == 2), "o servidor guardou");
    assert!(
        esperar(ui, |ui| quantas(ui, &c) == 2 && !falhou(ui, &c, 1)),
        "a que foi"
    );
    assert_eq!(servidor.enviados(), ["não vai", "não vai"]);

    // Outra recusada; o "Apagar" tira a mensagem (sem mandar nada).
    servidor.modo(Modo::Recusar);
    digitar(ui, principal, &c, "esta sai");
    tecla(ui, principal, Key::Enter, false);
    assert!(!c.bnrErroCampo.visible(ui), "enviar tira a faixa de antes");
    assert!(
        esperar(ui, |ui| quantas(ui, &c) == 3 && falhou(ui, &c, 2)),
        "a outra recusada"
    );
    let apagar = parte(ui, &c, 2, c.btnApagarPropria.id);
    clicar(ui, principal, apagar);
    assert!(esperar(ui, |ui| quantas(ui, &c) == 2), "a apagada saiu da lista");
    assert_eq!(servidor.enviados().len(), 3, "o \"Apagar\" não manda nada");
}

#[test]
fn enviar_com_a_lista_mais_acima_vai_ate_a_minha() {
    let rt = runtime();
    let antigas: Vec<serde_json::Value> = (1..=40)
        .map(|n| mensagem(n, 8, "Bruno", &format!("Mensagem {n} do Bruno")))
        .collect();
    let servidor = rt.block_on(Servidor::com(Modo::Aceitar, antigas));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, &nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    let lista = c.lstMensagens.id;
    assert!(
        esperar(ui, |ui| quantas(ui, &c) == 40
            && VirtualList::visible(ui, lista).contains(&39)),
        "as 40, no fim"
    );

    // A pessoa sobe até o começo; a última sai da tela.
    VirtualList::scroll_to_item(ui, lista, 0, ScrollAlign::Start, 0.0);
    assert!(
        esperar(ui, |ui| !VirtualList::visible(ui, lista).contains(&39)),
        "no começo"
    );
    digitar(ui, principal, &c, "de volta ao fim");
    tecla(ui, principal, Key::Enter, false);
    // A minha entra no fim, e a lista vai até ela.
    assert!(
        esperar(ui, |ui| quantas(ui, &c) == 41
            && VirtualList::visible(ui, lista).contains(&40)
            && minha(ui, &c, 40).as_deref() == Some("de volta ao fim")),
        "a lista foi até a minha: {:?}",
        VirtualList::visible(ui, lista)
    );
}

#[test]
fn digitar_avisa_os_outros_no_maximo_a_cada_dois_segundos_e_meio() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(Modo::Aceitar));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let (mut app, principal, c) = abrir_o_chat(&nucleo);
    let ui = &mut app.ui;
    let quantos = |s: &Servidor| s.avisos_de_digitando().len();

    // Só espaços e o campo que esvazia não avisam.
    digitar(ui, principal, &c, "   ");
    c.memMensagem.set_text(ui, "");
    ui.process_posted();
    std::thread::sleep(Duration::from_millis(400));
    assert_eq!(quantos(&servidor), 0, "sem texto, sem aviso");

    // Três teclas seguidas: um aviso na hora; o resto espera a janela de 2,5 s.
    for letra in ["O", "i", ","] {
        digitar(ui, principal, &c, letra);
    }
    assert_eq!(c.memMensagem.text(ui), "Oi,");
    assert!(esperar(ui, |_| quantos(&servidor) == 1), "o primeiro aviso, na hora");
    let primeiro = Instant::now();
    std::thread::sleep(Duration::from_millis(400));
    assert_eq!(quantos(&servidor), 1, "o resto espera a janela");
    // O último não se perde: sai quando a janela fecha.
    assert!(esperar(ui, |_| quantos(&servidor) == 2), "o adiado sai");
    assert!(
        primeiro.elapsed() >= Duration::from_millis(2000),
        "o segundo só depois da janela: {:?}",
        primeiro.elapsed()
    );
    let segundo = Instant::now();

    // A mensagem vai; a próxima tecla avisa na hora, sem esperar a janela aberta pelo segundo.
    tecla(ui, principal, Key::Enter, false);
    assert!(esperar(ui, |_| servidor.enviados() == ["Oi,"]), "a mensagem foi");
    assert_eq!(quantos(&servidor), 2, "o campo limpo pelo envio não avisa");
    digitar(ui, principal, &c, "e");
    assert!(esperar(ui, |_| quantos(&servidor) == 3), "o aviso depois do envio");
    assert!(
        segundo.elapsed() < Duration::from_millis(2000),
        "sem esperar a janela: {:?}",
        segundo.elapsed()
    );
    assert!(
        servidor
            .avisos_de_digitando()
            .iter()
            .all(|corpo| corpo == r#"{"id":42}"#),
        "o id da conversa: {:?}",
        servidor.avisos_de_digitando()
    );
}

/// A pasta das fotos: `CONVERSA_FOTOS` ou `target/fotos` na raiz do *workspace*.
fn pasta_das_fotos() -> std::path::PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// A foto do envio, desenhada pelo renderizador da janela, fora da tela, com os servidores falsos
/// (para a comparação visual, 👤): a minha que foi (✓), a recusada com o motivo acima do campo, o
/// ícone de erro e o "Não enviada", a que ainda sai (o relógio) e o campo com um texto. Não roda
/// com os outros testes:
/// `cargo test -p conversa --test envio_no_chat fotos -- --ignored`.
#[test]
#[ignore = "gera a foto em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_do_envio() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(Modo::Aceitar));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    let principal = h.ui.find_path("frmPrincipal").expect("form principal");
    chat::abrir(&mut h.ui, &nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(&h.ui).map(|(c, _)| c).expect("o chat aberto");
    let ui = &mut h.ui;
    assert!(esperar(ui, |ui| quantas(ui, &c) == 1), "a mensagem do Bruno");

    digitar(ui, principal, &c, "Combinado, até amanhã!");
    tecla(ui, principal, Key::Enter, false);
    assert!(esperar(ui, |_| servidor.guardadas() == 2), "a primeira foi");
    servidor.modo(Modo::Recusar);
    digitar(ui, principal, &c, "Esta o servidor recusa.");
    tecla(ui, principal, Key::Enter, false);
    assert!(
        esperar(ui, |ui| quantas(ui, &c) == 3
            && falhou(ui, &c, 2)
            && c.bnrErroCampo.visible(ui)),
        "a recusada"
    );
    // A que ainda sai, com o relógio (3.11).
    servidor.modo(Modo::Parado);
    digitar(ui, principal, &c, "Esta ainda está saindo.");
    tecla(ui, principal, Key::Enter, false);
    assert!(esperar(ui, |ui| quantas(ui, &c) == 4), "a que ainda sai");
    digitar(
        ui,
        principal,
        &c,
        "Uma resposta ainda no campo, comprida o bastante para quebrar a linha dentro dele.",
    );
    assert!(esperar(ui, |ui| c.btnEnviar.visible(ui)), "o botão");
    for _ in 0..20 {
        h.ui.process_posted();
        h.settle();
        std::thread::sleep(Duration::from_millis(5));
    }
    let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
    let pasta = pasta_das_fotos();
    std::fs::create_dir_all(&pasta).expect("a pasta das fotos");
    std::fs::write(pasta.join("chat-envio.png"), png).expect("a foto gravada");
}
