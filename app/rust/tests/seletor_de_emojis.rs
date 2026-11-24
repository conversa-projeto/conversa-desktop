//! Teste da 7.28 (`TODO.md`, FC-418, ENV-03, ENV-17; W `composables/useEmojis.ts`, K
//! `Emojis.kt`): o seletor de emojis como o do web, sem janela de verdade, com o banco em memória
//! e o servidor e o socket falsos (nada sai da máquina).
//!
//! - a lista do `EmojiPicker` do Aylis não tem tom de pele, e as bandeiras (que o catálogo do web
//!   não tem; IR-13) são só as do grupo delas, todas reconhecidas pelo `e_bandeira`;
//! - o "Mais emojis" guarda até 32 recentes e começa pelos populares do web;
//! - a escolha vai para o começo dos recentes e fica no banco da conta (o `sync_estado`): outro
//!   `Ui` com o mesmo núcleo abre com ela;
//! - a bandeira escolhida não vale e não entra nos recentes;
//! - o campo de pesquisa diz "Pesquisar emoji", como o web.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::core::Ui;
use conversa::componentes::seletor_de_emojis;
use conversa::generated::FrmChatComponents;
use conversa::telas::chat::ligacao as chat;
use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_modelo::emojis::{CHAVE_DOS_RECENTES, EMOJIS_POPULARES, MAXIMO_EMOJIS_RECENTES, e_bandeira};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(10);
const SENHA: &str = "senha-do-teste-do-seletor";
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
fn recentes_no_banco(nucleo: &Nucleo, esperado: &str) -> bool {
    let banco = nucleo.banco().expect("o banco");
    let inicio = Instant::now();
    while inicio.elapsed() < PRAZO {
        if banco.ler_estado(CHAVE_DOS_RECENTES).ok().flatten().as_deref() == Some(esperado) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    false
}

#[test]
fn a_lista_do_seletor_nao_tem_tom_de_pele_e_as_bandeiras_sao_so_as_do_grupo_delas() {
    let grupos = aylis::controls::emoji_groups();
    let lista = aylis::controls::emoji_list();
    assert!(lista.len() > 1500, "a lista inteira: {}", lista.len());
    let tom = |c: char| ('\u{1F3FB}'..='\u{1F3FF}').contains(&c);
    for e in lista {
        assert!(!e.emoji.chars().any(tom), "tom de pele: {}", e.emoji);
        let do_grupo_das_bandeiras = grupos.get(e.group).is_some_and(|g| *g == "Bandeiras");
        assert_eq!(e_bandeira(e.emoji), do_grupo_das_bandeiras, "{} ({})", e.emoji, e.name);
    }
    // O FE0F que sobra (o 👍 com ele) dividiria a reação da do web: o 👍 e o ❤️ do web.
    assert!(lista.iter().any(|e| e.emoji == "👍"), "o 👍 sem o FE0F");
    assert!(lista.iter().any(|e| e.emoji == "❤️"), "o ❤️ com o FE0F");
    assert!(!lista.iter().any(|e| e.emoji == "👍\u{FE0F}"));
}

#[test]
fn os_recentes_comecam_pelos_populares_guardam_a_escolha_e_recusam_a_bandeira() {
    let rt = runtime();
    let servidor = rt.block_on(servidor());
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);
    {
        let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
        let ui = &mut app.ui;
        let c = abrir_o_chat(ui, &nucleo);
        let seletor = c.pkrReacao;
        assert_eq!(
            seletor.max_recent(ui),
            MAXIMO_EMOJIS_RECENTES as i64,
            "até 32, como o web"
        );
        assert_eq!(seletor_de_emojis::texto_da_pesquisa(), "Pesquisar emoji");

        // Sem nada usado, os populares do web (o banco vazio não muda nada quando a leitura volta).
        seletor_de_emojis::preparar(ui, seletor);
        let populares = EMOJIS_POPULARES.join(" ");
        assert_eq!(seletor.recent(ui), populares);
        assert!(esperar(ui, |ui| seletor.recent(ui) == populares));

        // A escolha vai para o começo, sem repetir, e fica no banco.
        assert!(seletor_de_emojis::usou(ui, seletor, "👍"));
        let depois: Vec<&str> = std::iter::once("👍")
            .chain(EMOJIS_POPULARES.iter().copied().filter(|e| *e != "👍"))
            .collect();
        assert_eq!(seletor.recent(ui), depois.join(" "));
        assert!(recentes_no_banco(&nucleo, &depois.join(" ")), "gravado no sync_estado");

        // A bandeira não vale e não entra.
        assert!(!seletor_de_emojis::usou(ui, seletor, "🇧🇷"));
        assert!(!seletor_de_emojis::usou(ui, seletor, "🏁"));
        assert_eq!(seletor.recent(ui), depois.join(" "));
        assert!(recentes_no_banco(&nucleo, &depois.join(" ")), "o banco sem a bandeira");

        // Outro emoji: o novo primeiro.
        assert!(seletor_de_emojis::usou(ui, seletor, "🦜"));
        assert!(seletor.recent(ui).starts_with("🦜 👍 😂"), "{}", seletor.recent(ui));
    }

    // Outro `Ui` com o mesmo núcleo: os recentes vêm do banco.
    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre de novo");
    let ui = &mut app.ui;
    let c = abrir_o_chat(ui, &nucleo);
    let seletor = c.pkrReacao;
    seletor_de_emojis::preparar(ui, seletor);
    assert!(
        esperar(ui, |ui| seletor.recent(ui).starts_with("🦜 👍 😂")),
        "os do banco: {}",
        seletor.recent(ui)
    );
}
