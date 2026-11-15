//! O ocupado (TODO 6.9, FC-708, CHA-06; ≈ o `onChamadaRecebida` do web e do Kotlin), as três
//! regras do 51:
//! - o 51 de outra chamada durante uma chamada (chamando, tocando, conectando, ativa ou
//!   encerrando, e também enquanto os dados da que vai tocar estão a caminho) recusa como "não
//!   atendeu", uma vez só, sem tocar, sem buscar os dados dela e sem mexer na chamada de agora;
//! - o 51 da chamada em que estou (alguém foi posto nela) só sincroniza;
//! - o 51 repetido não muda nada.
//!
//! No tempo pausado do `tokio`, com os falsos: nada toca, nada vai a um servidor.

mod comum;

use comum::*;
use conversa_chamada::falsos::CHAMADA_INICIADA;
use conversa_chamada::{EstadoChamada, FaseChamada, Toque};
use conversa_modelo::chamada::StatusParticipante::{Entrou, Pendente};
use conversa_modelo::chamada::{StatusChamada, TipoChamada};

/// A outra chamada, que liga no meio.
const OUTRA: i64 = 99;

/// O que muda numa cena de ocupado: a outra recusada como "não atendeu", uma vez, e nada mais.
/// `antes` é o estado e as linhas do toque de antes do 51 da outra.
fn so_recusou_a_outra(c: &Cena, antes: &(EstadoChamada, Vec<String>), toque: Option<Toque>) {
    assert_eq!(c.remoto_com("recusar"), ["recusar 99 nao_atendeu"]);
    assert!(
        c.remoto_com("dados 99").is_empty(),
        "nem os dados da outra: {:?}",
        c.remoto()
    );
    assert_eq!(c.atual(), antes.0, "a chamada de agora não muda");
    assert_eq!(c.toque.tocando(), toque, "o toque não muda");
    assert_eq!(c.diario.de("toque"), antes.1, "a outra não tocou");
}

// --- 1. O 51 de outra chamada durante uma chamada ---

#[tokio::test(start_paused = true)]
async fn chamando_o_51_de_outra_recusa_como_nao_atendeu_sem_tocar() {
    let c = Cena::montar();
    c.ligando(&[OUTRO]).await;
    let antes = (c.atual(), c.diario.de("toque"));

    c.recebida(OUTRA, TERCEIRO).await;

    so_recusou_a_outra(&c, &antes, Some(Toque::Chamando));
    assert_eq!(antes.0.chamada_id, Some(CHAMADA_INICIADA));
}

#[tokio::test(start_paused = true)]
async fn tocando_o_51_de_outra_recusa_a_segunda_e_a_primeira_continua_tocando() {
    let c = Cena::montar();
    c.tocando_do_outro().await;
    let antes = (c.atual(), c.diario.de("toque"));

    c.recebida(OUTRA, TERCEIRO).await;

    so_recusou_a_outra(&c, &antes, Some(Toque::Recebida));
    assert_eq!(c.diario.de("toque"), ["tocar recebida"], "um toque só, o da primeira");
}

#[tokio::test(start_paused = true)]
async fn com_os_dados_da_primeira_a_caminho_o_51_de_outra_e_ocupado() {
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
    let antes = (c.atual(), c.diario.de("toque"));

    c.recebida(OUTRA, TERCEIRO).await;
    so_recusou_a_outra(&c, &antes, None);

    // Os dados da primeira chegam: ela toca, e a outra continua recusada.
    c.remoto.portao_dados.abrir();
    rodar().await;
    assert!(c.atual().tocando());
    assert_eq!(c.atual().chamada_id, Some(RECEBIDA));
    assert_eq!(c.remoto_com("recusar"), ["recusar 99 nao_atendeu"]);
}

#[tokio::test(start_paused = true)]
async fn conectando_o_51_de_outra_e_ocupado() {
    let c = Cena::montar();
    c.tocando_do_outro().await;
    c.remoto.portao_entrar.fechar();
    c.g.atender(false);
    rodar().await;
    assert_eq!(c.fase(), FaseChamada::Conectando);
    let antes = (c.atual(), c.diario.de("toque"));

    c.recebida(OUTRA, TERCEIRO).await;

    so_recusou_a_outra(&c, &antes, None);
    c.remoto.portao_entrar.abrir();
    rodar().await;
    assert_eq!(c.fase(), FaseChamada::Ativa, "a de agora segue");
}

#[tokio::test(start_paused = true)]
async fn ativa_o_51_de_outra_e_ocupado_e_a_chamada_segue() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    let antes = (c.atual(), c.diario.de("toque"));

    c.recebida(OUTRA, TERCEIRO).await;

    so_recusou_a_outra(&c, &antes, None);
    assert!(!c.midia().iter().any(|l| l.contains("99")), "a mídia não vê a outra");
}

#[tokio::test(start_paused = true)]
async fn encerrando_o_51_de_outra_ainda_e_ocupado() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    c.remoto.portao_sair.fechar();
    c.g.desligar();
    rodar().await;
    assert_eq!(c.fase(), FaseChamada::Encerrando);
    let antes = (c.atual(), c.diario.de("toque"));

    c.recebida(OUTRA, TERCEIRO).await;

    so_recusou_a_outra(&c, &antes, None);
}

#[tokio::test(start_paused = true)]
async fn o_51_ocupado_repetido_recusa_uma_vez_e_nao_toca_depois() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;

    c.recebida(OUTRA, TERCEIRO).await;
    c.recebida(OUTRA, TERCEIRO).await;
    assert_eq!(c.remoto_com("recusar"), ["recusar 99 nao_atendeu"]);

    // A de agora acaba; o 51 atrasado da outra não toca (ela já foi recusada).
    c.finalizada(RECEBIDA).await;
    c.recebida(OUTRA, TERCEIRO).await;
    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(c.remoto_com("recusar"), ["recusar 99 nao_atendeu"]);
}

#[tokio::test(start_paused = true)]
async fn livre_o_51_toca_normalmente() {
    let c = Cena::montar();

    c.tocando_do_outro().await;

    assert!(c.remoto_com("recusar").is_empty());
    assert_eq!(c.toque.tocando(), Some(Toque::Recebida));
}

// --- 2. O 51 da chamada em que estou só sincroniza ---

#[tokio::test(start_paused = true)]
async fn ativa_o_51_da_mesma_chamada_so_sincroniza_com_quem_foi_posto() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    let mut dados = c.remoto.dados_de(RECEBIDA).expect("dados");
    dados.participantes.push(p(TERCEIRO, Entrou));
    c.remoto.definir_dados(dados);

    c.recebida(RECEBIDA, OUTRO).await;

    assert!(c.remoto_com("recusar").is_empty());
    assert_eq!(c.remoto().last().map(String::as_str), Some("dados 20"));
    assert_eq!(c.midia().last().map(String::as_str), Some("sincronizar [8, 9]"));
    assert_eq!(c.fase(), FaseChamada::Ativa);
    assert_eq!(c.toque.tocando(), None, "não toca");
}

#[tokio::test(start_paused = true)]
async fn chamando_o_51_da_minha_chamada_tambem_so_sincroniza() {
    let c = Cena::montar();
    c.ligando(&[OUTRO]).await;
    let mut dados = c.remoto.dados_de(CHAMADA_INICIADA).expect("dados");
    dados.participantes.push(p(TERCEIRO, Pendente));
    c.remoto.definir_dados(dados);

    // O Outro pôs o Terceiro na chamada que eu fiz.
    c.recebida(CHAMADA_INICIADA, OUTRO).await;

    assert!(c.remoto_com("recusar").is_empty());
    assert!(c.remoto_com("cancelar").is_empty());
    assert_eq!(c.fase(), FaseChamada::Chamando);
    let ids: Vec<i64> = c
        .atual()
        .dados
        .expect("dados")
        .participantes
        .iter()
        .map(|p| p.usuario_id)
        .collect();
    assert!(ids.contains(&TERCEIRO), "os dados novos: {ids:?}");
    assert_eq!(c.toque.tocando(), Some(Toque::Chamando));
}

#[tokio::test(start_paused = true)]
async fn eu_mesmo_pus_alguem_em_outro_aparelho_e_o_51_nao_toca() {
    let c = Cena::montar();

    // O 51 que sai com o meu id: pus alguém numa chamada pelo celular, e este aparelho está livre.
    c.recebida(OUTRA, EU).await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert!(c.remoto().is_empty());
}

// --- 3. O 51 repetido não muda nada ---

#[tokio::test(start_paused = true)]
async fn tocando_o_51_repetido_nao_busca_os_dados_nem_toca_de_novo() {
    let c = Cena::montar();
    c.tocando_do_outro().await;
    let antes = c.atual();

    c.recebida(RECEBIDA, OUTRO).await;
    c.recebida(RECEBIDA, OUTRO).await;

    assert_eq!(c.remoto(), ["dados 20"]);
    assert_eq!(c.atual(), antes);
    assert_eq!(c.diario.de("toque"), ["tocar recebida"]);
}

#[tokio::test(start_paused = true)]
async fn o_51_repetido_com_os_dados_a_caminho_busca_uma_vez_so() {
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
    c.recebida(RECEBIDA, OUTRO).await;
    c.remoto.portao_dados.abrir();
    rodar().await;

    assert_eq!(c.remoto(), ["dados 20"]);
    assert!(c.atual().tocando());
    assert_eq!(c.diario.de("toque"), ["tocar recebida"]);
}

#[tokio::test(start_paused = true)]
async fn o_51_repetido_depois_de_atender_nao_volta_a_tocar() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    let toques = c.diario.de("toque");

    c.recebida(RECEBIDA, OUTRO).await;

    assert_eq!(c.fase(), FaseChamada::Ativa);
    assert_eq!(c.diario.de("toque"), toques);
    assert!(c.remoto_com("recusar").is_empty());
}

#[tokio::test(start_paused = true)]
async fn o_51_repetido_depois_de_recusar_nao_toca_nem_recusa_de_novo() {
    let c = Cena::montar();
    c.tocando_do_outro().await;
    c.g.recusar();
    rodar().await;

    c.recebida(RECEBIDA, OUTRO).await;
    c.recebida(RECEBIDA, OUTRO).await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(c.remoto_com("recusar"), ["recusar 20"]);
    let tocou = c.diario.de("toque").iter().filter(|l| l.starts_with("tocar")).count();
    assert_eq!(tocou, 1, "{:?}", c.diario.de("toque"));
    assert_eq!(c.toque.tocando(), None);
}
