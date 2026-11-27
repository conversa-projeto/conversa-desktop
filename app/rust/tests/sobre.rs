//! Teste da 9.3 e da 9.5 (`TODO.md`, FC-906, FC-907, DSK-20, DSK-32): a aba Sobre das
//! Configurações, sem janela de verdade, com o banco em memória, o socket falso e um servidor falso
//! (nada sai da máquina).
//!
//! - a versão é uma só: a do `Cargo.toml` do workspace, a do `publish.version` do
//!   `Conversa.aylisproj` (a que o `aylis-tool publish` põe no instalador) e a dos dados de versão
//!   do `conversa.exe` (que o `aylis-build` grava);
//! - o Sobre mostra "Versão x.y.z" e a lista dos avisos de terceiros inteira, linha a linha (a
//!   conferência com o grafo é o `avisos_de_terceiros.rs`).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::controls::VirtualList;
use aylis::core::{ComponentId, EventArgs, Key, KeyEvent, Modifiers, Ui};
use conversa::generated::{FrmConversas, Label};
use conversa::telas::configuracoes::ligacao as configuracoes;
use conversa::telas::configuracoes::sobre::{self, VERSAO, avisos};
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-do-sobre";
/// A Ana, a conta da sessão.
const EU: i64 = 7;

fn raiz() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// O texto em UTF-16 (little-endian), como o Windows guarda os dados de versão.
fn utf16(texto: &str) -> Vec<u8> {
    texto.encode_utf16().flat_map(u16::to_le_bytes).collect()
}

/// O valor de uma chave do `StringFileInfo` do executável: o texto UTF-16 logo depois da chave
/// (passado o enchimento de zeros do alinhamento do recurso).
fn valor_dos_dados_de_versao(exe: &[u8], chave: &str) -> Option<String> {
    let procurada = utf16(&format!("{chave}\0"));
    let inicio = exe.windows(procurada.len()).position(|w| w == procurada.as_slice())? + procurada.len();
    let unidades: Vec<u16> = exe[inicio..]
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| u16::from_le_bytes(*b))
        .skip_while(|&u| u == 0)
        .take_while(|&u| u != 0)
        .take(64)
        .collect();
    Some(String::from_utf16_lossy(&unidades))
}

#[test]
fn a_versao_e_a_mesma_no_cargo_no_projeto_e_no_exe() {
    assert_eq!(VERSAO, env!("CARGO_PKG_VERSION"));
    let projeto: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(raiz().join("app/Conversa.aylisproj")).expect("o .aylisproj"))
            .expect("o JSON do projeto");
    assert_eq!(
        projeto["publish"]["version"].as_str(),
        Some(VERSAO),
        "o publish.version do Conversa.aylisproj (a do instalador) é a do Cargo.toml do workspace"
    );
    assert_ne!(
        projeto["publish"]["version_from_git_tag"].as_bool(),
        Some(true),
        "a versão vem do projeto, não da tag do git"
    );
    if cfg!(all(windows, target_env = "msvc")) {
        let exe = std::fs::read(env!("CARGO_BIN_EXE_conversa")).expect("o conversa.exe");
        for chave in ["ProductVersion", "FileVersion"] {
            assert_eq!(
                valor_dos_dados_de_versao(&exe, chave).as_deref(),
                Some(VERSAO),
                "o {chave} dos dados de versão do conversa.exe"
            );
        }
    }
    assert_eq!(sobre::texto_da_versao(), format!("Versão {VERSAO}"));
}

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

async fn subir_o_servidor() -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    let lista = fixtures::ler("conversas-casos.json");
    http.despachar(move |r| match (r.metodo.as_str(), r.caminho()) {
        ("GET", "/api/usuario/permissoes") => Some(RespostaFalsa::json(200, "[]")),
        ("GET", "/api/mensagens") => Some(RespostaFalsa::json(200, "[]")),
        ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &lista)),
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
            ler_as_permissoes: true,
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

/// A janela aberta, na conta, com o foco e a lista carregada; `altura` deixa o Sobre inteiro à
/// vista na foto.
fn abrir_a_janela(ui: &mut Ui, altura: f32) -> ComponentId {
    let janela = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(janela).expect("abre");
    if let Some(base) = ui.control_mut(janela) {
        base.set_size(1100.0, altura);
    }
    ui.process_posted();
    ui.update_layout();
    ui.fire(janela, "on_activate", &EventArgs::None);
    assert!(
        esperar(ui, |ui| FrmConversas::components(ui)
            .is_some_and(|c| c.lstConversas.item_count(ui) > 0)),
        "a lista de conversas chega"
    );
    janela
}

/// Ctrl+, abre as Configurações (8.10); o grupo Sobre à mostra.
fn abrir_o_sobre(ui: &mut Ui, janela: ComponentId) -> conversa::generated::FrmConfiguracoesComponents {
    let tecla = KeyEvent {
        key: Key::Char(','),
        modifiers: Modifiers {
            ctrl: true,
            ..Modifiers::default()
        },
        ..KeyEvent::default()
    };
    ui.key_down(janela, tecla);
    assert!(
        esperar(ui, |ui| configuracoes::aberto(ui).is_some()),
        "as Configurações abrem"
    );
    let c = configuracoes::aberto(ui).expect("as Configurações");
    ui.click(c.btnGrupoSobre.id);
    for _ in 0..3 {
        ui.process_posted();
        ui.update_layout();
    }
    c
}

#[test]
fn o_sobre_mostra_a_versao_e_todos_os_avisos_de_terceiros() {
    let rt = runtime();
    let servidor = rt.block_on(subir_o_servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    let ui = &mut h.ui;
    let janela = abrir_a_janela(ui, 760.0);
    let c = abrir_o_sobre(ui, janela);
    assert!(c.lytAbaSobre.visible(ui), "o Sobre à mostra");
    assert_eq!(c.lblVersao.text(ui), format!("Versão {VERSAO}"));
    let avisos = avisos();
    assert_eq!(
        c.lstAvisos.item_count(ui),
        i64::try_from(avisos.len()).expect("a contagem"),
        "uma linha por aviso"
    );
    assert_eq!(c.lblQuantosAvisos.text(ui), format!("{} componentes", avisos.len()));
    assert!(
        esperar(ui, |ui| VirtualList::part(ui, c.lstAvisos.id, 0, c.lblNomeAviso.id)
            .is_some_and(|id| !Label { id }.text(ui).is_empty())),
        "a primeira linha preenchida"
    );
    let peca = |ui: &Ui, modelo: ComponentId| {
        VirtualList::part(ui, c.lstAvisos.id, 0, modelo)
            .map(|id| Label { id }.text(ui))
            .unwrap_or_default()
    };
    assert_eq!(peca(ui, c.lblNomeAviso.id), sobre::nome_com_versao(&avisos[0]));
    assert_eq!(peca(ui, c.lblLicencaAviso.id), avisos[0].licenca);
    assert_eq!(peca(ui, c.lblOrigemAviso.id), sobre::origem_e_tipo(&avisos[0]));
}

fn pasta_das_fotos() -> PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// A foto do Sobre inteiro (a versão, os atalhos e o começo dos avisos), desenhada pelo
/// renderizador da janela, fora da tela (👤 olhar). Não roda com os outros testes:
/// `cargo test -p conversa --test sobre fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_do_sobre() {
    let fotos = pasta_das_fotos();
    std::fs::create_dir_all(&fotos).expect("a pasta das fotos");
    let rt = runtime();
    let servidor = rt.block_on(subir_o_servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    let janela = abrir_a_janela(&mut h.ui, 1500.0);
    abrir_o_sobre(&mut h.ui, janela);
    for _ in 0..20 {
        h.ui.process_posted();
        h.settle();
        std::thread::sleep(Duration::from_millis(5));
    }
    let _ = h.render_png();
    h.advance(1.0);
    let png = h.render_png_scaled(1.0).expect("o renderizador fora da tela");
    std::fs::write(fotos.join("sobre-versao-e-avisos.png"), png).expect("a foto gravada");
}
