//! A espera da coleta sem *trickle* (TODO 6.3, FC-702): o porte do `EsperaColetaTest.kt`, no tempo
//! pausado do `tokio`. A oferta sai com a coleta completa, 1 s depois do primeiro candidato do TURN,
//! ou em 5 s.

use std::sync::Arc;
use std::time::Duration;

use conversa_webrtc::EsperaColeta;
use conversa_webrtc::coleta::{ESPERA_ICE, FOLGA_DEPOIS_DO_RELAY, eh_candidato_relay, tipo_do_candidato};
use tokio::time::Instant;

const HOST: &str = "candidate:1 1 udp 2122260223 10.0.2.16 41000 typ host generation 0";
const RELAY_TCP: &str = "candidate:2 1 udp 41885439 127.0.0.1 52000 typ relay raddr 0.0.0.0 rport 0 generation 0";

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

#[test]
fn tipo_do_candidato_para_o_registro_sem_o_endereco() {
    assert_eq!(tipo_do_candidato(HOST), "host udp");
    assert_eq!(
        tipo_do_candidato("candidate:3 1 TCP 1 10.0.0.1 9 typ relay tcptype passive"),
        "relay tcp"
    );
    assert_eq!(tipo_do_candidato("lixo"), "? ?");
}

#[tokio::test(start_paused = true)]
async fn coleta_completa_manda_na_hora() {
    let espera = Arc::new(EsperaColeta::new());
    let inicio = Instant::now();
    let avisos = Arc::clone(&espera);
    tokio::spawn(async move {
        tokio::time::sleep(ms(150)).await;
        avisos.ao_candidato(HOST);
        avisos.ao_mudar_coleta(true);
    });

    espera.esperar().await;

    assert_eq!(inicio.elapsed(), ms(150));
}

#[tokio::test(start_paused = true)]
async fn sem_o_udp_manda_1_s_depois_do_primeiro_candidato_do_turn_sem_esperar_os_5_s() {
    let espera = Arc::new(EsperaColeta::new());
    let inicio = Instant::now();
    let avisos = Arc::clone(&espera);
    tokio::spawn(async move {
        avisos.ao_candidato(HOST);
        tokio::time::sleep(ms(100)).await;
        avisos.ao_candidato(RELAY_TCP);
    });

    espera.esperar().await;

    assert_eq!(inicio.elapsed(), ms(100) + FOLGA_DEPOIS_DO_RELAY);
}

#[tokio::test(start_paused = true)]
async fn com_o_udp_a_coleta_completa_antes_da_folga_acabar_manda_na_hora() {
    let espera = Arc::new(EsperaColeta::new());
    let inicio = Instant::now();
    let avisos = Arc::clone(&espera);
    tokio::spawn(async move {
        tokio::time::sleep(ms(80)).await;
        avisos.ao_candidato(RELAY_TCP);
        tokio::time::sleep(ms(200)).await;
        avisos.ao_mudar_coleta(true);
    });

    espera.esperar().await;

    assert_eq!(inicio.elapsed(), ms(280));
}

#[tokio::test(start_paused = true)]
async fn nada_chega_desiste_em_5_s_como_antes() {
    let espera = Arc::new(EsperaColeta::new());
    let inicio = Instant::now();
    let avisos = Arc::clone(&espera);
    tokio::spawn(async move {
        avisos.ao_candidato(HOST);
        tokio::time::sleep(ms(4_500)).await;
        avisos.ao_candidato(RELAY_TCP);
    });

    espera.esperar().await;

    assert_eq!(inicio.elapsed(), ESPERA_ICE);
}

/// Não está no Kotlin: o candidato do TURN chegou antes de a espera começar (a coleta corre desde o
/// `set_local_description`); a folga conta do começo da espera.
#[tokio::test(start_paused = true)]
async fn o_turn_que_chegou_antes_da_espera_tambem_conta() {
    let espera = EsperaColeta::new();
    espera.ao_candidato(RELAY_TCP);
    let inicio = Instant::now();

    espera.esperar().await;

    assert_eq!(inicio.elapsed(), FOLGA_DEPOIS_DO_RELAY);
}

#[test]
fn candidato_do_turn_pelo_tipo() {
    assert!(eh_candidato_relay(RELAY_TCP));
    assert!(eh_candidato_relay("candidate:3 1 udp 1 1.2.3.4 5 typ relay"));
    assert!(!eh_candidato_relay(HOST));
    assert!(!eh_candidato_relay(
        "candidate:4 1 udp 1686052607 200.1.2.3 41000 typ srflx raddr 10.0.2.16 rport 41000"
    ));
    assert!(!eh_candidato_relay(
        "candidate:5 1 tcp 1518280447 10.0.2.16 9 typ host tcptype active"
    ));
}
