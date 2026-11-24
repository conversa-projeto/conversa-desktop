//! "Chamar de novo" precisa tocar (TODO 6.20, FC-724, CHA-25; doc 01 §9.14, doc 02 §4.3; K
//! `GerenciadorChamadas.kt` `chamadoDeNovo`), no tempo pausado do `tokio`: o 51 de uma chamada que
//! este computador já recusou ou deixou passar lê os dados (`GET /chamada/dados`) e toca se o meu
//! status voltou a pendente, com o `recusou_em` preenchido e a chamada em andamento. A chamada
//! encerrada pelo 52 nem consulta.
//!
//! Os 3 testes do Kotlin (o "Chamar de novo" depois de recusar, o 51 repetido sem a recusa no
//! servidor e a chamada que já acabou) estão no `gerenciador.rs` desde a 6.2, com os mesmos nomes;
//! aqui, os outros jeitos de a chamada ter ficado para trás, a encerrada no servidor que se
//! resolve com uma leitura só e a recusada de novo.

mod comum;

use std::time::Duration;

use comum::*;
use conversa_chamada::{FaseChamada, TEMPO_TOCANDO};
use conversa_modelo::chamada::StatusParticipante::{Entrou, Pendente};
use conversa_modelo::chamada::{StatusChamada, TipoChamada};

const UM_INSTANTE: Duration = Duration::from_millis(1);

/// O outro tocou em "Chamar de novo": eu pendente outra vez, com a recusa de antes registrada
/// (o `nao_atendeu` também é recusa no servidor), e a chamada em andamento.
fn chamado_de_novo(c: &Cena) {
    let mut dados = c.remoto.dados_de(RECEBIDA).expect("os dados da chamada");
    dados.status = StatusChamada::EmAndamento;
    for eu in dados.participantes.iter_mut().filter(|p| p.usuario_id == EU) {
        eu.status = Pendente;
        eu.recusou_em = Some(INICIO);
    }
    c.remoto.definir_dados(dados);
}

#[tokio::test(start_paused = true)]
async fn a_que_tocou_45_s_sem_ninguem_e_chamada_de_novo_toca() {
    let c = Cena::montar();
    c.tocando_do_outro().await;
    c.passar(TEMPO_TOCANDO + UM_INSTANTE).await;
    assert_eq!(c.remoto_com("recusar"), ["recusar 20 nao_atendeu"]);
    assert_eq!(c.fase(), FaseChamada::Inativo);

    chamado_de_novo(&c);
    c.recebida(RECEBIDA, OUTRO).await;

    assert!(c.atual().tocando(), "{:?}", c.atual());
    assert_eq!(c.atual().chamada_id, Some(RECEBIDA));
}

#[tokio::test(start_paused = true)]
async fn a_pendente_velha_que_ficou_perdida_e_chamada_de_novo_toca() {
    let c = Cena::montar();
    c.remoto.definir_dados(chamada(
        RECEBIDA,
        TipoChamada::Audio,
        vec![p(OUTRO, Entrou), p(EU, Pendente)],
        StatusChamada::EmAndamento,
        OUTRO,
    ));
    // A pendente com mais de 25 s vira perdida, sem tocar e sem recusar (6.11).
    c.sincronizou(vec![pendente(RECEBIDA, INICIO - time::Duration::seconds(30))])
        .await;
    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert!(c.remoto_com("recusar").is_empty());

    // Outro aparelho deixou passar os 30 s e recusou como não atendida; o outro chamou de novo.
    chamado_de_novo(&c);
    c.recebida(RECEBIDA, OUTRO).await;

    assert!(c.atual().tocando(), "{:?}", c.atual());
}

#[tokio::test(start_paused = true)]
async fn a_encerrada_pelo_52_nem_consulta_os_dados() {
    let c = Cena::montar();
    c.tocando_do_outro().await;
    c.finalizada(RECEBIDA).await;
    assert_eq!(c.fase(), FaseChamada::Inativo);
    let leituras = c.remoto_com("dados").len();

    chamado_de_novo(&c);
    c.recebida(RECEBIDA, OUTRO).await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(c.remoto_com("dados").len(), leituras, "nem o GET /chamada/dados");
}

/// A que acabou no servidor (sem o 52 aqui) com o meu status de "chamado de novo": a leitura do
/// "Chamar de novo" basta para não tocar; a chamada nem chega a abrir para ler os dados outra vez.
#[tokio::test(start_paused = true)]
async fn a_que_acabou_no_servidor_le_os_dados_uma_vez_so() {
    let c = Cena::montar();
    c.tocando_do_outro().await;
    c.g.recusar();
    rodar().await;
    chamado_de_novo(&c);
    let mut acabou = c.remoto.dados_de(RECEBIDA).expect("os dados da chamada");
    acabou.status = StatusChamada::Encerrada;
    c.remoto.definir_dados(acabou);
    let leituras = c.remoto_com("dados").len();

    c.recebida(RECEBIDA, OUTRO).await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(
        c.remoto_com("dados").len(),
        leituras + 1,
        "uma leitura, a do \"Chamar de novo\""
    );
}

#[tokio::test(start_paused = true)]
async fn chamada_de_novo_e_recusada_outra_vez_e_um_recusar_por_vez() {
    let c = Cena::montar();
    c.tocando_do_outro().await;
    c.g.recusar();
    rodar().await;
    chamado_de_novo(&c);
    c.recebida(RECEBIDA, OUTRO).await;
    assert!(c.atual().tocando());

    c.g.recusar();
    c.g.recusar();
    rodar().await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(
        c.remoto_com("recusar"),
        ["recusar 20", "recusar 20"],
        "um por vez que tocou"
    );
}
