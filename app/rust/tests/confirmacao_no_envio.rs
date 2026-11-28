//! Testes da 7.19 e da 7.26 (`TODO.md`, FC-521, FC-525, ENV-24, ENV-27; W `MessageInput.vue`, o
//! `data-confirmacao-pendente`, `ConfirmacaoLeituraModal.vue` e `MessageList.pedirConfirmacao`):
//! o pedido de confirmação de leitura no envio e o "Quem precisa confirmar", no chat sem janela de
//! verdade, com o banco em memória e o servidor e o socket falsos (nada sai da máquina).
//!
//! - na direta, "+" › "Confirmar leitura" abre a faixa "A mensagem vai pedir confirmação de
//!   leitura" (sem o "Escolher"), e a próxima mensagem vai com `pede_confirmacao: true`, sem a
//!   lista; a faixa sai e a seguinte vai comum;
//! - o × "Não pedir confirmação" desfaz;
//! - no grupo, o "+" abre antes o "Quem precisa confirmar": os outros membros sem o bot, todos
//!   marcados, "Todos (2)" e o "Pronto"; desmarcar um dá a faixa "de 1 pessoa", e a mensagem vai
//!   com o `confirmacao_usuarios` só com o marcado; com todos (e o bot no grupo), a lista dos
//!   outros sem o bot;
//! - o "Cancelar" da janela não abre a faixa;
//! - no grupo, o "Pedir confirmação de leitura" do menu da minha mensagem abre a mesma janela, com
//!   o "Pedir confirmação", e o `POST /mensagem/pedir-confirmacao` leva os escolhidos.

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::controls::{Popover, VirtualList};
use aylis::core::{ComponentId, EventArgs, Key, KeyEvent, Modifiers, PointF, PointerButton, PointerEvent, Ui};
use conversa::generated::{FrmChatComponents, FrmQuemPrecisaConfirmarComponents};
use conversa::telas::chat::ligacao as chat;
use conversa::telas::chat::{confirmacao, quem_precisa_confirmar};
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};
use time::OffsetDateTime;

const PRAZO: Duration = Duration::from_secs(10);
/// O tempo em que nada deve sair (a tela já teve as voltas dela).
const QUIETO: Duration = Duration::from_millis(300);
const SENHA: &str = "senha-do-teste-da-confirmacao-no-envio";
/// A direta com o Bruno e o grupo "Projeto", da *fixture* da lista.
const DIRETA: i64 = 42;
const GRUPO: i64 = 44;
/// A Ana, a conta da sessão; o Bruno e a Carla, no grupo, com o bot.
const EU: i64 = 7;
const BRUNO: i64 = 8;
const CARLA: i64 = 9;
const BOT: i64 = 50;
/// A minha mensagem recente no grupo (o "Pedir confirmação de leitura" do menu).
const MINHA_NO_GRUPO: i64 = 102;
/// O primeiro id que o servidor dá às que chegam.
const PRIMEIRO_ID: i64 = 300;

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

/// Uma mensagem de texto, vista, no formato do `GET /mensagens`.
fn mensagem(
    id: i64,
    conversa_id: i64,
    remetente_id: i64,
    nome: &str,
    texto: &str,
    inserida: &str,
) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "remetente_id": remetente_id,
        "remetente": nome,
        "conversa_id": conversa_id,
        "inserida": inserida,
        "recebida": true,
        "visualizada": true,
        "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": texto}],
    })
}

/// A `confirmacao` que o servidor devolve ao pedido de depois do envio: os escolhidos, ninguém
/// confirmou.
fn confirmacao_de(usuarios: &[i64]) -> serde_json::Value {
    let destinatarios: Vec<serde_json::Value> = usuarios
        .iter()
        .map(|&id| serde_json::json!({"usuario_id": id, "nome": if id == BRUNO { "Bruno Lima" } else { "Carla Dias" }}))
        .collect();
    serde_json::json!({
        "total": usuarios.len(),
        "confirmou": false,
        "pode_confirmar": false,
        "destinatarios": destinatarios,
        "usuarios": [],
    })
}

/// O servidor falso: a lista da *fixture*, os contatos (o bot marcado), os membros do grupo, as
/// mensagens das duas conversas, o `PUT /mensagem` (que grava) e o pedido de depois do envio.
struct Servidor {
    http: ServidorHttpFalso,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let recente = iso(OffsetDateTime::now_utc() - time::Duration::hours(1));
        let fluxo = Arc::new(Mutex::new(vec![
            mensagem(
                100,
                GRUPO,
                BRUNO,
                "Bruno",
                "Bom dia, pessoal",
                "2026-11-20T10:00:00.000Z",
            ),
            mensagem(101, DIRETA, BRUNO, "Bruno", "Oi, Ana", "2026-11-20T10:01:00.000Z"),
            mensagem(MINHA_NO_GRUPO, GRUPO, EU, "Ana", "Chego às nove.", &recente),
        ]));
        let contatos = format!(
            r#"[
            {{"id":{EU},"nome":"Ana Souza","login":"ana.souza"}},
            {{"id":{BRUNO},"nome":"Bruno Lima","login":"bruno"}},
            {{"id":{CARLA},"nome":"Carla Dias","login":"carla"}},
            {{"id":{BOT},"nome":"Assistente","login":"assistente","bot":true}}
        ]"#
        );
        let membros = serde_json::json!([
            {"id": 300 + EU, "usuario_id": EU, "nome": "Ana Souza", "avatar_url": null},
            {"id": 300 + BRUNO, "usuario_id": BRUNO, "nome": "Bruno Lima", "avatar_url": null},
            {"id": 300 + CARLA, "usuario_id": CARLA, "nome": "Carla Dias", "avatar_url": null},
            {"id": 300 + BOT, "usuario_id": BOT, "nome": "Assistente", "avatar_url": null},
        ])
        .to_string();
        http.despachar({
            let fluxo = Arc::clone(&fluxo);
            move |r| {
                let mut fluxo = fluxo.lock().unwrap_or_else(PoisonError::into_inner);
                match (r.metodo.as_str(), r.caminho()) {
                    ("PUT", "/api/mensagem") => {
                        let corpo: serde_json::Value =
                            serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("o corpo é JSON");
                        let conversa = corpo["conversa_id"].as_i64().expect("a conversa");
                        let texto = corpo["conteudos"][0]["conteudo"].as_str().unwrap_or_default().to_owned();
                        let id = PRIMEIRO_ID + fluxo.len() as i64;
                        let inserida = iso(OffsetDateTime::now_utc());
                        fluxo.push(mensagem(id, conversa, EU, "Ana", &texto, &inserida));
                        Some(RespostaFalsa::json(
                            200,
                            &format!(
                                r#"{{"id":{id},"usuario_id":{EU},"conversa_id":{conversa},"inserida":"{inserida}","alterada":null,"visivel_em":null,"excluida_em":null,"excluida_por":null,"mensagem_referencia":null}}"#
                            ),
                        ))
                    }
                    ("POST", "/api/mensagem/pedir-confirmacao") => {
                        let corpo: serde_json::Value =
                            serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("o corpo é JSON");
                        let usuarios: Vec<i64> = corpo["usuarios"]
                            .as_array()
                            .map(|l| l.iter().filter_map(serde_json::Value::as_i64).collect())
                            .unwrap_or_else(|| vec![BRUNO, CARLA]);
                        let confirmacao = confirmacao_de(&usuarios);
                        if let Some(m) = fluxo.iter_mut().find(|m| m["id"] == MINHA_NO_GRUPO) {
                            m["confirmacao"] = confirmacao.clone();
                        }
                        Some(RespostaFalsa::json(200, &confirmacao.to_string()))
                    }
                    ("GET", "/api/mensagens") => {
                        let conversa = r.parametro("conversa").and_then(|v| v.parse::<i64>().ok());
                        let referencia = r.parametro("mensagemreferencia").and_then(|v| v.parse::<i64>().ok());
                        let lista: Vec<serde_json::Value> = fluxo
                            .iter()
                            .filter(|m| Some(m["conversa_id"].as_i64().unwrap_or_default()) == conversa)
                            .filter(|m| match referencia {
                                Some(id) if id > 0 => m["id"] == id,
                                _ => true,
                            })
                            .cloned()
                            .collect();
                        Some(RespostaFalsa::json(200, &serde_json::Value::from(lista).to_string()))
                    }
                    ("GET", "/api/conversa/usuarios") if r.parametro("conversa").as_deref() == Some("44") => {
                        Some(RespostaFalsa::json(200, &membros))
                    }
                    ("POST", "/api/conversa/digitando") => Some(RespostaFalsa::json(200, "{}")),
                    ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                    ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                    ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, &contatos)),
                    _ => sincronizacao_vazia(r),
                }
            }
        });
        Self { http }
    }

    /// Os corpos dos `PUT /mensagem` que chegaram, na ordem.
    fn enviados(&self) -> Vec<serde_json::Value> {
        self.corpos("PUT", "/api/mensagem")
    }

    fn corpos(&self, metodo: &str, caminho: &str) -> Vec<serde_json::Value> {
        self.http
            .recebidas_em(metodo, caminho)
            .iter()
            .map(|r| serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("JSON"))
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
    while !nucleo.conversas().atuais().iter().any(|c| c.id == GRUPO) {
        assert!(inicio.elapsed() < PRAZO, "o grupo na lista");
        std::thread::sleep(Duration::from_millis(5));
    }
    // Os contatos (com o bot marcado) chegaram.
    while !nucleo
        .contatos()
        .is_some_and(|c| c.outros().iter().any(|o| o.id == BOT && o.bot))
    {
        assert!(inicio.elapsed() < PRAZO, "os contatos com o bot");
        std::thread::sleep(Duration::from_millis(5));
    }
    nucleo
}

/// O que o teste guarda (o runtime e o socket vivem com ele).
struct Cenario {
    _rt: tokio::runtime::Runtime,
    _pasta: tempfile::TempDir,
    _socket: Arc<SocketFalso>,
    servidor: Servidor,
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
        _pasta: pasta,
        _socket: socket,
        servidor,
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

/// As voltas da tela por [`QUIETO`]: o que tinha de sair, saiu.
fn sossegar(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < QUIETO {
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A janela principal e o chat da `conversa` abertos, com as `quantas` mensagens dela à mostra
/// (no grupo, também os membros no cabeçalho).
fn abrir_o_chat(ui: &mut Ui, nucleo: &Nucleo, conversa: i64, quantas: i64) -> (ComponentId, FrmChatComponents) {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, nucleo, conversa).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(
        esperar(ui, |ui| c.lstMensagens.item_count(ui) == quantas),
        "as mensagens da conversa"
    );
    if conversa == GRUPO {
        assert!(
            esperar(ui, |ui| c.lblSubtitulo.text(ui).contains("Carla")),
            "os membros do grupo: {:?}",
            c.lblSubtitulo.text(ui)
        );
    }
    sossegar(ui);
    (principal, c)
}

fn clicar(ui: &mut Ui, id: ComponentId) {
    assert!(ui.click(id), "o clique chegou");
    ui.process_posted();
    ui.update_layout();
}

/// "+" › "Confirmar leitura": o menu abre com o item, e o item dispara (o menu fecha).
fn confirmar_leitura_pelo_mais(ui: &mut Ui, principal: ComponentId, c: &FrmChatComponents) {
    clicar(ui, c.btnAnexar.id);
    let camadas: Vec<ComponentId> = ui
        .children(principal)
        .iter()
        .copied()
        .filter(|&filho| ui.class_name(filho) == Some("MenuOverlay"))
        .collect();
    assert!(!camadas.is_empty(), "o menu do \"+\"");
    assert!(c.mniConfirmarLeitura.visible(ui), "o \"Confirmar leitura\" no menu");
    assert_eq!(c.mniConfirmarLeitura.text(ui), "Confirmar leitura");
    for camada in camadas {
        ui.free(camada);
    }
    ui.fire(c.mniConfirmarLeitura.id, "on_click", &EventArgs::None);
    ui.process_posted();
}

/// Digita no campo (que fica com o foco) e manda com o Enter.
fn mandar(ui: &mut Ui, principal: ComponentId, c: &FrmChatComponents, texto: &str) {
    ui.set_focus(c.memMensagem.id);
    ui.text_input(principal, texto);
    ui.process_posted();
    ui.key_down(
        principal,
        KeyEvent {
            key: Key::Enter,
            modifiers: Modifiers::default(),
            ..KeyEvent::default()
        },
    );
    ui.process_posted();
}

/// A janela "Quem precisa confirmar" aberta.
fn janela(ui: &mut Ui) -> FrmQuemPrecisaConfirmarComponents {
    assert!(
        esperar(ui, |ui| quem_precisa_confirmar::aberta(ui).is_some()),
        "o \"Quem precisa confirmar\" abre"
    );
    let j = quem_precisa_confirmar::aberta(ui).expect("a janela");
    // As linhas preenchidas (o `refresh` vai depois do abrir).
    assert!(esperar(ui, |ui| linhas(ui, &j).len()
        == j.lstQuemConfirma.item_count(ui) as usize));
    j
}

/// As linhas à mostra na janela: (o nome, a caixa marcada).
fn linhas(ui: &Ui, j: &FrmQuemPrecisaConfirmarComponents) -> Vec<(String, bool)> {
    (0..usize::try_from(j.lstQuemConfirma.item_count(ui)).unwrap_or_default())
        .filter_map(|i| {
            let linha = VirtualList::item(ui, j.lstQuemConfirma.id, i)?;
            let nome = conversa::generated::Label {
                id: ui.find_in(linha, "lblNomeQuemConfirma")?,
            }
            .text(ui);
            let caixa = conversa::generated::CheckBox {
                id: ui.find_in(linha, "chkQuemConfirma")?,
            }
            .checked(ui);
            (!nome.is_empty()).then_some((nome, caixa))
        })
        .collect()
}

/// O clique na linha `indice` da janela: marca ou desmarca.
fn alternar_linha(ui: &mut Ui, j: &FrmQuemPrecisaConfirmarComponents, indice: usize) {
    let linha = VirtualList::item(ui, j.lstQuemConfirma.id, indice).expect("a linha");
    let painel = ui.find_in(linha, "pnlQuemConfirma").expect("o painel da linha");
    clicar(ui, painel);
    sossegar(ui);
}

#[test]
fn na_direta_o_mais_marca_a_proxima_e_o_x_desfaz() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario.nucleo, DIRETA, 1);
    assert!(!confirmacao::faixa_a_mostra(ui, &c));

    confirmar_leitura_pelo_mais(ui, principal, &c);
    assert!(esperar(ui, |ui| confirmacao::faixa_a_mostra(ui, &c)), "a faixa");
    assert!(quem_precisa_confirmar::aberta(ui).is_none(), "na direta, sem a janela");
    assert_eq!(c.lblConfirmando.text(ui), "A mensagem vai pedir confirmação de leitura");
    assert!(!c.btnEscolherConfirmacao.visible(ui), "na direta, sem o \"Escolher\"");
    assert_eq!(c.btnNaoConfirmar.hint(ui), "Não pedir confirmação");
    let campo = ui.absolute_rect(c.memMensagem.id).expect("o campo");
    let faixa = ui.absolute_rect(c.pnlConfirmando.id).expect("a faixa");
    assert!(faixa.y + faixa.height <= campo.y + 0.5, "a faixa acima do campo");

    // A próxima pede, sem a lista; a faixa sai.
    mandar(ui, principal, &c, "Leia, por favor");
    assert!(esperar(ui, |ui| !confirmacao::faixa_a_mostra(ui, &c)), "a faixa sai");
    assert!(esperar(ui, |_| cenario.servidor.enviados().len() == 1), "o PUT");
    let enviada = &cenario.servidor.enviados()[0];
    assert_eq!(enviada["pede_confirmacao"], true, "{enviada}");
    assert!(
        enviada.get("confirmacao_usuarios").is_none(),
        "na direta, sem a lista: {enviada}"
    );

    // A seguinte vai comum.
    mandar(ui, principal, &c, "Depois");
    assert!(esperar(ui, |_| cenario.servidor.enviados().len() == 2), "o PUT");
    assert!(cenario.servidor.enviados()[1].get("pede_confirmacao").is_none());

    // O × desfaz: a próxima vai sem o pedido, e o foco volta ao campo.
    confirmar_leitura_pelo_mais(ui, principal, &c);
    assert!(esperar(ui, |ui| confirmacao::faixa_a_mostra(ui, &c)), "a faixa");
    clicar(ui, c.btnNaoConfirmar.id);
    assert!(
        esperar(ui, |ui| !confirmacao::faixa_a_mostra(ui, &c)),
        "o × tira a faixa"
    );
    assert_eq!(ui.focused(principal), Some(c.memMensagem.id), "o foco volta ao campo");
    mandar(ui, principal, &c, "Sem pedido");
    assert!(esperar(ui, |_| cenario.servidor.enviados().len() == 3), "o PUT");
    assert!(cenario.servidor.enviados()[2].get("pede_confirmacao").is_none());
}

#[test]
fn no_grupo_a_janela_vem_sem_o_bot_com_todos_e_a_escolha_vai_na_lista() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario.nucleo, GRUPO, 2);

    confirmar_leitura_pelo_mais(ui, principal, &c);
    let j = janela(ui);
    assert!(!confirmacao::faixa_a_mostra(ui, &c), "a faixa só depois do \"Pronto\"");
    assert_eq!(j.lblTituloConfirmacao.text(ui), "Quem precisa confirmar");
    assert_eq!(j.edtFiltroConfirmacao.placeholder(ui), "Filtrar por nome");
    assert_eq!(j.btnConfirmarEscolha.text(ui), "Pronto");
    // Sem mim e sem o bot, pelo nome, todos marcados.
    assert_eq!(j.lblTodos.text(ui), "Todos (2)");
    assert!(j.chkTodos.checked(ui));
    assert_eq!(
        linhas(ui, &j),
        [("Bruno Lima".to_owned(), true), ("Carla Dias".to_owned(), true)]
    );

    // O filtro esconde sem desmarcar; sem ninguém, o aviso do web.
    ui.set_focus(j.edtFiltroConfirmacao.id);
    let raiz = ui.root_of(j.edtFiltroConfirmacao.id);
    ui.text_input(raiz, "zé");
    sossegar(ui);
    assert!(j.lblAvisoConfirmacao.visible(ui));
    assert_eq!(j.lblAvisoConfirmacao.text(ui), "Ninguém com “zé”");
    j.edtFiltroConfirmacao.set_text(ui, "");
    ui.fire(j.edtFiltroConfirmacao.id, "on_change", &EventArgs::None);
    sossegar(ui);
    assert_eq!(linhas(ui, &j).len(), 2);

    // Desmarca a Carla: "Todos" desmarcado, e o "Pronto" dá a faixa "de 1 pessoa".
    alternar_linha(ui, &j, 1);
    assert_eq!(
        linhas(ui, &j),
        [("Bruno Lima".to_owned(), true), ("Carla Dias".to_owned(), false)]
    );
    assert!(!j.chkTodos.checked(ui));
    clicar(ui, j.btnConfirmarEscolha.id);
    assert!(
        esperar(ui, |ui| quem_precisa_confirmar::aberta(ui).is_none()),
        "a janela fecha"
    );
    assert!(esperar(ui, |ui| confirmacao::faixa_a_mostra(ui, &c)), "a faixa");
    assert_eq!(
        c.lblConfirmando.text(ui),
        "A mensagem vai pedir confirmação de leitura de 1 pessoa"
    );
    assert!(c.btnEscolherConfirmacao.visible(ui), "no grupo, o \"Escolher\"");

    mandar(ui, principal, &c, "Bruno, leia");
    assert!(esperar(ui, |_| cenario.servidor.enviados().len() == 1), "o PUT");
    let enviada = &cenario.servidor.enviados()[0];
    assert_eq!(enviada["pede_confirmacao"], true, "{enviada}");
    assert_eq!(enviada["confirmacao_usuarios"], serde_json::json!([BRUNO]), "{enviada}");
    assert!(esperar(ui, |ui| !confirmacao::faixa_a_mostra(ui, &c)), "a faixa sai");

    // Com todos (e o bot no grupo): a lista dos outros, sem o bot.
    confirmar_leitura_pelo_mais(ui, principal, &c);
    let j = janela(ui);
    assert!(j.chkTodos.checked(ui), "a janela nova começa com todos");
    clicar(ui, j.btnConfirmarEscolha.id);
    assert!(esperar(ui, |ui| confirmacao::faixa_a_mostra(ui, &c)), "a faixa");
    assert_eq!(
        c.lblConfirmando.text(ui),
        "A mensagem vai pedir confirmação de leitura de todos"
    );
    mandar(ui, principal, &c, "Todos, leiam");
    assert!(esperar(ui, |_| cenario.servidor.enviados().len() == 2), "o PUT");
    let enviada = &cenario.servidor.enviados()[1];
    assert_eq!(
        enviada["confirmacao_usuarios"],
        serde_json::json!([BRUNO, CARLA]),
        "{enviada}"
    );
}

#[test]
fn no_grupo_o_cancelar_nao_abre_a_faixa_e_o_escolher_volta_com_a_escolha() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario.nucleo, GRUPO, 2);

    confirmar_leitura_pelo_mais(ui, principal, &c);
    let j = janela(ui);
    clicar(ui, j.btnCancelarConfirmacao.id);
    assert!(
        esperar(ui, |ui| quem_precisa_confirmar::aberta(ui).is_none()),
        "a janela fecha"
    );
    sossegar(ui);
    assert!(!confirmacao::faixa_a_mostra(ui, &c), "sem escolha, sem faixa");

    // Desmarcar todos deixa o "Pronto" desabilitado.
    confirmar_leitura_pelo_mais(ui, principal, &c);
    let j = janela(ui);
    let todos = j.pnlTodos.id;
    clicar(ui, todos);
    sossegar(ui);
    assert!(!j.btnConfirmarEscolha.enabled(ui), "ninguém marcado");
    // Marca só a Carla e confirma.
    alternar_linha(ui, &j, 1);
    assert!(j.btnConfirmarEscolha.enabled(ui));
    clicar(ui, j.btnConfirmarEscolha.id);
    assert!(esperar(ui, |ui| confirmacao::faixa_a_mostra(ui, &c)), "a faixa");

    // O "Escolher" reabre com a escolha de agora.
    clicar(ui, c.btnEscolherConfirmacao.id);
    let j = janela(ui);
    assert_eq!(
        linhas(ui, &j),
        [("Bruno Lima".to_owned(), false), ("Carla Dias".to_owned(), true)]
    );
    // O Esc fecha sem mudar a escolha.
    let raiz = ui.root_of(j.edtFiltroConfirmacao.id);
    ui.key_down(
        raiz,
        KeyEvent {
            key: Key::Escape,
            ..KeyEvent::default()
        },
    );
    assert!(
        esperar(ui, |ui| quem_precisa_confirmar::aberta(ui).is_none()),
        "o Esc fecha"
    );
    mandar(ui, principal, &c, "Carla, leia");
    assert!(esperar(ui, |_| cenario.servidor.enviados().len() == 1), "o PUT");
    assert_eq!(
        cenario.servidor.enviados()[0]["confirmacao_usuarios"],
        serde_json::json!([CARLA])
    );
}

/// O ponto do meio de `id` na janela.
fn meio(ui: &Ui, id: ComponentId) -> PointF {
    let r = ui.absolute_rect(id).expect("o componente tem lugar");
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

/// O clique direito na minha bolha da linha `indice` abre o menu da mensagem.
fn abrir_o_menu(ui: &mut Ui, principal: ComponentId, c: &FrmChatComponents, indice: usize) {
    let bolha = VirtualList::part(ui, c.lstMensagens.id, indice, c.pnlBolhaPropria.id).expect("a minha bolha");
    let ponto = meio(ui, bolha);
    ui.pointer_move(principal, mouse(ponto, PointerButton::Primary));
    ui.process_posted();
    ui.update_layout();
    ui.pointer_down(principal, mouse(ponto, PointerButton::Secondary));
    ui.pointer_up(principal, mouse(ponto, PointerButton::Secondary));
    ui.process_posted();
    ui.update_layout();
    assert!(
        esperar(ui, |ui| Popover::is_open(ui, c.popAcoesMensagem.id)),
        "o menu da linha {indice} abre"
    );
}

#[test]
fn no_grupo_o_pedido_depois_do_envio_passa_pela_janela() {
    let cenario = cenario();
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &cenario.nucleo, GRUPO, 2);

    // A minha recente é a segunda linha (a do Bruno vem antes).
    abrir_o_menu(ui, principal, &c, 1);
    assert!(c.btnPedirConfirmacao.visible(ui), "o item na minha recente");
    clicar(ui, c.btnPedirConfirmacao.id);
    let j = janela(ui);
    assert_eq!(j.btnConfirmarEscolha.text(ui), "Pedir confirmação");
    assert!(
        cenario
            .servidor
            .corpos("POST", "/api/mensagem/pedir-confirmacao")
            .is_empty(),
        "nada sai antes da escolha"
    );
    // Só o Bruno.
    alternar_linha(ui, &j, 1);
    clicar(ui, j.btnConfirmarEscolha.id);
    assert!(
        esperar(ui, |_| !cenario
            .servidor
            .corpos("POST", "/api/mensagem/pedir-confirmacao")
            .is_empty()),
        "o pedido"
    );
    assert_eq!(
        cenario.servidor.corpos("POST", "/api/mensagem/pedir-confirmacao"),
        [serde_json::json!({"mensagem_id": MINHA_NO_GRUPO, "usuarios": [BRUNO]})]
    );
    // Sem faixa no campo: o pedido foi na mensagem já enviada.
    assert!(!confirmacao::faixa_a_mostra(ui, &c));
}
