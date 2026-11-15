//! Teste da 7.5 (`TODO.md`, FC-503, ENV-18; ≈ K `MensagensRepositorio.ocultar`; W
//! `excluirMensagem`): o [`MensagensRepositorio::ocultar`], com o banco local e o servidor falso do
//! `conversa-testes` (nada sai da máquina).
//! - o `DELETE /mensagem?id=` com o `excluida_em` na resposta deixa a mensagem na lista, oculta,
//!   e só depois da resposta;
//! - sem o `excluida_em` (a agendada que não saiu, que o servidor apaga e devolve a linha), ela sai
//!   do banco e da lista;
//! - a recusa (a permissão `ocultar`) não muda nada e devolve o texto do servidor.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, ListaDeMensagens, MensagensRepositorio, Nucleo};
use conversa_modelo::Segredo;
use conversa_modelo::sessao::Sessao;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, fixtures};
use time::macros::datetime;
use tokio::sync::watch;

const EU: i64 = 7;
/// A direta com o Bruno, da *fixture* da lista.
const CONVERSA: i64 = 42;
/// A minha que já saiu.
const VISTA: i64 = 500;
/// A minha agendada para amanhã.
const AGENDADA: i64 = 501;
const PRAZO: Duration = Duration::from_secs(5);
/// A espera da resposta lenta: o bastante para o teste olhar o banco antes dela.
const LENTA: Duration = Duration::from_millis(400);
const OCULTA_EM: &str = "2026-11-15T14:00:00.000Z";
const RECUSA: &str = "Você não tem permissão para: ocultar as próprias mensagens.";

/// O que o `DELETE /mensagem` falso responde.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Resposta {
    Aceita,
    Lenta,
    Recusada,
}

/// O servidor falso: as minhas duas mensagens (a que saiu e a agendada) e o `DELETE /mensagem`,
/// que responde como o servidor (§10.9): a marca, na que saiu; a linha apagada, na agendada.
struct Servidor {
    http: ServidorHttpFalso,
    resposta: Arc<Mutex<Resposta>>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let resposta = Arc::new(Mutex::new(Resposta::Aceita));
        http.despachar({
            let resposta = Arc::clone(&resposta);
            move |r| match (r.metodo.as_str(), r.caminho()) {
                ("DELETE", "/api/mensagem") => {
                    let id: i64 = r.parametro("id")?.parse().ok()?;
                    let corpo = if id == AGENDADA {
                        serde_json::json!({
                            "id": id, "usuario_id": EU, "conversa_id": CONVERSA,
                            "inserida": "2026-11-15T13:01:00.000Z", "alterada": null,
                            "visivel_em": "2026-11-16T11:00:00.000Z", "excluida_em": null, "excluida_por": null,
                            "conteudo": {"id": 9501, "mensagem_id": id, "ordem": 1, "tipo": 1, "conteudo": "Bom dia!"}
                        })
                    } else {
                        serde_json::json!({"id": id, "conversa_id": CONVERSA, "excluida_em": OCULTA_EM})
                    };
                    let aceita = RespostaFalsa::json(200, &corpo.to_string());
                    Some(match *resposta.lock().expect("resposta") {
                        Resposta::Aceita => aceita,
                        Resposta::Lenta => aceita.com_atraso(LENTA),
                        Resposta::Recusada => {
                            RespostaFalsa::json(403, &serde_json::json!({"error": RECUSA}).to_string())
                        }
                    })
                }
                ("GET", "/api/mensagens") => Some(RespostaFalsa::json(200, &mensagens().to_string())),
                ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                _ => None,
            }
        });
        Self { http, resposta }
    }

    /// Os ids dos `DELETE /mensagem` que chegaram, na ordem.
    fn ocultadas(&self) -> Vec<String> {
        self.http
            .recebidas_em("DELETE", "/api/mensagem")
            .iter()
            .filter_map(|r| r.parametro("id"))
            .collect()
    }

    fn responder(&self, resposta: Resposta) {
        *self.resposta.lock().expect("resposta") = resposta;
    }
}

/// As minhas duas, no formato do `GET /mensagens`.
fn mensagens() -> serde_json::Value {
    let minha = |id: i64, conteudo: &str| {
        serde_json::json!({
            "id": id,
            "remetente_id": EU,
            "remetente": "Ana",
            "conversa_id": CONVERSA,
            "inserida": "2026-11-15T13:00:00.000Z",
            "recebida": true,
            "visualizada": true,
            "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": conteudo}],
        })
    };
    let mut agendada = minha(AGENDADA, "Bom dia!");
    agendada["visivel_em"] = "2026-11-16T11:00:00.000Z".into();
    serde_json::json!([minha(VISTA, "Vou sim."), agendada])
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
    nucleo
        .mensagens()
        .expect("com banco")
        .carregar_recentes(CONVERSA)
        .await
        .expect("as mensagens");
    nucleo
}

/// A lista da conversa quando `pronto` vale: (o id, oculta) de cada uma.
async fn esperar(
    lista: &mut watch::Receiver<Option<ListaDeMensagens>>,
    pronto: impl Fn(&[(i64, bool)]) -> bool,
) -> Vec<(i64, bool)> {
    let espera = async {
        loop {
            {
                let atual = lista.borrow_and_update();
                if let Some(mensagens) = atual.as_ref() {
                    let ids: Vec<(i64, bool)> = mensagens.iter().map(|m| (m.id, m.oculta())).collect();
                    if pronto(&ids) {
                        return ids;
                    }
                }
            }
            if lista.changed().await.is_err() {
                return Vec::new();
            }
        }
    };
    tokio::time::timeout(PRAZO, espera)
        .await
        .expect("a lista não chegou ao esperado")
}

/// O `excluida_em` da mensagem `id` no banco (`None`: ela não está lá).
fn no_banco(banco: &Banco, id: i64) -> Option<Option<time::OffsetDateTime>> {
    banco
        .mensagem(id)
        .expect("o banco")
        .map(|completa| completa.mensagem.excluida_em)
}

async fn esperar_que(descricao: &str, condicao: impl Fn() -> bool) {
    let prazo = tokio::time::Instant::now() + PRAZO;
    while !condicao() {
        assert!(tokio::time::Instant::now() < prazo, "não aconteceu em 5 s: {descricao}");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

fn repositorio(nucleo: &Nucleo) -> MensagensRepositorio {
    nucleo.mensagens().expect("com banco").clone()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_que_ja_saiu_fica_oculta_na_lista_e_so_depois_da_resposta() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = montar(&servidor, Arc::clone(&banco)).await;
    let mensagens = repositorio(&nucleo);
    let observacao = mensagens.observar(CONVERSA);
    let mut lista = observacao.assinar();
    esperar(&mut lista, |l| l == [(VISTA, false), (AGENDADA, false)]).await;

    // A resposta demora: até ela chegar, nada muda (W e K não escondem antes).
    servidor.responder(Resposta::Lenta);
    let indo = tokio::spawn({
        let mensagens = mensagens.clone();
        async move { mensagens.ocultar(CONVERSA, VISTA).await }
    });
    esperar_que("o DELETE no ar", || servidor.ocultadas().len() == 1).await;
    assert_eq!(no_banco(&banco, VISTA), Some(None), "ainda não oculta");
    indo.await.expect("a tarefa").expect("aceita");

    assert_eq!(servidor.ocultadas(), ["500"], "o id vai na query");
    assert_eq!(
        no_banco(&banco, VISTA),
        Some(Some(datetime!(2026-11-15 14:00 UTC))),
        "a data do servidor"
    );
    assert_eq!(
        esperar(&mut lista, |l| l.first() == Some(&(VISTA, true))).await,
        [(VISTA, true), (AGENDADA, false)],
        "continua na conversa, oculta"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_agendada_que_nao_saiu_some_do_banco_e_da_lista() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = montar(&servidor, Arc::clone(&banco)).await;
    let mensagens = repositorio(&nucleo);
    let observacao = mensagens.observar(CONVERSA);
    let mut lista = observacao.assinar();
    esperar(&mut lista, |l| l.len() == 2).await;

    mensagens.ocultar(CONVERSA, AGENDADA).await.expect("aceita");

    assert_eq!(servidor.ocultadas(), ["501"]);
    assert_eq!(no_banco(&banco, AGENDADA), None, "apagada de vez");
    assert_eq!(
        esperar(&mut lista, |l| l.len() == 1).await,
        [(VISTA, false)],
        "a outra fica como estava"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_recusa_nao_muda_nada_e_devolve_o_texto_do_servidor() {
    let servidor = Servidor::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = montar(&servidor, Arc::clone(&banco)).await;
    let mensagens = repositorio(&nucleo);
    servidor.responder(Resposta::Recusada);

    for id in [VISTA, AGENDADA] {
        let erro = mensagens.ocultar(CONVERSA, id).await.expect_err("recusada");
        assert_eq!(erro.texto_do_servidor(), Some(RECUSA));
        assert_eq!(no_banco(&banco, id), Some(None), "a {id} fica como estava");
    }
    assert_eq!(
        servidor.ocultadas(),
        ["500", "501"],
        "uma vez cada: o DELETE não se repete"
    );
}
