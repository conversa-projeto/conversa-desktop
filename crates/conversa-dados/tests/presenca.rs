//! A presença dos contatos (TODO 2.15, FC-213, PRE-01; ≈ K `PresencaRepositorioTest.kt`, o
//! primeiro teste, e o `onclose` do web `769bd7d`): o `SyncManager` com o socket falso e o servidor
//! HTTP falso, que só responde o `GET /contatos/presenca` (o resto da ressincronização volta 500).
//!
//! O que vem nos outros testes do Kotlin fica com a parte dele: a minha presença pelo WS 63 (2.16),
//! quem está na conversa (2.21) e o digitando (3.17).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, ConfigSincronizacao, Estado, Nucleo, SyncManager};
use conversa_modelo::presenca::{EstadoPresenca, PresencaContato};
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, ConfigTempoReal, EstadoConexao};
use conversa_rede::{ServerConfig, Token};
use conversa_testes::{ConexaoFalsa, RespostaFalsa, ServidorHttpFalso, SocketFalso};
use time::macros::datetime;

const EU: i64 = 7;
const PRAZO: Duration = Duration::from_secs(5);
const LOGIN: &str = r#"{"tipo":1,"token":"tok-da-sessao"}"#;

struct Ambiente {
    http: ServidorHttpFalso,
    socket: Arc<SocketFalso>,
    nucleo: Nucleo,
    /// O corpo do `GET /contatos/presenca`.
    lista: Arc<Mutex<String>>,
    sync: SyncManager,
}

async fn ambiente() -> Ambiente {
    let http = ServidorHttpFalso::subir().await;
    let lista = Arc::new(Mutex::new("[]".to_string()));
    http.despachar({
        let lista = Arc::clone(&lista);
        move |r| {
            Some(match r.caminho() {
                "/api/contatos/presenca" => RespostaFalsa::json(200, &lista.lock().expect("lista")),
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
                // A volta depois da queda demora um pouco: dá tempo de ver o socket fora.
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
    let sync = SyncManager::novo(
        tokio::runtime::Handle::current(),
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
        lista,
        sync,
    }
}

impl Ambiente {
    fn presencas(&self) -> HashMap<i64, PresencaContato> {
        self.sync.presenca().presencas().atual()
    }

    async fn ate_que(&self, o_que: &str, condicao: impl Fn(&HashMap<i64, PresencaContato>) -> bool) {
        let inicio = Instant::now();
        while !condicao(&self.presencas()) {
            assert!(
                inicio.elapsed() < PRAZO,
                "não aconteceu: {o_que} ({:?})",
                self.presencas()
            );
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

    fn pedidos_da_lista(&self) -> usize {
        self.http.recebidas_em("GET", "/api/contatos/presenca").len()
    }

    /// Conecta o socket falso, espera o `Conectado` e a lista da ressincronização chegar.
    async fn conectar(&self) -> ConexaoFalsa {
        let antes = self.pedidos_da_lista();
        self.nucleo.tempo_real().conectar(Token::new("tok-da-sessao"));
        let mut conexao = self.socket.proxima().await;
        assert_eq!(conexao.texto().await, LOGIN);
        let mut estado = self.nucleo.tempo_real().assinar_estado();
        tokio::time::timeout(PRAZO, estado.wait_for(|e| *e == EstadoConexao::Conectado))
            .await
            .expect("conecta")
            .expect("o cliente existe");
        let inicio = Instant::now();
        while self.pedidos_da_lista() <= antes {
            assert!(inicio.elapsed() < PRAZO, "a ressincronização não pediu a presença");
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        conexao
    }
}

fn contato(estado: EstadoPresenca, visto_em: Option<time::OffsetDateTime>) -> PresencaContato {
    PresencaContato { estado, visto_em }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn estado_e_visto_por_ultimo_vem_da_api_e_mudam_com_o_60_sem_perder_o_meu() {
    let amb = ambiente().await;
    *amb.lista.lock().expect("lista") = r#"[{"usuario_id":8,"estado":"ativo"},
        {"usuario_id":9,"estado":"offline","visto_em":"2026-10-15T10:00:00.000Z"},
        {"usuario_id":10,"estado":"ausente"}]"#
        .to_string();
    let visto = datetime!(2026-10-15 10:00 UTC);
    amb.sync.iniciar();
    let conexao = amb.conectar().await;
    amb.ate_que("a lista da conexão", |p| p.contains_key(&8)).await;

    // O meu estado chega pelo 60 logo depois do login, às vezes antes da lista.
    conexao.enviar(r#"{"tipo":60,"usuario_id":7,"online":true,"estado":"ativo"}"#);
    amb.ate_que("o meu 60", |p| p.contains_key(&EU)).await;
    assert!(amb.sync.presenca().recarregar_online().await);
    assert_eq!(
        amb.presencas(),
        HashMap::from([
            (8, contato(EstadoPresenca::Ativo, None)),
            (9, contato(EstadoPresenca::Offline, Some(visto))),
            (10, contato(EstadoPresenca::Ausente, None)),
            (EU, contato(EstadoPresenca::Ativo, None)),
        ]),
        "a lista não traz o meu: fica o do 60"
    );

    // O 9 fica ativo (sem o visto_em: guarda o anterior); o 8 sai (vem o visto novo).
    conexao.enviar(r#"{"tipo":60,"usuario_id":9,"online":true,"estado":"ativo"}"#);
    conexao.enviar(
        r#"{"tipo":60,"usuario_id":8,"online":false,"estado":"offline","visto_em":"2026-10-15T11:30:00.000Z"}"#,
    );
    // Servidor antigo, sem o estado: o online vira ativo, e o offline, offline.
    conexao.enviar(r#"{"tipo":60,"usuario_id":11,"online":true}"#);
    conexao.enviar(r#"{"tipo":60,"usuario_id":12,"online":false}"#);
    // O visto_em que não é data não apaga o que se sabia; o estado novo vale.
    conexao.enviar(r#"{"tipo":60,"usuario_id":9,"online":true,"estado":"ausente","visto_em":"ontem"}"#);
    amb.ate_que("os 60", |p| {
        p.get(&9).is_some_and(|c| c.estado == EstadoPresenca::Ausente) && p.contains_key(&12)
    })
    .await;
    let presencas = amb.presencas();
    assert_eq!(presencas[&9], contato(EstadoPresenca::Ausente, Some(visto)));
    assert_eq!(
        presencas[&8],
        contato(EstadoPresenca::Offline, Some(datetime!(2026-10-15 11:30 UTC)))
    );
    assert_eq!(presencas[&11].estado, EstadoPresenca::Ativo);
    assert_eq!(presencas[&12].estado, EstadoPresenca::Offline);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sem_o_socket_o_meu_estado_some_e_os_outros_ficam() {
    let amb = ambiente().await;
    *amb.lista.lock().expect("lista") = r#"[{"usuario_id":8,"estado":"ativo"}]"#.to_string();
    amb.sync.iniciar();
    let conexao = amb.conectar().await;
    conexao.enviar(r#"{"tipo":60,"usuario_id":7,"online":true,"estado":"ausente"}"#);
    amb.ate_que("o meu 60", |p| p.contains_key(&EU) && p.contains_key(&8))
        .await;

    // Como o `onclose` do web: sem conexão, o meu estado fica desconhecido (a barra mostra
    // offline). O dos outros fica até a próxima lista.
    conexao.cair();
    amb.ate_que("o meu estado sumir", |p| !p.contains_key(&EU)).await;
    assert_eq!(amb.presencas()[&8].estado, EstadoPresenca::Ativo);

    // Reconectou sozinho: o 60 do novo login traz o meu de volta.
    let mut conexao = amb.socket.proxima().await;
    assert_eq!(conexao.texto().await, LOGIN);
    let mut estado = amb.nucleo.tempo_real().assinar_estado();
    tokio::time::timeout(PRAZO, estado.wait_for(|e| *e == EstadoConexao::Conectado))
        .await
        .expect("reconecta")
        .expect("o cliente existe");
    conexao.enviar(r#"{"tipo":60,"usuario_id":7,"online":true,"estado":"ativo"}"#);
    amb.ate_que("o meu 60 de novo", |p| p.contains_key(&EU)).await;
    assert_eq!(amb.presencas()[&EU].estado, EstadoPresenca::Ativo);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_fim_da_sessao_apaga_a_presenca() {
    let amb = ambiente().await;
    *amb.lista.lock().expect("lista") = r#"[{"usuario_id":8,"estado":"ativo"}]"#.to_string();
    amb.sync.iniciar();
    let conexao = amb.conectar().await;
    // A lista da conexão antes do 60: chegando depois, ela troca a dos outros (o 9 sumiria).
    amb.ate_que("a lista da conexão", |p| p.contains_key(&8)).await;
    conexao.enviar(r#"{"tipo":60,"usuario_id":9,"online":true,"estado":"ausente"}"#);
    amb.ate_que("o 60", |p| p.contains_key(&9) && p.contains_key(&8)).await;

    amb.sync.limpar();
    assert!(amb.presencas().is_empty());
}
