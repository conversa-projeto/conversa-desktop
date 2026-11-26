//! Teste da 4.10 (`TODO.md`, FC-407, ANX-09, DSK-31; W `MessageList.vue` `baixarAnexo` e
//! `useAttachments.ts` `abrirAnexo`; K `DownloadsRepositorio.kt` e `LinhaArquivo`): o "Baixar", o
//! "Salvar como…" e o "Abrir" dos arquivos das mensagens, sem janela de verdade, com o banco em
//! memória, o cache e a pasta do "Baixar" numa pasta temporária e o servidor, o armazenamento, o
//! diálogo de arquivo, o programa do sistema e o socket falsos (nada sai da máquina).
//!
//! - a linha do arquivo: o ícone do tipo, o nome e os botões; o "Abrir" só no PDF, no HTML e nos
//!   do Office; o identificador inválido fica sem botões e sem pedido; nada é baixado só por
//!   mostrar a linha;
//! - o "Baixar" copia do cache para a pasta com a marca da internet (o `Zone.Identifier`), e o
//!   cache continua com o original, sem a marca; o aviso "Arquivo salvo" abre o arquivo e a pasta
//!   no programa do sistema, e o Esc fecha; o segundo "Baixar" reaproveita o mesmo arquivo;
//! - o tipo perigoso pede confirmação (no "Baixar" e no "Salvar como…"), e o aviso não oferece o
//!   "Abrir";
//! - o "Salvar como…" abre o diálogo com o nome sanitizado na pasta do Conversa e grava onde a
//!   pessoa escolheu, com a marca;
//! - o "Abrir" do `.docx` abre o visualizador do Office do app (4.25), com a cópia para abrir
//!   (4.21, em `cache\abertos`, com a marca); o "Abrir no programa do sistema" dele a entrega ao
//!   sistema, sem aviso e sem nada na pasta, e o programa que não abre vira aviso; o do PDF abre o
//!   visualizador do app (4.18), com o "Baixar" da linha (o do HTML está no `html_isolado`; a
//!   planilha, o texto e o `.pptx`, no `visualizador_office`);
//! - a falha (o anexo que o servidor não tem, a pasta que não há) é o "Não foi possível baixar".

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::platform::{FileDialogOptions, FileDialogService, LinkService};
use aylis::core::{ComponentId, Key, KeyEvent, RectF, Ui};
use conversa::componentes::dialogos;
use conversa::generated::ButtonStyle;
use conversa::generated::{
    Button, FrmArquivoSalvo, FrmArquivoSalvoComponents, FrmChatComponents, FrmConfirmacao, FrmConfirmacaoComponents,
    Icon, Label, Layout, Markdown, Panel,
};
use conversa::telas::arquivos::ligacao::aviso_aberto;
use conversa::telas::chat::ligacao as chat;
use conversa::telas::visualizador_office::ligacao as visualizador_office;
use conversa::telas::visualizador_pdf::ligacao as visualizador_pdf;
use conversa_banco::Banco;
use conversa_dados::{COTA_PADRAO, CacheDeAnexos, ConfigDoEnvio, ConfigDoNucleo, Nucleo, resumir};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_sistema::arquivos::{PASTA_DO_APP, marca_da_internet};
use conversa_testes::{DownloadsFalsos, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-dos-arquivos";
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;
/// O identificador que não é um SHA-256: nem pedido nem caminho.
const INVALIDO: &str = "../../Windows/win.ini";
/// As mensagens da direta, uma por linha da lista (na ordem dos ids).
const QUANTAS: usize = 6;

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

/// Um arquivo de `tamanho` bytes que começa com `cabeca` (o resto, um padrão).
fn conteudo(cabeca: &[u8], tamanho: usize) -> Vec<u8> {
    let mut bytes = cabeca.to_vec();
    bytes.extend((0..tamanho.saturating_sub(cabeca.len())).map(|i| (i % 251) as u8));
    bytes
}

/// Um conteúdo de texto (1) ou de arquivo (3) no formato do `GET /mensagens`.
fn texto(id: i64, ordem: i32, texto: &str) -> serde_json::Value {
    serde_json::json!({"id": id, "ordem": ordem, "tipo": 1, "conteudo": texto})
}

fn arquivo(id: i64, ordem: i32, identificador: &str, nome: &str, extensao: &str) -> serde_json::Value {
    serde_json::json!({
        "id": id, "ordem": ordem, "tipo": 3, "conteudo": identificador, "nome": nome, "extensao": extensao,
    })
}

/// Uma mensagem da direta no formato do `GET /mensagens`, no segundo `id` da hora.
fn mensagem(id: i64, remetente_id: i64, conteudos: Vec<serde_json::Value>) -> serde_json::Value {
    let nome = if remetente_id == EU { "Ana" } else { "Bruno" };
    serde_json::json!({
        "id": id,
        "remetente_id": remetente_id,
        "remetente": nome,
        "conversa_id": DIRETA,
        "inserida": format!("2026-11-15T09:{:02}:00.000Z", id),
        "recebida": true,
        "visualizada": true,
        "conteudos": conteudos,
    })
}

/// Um arquivo do teste: o identificador (o SHA-256) e o conteúdo.
struct Original {
    identificador: String,
    bytes: Vec<u8>,
}

/// Os arquivos das mensagens (todos no armazenamento falso, menos o `sumiu`).
struct Originais {
    /// O PDF do Bruno (a mensagem 1): abre.
    pdf: Original,
    /// O `.zip` do Bruno (a 2): baixa, mas não abre.
    zip: Original,
    /// O `.exe` do Bruno (a 3): o tipo perigoso.
    exe: Original,
    /// O do Bruno que o servidor não tem mais (a 5): o 404.
    sumiu: Original,
    /// O meu `.docx`, com o texto (a 6), com um `:` no nome.
    docx: Original,
}

/// O servidor falso: a lista da *fixture*, os contatos, a direta 42 com as mensagens dos arquivos
/// e o download ([`DownloadsFalsos`]).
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
        let novo = |nome: &str, bytes: Vec<u8>, guardado: bool| {
            let caminho = pasta.join(nome);
            std::fs::write(&caminho, &bytes).expect("o arquivo do teste");
            let (identificador, _) = resumir(&caminho).expect("o resumo");
            if guardado {
                downloads.guardar(&identificador, bytes.clone());
            }
            Original { identificador, bytes }
        };
        let originais = Originais {
            pdf: novo("relatorio.pdf", conteudo(b"%PDF-1.7\n", 4096), true),
            zip: novo("fotos.zip", conteudo(b"PK\x03\x04", 2048), true),
            exe: novo("instalador.exe", conteudo(b"MZ\x90\x00", 3072), true),
            sumiu: novo("sumiu.txt", conteudo(b"o que o servidor perdeu", 512), false),
            docx: novo("contrato.docx", conteudo(b"PK\x03\x04\x14\x00\x06\x00", 2560), true),
        };
        let lista = serde_json::Value::from(vec![
            mensagem(
                1,
                BRUNO,
                vec![arquivo(9001, 1, &originais.pdf.identificador, "relatorio.pdf", "pdf")],
            ),
            mensagem(
                2,
                BRUNO,
                vec![arquivo(
                    9002,
                    1,
                    &originais.zip.identificador,
                    "fotos da viagem.zip",
                    "zip",
                )],
            ),
            mensagem(
                3,
                BRUNO,
                vec![arquivo(9003, 1, &originais.exe.identificador, "instalador.exe", "exe")],
            ),
            mensagem(4, BRUNO, vec![arquivo(9004, 1, INVALIDO, "estranho.txt", "txt")]),
            mensagem(
                5,
                BRUNO,
                vec![arquivo(9005, 1, &originais.sumiu.identificador, "sumiu.txt", "txt")],
            ),
            mensagem(
                6,
                EU,
                vec![
                    texto(9006, 1, "O contrato assinado"),
                    arquivo(9016, 2, &originais.docx.identificador, "contrato: final.docx", "docx"),
                ],
            ),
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

/// O núcleo com o banco em memória, o cache na `pasta`, a pasta do "Baixar", o servidor e o
/// socket falsos e a sessão da Ana (7).
fn nucleo_na_conta(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    servidor: &Servidor,
    socket: &Arc<SocketFalso>,
    pasta_de_downloads: Option<PathBuf>,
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
            pasta_de_downloads,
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

/// Tudo o que um teste usa. Os campos saem na ordem em que estão: o núcleo antes do runtime.
struct Cenario {
    nucleo: Nucleo,
    _socket: Arc<SocketFalso>,
    servidor: Servidor,
    /// A pasta do "Baixar" (o `Downloads\Conversa` do teste).
    baixar: Option<PathBuf>,
    pasta: tempfile::TempDir,
    rt: tokio::runtime::Runtime,
}

impl Cenario {
    /// Com a pasta do "Baixar" (`com_pasta`) dentro da pasta temporária, ou sem ela.
    fn montar(com_pasta: bool) -> Self {
        Self::montar_com(|temporaria| com_pasta.then(|| temporaria.join("Downloads").join(PASTA_DO_APP)))
    }

    fn montar_com(pasta_do_baixar: impl FnOnce(&Path) -> Option<PathBuf>) -> Self {
        let rt = runtime();
        let pasta = tempfile::tempdir().expect("pasta");
        let baixar = pasta_do_baixar(pasta.path());
        let servidor = rt.block_on(Servidor::subir(pasta.path()));
        let socket = SocketFalso::novo();
        let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket, baixar.clone());
        Self {
            nucleo,
            _socket: socket,
            servidor,
            baixar,
            pasta,
            rt,
        }
    }

    fn pasta_do_baixar(&self) -> &Path {
        self.baixar.as_deref().expect("a pasta do Baixar")
    }

    /// O arquivo do cache do anexo (já baixado: não pede de novo).
    fn no_cache(&self, identificador: &str) -> PathBuf {
        self.rt
            .block_on(self.nucleo.downloads().baixar(identificador))
            .expect("o anexo no cache")
    }
}

/// Os nomes dos arquivos da `pasta`, em ordem (nenhum, se ela não existe).
fn arquivos_na(pasta: &Path) -> Vec<String> {
    let mut nomes: Vec<String> = std::fs::read_dir(pasta)
        .map(|lista| {
            lista
                .filter_map(Result::ok)
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    nomes.sort();
    nomes
}

/// O arquivo salvo tem os bytes do original e a marca da internet (zona 3, a da internet).
fn salvo_com_a_marca(caminho: &Path, original: &Original) {
    assert_eq!(
        std::fs::read(caminho).expect("o arquivo salvo"),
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

/// A janela principal aberta e o chat da direta, com as seis mensagens.
fn abrir_o_chat(ui: &mut Ui, nucleo: &Nucleo) -> FrmChatComponents {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(
        esperar(ui, |ui| usize::try_from(c.lstMensagens.item_count(ui)).unwrap_or(0)
            == QUANTAS),
        "as seis mensagens"
    );
    c
}

fn parte(ui: &Ui, c: &FrmChatComponents, i: usize, modelo: ComponentId) -> Option<ComponentId> {
    VirtualList::part(ui, c.lstMensagens.id, i, modelo)
}

fn lugar(ui: &Ui, id: ComponentId) -> RectF {
    ui.absolute_rect(id).expect("o controle tem lugar")
}

/// O item da mensagem `id` na lista do chat: as do teste estão na ordem dos ids, de 1 a 6.
fn item_de(id: i64) -> usize {
    usize::try_from(id - 1).expect("o item")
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

/// A linha do arquivo numa bolha, como a pessoa vê (a primeira peça à mostra).
#[derive(Debug, Clone, Copy)]
struct Linha {
    painel: ComponentId,
    icone: ComponentId,
    nome: ComponentId,
    abrir: ComponentId,
    baixar: ComponentId,
    salvar_como: ComponentId,
}

fn linha(ui: &Ui, c: &FrmChatComponents, i: usize, minha: bool) -> Option<Linha> {
    let (lugar, modelo, pecas) = if minha {
        (
            c.lytAnexosPropria.id,
            c.lytPecaPropria.id,
            [
                c.pnlArquivoPropria.id,
                c.icoArquivoPropria.id,
                c.lblArquivoPropria.id,
                c.btnAbrirPropria.id,
                c.btnBaixarPropria.id,
                c.btnSalvarComoPropria.id,
            ],
        )
    } else {
        (
            c.lytAnexosOutro.id,
            c.lytPecaOutro.id,
            [
                c.pnlArquivoOutro.id,
                c.icoArquivoOutro.id,
                c.lblArquivoOutro.id,
                c.btnAbrirOutro.id,
                c.btnBaixarOutro.id,
                c.btnSalvarComoOutro.id,
            ],
        )
    };
    let lugar = parte(ui, c, i, lugar)?;
    let modelo = parte(ui, c, i, modelo)?;
    let copia = ui
        .children(lugar)
        .iter()
        .copied()
        .find(|&copia| copia != modelo && Layout { id: copia }.visible(ui))?;
    let [painel, icone, nome, abrir, baixar, salvar_como] =
        pecas.map(|peca| parte(ui, c, i, peca).and_then(|peca| na_copia(ui, modelo, peca, copia)));
    Some(Linha {
        painel: painel?,
        icone: icone?,
        nome: nome?,
        abrir: abrir?,
        baixar: baixar?,
        salvar_como: salvar_como?,
    })
}

/// A linha do arquivo `nome` na bolha `i`, à mostra.
fn linha_pronta(ui: &mut Ui, c: &FrmChatComponents, i: usize, minha: bool, nome: &str) -> Linha {
    assert!(
        esperar(ui, |ui| linha(ui, c, i, minha).is_some_and(|l| Panel { id: l.painel }
            .visible(ui)
            && Label { id: l.nome }.text(ui) == nome)),
        "a linha de {nome}"
    );
    linha(ui, c, i, minha).expect("a linha")
}

fn visivel(ui: &Ui, botao: ComponentId) -> bool {
    Button { id: botao }.visible(ui)
}

/// O aviso "Arquivo salvo" aberto.
fn aviso(ui: &mut Ui) -> (ComponentId, FrmArquivoSalvoComponents) {
    assert!(
        esperar(ui, |ui| aviso_aberto(ui).is_some()),
        "o aviso de arquivo salvo abre"
    );
    let form = aviso_aberto(ui).expect("o aviso");
    (
        form,
        FrmArquivoSalvo::components_of(ui, form).expect("os componentes do aviso"),
    )
}

/// A confirmação (ou o aviso de falha) aberta.
fn confirmacao(ui: &mut Ui) -> FrmConfirmacaoComponents {
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_some()), "o diálogo abre");
    let form = dialogos::aberto(ui).expect("o diálogo");
    FrmConfirmacao::components_of(ui, form).expect("os componentes do diálogo")
}

fn fechar_o_aviso(ui: &mut Ui, a: &FrmArquivoSalvoComponents) {
    assert!(ui.click(a.btnFechar.id));
    assert!(esperar(ui, |ui| aviso_aberto(ui).is_none()), "o Fechar fecha o aviso");
}

/// O que o app mandou abrir no programa do sistema (pelo `AppLink::open_app`).
type Abertos = Rc<RefCell<Vec<String>>>;

/// O programa do sistema, falso: anota o arquivo (ou a pasta) e não abre nada; com `recusar`, a
/// recusa do sistema.
struct ProgramaFalso {
    abertos: Abertos,
    recusar: Rc<Cell<bool>>,
}

impl LinkService for ProgramaFalso {
    fn open_url(&mut self, url: &str) -> Result<(), String> {
        Err(format!("o teste não abre endereços ({url})"))
    }

    fn open_app(&mut self, app: &str) -> Result<(), String> {
        if self.recusar.get() {
            return Err(format!("o sistema não abriu {app}"));
        }
        self.abertos.borrow_mut().push(app.to_string());
        Ok(())
    }
}

fn instalar_o_programa(ui: &mut Ui) -> (Abertos, Rc<Cell<bool>>) {
    let abertos = Abertos::default();
    let recusar = Rc::new(Cell::new(false));
    ui.services_mut().links = Some(Box::new(ProgramaFalso {
        abertos: Rc::clone(&abertos),
        recusar: Rc::clone(&recusar),
    }));
    (abertos, recusar)
}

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

    fn escolher(&self, caminho: &Path) {
        self.escolhas
            .lock()
            .expect("as escolhas")
            .push_back(vec![caminho.display().to_string()]);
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

#[test]
fn a_linha_do_arquivo_tem_o_icone_o_nome_e_os_botoes_e_o_invalido_fica_sem_eles() {
    let s = Cenario::montar(true);
    let mut app = conversa::app_com(s.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &s.nucleo);

    // O PDF: o ícone do tipo, o nome (inteiro na dica) e os três botões.
    let pdf = linha_pronta(ui, &c, item_de(1), false, "relatorio.pdf");
    assert_eq!(Icon { id: pdf.icone }.icon(ui), "material:picture_as_pdf");
    assert_eq!(Label { id: pdf.nome }.hint(ui), "relatorio.pdf");
    assert!(visivel(ui, pdf.abrir) && visivel(ui, pdf.baixar) && visivel(ui, pdf.salvar_como));
    assert_eq!(Button { id: pdf.abrir }.text(ui), "Abrir");
    assert_eq!(Button { id: pdf.baixar }.hint(ui), "Baixar");
    assert_eq!(Button { id: pdf.salvar_como }.hint(ui), "Salvar como…");
    let r = lugar(ui, pdf.painel);
    assert!(r.width >= 220.0 - 0.5, "a linha na largura mínima: {r:?}");

    // O `.zip`: baixa, mas não abre (o web só abre o PDF, o HTML e os do Office).
    let zip = linha_pronta(ui, &c, item_de(2), false, "fotos da viagem.zip");
    assert_eq!(Icon { id: zip.icone }.icon(ui), "material:draft");
    assert!(!visivel(ui, zip.abrir) && visivel(ui, zip.baixar) && visivel(ui, zip.salvar_como));

    // O identificador que não casa: o nome, sem botões, e nenhum pedido.
    let invalido = linha_pronta(ui, &c, item_de(4), false, "estranho.txt");
    assert!(!visivel(ui, invalido.abrir) && !visivel(ui, invalido.baixar) && !visivel(ui, invalido.salvar_como));
    assert_eq!(s.servidor.pedidos_de(INVALIDO), 0, "o inválido não vira pedido");

    // A minha, com o texto: a linha embaixo dele, dentro da bolha; o do Office abre.
    let i = item_de(6);
    let minha = linha_pronta(ui, &c, i, true, "contrato: final.docx");
    assert_eq!(Icon { id: minha.icone }.icon(ui), "material:description");
    assert!(visivel(ui, minha.abrir) && visivel(ui, minha.baixar) && visivel(ui, minha.salvar_como));
    let md = parte(ui, &c, i, c.mdTextoPropria.id).expect("o texto");
    assert_eq!(Markdown { id: md }.text(ui), "O contrato assinado");
    let (texto, linha, bolha) = (
        lugar(ui, md),
        lugar(ui, minha.painel),
        lugar(ui, parte(ui, &c, i, c.pnlBolhaPropria.id).expect("a minha bolha")),
    );
    assert!(
        linha.y >= texto.y + texto.height - 0.5,
        "a linha embaixo do texto: {texto:?} {linha:?}"
    );
    assert!(
        linha.x >= bolha.x - 0.5 && linha.x + linha.width <= bolha.x + bolha.width + 0.5,
        "a linha dentro da bolha: {linha:?} {bolha:?}"
    );

    // Mostrar a linha não baixa nada: o arquivo vem quando a pessoa pede.
    deixar_andar(ui);
    let o = &s.servidor.originais;
    for original in [&o.pdf, &o.zip, &o.exe, &o.sumiu, &o.docx] {
        assert_eq!(s.servidor.pedidos_de(&original.identificador), 0);
    }
}

#[test]
fn o_baixar_copia_do_cache_para_a_pasta_com_a_marca_da_internet_e_o_aviso_abre_o_arquivo_e_a_pasta() {
    let s = Cenario::montar(true);
    let mut app = conversa::app_com(s.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (abertos, _) = instalar_o_programa(ui);
    let c = abrir_o_chat(ui, &s.nucleo);
    let pdf = linha_pronta(ui, &c, item_de(1), false, "relatorio.pdf");
    let original = &s.servidor.originais.pdf;
    let pasta = s.pasta_do_baixar();
    let salvo = pasta.join("relatorio.pdf");

    // O "Baixar": a cópia na pasta do Conversa e o aviso, com o foco no "Abrir".
    assert!(ui.click(pdf.baixar));
    let (form, a) = aviso(ui);
    assert_eq!(a.lblTitulo.text(ui), "Arquivo salvo");
    assert_eq!(
        a.lblMensagem.text(ui),
        format!("relatorio.pdf foi salvo em {}.", pasta.display())
    );
    assert!(a.btnAbrir.visible(ui) && a.btnAbrirPasta.visible(ui));
    assert_eq!(ui.focused(form), Some(a.btnAbrir.id));
    salvo_com_a_marca(&salvo, original);
    assert_eq!(arquivos_na(pasta), ["relatorio.pdf"], "sem o arquivo temporário");
    // O cache continua com o original, sem a marca (copiado, nunca movido).
    let cache = s.no_cache(&original.identificador);
    assert_ne!(cache.parent(), salvo.parent());
    assert_eq!(std::fs::read(&cache).expect("o cache"), original.bytes);
    assert_eq!(marca_da_internet(&cache), None, "o cache não ganha a marca");
    assert_eq!(s.servidor.downloads.entregues(&original.identificador), 1);
    assert!(abertos.borrow().is_empty(), "nada abre sem a pessoa pedir");

    // O "Abrir" do aviso abre o arquivo salvo no programa do sistema.
    assert!(ui.click(a.btnAbrir.id));
    assert!(esperar(ui, |ui| aviso_aberto(ui).is_none()), "o aviso fecha");
    assert_eq!(*abertos.borrow(), [salvo.display().to_string()]);

    // De novo: o mesmo arquivo (o conteúdo igual não vira "relatorio (1).pdf"), sem outro
    // download; o "Abrir pasta" abre a pasta.
    assert!(ui.click(pdf.baixar));
    let (_, a) = aviso(ui);
    assert_eq!(
        a.lblMensagem.text(ui),
        format!("relatorio.pdf foi salvo em {}.", pasta.display())
    );
    assert!(ui.click(a.btnAbrirPasta.id));
    assert!(esperar(ui, |ui| aviso_aberto(ui).is_none()));
    assert_eq!(
        *abertos.borrow(),
        [salvo.display().to_string(), pasta.display().to_string()]
    );
    assert_eq!(arquivos_na(pasta), ["relatorio.pdf"]);
    assert_eq!(s.servidor.downloads.entregues(&original.identificador), 1, "do cache");

    // O Esc fecha o aviso sem abrir nada.
    assert!(ui.click(pdf.baixar));
    let (form, _) = aviso(ui);
    ui.key_down(
        form,
        KeyEvent {
            key: Key::Escape,
            ..KeyEvent::default()
        },
    );
    assert!(esperar(ui, |ui| aviso_aberto(ui).is_none()), "o Esc fecha");
    deixar_andar(ui);
    assert_eq!(abertos.borrow().len(), 2);
}

#[test]
fn o_tipo_perigoso_pede_confirmacao_antes_e_o_aviso_nao_oferece_o_abrir() {
    let s = Cenario::montar(true);
    let mut app = conversa::app_com(s.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (abertos, _) = instalar_o_programa(ui);
    let dialogo = DialogoFalso::instalar(ui);
    let c = abrir_o_chat(ui, &s.nucleo);
    let exe = linha_pronta(ui, &c, item_de(3), false, "instalador.exe");
    assert!(!visivel(ui, exe.abrir), "o executável não tem o Abrir");
    let original = &s.servidor.originais.exe;
    let pasta = s.pasta_do_baixar();

    // A confirmação, com o botão vermelho; o "Cancelar" não baixa nem grava nada.
    assert!(ui.click(exe.baixar));
    let d = confirmacao(ui);
    assert_eq!(d.lblTitulo.text(ui), "Baixar este arquivo?");
    assert_eq!(
        d.lblMensagem.text(ui),
        "instalador.exe pode instalar programas ou mudar o computador ao ser aberto. Só baixe se você confia em quem mandou."
    );
    assert_eq!(d.btnConfirmar.text(ui), "Baixar");
    assert_eq!(d.btnConfirmar.style(ui), ButtonStyle::Danger, "o botão vermelho");
    assert!(ui.click(d.btnCancelar.id));
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_none()));
    deixar_andar(ui);
    assert_eq!(
        s.servidor.pedidos_de(&original.identificador),
        0,
        "o cancelado nem baixa"
    );
    assert!(arquivos_na(pasta).is_empty());

    // O "Baixar" da confirmação: o arquivo com a marca e o aviso só com o "Abrir pasta".
    assert!(ui.click(exe.baixar));
    let d = confirmacao(ui);
    assert!(ui.click(d.btnConfirmar.id));
    let (form, a) = aviso(ui);
    assert!(!a.btnAbrir.visible(ui), "o perigoso não se abre pelo aviso");
    assert!(a.btnAbrirPasta.visible(ui));
    assert_eq!(ui.focused(form), Some(a.btnAbrirPasta.id));
    salvo_com_a_marca(&pasta.join("instalador.exe"), original);
    fechar_o_aviso(ui, &a);

    // O "Salvar como…" do perigoso também pergunta antes do diálogo.
    assert!(ui.click(exe.salvar_como));
    let d = confirmacao(ui);
    assert_eq!(d.lblTitulo.text(ui), "Baixar este arquivo?");
    assert!(ui.click(d.btnCancelar.id));
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_none()));
    deixar_andar(ui);
    assert!(dialogo.pedidos().is_empty(), "o diálogo de salvar não abriu");
    assert!(abertos.borrow().is_empty());
}

#[test]
fn o_salvar_como_grava_onde_a_pessoa_escolheu_e_o_anexo_que_o_servidor_nao_tem_avisa() {
    let s = Cenario::montar(true);
    let mut app = conversa::app_com(s.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (abertos, _) = instalar_o_programa(ui);
    let dialogo = DialogoFalso::instalar(ui);
    let c = abrir_o_chat(ui, &s.nucleo);
    let pdf = linha_pronta(ui, &c, item_de(1), false, "relatorio.pdf");
    let original = &s.servidor.originais.pdf;
    let pasta = s.pasta_do_baixar();

    // O diálogo do sistema, de salvar, com o nome e a pasta do Conversa; o cancelar não baixa.
    assert!(ui.click(pdf.salvar_como));
    deixar_andar(ui);
    let pedidos = dialogo.pedidos();
    assert_eq!(pedidos.len(), 1);
    assert!(pedidos[0].save, "o de salvar");
    assert_eq!(pedidos[0].title, "Salvar como");
    assert_eq!(pedidos[0].file_name, "relatorio.pdf");
    assert_eq!(pedidos[0].directory, pasta.display().to_string());
    assert_eq!(s.servidor.pedidos_de(&original.identificador), 0);
    assert!(aviso_aberto(ui).is_none());

    // A escolha recebe a cópia com a marca (sem o temporário) e o aviso; a pasta do Conversa fica
    // de fora.
    let documentos = s.pasta.path().join("Documentos");
    std::fs::create_dir_all(&documentos).expect("a pasta escolhida");
    let escolhido = documentos.join("ata da reunião.pdf");
    dialogo.escolher(&escolhido);
    assert!(ui.click(pdf.salvar_como));
    let (_, a) = aviso(ui);
    assert_eq!(
        a.lblMensagem.text(ui),
        format!("ata da reunião.pdf foi salvo em {}.", documentos.display())
    );
    salvo_com_a_marca(&escolhido, original);
    assert_eq!(arquivos_na(&documentos), ["ata da reunião.pdf"]);
    assert!(
        arquivos_na(pasta).is_empty(),
        "o Salvar como não passa pela pasta do Conversa"
    );
    fechar_o_aviso(ui, &a);

    // O nome com o `:` chega sanitizado ao diálogo.
    let minha = linha_pronta(ui, &c, item_de(6), true, "contrato: final.docx");
    assert!(ui.click(minha.salvar_como));
    deixar_andar(ui);
    assert_eq!(
        dialogo.pedidos().last().map(|p| p.file_name.as_str()),
        Some("contrato_ final.docx")
    );

    // O anexo que o servidor não tem: o "Não foi possível baixar", com o motivo do servidor, e
    // nada na pasta.
    let sumiu = linha_pronta(ui, &c, item_de(5), false, "sumiu.txt");
    assert!(ui.click(sumiu.baixar));
    let d = confirmacao(ui);
    assert_eq!(d.lblTitulo.text(ui), "Não foi possível baixar");
    assert_eq!(d.lblMensagem.text(ui), "Anexo não encontrado");
    assert!(ui.click(d.btnConfirmar.id));
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_none()));
    assert!(arquivos_na(pasta).is_empty());
    assert!(aviso_aberto(ui).is_none());
    assert!(abertos.borrow().is_empty());
}

/// O "Abrir" do `.docx` (4.25): o visualizador do Office do app, lendo a cópia para abrir (4.21:
/// em `cache\abertos`, com o nome sanitizado e a marca da internet). Este `.docx` não é um
/// documento de verdade (só o começo de um ZIP): o visualizador mostra o texto do web, e o "Abrir
/// no programa do sistema" dele entrega a cópia ao sistema, sem aviso e sem nada na pasta do
/// "Baixar"; o programa que não abre é o aviso com o mesmo texto.
#[test]
fn o_abrir_do_docx_mostra_o_visualizador_do_office_e_o_abrir_dele_entrega_a_copia() {
    let s = Cenario::montar(true);
    let mut app = conversa::app_com(s.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (abertos, recusar) = instalar_o_programa(ui);
    let c = abrir_o_chat(ui, &s.nucleo);
    let pasta = s.pasta_do_baixar();
    let original = &s.servidor.originais.docx;
    let nao_abriu = "Não foi possível abrir o arquivo. Tente baixar.";

    let minha = linha_pronta(ui, &c, item_de(6), true, "contrato: final.docx");
    assert!(ui.click(minha.abrir));
    assert!(
        esperar(ui, |ui| visualizador_office::aberto(ui)
            .is_some_and(|v| v.lblEstadoOffice.text(ui) == nao_abriu)),
        "o visualizador do Office, com o texto do web"
    );
    let v = visualizador_office::aberto(ui).expect("o visualizador do Office");
    assert_eq!(v.lblNomeOffice.text(ui), "contrato: final.docx");
    let cache = s.no_cache(&original.identificador);
    let copia = cache
        .parent()
        .expect("a pasta do cache")
        .join("abertos")
        .join(&original.identificador)
        .join("contrato_ final.docx");
    assert_eq!(
        PathBuf::from(v.docOffice.file(ui)),
        copia,
        "o DocViewer lê a cópia para abrir"
    );
    salvo_com_a_marca(&copia, original);
    assert_eq!(marca_da_internet(&cache), None, "o cache não ganha a marca");
    assert!(abertos.borrow().is_empty(), "nada no programa do sistema só por abrir");

    // O "Abrir no programa do sistema": a mesma cópia, sem aviso e sem nada na pasta do "Baixar".
    assert!(ui.click(v.btnAbrirOffice.id));
    assert!(
        esperar(ui, |_| !abertos.borrow().is_empty()),
        "abre no programa do sistema"
    );
    assert_eq!(*abertos.borrow(), [copia.display().to_string()]);
    deixar_andar(ui);
    assert!(
        aviso_aberto(ui).is_none() && dialogos::aberto(ui).is_none(),
        "sem aviso"
    );
    assert!(arquivos_na(pasta).is_empty(), "nada na pasta do Baixar");

    // O sistema que não abre: o aviso com o texto do visualizador do web, sem baixar de novo.
    recusar.set(true);
    assert!(ui.click(v.btnAbrirOffice.id));
    let d = confirmacao(ui);
    assert_eq!(d.lblTitulo.text(ui), "Não foi possível abrir");
    assert_eq!(d.lblMensagem.text(ui), nao_abriu);
    assert_eq!(abertos.borrow().len(), 1);
    assert_eq!(s.servidor.downloads.entregues(&original.identificador), 1, "do cache");
}

/// A junção da rodada 2 (o "Abrir" da 4.10 com o visualizador da 4.18; registro `2026-11-15-11`):
/// o "Abrir" do PDF baixa para o cache e abre o visualizador do app, com o nome do anexo e o
/// "Baixar" da linha; nada vai para a pasta nem para o programa do sistema. O "Baixar" do
/// visualizador é o da linha: a cópia na pasta, com a marca, e o aviso, sem baixar de novo.
#[test]
fn o_abrir_do_pdf_mostra_o_visualizador_do_app_com_o_baixar_da_linha() {
    let s = Cenario::montar(true);
    let mut app = conversa::app_com(s.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (abertos, _) = instalar_o_programa(ui);
    let c = abrir_o_chat(ui, &s.nucleo);
    let pdf = linha_pronta(ui, &c, item_de(1), false, "relatorio.pdf");
    let pasta = s.pasta_do_baixar();
    let original = &s.servidor.originais.pdf;

    assert!(ui.click(pdf.abrir));
    assert!(
        esperar(ui, |ui| visualizador_pdf::aberto(ui).is_some()),
        "o visualizador de PDF do app"
    );
    let v = visualizador_pdf::aberto(ui).expect("o visualizador");
    assert_eq!(v.lblNomePdf.text(ui), "relatorio.pdf");
    assert!(v.btnBaixarPdf.visible(ui), "com o Baixar da linha");
    deixar_andar(ui);
    assert!(arquivos_na(pasta).is_empty(), "nada na pasta só por abrir");
    assert!(abertos.borrow().is_empty(), "nada no programa do sistema");
    assert!(
        aviso_aberto(ui).is_none() && dialogos::aberto(ui).is_none(),
        "sem aviso"
    );
    assert_eq!(s.servidor.pedidos_de(&original.identificador), 1);

    // O "Baixar" do visualizador: o da linha, do cache.
    assert!(ui.click(v.btnBaixarPdf.id));
    let (_, a) = aviso(ui);
    let salvo = pasta.join("relatorio.pdf");
    assert_eq!(
        a.lblMensagem.text(ui),
        format!("relatorio.pdf foi salvo em {}.", pasta.display())
    );
    salvo_com_a_marca(&salvo, original);
    assert_eq!(s.servidor.pedidos_de(&original.identificador), 1, "sem baixar de novo");
}

#[test]
fn sem_a_pasta_downloads_o_baixar_avisa_e_nao_baixa() {
    let s = Cenario::montar(false);
    let mut app = conversa::app_com(s.nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let (abertos, _) = instalar_o_programa(ui);
    let c = abrir_o_chat(ui, &s.nucleo);
    let pdf = linha_pronta(ui, &c, item_de(1), false, "relatorio.pdf");
    assert!(ui.click(pdf.baixar));
    let d = confirmacao(ui);
    assert_eq!(d.lblTitulo.text(ui), "Não foi possível baixar");
    assert_eq!(
        d.lblMensagem.text(ui),
        "A pasta Downloads não foi encontrada neste computador."
    );
    assert_eq!(
        s.servidor.pedidos_de(&s.servidor.originais.pdf.identificador),
        0,
        "sem a pasta, nada é baixado"
    );
    assert!(abertos.borrow().is_empty());
}

fn pasta_das_fotos() -> PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// A foto de `form` (a janela principal ou um diálogo), na escala de 1,5.
fn fotografar(h: &mut aylis::headless::Headless, form: ComponentId, nome: &str) {
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    for _ in 0..20 {
        h.ui.process_posted();
        h.settle();
        std::thread::sleep(Duration::from_millis(5));
    }
    h.advance(1.0);
    h.settle();
    let (largura, altura) =
        h.ui.control(form)
            .map(|cb| (cb.width(), cb.height()))
            .expect("o tamanho do form");
    let png =
        h.ui.render_png(form, largura, altura, 1.5)
            .expect("o renderizador fora da tela");
    std::fs::write(fotos.join(nome), png).expect("a foto gravada");
}

/// As fotos dos arquivos (as linhas na bolha, o aviso "Arquivo salvo" e a confirmação do tipo
/// perigoso), desenhadas pelo renderizador da janela, fora da tela, com os servidores falsos (para
/// a comparação visual, 👤). O "Baixar" da foto grava em `target/fotos/baixados`, para conferir a
/// marca com `Get-Item -Stream Zone.Identifier`. Não roda com os outros testes:
/// `cargo test -p conversa --test baixar_arquivos fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_dos_arquivos() {
    let baixados = pasta_das_fotos().join("baixados");
    let s = Cenario::montar_com(|_| Some(baixados.clone()));
    let mut h = conversa::app_com(s.nucleo.clone()).expect("o app abre").headless();
    let (_abertos, _) = instalar_o_programa(&mut h.ui);
    let c = abrir_o_chat(&mut h.ui, &s.nucleo);
    let principal = h.form().expect("a janela principal");
    let pdf = linha_pronta(&mut h.ui, &c, item_de(1), false, "relatorio.pdf");
    let exe = linha_pronta(&mut h.ui, &c, item_de(3), false, "instalador.exe");
    linha_pronta(&mut h.ui, &c, item_de(6), true, "contrato: final.docx");
    fotografar(&mut h, principal, "bolha-de-arquivo.png");

    assert!(h.ui.click(pdf.baixar));
    let (form, a) = aviso(&mut h.ui);
    fotografar(&mut h, form, "arquivo-salvo.png");
    fechar_o_aviso(&mut h.ui, &a);

    assert!(h.ui.click(exe.baixar));
    confirmacao(&mut h.ui);
    let form = dialogos::aberto(&h.ui).expect("a confirmação");
    fotografar(&mut h, form, "arquivo-perigoso.png");
    eprintln!(
        "o arquivo salvo, para o Get-Item -Stream Zone.Identifier: {}",
        baixados.join("relatorio.pdf").display()
    );
}
