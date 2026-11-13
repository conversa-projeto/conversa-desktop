//! O socket fora do ar no núcleo (TODO 2.18, FC-214, GER-02; W `App.vue` e o `iniciarPolling` de
//! `stores/chat.ts`; ≈ K `ConexaoTempoReal.kt`): com a sessão aberta e fora da regra D14, o socket
//! que não conecta há 5 s mostra a faixa "sem conexão em tempo real", e as mensagens novas e as
//! chamadas pendentes vêm pelo REST a cada 8 s até ele voltar.
//!
//! Com o socket falso, o servidor falso da ressincronização e os eventos do sistema falsos (os
//! tempos encurtados: a faixa depois de 600 ms, a busca a cada 200 ms; o *backoff*, de 60 s, nunca
//! vence no teste):
//! - o socket que cai: a faixa só depois do prazo, a busca durante a queda, e o "Tentar agora"
//!   abre na hora; de volta, a faixa sai e a busca para;
//! - o "Tentar agora" com o socket conectado não reabre nada;
//! - o socket que volta antes do prazo não mostra a faixa;
//! - o socket fechado pela regra D14 não é falta de conexão (sem faixa, sem a busca de 8 s), e a
//!   regra que fecha com a faixa à mostra a tira; o fim da sessão também.
//!
//! Cada teste começa pela captura do registro e roda numa thread só (o aviso do
//! `RegistroCapturado` no `CLAUDE.md`).

use std::sync::Arc;
use std::time::{Duration, Instant};

use conversa_banco::Banco;
use conversa_dados::{ConfigDaConexao, ConfigDoNucleo, Nucleo};
use conversa_modelo::Segredo;
use conversa_modelo::conexao::MotivoDoFechamento;
use conversa_modelo::sessao::Sessao;
use conversa_modelo::sistema::EventoDoSistema;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, ConfigTempoReal, EstadoConexao};
use conversa_testes::{
    ConexaoFalsa, RegistroCapturado, RespostaFalsa, ServidorHttpFalso, SistemaFalso, SocketFalso, sincronizacao_vazia,
};

const LOGIN: &str = r#"{"tipo":1,"token":"tok-da-sessao"}"#;
const PRAZO: Duration = Duration::from_secs(5);
/// O *backoff*: bem mais que o prazo de cada teste (o socket não volta sozinho).
const BACKOFF: Duration = Duration::from_secs(60);
/// A faixa, encurtada (no app, 5 s).
const FAIXA_DEPOIS: Duration = Duration::from_millis(600);
/// A busca com o socket fora do ar, encurtada (no app, 8 s).
const A_CADA: Duration = Duration::from_millis(200);
/// O bastante para algo que não devia acontecer aparecer.
const UM_TEMPO: Duration = Duration::from_millis(500);

/// O núcleo na conta da Ana, com o banco e os eventos do sistema falsos.
struct Cena {
    http: ServidorHttpFalso,
    socket: Arc<SocketFalso>,
    nucleo: Nucleo,
    sistema: Arc<SistemaFalso>,
}

async fn montar() -> Cena {
    let http = ServidorHttpFalso::subir().await;
    http.despachar(|r| {
        sincronizacao_vazia(r).or_else(|| Some(RespostaFalsa::json(500, r#"{"error":"fora do teste"}"#)))
    });
    let socket = SocketFalso::novo();
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            banco: Some(Arc::new(Banco::em_memoria().expect("banco"))),
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            tempo_real: ConfigTempoReal {
                espera: |_| BACKOFF,
                ..ConfigTempoReal::default()
            },
            abrir_socket: Some(Arc::clone(&socket) as Arc<dyn AbrirSocket>),
            conexao: ConfigDaConexao {
                // A busca da regra D14 não vence no teste: a que aparecer é a do socket fora do ar.
                atualizar_a_cada: BACKOFF,
                faixa_depois: FAIXA_DEPOIS,
                atualizar_fora_do_ar_a_cada: A_CADA,
            },
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    nucleo
        .servidor()
        .salvar(ServerConfig::a_partir_de(&http.url("/")).expect("endereço"))
        .expect("salva");
    let sistema = SistemaFalso::novo();
    nucleo.ouvir_o_sistema(sistema.assinar());
    // Alguém mexe sempre: o tempo sem entrada não fecha o socket.
    nucleo.medir_a_entrada(Arc::new(|| Some(0_u64)));
    Cena {
        http,
        socket,
        nucleo,
        sistema,
    }
}

/// Uma sessão da Ana (sem `exp`: não vence pelo relógio).
fn sessao() -> Sessao {
    Sessao {
        token: Segredo::new("tok-da-sessao".to_string()),
        usuario_id: 7,
        nome: "Ana Souza".into(),
        email: None,
        telefone: None,
        avatar_identificador: None,
        dispositivo_id: Some(12),
    }
}

async fn esperar(nucleo: &Nucleo, esperado: EstadoConexao) {
    let mut estado = nucleo.tempo_real().assinar_estado();
    tokio::time::timeout(PRAZO, estado.wait_for(|e| *e == esperado))
        .await
        .unwrap_or_else(|_| panic!("o socket não chegou a {esperado:?}"))
        .expect("o cliente existe");
}

/// Abre a sessão: o socket liga com o token dela.
async fn na_conta(cena: &Cena) -> ConexaoFalsa {
    cena.nucleo.sessao().salvar(sessao()).await;
    abriu(cena).await
}

/// A próxima conexão, que tem de chegar bem antes do *backoff*, já `Conectado`.
async fn abriu(cena: &Cena) -> ConexaoFalsa {
    let inicio = Instant::now();
    let mut conexao = cena.socket.proxima().await;
    assert!(
        inicio.elapsed() < Duration::from_secs(2),
        "esperou: {:?}",
        inicio.elapsed()
    );
    assert_eq!(conexao.texto().await, LOGIN);
    esperar(&cena.nucleo, EstadoConexao::Conectado).await;
    conexao
}

/// A faixa chega a `esperado` (a vigia roda à parte).
async fn faixa_diz(cena: &Cena, esperado: bool) {
    let mut faixa = cena.nucleo.conexao().sem_tempo_real().assinar();
    tokio::time::timeout(PRAZO, faixa.wait_for(|com| *com == esperado))
        .await
        .unwrap_or_else(|_| panic!("a faixa não chegou a {esperado}"))
        .expect("a conexão existe");
}

fn com_faixa(cena: &Cena) -> bool {
    cena.nucleo.conexao().sem_tempo_real().atual()
}

/// As buscas que chegaram ao servidor: mensagens novas, chamadas pendentes e atividades.
fn buscas(http: &ServidorHttpFalso) -> [usize; 3] {
    [
        "/api/mensagens/novas",
        "/api/chamadas/pendentes",
        "/api/atividades/novas",
    ]
    .map(|caminho| http.recebidas_em("GET", caminho).len())
}

/// Espera o servidor ficar quieto (a ressincronização da conexão terminar) e devolve as buscas.
async fn buscas_quietas(http: &ServidorHttpFalso) -> [usize; 3] {
    let mut antes = http.recebidas().len();
    loop {
        tokio::time::sleep(Duration::from_millis(150)).await;
        let agora = http.recebidas().len();
        if agora == antes {
            return buscas(http);
        }
        antes = agora;
    }
}

#[tokio::test]
async fn o_socket_que_cai_mostra_a_faixa_depois_do_prazo_busca_e_tentar_agora_volta() {
    let (captura, _guarda) = RegistroCapturado::instalar();
    let cena = montar().await;
    let conexao = na_conta(&cena).await;
    let antes = buscas_quietas(&cena.http).await;
    assert!(!com_faixa(&cena));

    let caiu = Instant::now();
    conexao.cair();
    esperar(&cena.nucleo, EstadoConexao::Aguardando).await;
    // A primeira busca é um período depois de cair (como no Kotlin).
    tokio::time::sleep(A_CADA / 4).await;
    assert_eq!(buscas(&cena.http), antes, "logo depois de cair, nenhuma busca");
    tokio::time::sleep(FAIXA_DEPOIS / 3).await;
    assert!(!com_faixa(&cena), "antes do prazo, sem faixa");
    faixa_diz(&cena, true).await;
    assert!(
        caiu.elapsed() >= FAIXA_DEPOIS,
        "a faixa veio cedo: {:?}",
        caiu.elapsed()
    );

    // Fora do ar: a cada 200 ms, as mensagens novas e as chamadas pendentes (as atividades, não).
    tokio::time::sleep(A_CADA * 3).await;
    let fora = buscas(&cena.http);
    assert!(
        fora[0] >= antes[0] + 3,
        "mensagens novas: {} antes, {} fora",
        antes[0],
        fora[0]
    );
    assert!(
        fora[1] >= antes[1] + 3,
        "chamadas pendentes: {} antes, {} fora",
        antes[1],
        fora[1]
    );
    assert_eq!(fora[2], antes[2], "as atividades não entram na busca de 8 s");
    assert!(
        cena.socket.ja_chegou().await.is_none(),
        "o backoff é de 60 s: nada abre sozinho"
    );

    // "Tentar agora": abre na hora; de volta, a faixa sai e a busca para.
    cena.nucleo.conexao().tentar_agora();
    let _volta = abriu(&cena).await;
    faixa_diz(&cena, false).await;
    let voltou = buscas_quietas(&cena.http).await;
    tokio::time::sleep(A_CADA * 4).await;
    assert_eq!(buscas(&cena.http), voltou, "de volta, sem a busca");
    assert_eq!(cena.socket.pedidas(), 2, "uma conexão pelo \"Tentar agora\"");

    let aparece = captura.com("o tempo real está fora do ar: a faixa aparece");
    assert_eq!(aparece.len(), 1, "{aparece:?}");
    assert!(aparece[0].starts_with("WARN"), "{aparece:?}");
    assert_eq!(captura.com("a faixa pediu para tentar agora").len(), 1);
    assert_eq!(captura.com("o tempo real voltou: a faixa sai").len(), 1);
}

#[tokio::test]
async fn tentar_agora_com_o_socket_conectado_nao_reabre() {
    let (captura, _guarda) = RegistroCapturado::instalar();
    let cena = montar().await;
    let mut conexao = na_conta(&cena).await;

    cena.nucleo.conexao().tentar_agora();
    tokio::time::sleep(UM_TEMPO).await;
    assert!(cena.socket.ja_chegou().await.is_none(), "conectado: nada reabre");
    assert!(
        conexao.ja_chegados().is_empty(),
        "a conexão de agora segue sem nada a mais"
    );
    assert_eq!(cena.socket.pedidas(), 1);
    assert!(captura.com("a faixa pediu para tentar agora").is_empty());
}

#[tokio::test]
async fn o_socket_que_volta_antes_do_prazo_nao_mostra_a_faixa() {
    let (captura, _guarda) = RegistroCapturado::instalar();
    let cena = montar().await;
    let conexao = na_conta(&cena).await;

    conexao.cair();
    esperar(&cena.nucleo, EstadoConexao::Aguardando).await;
    cena.nucleo.conexao().tentar_agora();
    let _volta = abriu(&cena).await;
    tokio::time::sleep(FAIXA_DEPOIS * 2).await;
    assert!(!com_faixa(&cena));
    assert!(
        captura.com("a faixa aparece").is_empty(),
        "a faixa não chegou a aparecer"
    );
    assert!(captura.com("a faixa sai").is_empty());
}

#[tokio::test]
async fn o_socket_fechado_pela_regra_e_o_fim_da_sessao_nao_sao_falta_de_conexao() {
    let (captura, _guarda) = RegistroCapturado::instalar();
    let cena = montar().await;
    let mut conexao = na_conta(&cena).await;
    let antes = buscas_quietas(&cena.http).await;

    // A regra D14 fecha: sem faixa e sem a busca de 8 s (a da regra é de 60 s aqui).
    cena.sistema.acontecer(EventoDoSistema::SessaoBloqueada);
    conexao.fim().await;
    esperar(&cena.nucleo, EstadoConexao::Desconectado).await;
    assert_eq!(
        cena.nucleo.conexao().fechado_pela_regra().atual(),
        Some(MotivoDoFechamento::SessaoBloqueada)
    );
    tokio::time::sleep(FAIXA_DEPOIS * 2).await;
    assert!(!com_faixa(&cena), "fechado pela regra, sem faixa");
    assert_eq!(buscas(&cena.http), antes, "fechado pela regra, sem a busca de 8 s");

    // Desbloqueou e o socket caiu: a faixa. A regra que fecha de novo a tira.
    cena.sistema.acontecer(EventoDoSistema::SessaoDesbloqueada);
    let conexao = abriu(&cena).await;
    conexao.cair();
    faixa_diz(&cena, true).await;
    cena.sistema.acontecer(EventoDoSistema::SessaoBloqueada);
    faixa_diz(&cena, false).await;

    // De novo com a faixa: o fim da sessão também a tira, e a busca para.
    cena.sistema.acontecer(EventoDoSistema::SessaoDesbloqueada);
    let conexao = abriu(&cena).await;
    conexao.cair();
    faixa_diz(&cena, true).await;
    cena.nucleo.sair_da_conta().await;
    faixa_diz(&cena, false).await;
    let fim = buscas_quietas(&cena.http).await;
    tokio::time::sleep(A_CADA * 4).await;
    assert_eq!(buscas(&cena.http), fim, "sem sessão, sem a busca");
    assert!(cena.socket.ja_chegou().await.is_none(), "sem sessão, nada abre");
    assert_eq!(captura.com("o tempo real voltou: a faixa sai").len(), 2);
}
