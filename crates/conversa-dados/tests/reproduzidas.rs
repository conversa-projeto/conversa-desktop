//! Teste da 4.8 (`TODO.md`, FC-405, ANX-10; ≈ K `MensagensTest`, o `marcarReproduzida`; W
//! `useAudioPlayer.ts`): o [`MensagensRepositorio::marcar_reproduzida`], com o banco local e o
//! servidor falso do `conversa-testes` (nada sai da máquina).
//! - o banco marca na hora (o botão deixa de ser verde antes da resposta), e o `POST
//!   /mensagem/reproduzir` vai uma vez, com a conversa e a mensagem;
//! - a otimista (id negativo) não vai; a que falhou vai de novo no próximo *play*;
//! - marcar ouvida não marca vista (o servidor também não).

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
/// A direta com o Bruno, da *fixture* da lista.
const CONVERSA: i64 = 42;
const PRAZO: Duration = Duration::from_secs(5);
/// A espera da resposta lenta: o bastante para o teste olhar o banco antes dela.
const LENTA: Duration = Duration::from_millis(400);

/// O servidor falso: duas gravações do Bruno não ouvidas, e o `POST /mensagem/reproduzir`, que
/// anota a mensagem e pode demorar ou falhar.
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
                ("POST", "/api/mensagem/reproduzir") => {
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
                    let lista = serde_json::json!([gravacao(1), gravacao(2)]);
                    Some(RespostaFalsa::json(200, &lista.to_string()))
                }
                ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                _ => None,
            }
        });
        Self { http, lento, falhar }
    }

    /// As mensagens que chegaram ao `POST /mensagem/reproduzir`, na ordem, todas da conversa certa.
    fn ouvidas(&self) -> Vec<i64> {
        self.http
            .recebidas_em("POST", "/api/mensagem/reproduzir")
            .iter()
            .map(|r| {
                let corpo: serde_json::Value = serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("JSON");
                assert_eq!(corpo["conversa"], CONVERSA, "a conversa vai junto");
                corpo["mensagem"].as_i64().unwrap_or_default()
            })
            .collect()
    }
}

/// Uma gravação do Bruno (tipo 5), não vista nem ouvida, no formato do `GET /mensagens`.
fn gravacao(id: i64) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "remetente_id": 8,
        "remetente": "Bruno",
        "conversa_id": CONVERSA,
        "inserida": "2026-11-15T14:00:01.000Z",
        "recebida": true,
        "visualizada": false,
        "reproduzida": false,
        "conteudos": [{
            "id": 9000 + id, "ordem": 1, "tipo": 5, "conteudo": format!("{id:064x}"),
            "nome": "audio.webm", "extensao": "webm", "transcricao_status": 0, "transcricao": "",
            "duracao": 2.94, "intensidade": null
        }],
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

/// (ouvida, vista) de cada mensagem no banco.
fn no_banco(banco: &Banco) -> Vec<(i64, bool, bool)> {
    banco
        .mensagens_da_conversa(CONVERSA)
        .expect("chat")
        .iter()
        .map(|m| (m.mensagem.id, m.mensagem.reproduzida, m.mensagem.visualizada))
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
async fn o_banco_marca_na_hora_e_o_post_vai_uma_vez() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = montar(&servidor, Arc::clone(&banco)).await;
    let mensagens = nucleo.mensagens().expect("com banco").clone();
    assert_eq!(no_banco(&banco), [(1, false, false), (2, false, false)]);

    // A resposta demora: o banco já está marcado antes dela.
    *servidor.lento.lock().expect("lento") = true;
    let primeira = tokio::spawn({
        let mensagens = mensagens.clone();
        async move { mensagens.marcar_reproduzida(CONVERSA, 1).await }
    });
    esperar_que("o POST no ar", || servidor.ouvidas() == [1]).await;
    assert_eq!(
        no_banco(&banco),
        [(1, true, false), (2, false, false)],
        "ouvida, e não vista"
    );
    // O segundo *play* antes da resposta não manda de novo.
    assert!(!mensagens.marcar_reproduzida(CONVERSA, 1).await);
    assert!(primeira.await.expect("a tarefa"));
    assert!(!mensagens.marcar_reproduzida(CONVERSA, 1).await, "já foi");
    // A otimista nunca vai.
    assert!(!mensagens.marcar_reproduzida(CONVERSA, -3).await);
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(servidor.ouvidas(), [1]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_que_falhou_vai_de_novo_no_proximo_play() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = montar(&servidor, Arc::clone(&banco)).await;
    let mensagens = nucleo.mensagens().expect("com banco").clone();

    servidor.falhar.lock().expect("falhar").insert(2);
    assert!(!mensagens.marcar_reproduzida(CONVERSA, 2).await);
    // O botão já deixou de ser verde (como o Kotlin): o banco continua marcado.
    assert_eq!(no_banco(&banco), [(1, false, false), (2, true, false)]);
    servidor.falhar.lock().expect("falhar").clear();
    assert!(mensagens.marcar_reproduzida(CONVERSA, 2).await, "foi de novo");
    assert_eq!(servidor.ouvidas(), [2, 2]);
}
