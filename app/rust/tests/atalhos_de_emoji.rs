//! Teste da 7.29 (`TODO.md`, FC-515, ENV-02; W `utils/emojiAtalhos.ts`, K `Atalhos.kt`): os
//! atalhos de emoji no campo de mensagem, sem janela de verdade, com o banco em memória e o
//! servidor e o socket falsos (nada sai da máquina).
//!
//! - o `:)` seguido de um espaço vira 🙂 na hora, com o cursor depois do espaço;
//! - dentro de código (entre crases) e colado numa palavra, não;
//! - no envio, o atalho que ficou no fim vira o emoji.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::controls::Memo;
use aylis::core::{ComponentId, Key, KeyEvent, Modifiers, Ui};
use conversa::generated::FrmChatComponents;
use conversa::telas::chat::ligacao as chat;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-dos-atalhos";
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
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

/// O servidor falso: a lista da *fixture*, os contatos e a direta com uma mensagem do Bruno.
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
        "inserida": "2026-11-24T14:00:01.000Z",
        "recebida": true,
        "visualizada": true,
        "conteudos": [{"id": 9001, "ordem": 1, "tipo": 1, "conteudo": "Oi, tudo bem?"}],
    }])
    .to_string();
    http.despachar(move |r| match (r.metodo.as_str(), r.caminho()) {
        ("GET", "/api/mensagens") if r.parametro("conversa").as_deref() == Some("42") => {
            Some(RespostaFalsa::json(200, &mensagens))
        }
        ("GET", "/api/mensagens") => Some(RespostaFalsa::json(200, "[]")),
        ("PUT", "/api/mensagem") => Some(RespostaFalsa::json(
            200,
            &format!(
                r#"{{"id":500,"usuario_id":{EU},"conversa_id":{DIRETA},"inserida":"2026-11-24T14:00:02.000Z","alterada":null,"visivel_em":null,"excluida_em":null,"excluida_por":null,"mensagem_referencia":null}}"#
            ),
        )),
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

/// O chat da direta aberto, com a mensagem na lista.
fn abrir_o_chat(ui: &mut Ui, nucleo: &Nucleo) -> FrmChatComponents {
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    assert!(esperar(ui, |ui| c.lstMensagens.item_count(ui) == 1), "a mensagem");
    c
}

/// Os recentes no banco da conta, quando a gravação (fora da tela) chega.

/// O cursor do campo (em caracteres) e se há seleção.
fn cursor(ui: &Ui, campo: ComponentId) -> (usize, usize) {
    ui.get::<Memo>(campo)
        .map(|m| (m.sel_start(), m.sel_length()))
        .expect("o campo")
}

/// Esvazia o campo com o Ctrl+A e o Backspace, como a pessoa faria.
fn esvaziar(ui: &mut Ui, principal: ComponentId) {
    let tecla = |key, ctrl| KeyEvent {
        key,
        modifiers: Modifiers {
            ctrl,
            ..Modifiers::default()
        },
        repeat: false,
    };
    for t in [tecla(Key::Char('a'), true), tecla(Key::Backspace, false)] {
        ui.key_down(principal, t);
        ui.key_up(principal, t);
    }
    ui.process_posted();
}

#[test]
fn o_atalho_seguido_de_espaco_vira_emoji_fora_de_codigo_e_o_do_fim_vai_no_envio() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &nucleo);
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    let campo = c.memMensagem.id;
    assert!(ui.set_focus(campo));

    // O `:)` fechado pelo espaço vira 🙂, e o cursor fica depois do espaço.
    ui.text_input(principal, "oi :) ");
    ui.process_posted();
    assert_eq!(c.memMensagem.text(ui), "oi 🙂 ");
    assert_eq!(cursor(ui, campo), (5, 0));
    // O mais longo vence (`:-)`, e não um `)` solto).
    ui.text_input(principal, ":-) ");
    ui.process_posted();
    assert_eq!(c.memMensagem.text(ui), "oi 🙂 🙂 ");

    // Dentro de código (a crase aberta) e colado na palavra, fica como está.
    esvaziar(ui, principal);
    assert_eq!(c.memMensagem.text(ui), "");
    ui.text_input(principal, "use `:) ");
    ui.process_posted();
    assert_eq!(c.memMensagem.text(ui), "use `:) ");
    esvaziar(ui, principal);
    ui.text_input(principal, "http:/ ");
    ui.process_posted();
    assert_eq!(c.memMensagem.text(ui), "http:/ ");

    // No envio, o atalho que ficou no fim, sem espaço depois, vira o emoji.
    esvaziar(ui, principal);
    ui.text_input(principal, "valeu <3");
    ui.process_posted();
    assert_eq!(c.memMensagem.text(ui), "valeu <3", "sem o espaço, ainda não");
    assert!(ui.click(c.btnEnviar.id));
    assert!(
        esperar(ui, |_| servidor.recebidas_em("PUT", "/api/mensagem").len() == 1),
        "a mensagem foi"
    );
    let pedido = &servidor.recebidas_em("PUT", "/api/mensagem")[0];
    let corpo: serde_json::Value = serde_json::from_slice(&pedido.corpo).expect("o corpo em JSON");
    assert_eq!(corpo["conteudos"][0]["conteudo"], "valeu ❤️");
    assert!(esperar(ui, |ui| c.memMensagem.text(ui).is_empty()), "o campo esvazia");
}
