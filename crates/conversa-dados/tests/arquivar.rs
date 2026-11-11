//! Teste da 2.11 (`TODO.md`, FC-208, CON-04; ≈ K `ConversasRepositorioTest.kt`, o caso do
//! arquivar): arquivar e desarquivar, com o banco e o servidor falso.
//! - arquivar marca a data de agora, desfixa, e as fixadas de baixo sobem; manda `{conversa,
//!   arquivada}`;
//! - desarquivar volta a conversa para a lista, sem fixar de novo;
//! - a arquivada vale antes da resposta, e o erro do servidor traz a lista dele de volta;
//! - fixar e arquivar seguidos chegam ao servidor na ordem (a fila da 2.10): senão o servidor
//!   ficaria com a arquivada fixada;
//! - sem o banco, a arquivada fica na lista da memória.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_modelo::Segredo;
use conversa_modelo::lista::fixadas;
use conversa_modelo::sessao::Sessao;
use conversa_rede::http::ConfigHttp;
use conversa_rede::{ErroApi, ServerConfig};
use conversa_testes::{RelogioControlado, RespostaFalsa, ServidorHttpFalso};
use time::OffsetDateTime;
use time::macros::datetime;

const EU: i64 = 7;
const PRAZO: Duration = Duration::from_secs(5);
/// A hora do relógio do teste: a data da arquivada na cópia local.
const AGORA: OffsetDateTime = datetime!(2026-11-11 12:00:00 UTC);
/// A data que o servidor guarda (a dele, não a do app).
const ARQUIVADA_NO_SERVIDOR: &str = "2026-11-11T12:00:01.000Z";
/// O tempo da resposta atrasada: o bastante para o teste fazer a mudança seguinte antes dela.
const ATRASO: Duration = Duration::from_millis(500);

/// O que o servidor guarda: a ordem das fixadas e as arquivadas.
#[derive(Default)]
struct Guardado {
    fixadas: Vec<i64>,
    arquivadas: BTreeSet<i64>,
}

/// O servidor falso: quatro conversas, a 1 e a 2 fixadas; os dois `PATCH` (arquivar também
/// desfixa, como o servidor) e, quando o teste manda, a recusa ou a resposta atrasada do próximo.
struct Servidor {
    http: ServidorHttpFalso,
    guardado: Arc<Mutex<Guardado>>,
    recusar: Arc<AtomicBool>,
    atrasar: Arc<AtomicBool>,
    /// A hora em que cada `PATCH` chegou.
    chegadas: Arc<Mutex<Vec<Instant>>>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let guardado = Arc::new(Mutex::new(Guardado {
            fixadas: vec![1, 2],
            ..Guardado::default()
        }));
        let recusar = Arc::new(AtomicBool::new(false));
        let atrasar = Arc::new(AtomicBool::new(false));
        let chegadas = Arc::new(Mutex::new(Vec::new()));
        http.despachar({
            let guardado = Arc::clone(&guardado);
            let recusar = Arc::clone(&recusar);
            let atrasar = Arc::clone(&atrasar);
            let chegadas = Arc::clone(&chegadas);
            move |r| {
                if r.metodo == "GET" && r.caminho() == "/api/conversas" {
                    return Some(RespostaFalsa::json(200, &lista(&guardado.lock().expect("guardado"))));
                }
                if r.metodo != "PATCH" {
                    return None;
                }
                chegadas.lock().expect("chegadas").push(Instant::now());
                if recusar.swap(false, Ordering::SeqCst) {
                    return Some(RespostaFalsa::json(500, r#"{"error":"erro interno"}"#).com_atraso(ATRASO));
                }
                let corpo: serde_json::Value =
                    serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("o corpo é JSON");
                let mut guardado = guardado.lock().expect("guardado");
                let resposta = match r.caminho() {
                    "/api/conversa/fixadas" => {
                        guardado.fixadas = corpo["conversas"]
                            .as_array()
                            .expect("a lista de ids")
                            .iter()
                            .filter_map(serde_json::Value::as_i64)
                            .collect();
                        corpo.to_string()
                    }
                    "/api/conversa/arquivada" => {
                        let id = corpo["conversa"].as_i64().expect("a conversa");
                        let arquivada = corpo["arquivada"].as_bool().expect("o arquivada");
                        if arquivada {
                            guardado.arquivadas.insert(id);
                            guardado.fixadas.retain(|&f| f != id);
                        } else {
                            guardado.arquivadas.remove(&id);
                        }
                        format!(r#"{{"id":{id},"arquivada":{arquivada}}}"#)
                    }
                    _ => return None,
                };
                let resposta = RespostaFalsa::json(200, &resposta);
                Some(if atrasar.swap(false, Ordering::SeqCst) {
                    resposta.com_atraso(ATRASO)
                } else {
                    resposta
                })
            }
        });
        Self {
            http,
            guardado,
            recusar,
            atrasar,
            chegadas,
        }
    }

    /// Os `PATCH` e as leituras da lista, na ordem, com o corpo do `PATCH`.
    fn pedidos(&self) -> Vec<String> {
        self.http
            .recebidas()
            .into_iter()
            .filter(|r| r.metodo == "PATCH" || r.caminho() == "/api/conversas")
            .map(|r| match r.corpo_texto() {
                Some(corpo) if !corpo.is_empty() => format!("{} {} {corpo}", r.metodo, r.caminho()),
                _ => format!("{} {}", r.metodo, r.caminho()),
            })
            .collect()
    }

    fn arquivadas(&self) -> BTreeSet<i64> {
        self.guardado.lock().expect("guardado").arquivadas.clone()
    }

    fn fixadas(&self) -> Vec<i64> {
        self.guardado.lock().expect("guardado").fixadas.clone()
    }
}

/// O `GET /conversas` com o que o servidor guarda.
fn lista(guardado: &Guardado) -> String {
    let itens: Vec<String> = (1..=4_i64)
        .map(|id| {
            let fixada = guardado
                .fixadas
                .iter()
                .position(|&f| f == id)
                .map_or("null".to_string(), |p| (p + 1).to_string());
            let arquivada = if guardado.arquivadas.contains(&id) {
                format!(r#""{ARQUIVADA_NO_SERVIDOR}""#)
            } else {
                "null".to_string()
            };
            format!(
                r#"{{"id":{id},"descricao":"Conversa {id}","tipo":2,"mensagem_id":{},"mensagens_sem_visualizar":1,"fixada_ordem":{fixada},"arquivada_em":{arquivada}}}"#,
                id * 10
            )
        })
        .collect();
    format!("[{}]", itens.join(","))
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

/// O núcleo na conta, com (ou sem) o banco, o relógio parado em [`AGORA`] e a lista já carregada.
async fn montar(servidor: &Servidor, com_banco: bool) -> Nucleo {
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            banco: com_banco.then(|| Arc::new(Banco::em_memoria().expect("banco"))),
            relogio: Some(Arc::new(RelogioControlado::em(AGORA))),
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
}

async fn esperar_que(descricao: &str, condicao: impl Fn() -> bool) {
    let prazo = tokio::time::Instant::now() + PRAZO;
    while !condicao() {
        assert!(tokio::time::Instant::now() < prazo, "não aconteceu em 5 s: {descricao}");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

/// As arquivadas da lista local.
fn arquivadas_de(nucleo: &Nucleo) -> BTreeSet<i64> {
    nucleo
        .conversas()
        .atuais()
        .into_iter()
        .filter(|c| c.arquivada())
        .map(|c| c.id)
        .collect()
}

fn fixadas_de(nucleo: &Nucleo) -> Vec<i64> {
    fixadas(&nucleo.conversas().atuais())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn arquivar_marca_a_data_desfixa_e_as_fixadas_de_baixo_sobem() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor, true).await;
    let antes = servidor.pedidos().len();

    nucleo.conversas().arquivar(1, true).await.expect("arquivou");

    let conversa = nucleo
        .conversas()
        .atuais()
        .into_iter()
        .find(|c| c.id == 1)
        .expect("a conversa 1");
    assert_eq!(conversa.arquivada_em, Some(AGORA), "a data de agora, na cópia local");
    assert!(!conversa.fixada());
    assert_eq!(fixadas_de(&nucleo), [2]);
    let segunda = nucleo
        .conversas()
        .atuais()
        .into_iter()
        .find(|c| c.id == 2)
        .expect("a conversa 2");
    assert_eq!(segunda.fixada_ordem, Some(1), "a de baixo sobe");
    // Só o `PATCH`: o sucesso não relê a lista.
    assert_eq!(
        servidor.pedidos()[antes..],
        [r#"PATCH /api/conversa/arquivada {"conversa":1,"arquivada":true}"#]
    );
    assert_eq!(servidor.arquivadas(), BTreeSet::from([1]));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn desarquivar_volta_para_a_lista_sem_fixar_de_novo() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor, true).await;
    nucleo.conversas().arquivar(1, true).await.expect("arquivou");
    let antes = servidor.pedidos().len();

    nucleo.conversas().arquivar(1, false).await.expect("desarquivou");

    assert!(arquivadas_de(&nucleo).is_empty());
    assert_eq!(fixadas_de(&nucleo), [2], "a desarquivada não volta para as fixadas");
    assert_eq!(
        servidor.pedidos()[antes..],
        [r#"PATCH /api/conversa/arquivada {"conversa":1,"arquivada":false}"#]
    );
    assert!(servidor.arquivadas().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_erro_do_servidor_volta_a_lista_dele() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor, true).await;
    servidor.recusar.store(true, Ordering::SeqCst);
    let antes = servidor.pedidos().len();

    let conversas = nucleo.conversas().clone();
    let arquivando = tokio::spawn(async move { conversas.arquivar(2, true).await });
    // Otimista: a arquivada aparece antes da resposta, e desfixada.
    esperar_que("a 2 arquivada na hora", || {
        arquivadas_de(&nucleo) == BTreeSet::from([2]) && fixadas_de(&nucleo) == [1]
    })
    .await;

    let resultado = arquivando.await.expect("a tarefa terminou");
    assert!(
        matches!(resultado, Err(ErroApi::Servidor { .. })),
        "o erro volta para quem pediu: {resultado:?}"
    );
    // A recarga trouxe a do servidor: a 2 fixada e não arquivada.
    assert!(arquivadas_de(&nucleo).is_empty());
    assert_eq!(fixadas_de(&nucleo), [1, 2]);
    assert_eq!(
        servidor.pedidos()[antes..],
        [
            r#"PATCH /api/conversa/arquivada {"conversa":2,"arquivada":true}"#,
            "GET /api/conversas",
        ]
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fixar_e_arquivar_seguidos_chegam_ao_servidor_na_ordem() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor, true).await;
    servidor.atrasar.store(true, Ordering::SeqCst);
    let antes = servidor.pedidos().len();

    let conversas = nucleo.conversas().clone();
    let fixando = tokio::spawn(async move { conversas.fixar(3).await });
    esperar_que("a 3 fixada na hora", || fixadas_de(&nucleo) == [1, 2, 3]).await;
    let conversas = nucleo.conversas().clone();
    let arquivando = tokio::spawn(async move { conversas.arquivar(3, true).await });
    esperar_que("a 3 arquivada e desfixada na hora", || {
        arquivadas_de(&nucleo) == BTreeSet::from([3]) && fixadas_de(&nucleo) == [1, 2]
    })
    .await;
    assert!(!fixando.is_finished(), "a resposta do fixar ainda não veio");

    fixando.await.expect("a tarefa terminou").expect("fixou");
    arquivando.await.expect("a tarefa terminou").expect("arquivou");
    assert_eq!(
        servidor.pedidos()[antes..],
        [
            r#"PATCH /api/conversa/fixadas {"conversas":[1,2,3]}"#,
            r#"PATCH /api/conversa/arquivada {"conversa":3,"arquivada":true}"#,
        ]
    );
    let chegadas = servidor.chegadas.lock().expect("chegadas").clone();
    assert_eq!(chegadas.len(), 2);
    let intervalo = chegadas[1] - chegadas[0];
    assert!(
        intervalo >= ATRASO,
        "o arquivar chegou {intervalo:?} depois, antes da resposta do fixar"
    );
    // O servidor ficou como a tela: a 3 arquivada e fora das fixadas.
    assert_eq!(servidor.arquivadas(), BTreeSet::from([3]));
    assert_eq!(servidor.fixadas(), [1, 2]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sem_o_banco_a_arquivada_fica_na_memoria() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor, false).await;

    nucleo.conversas().arquivar(1, true).await.expect("arquivou");
    assert_eq!(arquivadas_de(&nucleo), BTreeSet::from([1]));
    assert_eq!(fixadas_de(&nucleo), [2]);

    nucleo.conversas().arquivar(1, false).await.expect("desarquivou");
    assert!(arquivadas_de(&nucleo).is_empty());
    assert_eq!(fixadas_de(&nucleo), [2]);
}
