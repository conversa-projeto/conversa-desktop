//! As votações (TODO 7.15 e 7.16, FC-516 e FC-517; ≈ K `EnquetesRepositorioTest.kt`; W
//! `stores/enquetes.ts`): o `EnquetesRepositorio` do `SyncManager`, com o socket falso e um
//! servidor falso que guarda uma votação e responde como o `src/enquetes.ts` (doc 01 §10.13):
//! - leituras simultâneas da mesma votação viram uma só, e as duas recebem o resultado;
//! - votar manda a lista inteira e substitui a guardada; o WS 62 relê só a que já foi lida;
//! - encerrar e mudar a data final (o `null` explícito tira a data) guardam a resposta;
//! - criar manda a pergunta e as opções sem os espaços das pontas, sem as vazias, e a data em ISO;
//!   a recusa traz o texto do servidor;
//! - o fim da sessão esquece as votações, e a resposta pedida antes dele não volta.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, ConfigSincronizacao, Estado, Nucleo, SyncManager};
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, ConfigTempoReal, EstadoConexao};
use conversa_rede::{ServerConfig, Token};
use conversa_testes::{ConexaoFalsa, RequisicaoRecebida, RespostaFalsa, ServidorHttpFalso, SocketFalso};
use serde_json::{Value, json};
use time::macros::datetime;

const EU: i64 = 7;
const GRUPO: i64 = 50;
const DIRETA: i64 = 51;
/// A votação guardada no servidor falso.
const ENQUETE: i64 = 42;
/// Outra votação, que o teste não abre.
const OUTRA: i64 = 43;
const PRAZO: Duration = Duration::from_secs(5);
const LOGIN: &str = r#"{"tipo":1,"token":"tok-da-sessao"}"#;
const ATRASO: Duration = Duration::from_millis(500);

/// A votação do servidor falso: as opções 1 ("Centro") e 2 ("Shopping"), com quem votou em cada.
#[derive(Default)]
struct Servidor {
    /// Os votos: (opção, pessoa).
    votos: Vec<(i64, i64)>,
    encerrada: bool,
    encerra_em: Option<String>,
}

fn erro(status: u16, texto: &str) -> RespostaFalsa {
    RespostaFalsa::json(status, &json!({ "error": texto }).to_string())
}

impl Servidor {
    fn json(&self, id: i64) -> Value {
        let votantes = |opcao: i64| -> Vec<Value> {
            self.votos
                .iter()
                .filter(|(o, _)| *o == opcao)
                .map(|(_, p)| json!({ "id": p, "nome": format!("Pessoa {p}") }))
                .collect()
        };
        let mut pessoas: Vec<i64> = self.votos.iter().map(|(_, p)| *p).collect();
        pessoas.sort_unstable();
        pessoas.dedup();
        let meus: Vec<i64> = self.votos.iter().filter(|(_, p)| *p == EU).map(|(o, _)| *o).collect();
        json!({
            "id": id, "conversa_id": GRUPO, "mensagem_id": 900, "pergunta": "Onde vamos almoçar?",
            "multipla": false, "criado_por": EU,
            "encerra_em": self.encerra_em, "encerrada_em": null, "encerrada": self.encerrada,
            "pode_encerrar": !self.encerrada, "pode_alterar_prazo": !self.encerrada,
            "opcoes": [
                { "id": 1, "texto": "Centro", "votantes": votantes(1) },
                { "id": 2, "texto": "Shopping", "votantes": votantes(2) },
            ],
            "total_votantes": pessoas.len(),
            "meus_votos": meus,
        })
    }

    fn responder(&mut self, r: &RequisicaoRecebida) -> Option<RespostaFalsa> {
        let corpo: Value = r
            .corpo_texto()
            .and_then(|t| serde_json::from_str(t).ok())
            .unwrap_or(Value::Null);
        Some(match (r.metodo.as_str(), r.caminho()) {
            ("GET", "/api/enquete") => {
                let id = r.parametro("id")?.parse::<i64>().ok()?;
                if id != ENQUETE && id != OUTRA {
                    return Some(erro(404, "Votação não encontrada!"));
                }
                RespostaFalsa::json(200, &self.json(id).to_string())
            }
            ("POST", "/api/enquete/votar") => {
                let opcoes: Vec<i64> = corpo["opcoes"].as_array()?.iter().filter_map(Value::as_i64).collect();
                if self.encerrada {
                    return Some(erro(400, "Esta votação já foi encerrada."));
                }
                if opcoes.len() > 1 {
                    return Some(erro(400, "Esta votação aceita uma opção só."));
                }
                self.votos.retain(|(_, p)| *p != EU);
                self.votos.extend(opcoes.into_iter().map(|o| (o, EU)));
                RespostaFalsa::json(200, &self.json(ENQUETE).to_string())
            }
            ("POST", "/api/enquete/encerrar") => {
                self.encerrada = true;
                RespostaFalsa::json(200, &self.json(ENQUETE).to_string())
            }
            ("PATCH", "/api/enquete") => {
                self.encerra_em = corpo["encerra_em"].as_str().map(str::to_owned);
                RespostaFalsa::json(200, &self.json(ENQUETE).to_string())
            }
            ("PUT", "/api/enquete") => {
                if corpo["conversa_id"].as_i64() == Some(DIRETA) {
                    return Some(erro(400, "Votação só pode ser criada em grupos."));
                }
                RespostaFalsa::json(
                    200,
                    &json!({ "id": 901, "conversa_id": GRUPO, "usuario_id": EU, "enquete_id": 77 }).to_string(),
                )
            }
            _ => return None,
        })
    }
}

struct Ambiente {
    http: ServidorHttpFalso,
    socket: Arc<SocketFalso>,
    nucleo: Nucleo,
    servidor: Arc<Mutex<Servidor>>,
    /// A próxima leitura vem atrasada.
    atrasar: Arc<AtomicBool>,
    sync: SyncManager,
}

async fn ambiente() -> Ambiente {
    let http = ServidorHttpFalso::subir().await;
    let servidor = Arc::new(Mutex::new(Servidor::default()));
    let atrasar = Arc::new(AtomicBool::new(false));
    http.despachar({
        let servidor = Arc::clone(&servidor);
        let atrasar = Arc::clone(&atrasar);
        move |r| {
            let resposta = servidor.lock().expect("servidor").responder(r);
            Some(match resposta {
                Some(resposta) if r.metodo == "GET" && atrasar.swap(false, Ordering::SeqCst) => {
                    resposta.com_atraso(ATRASO)
                }
                Some(resposta) => resposta,
                // O resto da ressincronização.
                None => RespostaFalsa::json(500, r#"{"error":"fora do teste"}"#),
            })
        }
    });
    let socket = SocketFalso::novo();
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            tempo_real: ConfigTempoReal::default(),
            abrir_socket: Some(Arc::clone(&socket) as Arc<dyn AbrirSocket>),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    nucleo
        .servidor()
        .salvar(ServerConfig::a_partir_de(&http.url("/")).expect("endereço"))
        .expect("salva");
    nucleo.definir_token(Some(Token::new("tok-da-sessao")));
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let sync = SyncManager::novo(
        tokio::runtime::Handle::current(),
        nucleo.api().clone(),
        nucleo.tempo_real().clone(),
        banco,
        Arc::new(Estado::new(Some(EU))),
        ConfigSincronizacao::default(),
    );
    Ambiente {
        http,
        socket,
        nucleo,
        servidor,
        atrasar,
        sync,
    }
}

impl Ambiente {
    fn leituras(&self, id: i64) -> usize {
        self.http
            .recebidas_em("GET", "/api/enquete")
            .iter()
            .filter(|r| r.parametro("id") == Some(id.to_string()))
            .count()
    }

    /// O último corpo que chegou à rota, como JSON.
    fn ultimo_corpo(&self, metodo: &str, caminho: &str) -> Value {
        let recebidas = self.http.recebidas_em(metodo, caminho);
        let ultima = recebidas.last().expect("a requisição chegou");
        serde_json::from_str(ultima.corpo_texto().expect("com corpo")).expect("JSON")
    }

    async fn ate_que(&self, o_que: &str, condicao: impl Fn(&Self) -> bool) {
        let inicio = Instant::now();
        while !condicao(self) {
            assert!(inicio.elapsed() < PRAZO, "não aconteceu: {o_que}");
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

    async fn conectar(&self) -> ConexaoFalsa {
        self.nucleo.tempo_real().conectar(Token::new("tok-da-sessao"));
        let mut conexao = self.socket.proxima().await;
        assert_eq!(conexao.texto().await, LOGIN);
        let mut estado = self.nucleo.tempo_real().assinar_estado();
        tokio::time::timeout(PRAZO, estado.wait_for(|e| *e == EstadoConexao::Conectado))
            .await
            .expect("conecta")
            .expect("o cliente existe");
        conexao
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn leituras_simultaneas_da_mesma_votacao_viram_uma_so() {
    let amb = ambiente().await;
    amb.servidor.lock().expect("servidor").votos.push((2, 8));
    let enquetes = amb.sync.enquetes();
    assert_eq!(enquetes.enquete(ENQUETE), None, "ainda não foi lida");

    amb.atrasar.store(true, Ordering::SeqCst);
    let (a, b) = tokio::join!(enquetes.carregar(ENQUETE), enquetes.carregar(ENQUETE));
    let (a, b) = (a.expect("a primeira"), b.expect("a segunda"));
    assert_eq!(a, b);
    assert_eq!(amb.leituras(ENQUETE), 1, "uma leitura só");
    assert_eq!(a.pergunta, "Onde vamos almoçar?");
    assert_eq!(a.opcoes[1].nomes_dos_votantes(), "Pessoa 8");
    assert_eq!(a.total_votantes, 1);
    assert_eq!(enquetes.enquete(ENQUETE), Some(a));

    // Abrir de novo usa a guardada; carregar relê.
    enquetes.abrir(ENQUETE).await.expect("abre");
    assert_eq!(amb.leituras(ENQUETE), 1);
    enquetes.carregar(ENQUETE).await.expect("relê");
    assert_eq!(amb.leituras(ENQUETE), 2);

    // A que não existe: o texto do servidor, e nada guardado.
    let erro = enquetes.carregar(99).await.expect_err("404");
    assert_eq!(erro.texto_do_servidor(), Some("Votação não encontrada!"));
    assert_eq!(enquetes.enquete(99), None);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn votar_substitui_a_guardada_e_o_ws_62_rele_so_a_que_foi_lida() {
    let amb = ambiente().await;
    amb.sync.iniciar();
    let conexao = amb.conectar().await;
    let enquetes = amb.sync.enquetes();

    // O 62 de uma votação que ninguém abriu não lê nada.
    conexao.enviar(&format!(r#"{{"tipo":62,"enquete_id":{OUTRA},"conversa_id":{GRUPO}}}"#));

    // Votar manda a lista inteira e guarda a resposta.
    let votada = enquetes.votar(ENQUETE, &[1]).await.expect("vota");
    assert_eq!(
        amb.ultimo_corpo("POST", "/api/enquete/votar"),
        json!({ "enquete_id": ENQUETE, "opcoes": [1] })
    );
    assert_eq!(votada.meus_votos, vec![1]);
    assert_eq!(enquetes.enquete(ENQUETE).expect("guardada").meus_votos, vec![1]);

    // Outra pessoa votou: o 62 relê a guardada.
    amb.servidor.lock().expect("servidor").votos.push((2, 8));
    conexao.enviar(&format!(
        r#"{{"tipo":62,"enquete_id":{ENQUETE},"conversa_id":{GRUPO}}}"#
    ));
    amb.ate_que("a releitura do 62", |a| {
        a.sync
            .enquetes()
            .enquete(ENQUETE)
            .is_some_and(|e| e.total_votantes == 2)
    })
    .await;
    assert_eq!(amb.leituras(OUTRA), 0, "a outra votação não foi lida");
    assert_eq!(enquetes.enquete(OUTRA), None);

    // Tirar o voto: a lista vazia.
    let sem_voto = enquetes.votar(ENQUETE, &[]).await.expect("tira");
    assert_eq!(
        amb.ultimo_corpo("POST", "/api/enquete/votar"),
        json!({ "enquete_id": ENQUETE, "opcoes": [] })
    );
    assert!(sem_voto.meus_votos.is_empty());

    // A recusa traz o texto do servidor e não muda a guardada.
    let antes = enquetes.enquete(ENQUETE);
    let erro = enquetes.votar(ENQUETE, &[1, 2]).await.expect_err("só uma");
    assert_eq!(erro.texto_do_servidor(), Some("Esta votação aceita uma opção só."));
    assert_eq!(enquetes.enquete(ENQUETE), antes);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn encerrar_e_mudar_a_data_final_guardam_a_resposta_e_o_null_tira_a_data() {
    let amb = ambiente().await;
    let enquetes = amb.sync.enquetes();

    let com_prazo = enquetes
        .alterar_prazo(ENQUETE, Some(datetime!(2026-10-09 21:00 UTC)))
        .await
        .expect("define");
    assert_eq!(
        amb.ultimo_corpo("PATCH", "/api/enquete"),
        json!({ "enquete_id": ENQUETE, "encerra_em": "2026-10-09T21:00:00Z" })
    );
    assert_eq!(com_prazo.encerra_em, Some(datetime!(2026-10-09 21:00 UTC)));

    let sem_prazo = enquetes.alterar_prazo(ENQUETE, None).await.expect("tira");
    assert_eq!(
        amb.ultimo_corpo("PATCH", "/api/enquete"),
        json!({ "enquete_id": ENQUETE, "encerra_em": null })
    );
    assert_eq!(sem_prazo.encerra_em, None);

    let encerrada = enquetes.encerrar(ENQUETE).await.expect("encerra");
    assert_eq!(
        amb.ultimo_corpo("POST", "/api/enquete/encerrar"),
        json!({ "enquete_id": ENQUETE })
    );
    assert!(encerrada.encerrada && !encerrada.pode_encerrar);
    assert!(enquetes.enquete(ENQUETE).expect("guardada").encerrada);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn criar_manda_as_opcoes_preenchidas_e_a_recusa_traz_o_texto_do_servidor() {
    let amb = ambiente().await;
    let enquetes = amb.sync.enquetes();
    let opcoes: Vec<String> = [" Centro ", "", "Shopping", "   "]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();

    let id = enquetes
        .criar(GRUPO, "  Onde vamos almoçar? ", &opcoes, true, None)
        .await
        .expect("cria");
    assert_eq!(id, 77);
    assert_eq!(
        amb.ultimo_corpo("PUT", "/api/enquete"),
        json!({ "conversa_id": GRUPO, "pergunta": "Onde vamos almoçar?", "opcoes": ["Centro", "Shopping"], "multipla": true })
    );

    // Com a data final, em ISO.
    enquetes
        .criar(GRUPO, "Quando?", &opcoes, false, Some(datetime!(2026-10-09 21:00 UTC)))
        .await
        .expect("cria com a data");
    assert_eq!(
        amb.ultimo_corpo("PUT", "/api/enquete")["encerra_em"],
        json!("2026-10-09T21:00:00Z")
    );

    let erro = enquetes
        .criar(DIRETA, "Onde?", &opcoes, false, None)
        .await
        .expect_err("só grupo");
    assert_eq!(erro.texto_do_servidor(), Some("Votação só pode ser criada em grupos."));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_fim_da_sessao_esquece_as_votacoes_e_a_resposta_atrasada_nao_volta() {
    let amb = ambiente().await;
    let enquetes = amb.sync.enquetes();
    enquetes.carregar(ENQUETE).await.expect("lê");
    amb.sync.limpar();
    assert_eq!(enquetes.enquete(ENQUETE), None, "esquecida");

    // A leitura pedida antes do fim chega depois dele: não entra.
    amb.atrasar.store(true, Ordering::SeqCst);
    let leitura = enquetes.carregar(ENQUETE);
    let fim = async {
        tokio::time::sleep(ATRASO / 5).await;
        amb.sync.limpar();
    };
    let (resultado, ()) = tokio::join!(leitura, fim);
    assert!(resultado.is_ok(), "a resposta chegou");
    assert_eq!(enquetes.enquete(ENQUETE), None, "não voltou depois do fim");
}
