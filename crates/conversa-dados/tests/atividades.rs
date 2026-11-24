//! Teste da 8.4 (`TODO.md`, FC-800, ATV-01, ATV-02, ATV-04, ATV-05; ≈ K
//! `AtividadesRepositorioTest.kt` e o `reacoesVistas` do `MensagensTest.kt`): o
//! `AtividadesRepositorio` com o servidor falso.
//!
//! - abrir a aba pede a primeira página (`GET /atividades?antes=0&limite=30`) e o contador; a
//!   página cheia não é o fim, e a seguinte vai com o `antes` = o id da última; a curta é o fim, e
//!   depois dele nada mais é pedido;
//! - a primeira página relida fica no lugar da lista; a falha mantém a lista com o erro;
//! - concluir à mão manda o `POST /atividade/concluir {id}`, tira a marca e desce o contador; a
//!   já concluída não manda nada;
//! - as reações vistas vão uma vez por quantidade de reações, a que falhou vai de novo, e acima
//!   de 200 vão em pedaços;
//! - o WS 61 (o `ao_receber_aviso`) com a aba fechada e sem lista relê só o contador; com a aba
//!   aberta, a lista também;
//! - sair da conta zera tudo.

use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::{Arc, Mutex};

use conversa_dados::{AtividadesRepositorio, ConfigDoNucleo, Nucleo};
use conversa_modelo::Segredo;
use conversa_modelo::atividade::TipoAtividade;
use conversa_modelo::sessao::Sessao;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_testes::{RespostaFalsa, ServidorHttpFalso};
use serde_json::{Value, json};

const LISTA: &str = "/api/atividades";
const NOVAS: &str = "/api/atividades/novas";
const CONCLUIR: &str = "/api/atividade/concluir";
const REACOES: &str = "/api/atividades/reacoes-vistas";

/// Uma atividade do servidor (doc 01 §12): a de id par é menção pendente; a ímpar, reação vista.
fn atividade(id: i64) -> Value {
    json!({
        "id": id, "tipo": if id % 2 == 0 { 3 } else { 1 }, "criado_em": "2026-11-20T12:00:00.000Z",
        "pendente": id % 2 == 0, "autor_id": 8, "autor_nome": "Bruno Lima", "autor_avatar_url": null,
        "conversa_id": 42, "conversa_tipo": 1, "conversa_descricao": "Bruno Lima", "mensagem_id": 900 + id,
        "conteudo_tipo": 1, "texto": "oi", "chamada_id": null, "chamada_tipo": null,
        "emoji": if id % 2 == 0 { Value::Null } else { json!("👍") }
    })
}

/// As atividades de `de` até `ate` (descendo), como o servidor manda.
fn pagina(de: i64, ate: i64) -> String {
    Value::Array((ate..=de).rev().map(atividade).collect()).to_string()
}

/// O servidor falso: 45 atividades (100 a 56), em páginas pelo `antes`; o contador; o concluir e
/// as reações vistas, que podem falhar.
struct Servidor {
    http: ServidorHttpFalso,
    novas: Arc<AtomicI32>,
    falhar: Arc<AtomicBool>,
    primeira: Arc<Mutex<Option<String>>>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let novas = Arc::new(AtomicI32::new(23));
        let falhar = Arc::new(AtomicBool::new(false));
        let primeira: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
        http.despachar({
            let (novas, falhar, primeira) = (Arc::clone(&novas), Arc::clone(&falhar), Arc::clone(&primeira));
            move |r| {
                let falha = falhar.load(Ordering::SeqCst);
                match (r.metodo.as_str(), r.caminho()) {
                    ("GET", NOVAS) => Some(RespostaFalsa::json(
                        200,
                        &json!({ "quantidade": novas.load(Ordering::SeqCst) }).to_string(),
                    )),
                    ("GET", LISTA) if falha => Some(RespostaFalsa::json(400, r#"{"error":"Sem atividades agora."}"#)),
                    ("GET", LISTA) => {
                        let antes: i64 = r.parametro("antes").and_then(|a| a.parse().ok()).unwrap_or(0);
                        if antes == 0
                            && let Some(trocada) = primeira.lock().expect("a primeira").clone()
                        {
                            return Some(RespostaFalsa::json(200, &trocada));
                        }
                        let de = if antes == 0 { 100 } else { antes - 1 };
                        let ate = (de - 29).max(56);
                        Some(RespostaFalsa::json(200, &pagina(de, ate)))
                    }
                    ("POST", CONCLUIR) => Some(RespostaFalsa::json(200, r#"{"sucesso":true}"#)),
                    ("POST", REACOES) if falha => Some(RespostaFalsa::json(500, r#"{"error":"falhou"}"#)),
                    ("POST", REACOES) => {
                        let corpo: Value = serde_json::from_str(r.corpo_texto().unwrap_or("{}")).ok()?;
                        let quantas = corpo["mensagens"].as_array().map_or(0, Vec::len);
                        Some(RespostaFalsa::json(200, &json!({ "concluidas": quantas }).to_string()))
                    }
                    _ => Some(RespostaFalsa::json(500, r#"{"error":"fora do teste"}"#)),
                }
            }
        });
        Self {
            http,
            novas,
            falhar,
            primeira,
        }
    }

    fn pedidos_da_lista(&self) -> Vec<(String, String)> {
        self.http
            .recebidas_em("GET", LISTA)
            .iter()
            .map(|r| {
                (
                    r.parametro("antes").unwrap_or_default(),
                    r.parametro("limite").unwrap_or_default(),
                )
            })
            .collect()
    }

    fn corpos(&self, metodo: &str, rota: &str) -> Vec<Value> {
        self.http
            .recebidas_em(metodo, rota)
            .iter()
            .map(|r| serde_json::from_str(r.corpo_texto().unwrap_or("null")).expect("o corpo em JSON"))
            .collect()
    }
}

async fn repositorio(http: &ServidorHttpFalso) -> (Nucleo, AtividadesRepositorio) {
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    nucleo
        .servidor()
        .salvar(ServerConfig::a_partir_de(&http.url("/")).expect("endereço"))
        .expect("salva");
    nucleo
        .sessao()
        .salvar(Sessao {
            token: Segredo::new("tok-das-atividades".to_owned()),
            usuario_id: 7,
            nome: "Ana Souza".into(),
            email: None,
            telefone: None,
            avatar_identificador: None,
            dispositivo_id: Some(12),
        })
        .await;
    let repositorio = AtividadesRepositorio::new(nucleo.api().clone());
    (nucleo, repositorio)
}

fn ids(repositorio: &AtividadesRepositorio) -> Vec<i64> {
    repositorio.lista().atual().itens.iter().map(|a| a.id).collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn abrir_le_a_primeira_pagina_e_o_contador_e_as_seguintes_ate_o_fim() {
    let servidor = Servidor::subir().await;
    let (_nucleo, repositorio) = repositorio(&servidor.http).await;
    assert!(!repositorio.lista().atual().lida, "antes de abrir, nada lido");

    assert!(repositorio.abrir().await, "a primeira página vem");
    assert!(repositorio.aberta());
    assert_eq!(*repositorio.novas().assinar().borrow(), 23, "o contador das pendentes");
    let lista = repositorio.lista().atual();
    assert!(lista.lida && !lista.carregando && !lista.fim && lista.erro.is_none());
    assert_eq!(ids(&repositorio), (71..=100).rev().collect::<Vec<_>>());
    let mencao = &lista.itens[0];
    assert_eq!((mencao.tipo, mencao.pendente), (TipoAtividade::Mencao, true));
    assert_eq!(lista.itens[1].tipo, TipoAtividade::Reacao);
    assert_eq!(lista.itens[1].emoji.as_deref(), Some("👍"));

    assert!(repositorio.carregar_mais().await, "a segunda página entra");
    assert!(repositorio.lista().atual().fim, "a curta (15) é o fim");
    assert_eq!(ids(&repositorio), (56..=100).rev().collect::<Vec<_>>());
    assert!(!repositorio.carregar_mais().await, "no fim, nada mais");
    assert_eq!(
        servidor.pedidos_da_lista(),
        [("0".into(), "30".into()), ("71".into(), "30".into())],
        "a primeira com o antes 0 e a seguinte com o id da última"
    );

    repositorio.fechar();
    assert!(!repositorio.aberta());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_primeira_pagina_relida_fica_no_lugar_e_a_falha_mantem_a_lista() {
    let servidor = Servidor::subir().await;
    let (_nucleo, repositorio) = repositorio(&servidor.http).await;
    assert!(repositorio.abrir().await);
    assert!(repositorio.carregar_mais().await);

    *servidor.primeira.lock().expect("a primeira") = Some(pagina(102, 100));
    assert!(repositorio.carregar().await);
    assert_eq!(ids(&repositorio), [102, 101, 100], "a lista de antes sai");
    assert!(repositorio.lista().atual().fim);

    servidor.falhar.store(true, Ordering::SeqCst);
    assert!(!repositorio.carregar().await);
    let lista = repositorio.lista().atual();
    assert_eq!(ids(&repositorio), [102, 101, 100], "a lista fica");
    assert_eq!(
        lista.erro.as_ref().and_then(|e| e.texto_do_servidor()),
        Some("Sem atividades agora.")
    );
    assert!(!lista.carregando);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn concluir_a_mao_tira_a_marca_e_desce_o_contador() {
    let servidor = Servidor::subir().await;
    let (_nucleo, repositorio) = repositorio(&servidor.http).await;
    assert!(repositorio.abrir().await);

    repositorio.concluir(100).await.expect("conclui");
    assert_eq!(servidor.corpos("POST", CONCLUIR), [json!({ "id": 100 })]);
    let lista = repositorio.lista().atual();
    assert!(!lista.itens[0].pendente, "a marca some na hora");
    assert_eq!(*repositorio.novas().assinar().borrow(), 22, "o contador desce");

    // A já concluída e a reação vista (não pendente) não vão.
    repositorio.concluir(100).await.expect("nada a fazer");
    repositorio.concluir(99).await.expect("nada a fazer");
    repositorio.concluir(12345).await.expect("fora da lista");
    assert_eq!(servidor.corpos("POST", CONCLUIR).len(), 1);
    assert_eq!(*repositorio.novas().assinar().borrow(), 22);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn as_reacoes_vistas_vao_uma_vez_por_quantidade_e_a_falha_vai_de_novo() {
    let servidor = Servidor::subir().await;
    let (_nucleo, repositorio) = repositorio(&servidor.http).await;

    servidor.falhar.store(true, Ordering::SeqCst);
    assert_eq!(
        repositorio
            .concluir_reacoes_vistas(&[(900, 2), (901, 0), (-5, 1)])
            .await,
        0
    );
    servidor.falhar.store(false, Ordering::SeqCst);
    assert_eq!(
        repositorio.concluir_reacoes_vistas(&[(900, 2)]).await,
        1,
        "a que falhou vai de novo"
    );
    assert_eq!(
        repositorio.concluir_reacoes_vistas(&[(900, 2)]).await,
        0,
        "a mesma não vai"
    );
    assert_eq!(
        repositorio.concluir_reacoes_vistas(&[(900, 3)]).await,
        1,
        "uma reação nova vai"
    );
    assert_eq!(
        servidor.corpos("POST", REACOES),
        [
            json!({ "mensagens": [900] }),
            json!({ "mensagens": [900] }),
            json!({ "mensagens": [900] })
        ],
        "sem a de zero reações nem o id local"
    );

    let muitas: Vec<(i64, i64)> = (1..=250).map(|id| (id, 1)).collect();
    assert_eq!(repositorio.concluir_reacoes_vistas(&muitas).await, 250);
    let tamanhos: Vec<usize> = servidor.corpos("POST", REACOES)[3..]
        .iter()
        .map(|c| c["mensagens"].as_array().map_or(0, Vec::len))
        .collect();
    assert_eq!(tamanhos, [200, 50], "acima de 200, em pedaços");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_aviso_61_rele_o_contador_e_a_lista_so_com_a_aba_aberta_ou_lida() {
    let servidor = Servidor::subir().await;
    let (_nucleo, repositorio) = repositorio(&servidor.http).await;

    servidor.novas.store(5, Ordering::SeqCst);
    repositorio.ao_receber_aviso().await;
    assert_eq!(*repositorio.novas().assinar().borrow(), 5);
    assert!(
        servidor.pedidos_da_lista().is_empty(),
        "sem aba nem lista, só o contador"
    );

    assert!(repositorio.abrir().await);
    repositorio.fechar();
    *servidor.primeira.lock().expect("a primeira") =
        Some(pagina(100, 99).replace("\"pendente\":true", "\"pendente\":false"));
    servidor.novas.store(4, Ordering::SeqCst);
    repositorio.ao_receber_aviso().await;
    assert_eq!(*repositorio.novas().assinar().borrow(), 4);
    assert_eq!(
        servidor.pedidos_da_lista().len(),
        2,
        "com lista lida, relê a primeira página"
    );
    assert!(
        repositorio.lista().atual().itens.iter().all(|a| !a.pendente),
        "a concluída em outro lugar perde a marca"
    );

    repositorio.limpar();
    let lista = repositorio.lista().atual();
    assert!(lista.itens.is_empty() && !lista.lida && lista.erro.is_none());
    assert_eq!(*repositorio.novas().assinar().borrow(), 0);
    assert!(!repositorio.aberta());
}
