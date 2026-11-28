//! Teste da 7.29, da 7.31 e do botão "Emoji" da 7.28 (`TODO.md`, FC-515, FC-526, FC-418; ENV-10,
//! ENV-28, ENV-09, ENV-03; W `CodigoModal.vue`, `editor/PecaCodigo.vue` e o `MessageInput.vue`):
//! o chat sem janela de verdade, com o banco em memória, o servidor e o socket falsos e a área de
//! transferência falsa (nada sai da máquina).
//!
//! - "+" › "Código" abre a janela "Inserir código" vazia, com "texto", os botões desligados sem
//!   código, o realce da linguagem escolhida; o Esc fecha sem nada;
//! - "Enviar" manda o bloco ``` sozinho (o `PUT /mensagem` com um conteúdo de texto só com o
//!   bloco), e o que estava no campo fica;
//! - "Inserir na mensagem" põe a peça no cursor do campo (o campo rico, ENV-28: a linguagem, as
//!   linhas e a prévia), o enviar aparece com o campo vazio; "Editar código" abre a janela com
//!   "Salvar" e troca a peça no lugar dela; "Remover código" a tira; no envio, o texto e cada peça
//!   como um conteúdo próprio, na ordem do campo, e o campo esvazia;
//! - o texto colado com mais de 10 linhas abre a janela já preenchida, com a linguagem provável; o
//!   "Cancelar" cola o texto como veio;
//! - "Emoji" abre o seletor acima do botão, e o escolhido entra no cursor do campo; a bandeira não
//!   entra.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::controls::{Memo, Popover};
use aylis::core::{ComponentId, EventArgs, Key, KeyEvent, Modifiers, Ui};
use conversa::generated::{FrmChatComponents, Label};
use conversa::telas::chat::ligacao as chat;
use conversa::telas::chat::{codigo_no_campo as codigo, colar, pecas};
use conversa_banco::Banco;
use conversa_dados::{ConfigDoEnvio, ConfigDoNucleo, Nucleo};
use conversa_modelo::codigo_no_campo::CodigoNoCampo;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_sistema::area_de_transferencia::Colado;
use conversa_testes::{AreaFalsa, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-de-codigo";
/// A direta com o Bruno (8), da *fixture* `conversas-casos.json`.
const DIRETA: i64 = 42;
/// A Ana, dona da sessão.
const EU: i64 = 7;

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

/// O servidor falso: a lista da *fixture*, os contatos, a direta 42 com a mensagem do Bruno e o
/// `PUT /mensagem`, que aceita (o teste lê os corpos).
async fn servidor() -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    let contatos = r#"[
        {"id":7,"nome":"Ana Souza","login":"ana.souza"},
        {"id":8,"nome":"Bruno Lima","login":"bruno"}
    ]"#;
    let mensagens = serde_json::json!([{
        "id": 1,
        "remetente_id": 8,
        "remetente": "Bruno",
        "conversa_id": DIRETA,
        "inserida": "2026-11-27T14:00:01.000Z",
        "recebida": true,
        "visualizada": true,
        "conteudos": [{"id": 9001, "ordem": 1, "tipo": 1, "conteudo": "Oi, Ana!"}],
    }])
    .to_string();
    http.despachar(move |r| match (r.metodo.as_str(), r.caminho()) {
        ("PUT", "/api/mensagem") => Some(RespostaFalsa::json(
            200,
            &format!(
                r#"{{"id":500,"usuario_id":{EU},"conversa_id":{DIRETA},"inserida":"2026-11-27T14:00:02.000Z","alterada":null,"visivel_em":null,"excluida_em":null,"excluida_por":null,"mensagem_referencia":null}}"#
            ),
        )),
        ("GET", "/api/mensagens") if r.parametro("conversa").as_deref() == Some("42") => {
            Some(RespostaFalsa::json(200, &mensagens))
        }
        ("POST", "/api/conversa/digitando") => Some(RespostaFalsa::json(200, "{}")),
        ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
        ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
        ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
        _ => sincronizacao_vazia(r),
    });
    http
}

/// O núcleo com o banco em memória, o servidor e o socket falsos e a sessão da Ana (7).
fn nucleo_na_conta(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    servidor: &ServidorHttpFalso,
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
            envio: ConfigDoEnvio {
                primeira_espera: Duration::from_secs(3600),
                espera_maxima: Duration::from_secs(3600),
            },
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    let config = ServerConfig::a_partir_de(&servidor.url("/")).expect("endereço");
    nucleo.servidor().salvar(config).expect("servidor");
    servidor.responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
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

/// Dá tempo a uma tarefa do runtime que não devia fazer nada.
fn um_tempo(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < Duration::from_millis(300) {
        ui.process_posted();
        std::thread::sleep(Duration::from_millis(10));
    }
    ui.update_layout();
}

/// A janela principal aberta, com o chat da direta e o foco no campo.
fn abrir_o_chat(ui: &mut Ui, nucleo: &Nucleo) -> (ComponentId, FrmChatComponents) {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    ui.update_layout();
    chat::abrir(ui, nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(
        esperar(ui, |ui| c.lstMensagens.item_count(ui) == 1),
        "a mensagem do Bruno"
    );
    assert!(ui.set_focus(c.memMensagem.id), "o foco no campo");
    (principal, c)
}

fn clicar(ui: &mut Ui, id: ComponentId) {
    assert!(ui.click(id), "o clique chegou");
    ui.process_posted();
    ui.update_layout();
}

fn teclar(ui: &mut Ui, janela: ComponentId, key: Key, ctrl: bool) {
    let tecla = KeyEvent {
        key,
        modifiers: Modifiers {
            ctrl,
            ..Modifiers::default()
        },
        repeat: false,
        ..KeyEvent::default()
    };
    ui.key_down(janela, tecla);
    ui.key_up(janela, tecla);
    ui.process_posted();
    ui.update_layout();
}

/// O "+" › "Código": o menu abre (o "Código" está sempre nele), e o item abre a janela.
fn abrir_a_janela(ui: &mut Ui, principal: ComponentId, c: &FrmChatComponents) {
    clicar(ui, c.btnAnexar.id);
    assert!(c.mniCodigo.visible(ui), "o Código no menu");
    assert_eq!(c.mniCodigo.text(ui), "Código");
    for camada in ui
        .children(principal)
        .iter()
        .copied()
        .filter(|&f| ui.class_name(f) == Some("MenuOverlay"))
        .collect::<Vec<_>>()
    {
        ui.free(camada);
    }
    ui.fire(c.mniCodigo.id, "on_click", &EventArgs::None);
    assert!(esperar(ui, |ui| codigo::janela(ui).is_some()), "a janela de código");
}

/// Escreve `texto` no editor da janela aberta.
fn escrever_na_janela(ui: &mut Ui, texto: &str) {
    let v = codigo::janela(ui).expect("a janela");
    ui.set_focus(v.memCodigo.id);
    ui.text_input(v.form.id, texto);
    ui.process_posted();
    ui.update_layout();
}

/// Escolhe a `linguagem` na lista da janela aberta.
fn escolher_a_linguagem(ui: &mut Ui, linguagem: &str) {
    let v = codigo::janela(ui).expect("a janela");
    let indice = v
        .cbxLinguagemCodigo
        .items(ui)
        .iter()
        .position(|l| l == linguagem)
        .expect("a linguagem na lista");
    v.cbxLinguagemCodigo
        .set_item_index(ui, i64::try_from(indice).expect("índice"));
    ui.process_posted();
    ui.update_layout();
}

/// O texto e o cursor do campo.
fn campo(ui: &Ui, c: &FrmChatComponents) -> (String, usize) {
    let memo = ui.get::<Memo>(c.memMensagem.id).expect("o campo");
    // O texto sem as peças do campo rico (o cursor conta cada peça como um caractere).
    (memo.document().into_iter().map(|p| p.text).collect(), memo.sel_start())
}

/// Os corpos dos `PUT /mensagem` que chegaram, na ordem.
fn enviados(servidor: &ServidorHttpFalso) -> Vec<serde_json::Value> {
    servidor
        .recebidas_em("PUT", "/api/mensagem")
        .iter()
        .filter_map(|r| serde_json::from_str::<serde_json::Value>(r.corpo_texto()?).ok())
        .collect()
}

/// Os textos dos conteúdos do corpo, na ordem.
fn textos(corpo: &serde_json::Value) -> Vec<String> {
    corpo["conteudos"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|c| c["conteudo"].as_str().unwrap_or_default().to_owned())
        .collect()
}

/// Na peça `indice` do campo (na ordem do texto), a cópia de `modelo` (uma parte do cartão do
/// código).
fn parte(ui: &Ui, c: &FrmChatComponents, indice: usize, modelo: ComponentId) -> ComponentId {
    let copia = pecas::no_campo(ui, c.form.id).get(indice).expect("a peça").componente;
    pecas::parte_da_copia(ui, c.pnlCodigoDoCampo.id, copia, modelo).expect("a parte")
}

/// O rótulo e a prévia do cartão da peça `indice` do campo.
fn cartao(ui: &Ui, c: &FrmChatComponents, indice: usize) -> (String, String) {
    let rotulo = parte(ui, c, indice, c.lblLinguagemCodigo.id);
    let previa = parte(ui, c, indice, c.lblPreviaCodigo.id);
    (Label { id: rotulo }.text(ui), Label { id: previa }.text(ui))
}

#[test]
fn o_enviar_da_janela_manda_o_bloco_sozinho_e_o_campo_fica() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &nucleo);
    ui.text_input(principal, "Rascunho");
    ui.process_posted();

    abrir_a_janela(ui, principal, &c);
    let v = codigo::janela(ui).expect("a janela");
    assert_eq!(v.lblTituloCodigo.text(ui), "Inserir código");
    assert_eq!(v.memCodigo.placeholder(ui), "Cole ou escreva seu código aqui...");
    assert_eq!(v.cbxLinguagemCodigo.items(ui).len(), 15, "a lista do web");
    assert_eq!(v.cbxLinguagemCodigo.item_index(ui), 0, "começa em texto");
    assert!(v.btnInserirCodigo.visible(ui));
    assert!(
        !v.btnEnviarCodigo.enabled(ui) && !v.btnInserirCodigo.enabled(ui),
        "sem código, desligados"
    );
    assert!(
        esperar(ui, |ui| ui.focused(v.form.id) == Some(v.memCodigo.id)),
        "o foco no editor"
    );

    // Só espaços não liga.
    escrever_na_janela(ui, "   ");
    assert!(!v.btnEnviarCodigo.enabled(ui));
    escrever_na_janela(ui, "print('oi')");
    assert!(esperar(ui, |ui| v.btnEnviarCodigo.enabled(ui) && v.btnInserirCodigo.enabled(ui)));
    escolher_a_linguagem(ui, "python");
    assert!(
        esperar(ui, |ui| v.memCodigo.syntax(ui) == "python"),
        "o realce acompanha"
    );

    clicar(ui, v.btnEnviarCodigo.id);
    assert!(esperar(ui, |ui| codigo::janela(ui).is_none()), "a janela fecha");
    assert!(esperar(ui, |_| enviados(&servidor).len() == 1), "o PUT /mensagem");
    let corpo = &enviados(&servidor)[0];
    assert_eq!(corpo["conversa_id"], DIRETA);
    assert_eq!(textos(corpo), ["```python\n   print('oi')\n```"], "o bloco sozinho");
    assert_eq!(corpo["conteudos"][0]["tipo"], 1);
    assert_eq!(campo(ui, &c).0, "Rascunho", "o campo fica");
    assert!(codigo::pecas(ui, c.form.id).is_empty(), "nenhuma peça");
}

#[test]
fn o_esc_e_o_cancelar_fecham_sem_nada() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &nucleo);

    abrir_a_janela(ui, principal, &c);
    escrever_na_janela(ui, "SELECT 1;");
    let v = codigo::janela(ui).expect("a janela");
    teclar(ui, v.form.id, Key::Escape, false);
    assert!(esperar(ui, |ui| codigo::janela(ui).is_none()), "o Esc fecha");

    abrir_a_janela(ui, principal, &c);
    escrever_na_janela(ui, "SELECT 2;");
    let v = codigo::janela(ui).expect("a janela");
    clicar(ui, v.btnCancelarCodigo.id);
    assert!(esperar(ui, |ui| codigo::janela(ui).is_none()), "o Cancelar fecha");

    um_tempo(ui);
    assert!(enviados(&servidor).is_empty(), "nada enviado");
    assert!(codigo::pecas(ui, c.form.id).is_empty(), "nenhuma peça");
    assert_eq!(campo(ui, &c).0, "", "o campo como estava");
    assert!(
        esperar(ui, |ui| ui.focused(principal) == Some(c.memMensagem.id)),
        "o foco volta ao campo"
    );
}

#[test]
fn a_peca_no_campo_edita_remove_e_vai_como_bloco_proprio_depois_do_texto() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &nucleo);
    assert!(!c.btnEnviar.visible(ui), "o campo vazio, sem o enviar");

    // "Inserir na mensagem": a peça no campo, com a linguagem, as linhas e a prévia (quatro e o …).
    abrir_a_janela(ui, principal, &c);
    escrever_na_janela(ui, "a = 1\nb = 2\nc = 3\nd = 4\ne = 5");
    escolher_a_linguagem(ui, "python");
    let v = codigo::janela(ui).expect("a janela");
    clicar(ui, v.btnInserirCodigo.id);
    assert!(esperar(ui, |ui| codigo::janela(ui).is_none()), "a janela fecha");
    assert!(
        esperar(ui, |ui| !codigo::pecas(ui, c.form.id).is_empty()),
        "a peça no campo"
    );
    assert_eq!(
        codigo::pecas(ui, c.form.id),
        [CodigoNoCampo::new("python", "a = 1\nb = 2\nc = 3\nd = 4\ne = 5")]
    );
    assert_eq!(
        cartao(ui, &c, 0),
        (
            "python · 5 linhas".to_owned(),
            "a = 1\nb = 2\nc = 3\nd = 4\n…".to_owned()
        )
    );
    assert!(c.btnEnviar.visible(ui), "a peça sozinha já é algo para enviar");
    assert!(enviados(&servidor).is_empty(), "nada enviado ainda");

    // O Ctrl+Enter também insere: a segunda peça, de uma linha.
    abrir_a_janela(ui, principal, &c);
    escrever_na_janela(ui, "ls -la");
    escolher_a_linguagem(ui, "bash");
    let v = codigo::janela(ui).expect("a janela");
    teclar(ui, v.form.id, Key::Enter, true);
    assert!(
        esperar(ui, |ui| codigo::pecas(ui, c.form.id).len() == 2),
        "a segunda peça"
    );
    assert_eq!(cartao(ui, &c, 1).0, "bash · 1 linha");

    // "Editar código": a mesma janela, com o código e a linguagem dela e só o "Salvar".
    let editar = parte(ui, &c, 1, c.btnEditarCodigo.id);
    ui.fire(editar, "on_click", &EventArgs::None);
    assert!(esperar(ui, |ui| codigo::janela(ui).is_some()), "a janela de editar");
    let v = codigo::janela(ui).expect("a janela");
    assert_eq!(v.lblTituloCodigo.text(ui), "Editar código");
    assert_eq!(v.btnEnviarCodigo.text(ui), "Salvar");
    assert!(!v.btnInserirCodigo.visible(ui), "editando, sem o Inserir");
    assert_eq!(v.memCodigo.text(ui), "ls -la");
    assert_eq!(
        v.cbxLinguagemCodigo.items(ui)[usize::try_from(v.cbxLinguagemCodigo.item_index(ui)).expect("índice")],
        "bash"
    );
    escrever_na_janela(ui, " /tmp");
    clicar(ui, v.btnEnviarCodigo.id);
    assert!(esperar(ui, |ui| codigo::janela(ui).is_none()));
    assert_eq!(
        codigo::pecas(ui, c.form.id),
        [
            CodigoNoCampo::new("python", "a = 1\nb = 2\nc = 3\nd = 4\ne = 5"),
            CodigoNoCampo::new("bash", "ls -la /tmp"),
        ],
        "a peça trocou no lugar dela"
    );
    um_tempo(ui);
    assert!(enviados(&servidor).is_empty(), "o Salvar não envia");

    // "Remover código" da primeira.
    let remover = parte(ui, &c, 0, c.btnRemoverCodigo.id);
    assert_eq!(dica(ui, remover), "Remover código");
    ui.fire(remover, "on_click", &EventArgs::None);
    assert!(esperar(ui, |ui| codigo::pecas(ui, c.form.id)
        == [CodigoNoCampo::new("bash", "ls -la /tmp")]));

    // O envio: o texto antes da peça (no começo do campo) e a peça, cada um um conteúdo, na ordem
    // do campo; o campo esvazia.
    ui.set_focus(c.memMensagem.id);
    ui.key_down(
        principal,
        KeyEvent {
            key: Key::Home,
            modifiers: Modifiers {
                ctrl: true,
                ..Default::default()
            },
            ..Default::default()
        },
    );
    ui.process_posted();
    ui.text_input(principal, "Rode isto:");
    ui.process_posted();
    clicar(ui, c.btnEnviar.id);
    assert!(esperar(ui, |_| enviados(&servidor).len() == 1), "o PUT /mensagem");
    assert_eq!(
        textos(&enviados(&servidor)[0]),
        ["Rode isto:", "```bash\nls -la /tmp\n```"]
    );
    assert!(
        esperar(ui, |ui| pecas::no_campo(ui, c.form.id).is_empty()),
        "o campo esvazia"
    );
    assert!(codigo::pecas(ui, c.form.id).is_empty());
    assert_eq!(campo(ui, &c).0, "");

    // Só a peça, sem texto, também vai.
    abrir_a_janela(ui, principal, &c);
    escrever_na_janela(ui, "{\"a\": 1}");
    escolher_a_linguagem(ui, "json");
    let v = codigo::janela(ui).expect("a janela");
    clicar(ui, v.btnInserirCodigo.id);
    assert!(esperar(ui, |ui| c.btnEnviar.visible(ui)));
    clicar(ui, c.btnEnviar.id);
    assert!(esperar(ui, |_| enviados(&servidor).len() == 2), "o segundo PUT");
    assert_eq!(textos(&enviados(&servidor)[1]), ["```json\n{\"a\": 1}\n```"]);
}

/// A dica de um botão (a cópia da linha da faixa).
fn dica(ui: &Ui, botao: ComponentId) -> String {
    conversa::generated::Button { id: botao }.hint(ui)
}

#[test]
fn o_texto_longo_colado_abre_a_janela_e_o_cancelar_cola_como_veio() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let area = Arc::new(AreaFalsa::default());
    colar::usar_a_area(ui, area.clone());
    let (principal, c) = abrir_o_chat(ui, &nucleo);

    // Código longo (12 linhas, com o CRLF do Windows): a janela, com a linguagem provável.
    let longo: String = (1..=12).map(|i| format!("const x{i} = {i};\r\n")).collect();
    let sem_cr = longo.replace("\r\n", "\n");
    let sem_cr = sem_cr.trim_end_matches('\n').to_owned();
    area.copiar(Colado::Texto(longo.clone()));
    teclar(ui, principal, Key::Char('v'), true);
    assert!(esperar(ui, |ui| codigo::janela(ui).is_some()), "a janela de código");
    let v = codigo::janela(ui).expect("a janela");
    assert_eq!(v.memCodigo.text(ui), sem_cr, "preenchida, sem as quebras do fim");
    let linguagem = conversa_modelo::parece_codigo::linguagem_provavel(&sem_cr);
    let escolhida =
        v.cbxLinguagemCodigo.items(ui)[usize::try_from(v.cbxLinguagemCodigo.item_index(ui)).expect("índice")].clone();
    assert_eq!(escolhida, linguagem);
    assert!(v.btnEnviarCodigo.enabled(ui));
    assert_eq!(campo(ui, &c).0, "", "nada no campo ainda");

    // "Cancelar": o texto entra como veio, no cursor.
    clicar(ui, v.btnCancelarCodigo.id);
    assert!(esperar(ui, |ui| codigo::janela(ui).is_none()));
    assert!(
        esperar(ui, |ui| campo(ui, &c).0 == sem_cr),
        "o texto como veio: {:?}",
        campo(ui, &c)
    );
    assert!(c.btnEnviar.visible(ui));

    // De novo, e agora "Inserir na mensagem": a peça, e o campo fica como estava.
    area.copiar(Colado::Texto(longo));
    teclar(ui, principal, Key::Char('v'), true);
    assert!(esperar(ui, |ui| codigo::janela(ui).is_some()));
    let v = codigo::janela(ui).expect("a janela");
    clicar(ui, v.btnInserirCodigo.id);
    assert!(esperar(ui, |ui| codigo::pecas(ui, c.form.id).len() == 1), "a peça");
    assert_eq!(codigo::pecas(ui, c.form.id)[0].codigo, sem_cr);
    assert_eq!(campo(ui, &c).0, sem_cr, "o campo como estava");

    um_tempo(ui);
    assert!(enviados(&servidor).is_empty(), "nada enviado");
}

#[test]
fn o_emoji_do_campo_entra_no_cursor_e_a_bandeira_nao() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &nucleo);
    assert!(c.btnEmojiDoCampo.visible(ui), "o Emoji no campo");
    assert_eq!(c.btnEmojiDoCampo.hint(ui), "Emoji");

    // "Oi tudo bem" com o cursor depois do "Oi".
    ui.text_input(principal, "Oi tudo bem");
    ui.process_posted();
    if let Some(memo) = ui.get_mut::<Memo>(c.memMensagem.id) {
        memo.select(2, 2);
    }

    clicar(ui, c.btnEmojiDoCampo.id);
    assert!(
        esperar(ui, |ui| Popover::is_open(ui, c.popEmojiDoCampo.id)),
        "o seletor abre"
    );
    assert!(
        esperar(ui, |ui| ui.focused(principal) == Some(c.pkrEmojiDoCampo.id)),
        "o foco no seletor"
    );
    assert!(
        !c.pkrEmojiDoCampo.recent(ui).is_empty(),
        "os recentes da conta (ou os populares)"
    );

    // A bandeira não entra (IR-13), e o seletor fica.
    ui.fire(c.pkrEmojiDoCampo.id, "on_select", &EventArgs::Text("🇧🇷".into()));
    ui.process_posted();
    assert_eq!(campo(ui, &c).0, "Oi tudo bem");
    assert!(Popover::is_open(ui, c.popEmojiDoCampo.id));

    // O emoji: o seletor fecha, e ele entra no cursor, como digitado.
    ui.fire(c.pkrEmojiDoCampo.id, "on_select", &EventArgs::Text("😀".into()));
    assert!(
        esperar(ui, |ui| !Popover::is_open(ui, c.popEmojiDoCampo.id)),
        "o seletor fecha"
    );
    assert!(
        esperar(ui, |ui| campo(ui, &c).0 == "Oi😀 tudo bem"),
        "no cursor: {:?}",
        campo(ui, &c)
    );
    assert_eq!(campo(ui, &c).1, "Oi😀".chars().count(), "o cursor depois do emoji");
    assert!(
        c.pkrEmojiDoCampo.recent(ui).starts_with("😀"),
        "o escolhido no começo dos recentes"
    );
    assert_eq!(ui.focused(principal), Some(c.memMensagem.id), "o foco volta ao campo");

    // O Esc no seletor fecha sem pôr nada.
    clicar(ui, c.btnEmojiDoCampo.id);
    assert!(esperar(ui, |ui| Popover::is_open(ui, c.popEmojiDoCampo.id)));
    teclar(ui, principal, Key::Escape, false);
    assert!(
        esperar(ui, |ui| !Popover::is_open(ui, c.popEmojiDoCampo.id)),
        "o Esc fecha"
    );
    assert_eq!(campo(ui, &c).0, "Oi😀 tudo bem");

    um_tempo(ui);
    assert!(enviados(&servidor).is_empty(), "nada enviado");
}
