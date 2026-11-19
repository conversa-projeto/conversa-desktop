//! A regra D14 no núcleo (TODO 2.17, FC-609, DSK-35, DSK-36; doc 08 §2.2, itens 3 e 4; ≈ K
//! `ConexaoTempoReal.kt`, que fecha o socket com o app em segundo plano): enquanto o servidor não
//! tiver o S2/S18, o socket aberto tira o *push* do celular, e ele fecha com a pessoa longe.
//!
//! Com o socket falso, o servidor falso da ressincronização, os eventos do sistema falsos e a fonte
//! da entrada que o teste "mexe" (os tempos encurtados: longe depois de 2 s, a busca a cada 200 ms):
//! - bloquear a sessão fecha o socket, e desbloquear reabre na hora (sem esperar o *backoff*);
//!   fechado, as mensagens novas, as chamadas pendentes e as atividades vêm pelo REST, e param
//!   quando ele volta;
//! - suspender fecha e retomar reabre, uma vez só; retomar sem o aviso da suspensão reabre (o
//!   socket de antes morreu, mesmo parecendo aberto, 1.18);
//! - sem entrada por 10 min (aqui, 2 s) fecha, mesmo com a janela minimizada, e a primeira entrada
//!   reabre;
//! - com chamada, fica aberto, e a pessoa continua longe (a `pessoa_longe`, 6.7); a chamada que
//!   acaba com a sessão bloqueada fecha;
//! - o fim da sessão com o socket fechado para a busca, e nada reabre;
//! - os eventos do sistema perdidos (a fila encheu) tiram a suspensão: se a tarefa roda, o
//!   computador está acordado, e o socket reabre.
//!
//! Cada teste começa pela captura do registro e roda numa thread só (o aviso do
//! `RegistroCapturado`: um teste sem captura em outra thread, passando pelos mesmos pontos de
//! registro, apaga linhas da captura do outro).

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use conversa_banco::Banco;
use conversa_dados::{ConfigDaConexao, ConfigDoNucleo, ConfigDoUso, Nucleo};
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
/// O *backoff*: bem mais que o prazo de cada teste (reabrir "na hora" não o espera).
const BACKOFF: Duration = Duration::from_secs(60);
/// A busca com o socket fechado, encurtada.
const A_CADA: Duration = Duration::from_millis(200);
/// O bastante para algo que não devia acontecer aparecer.
const UM_TEMPO: Duration = Duration::from_millis(500);

/// Parado depois de 1 s, longe depois de 2 s, e lido de novo a cada 50 ms.
fn uso_rapido() -> ConfigDoUso {
    ConfigDoUso {
        parado_depois: Duration::from_secs(1),
        longe_depois: Duration::from_secs(2),
        conferir_parado_a_cada: Duration::from_millis(50),
    }
}

/// O núcleo na conta da Ana, com o banco, a fonte da entrada e os eventos do sistema falsos.
struct Cena {
    http: ServidorHttpFalso,
    socket: Arc<SocketFalso>,
    nucleo: Nucleo,
    sistema: Arc<SistemaFalso>,
    /// Há quantos segundos ninguém mexe: 0 = acabou de mexer.
    sem_entrada: Arc<AtomicU64>,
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
            uso: uso_rapido(),
            conexao: ConfigDaConexao {
                atualizar_a_cada: A_CADA,
                ..ConfigDaConexao::default()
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
    let sem_entrada = Arc::new(AtomicU64::new(0));
    nucleo.medir_a_entrada({
        let sem_entrada = Arc::clone(&sem_entrada);
        Arc::new(move || Some(sem_entrada.load(Ordering::SeqCst)))
    });
    Cena {
        http,
        socket,
        nucleo,
        sistema,
        sem_entrada,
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
    let mut conexao = cena.socket.proxima().await;
    assert_eq!(conexao.texto().await, LOGIN);
    esperar(&cena.nucleo, EstadoConexao::Conectado).await;
    conexao
}

/// A próxima conexão, que tem de chegar bem antes do *backoff*, já `Conectado`.
async fn reabriu_na_hora(cena: &Cena) -> ConexaoFalsa {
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

/// A regra chega a dizer `esperado` (a tarefa dela roda à parte).
async fn regra_diz(cena: &Cena, esperado: Option<MotivoDoFechamento>) {
    let mut regra = cena.nucleo.conexao().fechado_pela_regra().assinar();
    tokio::time::timeout(PRAZO, regra.wait_for(|motivo| *motivo == esperado))
        .await
        .unwrap_or_else(|_| panic!("a regra não chegou a {esperado:?}"))
        .expect("a conexão existe");
}

/// O cliente fechou a conexão, e a regra diz por quê.
async fn fechou(cena: &Cena, conexao: &mut ConexaoFalsa, motivo: MotivoDoFechamento) {
    conexao.fim().await;
    esperar(&cena.nucleo, EstadoConexao::Desconectado).await;
    regra_diz(cena, Some(motivo)).await;
}

async fn nada_abre(cena: &Cena, quando: &str) {
    tokio::time::sleep(UM_TEMPO).await;
    assert!(cena.socket.ja_chegou().await.is_none(), "{quando}");
}

/// As buscas da regra que chegaram ao servidor: mensagens novas, chamadas pendentes e atividades.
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
async fn bloquear_fecha_o_socket_fechado_busca_pelo_rest_e_desbloquear_reabre_na_hora() {
    let (captura, _guarda) = RegistroCapturado::instalar();
    let cena = montar().await;
    let mut conexao = na_conta(&cena).await;
    let antes = buscas_quietas(&cena.http).await;
    assert_eq!(cena.nucleo.conexao().fechado_pela_regra().atual(), None);

    cena.sistema.acontecer(EventoDoSistema::SessaoBloqueada);
    fechou(&cena, &mut conexao, MotivoDoFechamento::SessaoBloqueada).await;
    // Fechado: a cada 200 ms, as três buscas. A primeira é um período depois de fechar: até ali, o
    // que havia chegou pelo socket.
    tokio::time::sleep(A_CADA / 4).await;
    assert_eq!(buscas(&cena.http), antes, "logo depois de fechar, nenhuma busca");
    tokio::time::sleep(A_CADA * 4).await;
    let fechado = buscas(&cena.http);
    for (i, nome) in ["mensagens novas", "chamadas pendentes", "atividades"]
        .iter()
        .enumerate()
    {
        assert!(
            fechado[i] >= antes[i] + 2,
            "{nome}: {} antes, {} com o socket fechado",
            antes[i],
            fechado[i]
        );
    }
    assert!(cena.socket.ja_chegou().await.is_none(), "bloqueada: nada abre");

    cena.sistema.acontecer(EventoDoSistema::SessaoDesbloqueada);
    let _depois = reabriu_na_hora(&cena).await;
    regra_diz(&cena, None).await;
    // Aberto de novo: a ressincronização da conexão, e a busca para.
    let reaberto = buscas_quietas(&cena.http).await;
    tokio::time::sleep(A_CADA * 4).await;
    assert_eq!(buscas(&cena.http), reaberto, "aberto, sem a busca da regra");
    assert_eq!(cena.socket.pedidas(), 2, "uma conexão por volta");
    assert_eq!(cena.socket.maximo_de_abertas(), 1);

    // O registro: o evento, a regra que fecha (com o motivo) e a que reabre.
    let eventos = captura.com("evento do sistema");
    assert!(
        eventos[0].contains("evento=sessão bloqueada") && eventos[0].contains("reacao=a regra D14"),
        "{eventos:?}"
    );
    assert!(
        eventos[1].contains("evento=sessão desbloqueada") && eventos[1].contains("reacao=a regra D14"),
        "{eventos:?}"
    );
    let fecha = captura.com("a regra D14 fecha o socket");
    assert_eq!(fecha.len(), 1, "{fecha:?}");
    assert!(
        fecha[0].starts_with("INFO") && fecha[0].contains("motivo=sessão bloqueada"),
        "{fecha:?}"
    );
    assert_eq!(captura.com("a regra D14 reabre o socket").len(), 1);
}

#[tokio::test]
async fn suspender_fecha_retomar_reabre_uma_vez_e_sem_o_aviso_da_suspensao_reabre_tambem() {
    let (_captura, _guarda) = RegistroCapturado::instalar();
    let cena = montar().await;
    let mut conexao = na_conta(&cena).await;

    cena.sistema.acontecer(EventoDoSistema::Suspendeu);
    fechou(&cena, &mut conexao, MotivoDoFechamento::Suspenso).await;
    cena.sistema.acontecer(EventoDoSistema::Retomou);
    let mut conexao = reabriu_na_hora(&cena).await;
    nada_abre(&cena, "retomar reabre uma vez só").await;
    assert_eq!(cena.socket.pedidas(), 2);

    // Voltou sem o aviso da suspensão: o socket de antes morreu, mesmo parecendo aberto (1.18).
    cena.sistema.acontecer(EventoDoSistema::Retomou);
    let _nova = reabriu_na_hora(&cena).await;
    conexao.fim().await;
    assert_eq!(cena.socket.maximo_de_abertas(), 1, "nunca dois abertos");
}

#[tokio::test]
async fn sem_entrada_fecha_mesmo_minimizada_e_a_primeira_entrada_reabre() {
    let (_captura, _guarda) = RegistroCapturado::instalar();
    let cena = montar().await;
    let mut conexao = na_conta(&cena).await;

    // Parado há 1 s (ausente para os outros) ainda não fecha.
    cena.sem_entrada.store(1, Ordering::SeqCst);
    tokio::time::sleep(Duration::from_millis(1_200)).await;
    assert_eq!(cena.nucleo.tempo_real().estado(), EstadoConexao::Conectado);

    cena.sem_entrada.store(5, Ordering::SeqCst);
    fechou(&cena, &mut conexao, MotivoDoFechamento::Longe).await;
    cena.sem_entrada.store(0, Ordering::SeqCst);
    let mut conexao = reabriu_na_hora(&cena).await;

    // Minimizada também conta: na bandeja, a pessoa pode estar longe do mesmo jeito.
    cena.nucleo.definir_janela_visivel(false);
    tokio::time::sleep(Duration::from_millis(100)).await;
    cena.sem_entrada.store(5, Ordering::SeqCst);
    fechou(&cena, &mut conexao, MotivoDoFechamento::Longe).await;
    cena.sem_entrada.store(0, Ordering::SeqCst);
    let _conexao = reabriu_na_hora(&cena).await;
}

#[tokio::test]
async fn com_chamada_fica_aberto_e_a_chamada_que_acaba_com_a_sessao_bloqueada_fecha() {
    let (_captura, _guarda) = RegistroCapturado::instalar();
    let cena = montar().await;
    let mut conexao = na_conta(&cena).await;

    cena.nucleo.definir_chamada_ativa(true);
    cena.sistema.acontecer(EventoDoSistema::SessaoBloqueada);
    cena.sem_entrada.store(5, Ordering::SeqCst);
    tokio::time::sleep(UM_TEMPO).await;
    assert_eq!(cena.nucleo.tempo_real().estado(), EstadoConexao::Conectado);
    assert_eq!(cena.nucleo.conexao().fechado_pela_regra().atual(), None);
    assert_eq!(conexao.ja_chegados(), Vec::<String>::new(), "a conexão continua");
    // Com a chamada, a pessoa continua longe (a chamada recebida não toca, 6.7).
    pessoa_longe_diz(&cena, Some(MotivoDoFechamento::SessaoBloqueada)).await;

    cena.nucleo.definir_chamada_ativa(false);
    fechou(&cena, &mut conexao, MotivoDoFechamento::SessaoBloqueada).await;
    pessoa_longe_diz(&cena, Some(MotivoDoFechamento::SessaoBloqueada)).await;
    cena.sem_entrada.store(0, Ordering::SeqCst);
    cena.sistema.acontecer(EventoDoSistema::SessaoDesbloqueada);
    let _conexao = reabriu_na_hora(&cena).await;
    pessoa_longe_diz(&cena, None).await;
}

/// A pessoa longe (sem contar a chamada) chega a dizer `esperado` (6.7).
async fn pessoa_longe_diz(cena: &Cena, esperado: Option<MotivoDoFechamento>) {
    let mut longe = cena.nucleo.conexao().pessoa_longe().assinar();
    tokio::time::timeout(PRAZO, longe.wait_for(|motivo| *motivo == esperado))
        .await
        .unwrap_or_else(|_| panic!("a pessoa longe não chegou a {esperado:?}"))
        .expect("a conexão existe");
}

#[tokio::test]
async fn o_fim_da_sessao_com_o_socket_fechado_para_a_busca_e_nada_reabre() {
    let (_captura, _guarda) = RegistroCapturado::instalar();
    let cena = montar().await;
    let mut conexao = na_conta(&cena).await;
    cena.sistema.acontecer(EventoDoSistema::SessaoBloqueada);
    fechou(&cena, &mut conexao, MotivoDoFechamento::SessaoBloqueada).await;

    cena.nucleo.sair_da_conta().await;
    // Sem sessão, a regra não fecha nada.
    regra_diz(&cena, None).await;
    let depois = buscas_quietas(&cena.http).await;
    tokio::time::sleep(A_CADA * 4).await;
    assert_eq!(buscas(&cena.http), depois, "sem sessão, sem busca");

    cena.sistema.acontecer(EventoDoSistema::SessaoDesbloqueada);
    nada_abre(&cena, "sem sessão, desbloquear não abre nada").await;
    assert_eq!(cena.nucleo.tempo_real().estado(), EstadoConexao::Desconectado);
}

#[tokio::test]
async fn os_eventos_perdidos_tiram_a_suspensao_e_o_socket_reabre() {
    let (captura, _guarda) = RegistroCapturado::instalar();
    let cena = montar().await;
    let mut conexao = na_conta(&cena).await;
    cena.sistema.acontecer(EventoDoSistema::Suspendeu);
    fechou(&cena, &mut conexao, MotivoDoFechamento::Suspenso).await;

    // Numa thread só, a tarefa do núcleo não roda enquanto o teste não espera: a fila enche, e o
    // aviso da volta se perderia junto.
    for _ in 0..SistemaFalso::CAPACIDADE + 8 {
        cena.sistema.acontecer(EventoDoSistema::RedeCaiu);
    }
    let _conexao = reabriu_na_hora(&cena).await;
    regra_diz(&cena, None).await;
    assert_eq!(captura.com("o núcleo perdeu eventos do sistema").len(), 1);
}
