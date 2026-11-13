//! Teste da 3.10 (`TODO.md`, FC-308, MSG-04; ≈ K `MensagensRepositorio.marcarLida`; W
//! `stores/chat.ts` `marcarVisualizadas`): o [`MensagensRepositorio::marcar_vistas`], com o banco
//! local e o servidor falso do `conversa-testes` (nada sai da máquina).
//! - um `POST /mensagem/visualizar` por mensagem, uma vez só, mesmo com a tela pedindo de novo
//!   enquanto ele está no ar; o banco e o contador só mudam depois da resposta;
//! - a que falhou fica não vista e vai de novo no pedido seguinte;
//! - a resposta que chega depois de a conta sair não volta ao banco, e a conta seguinte pede de novo.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_modelo::Segredo;
use conversa_modelo::sessao::Sessao;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, fixtures};

const EU: i64 = 7;
/// A direta com o Bruno, da *fixture* da lista (3 não lidas).
const CONVERSA: i64 = 42;
const PRAZO: Duration = Duration::from_secs(5);
/// A espera da resposta lenta: o bastante para o teste olhar antes dela.
const LENTA: Duration = Duration::from_millis(400);

/// O servidor falso: a lista da *fixture*, as três do Bruno não vistas e uma minha, e o `POST
/// /mensagem/visualizar`, que anota a mensagem e pode demorar ou falhar.
struct Servidor {
    http: ServidorHttpFalso,
    lento: Arc<Mutex<bool>>,
    falhar: Arc<Mutex<HashSet<i64>>>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let lento = Arc::new(Mutex::new(false));
        let falhar: Arc<Mutex<HashSet<i64>>> = Arc::default();
        http.despachar({
            let lento = Arc::clone(&lento);
            let falhar = Arc::clone(&falhar);
            move |r| match (r.metodo.as_str(), r.caminho()) {
                ("POST", "/api/mensagem/visualizar") => {
                    let corpo: serde_json::Value =
                        serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("o corpo é JSON");
                    let id = corpo["mensagem"].as_i64().unwrap_or_default();
                    if falhar.lock().expect("falhar").contains(&id) {
                        return Some(RespostaFalsa::json(500, r#"{"error":"erro interno"}"#));
                    }
                    let resposta = RespostaFalsa::json(200, r#"{"sucesso":true}"#);
                    Some(if *lento.lock().expect("lento") {
                        resposta.com_atraso(LENTA)
                    } else {
                        resposta
                    })
                }
                ("GET", "/api/mensagens") => {
                    let lista = serde_json::json!([
                        mensagem(1, 8, "Bruno"),
                        mensagem(2, 8, "Bruno"),
                        mensagem(3, 8, "Bruno"),
                        mensagem(4, EU, "Ana"),
                    ]);
                    Some(RespostaFalsa::json(200, &lista.to_string()))
                }
                ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                _ => None,
            }
        });
        Self { http, lento, falhar }
    }

    fn lento(&self, lento: bool) {
        *self.lento.lock().expect("lento") = lento;
    }

    fn falhar(&self, ids: &[i64]) {
        *self.falhar.lock().expect("falhar") = ids.iter().copied().collect();
    }

    /// As mensagens que chegaram ao `POST /mensagem/visualizar`, na ordem (as que falharam também),
    /// todas da conversa certa.
    fn vistas(&self) -> Vec<i64> {
        self.http
            .recebidas_em("POST", "/api/mensagem/visualizar")
            .iter()
            .map(|r| {
                let corpo: serde_json::Value = serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("JSON");
                assert_eq!(corpo["conversa"], CONVERSA, "a conversa vai junto");
                corpo["mensagem"].as_i64().unwrap_or_default()
            })
            .collect()
    }
}

/// Uma mensagem de texto da direta, não vista, no formato do `GET /mensagens`.
fn mensagem(id: i64, remetente_id: i64, nome: &str) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "remetente_id": remetente_id,
        "remetente": nome,
        "conversa_id": CONVERSA,
        "inserida": "2026-11-13T14:00:01.000Z",
        "recebida": true,
        "visualizada": false,
        "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": format!("texto {id}")}],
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

/// O núcleo com o `banco`, sem tempo real.
fn montar(servidor: &Servidor, banco: Arc<Banco>) -> Nucleo {
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            banco: Some(banco),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    nucleo
        .servidor()
        .salvar(ServerConfig::a_partir_de(&servidor.http.url("/")).expect("endereço"))
        .expect("servidor salvo");
    nucleo
}

/// Entra na conta, com a lista das conversas e as mensagens da direta no banco.
async fn entrar(nucleo: &Nucleo, banco: &Banco) {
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
    assert_eq!(nao_lidas(banco), Some(3), "as 3 do Bruno");
}

fn nao_lidas(banco: &Banco) -> Option<i32> {
    banco.conversa(CONVERSA).expect("conversa").map(|c| c.nao_lidas)
}

/// As mensagens vistas no banco.
fn vistas_no_banco(banco: &Banco) -> Vec<i64> {
    banco
        .mensagens_da_conversa(CONVERSA)
        .expect("chat")
        .iter()
        .filter(|m| m.mensagem.visualizada)
        .map(|m| m.mensagem.id)
        .collect()
}

async fn esperar_que(descricao: &str, condicao: impl Fn() -> bool) {
    let prazo = tokio::time::Instant::now() + PRAZO;
    while !condicao() {
        assert!(tokio::time::Instant::now() < prazo, "não aconteceu em 5 s: {descricao}");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cada_vista_vai_uma_vez_e_o_contador_desce_depois_da_resposta() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = montar(&servidor, Arc::clone(&banco));
    entrar(&nucleo, &banco).await;
    let mensagens = nucleo.mensagens().expect("com banco").clone();

    // A tela pede, e pede de novo antes da resposta (a lenta): vai uma vez cada uma.
    servidor.lento(true);
    let primeira = tokio::spawn({
        let mensagens = mensagens.clone();
        async move { mensagens.marcar_vistas(CONVERSA, vec![1, 2, 3]).await }
    });
    esperar_que("o primeiro POST no ar", || servidor.vistas() == [1]).await;
    assert_eq!(
        mensagens.marcar_vistas(CONVERSA, vec![1, 2, 3]).await,
        0,
        "já estão indo"
    );
    assert!(vistas_no_banco(&banco).is_empty(), "antes da resposta, nada muda");
    assert_eq!(nao_lidas(&banco), Some(3), "nem o contador");
    assert_eq!(primeira.await.expect("a tarefa"), 3);
    assert_eq!(servidor.vistas(), [1, 2, 3], "uma vez cada, na ordem");
    assert_eq!(vistas_no_banco(&banco), [1, 2, 3]);
    assert_eq!(nao_lidas(&banco), Some(0));

    // De novo (a lista da tela ainda sem a mudança): nada vai. A otimista nunca vai.
    servidor.lento(false);
    assert_eq!(mensagens.marcar_vistas(CONVERSA, vec![1, 2, 3, -1]).await, 0);
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(servidor.vistas(), [1, 2, 3]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_que_falhou_vai_de_novo_e_a_conta_que_saiu_nao_grava() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = montar(&servidor, Arc::clone(&banco));
    entrar(&nucleo, &banco).await;
    let mensagens = nucleo.mensagens().expect("com banco").clone();

    // A 2 falha: fica não vista, e o contador desce só a 1.
    servidor.falhar(&[2]);
    assert_eq!(mensagens.marcar_vistas(CONVERSA, vec![1, 2]).await, 1);
    assert_eq!(vistas_no_banco(&banco), [1]);
    assert_eq!(nao_lidas(&banco), Some(2));
    // No pedido seguinte, só a 2 vai de novo.
    servidor.falhar(&[]);
    assert_eq!(mensagens.marcar_vistas(CONVERSA, vec![1, 2]).await, 1);
    assert_eq!(servidor.vistas(), [1, 2, 2]);
    assert_eq!(vistas_no_banco(&banco), [1, 2]);
    assert_eq!(nao_lidas(&banco), Some(1));

    // A conta sai com a 3 no ar: a resposta não volta ao banco (que a saída apagou).
    servidor.lento(true);
    let saindo = tokio::spawn({
        let mensagens = mensagens.clone();
        async move { mensagens.marcar_vistas(CONVERSA, vec![3]).await }
    });
    esperar_que("o POST da 3 no ar", || servidor.vistas().len() == 4).await;
    nucleo.sair_da_conta().await;
    assert_eq!(saindo.await.expect("a tarefa"), 0, "a resposta de depois não grava");
    assert!(banco.mensagens_da_conversa(CONVERSA).expect("chat").is_empty());

    // A conta seguinte (a mesma pessoa, de novo) pede todas de novo: o que foi pedido era da
    // conta que saiu.
    servidor.lento(false);
    entrar(&nucleo, &banco).await;
    assert_eq!(mensagens.marcar_vistas(CONVERSA, vec![1, 2, 3]).await, 3);
    assert_eq!(servidor.vistas(), [1, 2, 2, 3, 1, 2, 3]);
}
