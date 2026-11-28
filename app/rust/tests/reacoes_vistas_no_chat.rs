//! Teste da ATV-05 (`TODO.md` 8.4; W `useScrollManager.ts` `validarMensagensCompletamenteVisiveis`,
//! o `reacoesVistas`): as minhas mensagens com reação de outra pessoa que aparecem no chat vão ao
//! `POST /atividades/reacoes-vistas`, e a atividade da reação deixa de estar pendente. Na mesma
//! olhada da leitura (3.10), só com a pessoa olhando. Sem janela de verdade, com o banco em memória
//! e o servidor e o socket falsos (nada sai da máquina). O foco é o aviso que a plataforma daria
//! (`on_activate`, `on_deactivate`).
//!
//! - sem o foco, nada vai; com o foco, vai a minha à mostra com reação de outros, e só ela (não a
//!   minha sem reação, nem a com só a minha reação, nem a de outra pessoa, nem a fora da tela);
//! - a mesma não vai de novo; uma reação nova nela vai de novo;
//! - a reação que chega sem o foco espera a janela voltar; a de cima vai quando a pessoa sobe, já
//!   com um pedaço à mostra (a leitura pede o fim; a reação, não).

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use aylis::controls::{ScrollAlign, VirtualList};
use aylis::core::{ComponentId, EventArgs, Ui};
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
/// O tempo em que nada deve sair (a tela já teve as voltas dela).
const QUIETO: Duration = Duration::from_millis(300);
const SENHA: &str = "senha-do-teste-das-reacoes-vistas";
const REACOES_VISTAS: &str = "/api/atividades/reacoes-vistas";
/// A direta com o Bruno, da *fixture* da lista.
const DIRETA: i64 = 42;
/// A Ana, a conta da sessão.
const EU: i64 = 7;
const BRUNO: i64 = 8;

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

/// O servidor falso: a lista da *fixture*, os contatos, as mensagens da direta e o `POST
/// /atividades/reacoes-vistas`, que conclui uma atividade por mensagem.
struct Servidor {
    http: ServidorHttpFalso,
    mensagens: Arc<Mutex<Vec<serde_json::Value>>>,
}

impl Servidor {
    async fn com(mensagens: Vec<serde_json::Value>) -> Self {
        let http = ServidorHttpFalso::subir().await;
        let mensagens = Arc::new(Mutex::new(mensagens));
        let contatos = r#"[
            {"id":7,"nome":"Ana Souza","login":"ana.souza"},
            {"id":8,"nome":"Bruno Lima","login":"bruno"}
        ]"#;
        http.despachar({
            let mensagens = Arc::clone(&mensagens);
            move |r| match (r.metodo.as_str(), r.caminho()) {
                ("POST", REACOES_VISTAS) => {
                    let corpo: serde_json::Value =
                        serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("o corpo é JSON");
                    let quantas = corpo["mensagens"].as_array().map_or(0, Vec::len);
                    Some(RespostaFalsa::json(200, &format!(r#"{{"concluidas":{quantas}}}"#)))
                }
                ("GET", "/api/mensagens") if r.parametro("conversa").as_deref() == Some("42") => {
                    let lista = mensagens.lock().unwrap_or_else(PoisonError::into_inner).clone();
                    Some(RespostaFalsa::json(200, &serde_json::Value::from(lista).to_string()))
                }
                ("GET", "/api/conversas") => {
                    let mut lista: serde_json::Value =
                        serde_json::from_str(&fixtures::ler("conversas-casos.json")).expect("a fixture");
                    for c in lista.as_array_mut().into_iter().flatten() {
                        if c["id"] == DIRETA {
                            c["mensagens_sem_visualizar"] = 0.into();
                        }
                    }
                    Some(RespostaFalsa::json(200, &lista.to_string()))
                }
                ("GET", "/api/cadastro") => Some(RespostaFalsa::json(200, r#"{"aberto":true}"#)),
                ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(200, contatos)),
                _ => sincronizacao_vazia(r),
            }
        });
        Self { http, mensagens }
    }

    /// O Bruno reagiu à mensagem `id` com mais um `emoji`.
    fn reagiu(&self, id: i64, emoji: &str) {
        let mut mensagens = self.mensagens.lock().unwrap_or_else(PoisonError::into_inner);
        for m in mensagens.iter_mut().filter(|m| m["id"] == id) {
            let mut reacoes = m["reacoes"].as_array().cloned().unwrap_or_default();
            reacoes.push(reacao(emoji, 1, false));
            m["reacoes"] = reacoes.into();
        }
    }

    /// O corpo de cada `POST /atividades/reacoes-vistas`, na ordem: as mensagens de cada um.
    fn avisos(&self) -> Vec<Vec<i64>> {
        self.http
            .recebidas_em("POST", REACOES_VISTAS)
            .iter()
            .map(|r| {
                let corpo: serde_json::Value = serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("JSON");
                let objeto = corpo.as_object().expect("o corpo é um objeto");
                assert_eq!(objeto.len(), 1, "só as mensagens no corpo: {corpo}");
                corpo["mensagens"]
                    .as_array()
                    .expect("a lista das mensagens")
                    .iter()
                    .map(|id| id.as_i64().expect("o id"))
                    .collect()
            })
            .collect()
    }
}

fn reacao(emoji: &str, quantidade: i64, reagiu: bool) -> serde_json::Value {
    serde_json::json!({"emoji": emoji, "quantidade": quantidade, "reagiu": reagiu, "usuarios": []})
}

/// Uma mensagem de texto da direta, já vista, no formato do `GET /mensagens`.
fn mensagem(id: i64, remetente_id: i64, reacoes: Vec<serde_json::Value>) -> serde_json::Value {
    let nome = if remetente_id == EU { "Ana" } else { "Bruno" };
    serde_json::json!({
        "id": id,
        "remetente_id": remetente_id,
        "remetente": nome,
        "conversa_id": DIRETA,
        "inserida": "2026-11-13T14:00:01.000Z",
        "recebida": true,
        "visualizada": true,
        "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": format!("Mensagem {id}")}],
        "reacoes": reacoes,
    })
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

fn quantas(ui: &Ui, c: &FrmChatComponents) -> usize {
    usize::try_from(c.lstMensagens.item_count(ui)).unwrap_or(0)
}

/// O aviso da plataforma à janela (`on_activate`, `on_deactivate`).
fn avisar(ui: &mut Ui, principal: ComponentId, evento: &str) {
    ui.fire(principal, evento, &EventArgs::None);
    ui.process_posted();
}

/// As reações novas no servidor chegam à tela (a carga das recentes, como depois do WS da reação).
fn recarregar(rt: &tokio::runtime::Runtime, nucleo: &Nucleo) {
    rt.block_on(nucleo.mensagens().expect("com banco").carregar_recentes(DIRETA))
        .expect("as recentes");
}

#[test]
fn a_minha_com_reacao_a_mostra_vai_uma_vez_por_quantidade_e_so_com_o_foco() {
    let rt = runtime();
    // 40 mensagens já vistas, do Bruno, menos as minhas: a 20 (no meio) e a 40 com reação do
    // Bruno, a 39 sem reação e a 38 só com a minha reação. A 37 é do Bruno, com a minha reação.
    let lista: Vec<serde_json::Value> = (1..=40)
        .map(|id| match id {
            20 | 40 => mensagem(id, EU, vec![reacao("👍", 1, false)]),
            39 => mensagem(id, EU, Vec::new()),
            38 => mensagem(id, EU, vec![reacao("❤️", 1, true)]),
            37 => mensagem(id, BRUNO, vec![reacao("❤️", 1, true)]),
            _ => mensagem(id, BRUNO, Vec::new()),
        })
        .collect();
    let servidor = rt.block_on(Servidor::com(lista));
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo_na_conta(&rt, pasta.path(), &servidor, &socket);

    let mut app = conversa::app_com(nucleo.clone()).expect("o app abre");
    let ui = &mut app.ui;
    let principal = ui.find_path("frmPrincipal").expect("form principal");
    ui.show(principal).expect("abre");
    ui.process_posted();
    chat::abrir(ui, &nucleo, DIRETA).expect("o chat abre");
    let c = chat::aberto(ui).map(|(c, _)| c).expect("o chat aberto");
    let lst = c.lstMensagens.id;
    // Sem não lidas, a abertura vai ao fim: da 37 à 40 à mostra, a 20 bem longe.
    assert!(
        esperar(ui, |ui| quantas(ui, &c) == 40 && {
            let visiveis = VirtualList::visible(ui, lst);
            (36..=39).all(|i| visiveis.contains(&i)) && !visiveis.contains(&19)
        }),
        "as 40, com o fim à mostra"
    );

    // A janela sem o foco: nada vai.
    sossegar(ui);
    assert_eq!(servidor.avisos(), [] as [Vec<i64>; 0], "sem o foco, nada vai");

    // Com o foco: só a 40 (a minha à mostra com reação de outros).
    avisar(ui, principal, "on_activate");
    assert!(esperar(ui, |_| !servidor.avisos().is_empty()), "a reação vista vai");
    sossegar(ui);
    assert_eq!(
        servidor.avisos(),
        [vec![40]],
        "só a minha com reação de outros, uma vez"
    );

    // Outra olhada (a janela volta ao foco) não manda a mesma de novo.
    avisar(ui, principal, "on_deactivate");
    avisar(ui, principal, "on_activate");
    sossegar(ui);
    assert_eq!(servidor.avisos(), [vec![40]], "a mesma não vai de novo");

    // Uma reação nova na 40, sem o foco: espera. Com o foco, vai de novo.
    avisar(ui, principal, "on_deactivate");
    servidor.reagiu(40, "😂");
    recarregar(&rt, &nucleo);
    sossegar(ui);
    assert_eq!(servidor.avisos(), [vec![40]], "sem o foco, a nova espera");
    avisar(ui, principal, "on_activate");
    assert!(
        esperar(ui, |_| servidor.avisos().len() == 2),
        "com o foco, a reação nova vai: {:?}",
        servidor.avisos()
    );
    sossegar(ui);
    assert_eq!(servidor.avisos(), [vec![40], vec![40]]);

    // A pessoa sobe até a 20 aparecer embaixo, cortada (30 do fim dela fora da lista): a leitura
    // pediria o fim à mostra, a reação não (W: qualquer pedaço na tela). A 20 vai.
    VirtualList::scroll_to_item(ui, lst, 19, ScrollAlign::End, -30.0);
    let cortada = |ui: &Ui| {
        let altura = ui.absolute_rect(lst).expect("a lista").height;
        let deslocamento = VirtualList::scroll_offset(ui, lst);
        VirtualList::item_span(ui, lst, 19).is_some_and(|(inicio, tamanho)| {
            let topo = inicio - deslocamento;
            topo < altura && topo + tamanho > altura + 20.0
        })
    };
    assert!(esperar(ui, cortada), "a 20 cortada embaixo");
    assert!(
        esperar(ui, |_| servidor.avisos().len() == 3),
        "a 20 vai: {:?}",
        servidor.avisos()
    );
    sossegar(ui);
    assert_eq!(servidor.avisos(), [vec![40], vec![40], vec![20]]);
}
