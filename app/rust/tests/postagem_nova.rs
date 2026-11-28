//! Teste da 7.20 (`TODO.md`, FC-522, ENV-26; W `MessageInput.vue`, o `data-postagem-pendente`, e
//! `AnexoPopup.vue`; K `ChatViewModelTest`, "postar manda a próxima como postagem com o título"):
//! a postagem nova pelo "+" do campo, no chat sem janela de verdade, com o banco em memória e o
//! servidor e o socket falsos (nada sai da máquina).
//!
//! - no grupo, o "+" abre o menu com "Arquivo" e "Postagem"; "Postagem" põe a faixa "Postagem: as
//!   respostas ficam embaixo dela" acima do campo, com o "Título (opcional)" e o foco no campo;
//! - a próxima mensagem vai com a `postagem {titulo}` (o título aparado), a faixa sai, e a
//!   mensagem entra no fluxo como o cartão da postagem;
//! - o × "Não postar" desiste: a próxima vai comum, e a faixa seguinte começa sem título;
//! - na direta e sem a permissão `postagem`, o "+" não tem "Postagem" (o menu com o "Arquivo" e o
//!   "Código", sem a câmera); só com a `postagem`, o "+" aparece com ela e o "Código".

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::platform::{FileDialogOptions, FileDialogService};
use aylis::core::{ComponentId, EventArgs, Key, KeyEvent, Modifiers, Ui};
use conversa::generated::FrmChatComponents;
use conversa::telas::chat::ligacao as chat;
use conversa::telas::chat::postagem;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_modelo::permissoes::codigo;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
/// O tempo em que nada deve sair (a tela já teve as voltas dela).
const QUIETO: Duration = Duration::from_millis(300);
const SENHA: &str = "senha-do-teste-da-postagem";
/// A direta com o Bruno e o grupo "Projeto", da *fixture* da lista.
const DIRETA: i64 = 42;
const GRUPO: i64 = 44;
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;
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

/// O diálogo de arquivos falso: conta as aberturas e não escolhe nada.
#[derive(Clone, Default)]
struct DialogoFalso(Arc<Mutex<usize>>);

impl DialogoFalso {
    fn instalar(ui: &mut Ui) -> Self {
        let dialogo = Self::default();
        ui.services_mut().file_dialogs = Some(Box::new(dialogo.clone()));
        dialogo
    }

    fn aberturas(&self) -> usize {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl FileDialogService for DialogoFalso {
    fn show(&mut self, _options: FileDialogOptions, done: Box<dyn FnOnce(Vec<String>) + Send>) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) += 1;
        done(Vec::new());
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
    /// Não grava e só responde depois de um minuto (a foto da que ainda sai).
    Parado,
}

/// O que o servidor guarda: o modo, as mensagens de cada conversa e as permissões (`None`: o
/// `GET /usuario/permissoes` não responde, e tudo pode).
struct Guardado {
    modo: Modo,
    fluxo: Vec<serde_json::Value>,
    codigos: Option<Vec<&'static str>>,
}

/// O servidor falso: a lista da *fixture*, os contatos, uma mensagem do Bruno no grupo e na
/// direta, e o `PUT /mensagem`, que grava (com a `postagem` do corpo, se veio).
struct Servidor {
    http: ServidorHttpFalso,
    guardado: Arc<Mutex<Guardado>>,
}

impl Servidor {
    async fn subir(modo: Modo, codigos: Option<Vec<&'static str>>) -> Self {
        let http = ServidorHttpFalso::subir().await;
        let guardado = Arc::new(Mutex::new(Guardado {
            modo,
            fluxo: vec![
                mensagem(100, GRUPO, BRUNO, "Bruno", "Bom dia, pessoal", None),
                mensagem(101, DIRETA, BRUNO, "Bruno", "Oi, Ana", None),
            ],
            codigos,
        }));
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        http.despachar({
            let guardado = Arc::clone(&guardado);
            move |r| {
                let mut g = guardado.lock().unwrap_or_else(PoisonError::into_inner);
                match (r.metodo.as_str(), r.caminho()) {
                    ("PUT", "/api/mensagem") => {
                        if g.modo == Modo::Parado {
                            return Some(RespostaFalsa::json(200, "{}").com_atraso(Duration::from_secs(60)));
                        }
                        let corpo: serde_json::Value =
                            serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("o corpo é JSON");
                        let conversa = corpo["conversa_id"].as_i64().expect("a conversa");
                        let texto = corpo["conteudos"][0]["conteudo"].as_str().unwrap_or_default().to_owned();
                        let id = PRIMEIRO_ID + g.fluxo.len() as i64;
                        let titulo = corpo.get("postagem").map(|p| p["titulo"].clone());
                        let inserida = inserida(id);
                        g.fluxo.push(mensagem(id, conversa, EU, "Ana", &texto, titulo));
                        Some(RespostaFalsa::json(
                            200,
                            &format!(
                                r#"{{"id":{id},"usuario_id":{EU},"conversa_id":{conversa},"inserida":"{inserida}","alterada":null,"visivel_em":null,"excluida_em":null,"excluida_por":null,"mensagem_referencia":null}}"#
                            ),
                        ))
                    }
                    ("GET", "/api/mensagens") => {
                        let conversa = r.parametro("conversa").and_then(|v| v.parse::<i64>().ok());
                        let referencia = r.parametro("mensagemreferencia").and_then(|v| v.parse::<i64>().ok());
                        let lista: Vec<serde_json::Value> = g
                            .fluxo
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
                    ("GET", "/api/usuario/permissoes") => g
                        .codigos
                        .as_ref()
                        .map(|lista| RespostaFalsa::json(200, &serde_json::to_string(lista).expect("json"))),
                    ("POST", "/api/conversa/digitando") => Some(RespostaFalsa::json(200, "{}")),
                    ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                    ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                    ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                    _ => sincronizacao_vazia(r),
                }
            }
        });
        Self { http, guardado }
    }

    fn com_permissoes(&self) -> bool {
        self.guardado
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .codigos
            .is_some()
    }

    /// Os corpos dos `PUT /mensagem` que chegaram, na ordem.
    fn enviados(&self) -> Vec<serde_json::Value> {
        self.http
            .recebidas_em("PUT", "/api/mensagem")
            .iter()
            .map(|r| serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("JSON"))
            .collect()
    }
}

/// Uma mensagem de texto, vista, no formato do `GET /mensagens`; com o `titulo` (o do corpo do
/// `PUT`, ou nulo), a postagem do servidor, sem resposta.
fn mensagem(
    id: i64,
    conversa_id: i64,
    remetente_id: i64,
    nome: &str,
    texto: &str,
    titulo: Option<serde_json::Value>,
) -> serde_json::Value {
    let mut m = serde_json::json!({
        "id": id,
        "remetente_id": remetente_id,
        "remetente": nome,
        "conversa_id": conversa_id,
        "inserida": inserida(id),
        "recebida": true,
        "visualizada": true,
        "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": texto}],
    });
    if let Some(titulo) = titulo {
        m["postagem"] = serde_json::json!({"titulo": titulo, "respostas": 0, "nao_lidas": 0, "ultimas": []});
    }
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
    while !nucleo.conversas().atuais().iter().any(|c| c.id == GRUPO) {
        assert!(inicio.elapsed() < PRAZO, "o grupo na lista");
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

/// O cenário: o servidor com o `modo` e as `permissoes` (`None`: tudo pode).
/// A data de inserção da mensagem `id`: cresce com o id, como no servidor (a mensagem nova vem
/// depois das que já estão no fluxo).
fn inserida(id: i64) -> String {
    format!("2026-11-24T{:02}:{:02}:00.000Z", 10 + id / 60, id % 60)
}

fn cenario(modo: Modo, permissoes: Option<&[&'static str]>) -> Cenario {
    let rt = runtime();
    let servidor = rt.block_on(Servidor::subir(modo, permissoes.map(<[_]>::to_vec)));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    if let Some(lista) = permissoes {
        // As permissões do servidor chegaram ao núcleo.
        let inicio = Instant::now();
        while lista.contains(&codigo::POSTAGEM) != nucleo.permissoes().de_uso().atual().pode(codigo::POSTAGEM) {
            assert!(inicio.elapsed() < PRAZO, "as permissões");
            std::thread::sleep(Duration::from_millis(5));
        }
    }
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

/// A janela principal e o chat da `conversa` abertos, com o diálogo falso e a mensagem do Bruno à
/// mostra.
fn abrir_o_chat(ui: &mut Ui, nucleo: &Nucleo, conversa: i64) -> (ComponentId, FrmChatComponents, DialogoFalso) {
    let dialogo = DialogoFalso::instalar(ui);
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, nucleo, conversa).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(
        esperar(ui, |ui| c.lstMensagens.item_count(ui) == 1),
        "a mensagem do Bruno"
    );
    sossegar(ui);
    (principal, c, dialogo)
}

/// O menu do "+" está aberto (a camada do menu na janela).
fn menu_aberto(ui: &Ui, principal: ComponentId) -> bool {
    ui.children(principal)
        .iter()
        .any(|&filho| ui.class_name(filho) == Some("MenuOverlay"))
}

fn clicar(ui: &mut Ui, id: ComponentId) {
    assert!(ui.click(id), "o clique chegou");
    ui.process_posted();
    ui.update_layout();
}

/// Escolhe o `item` no menu aberto como o clique nele: o menu fecha e o item dispara.
fn escolher(ui: &mut Ui, principal: ComponentId, item: ComponentId) {
    let camadas: Vec<ComponentId> = ui
        .children(principal)
        .iter()
        .copied()
        .filter(|&filho| ui.class_name(filho) == Some("MenuOverlay"))
        .collect();
    assert!(!camadas.is_empty(), "o menu aberto");
    for camada in camadas {
        ui.free(camada);
    }
    ui.fire(item, "on_click", &EventArgs::None);
    ui.process_posted();
}

/// "+" › "Postagem": a faixa à mostra.
fn postar(ui: &mut Ui, principal: ComponentId, c: &FrmChatComponents) {
    clicar(ui, c.btnAnexar.id);
    assert!(menu_aberto(ui, principal), "o menu do \"+\"");
    assert!(c.mniPostagem.visible(ui), "o \"Postagem\" no menu");
    escolher(ui, principal, c.mniPostagem.id);
    assert!(esperar(ui, |ui| postagem::faixa_a_mostra(ui, c)), "a faixa da postagem");
}

/// Digita o título da postagem na faixa (o campo fica com o foco).
fn digitar_o_titulo(ui: &mut Ui, principal: ComponentId, c: &FrmChatComponents, titulo: &str) {
    ui.set_focus(c.edtTituloPostagem.id);
    ui.text_input(principal, titulo);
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

/// O cartão da postagem (3.18) à mostra na linha `indice`.
fn cartao_na_linha(ui: &Ui, c: &FrmChatComponents, indice: usize) -> bool {
    VirtualList::part(ui, c.lstMensagens.id, indice, c.pnlPostagem.id)
        .is_some_and(|id| ui.control(id).is_some_and(|cb| cb.visible()))
}

#[test]
fn no_grupo_o_mais_tem_postagem_e_a_proxima_mensagem_vira_a_postagem_com_o_titulo() {
    let cenario = cenario(Modo::Aceitar, None);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c, dialogo) = abrir_o_chat(ui, &cenario.nucleo, GRUPO);
    assert!(!postagem::faixa_a_mostra(ui, &c));

    // O "+" do grupo: o menu com "Arquivo" e "Postagem" (sem câmera ligada, sem "Câmera").
    clicar(ui, c.btnAnexar.id);
    assert!(menu_aberto(ui, principal), "o menu, não o diálogo");
    assert_eq!(dialogo.aberturas(), 0);
    assert!(c.mniArquivo.visible(ui));
    assert!(!c.mniCamera.visible(ui));
    assert!(c.mniPostagem.visible(ui));
    assert_eq!(c.mniPostagem.text(ui), "Postagem");

    // "Postagem": a faixa acima do campo, sem título, e o foco no campo.
    escolher(ui, principal, c.mniPostagem.id);
    assert!(esperar(ui, |ui| postagem::faixa_a_mostra(ui, &c)), "a faixa");
    assert_eq!(c.lblPostando.text(ui), "Postagem: as respostas ficam embaixo dela");
    assert_eq!(c.edtTituloPostagem.text(ui), "");
    assert_eq!(c.edtTituloPostagem.placeholder(ui), "Título (opcional)");
    assert_eq!(c.btnNaoPostar.hint(ui), "Não postar");
    assert!(
        esperar(ui, |ui| ui.focused(principal) == Some(c.memMensagem.id)),
        "o foco no campo"
    );
    let campo = ui.absolute_rect(c.memMensagem.id).expect("o campo");
    let faixa = ui.absolute_rect(c.pnlPostando.id).expect("a faixa");
    assert!(faixa.y + faixa.height <= campo.y + 0.5, "a faixa acima do campo");

    // O título e a mensagem: vai a postagem com o título aparado, e a faixa sai.
    digitar_o_titulo(ui, principal, &c, "  Reunião de sexta  ");
    mandar(ui, principal, &c, "Pauta no anexo");
    assert!(esperar(ui, |ui| !postagem::faixa_a_mostra(ui, &c)), "a faixa sai");
    assert!(esperar(ui, |_| cenario.servidor.enviados().len() == 1), "o PUT");
    let enviada = &cenario.servidor.enviados()[0];
    assert_eq!(
        enviada["postagem"],
        serde_json::json!({"titulo": "Reunião de sexta"}),
        "{enviada}"
    );
    assert!(enviada["postagem_id"].is_null(), "não é resposta: {enviada}");
    assert_eq!(enviada["conteudos"][0]["conteudo"], "Pauta no anexo");

    // No fluxo do chat, como o cartão da postagem (a otimista e depois a real).
    assert!(
        esperar(ui, |ui| c.lstMensagens.item_count(ui) == 2
            && cartao_na_linha(ui, &c, 1)),
        "o cartão da postagem no fluxo"
    );

    // A próxima volta a ser comum.
    mandar(ui, principal, &c, "Depois da postagem");
    assert!(esperar(ui, |_| cenario.servidor.enviados().len() == 2), "o PUT");
    assert!(cenario.servidor.enviados()[1].get("postagem").is_none());
}

#[test]
fn nao_postar_desiste_e_a_faixa_seguinte_comeca_sem_titulo() {
    let cenario = cenario(Modo::Aceitar, None);
    let mut app = conversa::app_com(cenario.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c, _) = abrir_o_chat(ui, &cenario.nucleo, GRUPO);

    postar(ui, principal, &c);
    digitar_o_titulo(ui, principal, &c, "Aviso");
    clicar(ui, c.btnNaoPostar.id);
    assert!(esperar(ui, |ui| !postagem::faixa_a_mostra(ui, &c)), "o × tira a faixa");
    assert_eq!(ui.focused(principal), Some(c.memMensagem.id), "o foco volta ao campo");

    // A próxima vai comum.
    mandar(ui, principal, &c, "Sem postagem");
    assert!(esperar(ui, |_| cenario.servidor.enviados().len() == 1), "o PUT");
    assert!(cenario.servidor.enviados()[0].get("postagem").is_none());

    // De novo: a faixa começa sem o título de antes, e sem título vai `{}`.
    postar(ui, principal, &c);
    assert_eq!(c.edtTituloPostagem.text(ui), "");
    mandar(ui, principal, &c, "Sem título");
    assert!(esperar(ui, |_| cenario.servidor.enviados().len() == 2), "o PUT");
    assert_eq!(cenario.servidor.enviados()[1]["postagem"], serde_json::json!({}));
}

#[test]
fn na_direta_e_sem_a_permissao_o_mais_nao_tem_postagem() {
    // A direta: sem câmera e sem a figurinha (7.13), o "+" abre o menu sem a "Postagem", mesmo com
    // a permissão `postagem` (o "Código" da 7.29 está sempre nele: até a 7.29, ia direto ao
    // diálogo).
    let direta = cenario(
        Modo::Aceitar,
        Some(&[codigo::ARQUIVO, codigo::IMAGEM, codigo::POSTAGEM]),
    );
    let mut app = conversa::app_com(direta.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c, dialogo) = abrir_o_chat(ui, &direta.nucleo, DIRETA);
    clicar(ui, c.btnAnexar.id);
    assert_eq!(dialogo.aberturas(), 0, "o menu, não o diálogo");
    assert!(menu_aberto(ui, principal));
    assert!(!c.mniPostagem.visible(ui) && c.mniCodigo.visible(ui));
    escolher(ui, principal, c.mniArquivo.id);
    assert_eq!(dialogo.aberturas(), 1, "o Arquivo abre o diálogo");
    // O "Postagem" chamado assim mesmo não abre a faixa.
    ui.fire(c.mniPostagem.id, "on_click", &EventArgs::None);
    sossegar(ui);
    assert!(!postagem::faixa_a_mostra(ui, &c));

    // O grupo sem a permissão `postagem`: o mesmo.
    let sem_postagem = cenario(Modo::Aceitar, Some(&[codigo::ARQUIVO, codigo::IMAGEM]));
    let mut app = conversa::app_com(sem_postagem.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c, dialogo) = abrir_o_chat(ui, &sem_postagem.nucleo, GRUPO);
    clicar(ui, c.btnAnexar.id);
    assert_eq!(dialogo.aberturas(), 0, "o menu, não o diálogo");
    assert!(menu_aberto(ui, principal));
    assert!(!c.mniPostagem.visible(ui) && c.mniCodigo.visible(ui));
    escolher(ui, principal, c.mniArquivo.id);
    assert_eq!(dialogo.aberturas(), 1, "o Arquivo abre o diálogo");
    ui.fire(c.mniPostagem.id, "on_click", &EventArgs::None);
    sossegar(ui);
    assert!(!postagem::faixa_a_mostra(ui, &c));

    // Só com a `postagem` (nenhum anexo): o "+" aparece, com a "Postagem" sozinha.
    let so_postagem = cenario(Modo::Aceitar, Some(&[codigo::POSTAGEM]));
    let mut app = conversa::app_com(so_postagem.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (principal, c, dialogo) = abrir_o_chat(ui, &so_postagem.nucleo, GRUPO);
    assert!(esperar(ui, |ui| c.btnAnexar.visible(ui)), "o \"+\" da postagem");
    clicar(ui, c.btnAnexar.id);
    assert!(menu_aberto(ui, principal));
    assert!(!c.mniArquivo.visible(ui) && !c.mniCamera.visible(ui) && !c.mniFigurinha.visible(ui));
    assert!(c.mniPostagem.visible(ui));
    assert_eq!(dialogo.aberturas(), 0);
}

/// A pasta das fotos: `CONVERSA_FOTOS` ou `target/fotos` na raiz do *workspace*.
fn pasta_das_fotos() -> std::path::PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// As fotos da postagem nova, desenhadas pelo renderizador da janela, fora da tela, com os
/// servidores falsos (para a comparação visual, 👤): a faixa com o título e o texto no campo; e a
/// postagem saindo, como o cartão no fluxo. Não roda com os outros testes:
/// `cargo test -p conversa --test postagem_nova fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_da_postagem_nova() {
    let cenario = cenario(Modo::Parado, None);
    let mut h = conversa::app_com(cenario.nucleo.clone())
        .expect("o app abre")
        .headless();
    let _ = DialogoFalso::instalar(&mut h.ui);
    let principal = h.ui.find_path("frmPrincipal").expect("form principal");
    chat::abrir(&mut h.ui, &cenario.nucleo, GRUPO).expect("o chat abre");
    let c = chat::aberto(&h.ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(
        esperar(&mut h.ui, |ui| c.lstMensagens.item_count(ui) == 1),
        "a mensagem do Bruno"
    );
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    let fotografar = |h: &mut aylis::headless::Headless, nome: &str| {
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

    postar(&mut h.ui, principal, &c);
    digitar_o_titulo(&mut h.ui, principal, &c, "Reunião de sexta");
    h.ui.set_focus(c.memMensagem.id);
    h.ui.text_input(principal, "A pauta está no anexo. Respondam aqui embaixo.");
    h.ui.process_posted();
    fotografar(&mut h, "chat-postagem-nova.png");

    let ui = &mut h.ui;
    ui.key_down(
        principal,
        KeyEvent {
            key: Key::Enter,
            modifiers: Modifiers::default(),
            ..KeyEvent::default()
        },
    );
    ui.process_posted();
    assert!(
        esperar(ui, |ui| c.lstMensagens.item_count(ui) == 2
            && cartao_na_linha(ui, &c, 1)),
        "a postagem saindo, no fluxo"
    );
    fotografar(&mut h, "chat-postagem-nova-enviando.png");
}
