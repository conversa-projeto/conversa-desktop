//! Teste da 4.18 (`TODO.md`, FC-411, ANX-06; W `components/VisualizadorPdf.vue`, K `feature/chat`
//! `VisualizadorPdf.kt`): o visualizador de PDF sem janela de verdade, com o banco em memória, o
//! servidor e o socket falsos e o cache de anexos numa pasta temporária (nada sai da máquina). O
//! PDF é feito aqui (três páginas A4, com o `xref` certo) e posto no cache com o SHA-256 dele, como
//! o `DownloadsRepositorio::baixar` deixa.
//!
//! - um PDF de três páginas abre por cima da janela, com o nome, "1 / 3" e "100%"; o End vai à
//!   última página, o Home volta; o zoom anda de 25% em 25%, entre 50% e 300%, e o número volta a
//!   100%; o da roda com o Ctrl aparece na barra;
//! - o "Abrir" entrega ao programa do sistema (o `AppLink::open_app`, como os outros "Abrir") a
//!   cópia com o nome saneado, terminada em `.pdf` e com a marca da internet (o `Zone.Identifier`
//!   com a zona 3, como o "Baixar"); sem programa para PDF, o aviso com o texto do web; o
//!   "Baixar" chama quem abriu; as letras não vão para o campo do chat; o Esc fecha, e o foco volta
//!   ao campo;
//! - o PDF estragado e o anexo que não está no cache mostram o texto do web;
//! - o fim da sessão fecha o visualizador e apaga a cópia com o nome.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::core::pages::RecordingCanvas;
use aylis::core::platform::LinkService;
use aylis::core::{ComponentId, EventArgs, Key, KeyEvent, Modifiers, PointF, Ui, WheelEvent};
use conversa::componentes::dialogos;
use conversa::generated::{FrmConfirmacao, FrmPrincipal, FrmVisualizadorPdfComponents};
use conversa::telas::chat::ligacao as chat;
use conversa::telas::visualizador_pdf::ligacao as visualizador;
use conversa_banco::Banco;
use conversa_dados::{COTA_PADRAO, CacheDeAnexos, ConfigDoNucleo, Nucleo, resumir};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_sistema::arquivos::marca_da_internet;
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-do-visualizador-de-pdf";
/// A direta com o Bruno (8), da *fixture* `conversas-casos.json`.
const DIRETA: i64 = 42;
/// A Ana, dona da sessão.
const EU: i64 = 7;
/// O nome do anexo, como o servidor manda (com o `:`, que o Windows não aceita).
const NOME: &str = "Contrato: versão final.pdf";
/// O texto do web para o PDF que não abre.
const NAO_ABRIU: &str = "Não foi possível abrir o PDF. Tente baixar o arquivo.";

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

/// O que o app mandou o sistema abrir: os arquivos (`AppLink::open_app`) e os endereços
/// (`open_url`).
#[derive(Clone, Default)]
struct Abertos {
    arquivos: Rc<RefCell<Vec<String>>>,
    enderecos: Rc<RefCell<Vec<String>>>,
    recusar: Rc<Cell<bool>>,
}

/// O programa do sistema, falso: anota o que o app manda abrir e não abre nada; o arquivo vai pelo
/// `open_app`, como no vídeo, no HTML e nos do Office (o endereço é recusado); com o `recusar`, a
/// recusa do sistema (sem programa para PDF).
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

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime")
}

/// O servidor falso: a lista da *fixture*, os contatos e a direta 42 com uma mensagem do Bruno.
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
        "conteudos": [{"id": 9001, "ordem": 1, "tipo": 3, "conteudo": "contrato.pdf"}],
    }])
    .to_string();
    http.despachar(move |r| match (r.metodo.as_str(), r.caminho()) {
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

/// O núcleo com o banco em memória, o cache de anexos em `pasta\cache`, o servidor e o socket
/// falsos e a sessão da Ana (7).
fn nucleo_na_conta(
    rt: &tokio::runtime::Runtime,
    pasta: &Path,
    servidor: &ServidorHttpFalso,
    socket: &Arc<SocketFalso>,
) -> Nucleo {
    let cache = CacheDeAnexos::abrir(pasta.join("cache"), COTA_PADRAO).expect("o cache de anexos");
    let nucleo = Nucleo::montar(
        rt.handle().clone(),
        ConfigDoNucleo {
            preferencias: Some(Arc::new(
                PreferenciasStore::abrir(pasta.join("preferencias.json")).expect("preferências"),
            )),
            sessao: Some(Arc::new(SessaoStore::novo(pasta.join("sessao.dat"), CifradorFalso))),
            banco: Some(Arc::new(Banco::em_memoria().expect("banco"))),
            cache_de_anexos: Some(Arc::new(cache)),
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            abrir_socket: Some(Arc::clone(socket) as Arc<dyn AbrirSocket>),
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

/// Um PDF de `paginas` páginas A4, cada uma com uma faixa colorida, o título "Página N" e uma
/// linha no pé, com o `xref` certo (o `DocViewer` lê pelo hayro).
fn pdf_de(paginas: usize) -> Vec<u8> {
    let cores = ["0 0.49 1", "0.26 0.63 0.28", "0.9 0.22 0.21"];
    // 1: o catálogo; 2: a árvore das páginas; 3: a fonte; depois, a página e o conteúdo de cada uma.
    let filhas: Vec<String> = (0..paginas).map(|i| format!("{} 0 R", 4 + 2 * i)).collect();
    let mut objetos = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        format!("<< /Type /Pages /Kids [{}] /Count {paginas} >>", filhas.join(" ")),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_string(),
    ];
    for i in 0..paginas {
        let conteudo = format!(
            "{} rg 56 640 483 150 re f\n0 g BT /F1 40 Tf 72 560 Td (P\\341gina {}) Tj ET\n0.5 g 56 100 483 2 re f",
            cores[i % cores.len()],
            i + 1
        );
        objetos.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 3 0 R >> >> /Contents {} 0 R >>",
            5 + 2 * i
        ));
        objetos.push(format!(
            "<< /Length {} >>\nstream\n{conteudo}\nendstream",
            conteudo.len()
        ));
    }
    let mut pdf = b"%PDF-1.4\n".to_vec();
    let mut posicoes = Vec::new();
    for (n, objeto) in objetos.iter().enumerate() {
        posicoes.push(pdf.len());
        pdf.extend_from_slice(format!("{} 0 obj\n{objeto}\nendobj\n", n + 1).as_bytes());
    }
    let xref = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objetos.len() + 1).as_bytes());
    for posicao in posicoes {
        pdf.extend_from_slice(format!("{posicao:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            objetos.len() + 1
        )
        .as_bytes(),
    );
    pdf
}

/// Os `bytes` no cache do núcleo com o SHA-256 deles, como o download deixa. Devolve o arquivo.
fn no_cache(nucleo: &Nucleo, bytes: &[u8]) -> PathBuf {
    let cache = nucleo.downloads().cache().expect("o núcleo com o cache");
    let entrada = cache.pasta().with_file_name("entrada.pdf");
    std::fs::write(&entrada, bytes).expect("o PDF do teste");
    let (identificador, _) = resumir(&entrada).expect("o SHA-256");
    let arquivo = cache.pasta().join(identificador);
    std::fs::rename(&entrada, &arquivo).expect("no cache");
    arquivo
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

/// A janela principal aberta, na conta.
fn abrir_a_janela(ui: &mut Ui) -> ComponentId {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    ui.update_layout();
    principal
}

/// O chat da direta aberto, com o foco no campo de mensagem.
fn abrir_o_chat(ui: &mut Ui, nucleo: &Nucleo) -> ComponentId {
    chat::abrir(ui, nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(
        esperar(ui, |ui| c.lstMensagens.item_count(ui) == 1),
        "a mensagem do Bruno"
    );
    chat::focar_o_campo(ui);
    c.memMensagem.id
}

/// O visualizador aberto, com o PDF lido (as páginas à mostra) ou com o erro.
fn esperar_o_pdf(ui: &mut Ui) -> FrmVisualizadorPdfComponents {
    let v = visualizador::aberto(ui).expect("o visualizador aberto");
    assert!(
        esperar(ui, |ui| v.docPdf.visible(ui) || v.lblEstadoPdf.text(ui) == NAO_ABRIU),
        "o PDF lido"
    );
    v
}

/// Pinta a janela (o `DocViewer` mede as páginas na pintura, e a rolagem vai até onde elas vão).
fn pintar(ui: &mut Ui, janela: ComponentId) {
    let mut canvas = RecordingCanvas::new(None);
    ui.paint(janela, &mut canvas);
}

fn tecla(ui: &mut Ui, janela: ComponentId, key: Key) {
    ui.key_down(
        janela,
        KeyEvent {
            key,
            ..KeyEvent::default()
        },
    );
    ui.process_posted();
    ui.update_layout();
}

/// O relógio da tela anda o bastante para o `Timer` da barra olhar o `DocViewer`.
fn a_barra_olha(ui: &mut Ui) {
    ui.advance(f64::from(visualizador::INTERVALO_DA_BARRA) / 1000.0 + 0.05);
    ui.process_posted();
    ui.update_layout();
}

fn clicar(ui: &mut Ui, id: ComponentId) {
    assert!(ui.click(id), "o clique chegou");
    ui.process_posted();
    ui.update_layout();
}

/// A largura da página, em px: o zoom do `DocViewer` vezes a área dele menos a margem (12 + 12).
fn pagina(ui: &Ui, v: &FrmVisualizadorPdfComponents) -> f32 {
    let area = ui.absolute_rect(v.docPdf.id).map(|r| r.width).expect("as páginas") - 24.0;
    let zoom = ui
        .get::<aylis::docview::DocViewer>(v.docPdf.id)
        .map(|d| d.zoom)
        .expect("o DocViewer");
    (zoom * area).round()
}

#[test]
fn um_pdf_de_tres_paginas_abre_e_navega_e_o_esc_devolve_o_campo() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let abertos = Abertos::default();
    ui.services_mut().links = Some(Box::new(ProgramaFalso(abertos.clone())));
    let janela = abrir_a_janela(ui);
    let campo = abrir_o_chat(ui, &nucleo);
    assert_eq!(ui.focused(janela), Some(campo), "o foco no campo do chat");
    let bytes = pdf_de(3);
    let arquivo = no_cache(&nucleo, &bytes);
    let baixados = Rc::new(Cell::new(0));
    let contar = Rc::clone(&baixados);

    let form = visualizador::abrir(
        ui,
        &nucleo,
        arquivo.clone(),
        NOME,
        Some(Box::new(move |_| contar.set(contar.get() + 1))),
    )
    .expect("o visualizador abre");
    ui.update_layout();

    // Por cima da janela inteira, com o nome e o "Carregando PDF..." enquanto a cópia sai.
    let v = visualizador::aberto(ui).expect("o visualizador aberto");
    assert_eq!(v.form.id, form);
    assert_eq!(ui.children(janela).last(), Some(&form), "o último da janela, por cima");
    assert_eq!(ui.absolute_rect(form), ui.absolute_rect(janela), "a janela inteira");
    assert_eq!(v.lblNomePdf.text(ui), NOME, "o nome do anexo, como veio");
    if !v.docPdf.visible(ui) {
        assert_eq!(v.lblEstadoPdf.text(ui), "Carregando PDF...");
        assert_eq!(ui.focused(janela), Some(v.btnFecharPdf.id), "o foco no Fechar");
    }
    assert!(v.btnBaixarPdf.visible(ui), "com quem baixa, o Baixar");

    // Aberto: as páginas, "1 / 3", "100%" e o foco nelas.
    let v = esperar_o_pdf(ui);
    assert!(
        v.docPdf.visible(ui) && !v.lytEstadoPdf.visible(ui),
        "as páginas à mostra"
    );
    assert_eq!(
        ui.get::<aylis::docview::DocViewer>(v.docPdf.id).map(|d| d.page_count()),
        Some(3)
    );
    assert_eq!(v.lblPaginasPdf.text(ui), "1 / 3");
    assert_eq!(v.btnZoomPdf.text(ui), "100%");
    assert_eq!(pagina(ui, &v), 900.0, "em 100%, a página em 900 px, como no web");
    assert_eq!(ui.focused(janela), Some(v.docPdf.id), "o foco nas páginas");
    assert!(v.btnAbrirPdf.visible(ui), "com a cópia pronta, o Abrir");

    // A cópia com o nome saneado, terminada em .pdf, fora do cache dos anexos.
    let cache = nucleo.downloads().cache().expect("o cache").pasta().to_path_buf();
    let identificador = arquivo.file_name().expect("o nome").to_string_lossy().into_owned();
    let copia = cache
        .join("abertos")
        .join(&identificador)
        .join("Contrato_ versão final.pdf");
    assert_eq!(PathBuf::from(v.docPdf.file(ui)), copia);
    assert_eq!(std::fs::read(&copia).expect("a cópia"), bytes);
    // A marca da internet do "Baixar" (a pendência da junção da rodada 2, na 4.21), sem endereço.
    let marca = marca_da_internet(&copia).expect("a cópia com o Zone.Identifier");
    assert!(
        marca.contains("[ZoneTransfer]") && marca.contains("ZoneId=3") && !marca.contains("Url"),
        "{marca:?}"
    );
    assert_eq!(marca_da_internet(&arquivo), None, "o cache não ganha a marca");

    // O End vai à última página; o Home volta (a barra segue pelo Timer).
    pintar(ui, janela);
    tecla(ui, janela, Key::End);
    a_barra_olha(ui);
    assert_eq!(v.lblPaginasPdf.text(ui), "3 / 3", "o End");
    tecla(ui, janela, Key::Home);
    a_barra_olha(ui);
    assert_eq!(v.lblPaginasPdf.text(ui), "1 / 3", "o Home");
    tecla(ui, janela, Key::PageDown);
    tecla(ui, janela, Key::PageDown);
    tecla(ui, janela, Key::PageDown);
    a_barra_olha(ui);
    assert_eq!(v.lblPaginasPdf.text(ui), "2 / 3", "o PageDown desce a página");

    // O zoom de 25% em 25%, até 300%; o número volta a 100%; até 50%.
    clicar(ui, v.btnAumentarPdf.id);
    assert_eq!((pagina(ui, &v), v.btnZoomPdf.text(ui)), (1125.0, "125%".to_string()));
    for _ in 0..7 {
        clicar(ui, v.btnAumentarPdf.id);
    }
    assert_eq!((pagina(ui, &v), v.btnZoomPdf.text(ui)), (2700.0, "300%".to_string()));
    assert!(
        !v.btnAumentarPdf.enabled(ui) && v.btnDiminuirPdf.enabled(ui),
        "no máximo"
    );
    clicar(ui, v.btnZoomPdf.id);
    assert_eq!((pagina(ui, &v), v.btnZoomPdf.text(ui)), (900.0, "100%".to_string()));
    clicar(ui, v.btnDiminuirPdf.id);
    clicar(ui, v.btnDiminuirPdf.id);
    assert_eq!((pagina(ui, &v), v.btnZoomPdf.text(ui)), (450.0, "50%".to_string()));
    assert!(
        !v.btnDiminuirPdf.enabled(ui) && v.btnAumentarPdf.enabled(ui),
        "no mínimo"
    );
    clicar(ui, v.btnZoomPdf.id);

    // A roda com o Ctrl (o zoom do próprio DocViewer) aparece na barra.
    let meio = ui
        .absolute_rect(v.docPdf.id)
        .map(|r| PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0))
        .expect("o lugar das páginas");
    ui.wheel(
        janela,
        WheelEvent {
            position: meio,
            delta: PointF::new(0.0, 120.0),
            modifiers: Modifiers {
                ctrl: true,
                ..Modifiers::default()
            },
            ..WheelEvent::default()
        },
    );
    a_barra_olha(ui);
    assert_eq!(v.btnZoomPdf.text(ui), "110%", "o zoom da roda na barra");
    assert_eq!(pagina(ui, &v), 990.0);
    clicar(ui, v.btnAumentarPdf.id);
    assert_eq!(v.btnZoomPdf.text(ui), "135%", "o passo segue da roda");

    // A janela na menor largura (720): o zoom da barra fica, e a página acompanha a área (696 px em
    // 100%).
    let principal = FrmPrincipal::components(ui).expect("principal").form;
    principal.set_width(ui, 720.0);
    ui.invalidate();
    ui.update_layout();
    a_barra_olha(ui);
    assert_eq!(v.btnZoomPdf.text(ui), "135%");
    assert_eq!(pagina(ui, &v), 940.0, "135% de 696 px");
    principal.set_width(ui, 1100.0);
    ui.invalidate();
    ui.update_layout();
    a_barra_olha(ui);
    assert_eq!(pagina(ui, &v), 1215.0, "135% de 900 px");

    // O "Abrir": a cópia com o nome, no programa do sistema (o `open_app`, como os outros "Abrir";
    // nenhum endereço). O "Baixar": quem abriu.
    clicar(ui, v.btnAbrirPdf.id);
    assert_eq!(*abertos.arquivos.borrow(), [copia.to_string_lossy().into_owned()]);
    assert!(abertos.enderecos.borrow().is_empty(), "nenhum endereço");
    clicar(ui, v.btnBaixarPdf.id);
    assert_eq!(baixados.get(), 1);
    // Sem programa para PDF (o sistema recusa): o aviso com o texto do web, e nada abre.
    abertos.recusar.set(true);
    clicar(ui, v.btnAbrirPdf.id);
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_some()), "o aviso abre");
    let aviso = dialogos::aberto(ui).expect("o aviso");
    let d = FrmConfirmacao::components_of(ui, aviso).expect("os componentes do aviso");
    assert_eq!(d.lblMensagem.text(ui), NAO_ABRIU);
    assert!(ui.click(d.btnConfirmar.id));
    assert!(esperar(ui, |ui| dialogos::aberto(ui).is_none()), "o aviso fecha");
    assert_eq!(abertos.arquivos.borrow().len(), 1, "a recusa não abriu nada");
    assert!(abertos.enderecos.borrow().is_empty(), "nem pelo endereço");
    abertos.recusar.set(false);

    // As letras e o espaço ficam no visualizador (o campo do chat, por baixo, não as recebe).
    ui.set_focus(v.btnFecharPdf.id);
    tecla(ui, janela, Key::Char('a'));
    tecla(ui, janela, Key::Space);
    assert_eq!(ui.focused(janela), Some(v.btnFecharPdf.id), "a letra não leva ao campo");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat");
    assert_eq!(c.memMensagem.text(ui), "", "nada no campo");

    // O Esc fecha, e o foco volta ao campo.
    tecla(ui, janela, Key::Escape);
    assert!(visualizador::aberto(ui).is_none(), "fechou");
    assert!(!ui.children(janela).contains(&form) && !ui.contains(form));
    assert_eq!(ui.focused(janela), Some(campo), "o foco de volta no campo");
    assert!(arquivo.is_file(), "o anexo continua no cache");
}

#[test]
fn o_pdf_estragado_e_o_que_saiu_do_cache_mostram_o_texto_do_web() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);

    // O estragado: o DocViewer não lê; o texto do web, sem as páginas e o zoom. O "Abrir" fica
    // (o programa do sistema pode ler), e o "Baixar" não aparece sem quem baixe.
    let estragado = no_cache(&nucleo, b"%PDF-1.4\nisto nao e um PDF de verdade\n");
    visualizador::abrir(ui, &nucleo, estragado, "estragado.pdf", None).expect("abre");
    let v = esperar_o_pdf(ui);
    assert_eq!(v.lblEstadoPdf.text(ui), NAO_ABRIU);
    assert!(v.lytEstadoPdf.visible(ui) && !v.docPdf.visible(ui));
    assert!(!v.lblPaginasPdf.visible(ui), "sem a página");
    for botao in [v.btnDiminuirPdf, v.btnZoomPdf, v.btnAumentarPdf] {
        assert!(!botao.enabled(ui), "sem o zoom");
    }
    assert!(v.btnAbrirPdf.visible(ui) && !v.btnBaixarPdf.visible(ui));
    assert_eq!(ui.focused(janela), Some(v.btnFecharPdf.id), "o foco no Fechar");

    // O que saiu do cache (ou nunca entrou): o mesmo texto, e sem o "Abrir" (não há cópia).
    let cache = nucleo.downloads().cache().expect("o cache").pasta().to_path_buf();
    let fora = cache.join("f".repeat(64));
    let anterior = v.form.id;
    visualizador::abrir(ui, &nucleo, fora, "sumiu.pdf", None).expect("abre");
    assert!(!ui.contains(anterior), "o novo no lugar do anterior");
    let v = esperar_o_pdf(ui);
    assert_eq!(v.lblEstadoPdf.text(ui), NAO_ABRIU);
    assert!(!v.btnAbrirPdf.visible(ui), "sem cópia, sem o Abrir");

    // O "Fechar" fecha.
    clicar(ui, v.btnFecharPdf.id);
    assert!(visualizador::aberto(ui).is_none());
}

#[test]
fn o_fim_da_sessao_fecha_o_visualizador_e_apaga_a_copia_com_o_nome() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    abrir_a_janela(ui);
    let arquivo = no_cache(&nucleo, &pdf_de(2));
    visualizador::abrir(ui, &nucleo, arquivo.clone(), NOME, None).expect("abre");
    let v = esperar_o_pdf(ui);
    assert!(v.docPdf.visible(ui));
    let copia = PathBuf::from(v.docPdf.file(ui));
    assert!(copia.is_file());

    let p = FrmPrincipal::components(ui).expect("principal");
    ui.fire(p.btnSairDaConta.id, "on_click", &EventArgs::None);
    assert!(
        esperar(ui, |ui| visualizador::aberto(ui).is_none()
            && !copia.exists()
            && !arquivo.exists()),
        "o visualizador fechou, e a cópia saiu com o cache"
    );
    assert!(!ui.contains(v.form.id));
}

/// A janela escondida (na bandeja ou minimizada; TODO Q.5, FC-959): a barra para de olhar o
/// `DocViewer` (o `tmrPdf`), e a volta a religa, com o PDF onde estava.
#[test]
fn a_janela_escondida_para_a_barra_do_pdf_e_a_volta_a_religa() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let janela = abrir_a_janela(ui);
    let arquivo = no_cache(&nucleo, &pdf_de(2));
    visualizador::abrir(ui, &nucleo, arquivo, NOME, None).expect("abre");
    let v = esperar_o_pdf(ui);
    assert!(v.docPdf.visible(ui) && v.tmrPdf.enabled(ui), "aberto, a barra olha");

    conversa::telas::principal::ligacao::esconder_na_bandeja(ui, janela, &nucleo);
    assert!(!v.tmrPdf.enabled(ui), "escondida, a barra para");
    assert!(visualizador::aberto(ui).is_some(), "o PDF continua aberto");
    conversa::telas::principal::ligacao::trazer_para_frente(ui, janela);
    assert!(v.tmrPdf.enabled(ui), "a volta religa a barra");

    // Minimizada, o mesmo; a barra olha o PDF onde ele estava.
    ui.fire(janela, "on_minimize", &EventArgs::None);
    assert!(!v.tmrPdf.enabled(ui));
    ui.fire(janela, "on_restore", &EventArgs::None);
    assert!(v.tmrPdf.enabled(ui));
    // Minimizada e depois na bandeja (o X na miniatura da barra de tarefas): esconder duas vezes
    // não perde o que a primeira parou.
    ui.fire(janela, "on_minimize", &EventArgs::None);
    conversa::telas::principal::ligacao::esconder_na_bandeja(ui, janela, &nucleo);
    assert!(!v.tmrPdf.enabled(ui));
    conversa::telas::principal::ligacao::trazer_para_frente(ui, janela);
    assert!(v.tmrPdf.enabled(ui), "a volta da bandeja religa a barra");
    pintar(ui, janela);
    a_barra_olha(ui);
    assert_eq!(v.lblPaginasPdf.text(ui), "1 / 2");
}

fn pasta_das_fotos() -> PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// A foto do visualizador com o PDF de três páginas sobre o chat, desenhada pelo renderizador da
/// janela, fora da tela, com os servidores falsos (para a comparação visual com o web, 👤). Não
/// roda com os outros testes: `cargo test -p conversa --test visualizador_pdf foto -- --ignored`.
#[test]
#[ignore = "gera a foto em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn foto_do_visualizador_de_pdf() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    abrir_a_janela(&mut h.ui);
    abrir_o_chat(&mut h.ui, &nucleo);
    let arquivo = no_cache(&nucleo, &pdf_de(3));
    visualizador::abrir(&mut h.ui, &nucleo, arquivo, NOME, Some(Box::new(|_| {}))).expect("abre");
    let v = esperar_o_pdf(&mut h.ui);
    assert!(v.docPdf.visible(&h.ui), "as páginas à mostra");
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    // As páginas são desenhadas numa thread do DocViewer, pedidas na pintura: algumas voltas.
    for _ in 0..30 {
        let _ = h.render_png();
        h.ui.process_posted();
        h.settle();
        std::thread::sleep(Duration::from_millis(20));
    }
    h.advance(1.0);
    let png = h.render_png_scaled(1.5).expect("o renderizador fora da tela");
    std::fs::write(fotos.join("visualizador-pdf.png"), png).expect("a foto gravada");
}
