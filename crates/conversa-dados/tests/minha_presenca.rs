//! A minha presença pelo WS 63 (TODO 2.16, FC-215, PRE-02, DSK-34; ≈ K `PresencaRepositorioTest.kt`,
//! "a minha presença vai depois do login, só quando muda, e de novo a cada login" e "parado 30 s
//! na frente vai como ausente"), com o socket falso e o servidor falso da ressincronização:
//! - a regra do login: nada antes do meu 60 na conexão (o servidor descarta o 63 que chega antes
//!   de ele terminar o login), a mesma presença não vai de novo, e a conexão nova manda de novo,
//!   depois do 60 dela;
//! - pelo núcleo, as entradas de verdade: a janela (`definir_janela_visivel`), a conversa aberta,
//!   o bloqueio pelos eventos do sistema e o tempo parado pela fonte da entrada.
//!
//! O laço do tempo parado com o relógio controlado está nos testes do `crate::uso`.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, ConfigDoUso, ConfigSincronizacao, Estado, Nucleo, SyncManager, UsoDoApp};
use conversa_modelo::Segredo;
use conversa_modelo::sessao::Sessao;
use conversa_modelo::sistema::EventoDoSistema;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, ConfigTempoReal, EstadoConexao};
use conversa_rede::{ServerConfig, Token};
use conversa_testes::{ConexaoFalsa, RespostaFalsa, ServidorHttpFalso, SistemaFalso, SocketFalso, sincronizacao_vazia};
use serde_json::{Value, json};

const EU: i64 = 7;
const PRAZO: Duration = Duration::from_secs(5);
/// Quanto esperar para ter certeza de que algo **não** foi mandado.
const NADA_ACONTECE: Duration = Duration::from_millis(400);
const LOGIN: &str = r#"{"tipo":1,"token":"tok-da-sessao"}"#;
const MEU_60: &str = r#"{"tipo":60,"usuario_id":7,"online":true,"estado":"ativo"}"#;

/// Parado depois de 1 s sem entrada, e lido de novo a cada 50 ms: o teste não espera 30 s. O
/// "longe" da regra D14 (2.17) fica bem depois do que o teste espera.
fn uso_rapido() -> ConfigDoUso {
    ConfigDoUso {
        parado_depois: Duration::from_secs(1),
        longe_depois: Duration::from_secs(60),
        conferir_parado_a_cada: Duration::from_millis(50),
    }
}

async fn servidor_http() -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    http.despachar(|r| {
        sincronizacao_vazia(r).or_else(|| Some(RespostaFalsa::json(500, r#"{"error":"fora do teste"}"#)))
    });
    http
}

fn config_do_nucleo(socket: &Arc<SocketFalso>) -> ConfigDoNucleo {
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
        abrir_socket: Some(Arc::clone(socket) as Arc<dyn AbrirSocket>),
        uso: uso_rapido(),
        ..ConfigDoNucleo::default()
    }
}

fn salvar_o_servidor(nucleo: &Nucleo, http: &ServidorHttpFalso) {
    nucleo
        .servidor()
        .salvar(ServerConfig::a_partir_de(&http.url("/")).expect("endereço"))
        .expect("salva");
}

async fn conectado(nucleo: &Nucleo) {
    let mut estado = nucleo.tempo_real().assinar_estado();
    tokio::time::timeout(PRAZO, estado.wait_for(|e| *e == EstadoConexao::Conectado))
        .await
        .expect("conecta")
        .expect("o cliente existe");
}

/// A próxima conexão do socket falso, com o login dela e já `Conectado`.
async fn proxima_conexao(socket: &SocketFalso, nucleo: &Nucleo) -> ConexaoFalsa {
    let mut conexao = socket.proxima().await;
    assert_eq!(conexao.texto().await, LOGIN);
    conectado(nucleo).await;
    conexao
}

/// A próxima presença que o cliente mandou, como `(ativo, conversa_id)`.
async fn presenca(conexao: &mut ConexaoFalsa) -> (bool, Option<i64>) {
    let texto = conexao.texto().await;
    let valor: Value = serde_json::from_str(&texto).expect("JSON");
    assert_eq!(valor["tipo"], json!(63), "não é a presença: {texto}");
    (valor["ativo"].as_bool().expect("ativo"), valor["conversa_id"].as_i64())
}

async fn nada_mais(conexao: &mut ConexaoFalsa, quando: &str) {
    tokio::time::sleep(NADA_ACONTECE).await;
    assert_eq!(conexao.ja_chegados(), Vec::<String>::new(), "{quando}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_minha_presenca_vai_depois_do_login_so_quando_muda_e_de_novo_a_cada_login() {
    let http = servidor_http().await;
    let socket = SocketFalso::novo();
    let nucleo = Nucleo::montar(tokio::runtime::Handle::current(), config_do_nucleo(&socket)).expect("núcleo");
    salvar_o_servidor(&nucleo, &http);
    nucleo.definir_token(Some(Token::new("tok-da-sessao")));
    let rt = tokio::runtime::Handle::current();
    let sync = SyncManager::novo(
        rt.clone(),
        nucleo.api().clone(),
        nucleo.tempo_real().clone(),
        Arc::new(Banco::em_memoria().expect("banco")),
        Arc::new(Estado::new(Some(EU))),
        ConfigSincronizacao::default(),
    );
    let uso = UsoDoApp::new(rt, ConfigDoUso::default());
    sync.iniciar();
    sync.enviar_a_minha_presenca(&uso);
    // De novo: não liga outra tarefa (a presença iria em dobro).
    sync.enviar_a_minha_presenca(&uso);
    uso.definir_conversa_aberta(Some(42));

    nucleo.tempo_real().conectar(Token::new("tok-da-sessao"));
    let mut conexao = proxima_conexao(&socket, &nucleo).await;
    // Antes do meu WS 60 o servidor ainda pode não ter aceitado o login: nada vai. O 60 de outra
    // pessoa não diz nada do meu login.
    conexao.enviar(r#"{"tipo":60,"usuario_id":8,"online":true,"estado":"ativo"}"#);
    nada_mais(&mut conexao, "antes do meu 60").await;

    conexao.enviar(MEU_60);
    assert_eq!(
        presenca(&mut conexao).await,
        (true, Some(42)),
        "à mostra, em uso, na conversa"
    );
    // O meu 60 de novo (o servidor manda quando o meu estado muda) e a mesma conversa: nada.
    conexao.enviar(r#"{"tipo":60,"usuario_id":7,"online":true,"estado":"ausente"}"#);
    uso.definir_conversa_aberta(Some(42));
    nada_mais(&mut conexao, "nada mudou").await;

    // Minimizou: inativo e sem a conversa. Escondida, trocar de conversa não muda nada.
    uso.definir_janela_a_mostra(false);
    assert_eq!(presenca(&mut conexao).await, (false, None));
    uso.definir_conversa_aberta(Some(43));
    nada_mais(&mut conexao, "a conversa troca com a janela escondida").await;
    uso.definir_janela_a_mostra(true);
    assert_eq!(
        presenca(&mut conexao).await,
        (true, Some(43)),
        "voltou: a conversa de agora"
    );

    // Caiu e voltou sozinho: o login novo manda de novo, depois do 60 dele. O 60 da conexão
    // antiga não vale na nova: minimizar antes do 60 dela não manda nada (o servidor descartaria),
    // e o 60 manda a de agora.
    conexao.cair();
    let mut conexao = proxima_conexao(&socket, &nucleo).await;
    nada_mais(&mut conexao, "a conexão nova antes do 60 dela").await;
    uso.definir_janela_a_mostra(false);
    nada_mais(&mut conexao, "minimizada antes do 60 da conexão nova").await;
    conexao.enviar(MEU_60);
    assert_eq!(
        presenca(&mut conexao).await,
        (false, None),
        "a de agora, na conexão nova"
    );
    uso.definir_janela_a_mostra(true);
    assert_eq!(presenca(&mut conexao).await, (true, Some(43)));

    // O fim da sessão esquece o login: nada vai mais.
    sync.limpar();
    uso.definir_janela_a_mostra(false);
    nada_mais(&mut conexao, "depois do fim da sessão").await;
}

/// Uma sessão da Ana (sem `exp`: não vence pelo relógio).
fn sessao() -> Sessao {
    Sessao {
        token: Segredo::new("tok-da-sessao".to_string()),
        usuario_id: EU,
        nome: "Ana Souza".into(),
        email: None,
        telefone: None,
        avatar_identificador: None,
        dispositivo_id: Some(12),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pelo_nucleo_a_janela_a_conversa_o_bloqueio_e_o_tempo_parado() {
    let http = servidor_http().await;
    let socket = SocketFalso::novo();
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            banco: Some(Arc::new(Banco::em_memoria().expect("banco"))),
            ..config_do_nucleo(&socket)
        },
    )
    .expect("núcleo");
    salvar_o_servidor(&nucleo, &http);
    let sistema = SistemaFalso::novo();
    nucleo.ouvir_o_sistema(sistema.assinar());
    // A entrada do computador, que o teste "mexe": 0 = acabou de mexer.
    let sem_entrada = Arc::new(AtomicU64::new(0));
    nucleo.medir_a_entrada({
        let sem_entrada = Arc::clone(&sem_entrada);
        Arc::new(move || Some(sem_entrada.load(Ordering::SeqCst)))
    });

    // O login liga o socket (o ciclo da sessão), e o meu 60 deixa a presença ir.
    nucleo.sessao().salvar(sessao()).await;
    let mut conexao = proxima_conexao(&socket, &nucleo).await;
    conexao.enviar(MEU_60);
    assert_eq!(
        presenca(&mut conexao).await,
        (true, None),
        "à mostra, sem conversa aberta"
    );

    nucleo.definir_conversa_aberta(Some(42));
    assert_eq!(presenca(&mut conexao).await, (true, Some(42)));
    nucleo.definir_janela_visivel(false);
    assert_eq!(presenca(&mut conexao).await, (false, None), "minimizada");
    nucleo.definir_janela_visivel(true);
    assert_eq!(presenca(&mut conexao).await, (true, Some(42)), "restaurada");

    // Parado: ausente, ainda com a conversa aberta (web `17c49a4`, servidor `331083b`).
    sem_entrada.store(5, Ordering::SeqCst);
    assert_eq!(presenca(&mut conexao).await, (false, Some(42)), "parado à mostra");
    sem_entrada.store(0, Ordering::SeqCst);
    assert_eq!(presenca(&mut conexao).await, (true, Some(42)), "mexeu de novo");

    // Win+L: inativo e sem a conversa; bloqueada, ficar parado não muda nada. Com chamada, para o
    // socket ficar aberto (sem ela, a regra D14 fecha: `tests/regra_d14.rs`).
    nucleo.definir_chamada_ativa(true);
    sistema.acontecer(EventoDoSistema::SessaoBloqueada);
    assert_eq!(presenca(&mut conexao).await, (false, None), "bloqueada");
    sem_entrada.store(5, Ordering::SeqCst);
    nada_mais(&mut conexao, "parado com a sessão bloqueada").await;
    // Desbloqueou mexendo: ativo na conversa de novo.
    sem_entrada.store(0, Ordering::SeqCst);
    sistema.acontecer(EventoDoSistema::SessaoDesbloqueada);
    assert_eq!(presenca(&mut conexao).await, (true, Some(42)), "desbloqueada");
}
