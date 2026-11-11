//! Teste da 2.10 (`TODO.md`, FC-207, CON-03; ≈ K `ConversasRepositorioTest.kt`, os casos das
//! fixadas): fixar, desafixar e reordenar, com o banco e o servidor falso.
//! - fixar entra no fim e manda a lista inteira; desafixar tira, e as de baixo sobem;
//! - soltar antes ou depois de outra fixada muda a ordem; sem mudança, nada vai ao servidor;
//! - a ordem nova vale antes da resposta, e o erro do servidor traz a dele de volta pelo `GET
//!   /conversas`;
//! - duas mudanças seguidas valem as duas na hora e vão ao servidor na ordem, a segunda depois da
//!   resposta da primeira; o erro no meio recarrega só no fim da fila;
//! - sem o banco, a ordem nova fica na lista da memória.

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
use conversa_testes::{RespostaFalsa, ServidorHttpFalso};

const EU: i64 = 7;
const PRAZO: Duration = Duration::from_secs(5);

/// O tempo da resposta atrasada: o bastante para o teste fazer a mudança seguinte antes dela.
const ATRASO: Duration = Duration::from_millis(500);

/// O servidor falso: quatro conversas, as fixadas na ordem que ele guarda (a 1 e a 2 no começo),
/// o `PATCH /conversa/fixadas` que troca essa ordem e, quando o teste manda, a recusa do próximo
/// (o 500) ou a resposta atrasada do próximo. A recusa também vem atrasada, para o teste ver a
/// ordem nova antes da resposta.
struct Servidor {
    http: ServidorHttpFalso,
    ordem: Arc<Mutex<Vec<i64>>>,
    recusar: Arc<AtomicBool>,
    atrasar: Arc<AtomicBool>,
    /// A hora em que cada `PATCH` chegou.
    chegadas: Arc<Mutex<Vec<Instant>>>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let ordem = Arc::new(Mutex::new(vec![1_i64, 2]));
        let recusar = Arc::new(AtomicBool::new(false));
        let atrasar = Arc::new(AtomicBool::new(false));
        let chegadas = Arc::new(Mutex::new(Vec::new()));
        http.despachar({
            let ordem = Arc::clone(&ordem);
            let recusar = Arc::clone(&recusar);
            let atrasar = Arc::clone(&atrasar);
            let chegadas = Arc::clone(&chegadas);
            move |r| match (r.metodo.as_str(), r.caminho()) {
                ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &lista(&ordem.lock().expect("ordem")))),
                ("PATCH", "/api/conversa/fixadas") => {
                    chegadas.lock().expect("chegadas").push(Instant::now());
                    if recusar.swap(false, Ordering::SeqCst) {
                        return Some(RespostaFalsa::json(500, r#"{"error":"erro interno"}"#).com_atraso(ATRASO));
                    }
                    let corpo = r.corpo_texto().unwrap_or_default();
                    let pedido: serde_json::Value = serde_json::from_str(corpo).expect("o corpo é JSON");
                    let nova: Vec<i64> = pedido["conversas"]
                        .as_array()
                        .expect("a lista de ids")
                        .iter()
                        .filter_map(serde_json::Value::as_i64)
                        .collect();
                    *ordem.lock().expect("ordem") = nova;
                    let resposta = RespostaFalsa::json(200, corpo);
                    Some(if atrasar.swap(false, Ordering::SeqCst) {
                        resposta.com_atraso(ATRASO)
                    } else {
                        resposta
                    })
                }
                _ => None,
            }
        });
        Self {
            http,
            ordem,
            recusar,
            atrasar,
            chegadas,
        }
    }

    /// A ordem que o servidor guarda.
    fn ordem(&self) -> Vec<i64> {
        self.ordem.lock().expect("ordem").clone()
    }

    fn chegadas(&self) -> Vec<Instant> {
        self.chegadas.lock().expect("chegadas").clone()
    }

    /// Os `PATCH` das fixadas e as leituras da lista, na ordem, com o corpo do `PATCH`.
    fn pedidos(&self) -> Vec<String> {
        self.http
            .recebidas()
            .into_iter()
            .filter(|r| r.caminho() == "/api/conversa/fixadas" || r.caminho() == "/api/conversas")
            .map(|r| match r.corpo_texto() {
                Some(corpo) if !corpo.is_empty() => format!("{} {} {corpo}", r.metodo, r.caminho()),
                _ => format!("{} {}", r.metodo, r.caminho()),
            })
            .collect()
    }
}

/// O `GET /conversas` com a ordem das fixadas `ordem` (posição = índice + 1).
fn lista(ordem: &[i64]) -> String {
    let itens: Vec<String> = (1..=4_i64)
        .map(|id| {
            let fixada = ordem
                .iter()
                .position(|&f| f == id)
                .map_or("null".to_string(), |p| (p + 1).to_string());
            format!(
                r#"{{"id":{id},"descricao":"Conversa {id}","tipo":2,"mensagem_id":{},"mensagens_sem_visualizar":0,"fixada_ordem":{fixada}}}"#,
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

/// O núcleo na conta, com (ou sem) o banco, e a lista já carregada.
async fn montar(servidor: &Servidor, com_banco: bool) -> Nucleo {
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            banco: com_banco.then(|| Arc::new(Banco::em_memoria().expect("banco"))),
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

fn fixadas_de(nucleo: &Nucleo) -> Vec<i64> {
    fixadas(&nucleo.conversas().atuais())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fixar_entra_no_fim_e_desafixar_tira_mandando_a_lista_inteira() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor, true).await;
    assert_eq!(fixadas_de(&nucleo), [1, 2]);
    let antes = servidor.pedidos().len();

    nucleo.conversas().fixar(3).await.expect("fixou");
    assert_eq!(fixadas_de(&nucleo), [1, 2, 3]);
    nucleo.conversas().desafixar(1).await.expect("desafixou");
    assert_eq!(fixadas_de(&nucleo), [2, 3]);

    // Só os `PATCH`, com a lista inteira na ordem: o sucesso não relê a lista.
    assert_eq!(
        servidor.pedidos()[antes..],
        [
            r#"PATCH /api/conversa/fixadas {"conversas":[1,2,3]}"#,
            r#"PATCH /api/conversa/fixadas {"conversas":[2,3]}"#,
        ]
    );
    // A posição que o banco guardou é a do servidor (1 = a primeira).
    let posicoes: Vec<(i64, Option<i32>)> = nucleo
        .conversas()
        .atuais()
        .into_iter()
        .map(|c| (c.id, c.fixada_ordem))
        .filter(|(_, p)| p.is_some())
        .collect();
    assert_eq!(posicoes.len(), 2);
    assert!(posicoes.contains(&(2, Some(1))) && posicoes.contains(&(3, Some(2))));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn soltar_muda_a_ordem_e_sem_mudanca_nada_vai_ao_servidor() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor, true).await;
    nucleo.conversas().fixar(3).await.expect("fixou");
    let antes = servidor.pedidos().len();

    // A 3 na metade de cima da 1: vai para o começo.
    nucleo.conversas().mover_fixada(3, 1, false).await.expect("moveu");
    assert_eq!(fixadas_de(&nucleo), [3, 1, 2]);
    // A 3 na metade de baixo da 2: vai para o fim.
    nucleo.conversas().mover_fixada(3, 2, true).await.expect("moveu");
    assert_eq!(fixadas_de(&nucleo), [1, 2, 3]);

    // Sem mudança: logo antes da de baixo, sobre ela mesma, sobre a que não é fixada, desafixar
    // a que não é, fixar a última de novo.
    nucleo.conversas().mover_fixada(1, 2, false).await.expect("sem mudança");
    nucleo.conversas().mover_fixada(2, 2, true).await.expect("sem mudança");
    nucleo.conversas().mover_fixada(2, 4, false).await.expect("sem mudança");
    nucleo.conversas().desafixar(4).await.expect("sem mudança");
    nucleo.conversas().fixar(3).await.expect("sem mudança");
    assert_eq!(fixadas_de(&nucleo), [1, 2, 3]);
    assert_eq!(
        servidor.pedidos()[antes..],
        [
            r#"PATCH /api/conversa/fixadas {"conversas":[3,1,2]}"#,
            r#"PATCH /api/conversa/fixadas {"conversas":[1,2,3]}"#,
        ]
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_erro_do_servidor_volta_a_ordem_dele() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor, true).await;
    servidor.recusar.store(true, Ordering::SeqCst);
    let antes = servidor.pedidos().len();

    let conversas = nucleo.conversas().clone();
    let movendo = tokio::spawn(async move { conversas.mover_fixada(2, 1, false).await });
    // Otimista: a ordem nova aparece antes da resposta.
    esperar_que("a ordem nova antes da resposta", || fixadas_de(&nucleo) == [2, 1]).await;

    let resultado = movendo.await.expect("a tarefa terminou");
    assert!(
        matches!(resultado, Err(ErroApi::Servidor { .. })),
        "o erro volta para quem pediu: {resultado:?}"
    );
    // A recarga trouxe a do servidor.
    assert_eq!(fixadas_de(&nucleo), [1, 2]);
    assert_eq!(
        servidor.pedidos()[antes..],
        [
            r#"PATCH /api/conversa/fixadas {"conversas":[2,1]}"#,
            "GET /api/conversas",
        ]
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn duas_mudancas_seguidas_valem_na_hora_e_vao_ao_servidor_na_ordem() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor, true).await;
    servidor.atrasar.store(true, Ordering::SeqCst);
    let antes = servidor.pedidos().len();

    let conversas = nucleo.conversas().clone();
    let fixando = tokio::spawn(async move { conversas.fixar(3).await });
    esperar_que("a 3 fixada na hora", || fixadas_de(&nucleo) == [1, 2, 3]).await;
    let conversas = nucleo.conversas().clone();
    let desafixando = tokio::spawn(async move { conversas.desafixar(1).await });
    // A segunda mudança também vale na hora, sem esperar a resposta da primeira.
    esperar_que("a 1 desafixada na hora", || fixadas_de(&nucleo) == [2, 3]).await;
    assert!(!fixando.is_finished(), "a resposta da primeira ainda não veio");

    fixando.await.expect("a tarefa terminou").expect("fixou");
    desafixando.await.expect("a tarefa terminou").expect("desafixou");
    assert_eq!(
        servidor.pedidos()[antes..],
        [
            r#"PATCH /api/conversa/fixadas {"conversas":[1,2,3]}"#,
            r#"PATCH /api/conversa/fixadas {"conversas":[2,3]}"#,
        ]
    );
    // A segunda só saiu depois da resposta da primeira: as duas não chegam trocadas.
    let chegadas = servidor.chegadas();
    assert_eq!(chegadas.len(), 2);
    let intervalo = chegadas[1] - chegadas[0];
    assert!(
        intervalo >= ATRASO,
        "a segunda chegou {intervalo:?} depois da primeira, antes da resposta dela"
    );
    // O servidor ficou com a ordem da tela.
    assert_eq!(servidor.ordem(), [2, 3]);
    assert_eq!(fixadas_de(&nucleo), [2, 3]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_erro_no_meio_da_fila_recarrega_so_no_fim() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor, true).await;
    servidor.recusar.store(true, Ordering::SeqCst);
    let antes = servidor.pedidos().len();

    let conversas = nucleo.conversas().clone();
    let fixando = tokio::spawn(async move { conversas.fixar(3).await });
    esperar_que("a 3 fixada na hora", || fixadas_de(&nucleo) == [1, 2, 3]).await;
    let conversas = nucleo.conversas().clone();
    let movendo = tokio::spawn(async move { conversas.mover_fixada(3, 1, false).await });
    esperar_que("a 3 no começo na hora", || fixadas_de(&nucleo) == [3, 1, 2]).await;
    assert!(!fixando.is_finished(), "a recusa da primeira ainda não veio");

    let fixou = fixando.await.expect("a tarefa terminou");
    assert!(
        matches!(fixou, Err(ErroApi::Servidor { .. })),
        "a primeira volta com o erro: {fixou:?}"
    );
    movendo.await.expect("a tarefa terminou").expect("moveu");
    // A recarga não passou entre as duas (ela tiraria a 3 da tela): só no fim, e a lista dela é a
    // da segunda, que leva a lista inteira.
    assert_eq!(
        servidor.pedidos()[antes..],
        [
            r#"PATCH /api/conversa/fixadas {"conversas":[1,2,3]}"#,
            r#"PATCH /api/conversa/fixadas {"conversas":[3,1,2]}"#,
            "GET /api/conversas",
        ]
    );
    assert_eq!(servidor.ordem(), [3, 1, 2]);
    assert_eq!(fixadas_de(&nucleo), [3, 1, 2]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sem_o_banco_a_ordem_nova_fica_na_memoria() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor, false).await;

    nucleo.conversas().fixar(4).await.expect("fixou");
    assert_eq!(fixadas_de(&nucleo), [1, 2, 4]);
    nucleo.conversas().mover_fixada(4, 1, false).await.expect("moveu");
    assert_eq!(fixadas_de(&nucleo), [4, 1, 2]);
}
