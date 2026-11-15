//! Teste da 4.21 (`TODO.md`, FC-413, ANX-07; doc 03 §7.12; W `components/VisualizadorHtml.vue`):
//! o "Abrir" do HTML anexado abre fora do app, no navegador padrão, por uma cópia temporária, sem o
//! token e sem cookies. Sem janela de verdade, com o banco em memória, o cache numa pasta
//! temporária e o servidor, o armazenamento, o programa do sistema e o socket falsos: nada sai da
//! máquina, e nenhum navegador abre (o programa do sistema é o [`ProgramaFalso`]).
//!
//! - o "Abrir" entrega ao programa do sistema só o caminho da cópia em `cache\abertos` (nada de
//!   endereço, do token nem da URL assinada), com os bytes do anexo e a marca da internet (o
//!   `Zone.Identifier` com a zona 3, sem endereço: a pendência da junção da rodada 2); nada vai para
//!   a pasta do "Baixar", e o segundo "Abrir" usa a mesma cópia, sem baixar de novo;
//! - o nome que roda algo (`relatorio.hta`, com a extensão `html`) abre como
//!   `relatorio.hta.html`, sem a confirmação do tipo perigoso; o `.htm` continua `.htm`;
//! - o anexo que o servidor não tem é o "Não foi possível baixar"; o navegador que não abre é o
//!   texto do web; o identificador inválido fica sem o "Abrir".

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::controls::{ScrollAlign, VirtualList};
use aylis::core::platform::LinkService;
use aylis::core::{ComponentId, Ui};
use conversa::componentes::dialogos;
use conversa::generated::{Button, FrmChatComponents, FrmConfirmacao, FrmConfirmacaoComponents, Label, Layout, Panel};
use conversa::telas::arquivos::ligacao::aviso_aberto;
use conversa::telas::chat::ligacao as chat;
use conversa_banco::Banco;
use conversa_dados::{COTA_PADRAO, CacheDeAnexos, ConfigDoEnvio, ConfigDoNucleo, Nucleo, resumir};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_sistema::arquivos::{PASTA_DO_APP, marca_da_internet};
use conversa_testes::{DownloadsFalsos, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-do-html";
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;
/// O identificador que não é um SHA-256: nem pedido nem caminho.
const INVALIDO: &str = "../../Windows/win.ini";
/// As mensagens da direta, uma por linha da lista (na ordem dos ids).
const QUANTAS: usize = 5;
/// A página do Bruno, com uma âncora (o navegador rola sozinho, sem o script do web).
const PAGINA: &[u8] = b"<!doctype html>\n<html><head><meta charset=\"utf-8\"><title>Cardapio</title></head>\
<body><a href=\"#fim\">Ir ao fim</a><p id=\"fim\">Fim</p></body></html>\n";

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

/// Um conteúdo de arquivo (3) no formato do `GET /mensagens`.
fn arquivo(id: i64, identificador: &str, nome: &str, extensao: &str) -> serde_json::Value {
    serde_json::json!({
        "id": id, "ordem": 1, "tipo": 3, "conteudo": identificador, "nome": nome, "extensao": extensao,
    })
}

/// Uma mensagem do Bruno na direta no formato do `GET /mensagens`, no minuto `id` da hora.
fn mensagem(id: i64, conteudo: serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "remetente_id": BRUNO,
        "remetente": "Bruno",
        "conversa_id": DIRETA,
        "inserida": format!("2026-11-15T10:{:02}:00.000Z", id),
        "recebida": true,
        "visualizada": true,
        "conteudos": [conteudo],
    })
}

/// Um arquivo do teste: o identificador (o SHA-256) e o conteúdo.
struct Original {
    identificador: String,
    bytes: Vec<u8>,
}

/// Os HTML das mensagens (todos no armazenamento falso, menos o `sumiu`).
struct Originais {
    /// A `pagina.html` (a mensagem 1).
    pagina: Original,
    /// O `relatorio.hta` com a extensão `html` (a 2): o nome que roda algo.
    hta: Original,
    /// O `antigo.htm` (a 3).
    htm: Original,
    /// O que o servidor não tem mais (a 4): o 404.
    sumiu: Original,
}

/// O servidor falso: a lista da *fixture*, os contatos, a direta 42 com os HTML e o download
/// ([`DownloadsFalsos`]).
struct Servidor {
    http: ServidorHttpFalso,
    downloads: DownloadsFalsos,
    originais: Originais,
}

impl Servidor {
    async fn subir(pasta: &Path) -> Self {
        let http = ServidorHttpFalso::subir().await;
        let downloads = DownloadsFalsos::novo(&http);
        let pasta = pasta.join("originais");
        std::fs::create_dir_all(&pasta).expect("a pasta dos originais");
        let novo = |nome: &str, bytes: &[u8], guardado: bool| {
            let caminho = pasta.join(nome);
            std::fs::write(&caminho, bytes).expect("o arquivo do teste");
            let (identificador, _) = resumir(&caminho).expect("o resumo");
            if guardado {
                downloads.guardar(&identificador, bytes.to_vec());
            }
            Original {
                identificador,
                bytes: bytes.to_vec(),
            }
        };
        let originais = Originais {
            pagina: novo("pagina.html", PAGINA, true),
            hta: novo("relatorio.hta", b"<html><body>relatorio</body></html>", true),
            htm: novo("antigo.htm", b"<html><body>antigo</body></html>", true),
            sumiu: novo(
                "sumiu.html",
                b"<html><body>o que o servidor perdeu</body></html>",
                false,
            ),
        };
        let lista = serde_json::Value::from(vec![
            mensagem(1, arquivo(9001, &originais.pagina.identificador, "pagina.html", "html")),
            mensagem(2, arquivo(9002, &originais.hta.identificador, "relatorio.hta", "html")),
            mensagem(3, arquivo(9003, &originais.htm.identificador, "antigo.htm", "htm")),
            mensagem(4, arquivo(9004, &originais.sumiu.identificador, "sumiu.html", "html")),
            mensagem(5, arquivo(9005, INVALIDO, "estranho.html", "html")),
        ])
        .to_string();
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        http.despachar({
            let downloads = downloads.clone();
            move |r| {
                if let Some(resposta) = downloads.responder(r) {
                    return Some(resposta);
                }
                match (r.metodo.as_str(), r.caminho()) {
                    ("GET", "/api/mensagens") if r.parametro("conversa").as_deref() == Some("42") => {
                        Some(RespostaFalsa::json(200, &lista))
                    }
                    ("POST", "/api/conversa/digitando") => Some(RespostaFalsa::json(200, "{}")),
                    ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                    ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                    ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                    _ => sincronizacao_vazia(r),
                }
            }
        });
        Self {
            http,
            downloads,
            originais,
        }
    }

    /// Os pedidos de download (`GET /api/anexo`) do `identificador`.
    fn pedidos_de(&self, identificador: &str) -> usize {
        self.http
            .recebidas_em("GET", "/api/anexo")
            .iter()
            .filter(|r| r.parametro("identificador").as_deref() == Some(identificador))
            .count()
    }
}

/// O token da sessão do teste (o do `login.json`).
fn token() -> String {
    let login: serde_json::Value = serde_json::from_str(&fixtures::ler("login.json")).expect("o login.json");
    login["token"].as_str().expect("o token").to_owned()
}

/// Tudo o que um teste usa. Os campos saem na ordem em que estão: o núcleo antes do runtime.
struct Cenario {
    nucleo: Nucleo,
    _socket: Arc<SocketFalso>,
    servidor: Servidor,
    /// A pasta do "Baixar" (o `Downloads\Conversa` do teste).
    baixar: PathBuf,
    _pasta: tempfile::TempDir,
    rt: tokio::runtime::Runtime,
}

impl Cenario {
    fn montar() -> Self {
        let rt = runtime();
        let pasta = tempfile::tempdir().expect("pasta");
        let baixar = pasta.path().join("Downloads").join(PASTA_DO_APP);
        let servidor = rt.block_on(Servidor::subir(pasta.path()));
        let socket = SocketFalso::novo();
        let nucleo = Nucleo::montar(
            rt.handle().clone(),
            ConfigDoNucleo {
                preferencias: Some(Arc::new(
                    PreferenciasStore::abrir(pasta.path().join("preferencias.json")).expect("preferências"),
                )),
                sessao: Some(Arc::new(SessaoStore::novo(
                    pasta.path().join("sessao.dat"),
                    CifradorFalso,
                ))),
                banco: Some(Arc::new(Banco::em_memoria().expect("banco"))),
                cache_de_anexos: Some(Arc::new(
                    CacheDeAnexos::abrir(pasta.path().join("cache"), COTA_PADRAO).expect("o cache"),
                )),
                pasta_de_downloads: Some(baixar.clone()),
                http: ConfigHttp {
                    repetir_apos: Vec::new(),
                    ..ConfigHttp::default()
                },
                abrir_socket: Some(Arc::clone(&socket) as Arc<dyn AbrirSocket>),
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
        Self {
            nucleo,
            _socket: socket,
            servidor,
            baixar,
            _pasta: pasta,
            rt,
        }
    }

    /// O arquivo do cache do anexo (já baixado: não pede de novo).
    fn no_cache(&self, identificador: &str) -> PathBuf {
        self.rt
            .block_on(self.nucleo.downloads().baixar(identificador))
            .expect("o anexo no cache")
    }

    /// A cópia para abrir do anexo, com o `nome`: `<cache>\abertos\<identificador>\<nome>`.
    fn copia(&self, original: &Original, nome: &str) -> PathBuf {
        self.no_cache(&original.identificador)
            .parent()
            .expect("a pasta do cache")
            .join("abertos")
            .join(&original.identificador)
            .join(nome)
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

/// Deixa o que está no caminho chegar à tela (para conferir que algo **não** acontece).
fn deixar_andar(ui: &mut Ui) {
    let inicio = Instant::now();
    while inicio.elapsed() < Duration::from_millis(200) {
        ui.process_posted();
        ui.update_layout();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A janela principal aberta e o chat da direta, com as cinco mensagens.
fn abrir_o_chat(ui: &mut Ui, nucleo: &Nucleo) -> FrmChatComponents {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(
        esperar(ui, |ui| usize::try_from(c.lstMensagens.item_count(ui)).unwrap_or(0)
            == QUANTAS),
        "as cinco mensagens"
    );
    c
}

fn parte(ui: &Ui, c: &FrmChatComponents, i: usize, modelo: ComponentId) -> Option<ComponentId> {
    VirtualList::part(ui, c.lstMensagens.id, i, modelo)
}

/// Em `copia` (uma cópia de `modelo`), a peça que corresponde a `peca` do modelo, pelo caminho dos
/// índices dos filhos (como o app acha).
fn na_copia(ui: &Ui, modelo: ComponentId, peca: ComponentId, copia: ComponentId) -> Option<ComponentId> {
    let mut caminho = Vec::new();
    let mut atual = peca;
    while atual != modelo {
        let pai = ui.parent(atual)?;
        caminho.push(ui.children(pai).iter().position(|&f| f == atual)?);
        atual = pai;
    }
    caminho
        .iter()
        .rev()
        .try_fold(copia, |em, &i| ui.children(em).get(i).copied())
}

/// A linha do arquivo na bolha do Bruno (a primeira peça à mostra): o painel, o nome e o "Abrir".
#[derive(Debug, Clone, Copy)]
struct Linha {
    painel: ComponentId,
    nome: ComponentId,
    abrir: ComponentId,
}

fn linha(ui: &Ui, c: &FrmChatComponents, i: usize) -> Option<Linha> {
    let lugar = parte(ui, c, i, c.lytAnexosOutro.id)?;
    let modelo = parte(ui, c, i, c.lytPecaOutro.id)?;
    let copia = ui
        .children(lugar)
        .iter()
        .copied()
        .find(|&copia| copia != modelo && Layout { id: copia }.visible(ui))?;
    let [painel, nome, abrir] = [c.pnlArquivoOutro.id, c.lblArquivoOutro.id, c.btnAbrirOutro.id]
        .map(|peca| parte(ui, c, i, peca).and_then(|peca| na_copia(ui, modelo, peca, copia)));
    Some(Linha {
        painel: painel?,
        nome: nome?,
        abrir: abrir?,
    })
}

/// A linha do arquivo `nome` na bolha `i` (a mensagem `i + 1`), à mostra: a lista só faz as linhas
/// que aparecem, e por isso rola até ela a cada volta.
fn linha_pronta(ui: &mut Ui, c: &FrmChatComponents, i: usize, nome: &str) -> Linha {
    let inicio = Instant::now();
    loop {
        VirtualList::scroll_to_item(ui, c.lstMensagens.id, i, ScrollAlign::Start, 0.0);
        ui.process_posted();
        ui.update_layout();
        if let Some(l) = linha(ui, c, i)
            && (Panel { id: l.painel }).visible(ui)
            && (Label { id: l.nome }).text(ui) == nome
        {
            return l;
        }
        assert!(inicio.elapsed() < PRAZO, "a linha de {nome}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// O aviso (o diálogo de confirmação) aberto.
fn aviso(ui: &mut Ui) -> FrmConfirmacaoComponents {
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_some()), "o aviso abre");
    let form = dialogos::aberto(ui).expect("o aviso");
    FrmConfirmacao::components_of(ui, form).expect("os componentes do aviso")
}

fn fechar_o_aviso(ui: &mut Ui, d: &FrmConfirmacaoComponents) {
    assert!(ui.click(d.btnConfirmar.id));
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_none()), "o aviso fecha");
}

/// O que o app mandou abrir: os arquivos (`AppLink::open_app`) e os endereços (`open_url`).
#[derive(Clone, Default)]
struct Abertos {
    arquivos: Rc<RefCell<Vec<String>>>,
    enderecos: Rc<RefCell<Vec<String>>>,
    recusar: Rc<Cell<bool>>,
}

/// O programa do sistema, falso: anota o que o app manda abrir e não abre nada (nenhum navegador);
/// com o `recusar`, a recusa do sistema.
struct ProgramaFalso(Abertos);

impl LinkService for ProgramaFalso {
    fn open_url(&mut self, url: &str) -> Result<(), String> {
        self.0.enderecos.borrow_mut().push(url.to_string());
        Err("o teste não abre endereços".into())
    }

    fn open_app(&mut self, app: &str) -> Result<(), String> {
        if self.0.recusar.get() {
            return Err(format!("o sistema não abriu {app}"));
        }
        self.0.arquivos.borrow_mut().push(app.to_string());
        Ok(())
    }
}

fn instalar_o_programa(ui: &mut Ui) -> Abertos {
    let abertos = Abertos::default();
    ui.services_mut().links = Some(Box::new(ProgramaFalso(abertos.clone())));
    abertos
}

/// A cópia aberta tem os bytes do original e a marca da internet (a zona 3), sem endereço.
fn copia_com_a_marca(caminho: &Path, original: &Original) {
    assert_eq!(
        std::fs::read(caminho).expect("a cópia"),
        original.bytes,
        "os bytes de {caminho:?}"
    );
    let marca = marca_da_internet(caminho).expect("a marca da internet (o Zone.Identifier)");
    assert!(
        marca.contains("[ZoneTransfer]") && marca.contains("ZoneId=3"),
        "{marca:?}"
    );
    assert!(
        !marca.contains("Url") && !marca.contains("http"),
        "a marca sem a URL assinada: {marca:?}"
    );
}

#[test]
fn o_html_abre_no_navegador_pela_copia_temporaria_sem_o_token_nem_o_endereco() {
    let s = Cenario::montar();
    let mut app = conversa::app_com(s.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let abertos = instalar_o_programa(ui);
    let c = abrir_o_chat(ui, &s.nucleo);
    let original = &s.servidor.originais.pagina;

    // Mostrar a linha não baixa nada; o "Abrir" está lá.
    let pagina = linha_pronta(ui, &c, 0, "pagina.html");
    assert!(Button { id: pagina.abrir }.visible(ui));
    deixar_andar(ui);
    assert_eq!(s.servidor.pedidos_de(&original.identificador), 0);

    // O "Abrir": o programa do sistema (o navegador padrão) recebe só o caminho da cópia.
    assert!(ui.click(pagina.abrir));
    assert!(
        esperar(ui, |_| !abertos.arquivos.borrow().is_empty()),
        "abre no programa do sistema"
    );
    let copia = s.copia(original, "pagina.html");
    assert_eq!(*abertos.arquivos.borrow(), [copia.display().to_string()]);
    copia_com_a_marca(&copia, original);
    assert_eq!(
        marca_da_internet(&s.no_cache(&original.identificador)),
        None,
        "o cache não ganha a marca"
    );

    // Nenhum token, endereço nem URL assinada vai junto: o argumento é um caminho do disco, e o
    // arquivo é o anexo como veio.
    let token = token();
    let argumento = abertos.arquivos.borrow()[0].clone();
    assert!(Path::new(&argumento).is_absolute(), "{argumento}");
    for proibido in [token.as_str(), "://", "?", "X-Amz", "Authorization", "Bearer"] {
        assert!(!argumento.contains(proibido), "{proibido} em {argumento}");
    }
    let conteudo = String::from_utf8(std::fs::read(&copia).expect("a cópia")).expect("o texto");
    assert!(!conteudo.contains(&token) && !conteudo.contains("X-Amz"), "{conteudo}");
    assert!(abertos.enderecos.borrow().is_empty(), "nenhum endereço aberto");

    // Sem aviso, sem confirmação e nada na pasta do "Baixar".
    deixar_andar(ui);
    assert!(aviso_aberto(ui).is_none() && dialogos::aberto(ui).is_none());
    assert!(!s.baixar.exists(), "nada na pasta do Baixar");

    // O segundo "Abrir": a mesma cópia, sem baixar de novo.
    assert!(ui.click(pagina.abrir));
    assert!(esperar(ui, |_| abertos.arquivos.borrow().len() == 2));
    assert_eq!(abertos.arquivos.borrow()[1], copia.display().to_string());
    assert_eq!(s.servidor.downloads.entregues(&original.identificador), 1);
}

#[test]
fn o_nome_que_roda_algo_abre_como_html_sem_a_confirmacao_e_o_htm_fica_htm() {
    let s = Cenario::montar();
    let mut app = conversa::app_com(s.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let abertos = instalar_o_programa(ui);
    let c = abrir_o_chat(ui, &s.nucleo);

    // O `relatorio.hta` (o que o Windows roda) com a extensão `html`: a cópia termina em `.html`,
    // e o navegador o abre como página, sem a confirmação do tipo perigoso.
    let hta = linha_pronta(ui, &c, 1, "relatorio.hta");
    assert!(ui.click(hta.abrir));
    assert!(esperar(ui, |_| abertos.arquivos.borrow().len() == 1));
    let copia = s.copia(&s.servidor.originais.hta, "relatorio.hta.html");
    assert_eq!(abertos.arquivos.borrow()[0], copia.display().to_string());
    copia_com_a_marca(&copia, &s.servidor.originais.hta);
    deixar_andar(ui);
    assert!(dialogos::aberto(ui).is_none(), "sem a confirmação");

    // O `.htm` continua `.htm`.
    let htm = linha_pronta(ui, &c, 2, "antigo.htm");
    assert!(ui.click(htm.abrir));
    assert!(esperar(ui, |_| abertos.arquivos.borrow().len() == 2));
    let copia = s.copia(&s.servidor.originais.htm, "antigo.htm");
    assert_eq!(abertos.arquivos.borrow()[1], copia.display().to_string());
    copia_com_a_marca(&copia, &s.servidor.originais.htm);
}

#[test]
fn o_que_nao_baixa_e_o_navegador_que_nao_abre_avisam_e_o_invalido_fica_sem_o_abrir() {
    let s = Cenario::montar();
    let mut app = conversa::app_com(s.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let abertos = instalar_o_programa(ui);
    let c = abrir_o_chat(ui, &s.nucleo);

    // O anexo que o servidor não tem: o "Não foi possível baixar", com o motivo, e nada aberto.
    let sumiu = linha_pronta(ui, &c, 3, "sumiu.html");
    assert!(ui.click(sumiu.abrir));
    let d = aviso(ui);
    assert_eq!(d.lblTitulo.text(ui), "Não foi possível baixar");
    assert_eq!(d.lblMensagem.text(ui), "Anexo não encontrado");
    fechar_o_aviso(ui, &d);
    assert!(abertos.arquivos.borrow().is_empty());

    // O navegador que não abre: o texto do web, e a cópia fica pronta para a próxima vez.
    abertos.recusar.set(true);
    let pagina = linha_pronta(ui, &c, 0, "pagina.html");
    assert!(ui.click(pagina.abrir));
    let d = aviso(ui);
    assert_eq!(d.lblTitulo.text(ui), "Não foi possível abrir");
    assert_eq!(
        d.lblMensagem.text(ui),
        "Não foi possível abrir o HTML. Tente baixar o arquivo."
    );
    fechar_o_aviso(ui, &d);
    assert!(abertos.arquivos.borrow().is_empty());
    copia_com_a_marca(
        &s.copia(&s.servidor.originais.pagina, "pagina.html"),
        &s.servidor.originais.pagina,
    );

    // O identificador que não casa: o nome, sem o "Abrir", e nenhum pedido.
    let invalido = linha_pronta(ui, &c, 4, "estranho.html");
    assert!(!Button { id: invalido.abrir }.visible(ui));
    deixar_andar(ui);
    assert_eq!(s.servidor.pedidos_de(INVALIDO), 0);
}
