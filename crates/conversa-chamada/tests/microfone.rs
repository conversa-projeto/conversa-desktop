//! O microfone sem som na chamada (registro `2026-11-28-62`): o gerenciador lê o áudio que a
//! publicação manda (a mídia falsa diz o nível que o teste quer) e liga o
//! `EstadoChamada::microfone_sem_som` depois de 5 s seguidos sem som, com o microfone ligado; o
//! mudo de propósito não avisa, e o som que volta tira o aviso. O microfone que não abre ao
//! atender liga o `microfone_falhou`. No tempo pausado: nada abre o microfone.

mod comum;

use std::time::Duration;

use comum::*;
use conversa_chamada::{AudioDoMicrofone, MidiaLocal, SEM_SOM_POR};

/// O que as estatísticas dizem: o nível e a energia acumulada, com o `media-source`.
fn audio(nivel: f64, energia_total: f64) -> Option<AudioDoMicrofone> {
    Some(AudioDoMicrofone {
        com_fonte: true,
        nivel,
        energia_total,
        pacotes: 100,
        bytes: 8_000,
    })
}

#[tokio::test(start_paused = true)]
async fn o_nivel_zero_por_5_s_com_o_microfone_ligado_avisa_e_o_som_que_volta_tira() {
    let c = Cena::montar();
    c.midia.configurar(|m| m.audio = audio(0.0, 0.0));
    c.ativa_com_o_outro().await;
    assert!(c.atual().microfone_ligado);

    c.passar(SEM_SOM_POR - Duration::from_millis(500)).await;
    assert!(!c.atual().microfone_sem_som, "ainda não: menos de 5 s");
    c.passar(Duration::from_secs(2)).await;
    assert!(c.atual().microfone_sem_som, "5 s sem som: avisa");
    assert!(c.atual().resumo_para_registro().contains("o microfone sem som"));

    // O som volta: a energia cresce.
    c.midia.configurar(|m| m.audio = audio(0.05, 0.3));
    c.passar(Duration::from_millis(1_100)).await;
    assert!(!c.atual().microfone_sem_som, "o som voltou: o aviso some");
}

#[tokio::test(start_paused = true)]
async fn o_mudo_de_proposito_nunca_avisa_e_tira_o_aviso_na_hora() {
    let c = Cena::montar();
    c.midia.configurar(|m| m.audio = audio(0.0, 0.0));
    c.ativa_com_o_outro().await;
    c.passar(SEM_SOM_POR + Duration::from_secs(1)).await;
    assert!(c.atual().microfone_sem_som);

    c.g.alternar_microfone();
    rodar().await;
    assert!(!c.atual().microfone_ligado);
    assert!(!c.atual().microfone_sem_som, "mudo: o aviso sai na hora");
    c.passar(SEM_SOM_POR * 3).await;
    assert!(!c.atual().microfone_sem_som, "mudo, sem som nenhum: não avisa");

    // Ligado de novo, ainda sem som: a conta recomeça.
    c.g.alternar_microfone();
    rodar().await;
    c.passar(Duration::from_secs(2)).await;
    assert!(!c.atual().microfone_sem_som, "a conta recomeçou");
    c.passar(SEM_SOM_POR).await;
    assert!(c.atual().microfone_sem_som);
}

#[tokio::test(start_paused = true)]
async fn sem_as_estatisticas_nao_avisa() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    c.passar(SEM_SOM_POR * 3).await;
    assert!(!c.atual().microfone_sem_som, "a mídia não sabe dizer: nada de aviso");
}

#[tokio::test(start_paused = true)]
async fn o_microfone_que_nao_abre_ao_atender_fica_avisado() {
    let c = Cena::montar();
    c.midia.configurar(|m| m.local = MidiaLocal::Nenhuma);
    c.ativa_com_o_outro().await;

    let atual = c.atual();
    assert_eq!(atual.midia_local, MidiaLocal::Nenhuma);
    assert!(atual.microfone_falhou, "a janela avisa que o microfone não abriu");
    assert!(atual.resumo_para_registro().contains("o microfone não abriu"));
    c.passar(SEM_SOM_POR * 2).await;
    assert!(!c.atual().microfone_sem_som, "sem microfone, o outro aviso não entra");
}
