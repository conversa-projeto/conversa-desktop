//! Quem digita e quem grava (TODO 3.17, FC-312, ENV-15, ENV-16; ≈ W `stores/chat.ts`
//! `tratarDigitando`/`enviarDigitando`, K `PresencaRepositorio.marcar` e `ChatViewModel.aoDigitar`;
//! doc 01 §15.3):
//! - a expiração com o relógio do tokio parado: cada aviso vale 4 s, o seguinte da mesma pessoa
//!   recomeça (o bot avisa a cada 3 s), e cada pessoa, conversa e tipo expira por si; o meu não
//!   conta; a mensagem nova e o fim da sessão limpam, e a expiração velha não apaga o aviso novo;
//! - os WS 4 e 5 pelo socket falso chegam à presença;
//! - o `POST /conversa/digitando` com `{ "id": conversa }`, no servidor HTTP falso.
//!
//! O limite de um aviso a cada 2,5 s tem os testes dele no `src/digitando.rs`.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use conversa_banco::Banco;
use conversa_dados::{
    AvisoDeDigitando, ConfigDoNucleo, ConfigSincronizacao, Estado, Nucleo, PorConversa, PresencaRepositorio,
    SyncManager,
};
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, EstadoConexao};
use conversa_rede::{ServerConfig, Token};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso};
use tokio::runtime::Handle;

const EU: i64 = 7;
const EXPIRACAO: Duration = Duration::from_secs(4);
const PRAZO: Duration = Duration::from_secs(5);
const LOGIN: &str = r#"{"tipo":1,"token":"tok-da-sessao"}"#;

/// A presença sozinha, com a expiração padrão da sincronização (os 4 s do web), sobre o runtime
/// do teste.
fn presenca() -> PresencaRepositorio {
    let expiracao = ConfigSincronizacao::default().expiracao_da_atividade;
    assert_eq!(expiracao, EXPIRACAO, "o aviso vale 4 s, como no web");
    let nucleo = Nucleo::montar(Handle::current(), ConfigDoNucleo::default()).expect("núcleo");
    PresencaRepositorio::new(
        Handle::current(),
        nucleo.api().clone(),
        Arc::new(Estado::new(Some(EU))),
        expiracao,
    )
}

/// Conversa → quem, para comparar.
fn mapa(itens: &[(i64, &[i64])]) -> PorConversa {
    itens
        .iter()
        .map(|(conversa, quem)| (*conversa, quem.iter().copied().collect::<HashSet<i64>>()))
        .collect::<HashMap<_, _>>()
}

/// Espera até `ms` milissegundos depois de `inicio` (o relógio parado anda sozinho até lá).
async fn ate(inicio: tokio::time::Instant, ms: u64) {
    tokio::time::sleep_until(inicio + Duration::from_millis(ms)).await;
    // As expirações que venceram no mesmo instante andam antes de conferir.
    for _ in 0..10 {
        tokio::task::yield_now().await;
    }
}

#[tokio::test(start_paused = true)]
async fn cada_aviso_vale_quatro_segundos_e_o_seguinte_recomeca() {
    let inicio = tokio::time::Instant::now();
    let p = presenca();
    p.marcar(false, 42, 8);
    assert_eq!(p.digitando().atual(), mapa(&[(42, &[8])]));
    ate(inicio, 3999).await;
    assert_eq!(p.digitando().atual(), mapa(&[(42, &[8])]), "ainda dentro dos 4 s");
    ate(inicio, 4001).await;
    assert_eq!(p.digitando().atual(), mapa(&[]), "a conversa sai junto com o último");

    // O bot avisa na hora e a cada 3 s enquanto pensa: fica à mostra o tempo todo.
    for passo in 0..4 {
        ate(inicio, 10_000 + passo * 3000).await;
        p.marcar(false, 42, 99);
    }
    ate(inicio, 22_999).await;
    assert_eq!(
        p.digitando().atual(),
        mapa(&[(42, &[99])]),
        "4 s depois do último aviso"
    );
    ate(inicio, 23_001).await;
    assert_eq!(p.digitando().atual(), mapa(&[]));
}

#[tokio::test(start_paused = true)]
async fn cada_pessoa_conversa_e_tipo_expira_por_si_e_o_meu_nao_conta() {
    let inicio = tokio::time::Instant::now();
    let p = presenca();
    p.marcar(false, 42, 8);
    // O meu (de outro aparelho) não conta, nem digitando nem gravando.
    p.marcar(false, 42, EU);
    p.marcar(true, 44, EU);
    ate(inicio, 1000).await;
    p.marcar(true, 42, 8);
    ate(inicio, 2000).await;
    p.marcar(false, 42, 9);
    ate(inicio, 3000).await;
    p.marcar(false, 44, 8);
    assert_eq!(p.digitando().atual(), mapa(&[(42, &[8, 9]), (44, &[8])]));
    assert_eq!(p.gravando().atual(), mapa(&[(42, &[8])]));

    ate(inicio, 4001).await;
    assert_eq!(p.digitando().atual(), mapa(&[(42, &[9]), (44, &[8])]));
    assert_eq!(
        p.gravando().atual(),
        mapa(&[(42, &[8])]),
        "a gravação tem a expiração dela"
    );
    ate(inicio, 5001).await;
    assert_eq!(p.gravando().atual(), mapa(&[]));
    ate(inicio, 6001).await;
    assert_eq!(p.digitando().atual(), mapa(&[(44, &[8])]));
    ate(inicio, 7001).await;
    assert_eq!(p.digitando().atual(), mapa(&[]));
}

#[tokio::test(start_paused = true)]
async fn a_mensagem_nova_limpa_a_conversa_e_a_expiracao_velha_nao_apaga_o_aviso_novo() {
    let inicio = tokio::time::Instant::now();
    let p = presenca();
    p.marcar(false, 42, 8);
    p.marcar(true, 42, 9);
    p.marcar(false, 44, 8);
    ate(inicio, 1000).await;
    // Chegou mensagem na 42: quem digitava e quem gravava nela terminou; a 44 fica.
    p.limpar_digitando(42);
    assert_eq!(p.digitando().atual(), mapa(&[(44, &[8])]));
    assert_eq!(p.gravando().atual(), mapa(&[]));
    ate(inicio, 2000).await;
    p.marcar(false, 42, 8);
    // Aos 4 s venceria o aviso de antes da mensagem: o de depois continua.
    ate(inicio, 4001).await;
    assert_eq!(p.digitando().atual(), mapa(&[(42, &[8])]));
    ate(inicio, 6001).await;
    assert_eq!(p.digitando().atual(), mapa(&[]));
}

#[tokio::test(start_paused = true)]
async fn o_fim_da_sessao_limpa_e_a_expiracao_de_antes_nao_apaga_o_de_depois() {
    let inicio = tokio::time::Instant::now();
    let p = presenca();
    p.marcar(false, 42, 8);
    p.marcar(true, 44, 9);
    ate(inicio, 1000).await;
    p.limpar();
    assert_eq!(p.digitando().atual(), mapa(&[]));
    assert_eq!(p.gravando().atual(), mapa(&[]));
    ate(inicio, 2000).await;
    p.marcar(false, 42, 8);
    ate(inicio, 4001).await;
    assert_eq!(p.digitando().atual(), mapa(&[(42, &[8])]));
    ate(inicio, 6001).await;
    assert_eq!(p.digitando().atual(), mapa(&[]));
}

#[tokio::test(start_paused = true)]
async fn o_aviso_repetido_nao_avisa_a_tela_de_novo() {
    let p = presenca();
    let mut tela = p.digitando().assinar();
    tela.borrow_and_update();
    p.marcar(false, 42, 8);
    assert!(tela.has_changed().expect("a presença existe"));
    tela.borrow_and_update();
    // O bot de novo (a cada 3 s): a expiração recomeça, e a tela não tem o que mudar.
    p.marcar(false, 42, 8);
    assert!(!tela.has_changed().expect("a presença existe"));
    // O meu não chega nem a mudar o mapa.
    p.marcar(false, 42, EU);
    assert!(!tela.has_changed().expect("a presença existe"));
}

/// O núcleo e o `SyncManager` com o socket falso e o servidor HTTP falso, que aceita o
/// `POST /conversa/digitando` e devolve 500 no resto (a ressincronização não importa aqui).
struct Ambiente {
    http: ServidorHttpFalso,
    socket: Arc<SocketFalso>,
    nucleo: Nucleo,
    sync: SyncManager,
}

async fn ambiente() -> Ambiente {
    let http = ServidorHttpFalso::subir().await;
    http.despachar(|r| {
        Some(match (r.metodo.as_str(), r.caminho()) {
            ("POST", "/api/conversa/digitando") => RespostaFalsa::json(200, "{}"),
            _ => RespostaFalsa::json(500, r#"{"error":"fora do teste"}"#),
        })
    });
    let socket = SocketFalso::novo();
    let nucleo = Nucleo::montar(
        Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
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
    let sync = SyncManager::novo(
        Handle::current(),
        nucleo.api().clone(),
        nucleo.tempo_real().clone(),
        Arc::new(Banco::em_memoria().expect("banco")),
        Arc::new(Estado::new(Some(EU))),
        ConfigSincronizacao::default(),
    );
    Ambiente {
        http,
        socket,
        nucleo,
        sync,
    }
}

async fn ate_que(o_que: &str, condicao: impl Fn() -> bool) {
    let inicio = Instant::now();
    while !condicao() {
        assert!(inicio.elapsed() < PRAZO, "não aconteceu: {o_que}");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn os_ws_4_e_5_chegam_a_presenca_e_o_meu_nao() {
    let amb = ambiente().await;
    amb.sync.iniciar();
    amb.nucleo.tempo_real().conectar(Token::new("tok-da-sessao"));
    let mut conexao = amb.socket.proxima().await;
    assert_eq!(conexao.texto().await, LOGIN);
    let mut estado = amb.nucleo.tempo_real().assinar_estado();
    tokio::time::timeout(PRAZO, estado.wait_for(|e| *e == EstadoConexao::Conectado))
        .await
        .expect("conecta")
        .expect("o cliente existe");
    let presenca = amb.sync.presenca();

    // O meu chega primeiro e não conta; o do Bruno, sim (ele chega depois do meu: se o meu
    // contasse, já estaria no mapa).
    conexao.enviar(r#"{"tipo":4,"conversa_id":42,"usuario_id":7}"#);
    conexao.enviar(r#"{"tipo":4,"conversa_id":42,"usuario_id":8}"#);
    ate_que("o 4 do Bruno", || !presenca.digitando().atual().is_empty()).await;
    assert_eq!(presenca.digitando().atual(), mapa(&[(42, &[8])]));
    conexao.enviar(r#"{"tipo":5,"conversa_id":44,"usuario_id":7}"#);
    conexao.enviar(r#"{"tipo":5,"conversa_id":44,"usuario_id":9}"#);
    ate_que("o 5 de outra pessoa", || !presenca.gravando().atual().is_empty()).await;
    assert_eq!(presenca.gravando().atual(), mapa(&[(44, &[9])]));
    assert_eq!(
        presenca.digitando().atual(),
        mapa(&[(42, &[8])]),
        "o 5 não mexe no digitando"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_aviso_de_digitando_vai_no_post_com_o_id_da_conversa() {
    let amb = ambiente().await;
    let avisos = AvisoDeDigitando::da_conversa(Handle::current(), amb.nucleo.api().clone(), 42);
    avisos.avisar();
    avisos.avisar();
    ate_que("o POST", || {
        !amb.http.recebidas_em("POST", "/api/conversa/digitando").is_empty()
    })
    .await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    let pedidos = amb.http.recebidas_em("POST", "/api/conversa/digitando");
    assert_eq!(pedidos.len(), 1, "o segundo espera a janela de 2,5 s");
    assert_eq!(pedidos[0].corpo_texto(), Some(r#"{"id":42}"#));
    assert_eq!(pedidos[0].cabecalho("authorization"), Some("Bearer tok-da-sessao"));
    // O pendente sai quando a janela fecha.
    ate_que("o segundo POST", || {
        amb.http.recebidas_em("POST", "/api/conversa/digitando").len() == 2
    })
    .await;
}
