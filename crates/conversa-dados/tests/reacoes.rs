//! Teste da 7.3 (`TODO.md`, FC-501, ENV-17; ≈ K `MensagensRepositorio.reagir`; W
//! `reagirMensagem`): o [`MensagensRepositorio::reagir`], com o banco local e o servidor falso do
//! `conversa-testes` (nada sai da máquina).
//! - a reação aparece no banco antes da resposta, e o `PUT /mensagem/reacao` leva o corpo do web;
//! - tirar a minha some com a reação que fica sem ninguém;
//! - a recusa (o 6º emoji, a permissão) põe de volta as reações de antes e devolve o texto do
//!   servidor;
//! - depois, a mensagem é relida do servidor (as fotos e as horas de quem reagiu); sem a releitura,
//!   a recusa ainda põe de volta as de antes;
//! - o emoji com mais de 10 *code points* nem vai.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, MensagensRepositorio, Nucleo};
use conversa_modelo::Segredo;
use conversa_modelo::sessao::Sessao;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, fixtures};
use time::macros::datetime;

const EU: i64 = 7;
/// A direta com o Bruno, da *fixture* da lista.
const CONVERSA: i64 = 42;
const MENSAGEM: i64 = 500;
const PRAZO: Duration = Duration::from_secs(5);
/// A espera da resposta lenta: o bastante para o teste olhar o banco antes dela.
const LENTA: Duration = Duration::from_millis(400);

/// O que o `PUT /mensagem/reacao` falso responde.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Resposta {
    Aceita,
    Lenta,
    Limite,
}

/// O servidor falso: a mensagem do Bruno com o 👍 dele, e o `PUT /mensagem/reacao`. O `GET
/// /mensagens` devolve o que está em `do_servidor` (a releitura).
struct Servidor {
    http: ServidorHttpFalso,
    resposta: Arc<Mutex<Resposta>>,
    do_servidor: Arc<Mutex<serde_json::Value>>,
    /// Ligado, o `GET /mensagens` falha (a releitura não traz nada).
    sem_releitura: Arc<AtomicBool>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let resposta = Arc::new(Mutex::new(Resposta::Aceita));
        let do_servidor = Arc::new(Mutex::new(mensagem(serde_json::json!([
            {"emoji": "👍", "quantidade": 1, "reagiu": false,
             "usuarios": [{"usuario_id": 8, "nome": "Bruno Lima", "reagido_em": "2026-11-15T13:00:00.000Z"}]}
        ]))));
        let sem_releitura = Arc::new(AtomicBool::new(false));
        http.despachar({
            let resposta = Arc::clone(&resposta);
            let do_servidor = Arc::clone(&do_servidor);
            let sem_releitura = Arc::clone(&sem_releitura);
            move |r| match (r.metodo.as_str(), r.caminho()) {
                ("PUT", "/api/mensagem/reacao") => {
                    let corpo: serde_json::Value =
                        serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("o corpo é JSON");
                    let aceita = RespostaFalsa::json(
                        200,
                        &serde_json::json!({"mensagem_id": corpo["mensagem_id"], "emoji": corpo["emoji"], "acao": "add"})
                            .to_string(),
                    );
                    Some(match *resposta.lock().expect("resposta") {
                        Resposta::Aceita => aceita,
                        Resposta::Lenta => aceita.com_atraso(LENTA),
                        Resposta::Limite => RespostaFalsa::json(
                            400,
                            r#"{"error":"Você já reagiu com 5 emojis nesta mensagem."}"#,
                        ),
                    })
                }
                ("GET", "/api/mensagens") if sem_releitura.load(Ordering::SeqCst) => {
                    Some(RespostaFalsa::json(500, r#"{"error":"Erro interno"}"#))
                }
                ("GET", "/api/mensagens") => {
                    let lista = serde_json::json!([do_servidor.lock().expect("mensagem").clone()]);
                    Some(RespostaFalsa::json(200, &lista.to_string()))
                }
                ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                _ => None,
            }
        });
        Self {
            http,
            resposta,
            do_servidor,
            sem_releitura,
        }
    }

    /// Os corpos que chegaram ao `PUT /mensagem/reacao`, na ordem.
    fn reacoes(&self) -> Vec<serde_json::Value> {
        self.http
            .recebidas_em("PUT", "/api/mensagem/reacao")
            .iter()
            .map(|r| serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("JSON"))
            .collect()
    }

    fn responder(&self, resposta: Resposta) {
        *self.resposta.lock().expect("resposta") = resposta;
    }
}

/// A mensagem do Bruno com as `reacoes`, no formato do `GET /mensagens`.
fn mensagem(reacoes: serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "id": MENSAGEM,
        "remetente_id": 8,
        "remetente": "Bruno",
        "conversa_id": CONVERSA,
        "inserida": "2026-11-15T13:00:00.000Z",
        "recebida": true,
        "visualizada": true,
        "conteudos": [{"id": 9500, "ordem": 1, "tipo": 1, "conteudo": "Bom dia!"}],
        "reacoes": reacoes,
    })
}

fn sessao() -> Sessao {
    Sessao {
        token: Segredo::new("tok-7".to_string()),
        usuario_id: EU,
        nome: "Ana Souza".into(),
        email: None,
        telefone: None,
        avatar_identificador: None,
        dispositivo_id: Some(12),
    }
}

async fn montar(servidor: &Servidor, banco: Arc<Banco>) -> Nucleo {
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            banco: Some(Arc::clone(&banco)),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    nucleo
        .servidor()
        .salvar(ServerConfig::a_partir_de(&servidor.http.url("/")).expect("endereço"))
        .expect("servidor salvo");
    nucleo.sessao().salvar(sessao()).await;
    let mut atual = nucleo.usuario();
    tokio::time::timeout(PRAZO, atual.wait_for(|u| *u == Some(EU)))
        .await
        .expect("o usuário da sessão")
        .expect("o estado existe");
    nucleo.conversas().atualizar().await.expect("a lista");
    nucleo
        .mensagens()
        .expect("com banco")
        .carregar_recentes(CONVERSA)
        .await
        .expect("as mensagens");
    nucleo
}

/// As reações da mensagem no banco: (emoji, quantidade, eu reagi, quem reagiu).
fn no_banco(banco: &Banco) -> Vec<(String, i32, bool, Vec<i64>)> {
    banco
        .reacoes_de(MENSAGEM)
        .expect("reações")
        .into_iter()
        .map(|r| {
            let usuarios: Vec<serde_json::Value> = serde_json::from_str(&r.usuarios_json).expect("JSON");
            let ids = usuarios.iter().filter_map(|u| u["usuario_id"].as_i64()).collect();
            (r.emoji, r.quantidade, r.reagiu, ids)
        })
        .collect()
}

fn reacao(emoji: &str, quantidade: i32, reagiu: bool, ids: &[i64]) -> (String, i32, bool, Vec<i64>) {
    (emoji.to_owned(), quantidade, reagiu, ids.to_vec())
}

async fn esperar_que(descricao: &str, condicao: impl Fn() -> bool) {
    let prazo = tokio::time::Instant::now() + PRAZO;
    while !condicao() {
        assert!(tokio::time::Instant::now() < prazo, "não aconteceu em 5 s: {descricao}");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

const AGORA: time::OffsetDateTime = datetime!(2026-11-15 14:00 UTC);

async fn reagir(mensagens: &MensagensRepositorio, emoji: &str) -> Result<(), conversa_rede::ErroApi> {
    mensagens
        .reagir(CONVERSA, MENSAGEM, emoji, (EU, "Ana Souza"), AGORA)
        .await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_reacao_aparece_antes_da_resposta_e_o_put_leva_o_corpo_do_web() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = montar(&servidor, Arc::clone(&banco)).await;
    let mensagens = nucleo.mensagens().expect("com banco").clone();
    assert_eq!(no_banco(&banco), [reacao("👍", 1, false, &[8])]);

    // A resposta demora: o banco já tem a minha antes dela.
    servidor.responder(Resposta::Lenta);
    let indo = tokio::spawn({
        let mensagens = mensagens.clone();
        async move { reagir(&mensagens, "👍").await }
    });
    esperar_que("o PUT no ar", || servidor.reacoes().len() == 1).await;
    assert_eq!(no_banco(&banco), [reacao("👍", 2, true, &[8, 7])], "a minha na hora");
    assert_eq!(
        servidor.reacoes(),
        [serde_json::json!({"mensagem_id": MENSAGEM, "emoji": "👍"})]
    );
    // O servidor aceitou; a releitura traz o que ele tem (aqui, a mesma reação com a minha).
    *servidor.do_servidor.lock().expect("mensagem") = mensagem(serde_json::json!([
        {"emoji": "👍", "quantidade": 2, "reagiu": true, "usuarios": [
            {"usuario_id": 8, "nome": "Bruno Lima", "reagido_em": "2026-11-15T13:00:00.000Z"},
            {"usuario_id": 7, "nome": "Ana Souza", "reagido_em": "2026-11-15T14:00:05.000Z"}
        ]}
    ]));
    indo.await.expect("a tarefa").expect("aceita");
    assert_eq!(no_banco(&banco), [reacao("👍", 2, true, &[8, 7])]);
    let lidas = servidor.http.recebidas_em("GET", "/api/mensagens");
    let releitura = lidas.last().expect("a releitura");
    assert_eq!(
        releitura.parametro("mensagemreferencia").as_deref(),
        Some("500"),
        "pela mensagem"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn tirar_a_minha_some_com_a_reacao_sem_ninguem() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = montar(&servidor, Arc::clone(&banco)).await;
    let mensagens = nucleo.mensagens().expect("com banco").clone();
    // A releitura devolve o que o servidor tem depois de cada uma.
    *servidor.do_servidor.lock().expect("mensagem") = mensagem(serde_json::json!([
        {"emoji": "👍", "quantidade": 1, "reagiu": false, "usuarios": [{"usuario_id": 8, "nome": "Bruno Lima"}]},
        {"emoji": "🔥", "quantidade": 1, "reagiu": true, "usuarios": [{"usuario_id": 7, "nome": "Ana Souza"}]}
    ]));
    reagir(&mensagens, "🔥").await.expect("pôs");
    assert_eq!(
        no_banco(&banco),
        [reacao("👍", 1, false, &[8]), reacao("🔥", 1, true, &[7])]
    );

    servidor.responder(Resposta::Lenta);
    let indo = tokio::spawn({
        let mensagens = mensagens.clone();
        async move { reagir(&mensagens, "🔥").await }
    });
    esperar_que("o PUT no ar", || servidor.reacoes().len() == 2).await;
    assert_eq!(no_banco(&banco), [reacao("👍", 1, false, &[8])], "o 🔥 sai na hora");
    *servidor.do_servidor.lock().expect("mensagem") = mensagem(serde_json::json!([
        {"emoji": "👍", "quantidade": 1, "reagiu": false, "usuarios": [{"usuario_id": 8, "nome": "Bruno Lima"}]}
    ]));
    indo.await.expect("a tarefa").expect("tirou");
    assert_eq!(no_banco(&banco), [reacao("👍", 1, false, &[8])]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_recusa_poe_de_volta_as_reacoes_de_antes_com_o_texto_do_servidor() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = montar(&servidor, Arc::clone(&banco)).await;
    let mensagens = nucleo.mensagens().expect("com banco").clone();
    let antes = no_banco(&banco);

    servidor.responder(Resposta::Limite);
    let erro = reagir(&mensagens, "😮").await.expect_err("recusada");
    assert_eq!(
        erro.texto_do_servidor(),
        Some("Você já reagiu com 5 emojis nesta mensagem.")
    );
    assert_eq!(no_banco(&banco), antes, "a de antes volta");
    assert_eq!(servidor.reacoes().len(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_emoji_com_mais_de_10_code_points_nem_vai() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = montar(&servidor, Arc::clone(&banco)).await;
    let mensagens = nucleo.mensagens().expect("com banco").clone();
    let antes = no_banco(&banco);

    assert!(reagir(&mensagens, &"👍".repeat(11)).await.is_err());
    assert!(reagir(&mensagens, " ").await.is_err());
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(servidor.reacoes().is_empty(), "nada foi ao servidor");
    assert_eq!(no_banco(&banco), antes);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sem_a_releitura_a_recusa_ainda_poe_de_volta_as_de_antes() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = montar(&servidor, Arc::clone(&banco)).await;
    let mensagens = nucleo.mensagens().expect("com banco").clone();
    let antes = no_banco(&banco);

    // A releitura falha: só a volta das de antes desfaz a minha.
    servidor.sem_releitura.store(true, Ordering::SeqCst);
    servidor.responder(Resposta::Limite);
    reagir(&mensagens, "😮").await.expect_err("recusada");
    assert_eq!(no_banco(&banco), antes, "a de antes volta sem o servidor");
    let lidas = servidor.http.recebidas_em("GET", "/api/mensagens");
    assert!(
        lidas
            .iter()
            .any(|r| r.parametro("mensagemreferencia").as_deref() == Some("500")),
        "a releitura foi tentada"
    );
}
