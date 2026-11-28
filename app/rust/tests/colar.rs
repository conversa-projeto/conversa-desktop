//! Teste da 4.15 (`TODO.md`, FC-412, ENV-11, ENV-09; W `aoColarNoChat`, no `MessageInput.vue`):
//! colar no campo de mensagem, no chat sem janela de verdade, com o banco em memória, o servidor e
//! o socket falsos e a área de transferência falsa (a do Windows nunca é lida nem escrita: é do
//! usuário). A área do Aylis, a do "Copiar" do campo, também é a do teste.
//!
//! - os arquivos copiados vão para a faixa, na ordem; a captura de tela vira `print-<ms>.png` no
//!   cache e vai junto; nada é enviado (Ctrl+V e Shift+Insert);
//! - o texto com cara de código entra cercado, com a linguagem; o resto entra como veio, com o
//!   `@[Nome](id)` da menção como `@Nome` já escolhido (7.11), e o campo reage como ao digitar;
//! - o menu do campo (o clique direito): os itens que valem agora habilitados, e "Recortar",
//!   "Copiar", "Colar" e "Selecionar tudo" fazem o que dizem;
//! - sem a área do sistema, o campo fica com o colar do Aylis, e o Shift+Insert também cola;
//! - com a gravação de voz (4.9, a junção da rodada 3), o microfone falso: a barra da gravação no
//!   lugar do campo não deixa o colar entrar, e o colado troca o "Gravar áudio" pelo "Enviar".

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::controls::Memo;
use aylis::core::platform::ClipboardService;
use aylis::core::{ComponentId, Key, KeyEvent, Modifiers, PointF, PointerButton, PointerEvent, Ui};
use conversa::generated::{FrmChatComponents, Label};
use conversa::telas::chat::barra_de_gravacao::{barra, barra_a_mostra};
use conversa::telas::chat::colar;
use conversa::telas::chat::gravacao::{ConfigDaGravacao, usar_na_gravacao};
use conversa::telas::chat::ligacao as chat;
use conversa_banco::Banco;
use conversa_dados::{COTA_PADRAO, CacheDeAnexos, ConfigDoEnvio, ConfigDoNucleo, Nucleo};
use conversa_midia::MicrofoneFalso;
use conversa_modelo::sistema::ImagemColada;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_sistema::area_de_transferencia::Colado;
use conversa_testes::{AreaFalsa, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-de-colar";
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

/// A área de transferência do Aylis (a do "Copiar" e do Ctrl+V do próprio campo), na memória.
#[derive(Clone, Default)]
struct AreaDoAylis(Rc<RefCell<Option<String>>>);

impl AreaDoAylis {
    fn texto(&self) -> Option<String> {
        self.0.borrow().clone()
    }
}

impl ClipboardService for AreaDoAylis {
    fn get_text(&mut self) -> Option<String> {
        self.0.borrow().clone()
    }

    fn set_text(&mut self, text: &str) {
        *self.0.borrow_mut() = Some(text.to_owned());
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
/// `PUT /mensagem`, que aceita (e que o teste confere que ninguém chamou).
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
        "inserida": "2026-11-15T14:00:01.000Z",
        "recebida": true,
        "visualizada": true,
        "conteudos": [{"id": 9001, "ordem": 1, "tipo": 1, "conteudo": "Oi, Ana!"}],
    }])
    .to_string();
    http.despachar(move |r| match (r.metodo.as_str(), r.caminho()) {
        ("PUT", "/api/mensagem") => Some(RespostaFalsa::json(
            200,
            &format!(
                r#"{{"id":500,"usuario_id":{EU},"conversa_id":{DIRETA},"inserida":"2026-11-15T14:00:01.000Z","alterada":null,"visivel_em":null,"excluida_em":null,"excluida_por":null,"mensagem_referencia":null}}"#
            ),
        )),
        ("GET", "/api/mensagens") if r.parametro("conversa").as_deref() == Some("42") => {
            Some(RespostaFalsa::json(200, &mensagens))
        }
        ("POST", "/api/conversa/digitando") => Some(RespostaFalsa::json(200, "{}")),
        // O "gravando áudio" da barra da gravação (4.9), no teste da junção.
        ("POST", "/api/conversa/gravando") => Some(RespostaFalsa::json(200, "{}")),
        ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
        ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
        ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
        _ => sincronizacao_vazia(r),
    });
    http
}

/// O núcleo com o banco em memória, o cache dos anexos em `pasta\cache`, o servidor e o socket
/// falsos e a sessão da Ana (7).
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
            cache_de_anexos: Some(Arc::new(
                CacheDeAnexos::abrir(pasta.join("cache"), COTA_PADRAO).expect("o cache"),
            )),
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

/// Dá tempo a uma tarefa do runtime que não devia fazer nada: nada mudou depois dela.
fn um_tempo(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < Duration::from_millis(300) {
        ui.process_posted();
        std::thread::sleep(Duration::from_millis(10));
    }
    ui.update_layout();
}

/// A janela principal aberta, com o chat da direta e a mensagem do Bruno à mostra, e o foco no
/// campo. Devolve a janela e o chat.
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

/// Uma foto (o ícone do app) e um PDF na `pasta`.
fn dois_arquivos(pasta: &Path) -> [PathBuf; 2] {
    let foto = pasta.join("foto da equipe.png");
    std::fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/images/icone.png"),
        &foto,
    )
    .expect("a foto do teste");
    let pdf = pasta.join("contrato.pdf");
    let mut bytes = b"%PDF-1.7\n".to_vec();
    bytes.resize(3 * 1024 + 512, b'x');
    std::fs::write(&pdf, bytes).expect("o PDF do teste");
    [foto, pdf]
}

/// A "captura de tela" de 4 × 2: azul em cima, branco embaixo.
fn captura() -> ImagemColada {
    let mut rgba = Vec::new();
    for _ in 0..4 {
        rgba.extend_from_slice(&[0, 0, 255, 255]);
    }
    for _ in 0..4 {
        rgba.extend_from_slice(&[255, 255, 255, 255]);
    }
    ImagemColada {
        largura: 4,
        altura: 2,
        rgba,
    }
}

/// Os nomes dos arquivos que estão no campo (o campo rico: as peças, na ordem do texto).
fn nomes_na_faixa(ui: &Ui, c: &FrmChatComponents) -> Vec<String> {
    conversa::telas::chat::pecas::partes_dos_arquivos(ui, c.form.id, c.lblNomeAnexo.id)
        .into_iter()
        .map(|id| Label { id }.text(ui))
        .collect()
}

/// A tecla `key` com o Ctrl (`ctrl`) ou o Shift (`shift`), apertada e solta na janela.
fn teclar(ui: &mut Ui, janela: ComponentId, key: Key, ctrl: bool, shift: bool) {
    let tecla = KeyEvent {
        key,
        modifiers: Modifiers {
            ctrl,
            shift,
            ..Modifiers::default()
        },
        repeat: false,
        ..KeyEvent::default()
    };
    ui.key_down(janela, tecla);
    ui.key_up(janela, tecla);
}

fn ctrl_v(ui: &mut Ui, janela: ComponentId) {
    teclar(ui, janela, Key::Char('v'), true, false);
}

fn shift_insert(ui: &mut Ui, janela: ComponentId) {
    teclar(ui, janela, Key::Insert, false, true);
}

/// O texto, a seleção (início, tamanho) do campo.
fn campo(ui: &Ui, c: &FrmChatComponents) -> (String, usize, usize) {
    let memo = ui.get::<Memo>(c.memMensagem.id).expect("o campo");
    // O texto sem as peças do campo rico (o cursor conta cada peça como um caractere).
    (
        memo.document().into_iter().map(|p| p.text).collect(),
        memo.sel_start(),
        memo.sel_length(),
    )
}

fn mouse(posicao: PointF, botao: PointerButton) -> PointerEvent {
    PointerEvent {
        position: posicao,
        button: botao,
        ..PointerEvent::default()
    }
}

/// O clique direito no meio do campo (abre o menu dele).
fn clique_direito_no_campo(ui: &mut Ui, janela: ComponentId, c: &FrmChatComponents) {
    let r = ui.absolute_rect(c.memMensagem.id).expect("o campo tem lugar");
    let p = PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0);
    ui.pointer_down(janela, mouse(p, PointerButton::Secondary));
    ui.pointer_up(janela, mouse(p, PointerButton::Secondary));
    ui.update_layout();
}

/// Os itens do menu do campo e se estão habilitados, na ordem do menu.
fn itens(ui: &Ui, c: &FrmChatComponents) -> Vec<(&'static str, bool)> {
    [
        (c.mniRecortar, "Recortar"),
        (c.mniCopiar, "Copiar"),
        (c.mniColar, "Colar"),
        (c.mniSelecionarTudo, "Selecionar tudo"),
    ]
    .into_iter()
    .map(|(item, texto)| (texto, item.enabled(ui)))
    .collect()
}

/// Escolhe, pelo teclado, o item `texto` do menu aberto (os desabilitados e o separador não
/// contam) e espera o clique chegar ao campo.
fn escolher(ui: &mut Ui, janela: ComponentId, c: &FrmChatComponents, texto: &str) {
    let habilitados: Vec<_> = itens(ui, c).into_iter().filter(|(_, h)| *h).map(|(t, _)| t).collect();
    let posicao = habilitados
        .iter()
        .position(|&t| t == texto)
        .unwrap_or_else(|| panic!("o menu não tem {texto} habilitado: {habilitados:?}"));
    for _ in 0..=posicao {
        teclar(ui, janela, Key::Down, false, false);
    }
    teclar(ui, janela, Key::Enter, false, false);
    ui.process_posted();
    ui.update_layout();
}

#[test]
fn colar_arquivos_e_a_captura_de_tela_os_poe_na_faixa_na_ordem_sem_enviar() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let area = Arc::new(AreaFalsa::default());
    colar::usar_a_area(ui, area.clone());
    let (janela, c) = abrir_o_chat(ui, &nucleo);
    let [foto, pdf] = dois_arquivos(pasta.path());

    // Os arquivos copiados no Explorer (o `CF_HDROP`): o Ctrl+V os põe na faixa, na ordem, e o
    // campo não recebe nada.
    area.copiar(Colado::Arquivos(vec![foto.clone(), pdf.clone()]));
    ctrl_v(ui, janela);
    assert!(
        esperar(ui, |ui| nomes_na_faixa(ui, &c)
            == ["foto da equipe.png", "contrato.pdf"]),
        "os dois na faixa: {:?}",
        nomes_na_faixa(ui, &c)
    );
    assert_eq!(area.leituras(), 1, "uma leitura por colar");
    assert_eq!(campo(ui, &c).0, "", "o campo não recebe o nome dos arquivos");

    // A captura de tela (o `CF_DIB`): o Shift+Insert a grava no cache, com o nome do web, e ela
    // vai para o fim da faixa.
    area.copiar(Colado::Imagem(captura()));
    shift_insert(ui, janela);
    assert!(
        esperar(ui, |ui| nomes_na_faixa(ui, &c).len() == 3),
        "a captura na faixa: {:?}",
        nomes_na_faixa(ui, &c)
    );
    let nomes = nomes_na_faixa(ui, &c);
    let print = &nomes[2];
    let ms = print
        .strip_prefix("print-")
        .and_then(|r| r.strip_suffix(".png"))
        .unwrap_or_else(|| panic!("o nome do web: {print}"));
    assert!(
        ms.parse::<i64>().is_ok_and(|ms| ms > 1_700_000_000_000),
        "os milissegundos: {ms}"
    );
    // Um PNG de 4 × 2 (a assinatura e o IHDR; os pixels, no teste do cache).
    let png = pasta.path().join("cache").join("colados").join(print);
    let bytes = std::fs::read(&png).expect("o PNG no cache");
    assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"), "um PNG");
    let medida = |em: usize| u32::from_be_bytes(bytes[em..em + 4].try_into().expect("4 bytes"));
    assert_eq!((medida(16), medida(20)), (4, 2), "a largura e a altura da captura");
    assert_eq!(area.leituras(), 2);

    // A área vazia: nada muda.
    area.copiar(Colado::Nada);
    ctrl_v(ui, janela);
    um_tempo(ui);
    assert_eq!(nomes_na_faixa(ui, &c).len(), 3);
    assert_eq!(campo(ui, &c).0, "");

    // Nada foi enviado, nem subiu.
    assert!(servidor.recebidas_em("PUT", "/api/mensagem").is_empty(), "nada enviado");
    assert!(servidor.recebidas_em("PUT", "/api/anexo").is_empty(), "nada subiu");
    // O fim da sessão (o limpar do cache) leva a captura.
    rt.block_on(nucleo.limpar_cache()).expect("o cache limpo");
    assert!(!png.exists(), "a captura saiu com o cache");
}

#[test]
fn o_texto_colado_com_cara_de_codigo_entra_cercado_e_o_resto_como_veio() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    // A área do Aylis com outro texto: o colar do próprio campo não pode entrar junto.
    let aylis = AreaDoAylis::default();
    aylis.set_text_para_o_teste("[o colar do Aylis]");
    ui.services_mut().clipboard = Some(Box::new(aylis));
    let area = Arc::new(AreaFalsa::default());
    colar::usar_a_area(ui, area.clone());
    let (janela, c) = abrir_o_chat(ui, &nucleo);
    assert!(!c.btnEnviar.visible(ui), "o campo vazio, sem o enviar");

    // Texto comum, com a menção do jeito que ela vai na mensagem: entra no cursor com a menção
    // como `@Nome`, já escolhida e destacada (7.11; W e K `extrairMencoesCruas`), e o campo reage
    // como ao digitar (o enviar aparece).
    let colado = "Bom dia, @[Bruno Lima](8)!\nA pauta de hoje:";
    let oi = "Bom dia, @Bruno Lima!\nA pauta de hoje:";
    let destaque = |ui: &Ui| {
        ui.get::<Memo>(c.memMensagem.id)
            .map(|m| m.highlight_words.clone())
            .unwrap_or_default()
    };
    area.copiar(Colado::Texto(colado.into()));
    ctrl_v(ui, janela);
    assert!(
        esperar(ui, |ui| campo(ui, &c).0 == oi),
        "o texto com a menção no campo: {:?}",
        campo(ui, &c)
    );
    assert_eq!(destaque(ui), "@Bruno Lima", "a menção colada fica escolhida");
    assert_eq!(campo(ui, &c).1, oi.chars().count(), "o cursor no fim do colado");
    assert!(c.btnEnviar.visible(ui), "o enviar à mostra");
    // O desfazer tira o colado (e o enviar some), e o colar de novo o põe de volta.
    teclar(ui, janela, Key::Char('z'), true, false);
    ui.update_layout();
    assert_eq!(campo(ui, &c).0, "", "o desfazer tira o colado");
    assert_eq!(destaque(ui), "", "e a menção dele");
    assert!(!c.btnEnviar.visible(ui));
    ctrl_v(ui, janela);
    assert!(esperar(ui, |ui| campo(ui, &c).0 == oi), "{:?}", campo(ui, &c));

    // Código com o CRLF do Windows, no campo que já tem texto: numa linha própria, cercado com a
    // linguagem provável, e a linha seguinte livre.
    area.copiar(Colado::Texto("const a = 1;\r\nconsole.log(a);\r\n".into()));
    shift_insert(ui, janela);
    let esperado = format!("{oi}\n```javascript\nconst a = 1;\nconsole.log(a);\n```\n");
    assert!(
        esperar(ui, |ui| campo(ui, &c).0 == esperado),
        "o código cercado: {:?}",
        campo(ui, &c)
    );

    // O colado troca a seleção (o Ctrl+A e o Ctrl+V).
    teclar(ui, janela, Key::Char('a'), true, false);
    area.copiar(Colado::Texto("só isto".into()));
    ctrl_v(ui, janela);
    assert!(esperar(ui, |ui| campo(ui, &c).0 == "só isto"), "{:?}", campo(ui, &c));

    // O texto com mais de 10 linhas abre a janela "Inserir código" já preenchida (7.29), e o
    // "Cancelar" dela o cola como veio (sem as quebras do fim), no campo vazio. O resto da janela
    // está em `inserir_codigo.rs`.
    teclar(ui, janela, Key::Char('a'), true, false);
    teclar(ui, janela, Key::Delete, false, false);
    let longo: String = (1..=12).map(|i| format!("let x{i} = {i};\n")).collect();
    area.copiar(Colado::Texto(longo.clone()));
    ctrl_v(ui, janela);
    assert!(
        esperar(ui, |ui| conversa::telas::chat::codigo_no_campo::janela(ui).is_some()),
        "a janela de código"
    );
    let v = conversa::telas::chat::codigo_no_campo::janela(ui).expect("a janela");
    assert_eq!(campo(ui, &c).0, "", "nada no campo com a janela aberta");
    assert!(ui.click(v.btnCancelarCodigo.id), "o Cancelar");
    let longo = longo.trim_end_matches('\n').to_owned();
    assert!(
        esperar(ui, |ui| campo(ui, &c).0 == longo),
        "o longo como veio: {:?}",
        campo(ui, &c)
    );

    um_tempo(ui);
    assert!(servidor.recebidas_em("PUT", "/api/mensagem").is_empty(), "nada enviado");
    assert!(nomes_na_faixa(ui, &c).is_empty(), "o texto não vai para a faixa");
}

#[test]
fn o_menu_do_campo_recorta_copia_cola_e_seleciona_tudo() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let aylis = AreaDoAylis::default();
    ui.services_mut().clipboard = Some(Box::new(aylis.clone()));
    let area = Arc::new(AreaFalsa::default());
    colar::usar_a_area(ui, area.clone());
    let (janela, c) = abrir_o_chat(ui, &nucleo);

    // O campo vazio e a área vazia: nada a fazer, tudo desabilitado.
    clique_direito_no_campo(ui, janela, &c);
    assert_eq!(
        itens(ui, &c),
        [
            ("Recortar", false),
            ("Copiar", false),
            ("Colar", false),
            ("Selecionar tudo", false)
        ]
    );
    teclar(ui, janela, Key::Escape, false, false);

    // Com a área: "Colar" cola o texto dela no campo.
    area.copiar(Colado::Texto("reunião às 15h".into()));
    clique_direito_no_campo(ui, janela, &c);
    assert_eq!(
        itens(ui, &c),
        [
            ("Recortar", false),
            ("Copiar", false),
            ("Colar", true),
            ("Selecionar tudo", false)
        ]
    );
    escolher(ui, janela, &c, "Colar");
    assert!(
        esperar(ui, |ui| campo(ui, &c).0 == "reunião às 15h"),
        "colado pelo menu: {:?}",
        campo(ui, &c)
    );
    assert_eq!(area.leituras(), 1);

    // "Selecionar tudo" e "Copiar": a seleção inteira, e o texto na área do campo.
    clique_direito_no_campo(ui, janela, &c);
    assert_eq!(itens(ui, &c)[3], ("Selecionar tudo", true));
    escolher(ui, janela, &c, "Selecionar tudo");
    assert_eq!(campo(ui, &c), ("reunião às 15h".into(), 0, 14));
    clique_direito_no_campo(ui, janela, &c);
    assert_eq!(
        itens(ui, &c),
        [
            ("Recortar", true),
            ("Copiar", true),
            ("Colar", true),
            ("Selecionar tudo", true)
        ]
    );
    escolher(ui, janela, &c, "Copiar");
    assert_eq!(aylis.texto().as_deref(), Some("reunião às 15h"));
    assert_eq!(campo(ui, &c).0, "reunião às 15h", "copiar não muda o campo");

    // "Recortar": a seleção sai do campo e fica na área; o enviar some com o campo vazio.
    *aylis.0.borrow_mut() = None;
    clique_direito_no_campo(ui, janela, &c);
    escolher(ui, janela, &c, "Recortar");
    assert_eq!(aylis.texto().as_deref(), Some("reunião às 15h"));
    assert_eq!(campo(ui, &c).0, "");
    assert!(!c.btnEnviar.visible(ui), "o campo vazio, sem o enviar");
}

#[test]
fn sem_a_area_do_sistema_o_campo_cola_sozinho_e_o_shift_insert_tambem() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let aylis = AreaDoAylis::default();
    ui.services_mut().clipboard = Some(Box::new(aylis.clone()));
    let (janela, c) = abrir_o_chat(ui, &nucleo);

    // O Ctrl+V é o do campo (o Aylis só cola texto, sem cercar o código).
    aylis.set_text_para_o_teste("const a = 1;\nconst b = 2;");
    ctrl_v(ui, janela);
    ui.update_layout();
    assert_eq!(campo(ui, &c).0, "const a = 1;\nconst b = 2;");
    // O Shift+Insert, que o campo não conhece, vira o Ctrl+V dele.
    aylis.set_text_para_o_teste(" fim");
    shift_insert(ui, janela);
    assert!(
        esperar(ui, |ui| campo(ui, &c).0 == "const a = 1;\nconst b = 2; fim"),
        "{:?}",
        campo(ui, &c)
    );
    // O "Colar" do menu, com o texto da área do Aylis.
    clique_direito_no_campo(ui, janela, &c);
    assert_eq!(itens(ui, &c)[2], ("Colar", true));
    escolher(ui, janela, &c, "Colar");
    assert_eq!(campo(ui, &c).0, "const a = 1;\nconst b = 2; fim fim");
}

/// A junção da rodada 3 (o colar da 4.15 e a gravação de voz da 4.9 no mesmo campo e na mesma
/// barra): com a barra da gravação no lugar do campo, o Ctrl+V e o Shift+Insert não leem a área nem
/// põem nada no campo ou na faixa; o "Descartar" devolve o campo, e o colar com o campo vazio troca
/// o "Gravar áudio" pelo "Enviar", como o digitado e o "Anexar" (o texto e os arquivos).
#[test]
fn o_colar_troca_o_gravar_pelo_enviar_e_nao_entra_com_a_barra_da_gravacao() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let area = Arc::new(AreaFalsa::default());
    colar::usar_a_area(ui, area.clone());
    let microfone = MicrofoneFalso::novo();
    usar_na_gravacao(
        ui,
        ConfigDaGravacao {
            microfone: Arc::new(microfone.clone()),
            pasta: pasta.path().join("gravacoes"),
            intervalo_do_aviso: Duration::from_secs(3600),
        },
    );
    let (janela, c) = abrir_o_chat(ui, &nucleo);
    assert!(
        esperar(ui, |ui| c.btnGravar.visible(ui) && !c.btnEnviar.visible(ui)),
        "o campo vazio, com o \"Gravar áudio\""
    );

    // A barra da gravação (o Enter no botão: já travada) toma o lugar do campo: o colar não entra.
    assert!(ui.click(c.btnGravar.id));
    ui.process_posted();
    ui.update_layout();
    assert!(
        barra_a_mostra(ui) && !c.memMensagem.visible(ui),
        "a barra no lugar do campo"
    );
    assert!(microfone.aberto());
    assert!(!ui.set_focus(c.memMensagem.id), "o campo escondido não pega o foco");
    area.copiar(Colado::Texto("reunião às 15h".into()));
    ctrl_v(ui, janela);
    shift_insert(ui, janela);
    um_tempo(ui);
    assert_eq!(area.leituras(), 0, "com a barra, a área nem é lida");
    assert_eq!(campo(ui, &c).0, "", "nada no campo escondido");
    assert!(nomes_na_faixa(ui, &c).is_empty(), "nada na faixa");
    assert!(barra_a_mostra(ui) && microfone.aberto(), "a gravação segue");

    // O "Descartar" devolve o campo, e o texto colado troca o "Gravar áudio" pelo "Enviar".
    let g = barra(ui).expect("a barra da gravação");
    assert!(ui.click(g.btnDescartarGravacao.id));
    ui.process_posted();
    ui.update_layout();
    assert!(!barra_a_mostra(ui) && c.memMensagem.visible(ui) && !microfone.aberto());
    assert!(
        esperar(ui, |ui| ui.focused(janela) == Some(c.memMensagem.id)),
        "o campo volta com o foco"
    );
    ctrl_v(ui, janela);
    assert!(
        esperar(ui, |ui| campo(ui, &c).0 == "reunião às 15h"),
        "{:?}",
        campo(ui, &c)
    );
    assert_eq!(area.leituras(), 1);
    assert!(
        c.btnEnviar.visible(ui) && !c.btnGravar.visible(ui),
        "com o texto colado, o \"Enviar\""
    );
    c.memMensagem.set_text(ui, "");
    ui.process_posted();
    assert!(c.btnGravar.visible(ui) && !c.btnEnviar.visible(ui));

    // Os arquivos colados também.
    let [foto, pdf] = dois_arquivos(pasta.path());
    area.copiar(Colado::Arquivos(vec![foto, pdf]));
    ctrl_v(ui, janela);
    assert!(
        esperar(ui, |ui| nomes_na_faixa(ui, &c)
            == ["foto da equipe.png", "contrato.pdf"]),
        "os dois na faixa: {:?}",
        nomes_na_faixa(ui, &c)
    );
    assert!(
        c.btnEnviar.visible(ui) && !c.btnGravar.visible(ui),
        "com os arquivos na faixa, o \"Enviar\""
    );
    assert_eq!(microfone.aberturas(), 1, "o microfone só abriu pela barra");
    assert!(servidor.recebidas_em("PUT", "/api/mensagem").is_empty(), "nada enviado");
    assert!(servidor.recebidas_em("PUT", "/api/anexo").is_empty(), "nada subiu");
}

impl AreaDoAylis {
    fn set_text_para_o_teste(&self, texto: &str) {
        *self.0.borrow_mut() = Some(texto.to_owned());
    }
}

fn pasta_das_fotos() -> PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// A foto do menu do campo aberto, com o texto selecionado e algo para colar, desenhada pelo
/// renderizador da janela, fora da tela, com os servidores falsos. Não roda com os outros
/// testes: `cargo test -p conversa --test colar foto -- --ignored`.
#[test]
#[ignore = "gera a foto em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn foto_do_menu_do_campo() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    let area = Arc::new(AreaFalsa::new(Colado::Texto("reunião às 15h".into())));
    colar::usar_a_area(&mut h.ui, area);
    let (janela, c) = abrir_o_chat(&mut h.ui, &nucleo);
    ctrl_v(&mut h.ui, janela);
    assert!(esperar(&mut h.ui, |ui| campo(ui, &c).0 == "reunião às 15h"));
    teclar(&mut h.ui, janela, Key::Char('a'), true, false);
    clique_direito_no_campo(&mut h.ui, janela, &c);
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    for _ in 0..20 {
        h.ui.process_posted();
        h.settle();
        std::thread::sleep(Duration::from_millis(5));
    }
    let _ = h.render_png();
    h.advance(1.0);
    let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
    std::fs::write(fotos.join("menu-do-campo.png"), png).expect("a foto gravada");
}
