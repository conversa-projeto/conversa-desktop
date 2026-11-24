//! Teste da 2.4 (`TODO.md`, FC-202, AUT-03, AUT-05): o fim da sessão pelo 401, pelo `exp` do
//! token e pelo "Sair da conta".
//! - o socket fecha antes de tudo; a sessão acaba, com o cofre apagado; os dados da conta somem do
//!   banco; o `dispositivo_id` fica nas preferências;
//! - o 401 leva ao login com o aviso de sessão expirada, e o app não entra sozinho de novo (S14);
//! - os outros erros (500, 502, a conexão que cai) mantêm a sessão;
//! - 15 min antes do `exp`, o aviso; no `exp`, o fim; a sessão guardada já vencida acaba ao abrir;
//! - trocar para outro servidor sai da conta; o mesmo servidor, escrito de outro jeito, não.
//!
//! Os casos do `SessaoRepositorioTest.kt` e do `CicloSessaoTest.kt` do Kotlin que valem no
//! desktop.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use conversa_banco::{Banco, RascunhoEntidade};
use conversa_dados::{ConfigDoNucleo, ConfigDoVencimento, MotivoDoFim, Nucleo, TrocaDeServidor};
use conversa_modelo::Segredo;
use conversa_modelo::sessao::Sessao;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, EstadoConexao};
use conversa_rede::{ErroApi, RealtimeClient, ServerConfig};
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{
    RelogioControlado, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia,
};
use time::OffsetDateTime;
use time::macros::datetime;

/// Cifrador de mentira: inverte bits (o arquivo não fica em texto puro).
struct CifradorFalso;

impl Cifrador for CifradorFalso {
    fn cifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        Ok(dados.iter().map(|b| b ^ 0x5A).collect())
    }

    fn decifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        self.cifrar(dados)
    }
}

const SENHA: &str = "senha-de-teste-que-nao-fica";
/// A hora dos testes do vencimento.
const AGORA: OffsetDateTime = datetime!(2026-11-10 12:00:00 UTC);

/// O que cada teste monta: o núcleo, o banco e o relógio, com a pasta das preferências e do cofre.
struct Montagem {
    nucleo: Nucleo,
    banco: Arc<Banco>,
    relogio: RelogioControlado,
}

fn montar(pasta: &Path, socket: Option<&Arc<SocketFalso>>) -> Montagem {
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let relogio = RelogioControlado::em(AGORA);
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            preferencias: Some(Arc::new(
                PreferenciasStore::abrir(pasta.join("preferencias.json")).expect("preferências"),
            )),
            sessao: Some(Arc::new(SessaoStore::novo(pasta.join("sessao.dat"), CifradorFalso))),
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            abrir_socket: socket.map(|s| Arc::clone(s) as Arc<dyn AbrirSocket>),
            banco: Some(Arc::clone(&banco)),
            relogio: Some(Arc::new(relogio.clone())),
            vencimento: ConfigDoVencimento {
                aviso_antes: time::Duration::minutes(15),
                conferir_a_cada: Duration::from_millis(20),
            },
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    Montagem { nucleo, banco, relogio }
}

fn usar_o_servidor(nucleo: &Nucleo, servidor: &ServidorHttpFalso) {
    // Com o banco, o socket conectado ressincroniza (2.7): esses pedidos não tomam a fila.
    servidor.despachar(sincronizacao_vazia);
    let config = ServerConfig::a_partir_de(&servidor.url("/")).expect("endereço");
    nucleo.servidor().salvar(config).expect("servidor salvo");
}

/// Entra com a conta da *fixture* (o login responde pela fila do servidor falso).
async fn entrar(nucleo: &Nucleo, servidor: &ServidorHttpFalso) -> Sessao {
    servidor.responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
    nucleo
        .autenticacao()
        .entrar("ana.souza", SENHA)
        .await
        .expect("login aceito")
}

/// Um rascunho no banco: um dado da conta, que o fim da sessão apaga.
fn guardar_um_rascunho(banco: &Banco) {
    banco
        .salvar_rascunho(&RascunhoEntidade {
            usuario_id: 7,
            conversa_id: 42,
            texto: "o texto que ninguém mais pode ver".into(),
            anexos_json: "[]".into(),
            referencia_tipo: None,
            referencia_mensagem_id: None,
            atualizado_em: AGORA,
        })
        .expect("rascunho salvo");
    assert!(banco.rascunho(7, 42).expect("lê").is_some());
}

/// Um JWT de mentira com o `exp` dado (a assinatura é do servidor; o app só lê a carga).
fn token_que_vence(exp: OffsetDateTime) -> String {
    let carga = format!(r#"{{"sub":"7","exp":{}}}"#, exp.unix_timestamp());
    format!("eyJhbGciOiJIUzI1NiJ9.{}.YXNzaW5hdHVyYQ", URL_SAFE_NO_PAD.encode(carga))
}

fn sessao_que_vence(exp: OffsetDateTime) -> Sessao {
    Sessao {
        token: Segredo::new(token_que_vence(exp)),
        usuario_id: 7,
        nome: "Ana Souza".into(),
        email: None,
        telefone: None,
        avatar_identificador: None,
        dispositivo_id: Some(12),
    }
}

/// Espera a `condicao` valer (até 5 s).
async fn esperar_que(descricao: &str, condicao: impl Fn() -> bool) {
    let prazo = tokio::time::Instant::now() + Duration::from_secs(5);
    while !condicao() {
        assert!(tokio::time::Instant::now() < prazo, "não aconteceu em 5 s: {descricao}");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

async fn esperar_o_socket(cliente: &RealtimeClient, esperado: EstadoConexao) {
    let mut estado = cliente.assinar_estado();
    tokio::time::timeout(Duration::from_secs(5), estado.wait_for(|e| *e == esperado))
        .await
        .unwrap_or_else(|_| panic!("o socket não chegou a {esperado:?}"))
        .expect("o cliente existe");
}

/// O cofre na `pasta` tem uma sessão? (é o que o app reaberto acharia)
fn cofre_tem_sessao(pasta: &Path) -> bool {
    SessaoStore::novo(pasta.join("sessao.dat"), CifradorFalso)
        .ler()
        .expect("o cofre se lê")
        .is_some()
}

fn dispositivo_guardado(pasta: &Path) -> Option<i64> {
    PreferenciasStore::abrir(pasta.join("preferencias.json"))
        .expect("preferências")
        .ler()
        .dispositivo_de("ana.souza")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_401_fecha_o_socket_acaba_a_sessao_e_apaga_os_dados_da_conta() {
    let servidor = ServidorHttpFalso::subir().await;
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let m = montar(pasta.path(), Some(&socket));
    usar_o_servidor(&m.nucleo, &servidor);
    let sessao = entrar(&m.nucleo, &servidor).await;
    guardar_um_rascunho(&m.banco);
    // O ciclo da sessão liga o socket com o token do login (2.7).
    let mut conexao = socket.proxima().await;
    let login_do_socket = conexao.texto().await;
    assert!(
        login_do_socket.contains(sessao.token.valor()),
        "o socket entra com o token da sessão"
    );
    esperar_o_socket(m.nucleo.tempo_real(), EstadoConexao::Conectado).await;

    servidor.responder(RespostaFalsa::json(401, r#"{"error":"Token inválido ou expirado"}"#));
    let erro = m.nucleo.api().minhas_permissoes().await;
    assert!(matches!(erro, Err(ErroApi::SessaoExpirada { .. })), "{erro:?}");
    // O socket já estava fechado quando o erro voltou (o 401 fecha antes de tudo).
    assert_eq!(m.nucleo.tempo_real().estado(), EstadoConexao::Desconectado);
    assert_eq!(conexao.fim().await, Some(1000));

    esperar_que("a sessão acabar", || m.nucleo.sessao().atual().is_none()).await;
    assert_eq!(m.nucleo.sessao().ultimo_fim(), Some(MotivoDoFim::Expirou));
    esperar_que("o banco ser apagado", || m.banco.rascunho(7, 42).expect("lê").is_none()).await;
    assert!(!cofre_tem_sessao(pasta.path()), "o cofre foi apagado");
    assert_eq!(dispositivo_guardado(pasta.path()), Some(12), "o dispositivo fica");

    // Nunca relogar sozinho (S14): nenhum login novo, e o socket não volta.
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(servidor.recebidas_em("POST", "/api/login").len(), 1);
    assert_eq!(socket.pedidas(), 1, "o socket não reabre com o token vencido");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn os_outros_erros_mantem_a_sessao() {
    let servidor = ServidorHttpFalso::subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let m = montar(pasta.path(), None);
    usar_o_servidor(&m.nucleo, &servidor);
    let sessao = entrar(&m.nucleo, &servidor).await;

    servidor.responder(RespostaFalsa::json(500, r#"{"error":"erro interno"}"#));
    servidor.responder(RespostaFalsa::html(502, "<html>502 Bad Gateway</html>"));
    servidor.responder(RespostaFalsa::fechar_sem_responder());
    for _ in 0..3 {
        let erro = m.nucleo.api().minhas_permissoes().await;
        assert!(erro.is_err());
        assert!(!matches!(erro, Err(ErroApi::SessaoExpirada { .. })), "{erro:?}");
    }
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(m.nucleo.sessao().atual(), Some(sessao), "a sessão segue");
    assert_eq!(m.nucleo.sessao().ultimo_fim(), None);
    assert!(cofre_tem_sessao(pasta.path()));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sair_da_conta_fecha_o_socket_e_apaga_tudo_menos_o_dispositivo() {
    let servidor = ServidorHttpFalso::subir().await;
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let m = montar(pasta.path(), Some(&socket));
    usar_o_servidor(&m.nucleo, &servidor);
    let sessao = entrar(&m.nucleo, &servidor).await;
    guardar_um_rascunho(&m.banco);
    // O ciclo da sessão liga o socket com o token do login (2.7).
    let mut conexao = socket.proxima().await;
    let login_do_socket = conexao.texto().await;
    assert!(
        login_do_socket.contains(sessao.token.valor()),
        "o socket entra com o token da sessão"
    );
    esperar_o_socket(m.nucleo.tempo_real(), EstadoConexao::Conectado).await;

    m.nucleo.sair_da_conta().await;

    // Tudo pronto quando o `sair_da_conta` volta.
    assert_eq!(m.nucleo.tempo_real().estado(), EstadoConexao::Desconectado);
    assert_eq!(conexao.fim().await, Some(1000));
    assert_eq!(m.nucleo.sessao().atual(), None);
    assert_eq!(m.nucleo.sessao().ultimo_fim(), Some(MotivoDoFim::Saiu));
    assert!(
        m.banco.rascunho(7, 42).expect("lê").is_none(),
        "o banco da conta foi apagado"
    );
    assert!(!cofre_tem_sessao(pasta.path()));
    assert_eq!(dispositivo_guardado(pasta.path()), Some(12), "o dispositivo fica");
    assert_eq!(
        m.nucleo.autenticacao().ultimo_login().as_deref(),
        Some("ana.souza"),
        "o login digitado fica para o campo"
    );
    // Sem rota de saída e sem o `token_fcm` para limpar: nada vai ao servidor além do login e
    // das leituras da ressincronização.
    let escritas: Vec<_> = servidor
        .recebidas()
        .into_iter()
        .filter(|r| r.metodo != "GET")
        .map(|r| format!("{} {}", r.metodo, r.caminho()))
        .collect();
    assert_eq!(escritas, ["POST /api/login"]);
    // O token não vai mais nas requisições.
    servidor.responder(RespostaFalsa::json(200, r#"["enviar"]"#));
    let _ = m.nucleo.api().minhas_permissoes().await;
    let depois = servidor.recebidas_em("GET", "/api/usuario/permissoes");
    assert!(depois.iter().all(|r| r.cabecalho("authorization").is_none()));

    // Reabrir o app: o login, sem sessão.
    drop(m);
    let reaberto = montar(pasta.path(), None);
    assert_eq!(reaberto.nucleo.sessao().atual(), None);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_vencimento_avisa_15_minutos_antes_e_acaba_com_a_sessao_no_exp() {
    let pasta = tempfile::tempdir().expect("pasta");
    let m = montar(pasta.path(), None);
    let exp = AGORA + time::Duration::minutes(20);
    let vencimento = m.nucleo.vencimento();
    m.nucleo.sessao().salvar(sessao_que_vence(exp)).await;
    guardar_um_rascunho(&m.banco);

    // A 20 min do `exp`, nada ainda.
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(*vencimento.borrow(), None);

    // A 14 min, o aviso, com a hora em que vence.
    m.relogio.avancar(time::Duration::minutes(6));
    esperar_que("o aviso do vencimento", || *vencimento.borrow() == Some(exp)).await;
    assert!(m.nucleo.sessao().atual().is_some(), "a sessão segue até o exp");

    // No `exp`, o fim: o login com o aviso, e o cofre e os dados apagados.
    m.relogio.avancar(time::Duration::minutes(14));
    esperar_que("a sessão vencer", || m.nucleo.sessao().atual().is_none()).await;
    assert_eq!(m.nucleo.sessao().ultimo_fim(), Some(MotivoDoFim::Expirou));
    esperar_que("o aviso sair", || vencimento.borrow().is_none()).await;
    esperar_que("o banco ser apagado", || m.banco.rascunho(7, 42).expect("lê").is_none()).await;
    assert!(!cofre_tem_sessao(pasta.path()));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_sessao_guardada_que_ja_venceu_acaba_ao_abrir() {
    let pasta = tempfile::tempdir().expect("pasta");
    SessaoStore::novo(pasta.path().join("sessao.dat"), CifradorFalso)
        .salvar(&sessao_que_vence(AGORA - time::Duration::hours(1)))
        .expect("guardada");

    let m = montar(pasta.path(), None);
    esperar_que("a sessão vencida acabar", || m.nucleo.sessao().atual().is_none()).await;
    assert_eq!(m.nucleo.sessao().ultimo_fim(), Some(MotivoDoFim::Expirou));
    // A sessão some antes (a tela vai para o login) e o cofre é apagado logo depois, em outra
    // thread: com a máquina ocupada, ele ainda pode estar lá na hora do `None`.
    esperar_que("o cofre ser apagado", || !cofre_tem_sessao(pasta.path())).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn trocar_para_outro_servidor_sai_da_conta_e_o_mesmo_nao() {
    let servidor = ServidorHttpFalso::subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let m = montar(pasta.path(), None);
    usar_o_servidor(&m.nucleo, &servidor);
    let sessao = entrar(&m.nucleo, &servidor).await;
    guardar_um_rascunho(&m.banco);

    // O mesmo, escrito de outro jeito (com o `/api`): a sessão fica.
    let mesmo = ServerConfig::a_partir_de(&servidor.url("/api")).expect("endereço");
    assert_eq!(m.nucleo.trocar_servidor(mesmo).await.ok(), Some(TrocaDeServidor::Mesmo));
    assert_eq!(m.nucleo.sessao().atual(), Some(sessao));
    assert!(m.banco.rascunho(7, 42).expect("lê").is_some());

    // Outro: sai da conta antes de salvar.
    let outro = ServerConfig::a_partir_de("https://outro.teste").expect("endereço");
    let troca = m.nucleo.trocar_servidor(outro.clone()).await.expect("salvo");
    assert!(matches!(troca, TrocaDeServidor::Outro { .. }), "{troca:?}");
    assert_eq!(m.nucleo.sessao().atual(), None);
    assert_eq!(m.nucleo.sessao().ultimo_fim(), Some(MotivoDoFim::Saiu));
    assert!(m.banco.rascunho(7, 42).expect("lê").is_none());
    assert_eq!(m.nucleo.servidor().atual(), Some(outro));
    assert_eq!(dispositivo_guardado(pasta.path()), Some(12));
}
