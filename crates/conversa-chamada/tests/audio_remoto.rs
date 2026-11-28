//! O áudio dos outros na chamada (TODO 6.14, FC-713, CHA-23; o `audiosRemotos` do web, que vive na
//! store, e não nas janelas): ele toca na mídia, no núcleo, e só o gerenciador mexe nele. Com a
//! mídia falsa e o tempo pausado do `tokio`:
//! - **independe da janela:** com a chamada ativa, as voltas do monitor e o tempo passando não
//!   calam, não soltam e não encerram nada; a janela só é fechada no fim da chamada (e as janelas
//!   nem são uma entrada do gerenciador: minimizar, esconder e a bandeja ficam na tela, no teste do
//!   app `controles_da_chamada.rs`);
//! - **o som desligado vale para quem entra depois:** o gerenciador não liga o som sozinho quando
//!   alguém entra (a mídia guarda o mudo para as assinaturas novas, no `conversa-webrtc`);
//! - **o áudio de mensagem para ao entrar** (6.14, 4.8): liguei, ou atendi, uma vez por chamada;
//!   tocando, recusar e perder não o param.
//!
//! Nada toca, nada abre o microfone, nada vai a um servidor.

mod comum;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use comum::*;
use conversa_chamada::{FaseChamada, INTERVALO_MONITOR, TEMPO_TOCANDO};
use conversa_modelo::chamada::StatusParticipante::{Entrou, Pendente};
use conversa_modelo::chamada::{StatusChamada, TipoChamada};

/// Quantas vezes o gerenciador avisou que entrei numa chamada.
fn contar_as_entradas(c: &Cena) -> Arc<AtomicUsize> {
    let vezes = Arc::new(AtomicUsize::new(0));
    let contador = Arc::clone(&vezes);
    c.g.ao_entrar_na_chamada(move || {
        contador.fetch_add(1, Ordering::SeqCst);
    });
    vezes
}

#[tokio::test(start_paused = true)]
async fn na_ativa_o_tempo_e_o_monitor_nao_calam_nem_soltam_o_audio_dos_outros() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    c.diario.limpar();

    c.passar(INTERVALO_MONITOR * 5 + Duration::from_millis(100)).await;

    let midia = c.midia();
    assert!(
        midia.iter().all(|l| l.starts_with("sincronizar")),
        "só as voltas do monitor, que mantêm quem está assinado: {midia:?}"
    );
    assert!(!midia.is_empty(), "o monitor continua assinando");
    assert!(
        midia.iter().all(|l| l == "sincronizar [8]"),
        "o Outro continua assinado: {midia:?}"
    );
    assert!(c.diario.de("janelas").is_empty(), "nenhuma janela fechada no meio");
    assert_eq!(c.fase(), FaseChamada::Ativa);
    assert!(c.atual().som_ligado);
}

#[tokio::test(start_paused = true)]
async fn o_som_desligado_nao_volta_sozinho_quando_alguem_entra() {
    let c = Cena::montar();
    c.ativa_recebida(vec![p(OUTRO, Entrou), p(TERCEIRO, Pendente)]).await;
    c.g.alternar_som();
    rodar().await;
    c.diario.limpar();

    c.remoto.mudar_status(RECEBIDA, TERCEIRO, Entrou);
    c.entrou(RECEBIDA, TERCEIRO).await;
    c.passar(INTERVALO_MONITOR + Duration::from_millis(100)).await;

    assert!(
        c.midia().contains(&"sincronizar [8, 9]".to_owned()),
        "quem entrou foi assinado: {:?}",
        c.midia()
    );
    assert!(
        c.midia_com("som").is_empty(),
        "o mudo fica com a mídia, para as assinaturas novas também: {:?}",
        c.midia()
    );
    assert!(!c.atual().som_ligado);
}

#[tokio::test(start_paused = true)]
async fn o_fim_da_chamada_fecha_a_janela_depois_de_encerrar_a_midia() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    c.diario.limpar();

    c.g.desligar();
    rodar().await;

    let linhas = c.diario.linhas();
    let encerrar = linhas
        .iter()
        .position(|l| l == "midia: encerrar")
        .expect("a mídia encerrou");
    let janela = linhas
        .iter()
        .position(|l| l.starts_with("janelas: fechar"))
        .expect("a janela fechou");
    assert!(encerrar < janela, "{linhas:?}");
}

// --- O áudio de mensagem ao entrar (6.14, 4.8) ---

#[tokio::test(start_paused = true)]
async fn atender_avisa_que_entrei_uma_vez_e_tocando_nao() {
    let c = Cena::montar();
    let vezes = contar_as_entradas(&c);

    c.tocando_do_outro().await;
    assert_eq!(vezes.load(Ordering::SeqCst), 0, "tocando, o áudio de mensagem segue");

    c.g.atender(false);
    rodar().await;
    c.remoto.mudar_status(RECEBIDA, EU, Entrou);
    assert_eq!(c.fase(), FaseChamada::Ativa);
    c.passar(INTERVALO_MONITOR * 2).await;
    assert_eq!(vezes.load(Ordering::SeqCst), 1, "uma vez por chamada");

    c.g.desligar();
    rodar().await;
    c.passar(Duration::from_secs(5)).await;
    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(vezes.load(Ordering::SeqCst), 1, "sair não é entrar");
}

#[tokio::test(start_paused = true)]
async fn ligar_avisa_que_entrei_e_a_proxima_chamada_avisa_de_novo() {
    let c = Cena::montar();
    let vezes = contar_as_entradas(&c);

    c.ligando(&[OUTRO]).await;
    assert_eq!(vezes.load(Ordering::SeqCst), 1, "liguei: já chamando");

    c.g.desligar();
    rodar().await;
    c.passar(Duration::from_secs(5)).await;
    assert_eq!(c.fase(), FaseChamada::Inativo);

    c.ligando(&[OUTRO]).await;
    assert_eq!(vezes.load(Ordering::SeqCst), 2);
}

#[tokio::test(start_paused = true)]
async fn recusar_e_deixar_passar_nao_param_o_audio_de_mensagem() {
    let c = Cena::montar();
    let vezes = contar_as_entradas(&c);

    c.tocando_do_outro().await;
    c.g.recusar();
    rodar().await;
    assert_eq!(c.fase(), FaseChamada::Inativo);

    c.remoto.definir_dados(chamada(
        21,
        TipoChamada::Audio,
        vec![p(OUTRO, Entrou), p(EU, Pendente)],
        StatusChamada::Pendente,
        OUTRO,
    ));
    c.recebida(21, OUTRO).await;
    c.passar(TEMPO_TOCANDO + Duration::from_secs(1)).await;
    assert_eq!(c.fase(), FaseChamada::Inativo, "perdida");

    assert_eq!(vezes.load(Ordering::SeqCst), 0);
}
