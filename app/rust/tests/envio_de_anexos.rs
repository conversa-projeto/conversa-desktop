//! Teste da 4.2 (`TODO.md`, FC-400, ANX-02; W `composables/useUploadProgress.ts` e
//! `components/UploadIndicador.vue`, o `beforeunload` do `App.vue`): o envio dos arquivos na tela,
//! no chat sem janela de verdade, com o banco em memória e o servidor, o armazenamento e o socket
//! falsos (nada sai da máquina; os arquivos ficam numa pasta temporária).
//!
//! - a minha com arquivos mostra a barra embaixo da bolha, com a fração que já subiu ("50%" com o
//!   primeiro de dois arquivos iguais no tamanho), à direita como a bolha e só nela; quando a
//!   mensagem vai, a barra some;
//! - fechar o app com arquivo subindo pergunta antes: "Manter aberto" esconde a janela, e o
//!   envio continua; "Sair agora" fecha. Com o "fechar para a bandeja" ligado, o X só
//!   esconde, sem perguntar; o "Sair do Conversa" da bandeja pergunta.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, EventArgs, RectF, Ui, WindowCommand};
use conversa::componentes::dialogos;
use conversa::generated::{
    FrmChatComponents, FrmConfirmacao, FrmConfirmacaoComponents, FrmPrincipal, Label, Layout, ProgressBar,
};
use conversa::telas::chat::ligacao as chat;
use conversa::telas::principal::ligacao::MENU_SAIR;
use conversa_banco::Banco;
use conversa_dados::{AnexoLocal, ConfigDoEnvio, ConfigDoNucleo, Nucleo, resumir};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{AnexosFalsos, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-do-envio-de-anexos";
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// A Ana, a conta da sessão.
const EU: i64 = 7;
/// O tamanho de cada arquivo do teste (dois pedaços do envio).
const TAMANHO: usize = 128 * 1024;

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

/// O `PUT /anexo` deste identificador demora (o primeiro só): o envio fica parado com o que já
/// subiu.
type Segurar = Arc<Mutex<Option<(String, Duration)>>>;

/// O servidor falso: a lista da *fixture*, os contatos, a direta 42 com a mensagem do Bruno, os
/// anexos e o armazenamento ([`AnexosFalsos`]) e o `PUT /mensagem`, que aceita.
struct Servidor {
    http: ServidorHttpFalso,
    anexos: AnexosFalsos,
    segurar: Segurar,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let anexos = AnexosFalsos::novo(&http);
        let segurar = Segurar::default();
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        let mensagens = Arc::new(Mutex::new(vec![mensagem(1, 8, "Bruno", "Oi, Ana!")]));
        http.despachar({
            let anexos = anexos.clone();
            let segurar = Arc::clone(&segurar);
            move |r| {
                if r.metodo == "PUT" && r.caminho() == "/api/anexo" {
                    let mut segurar = segurar.lock().unwrap_or_else(PoisonError::into_inner);
                    let deste = segurar
                        .as_ref()
                        .is_some_and(|(id, _)| r.corpo_texto().is_some_and(|c| c.contains(id.as_str())));
                    if deste && let Some((_, atraso)) = segurar.take() {
                        return anexos.responder(r).map(|resposta| resposta.com_atraso(atraso));
                    }
                }
                if let Some(resposta) = anexos.responder(r) {
                    return Some(resposta);
                }
                match (r.metodo.as_str(), r.caminho()) {
                    ("PUT", "/api/mensagem") => {
                        let mut mensagens = mensagens.lock().unwrap_or_else(PoisonError::into_inner);
                        let id = 500 + mensagens.len() as i64;
                        mensagens.push(mensagem(id, EU, "Ana", "Os relatórios"));
                        Some(RespostaFalsa::json(
                            200,
                            &format!(
                                r#"{{"id":{id},"usuario_id":{EU},"conversa_id":{DIRETA},"inserida":"2026-11-14T14:00:01.000Z","alterada":null,"visivel_em":null,"excluida_em":null,"excluida_por":null,"mensagem_referencia":null}}"#
                            ),
                        ))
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
            }
        });
        Self { http, anexos, segurar }
    }

    /// O `PUT /anexo` do arquivo `caminho` vai demorar `atraso`.
    fn segurar(&self, caminho: &Path, atraso: Duration) {
        let (identificador, _) = resumir(caminho).expect("o resumo do arquivo");
        *self.segurar.lock().unwrap_or_else(PoisonError::into_inner) = Some((identificador, atraso));
    }
}

/// Uma mensagem de texto da direta, no formato do `GET /mensagens`.
fn mensagem(id: i64, remetente_id: i64, nome: &str, texto: &str) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "remetente_id": remetente_id,
        "remetente": nome,
        "conversa_id": DIRETA,
        "inserida": "2026-11-14T14:00:01.000Z",
        "recebida": true,
        "visualizada": true,
        "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": texto}],
    })
}

/// O núcleo com o banco em memória, o servidor e o socket falsos e a sessão da Ana (7). A fila
/// espera uma hora para tentar de novo (nada repete sozinho no meio do teste).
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
            envio: ConfigDoEnvio {
                primeira_espera: Duration::from_secs(3600),
                espera_maxima: Duration::from_secs(3600),
            },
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

/// Desliga o "fechar para a bandeja" nas preferências da `pasta` (antes de montar o núcleo).
fn sem_fechar_para_a_bandeja(pasta: &Path) {
    PreferenciasStore::abrir(pasta.join("preferencias.json"))
        .expect("preferências")
        .alterar(|p| p.fechar_para_a_bandeja = false)
        .expect("grava");
}

/// Dois arquivos do mesmo tamanho e de bytes diferentes na `pasta`.
fn dois_arquivos(pasta: &Path) -> [PathBuf; 2] {
    ["relatorio-1.pdf", "relatorio-2.pdf"].map(|nome| {
        let caminho = pasta.join(nome);
        let semente = nome.len() as u8 + nome.as_bytes()[10];
        let bytes: Vec<u8> = (0..TAMANHO).map(|i| (i as u8).wrapping_mul(31) ^ semente).collect();
        std::fs::write(&caminho, bytes).expect("o arquivo do teste");
        caminho
    })
}

/// A mensagem com os dois arquivos na fila (a 4.3 põe pela tela; aqui, direto no envio).
fn mandar_com_anexos(rt: &tokio::runtime::Runtime, nucleo: &Nucleo, arquivos: &[PathBuf]) {
    let anexos = arquivos
        .iter()
        .map(|c| AnexoLocal::descrever(c, false).expect("descreve"))
        .collect();
    let envio = nucleo.envio().expect("com o banco, a fila").clone();
    rt.block_on(envio.enviar_com_anexos(DIRETA, "Os relatórios", anexos))
        .expect("na fila");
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

/// A janela principal aberta e o chat da direta, com a mensagem do Bruno à mostra.
fn abrir_o_chat(ui: &mut Ui, nucleo: &Nucleo) -> (ComponentId, FrmChatComponents) {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(esperar(ui, |ui| quantas(ui, &c) == 1), "a mensagem do Bruno");
    (principal, c)
}

fn quantas(ui: &Ui, c: &FrmChatComponents) -> usize {
    usize::try_from(c.lstMensagens.item_count(ui)).unwrap_or(0)
}

/// A barra do envio na linha do item `i`: o número e o valor dela, se está à mostra.
fn barra(ui: &Ui, c: &FrmChatComponents, i: usize) -> Option<(String, f64)> {
    let lista = c.lstMensagens.id;
    let linha = Layout {
        id: VirtualList::part(ui, lista, i, c.lytEnvioPropria.id)?,
    };
    let numero = Label {
        id: VirtualList::part(ui, lista, i, c.lblEnvioPropria.id)?,
    };
    let valor = ProgressBar {
        id: VirtualList::part(ui, lista, i, c.prgEnvioPropria.id)?,
    };
    linha.visible(ui).then(|| (numero.text(ui), valor.value(ui)))
}

fn lugar(ui: &Ui, id: ComponentId) -> RectF {
    ui.absolute_rect(id).expect("o controle tem lugar")
}

/// Os pedidos à janela `form` desde a última olhada.
fn pedidos(ui: &mut Ui, form: ComponentId) -> Vec<WindowCommand> {
    ui.take_window_commands()
        .into_iter()
        .filter(|&(f, _)| f == form)
        .map(|(_, c)| c)
        .collect()
}

/// A confirmação aberta, com os componentes dela.
fn confirmacao(ui: &mut Ui) -> (ComponentId, FrmConfirmacaoComponents) {
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_some()), "a confirmação abre");
    let form = dialogos::aberto(ui).expect("a confirmação");
    (
        form,
        FrmConfirmacao::components_of(ui, form).expect("os componentes da confirmação"),
    )
}

/// Espera a fila ter a mensagem com o primeiro arquivo enviado e o segundo parado no `PUT /anexo`.
fn ate_a_metade(ui: &mut Ui, c: &FrmChatComponents) {
    assert!(
        esperar(ui, |ui| quantas(ui, c) == 2
            && barra(ui, c, 1).is_some_and(|(n, _)| n == "50%")),
        "a barra na metade: {:?}",
        barra(ui, c, 1)
    );
}

#[test]
fn a_barra_do_envio_aparece_embaixo_da_minha_anda_e_some_quando_ela_vai() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (_principal, c) = abrir_o_chat(ui, &nucleo);
    assert_eq!(barra(ui, &c, 0), None, "a do Bruno não tem barra");

    // O segundo arquivo para no `PUT /anexo` por 3 s: a barra fica com o primeiro, a metade.
    let arquivos = dois_arquivos(pasta.path());
    servidor.segurar(&arquivos[1], Duration::from_secs(3));
    mandar_com_anexos(&rt, &nucleo, &arquivos);
    ate_a_metade(ui, &c);
    let (numero, valor) = barra(ui, &c, 1).expect("a barra");
    assert_eq!(numero, "50%");
    assert!((valor - 50.0).abs() < 0.01, "o valor da barra: {valor}");
    assert_eq!(barra(ui, &c, 0), None, "só a minha com arquivos tem a barra");
    // Embaixo da bolha, sem cobri-la, e com a borda direita na da bolha (a coluna do status fica
    // ao lado das duas).
    let bolha = lugar(
        ui,
        VirtualList::part(ui, c.lstMensagens.id, 1, c.pnlBolhaPropria.id).expect("a bolha"),
    );
    let linha = lugar(
        ui,
        VirtualList::part(ui, c.lstMensagens.id, 1, c.lytEnvioPropria.id).expect("a linha da barra"),
    );
    assert!(
        linha.y >= bolha.y + bolha.height - 0.5,
        "a barra embaixo: {bolha:?} {linha:?}"
    );
    assert!(
        (linha.x + linha.width - (bolha.x + bolha.width)).abs() < 1.0,
        "a barra à direita como a bolha: {bolha:?} {linha:?}"
    );

    // O segundo sobe, a mensagem vai, e a barra some (a real no lugar, sem barra).
    assert!(
        esperar(ui, |_| servidor.http.recebidas_em("PUT", "/api/mensagem").len() == 1),
        "a mensagem foi"
    );
    assert!(
        esperar(ui, |ui| quantas(ui, &c) == 2 && barra(ui, &c, 1).is_none()),
        "a barra sumiu: {:?}",
        barra(ui, &c, 1)
    );
    assert_eq!(servidor.anexos.envios(), 2, "cada arquivo subiu uma vez");
    assert!(
        nucleo.envio().expect("a fila").progresso().borrow().is_empty(),
        "nada mais subindo"
    );
}

#[test]
fn fechar_com_arquivo_subindo_pergunta_e_manter_aberto_esconde_a_janela() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    sem_fechar_para_a_bandeja(pasta.path());
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &nucleo);
    let arquivos = dois_arquivos(pasta.path());
    servidor.segurar(&arquivos[1], Duration::from_secs(60));
    mandar_com_anexos(&rt, &nucleo, &arquivos);
    ate_a_metade(ui, &c);
    let _ = pedidos(ui, principal);

    // O X (o "fechar para a bandeja" desligado): a pergunta, e a janela continua.
    assert!(!ui.close(principal), "com arquivo subindo, o X não fecha");
    assert!(ui.is_open(principal));
    assert!(!ui.close_requested());
    let (dialogo, d) = confirmacao(ui);
    assert_eq!(d.lblTitulo.text(ui), "Há arquivos sendo enviados");
    assert_eq!(
        d.lblMensagem.text(ui),
        "Se o Conversa fechar agora, o envio para no meio, e os arquivos que não terminaram podem não chegar. Aberto, ele fica na bandeja até o envio terminar."
    );
    assert_eq!(d.btnConfirmar.text(ui), "Sair agora");
    assert_eq!(d.btnCancelar.text(ui), "Manter aberto");
    assert_eq!(d.btnConfirmar.style(ui), "danger", "sair no meio do envio é a perigosa");

    // "Manter aberto": a janela some, e o app e o envio seguem.
    assert!(ui.click(d.btnCancelar.id));
    assert!(esperar(ui, |ui| !ui.is_open(dialogo)), "a confirmação fecha");
    assert!(
        pedidos(ui, principal).contains(&WindowCommand::Hide),
        "a janela vai para a bandeja"
    );
    assert!(ui.is_open(principal));
    assert!(!ui.close_requested(), "o app segue");
    assert_eq!(
        barra(ui, &c, 1).map(|(n, _)| n).as_deref(),
        Some("50%"),
        "e o envio também"
    );

    // O "Sair do Conversa" da bandeja também pergunta; "Sair agora" fecha.
    let bandeja = FrmPrincipal::components(ui).expect("principal").trayIcone.id;
    ui.fire(bandeja, "on_menu", &EventArgs::Text(MENU_SAIR.into()));
    assert!(ui.is_open(principal), "o Sair do Conversa pergunta antes");
    assert!(
        pedidos(ui, principal).contains(&WindowCommand::Show),
        "a janela volta com a pergunta"
    );
    let (_, d) = confirmacao(ui);
    assert!(ui.click(d.btnConfirmar.id));
    assert!(esperar(ui, |ui| !ui.is_open(principal)), "Sair agora fecha");
    assert!(ui.close_requested(), "e encerra o app");
}

#[test]
fn com_a_bandeja_ligada_o_x_so_esconde_mesmo_com_arquivo_subindo() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c) = abrir_o_chat(ui, &nucleo);
    let arquivos = dois_arquivos(pasta.path());
    servidor.segurar(&arquivos[1], Duration::from_secs(60));
    mandar_com_anexos(&rt, &nucleo, &arquivos);
    ate_a_metade(ui, &c);
    let _ = pedidos(ui, principal);

    // O X esconde na bandeja (o app não fecha): nada a perguntar.
    assert!(!ui.close(principal));
    assert_eq!(pedidos(ui, principal), [WindowCommand::Hide]);
    ui.process_posted();
    assert_eq!(dialogos::aberto(ui), None, "sem pergunta: o envio continua");
    assert!(!ui.close_requested());

    // O "Sair do Conversa" pergunta; o Esc é o "Manter aberto".
    let bandeja = FrmPrincipal::components(ui).expect("principal").trayIcone.id;
    ui.fire(bandeja, "on_menu", &EventArgs::Text(MENU_SAIR.into()));
    let (dialogo, _) = confirmacao(ui);
    ui.key_down(
        dialogo,
        aylis::core::KeyEvent {
            key: aylis::core::Key::Escape,
            ..aylis::core::KeyEvent::default()
        },
    );
    assert!(esperar(ui, |ui| !ui.is_open(dialogo)), "o Esc fecha a pergunta");
    assert!(pedidos(ui, principal).contains(&WindowCommand::Hide));
    assert!(ui.is_open(principal) && !ui.close_requested(), "o app segue");
}

fn pasta_das_fotos() -> PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// As fotos do envio (a barra embaixo da minha, na metade, e a pergunta ao fechar), desenhadas
/// pelo renderizador da janela, fora da tela, com os servidores falsos (para a comparação visual,
/// 👤). Não roda com os outros testes: `cargo test -p conversa --test envio_de_anexos fotos --
/// --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_do_envio() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    sem_fechar_para_a_bandeja(pasta.path());
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    let (principal, c) = abrir_o_chat(&mut h.ui, &nucleo);
    let arquivos = dois_arquivos(pasta.path());
    servidor.segurar(&arquivos[1], Duration::from_secs(60));
    mandar_com_anexos(&rt, &nucleo, &arquivos);
    ate_a_metade(&mut h.ui, &c);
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
    foto(&mut h, "envio-na-bolha.png");
    assert!(!h.ui.close(principal));
    let (dialogo, _) = confirmacao(&mut h.ui);
    h.set_form(dialogo);
    foto(&mut h, "envio-fechar.png");
}
