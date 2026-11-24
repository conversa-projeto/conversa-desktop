//! Os eventos da chamada ativa (TODO 6.13, FC-712, CHA-10; doc 01 §9.2 e §9.4), um teste por
//! evento, no tempo pausado do `tokio`, na chamada que este app tem até a 6.4: a de quem liga,
//! **sem a mídia** (a mídia falsa no papel da `MidiaAusente`), atendida do outro lado.
//!
//! - **54** de quem entra: sincroniza e assina quem "entrou" (o `sincronizar` da mídia);
//! - **55**: solta quem saiu e lê os dados (`GET /chamada/dados`); sem mais ninguém "Entrou", sai
//!   (o servidor não manda o 52 nesse caso, S11); com alguém, continua;
//! - **53** do outro numa 1:1 ativa: sem ninguém com quem falar, sai;
//! - **52**: encerra aqui, sem avisar o servidor;
//! - **a cada 4 s** (o `INTERVALO_MONITOR`), só com a chamada (chamando ou ativa): sem chamada, e
//!   tocando, nenhum temporizador vai ao servidor.
//!
//! Os mesmos eventos na recebida atendida (com a mídia) estão no `gerenciador.rs` (6.2).

mod comum;

use std::time::Duration;

use comum::*;
use conversa_chamada::falsos::CHAMADA_INICIADA;
use conversa_chamada::{FaseChamada, INTERVALO_MONITOR, MidiaLocal, TEMPO_TOCANDO};
use conversa_modelo::chamada::StatusParticipante::{Entrou, Recusou, Saiu};

/// Liguei sem a mídia para `outros` (de áudio, na conversa 42), e o primeiro atendeu (o 54):
/// ativa, sem nada aberto.
async fn ativa_que_liguei(c: &Cena, outros: &[i64]) {
    c.midia.configurar(|m| {
        m.local = MidiaLocal::Nenhuma;
        m.ausente = true;
    });
    c.ligando(outros).await;
    c.remoto.mudar_status(CHAMADA_INICIADA, outros[0], Entrou);
    c.entrou(CHAMADA_INICIADA, outros[0]).await;
    let estado = c.atual();
    assert_eq!(estado.fase, FaseChamada::Ativa);
    assert_eq!(estado.midia_local, MidiaLocal::Nenhuma, "sem a mídia até a 6.4");
}

/// As idas ao servidor que não são o `dados` (as ações: `sair`, `cancelar`, `recusar`...).
fn acoes(c: &Cena) -> Vec<String> {
    c.remoto()
        .into_iter()
        .filter(|l| !l.starts_with("iniciar") && !l.starts_with("dados"))
        .collect()
}

#[tokio::test(start_paused = true)]
async fn o_54_de_quem_entra_na_ativa_sincroniza_e_assina_quem_entrou() {
    let c = Cena::montar();
    ativa_que_liguei(&c, &[OUTRO, TERCEIRO]).await;
    assert!(c.midia().contains(&"sincronizar [8]".to_owned()));
    c.remoto.mudar_status(CHAMADA_INICIADA, TERCEIRO, Entrou);

    c.entrou(CHAMADA_INICIADA, TERCEIRO).await;

    assert!(c.midia().contains(&"sincronizar [8, 9]".to_owned()), "{:?}", c.midia());
    assert_eq!(c.fase(), FaseChamada::Ativa);
    assert!(acoes(&c).is_empty(), "o 54 não manda nada: {:?}", acoes(&c));
}

#[tokio::test(start_paused = true)]
async fn o_55_do_unico_outro_le_os_dados_e_sai_sem_esperar_o_52() {
    let c = Cena::montar();
    ativa_que_liguei(&c, &[OUTRO]).await;
    let leituras = c.remoto_com("dados").len();
    c.remoto.mudar_status(CHAMADA_INICIADA, OUTRO, Saiu);

    c.saiu(CHAMADA_INICIADA, OUTRO).await;

    assert!(c.remoto_com("dados").len() > leituras, "o GET /chamada/dados");
    assert!(c.midia().contains(&"desconectar 8".to_owned()));
    assert_eq!(acoes(&c), ["sair 10"]);
    assert_eq!(c.fase(), FaseChamada::Inativo);
}

#[tokio::test(start_paused = true)]
async fn o_55_em_grupo_com_alguem_que_entrou_so_solta_quem_saiu() {
    let c = Cena::montar();
    ativa_que_liguei(&c, &[OUTRO, TERCEIRO]).await;
    c.remoto.mudar_status(CHAMADA_INICIADA, TERCEIRO, Entrou);
    c.entrou(CHAMADA_INICIADA, TERCEIRO).await;
    c.remoto.mudar_status(CHAMADA_INICIADA, TERCEIRO, Saiu);

    c.saiu(CHAMADA_INICIADA, TERCEIRO).await;

    assert!(c.midia().contains(&"desconectar 9".to_owned()));
    assert_eq!(c.fase(), FaseChamada::Ativa);
    assert!(acoes(&c).is_empty(), "{:?}", acoes(&c));
}

/// S11: o terceiro ainda toca (pendente), mas ninguém mais "Entrou": a chamada acabou para mim.
#[tokio::test(start_paused = true)]
async fn o_55_em_grupo_sem_mais_ninguem_que_entrou_sai_mesmo_com_alguem_tocando() {
    let c = Cena::montar();
    ativa_que_liguei(&c, &[OUTRO, TERCEIRO]).await;
    c.remoto.mudar_status(CHAMADA_INICIADA, OUTRO, Saiu);

    c.saiu(CHAMADA_INICIADA, OUTRO).await;

    assert_eq!(acoes(&c), ["sair 10"]);
    assert_eq!(c.fase(), FaseChamada::Inativo);
}

#[tokio::test(start_paused = true)]
async fn o_53_do_outro_numa_1_1_ativa_encerra() {
    let c = Cena::montar();
    ativa_que_liguei(&c, &[OUTRO]).await;
    c.remoto.mudar_status(CHAMADA_INICIADA, OUTRO, Recusou);

    c.recusou(CHAMADA_INICIADA, OUTRO).await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(acoes(&c), ["sair 10"]);
    assert_eq!(c.toque.tocando(), None);
}

#[tokio::test(start_paused = true)]
async fn o_52_na_ativa_encerra_sem_avisar_o_servidor() {
    let c = Cena::montar();
    ativa_que_liguei(&c, &[OUTRO]).await;

    c.finalizada(CHAMADA_INICIADA).await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert!(acoes(&c).is_empty(), "{:?}", acoes(&c));
    assert_eq!(c.ativa(), Some(false), "a regra D14 volta");
}

#[tokio::test(start_paused = true)]
async fn na_ativa_os_dados_vem_a_cada_4_s_e_param_no_fim() {
    let c = Cena::montar();
    ativa_que_liguei(&c, &[OUTRO]).await;
    // As retentativas do 54 (1 s e 2 s depois) passam antes.
    c.passar(Duration::from_secs(10)).await;
    let antes = c.remoto_com("dados").len();

    assert_eq!(INTERVALO_MONITOR, Duration::from_secs(4));
    c.passar(INTERVALO_MONITOR * 3).await;
    assert_eq!(c.remoto_com("dados").len(), antes + 3, "uma leitura a cada 4 s");

    c.finalizada(CHAMADA_INICIADA).await;
    let no_fim = c.remoto_com("dados").len();
    c.passar(Duration::from_secs(60)).await;
    assert_eq!(
        c.remoto_com("dados").len(),
        no_fim,
        "sem a chamada, o temporizador parou"
    );
}

#[tokio::test(start_paused = true)]
async fn sem_chamada_e_tocando_nenhum_temporizador_vai_ao_servidor() {
    let c = Cena::montar();
    c.passar(Duration::from_secs(60)).await;
    assert!(c.remoto().is_empty(), "sem chamada: {:?}", c.remoto());

    // Tocando, só os dados do 51; nada a cada 4 s até os 45 s.
    c.tocando_do_outro().await;
    c.passar(TEMPO_TOCANDO - Duration::from_secs(1)).await;
    assert_eq!(c.remoto(), ["dados 20"]);
    c.g.recusar();
    rodar().await;
    c.passar(Duration::from_secs(60)).await;
    assert_eq!(c.remoto(), ["dados 20", "recusar 20"]);
}
