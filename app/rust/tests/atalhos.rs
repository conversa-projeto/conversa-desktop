//! Teste da 8.10 (`TODO.md`, FC-819, DSK-12; doc 03 §7.1): os atalhos de teclado da janela
//! principal, sem janela de verdade, com o banco em memória, o socket falso e um servidor falso
//! (nada sai da máquina).
//!
//! - Ctrl+K e Ctrl+N levam à seção Chat com o foco no "Pesquisar..." da lista (a "Nova conversa");
//!   Ctrl+Shift+N abre o "Criar grupo";
//! - Ctrl+Tab e Alt+↓ abrem a conversa de baixo na lista, Ctrl+Shift+Tab e Alt+↑ a de cima, dando
//!   a volta nas pontas, inclusive com o foco no campo de mensagem (o `appAtalhos` recebe a tecla
//!   antes do controle);
//! - Ctrl+F clica na lupa do cabeçalho do chat, só com ela ligada (a pesquisa é a 8.6);
//! - com a janela principal sem o foco, os atalhos dela não valem; o Ctrl+Shift+M só vale com
//!   chamada, e o Ctrl+Shift+F abre a pesquisa em todos os chats (8.5);
//! - a aba Sobre das Configurações tem a tabela dos atalhos.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aylis::core::{ComponentId, EventArgs, Key, KeyEvent, Modifiers, Ui};
use conversa::generated::{FrmConversas, FrmConversasComponents, FrmCriarGrupo};
use conversa::telas::chat::ligacao as chat;
use conversa::telas::configuracoes::ligacao as configuracoes;
use conversa::telas::principal::Secao;
use conversa::telas::principal::atalhos;
use conversa::telas::principal::ligacao::secao_atual;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-dos-atalhos";
/// A Ana, a conta da sessão.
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

/// O servidor falso: a lista de conversas dos casos, sem mensagens, e as permissões (com a
/// `grupo`, o "Novo grupo" fica à mostra).
async fn subir_o_servidor() -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    let lista = fixtures::ler("conversas-casos.json");
    let permissoes = Arc::new(Mutex::new(vec!["grupo", "chamada_audio"]));
    http.despachar(move |r| match (r.metodo.as_str(), r.caminho()) {
        ("GET", "/api/usuario/permissoes") => {
            let codigos = permissoes.lock().expect("as permissões").clone();
            Some(RespostaFalsa::json(
                200,
                &serde_json::to_string(&codigos).expect("json"),
            ))
        }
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
        let mut permissoes = nucleo.permissoes().de_uso().assinar();
        permissoes
            .wait_for(|p| p.carregou())
            .await
            .expect("as permissões da sessão");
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

/// A janela aberta, na conta, com o foco (o `on_activate` da plataforma) e a lista carregada.
fn abrir_a_janela(ui: &mut Ui) -> (ComponentId, FrmConversasComponents) {
    let janela = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(janela).expect("abre");
    if let Some(base) = ui.control_mut(janela) {
        base.set_size(1100.0, 760.0);
    }
    ui.process_posted();
    ui.update_layout();
    focar_a_janela(ui, janela, true);
    assert!(
        esperar(ui, |ui| FrmConversas::components(ui)
            .is_some_and(|c| c.lstConversas.item_count(ui) > 0)),
        "a lista de conversas chega"
    );
    let lista = FrmConversas::components(ui).expect("a lista");
    (janela, lista)
}

/// O aviso da plataforma de que a janela ganhou (`true`) ou perdeu o foco.
fn focar_a_janela(ui: &mut Ui, janela: ComponentId, foco: bool) {
    let evento = if foco { "on_activate" } else { "on_deactivate" };
    ui.fire(janela, evento, &EventArgs::None);
    ui.process_posted();
    ui.update_layout();
}

fn tecla_com(key: Key, ctrl: bool, shift: bool, alt: bool) -> KeyEvent {
    KeyEvent {
        key,
        modifiers: Modifiers {
            ctrl,
            shift,
            alt,
            ..Modifiers::default()
        },
        ..KeyEvent::default()
    }
}

/// Aperta a tecla na janela e deixa o que ela postou rodar.
fn apertar(ui: &mut Ui, janela: ComponentId, key: Key, ctrl: bool, shift: bool, alt: bool) {
    ui.key_down(janela, tecla_com(key, ctrl, shift, alt));
    for _ in 0..3 {
        ui.process_posted();
        ui.update_layout();
    }
}

/// A conversa aberta no chat.
fn aberta(ui: &Ui) -> Option<i64> {
    chat::aberto(ui).map(|(_, id)| id)
}

/// Aperta a tecla e espera o chat mudar de conversa; devolve a nova.
fn trocar(ui: &mut Ui, janela: ComponentId, key: Key, ctrl: bool, shift: bool, alt: bool) -> i64 {
    let antes = aberta(ui);
    apertar(ui, janela, key, ctrl, shift, alt);
    assert!(
        esperar(ui, |ui| aberta(ui).is_some() && aberta(ui) != antes),
        "a tecla {key:?} troca a conversa aberta ({antes:?})"
    );
    aberta(ui).expect("a conversa aberta")
}

#[test]
fn ctrl_k_e_ctrl_n_levam_ao_pesquisar_da_lista_e_ctrl_shift_n_abre_o_criar_grupo() {
    let rt = runtime();
    let servidor = rt.block_on(subir_o_servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    let ui = &mut h.ui;
    let (janela, lista) = abrir_a_janela(ui);

    for letra in ['k', 'n'] {
        // Das Configurações (o Ctrl+, de sempre) para o "Pesquisar..." da lista.
        apertar(ui, janela, Key::Char(','), true, false, false);
        assert_eq!(secao_atual(ui), Secao::Configuracoes);
        apertar(ui, janela, Key::Char(letra), true, false, false);
        assert_eq!(secao_atual(ui), Secao::Chat, "o Ctrl+{letra} mostra o Chat");
        assert_eq!(
            ui.focused(janela),
            Some(lista.edtBusca.id),
            "o Ctrl+{letra} põe o foco no \"Pesquisar...\""
        );
    }

    // A letra sem o Ctrl é do campo: nada muda de seção.
    apertar(ui, janela, Key::Char(','), true, false, false);
    apertar(ui, janela, Key::Char('k'), false, false, false);
    assert_eq!(secao_atual(ui), Secao::Configuracoes, "o K sozinho não é atalho");

    apertar(ui, janela, Key::Char('n'), true, true, false);
    assert!(
        esperar(ui, |ui| FrmCriarGrupo::components(ui)
            .is_some_and(|c| ui.is_open(c.form.id))),
        "o Ctrl+Shift+N abre o \"Criar grupo\""
    );
}

#[test]
fn ctrl_tab_e_alt_setas_trocam_de_conversa_na_ordem_da_lista_dando_a_volta() {
    let rt = runtime();
    let servidor = rt.block_on(subir_o_servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    let ui = &mut h.ui;
    let (janela, _lista) = abrir_a_janela(ui);
    assert_eq!(aberta(ui), None, "nenhuma aberta no começo");

    // Sem conversa aberta, o Ctrl+Tab abre a primeira; depois, uma por uma até dar a volta.
    let primeira = trocar(ui, janela, Key::Tab, true, false, false);
    let mut ordem = vec![primeira];
    loop {
        let proxima = trocar(ui, janela, Key::Tab, true, false, false);
        if proxima == primeira {
            break;
        }
        assert!(!ordem.contains(&proxima), "cada conversa uma vez antes da volta");
        ordem.push(proxima);
        assert!(ordem.len() <= 10, "a volta acontece");
    }
    assert!(
        ordem.len() >= 2,
        "a lista dos casos tem mais de uma conversa: {ordem:?}"
    );
    let ultima = *ordem.last().expect("a última");
    let segunda = ordem[1];

    // Da primeira, para cima, dá a volta até a última (Ctrl+Shift+Tab e Alt+↑).
    assert_eq!(trocar(ui, janela, Key::Tab, true, true, false), ultima);
    assert_eq!(
        trocar(ui, janela, Key::Down, false, false, true),
        primeira,
        "Alt+↓ dá a volta embaixo"
    );
    assert_eq!(
        trocar(ui, janela, Key::Up, false, false, true),
        ultima,
        "Alt+↑ dá a volta em cima"
    );
    assert_eq!(trocar(ui, janela, Key::Down, false, false, true), primeira);

    // Com o foco no campo de mensagem (que usa as setas), o Alt+↓ ainda troca de conversa.
    let (c, _) = chat::aberto(ui).expect("o chat aberto");
    ui.set_focus(c.memMensagem.id);
    assert_eq!(trocar(ui, janela, Key::Down, false, false, true), segunda);
    assert_eq!(secao_atual(ui), Secao::Chat);
}

#[test]
fn ctrl_f_clica_na_lupa_do_chat_so_com_ela_ligada() {
    let rt = runtime();
    let servidor = rt.block_on(subir_o_servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    let ui = &mut h.ui;
    let (janela, _lista) = abrir_a_janela(ui);

    // Sem conversa aberta, nada.
    apertar(ui, janela, Key::Char(','), true, false, false);
    apertar(ui, janela, Key::Char('f'), true, false, false);
    assert_eq!(secao_atual(ui), Secao::Configuracoes, "sem chat, o Ctrl+F não faz nada");

    trocar(ui, janela, Key::Tab, true, false, false);
    let (c, _) = chat::aberto(ui).expect("o chat aberto");
    // A lupa ainda desligada (a pesquisa na conversa é a 8.6): o Ctrl+F não é atalho.
    c.btnPesquisar.set_enabled(ui, false);
    apertar(ui, janela, Key::Char(','), true, false, false);
    assert!(!atalhos::tratar(ui, &tecla_com(Key::Char('f'), true, false, false)));
    apertar(ui, janela, Key::Char('f'), true, false, false);
    assert_eq!(secao_atual(ui), Secao::Configuracoes, "com a lupa desligada, nada");

    // Ligada, o Ctrl+F volta ao Chat e clica nela.
    c.btnPesquisar.set_enabled(ui, true);
    apertar(ui, janela, Key::Char('f'), true, false, false);
    assert_eq!(secao_atual(ui), Secao::Chat, "o Ctrl+F leva à lupa do chat");
}

#[test]
fn sem_o_foco_na_janela_principal_os_atalhos_dela_nao_valem_e_o_mudo_pede_chamada() {
    let rt = runtime();
    let servidor = rt.block_on(subir_o_servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    let ui = &mut h.ui;
    let (janela, _lista) = abrir_a_janela(ui);

    apertar(ui, janela, Key::Char(','), true, false, false);
    focar_a_janela(ui, janela, false);
    assert!(!atalhos::tratar(ui, &tecla_com(Key::Char('k'), true, false, false)));
    apertar(ui, janela, Key::Char('k'), true, false, false);
    assert_eq!(secao_atual(ui), Secao::Configuracoes, "sem o foco, o Ctrl+K não vale");
    apertar(ui, janela, Key::Tab, true, false, false);
    assert_eq!(aberta(ui), None, "sem o foco, o Ctrl+Tab não abre conversa");

    focar_a_janela(ui, janela, true);
    assert!(atalhos::tratar(ui, &tecla_com(Key::Char('k'), true, false, false)));
    ui.process_posted();
    assert_eq!(secao_atual(ui), Secao::Chat, "com o foco de volta, vale");

    // Sem chamada, o Ctrl+Shift+M segue (nem o gerenciador existe nos testes de tela).
    assert!(!atalhos::tratar(ui, &tecla_com(Key::Char('m'), true, true, false)));
    // O Ctrl+Shift+F abre a pesquisa em todos os chats (8.5), como o botão da lista.
    assert!(conversa::telas::pesquisa::ligacao::aberta(ui).is_none());
    assert!(atalhos::tratar(ui, &tecla_com(Key::Char('f'), true, true, false)));
    ui.process_posted();
    assert!(
        conversa::telas::pesquisa::ligacao::aberta(ui).is_some(),
        "a pesquisa em todos os chats"
    );
    conversa::telas::pesquisa::ligacao::fechar(ui);
    ui.process_posted();
    // O Ctrl+M e o Ctrl+Alt+K (o AltGr) não são atalhos.
    assert!(!atalhos::tratar(ui, &tecla_com(Key::Char('m'), true, false, false)));
    assert!(!atalhos::tratar(ui, &tecla_com(Key::Char('k'), true, false, true)));
}

#[test]
fn a_aba_sobre_tem_a_tabela_dos_atalhos() {
    let rt = runtime();
    let servidor = rt.block_on(subir_o_servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    let ui = &mut h.ui;
    let (janela, _lista) = abrir_a_janela(ui);
    apertar(ui, janela, Key::Char(','), true, false, false);
    assert!(
        esperar(ui, |ui| configuracoes::aberto(ui).is_some()),
        "as Configurações abrem"
    );
    let c = configuracoes::aberto(ui).expect("as Configurações");
    ui.click(c.btnGrupoSobre.id);
    ui.process_posted();
    ui.update_layout();
    assert!(c.lytAbaSobre.visible(ui), "a tabela à mostra");
    assert!(!c.estAbaEmDesenvolvimento.visible(ui), "sem o \"Em desenvolvimento\"");
    let linhas: Vec<(String, String)> = [
        (c.lblTeclaPesquisar, c.lblAcaoPesquisar),
        (c.lblTeclaNovaConversa, c.lblAcaoNovaConversa),
        (c.lblTeclaNovoGrupo, c.lblAcaoNovoGrupo),
        (c.lblTeclaProxima, c.lblAcaoProxima),
        (c.lblTeclaAnterior, c.lblAcaoAnterior),
        (c.lblTeclaConfiguracoes, c.lblAcaoConfiguracoes),
        (c.lblTeclaFechar, c.lblAcaoFechar),
        (c.lblTeclaMudo, c.lblAcaoMudo),
        (c.lblTeclaCameraNaChamada, c.lblAcaoCameraNaChamada),
        (c.lblTeclaSairDaChamada, c.lblAcaoSairDaChamada),
        (c.lblTeclaMaisZoom, c.lblAcaoMaisZoom),
        (c.lblTeclaMenosZoom, c.lblAcaoMenosZoom),
        (c.lblTeclaZoomNormal, c.lblAcaoZoomNormal),
    ]
    .into_iter()
    .map(|(tecla, acao)| (tecla.text(ui), acao.text(ui)))
    .collect();
    let teclas: Vec<&str> = linhas.iter().map(|(t, _)| t.as_str()).collect();
    assert_eq!(
        teclas,
        [
            "Ctrl+F",
            "Ctrl+K ou Ctrl+N",
            "Ctrl+Shift+N",
            "Alt+↓ ou Ctrl+Tab",
            "Alt+↑ ou Ctrl+Shift+Tab",
            "Ctrl+,",
            "Esc",
            "Ctrl+Shift+M",
            "Ctrl+Shift+O",
            "Ctrl+Shift+H",
            "Ctrl+= ou Ctrl+roda para cima",
            "Ctrl+− ou Ctrl+roda para baixo",
            "Ctrl+0",
        ]
    );
    assert!(linhas.iter().all(|(_, acao)| !acao.is_empty()), "cada tecla com a ação");
}

fn pasta_das_fotos() -> PathBuf {
    std::env::var_os("CONVERSA_FOTOS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/fotos"))
}

/// As fotos da tabela dos atalhos (Configurações › Sobre) e da janela com o zoom de 150%,
/// desenhadas pelo renderizador da janela, fora da tela (👤 olhar). Não roda com os outros testes:
/// `cargo test -p conversa --test atalhos fotos -- --ignored`.
#[test]
#[ignore = "gera as fotos em target/fotos (ou CONVERSA_FOTOS); rodar com --ignored"]
fn fotos_dos_atalhos() {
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
    let rt = runtime();
    let servidor = rt.block_on(subir_o_servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut h = conversa::app_com(nucleo.clone()).expect("o app abre").headless();
    let (janela, _lista) = abrir_a_janela(&mut h.ui);
    apertar(&mut h.ui, janela, Key::Tab, true, false, false);
    foto(&mut h, "atalhos-chat-100.png");
    h.ui.set_zoom(1.5);
    foto(&mut h, "atalhos-chat-150.png");
    h.ui.set_zoom(1.0);
    apertar(&mut h.ui, janela, Key::Char(','), true, false, false);
    assert!(esperar(&mut h.ui, |ui| configuracoes::aberto(ui).is_some()));
    let c = configuracoes::aberto(&h.ui).expect("as Configurações");
    h.ui.click(c.btnGrupoSobre.id);
    foto(&mut h, "atalhos-sobre.png");
}
