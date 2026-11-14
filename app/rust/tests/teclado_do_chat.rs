//! Teste da 3.19 (`TODO.md`, FC-320, ENV-12; W `aoTeclarForaDoCampo` do `MessageInput.vue` e o
//! `focarInput` do `App.vue`; doc 03 §7.1): o teclado do chat na janela principal, sem janela de
//! verdade, com o banco em memória e o servidor e o socket falsos (nada sai da máquina).
//!
//! - abrir a conversa põe o foco no campo de mensagem;
//! - com o foco fora de um campo de texto (a linha da lista), a letra vai para o campo, no fim, e
//!   o AltGr também, e o Espaço sem foco; o atalho (Ctrl), a tecla que não é caractere, o Espaço
//!   que a linha usa, outro campo de texto, outra seção e o menu aberto ficam com a tecla;
//! - o Esc que ninguém usou fecha o painel do grupo, e o foco volta ao campo; com o menu aberto, o
//!   Esc fecha o menu, e o painel fica.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::controls::{Memo, VirtualList};
use aylis::core::{ComponentId, Key, KeyEvent, Modifiers, PointF, PointerButton, PointerEvent, Ui};
use conversa::generated::{FrmChatComponents, FrmConversas, FrmConversasComponents, FrmPrincipal};
use conversa::telas::chat::ligacao as chat;
use conversa::telas::dados_do_grupo::ligacao as painel;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-do-teclado";
/// A direta com o Bruno, da *fixture* da lista (a linha 0).
const DIRETA: i64 = 42;
/// O grupo "Projeto", da *fixture* da lista (a linha 1).
const GRUPO: i64 = 44;
/// A Ana, a conta da sessão.
const EU: i64 = 7;
/// A página do Chat no `tabSecoes` da janela.
const CHAT: i64 = 1;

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

/// O servidor falso: a lista da *fixture*, os contatos, a direta com uma mensagem do Bruno e o
/// grupo com os dois.
async fn servidor() -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    let contatos = r#"[
        {"id":7,"nome":"Ana Souza","login":"ana.souza"},
        {"id":8,"nome":"Bruno Lima","login":"bruno"}
    ]"#;
    let membros = r#"[
        {"id":307,"usuario_id":7,"nome":"Ana Souza","avatar_url":null},
        {"id":308,"usuario_id":8,"nome":"Bruno Lima","avatar_url":null}
    ]"#;
    let mensagem = serde_json::json!([{
        "id": 1,
        "remetente_id": 8,
        "remetente": "Bruno",
        "conversa_id": DIRETA,
        "inserida": "2026-11-13T14:00:01.000Z",
        "recebida": true,
        "visualizada": true,
        "conteudos": [{"id": 9001, "ordem": 1, "tipo": 1, "conteudo": "Oi, Ana!"}],
    }])
    .to_string();
    http.despachar(move |r| match (r.metodo.as_str(), r.caminho()) {
        ("GET", "/api/mensagens") if r.parametro("conversa").as_deref() == Some("42") => {
            Some(RespostaFalsa::json(200, &mensagem))
        }
        ("GET", "/api/mensagens") => Some(RespostaFalsa::json(200, "[]")),
        ("GET", "/api/conversa/usuarios") => Some(RespostaFalsa::json(200, membros)),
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
    while !nucleo.conversas().atuais().iter().any(|c| c.id == GRUPO) {
        assert!(inicio.elapsed() < PRAZO, "o grupo na lista");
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

/// O app com a janela principal e a lista com as conversas à mostra.
fn abrir_a_janela(nucleo: &Nucleo) -> (aylis::Application, ComponentId, FrmConversasComponents) {
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    assert!(
        esperar(ui, |ui| lista(ui).is_some_and(|l| l.lstConversas.item_count(ui) >= 2)),
        "a lista"
    );
    let l = lista(ui).expect("a lista");
    (app, principal, l)
}

/// A lista de conversas embutida no `pnlLista`.
fn lista(ui: &Ui) -> Option<FrmConversasComponents> {
    let principal = FrmPrincipal::components(ui)?;
    ui.children(principal.pnlLista.id)
        .iter()
        .find_map(|&form| FrmConversas::components_of(ui, form))
}

/// A linha `indice` da lista de conversas (a que recebe o foco).
fn linha(ui: &Ui, l: &FrmConversasComponents, indice: usize) -> ComponentId {
    VirtualList::part(ui, l.lstConversas.id, indice, l.pnlItem.id).expect("a linha está à vista")
}

fn abrir_o_chat(ui: &mut Ui, nucleo: &Nucleo, conversa_id: i64) -> FrmChatComponents {
    chat::abrir(ui, nucleo, conversa_id).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(esperar(ui, |ui| c.memMensagem.visible(ui)), "o campo");
    c
}

/// A tecla como a plataforma entrega: o `key_down` e, quando ela dá texto (sem Ctrl ou Alt
/// sozinhos), o `text_input` logo depois, para quem tiver o foco então.
fn teclar(ui: &mut Ui, form: ComponentId, letra: char, modifiers: Modifiers) {
    let key = if letra == ' ' { Key::Space } else { Key::Char(letra) };
    ui.key_down(
        form,
        KeyEvent {
            key,
            modifiers,
            ..KeyEvent::default()
        },
    );
    let atalho = modifiers.ctrl != modifiers.alt || modifiers.meta;
    if !atalho {
        ui.text_input(form, &letra.to_string());
    }
    ui.process_posted();
}

/// Uma tecla que não dá texto (só o `key_down`).
fn tecla(ui: &mut Ui, form: ComponentId, key: Key) {
    ui.key_down(
        form,
        KeyEvent {
            key,
            ..KeyEvent::default()
        },
    );
    ui.process_posted();
}

fn esc(ui: &mut Ui, form: ComponentId) {
    tecla(ui, form, Key::Escape);
}

fn nada() -> Modifiers {
    Modifiers::default()
}

/// O cursor (o começo e o fim da seleção, em caracteres) do campo.
fn cursor(ui: &Ui, c: &FrmChatComponents) -> (usize, usize) {
    ui.get::<Memo>(c.memMensagem.id).expect("o campo").selection()
}

fn clicar(ui: &mut Ui, form: ComponentId, id: ComponentId, botao: PointerButton) {
    let r = ui.absolute_rect(id).expect("o controle tem lugar");
    let evento = PointerEvent {
        position: PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0),
        button: botao,
        click_count: 1,
        ..PointerEvent::default()
    };
    ui.pointer_down(form, evento);
    ui.pointer_up(form, evento);
    ui.process_posted();
}

/// O menu de alguma coisa está aberto (a camada dele no form da janela).
fn menu_aberto(ui: &Ui, form: ComponentId) -> bool {
    ui.children(form)
        .iter()
        .any(|&c| ui.class_name(c) == Some("MenuOverlay"))
}

#[test]
fn com_o_foco_fora_de_um_campo_a_letra_vai_para_o_campo_no_fim() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let (mut app, principal, l) = abrir_a_janela(&nucleo);
    let ui = &mut app.ui;
    let p = FrmPrincipal::components(ui).expect("a janela");

    // Abrir a conversa põe o foco no campo (W `focarInput`).
    let c = abrir_o_chat(ui, &nucleo, DIRETA);
    assert_eq!(ui.focused(principal), Some(c.memMensagem.id), "o foco no campo");
    c.memMensagem.set_text(ui, "Oi");
    if let Some(memo) = ui.get_mut::<Memo>(c.memMensagem.id) {
        memo.select(0, 0);
    }

    // Com o foco na linha da lista, a letra vai para o campo, no fim (o cursor estava no começo).
    let direta = linha(ui, &l, 0);
    assert!(ui.set_focus(direta), "a linha recebe o foco");
    teclar(ui, principal, 'a', nada());
    assert_eq!(c.memMensagem.text(ui), "Oia");
    assert_eq!(ui.focused(principal), Some(c.memMensagem.id), "o foco foi para o campo");
    assert_eq!(cursor(ui, &c), (3, 3), "o cursor no fim");

    // O AltGr (Ctrl+Alt no Windows) dá texto: vai também.
    ui.set_focus(direta);
    let altgr = Modifiers {
        ctrl: true,
        alt: true,
        ..Modifiers::default()
    };
    teclar(ui, principal, '@', altgr);
    assert_eq!(c.memMensagem.text(ui), "Oia@");

    // O atalho (Ctrl+A) fica com quem tem o foco.
    ui.set_focus(direta);
    let ctrl = Modifiers {
        ctrl: true,
        ..Modifiers::default()
    };
    teclar(ui, principal, 'a', ctrl);
    assert_eq!(ui.focused(principal), Some(direta), "o atalho não leva ao campo");
    assert_eq!(c.memMensagem.text(ui), "Oia@");

    // O Espaço na linha é da linha (abre a conversa), não do campo.
    teclar(ui, principal, ' ', nada());
    assert_eq!(c.memMensagem.text(ui), "Oia@", "o Espaço da linha");

    // Num campo de texto (a busca da lista), a letra é dele.
    ui.set_focus(l.edtBusca.id);
    teclar(ui, principal, 'x', nada());
    assert_eq!(l.edtBusca.text(ui), "x");
    assert_eq!(c.memMensagem.text(ui), "Oia@");
    assert_eq!(ui.focused(principal), Some(l.edtBusca.id));
    l.edtBusca.set_text(ui, "");

    // Com outra seção à mostra, o campo está escondido: a letra fica.
    clicar(ui, principal, p.btnAtividades.id, PointerButton::Primary);
    assert!(esperar(ui, |ui| p.tabSecoes.tab_index(ui) != CHAT), "o chat escondido");
    ui.set_focus(p.btnAtividades.id);
    teclar(ui, principal, 'b', nada());
    assert_eq!(c.memMensagem.text(ui), "Oia@", "outra seção");
    assert_eq!(ui.focused(principal), Some(p.btnAtividades.id));
    clicar(ui, principal, p.btnChat.id, PointerButton::Primary);
    assert!(esperar(ui, |ui| p.tabSecoes.tab_index(ui) == CHAT), "o chat de volta");

    // Com o menu da conversa aberto (ele cobre a janela), a letra fica com o menu.
    clicar(ui, principal, linha(ui, &l, 1), PointerButton::Secondary);
    assert!(menu_aberto(ui, principal), "o menu abre");
    teclar(ui, principal, 'c', nada());
    assert_eq!(c.memMensagem.text(ui), "Oia@", "o menu aberto");
    esc(ui, principal);
    assert!(!menu_aberto(ui, principal), "o Esc fecha o menu");

    // De volta à linha: a letra vai.
    ui.set_focus(linha(ui, &l, 0));
    teclar(ui, principal, '!', nada());
    assert_eq!(c.memMensagem.text(ui), "Oia@!");

    // A tecla que não é caractere (o Backspace, que o web também deixa de fora) fica na linha.
    let direta = linha(ui, &l, 0);
    ui.set_focus(direta);
    tecla(ui, principal, Key::Backspace);
    assert_eq!(ui.focused(principal), Some(direta), "o Backspace não leva ao campo");
    assert_eq!(c.memMensagem.text(ui), "Oia@!");

    // Sem um controle com foco, ninguém usa o Espaço: ele vai para o campo.
    ui.clear_focus(principal);
    teclar(ui, principal, ' ', nada());
    assert_eq!(c.memMensagem.text(ui), "Oia@! ", "o Espaço sem foco");
    assert_eq!(ui.focused(principal), Some(c.memMensagem.id));
}

#[test]
fn o_esc_fecha_o_painel_do_grupo_depois_do_menu_e_o_foco_volta_ao_campo() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let (mut app, principal, l) = abrir_a_janela(&nucleo);
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &nucleo, GRUPO);
    painel::abrir(ui, &nucleo, GRUPO).expect("o painel abre");
    let g = painel::aberto(ui).map(|(g, _)| g).expect("o painel aberto");
    assert_eq!(ui.focused(principal), Some(g.edtNome.id), "o painel começa no nome");

    // O menu aberto fica com o Esc: ele fecha, e o painel fica.
    clicar(ui, principal, linha(ui, &l, 0), PointerButton::Secondary);
    assert!(menu_aberto(ui, principal), "o menu abre");
    esc(ui, principal);
    assert!(!menu_aberto(ui, principal), "o Esc fecha o menu");
    assert!(painel::aberto(ui).is_some(), "o painel fica");

    // O Esc que ninguém usou (no nome do grupo) fecha o painel, e o foco volta ao campo.
    ui.set_focus(g.edtNome.id);
    esc(ui, principal);
    assert!(esperar(ui, |ui| painel::aberto(ui).is_none()), "o Esc fecha o painel");
    assert_eq!(ui.focused(principal), Some(c.memMensagem.id), "o foco no campo");

    // Sem o painel, o Esc no campo não faz nada.
    c.memMensagem.set_text(ui, "Oi");
    esc(ui, principal);
    assert_eq!(c.memMensagem.text(ui), "Oi");
    assert!(chat::aberto(ui).is_some(), "o chat continua");
}
