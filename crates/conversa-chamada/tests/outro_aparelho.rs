//! Atendida ou recusada em outro aparelho (TODO 6.10, FC-709, CHA-07): o servidor manda o 53 e o
//! 54 também a quem recusou ou atendeu (doc 01 §9.2), e com o meu id, enquanto toca aqui, é o
//! celular ou o web que decidiu. Este aparelho para de tocar e volta a `Inativo`, **sem REST** e
//! **sem publicar** (S48: a publicação daqui derrubaria a do aparelho que atendeu). O servidor não
//! diz qual aparelho foi (S62).
//!
//! No tempo pausado do `tokio`, com os falsos: nada toca, nada vai a um servidor.

mod comum;

use comum::*;
use conversa_chamada::falsos::CHAMADA_INICIADA;
use conversa_chamada::{FaseChamada, TEMPO_TOCANDO};
use conversa_modelo::chamada::StatusParticipante::{Entrou, Pendente};
use conversa_modelo::chamada::{StatusChamada, TipoChamada};
use std::time::Duration;

/// Parou de tocar sem nada ir ao servidor além dos dados, e sem a mídia.
fn parou_sem_rest_nem_midia(c: &Cena) {
    assert_eq!(c.atual(), conversa_chamada::EstadoChamada::default());
    assert_eq!(c.remoto(), ["dados 20"], "sem REST");
    assert!(c.midia_com("abrir").is_empty(), "sem abrir o microfone nem a câmera");
    assert!(c.midia_com("publicar").is_empty(), "sem publicar (S48)");
    assert_eq!(c.toque.tocando(), None);
    assert_eq!(c.diario.de("toasts"), ["fechar"]);
    assert_eq!(c.diario.de("janelas"), ["fechar (fase recebendo)"]);
    assert_eq!(c.ativa(), Some(false), "a regra D14 volta a valer");
}

#[tokio::test(start_paused = true)]
async fn atendida_no_celular_54_com_o_meu_id_para_de_tocar() {
    let c = Cena::montar();
    c.tocando(TipoChamada::Video, vec![p(OUTRO, Entrou)]).await;

    c.entrou(RECEBIDA, EU).await;

    parou_sem_rest_nem_midia(&c);
}

#[tokio::test(start_paused = true)]
async fn recusada_no_web_53_com_o_meu_id_para_de_tocar() {
    let c = Cena::montar();
    c.tocando_do_outro().await;

    c.recusou(RECEBIDA, EU).await;

    parou_sem_rest_nem_midia(&c);
}

#[tokio::test(start_paused = true)]
async fn com_os_dados_a_caminho_o_54_com_o_meu_id_para_antes_de_tocar() {
    let c = Cena::montar();
    c.remoto.definir_dados(chamada(
        RECEBIDA,
        TipoChamada::Audio,
        vec![p(OUTRO, Entrou), p(EU, Pendente)],
        StatusChamada::Pendente,
        OUTRO,
    ));
    c.remoto.portao_dados.fechar();
    c.recebida(RECEBIDA, OUTRO).await;
    assert_eq!(c.fase(), FaseChamada::Recebendo);

    c.entrou(RECEBIDA, EU).await;
    assert_eq!(c.fase(), FaseChamada::Inativo);
    // Os dados chegam depois: a resposta é de antes (a geração mudou), e nada toca.
    c.remoto.portao_dados.abrir();
    rodar().await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert!(
        c.diario.de("toque").iter().all(|l| !l.starts_with("tocar")),
        "{:?}",
        c.diario.de("toque")
    );
    assert_eq!(c.remoto(), ["dados 20"]);
}

#[tokio::test(start_paused = true)]
async fn depois_de_atendida_em_outro_aparelho_os_45_s_nao_recusam_e_o_51_repetido_nao_toca() {
    let c = Cena::montar();
    c.tocando_do_outro().await;
    c.entrou(RECEBIDA, EU).await;

    c.passar(TEMPO_TOCANDO + Duration::from_secs(1)).await;
    c.recebida(RECEBIDA, OUTRO).await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert!(c.remoto_com("recusar").is_empty(), "{:?}", c.remoto());
    assert!(c.midia_com("abrir").is_empty() && c.midia_com("publicar").is_empty());
}

#[tokio::test(start_paused = true)]
async fn o_54_com_o_meu_id_de_outra_chamada_nao_para_a_que_toca() {
    let c = Cena::montar();
    c.tocando_do_outro().await;

    c.entrou(99, EU).await;
    c.recusou(99, EU).await;

    assert!(c.atual().tocando());
    assert_eq!(c.remoto(), ["dados 20"]);
}

#[tokio::test(start_paused = true)]
async fn o_54_com_o_meu_id_depois_que_atendi_aqui_e_o_meu_e_nao_derruba() {
    let c = Cena::montar();
    c.tocando_do_outro().await;
    c.remoto.portao_entrar.fechar();
    c.g.atender(false);
    rodar().await;
    assert_eq!(c.fase(), FaseChamada::Conectando);

    // O 54 do meu próprio `entrar` volta pelo socket.
    c.entrou(RECEBIDA, EU).await;
    assert_eq!(c.fase(), FaseChamada::Conectando);
    c.remoto.portao_entrar.abrir();
    rodar().await;
    assert_eq!(c.fase(), FaseChamada::Ativa);

    // Ativa: o 54 e o 53 com o meu id também não mudam nada.
    c.entrou(RECEBIDA, EU).await;
    c.recusou(RECEBIDA, EU).await;
    assert_eq!(c.fase(), FaseChamada::Ativa);
    assert!(c.remoto_com("sair").is_empty());
}

#[tokio::test(start_paused = true)]
async fn chamando_o_53_e_o_54_com_o_meu_id_nao_mexem_na_chamada_que_fiz() {
    let c = Cena::montar();
    c.ligando(&[OUTRO]).await;

    c.entrou(CHAMADA_INICIADA, EU).await;
    c.recusou(CHAMADA_INICIADA, EU).await;

    assert_eq!(c.fase(), FaseChamada::Chamando);
    assert!(c.remoto_com("cancelar").is_empty());
}
