//! Teste da 4.2 e da 4.3 (`TODO.md`, FC-400, ANX-02, FC-401, ANX-01; W
//! `composables/useUploadProgress.ts`, `components/UploadIndicador.vue`, o `beforeunload` do
//! `App.vue` e o `inserirArquivos` do `MessageInput.vue`; K `FilaAnexos`): o envio dos arquivos na
//! tela, no chat sem janela de verdade, com o banco em memória e o servidor, o armazenamento, o
//! socket e o diálogo de arquivo falsos (nada sai da máquina; os arquivos ficam numa pasta
//! temporária).
//!
//! - a minha com arquivos mostra a barra embaixo da bolha, com a fração que já subiu ("50%" com o
//!   primeiro de dois arquivos iguais no tamanho), à direita como a bolha e só nela; quando a
//!   mensagem vai, a barra some;
//! - fechar o app com arquivo subindo pergunta antes: "Manter aberto" esconde a janela, e o
//!   envio continua; "Sair agora" fecha. Com o "fechar para a bandeja" ligado, o X só
//!   esconde, sem perguntar; o "Sair do Conversa" da bandeja pergunta;
//! - o "Anexar", à esquerda do campo, abre o diálogo com vários arquivos de uma vez; eles entram
//!   na faixa acima do campo, na ordem, com a miniatura da imagem (ou o ícone do tipo), o nome, o
//!   tamanho e o "Remover"; o repetido não entra de novo; o texto e os arquivos vão numa mensagem
//!   só, o texto primeiro e os arquivos na ordem da faixa; só arquivos também vão, pelo Enter;
//! - o tipo sem a permissão fica de fora, com o texto do web, e sem nenhum tipo o "Anexar" some.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::controls::{ImageView, VirtualList};
use aylis::core::platform::{FileDialogOptions, FileDialogService};
use aylis::core::{ComponentId, EventArgs, Key, KeyEvent, Modifiers, RectF, Ui, WindowCommand};
use conversa::componentes::dialogos;
use conversa::generated::ButtonStyle;
use conversa::generated::MemoStyle;
use conversa::generated::{
    Button, FlowLayout, FrmChatComponents, FrmConfirmacao, FrmConfirmacaoComponents, FrmPrincipal, Icon, Image, Label,
    Layout, Panel, ProgressBar,
};
use conversa::telas::chat::RecusaDosAnexos;
use conversa::telas::chat::ligacao as chat;
use conversa::telas::principal::ligacao::MENU_SAIR;
use conversa_banco::Banco;
use conversa_dados::{AnexoLocal, ConfigDoEnvio, ConfigDoNucleo, Nucleo, resumir};
use conversa_modelo::codigo_no_campo::CodigoNoCampo;
use conversa_modelo::permissoes::codigo;
use conversa_modelo::tipo_de_anexo::formatar_tamanho;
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
/// As pastas da direta no `GET /pastas` (a foto da junção): uma minha, vermelha, e uma que o Bruno
/// compartilhou, na cor padrão.
const PASTAS_DA_DIRETA: &str = r##"[
    {"id":1,"conversa_id":42,"dono_id":7,"nome":"Trabalho","cor":"#ef4444","compartilhada":false,"mensagens":1},
    {"id":2,"conversa_id":42,"dono_id":8,"nome":"Receitas","cor":"","compartilhada":true,"mensagens":1}
]"##;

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
    /// As permissões do `GET /usuario/permissoes` (4.3); `None`: o núcleo não as lê, e tudo pode.
    codigos: Codigos,
    /// As mensagens da direta, que o `GET /mensagens` devolve.
    mensagens: Arc<Mutex<Vec<serde_json::Value>>>,
    /// Com as pastas da direta no `GET /pastas` (a foto da junção da 3.22 com a 4.2).
    com_pastas: Arc<AtomicBool>,
}

/// As permissões que o servidor falso devolve.
type Codigos = Arc<Mutex<Option<Vec<&'static str>>>>;

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let anexos = AnexosFalsos::novo(&http);
        let segurar = Segurar::default();
        let codigos = Codigos::default();
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        let mensagens = Arc::new(Mutex::new(vec![mensagem(1, 8, "Bruno", "Oi, Ana!")]));
        let com_pastas = Arc::new(AtomicBool::new(false));
        http.despachar({
            let anexos = anexos.clone();
            let segurar = Arc::clone(&segurar);
            let codigos = Arc::clone(&codigos);
            let mensagens = Arc::clone(&mensagens);
            let com_pastas = Arc::clone(&com_pastas);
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
                    ("GET", "/api/pastas")
                        if com_pastas.load(Ordering::SeqCst) && r.parametro("conversa").as_deref() == Some("42") =>
                    {
                        Some(RespostaFalsa::json(200, PASTAS_DA_DIRETA))
                    }
                    ("POST", "/api/conversa/digitando") => Some(RespostaFalsa::json(200, "{}")),
                    ("GET", "/api/usuario/permissoes") => codigos
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .as_ref()
                        .map(|lista| RespostaFalsa::json(200, &serde_json::to_string(lista).expect("json"))),
                    ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                    ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                    ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                    _ => sincronizacao_vazia(r),
                }
            }
        });
        Self {
            http,
            anexos,
            segurar,
            codigos,
            mensagens,
            com_pastas,
        }
    }

    /// A direta com as pastas (antes de montar o núcleo): a mensagem do Bruno na "Trabalho" e na
    /// "Receitas", e o `GET /pastas` com as duas.
    fn com_pastas(&self) {
        self.com_pastas.store(true, Ordering::SeqCst);
        let mut mensagens = self.mensagens.lock().unwrap_or_else(PoisonError::into_inner);
        mensagens[0]["pastas"] = serde_json::json!([1, 2]);
    }

    /// As permissões da conta (antes de montar o núcleo, que então as lê).
    fn permitir(&self, lista: &[&'static str]) {
        *self.codigos.lock().unwrap_or_else(PoisonError::into_inner) = Some(lista.to_vec());
    }

    fn com_permissoes(&self) -> bool {
        self.codigos.lock().unwrap_or_else(PoisonError::into_inner).is_some()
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
            ler_as_permissoes: servidor.com_permissoes(),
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
    assert_eq!(
        d.btnConfirmar.style(ui),
        ButtonStyle::Danger,
        "sair no meio do envio é a perigosa"
    );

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

/// As bolinhas das pastas à mostra na mensagem do Bruno, o item `i` da lista (3.22).
fn marcas_na_linha(ui: &Ui, c: &FrmChatComponents, i: usize) -> usize {
    let lista = c.lstMensagens.id;
    let parte = |modelo: ComponentId| VirtualList::part(ui, lista, i, modelo);
    let Some(lugar) = parte(c.lytPastasOutro.id) else {
        return 0;
    };
    if !(FlowLayout { id: lugar }).visible(ui) {
        return 0;
    }
    [c.pnlMarcaOutro1.id, c.pnlMarcaOutro2.id, c.pnlMarcaOutro3.id]
        .into_iter()
        .filter(|&modelo| parte(modelo).is_some_and(|id| (Panel { id }).visible(ui)))
        .count()
}

/// A foto da junção dos lotes da rodada de 2026-11-14 (registro `2026-11-14-10`): no mesmo chat,
/// a mensagem do Bruno em duas pastas, com as bolinhas ao lado da bolha (3.22, lote A), e a minha
/// com os arquivos subindo, com a barra embaixo (4.2, lote B). Não roda com os outros testes:
/// `cargo test -p conversa --test envio_de_anexos foto_das_pastas -- --ignored`.
#[test]
#[ignore = "gera a foto em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn foto_das_pastas_com_o_envio() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    servidor.com_pastas();
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    sem_fechar_para_a_bandeja(pasta.path());
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    let (_, c) = abrir_o_chat(&mut h.ui, &nucleo);
    assert!(
        esperar(&mut h.ui, |ui| marcas_na_linha(ui, &c, 0) == 2),
        "as duas bolinhas na mensagem do Bruno"
    );
    let arquivos = dois_arquivos(pasta.path());
    servidor.segurar(&arquivos[1], Duration::from_secs(60));
    mandar_com_anexos(&rt, &nucleo, &arquivos);
    ate_a_metade(&mut h.ui, &c);
    assert_eq!(marcas_na_linha(&h.ui, &c, 0), 2, "as bolinhas continuam com a barra");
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
    std::fs::write(fotos.join("pastas-e-envio.png"), png).expect("a foto gravada");
}

// ---------------------------------------------------------------------------------------------
// 4.3: anexar arquivos pelo campo (FC-401, ANX-01).
// ---------------------------------------------------------------------------------------------

/// O diálogo de arquivo do sistema, falso: devolve as escolhas postas pelo teste, na ordem (sem
/// escolha, o cancelar), e guarda o que cada abertura pediu.
#[derive(Clone, Default)]
struct DialogoFalso {
    escolhas: Arc<Mutex<VecDeque<Vec<String>>>>,
    pedidos: Arc<Mutex<Vec<FileDialogOptions>>>,
}

impl DialogoFalso {
    fn instalar(ui: &mut Ui) -> Self {
        let dialogo = Self::default();
        ui.services_mut().file_dialogs = Some(Box::new(dialogo.clone()));
        dialogo
    }

    fn escolher(&self, caminhos: &[&Path]) {
        let escolha = caminhos.iter().map(|c| c.display().to_string()).collect();
        self.escolhas.lock().expect("as escolhas").push_back(escolha);
    }

    fn pedidos(&self) -> Vec<FileDialogOptions> {
        self.pedidos.lock().expect("os pedidos").clone()
    }
}

impl FileDialogService for DialogoFalso {
    fn show(&mut self, options: FileDialogOptions, done: Box<dyn FnOnce(Vec<String>) + Send>) {
        self.pedidos.lock().expect("os pedidos").push(options);
        let escolha = self
            .escolhas
            .lock()
            .expect("as escolhas")
            .pop_front()
            .unwrap_or_default();
        done(escolha);
    }
}

/// Uma foto (o ícone do app, PNG de 256×256), um PDF de 3,5 KB e um vídeo MP4 de 2 MB na `pasta`.
fn tres_arquivos(pasta: &Path) -> [PathBuf; 3] {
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
    let filme = pasta.join("filme.mp4");
    let mut bytes = b"\0\0\0\x18ftypisom\0\0\0\0isomiso2".to_vec();
    bytes.resize(2 * 1024 * 1024, 7);
    std::fs::write(&filme, bytes).expect("o vídeo do teste");
    [foto, pdf, filme]
}

/// O cartão de um arquivo na faixa do campo, como a pessoa vê.
#[derive(Debug, PartialEq, Eq)]
struct Cartao {
    nome: String,
    tamanho: String,
    /// A miniatura à mostra, com a imagem.
    miniatura: bool,
    /// O ícone à mostra, sem a miniatura.
    icone: Option<String>,
    /// A dica do "Remover".
    remover: String,
}

impl Cartao {
    fn com_miniatura(nome: &str, tamanho: &str) -> Self {
        Self {
            nome: nome.into(),
            tamanho: tamanho.into(),
            miniatura: true,
            icone: None,
            remover: format!("Remover {nome}"),
        }
    }

    fn com_icone(nome: &str, tamanho: &str, icone: &str) -> Self {
        Self {
            icone: Some(icone.into()),
            miniatura: false,
            ..Self::com_miniatura(nome, tamanho)
        }
    }
}

/// Os cartões dos arquivos no campo (o campo rico: as peças, na ordem do texto).
fn faixa(ui: &Ui, c: &FrmChatComponents) -> Vec<Cartao> {
    let pecas: Vec<ComponentId> = conversa::telas::chat::pecas::no_campo(ui, c.form.id)
        .into_iter()
        .filter(|p| matches!(p.tipo, conversa::telas::chat::pecas::TipoDaPeca::Arquivo(_)))
        .map(|p| p.componente)
        .collect();
    pecas
        .into_iter()
        .filter_map(|copia| {
            let parte = |modelo: ComponentId| {
                conversa::telas::chat::pecas::parte_da_copia(ui, c.pnlAnexoDoCampo.id, copia, modelo)
            };
            let imagem = parte(c.imgMiniaturaAnexo.id)?;
            let miniatura =
                Image { id: imagem }.visible(ui) && ui.get::<ImageView>(imagem).is_some_and(|i| i.picture().is_some());
            let icone = Icon {
                id: parte(c.icoAnexoDoCampo.id)?,
            };
            Some(Cartao {
                nome: Label {
                    id: parte(c.lblNomeAnexo.id)?,
                }
                .text(ui),
                tamanho: Label {
                    id: parte(c.lblTamanhoAnexo.id)?,
                }
                .text(ui),
                miniatura,
                icone: (!miniatura && icone.visible(ui)).then(|| icone.icon(ui)),
                remover: Button {
                    id: parte(c.btnRemoverAnexo.id)?,
                }
                .hint(ui),
            })
        })
        .collect()
}

fn nomes_na_faixa(ui: &Ui, c: &FrmChatComponents) -> Vec<String> {
    faixa(ui, c).into_iter().map(|cartao| cartao.nome).collect()
}

/// O corpo do `n`º `PUT /mensagem`.
fn mensagem_enviada(servidor: &Servidor, n: usize) -> serde_json::Value {
    let enviadas = servidor.http.recebidas_em("PUT", "/api/mensagem");
    serde_json::from_str(enviadas[n].corpo_texto().expect("o corpo")).expect("o corpo é JSON")
}

fn identificador(caminho: &Path) -> String {
    resumir(caminho).expect("o resumo do arquivo").0
}

#[test]
fn os_arquivos_escolhidos_entram_na_faixa_na_ordem_e_vao_com_o_texto() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let dialogo = DialogoFalso::instalar(ui);
    let (principal, c) = abrir_o_chat(ui, &nucleo);
    let [foto, pdf, filme] = tres_arquivos(pasta.path());

    // O "Anexar" fica dentro do campo, à esquerda; a faixa, escondida; o enviar, só com algo.
    assert!(c.btnAnexar.visible(ui));
    assert_eq!(c.btnAnexar.hint(ui), "Anexar");
    let (botao, campo) = (lugar(ui, c.btnAnexar.id), lugar(ui, c.memMensagem.id));
    assert!(
        botao.x >= campo.x && botao.x + botao.width <= campo.x + 44.0,
        "à esquerda do campo: {botao:?} em {campo:?}"
    );
    assert!(
        botao.y >= campo.y && botao.y + botao.height <= campo.y + campo.height,
        "dentro do campo: {botao:?} em {campo:?}"
    );
    assert!(faixa(ui, &c).is_empty());
    assert!(!c.btnEnviar.visible(ui));

    // O diálogo do sistema, com vários de uma vez e qualquer arquivo: os três entram na ordem,
    // a foto com a miniatura e os outros com o ícone do tipo.
    dialogo.escolher(&[&foto, &pdf, &filme]);
    assert!(anexar(ui, &c));
    let pedidos = dialogo.pedidos();
    assert_eq!(pedidos.len(), 1);
    assert!(pedidos[0].multiple && !pedidos[0].save);
    assert_eq!(pedidos[0].title, "Anexar arquivos");
    assert!(pedidos[0].filters.is_empty(), "qualquer arquivo");
    assert!(
        esperar(ui, |ui| faixa(ui, &c).first().is_some_and(|f| f.miniatura)),
        "a faixa com a miniatura: {:?}",
        faixa(ui, &c)
    );
    let da_foto = formatar_tamanho(std::fs::metadata(&foto).expect("a foto").len());
    assert_eq!(
        faixa(ui, &c),
        [
            Cartao::com_miniatura("foto da equipe.png", &da_foto),
            Cartao::com_icone("contrato.pdf", "3.5 KB", "material:picture_as_pdf"),
            Cartao::com_icone("filme.mp4", "2.0 MB", "material:play_circle"),
        ]
    );
    // Os arquivos ficam dentro do campo (o campo rico: cada um numa linha só dele), e o enviar
    // aparece sem texto (só arquivos também vão).
    let primeira = conversa::telas::chat::pecas::no_campo(ui, c.form.id)[0].componente;
    assert_eq!(ui.parent(primeira), Some(c.memMensagem.id), "a peça é do campo");
    let (na_tela, campo) = (lugar(ui, primeira), lugar(ui, c.memMensagem.id));
    assert!(
        na_tela.y >= campo.y - 0.5 && na_tela.x >= campo.x - 0.5,
        "a peça dentro do campo: {na_tela:?} {campo:?}"
    );
    assert!(c.btnEnviar.visible(ui), "só arquivos: o enviar aparece");

    // O "Remover" tira o PDF; escolher de novo o PDF e a foto põe só o PDF, no fim.
    let remover = conversa::telas::chat::pecas::partes_dos_arquivos(ui, c.form.id, c.btnRemoverAnexo.id)[1];
    assert!(ui.click(remover));
    assert!(
        esperar(ui, |ui| nomes_na_faixa(ui, &c) == ["foto da equipe.png", "filme.mp4"]),
        "o PDF saiu: {:?}",
        nomes_na_faixa(ui, &c)
    );
    dialogo.escolher(&[&pdf, &foto]);
    assert!(anexar(ui, &c));
    assert!(
        esperar(ui, |ui| nomes_na_faixa(ui, &c)
            == ["foto da equipe.png", "filme.mp4", "contrato.pdf"]),
        "o PDF no fim, sem repetir a foto: {:?}",
        nomes_na_faixa(ui, &c)
    );
    // Cancelar o diálogo não muda nada.
    assert!(anexar(ui, &c));
    ui.process_posted();
    assert_eq!(dialogo.pedidos().len(), 3);
    assert_eq!(nomes_na_faixa(ui, &c).len(), 3);
    assert!(!c.bnrErroCampo.visible(ui), "nada ficou de fora");

    // O texto e os três numa mensagem só, na ordem do campo: o texto no começo dele e os
    // arquivos na ordem em que entraram. O campo esvazia.
    ui.set_focus(c.memMensagem.id);
    ui.key_down(
        principal,
        KeyEvent {
            key: Key::Home,
            modifiers: Modifiers {
                ctrl: true,
                ..Modifiers::default()
            },
            ..KeyEvent::default()
        },
    );
    ui.process_posted();
    ui.text_input(principal, "Os três");
    ui.process_posted();
    assert!(ui.click(c.btnEnviar.id));
    assert!(
        esperar(ui, |ui| faixa(ui, &c).is_empty() && c.memMensagem.text(ui).is_empty()),
        "o campo esvazia"
    );
    assert!(!c.btnEnviar.visible(ui));
    assert!(
        esperar(ui, |_| servidor.http.recebidas_em("PUT", "/api/mensagem").len() == 1),
        "a mensagem foi"
    );
    assert_eq!(
        mensagem_enviada(&servidor, 0)["conteudos"],
        serde_json::json!([
            {"ordem": 1, "tipo": 1, "conteudo": "Os três"},
            {"ordem": 2, "tipo": 2, "conteudo": identificador(&foto)},
            {"ordem": 3, "tipo": 3, "conteudo": identificador(&filme)},
            {"ordem": 4, "tipo": 3, "conteudo": identificador(&pdf)},
        ])
    );
    assert_eq!(servidor.anexos.envios(), 3, "cada arquivo subiu uma vez");
}

#[test]
fn so_arquivos_vao_pelo_enter_com_o_campo_vazio_e_o_enter_vazio_nao_manda_nada() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let dialogo = DialogoFalso::instalar(ui);
    let (principal, c) = abrir_o_chat(ui, &nucleo);
    let [_, pdf, _] = tres_arquivos(pasta.path());
    let enter = |ui: &mut Ui| {
        ui.set_focus(c.memMensagem.id);
        ui.key_down(
            principal,
            KeyEvent {
                key: Key::Enter,
                ..KeyEvent::default()
            },
        );
        ui.process_posted();
    };

    // O Enter no campo vazio, sem arquivo, não manda nada.
    enter(ui);
    dialogo.escolher(&[&pdf]);
    assert!(anexar(ui, &c));
    assert!(esperar(ui, |ui| nomes_na_faixa(ui, &c) == ["contrato.pdf"]));
    assert!(servidor.http.recebidas_em("PUT", "/api/mensagem").is_empty());

    // Com o arquivo, o Enter manda só ele, na ordem 1.
    enter(ui);
    assert!(esperar(ui, |ui| faixa(ui, &c).is_empty()), "o campo esvazia");
    assert!(
        esperar(ui, |_| servidor.http.recebidas_em("PUT", "/api/mensagem").len() == 1),
        "a mensagem foi"
    );
    assert_eq!(
        mensagem_enviada(&servidor, 0)["conteudos"],
        serde_json::json!([{"ordem": 1, "tipo": 3, "conteudo": identificador(&pdf)}])
    );
    // E o Enter de novo, com tudo vazio, não manda outra.
    enter(ui);
    std::thread::sleep(Duration::from_millis(100));
    ui.process_posted();
    assert_eq!(servidor.http.recebidas_em("PUT", "/api/mensagem").len(), 1);
}

#[test]
fn sem_a_permissao_o_tipo_fica_de_fora_com_o_aviso_e_sem_nenhuma_o_mais_fica_com_o_codigo() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    servidor.permitir(&[codigo::ARQUIVO]);
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let dialogo = DialogoFalso::instalar(ui);
    let (_principal, c) = abrir_o_chat(ui, &nucleo);
    let [foto, pdf, filme] = tres_arquivos(pasta.path());
    assert!(
        esperar(ui, |_| nucleo.permissoes().de_uso().atual().carregou()),
        "as permissões vieram"
    );

    // Só arquivos: o "Anexar" fica; a foto e o vídeo ficam de fora, com o texto do web.
    assert!(c.btnAnexar.visible(ui));
    dialogo.escolher(&[&foto, &pdf, &filme]);
    assert!(anexar(ui, &c));
    assert!(esperar(ui, |ui| c.bnrErroCampo.visible(ui)), "o aviso");
    assert_eq!(
        c.bnrErroCampo.title(ui),
        "Você não tem permissão para enviar imagens, vídeos."
    );
    assert!(
        esperar(ui, |ui| nomes_na_faixa(ui, &c) == ["contrato.pdf"]),
        "só o PDF entra: {:?}",
        nomes_na_faixa(ui, &c)
    );

    // Sem nenhuma permissão de anexo, postagem, votação ou confirmação, o "+" fica, como no web
    // (GER-09, 2026-11-28), só com o "Código"; o campo não muda de estilo.
    servidor.permitir(&[codigo::REAGIR]);
    nucleo.definir_janela_visivel(false);
    nucleo.definir_janela_visivel(true);
    assert!(
        esperar(ui, |_| !nucleo.permissoes().de_uso().atual().algum_anexo()),
        "as permissões novas vieram"
    );
    assert!(
        esperar_o_mais(ui, &c, &["Código"]),
        "o \"+\" só com o Código: {:?}",
        itens_do_mais(ui, &c)
    );
    assert!(c.btnAnexar.visible(ui), "o \"+\" fica sem nenhuma permissão");
    assert_eq!(c.memMensagem.style(ui), MemoStyle::CampoMensagem);
    // E o "Arquivo" volta com um tipo.
    servidor.permitir(&[codigo::ARQUIVO]);
    nucleo.definir_janela_visivel(false);
    nucleo.definir_janela_visivel(true);
    assert!(
        esperar_o_mais(ui, &c, &["Arquivo", "Código"]),
        "o Arquivo volta: {:?}",
        itens_do_mais(ui, &c)
    );
    assert_eq!(c.memMensagem.style(ui), MemoStyle::CampoMensagem);

    // O texto do que passa de 1 GB, depois do das permissões (o Kotlin).
    assert_eq!(
        chat::texto_da_recusa(&RecusaDosAnexos {
            barrados: vec![codigo::AUDIO, codigo::ARQUIVO],
            grande: Some("backup.iso".into()),
        }),
        "Você não tem permissão para enviar áudios, arquivos. backup.iso passa de 1 GB e não pode ser enviado."
    );
}

/// O campo rico (ENV-21, ENV-28; W `blocosDoDocumento`): o texto, a foto no cursor, mais texto, o
/// código e a figurinha no meio, e o PDF no fim; o Backspace tira a peça antes do cursor como um
/// caractere, e o Ctrl+Z a devolve; o `PUT /mensagem` leva cada parte como um conteúdo, na ordem
/// do campo.
#[test]
fn o_campo_rico_manda_os_conteudos_na_ordem_do_campo() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let dialogo = DialogoFalso::instalar(ui);
    let (principal, c) = abrir_o_chat(ui, &nucleo);
    let [foto, pdf, _] = tres_arquivos(pasta.path());
    let form = c.form.id;
    let tecla = |ui: &mut Ui, key: Key, ctrl: bool| {
        ui.set_focus(c.memMensagem.id);
        let modifiers = Modifiers {
            ctrl,
            ..Modifiers::default()
        };
        ui.key_down(
            principal,
            KeyEvent {
                key,
                modifiers,
                ..KeyEvent::default()
            },
        );
        ui.key_up(
            principal,
            KeyEvent {
                key,
                modifiers,
                ..KeyEvent::default()
            },
        );
        ui.process_posted();
    };
    let escrever = |ui: &mut Ui, texto: &str| {
        ui.set_focus(c.memMensagem.id);
        ui.text_input(principal, texto);
        ui.process_posted();
    };

    escrever(ui, "Olha a foto:");
    dialogo.escolher(&[&foto]);
    assert!(anexar(ui, &c));
    assert!(
        esperar(ui, |ui| nomes_na_faixa(ui, &c) == ["foto da equipe.png"]),
        "a foto no campo"
    );
    escrever(ui, "e o código:");
    conversa::telas::chat::pecas::inserir_codigo(ui, form, CodigoNoCampo::new("rust", "fn main() {}"));
    conversa::telas::chat::pecas::inserir_figurinha(ui, form, "noto/fogo");
    ui.process_posted();
    dialogo.escolher(&[&pdf]);
    assert!(anexar(ui, &c));
    assert!(
        esperar(ui, |ui| nomes_na_faixa(ui, &c)
            == ["foto da equipe.png", "contrato.pdf"]),
        "o PDF no cursor, no fim: {:?}",
        nomes_na_faixa(ui, &c)
    );
    assert_eq!(
        conversa::telas::chat::pecas::no_campo(ui, form).len(),
        4,
        "a foto, o código, a figurinha e o PDF"
    );
    assert!(c.btnEnviar.visible(ui));

    // O Backspace tira o PDF (a peça antes do cursor), e o Ctrl+Z o devolve no lugar.
    tecla(ui, Key::Backspace, false);
    assert!(
        esperar(ui, |ui| nomes_na_faixa(ui, &c) == ["foto da equipe.png"]),
        "o Backspace tirou o PDF"
    );
    tecla(ui, Key::Char('z'), true);
    assert!(
        esperar(ui, |ui| nomes_na_faixa(ui, &c)
            == ["foto da equipe.png", "contrato.pdf"]),
        "o Ctrl+Z o devolveu"
    );

    // O Enter: cada parte um conteúdo, na ordem do campo; o campo esvazia.
    tecla(ui, Key::Enter, false);
    assert!(
        esperar(ui, |_| servidor.http.recebidas_em("PUT", "/api/mensagem").len() == 1),
        "a mensagem foi"
    );
    assert_eq!(
        mensagem_enviada(&servidor, 0)["conteudos"],
        serde_json::json!([
            {"ordem": 1, "tipo": 1, "conteudo": "Olha a foto:"},
            {"ordem": 2, "tipo": 2, "conteudo": identificador(&foto)},
            {"ordem": 3, "tipo": 1, "conteudo": "e o código:"},
            {"ordem": 4, "tipo": 1, "conteudo": "```rust\nfn main() {}\n```"},
            {"ordem": 5, "tipo": 7, "conteudo": "noto/fogo"},
            {"ordem": 6, "tipo": 3, "conteudo": identificador(&pdf)},
        ])
    );
    assert!(
        esperar(ui, |ui| conversa::telas::chat::pecas::no_campo(ui, form).is_empty()
            && c.memMensagem.text(ui).is_empty()),
        "o campo esvazia"
    );
    assert!(!c.btnEnviar.visible(ui));
}

/// Arrastar uma peça muda a ordem dela no campo (a fase 3 do campo rico; W o `draggable` das
/// peças): o PDF arrastado do fim para o começo do texto vai primeiro no `PUT /mensagem`.
#[test]
fn arrastar_uma_peca_muda_a_ordem_dela_no_envio() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let dialogo = DialogoFalso::instalar(ui);
    let (principal, c) = abrir_o_chat(ui, &nucleo);
    let [_, pdf, _] = tres_arquivos(pasta.path());
    ui.set_focus(c.memMensagem.id);
    ui.text_input(principal, "Segue o contrato");
    ui.process_posted();
    dialogo.escolher(&[&pdf]);
    assert!(anexar(ui, &c));
    assert!(esperar(ui, |ui| nomes_na_faixa(ui, &c) == ["contrato.pdf"]));
    let peca = conversa::telas::chat::pecas::no_campo(ui, c.form.id)[0].componente;
    assert!(
        esperar(ui, |ui| ui.absolute_rect(peca).is_some_and(|r| r.width > 0.0)),
        "a peça no lugar"
    );
    let (de, campo) = (
        ui.absolute_rect(peca).expect("a peça"),
        ui.absolute_rect(c.memMensagem.id).expect("o campo"),
    );
    // Do meio da peça até o começo da primeira linha do texto.
    let meio = aylis::core::PointF::new(de.x + de.width / 2.0, de.y + de.height / 2.0);
    let comeco = aylis::core::PointF::new(campo.x + 2.0, campo.y + 4.0);
    let botao = |p: aylis::core::PointF| aylis::core::PointerEvent {
        position: p,
        click_count: 1,
        ..Default::default()
    };
    ui.pointer_down(principal, botao(meio));
    ui.pointer_move(principal, botao(aylis::core::PointF::new(meio.x, meio.y - 10.0)));
    ui.pointer_move(principal, botao(comeco));
    ui.pointer_up(principal, botao(comeco));
    ui.process_posted();
    let ordem = |ui: &Ui| {
        ui.get::<aylis::controls::Memo>(c.memMensagem.id)
            .map(|m| {
                m.document()
                    .into_iter()
                    .map(|p| if p.object.is_empty() { p.text } else { "[pdf]".into() })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    };
    assert!(
        esperar(ui, |ui| ordem(ui) == ["[pdf]", "Segue o contrato"]),
        "o PDF foi para o começo: {:?}",
        ordem(ui)
    );
    ui.set_focus(c.memMensagem.id);
    ui.key_down(
        principal,
        KeyEvent {
            key: Key::Enter,
            ..KeyEvent::default()
        },
    );
    ui.process_posted();
    assert!(
        esperar(ui, |_| servidor.http.recebidas_em("PUT", "/api/mensagem").len() == 1),
        "a mensagem foi"
    );
    assert_eq!(
        mensagem_enviada(&servidor, 0)["conteudos"],
        serde_json::json!([
            {"ordem": 1, "tipo": 3, "conteudo": identificador(&pdf)},
            {"ordem": 2, "tipo": 1, "conteudo": "Segue o contrato"},
        ])
    );
}

/// A foto da faixa de anexos no campo (a foto, o PDF e o vídeo, com texto no campo), desenhada
/// pelo renderizador da janela, fora da tela, com os servidores falsos (para a comparação visual,
/// 👤). Não roda com os outros testes: `cargo test -p conversa --test envio_de_anexos foto_dos
/// -- --ignored`.
#[test]
#[ignore = "gera a foto em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn foto_dos_anexos_no_campo() {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    let dialogo = DialogoFalso::instalar(&mut h.ui);
    let (principal, c) = abrir_o_chat(&mut h.ui, &nucleo);
    let [foto, pdf, _] = tres_arquivos(pasta.path());
    // O campo rico: o texto, a foto e o PDF no meio, mais texto e o código.
    h.ui.set_focus(c.memMensagem.id);
    h.ui.text_input(principal, "Os arquivos da reunião:");
    h.ui.process_posted();
    dialogo.escolher(&[&foto, &pdf]);
    assert!(anexar(&mut h.ui, &c));
    assert!(esperar(&mut h.ui, |ui| faixa(ui, &c).len() == 2 && faixa(ui, &c)[0].miniatura));
    h.ui.set_focus(c.memMensagem.id);
    h.ui.text_input(principal, "e o script:");
    h.ui.process_posted();
    conversa::telas::chat::pecas::inserir_codigo(
        &mut h.ui,
        c.form.id,
        CodigoNoCampo::new("bash", "ls -la\necho pronto"),
    );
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
    std::fs::write(fotos.join("anexos-no-campo.png"), png).expect("a foto gravada");
}

/// O "Anexar" ("+") até o diálogo dos arquivos. Com a "Figurinha" (7.13) no "+", ele abre o menu
/// (como o do web), e o "Arquivo" dele abre o diálogo; com só o "Arquivo", o "+" vai direto.
fn anexar(ui: &mut Ui, c: &FrmChatComponents) -> bool {
    if !ui.click(c.btnAnexar.id) {
        return false;
    }
    ui.process_posted();
    let principal = ui.root_of(c.btnAnexar.id);
    let camadas: Vec<ComponentId> = ui
        .children(principal)
        .iter()
        .copied()
        .filter(|&filho| ui.class_name(filho) == Some("MenuOverlay"))
        .collect();
    if !camadas.is_empty() {
        for camada in camadas {
            ui.free(camada);
        }
        ui.fire(c.mniArquivo.id, "on_click", &aylis::core::EventArgs::None);
        ui.process_posted();
    }
    true
}

/// Abre o "+" e devolve os textos dos itens à mostra, na ordem do menu, e fecha o menu (vazio: o
/// "+" não abriu).
fn itens_do_mais(ui: &mut Ui, c: &FrmChatComponents) -> Vec<String> {
    if !ui.click(c.btnAnexar.id) {
        return Vec::new();
    }
    ui.process_posted();
    let principal = ui.root_of(c.btnAnexar.id);
    let camadas: Vec<ComponentId> = ui
        .children(principal)
        .iter()
        .copied()
        .filter(|&filho| ui.class_name(filho) == Some("MenuOverlay"))
        .collect();
    if camadas.is_empty() {
        return Vec::new();
    }
    for camada in camadas {
        ui.free(camada);
    }
    let itens = [
        (c.mniArquivo.visible(ui), c.mniArquivo.text(ui)),
        (c.mniCamera.visible(ui), c.mniCamera.text(ui)),
        (c.mniFigurinha.visible(ui), c.mniFigurinha.text(ui)),
        (c.mniCodigo.visible(ui), c.mniCodigo.text(ui)),
        (c.mniVotacao.visible(ui), c.mniVotacao.text(ui)),
        (c.mniPostagem.visible(ui), c.mniPostagem.text(ui)),
        (c.mniConfirmarLeitura.visible(ui), c.mniConfirmarLeitura.text(ui)),
    ];
    itens
        .into_iter()
        .filter(|(visivel, _)| *visivel)
        .map(|(_, texto)| texto.to_string())
        .collect()
}

/// Espera o "+" mostrar exatamente `esperados` (as permissões chegam ao chat pela ponte).
fn esperar_o_mais(ui: &mut Ui, c: &FrmChatComponents, esperados: &[&str]) -> bool {
    let limite = Instant::now() + Duration::from_secs(5);
    while Instant::now() < limite {
        if itens_do_mais(ui, c) == esperados {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
        ui.process_posted();
    }
    false
}
