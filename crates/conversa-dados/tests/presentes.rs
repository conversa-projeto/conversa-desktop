//! Quem está com a conversa aberta (TODO 2.21, FC-216, PRE-03; ≈ K `PresencaRepositorio`
//! `presentes`, W `presentesPorConversa`): o `SyncManager` com o socket falso e o servidor HTTP
//! falso.
//!
//! - o começo vem do `GET /conversa/presentes?conversa=`, e cada WS 63 muda quem está; o meu (de
//!   outro aparelho) não conta;
//! - a reconexão pede de novo as conversas pedidas, e tira as que só o 63 trouxe;
//! - a falha deixa o que havia; a resposta de uma sessão que acabou no meio não fica; o fim da
//!   sessão apaga tudo, e a reconexão seguinte não pede mais nada.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, ConfigSincronizacao, Estado, Nucleo, PorConversa, SyncManager};
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, ConfigTempoReal, EstadoConexao};
use conversa_rede::{ServerConfig, Token};
use conversa_testes::{ConexaoFalsa, RespostaFalsa, ServidorHttpFalso, SocketFalso};

const EU: i64 = 7;
const PRAZO: Duration = Duration::from_secs(5);
/// Quanto esperar para ter certeza de que algo **não** aconteceu.
const NADA_ACONTECE: Duration = Duration::from_millis(300);
const LOGIN: &str = r#"{"tipo":1,"token":"tok-da-sessao"}"#;
const ROTA: &str = "/api/conversa/presentes";
const GRUPO: i64 = 44;

/// O que o servidor responde a cada conversa: o status, o corpo e a demora do corpo.
type Respostas = Arc<Mutex<HashMap<i64, (u16, String, Option<Duration>)>>>;

struct Ambiente {
    http: ServidorHttpFalso,
    socket: Arc<SocketFalso>,
    nucleo: Nucleo,
    respostas: Respostas,
    usuario: Arc<Estado<Option<i64>>>,
    sync: SyncManager,
}

async fn ambiente() -> Ambiente {
    let http = ServidorHttpFalso::subir().await;
    let respostas: Respostas = Arc::default();
    http.despachar({
        let respostas = Arc::clone(&respostas);
        move |r| {
            Some(match r.caminho() {
                "/api/contatos/presenca" => RespostaFalsa::json(200, "[]"),
                ROTA => {
                    let conversa: i64 = r.parametro("conversa")?.parse().ok()?;
                    let (status, corpo, atraso) = respostas
                        .lock()
                        .expect("as respostas")
                        .get(&conversa)
                        .cloned()
                        .unwrap_or((200, "[]".into(), None));
                    let resposta = RespostaFalsa::json(status, &corpo);
                    match atraso {
                        Some(atraso) => resposta.com_atraso(atraso),
                        None => resposta,
                    }
                }
                _ => RespostaFalsa::json(500, r#"{"error":"fora do teste"}"#),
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
            tempo_real: ConfigTempoReal {
                espera: |_| Duration::from_millis(300),
                ..ConfigTempoReal::default()
            },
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
    let usuario = Arc::new(Estado::new(Some(EU)));
    let sync = SyncManager::novo(
        tokio::runtime::Handle::current(),
        nucleo.api().clone(),
        nucleo.tempo_real().clone(),
        Arc::new(Banco::em_memoria().expect("banco")),
        Arc::clone(&usuario),
        ConfigSincronizacao::default(),
    );
    Ambiente {
        http,
        socket,
        nucleo,
        respostas,
        usuario,
        sync,
    }
}

impl Ambiente {
    fn responder(&self, conversa: i64, status: u16, corpo: &str, atraso: Option<Duration>) {
        self.respostas
            .lock()
            .expect("as respostas")
            .insert(conversa, (status, corpo.into(), atraso));
    }

    fn presentes(&self) -> PorConversa {
        self.sync.presenca().presentes().atual()
    }

    fn em(&self, conversa: i64) -> Option<HashSet<i64>> {
        self.presentes().get(&conversa).cloned()
    }

    async fn ate_que(&self, o_que: &str, condicao: impl Fn(&PorConversa) -> bool) {
        let inicio = Instant::now();
        while !condicao(&self.presentes()) {
            assert!(
                inicio.elapsed() < PRAZO,
                "não aconteceu: {o_que} ({:?})",
                self.presentes()
            );
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

    /// As conversas de cada `GET /conversa/presentes`, na ordem.
    fn pedidas(&self) -> Vec<String> {
        self.http
            .recebidas_em("GET", ROTA)
            .iter()
            .map(|r| r.parametro("conversa").unwrap_or_default())
            .collect()
    }

    fn pedidos_da_lista(&self) -> usize {
        self.http.recebidas_em("GET", "/api/contatos/presenca").len()
    }

    /// Espera a conexão (a primeira ou a da volta) entrar e a ressincronização dela começar.
    async fn conectada(&self, antes: usize) -> ConexaoFalsa {
        let mut conexao = tokio::time::timeout(PRAZO, self.socket.proxima())
            .await
            .expect("o socket abre");
        assert_eq!(conexao.texto().await, LOGIN);
        let mut estado = self.nucleo.tempo_real().assinar_estado();
        tokio::time::timeout(PRAZO, estado.wait_for(|e| *e == EstadoConexao::Conectado))
            .await
            .expect("conecta")
            .expect("o cliente existe");
        let inicio = Instant::now();
        while self.pedidos_da_lista() <= antes {
            assert!(inicio.elapsed() < PRAZO, "a ressincronização não começou");
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        conexao
    }

    async fn conectar(&self) -> ConexaoFalsa {
        let antes = self.pedidos_da_lista();
        self.nucleo.tempo_real().conectar(Token::new("tok-da-sessao"));
        self.conectada(antes).await
    }

    /// O socket cai e volta sozinho; a ressincronização da volta terminou.
    async fn cair_e_voltar(&self, conexao: &ConexaoFalsa) -> ConexaoFalsa {
        let antes = self.pedidos_da_lista();
        conexao.cair();
        let nova = self.conectada(antes).await;
        // A ressincronização roda os pedidos juntos: dá tempo de os presentes chegarem.
        tokio::time::sleep(NADA_ACONTECE).await;
        nova
    }
}

fn ids(lista: &[i64]) -> HashSet<i64> {
    lista.iter().copied().collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_comeco_vem_da_api_e_cada_63_muda_sem_contar_o_meu() {
    let amb = ambiente().await;
    amb.sync.iniciar();
    let conexao = amb.conectar().await;

    // O Bruno, a Conceição (o id em texto, como o servidor já mandou) e eu, de outro aparelho.
    amb.responder(GRUPO, 200, r#"[8, "9", 7]"#, None);
    assert!(amb.sync.presenca().carregar_presentes(GRUPO).await);
    assert_eq!(amb.em(GRUPO), Some(ids(&[8, 9])), "o meu não conta");
    assert_eq!(amb.pedidas(), ["44"]);

    // O Bruno deixou, e a Carla abriu.
    conexao.enviar(&format!(
        r#"{{"tipo":63,"conversa_id":{GRUPO},"usuario_id":8,"aberta":false}}"#
    ));
    conexao.enviar(&format!(
        r#"{{"tipo":63,"conversa_id":{GRUPO},"usuario_id":10,"aberta":true}}"#
    ));
    amb.ate_que("os dois 63", |p| p.get(&GRUPO) == Some(&ids(&[9, 10])))
        .await;

    // O meu 63 (de outro aparelho) não entra; o de outra conversa entra nela (como o web).
    conexao.enviar(&format!(
        r#"{{"tipo":63,"conversa_id":{GRUPO},"usuario_id":7,"aberta":true}}"#
    ));
    conexao.enviar(r#"{"tipo":63,"conversa_id":50,"usuario_id":8,"aberta":true}"#);
    amb.ate_que("o 63 da outra conversa", |p| p.contains_key(&50)).await;
    assert_eq!(amb.em(GRUPO), Some(ids(&[9, 10])), "o meu 63 não entra");
    assert_eq!(amb.em(50), Some(ids(&[8])));
    assert_eq!(amb.pedidas(), ["44"], "o 63 não pede nada");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_reconexao_pede_de_novo_as_pedidas_e_tira_as_que_so_o_63_trouxe() {
    let amb = ambiente().await;
    amb.sync.iniciar();
    let conexao = amb.conectar().await;
    amb.responder(GRUPO, 200, "[8]", None);
    assert!(amb.sync.presenca().carregar_presentes(GRUPO).await);
    conexao.enviar(r#"{"tipo":63,"conversa_id":50,"usuario_id":8,"aberta":true}"#);
    amb.ate_que("o 63 da outra conversa", |p| p.contains_key(&50)).await;

    // Com o socket fora, o Bruno saiu e a Conceição entrou: o 63 deles não chegou.
    amb.responder(GRUPO, 200, "[9]", None);
    let _conexao = amb.cair_e_voltar(&conexao).await;
    amb.ate_que("o grupo de novo", |p| p.get(&GRUPO) == Some(&ids(&[9])))
        .await;
    assert_eq!(amb.em(50), None, "o começo dela nunca veio: sai");
    assert_eq!(amb.pedidas(), ["44", "44"], "só a pedida");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_falha_deixa_o_que_havia_e_o_fim_da_sessao_apaga() {
    let amb = ambiente().await;
    amb.sync.iniciar();
    let conexao = amb.conectar().await;
    amb.responder(GRUPO, 200, "[8]", None);
    assert!(amb.sync.presenca().carregar_presentes(GRUPO).await);

    // O servidor fora: fica quem estava.
    amb.responder(GRUPO, 500, r#"{"error":"fora do ar"}"#, None);
    assert!(!amb.sync.presenca().carregar_presentes(GRUPO).await);
    assert_eq!(amb.em(GRUPO), Some(ids(&[8])));

    // O fim da sessão apaga, e a reconexão seguinte não pede mais o grupo.
    amb.sync.limpar();
    assert!(amb.presentes().is_empty());
    let pedidas = amb.pedidas().len();
    let _conexao = amb.cair_e_voltar(&conexao).await;
    assert_eq!(amb.pedidas().len(), pedidas, "nada a pedir de novo");
    assert!(amb.presentes().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_resposta_de_uma_sessao_que_acabou_no_meio_nao_fica() {
    let amb = ambiente().await;
    amb.responder(GRUPO, 200, "[8]", Some(Duration::from_millis(300)));
    let presenca = amb.sync.presenca().clone();
    let leitura = tokio::spawn(async move { presenca.carregar_presentes(GRUPO).await });
    let inicio = Instant::now();
    while amb.pedidas().is_empty() {
        assert!(inicio.elapsed() < PRAZO, "o pedido não saiu");
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    // Saí e outra conta entrou antes de a resposta chegar.
    amb.sync.limpar();
    amb.usuario.definir(Some(8));
    assert!(!leitura.await.expect("a leitura"), "a resposta da conta anterior");
    assert!(amb.presentes().is_empty());
}
