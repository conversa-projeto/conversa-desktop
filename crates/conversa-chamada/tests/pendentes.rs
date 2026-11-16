//! As chamadas pendentes (TODO 6.11, FC-710, CHA-08): a lista do `GET /chamadas/pendentes` que a
//! sincronização busca ao conectar, ao reconectar, ao voltar da suspensão e no *polling* da regra
//! D14 (o `SyncManager::chamadas_pendentes` do núcleo, a `PecasDaChamada::pendentes`) chega ao
//! gerenciador sozinha. A pendente com até 25 s toca, se a pessoa está no computador; a mais velha
//! vira perdida **sem recusar** (o web recusa; o desktop não, para não cortar o toque do celular:
//! E1, o contorno da S44) e não toca mais, nem pelo 51 atrasado.
//!
//! No tempo pausado do `tokio`, com os falsos: nada toca, nada vai a um servidor.

mod comum;

use std::time::Duration;

use comum::*;
use conversa_chamada::{FaseChamada, IDADE_MAXIMA_PENDENTE, Toque};
use conversa_modelo::chamada::StatusParticipante::{Entrou, Pendente};
use conversa_modelo::chamada::{ChamadaPendente, StatusChamada, TipoChamada};
use conversa_modelo::conexao::MotivoDoFechamento;

const UM_INSTANTE: Duration = Duration::from_millis(1);

fn segundos(s: u64) -> Duration {
    Duration::from_secs(s)
}

/// Os dados da recebida do Outro (8), comigo tocando.
fn dados_da_recebida(c: &Cena) {
    c.remoto.definir_dados(chamada(
        RECEBIDA,
        TipoChamada::Audio,
        vec![p(OUTRO, Entrou), p(EU, Pendente)],
        StatusChamada::Pendente,
        OUTRO,
    ));
}

/// Tocando a recebida, sem nada além dos dados no servidor.
fn tocando_so_pelos_dados(c: &Cena) {
    assert!(c.atual().tocando(), "{:?}", c.atual());
    assert_eq!(c.atual().chamada_id, Some(RECEBIDA));
    assert_eq!(c.toque.tocando(), Some(Toque::Recebida));
    assert_eq!(c.remoto(), ["dados 20"]);
}

/// Nada tocou e nada foi ao servidor (nem os dados, nem o `recusar`).
fn nada_aconteceu(c: &Cena) {
    assert_eq!(c.fase(), FaseChamada::Inativo, "{:?}", c.atual());
    assert_eq!(c.toque.tocando(), None);
    assert!(c.remoto().is_empty(), "{:?}", c.remoto());
}

/// O 51 atrasado da perdida: o gerenciador só olha nos dados se foi um "Chamar de novo" (6.2) e,
/// como não foi, não toca nem recusa.
async fn o_51_atrasado_nao_toca(c: &Cena) {
    c.recebida(RECEBIDA, OUTRO).await;
    assert_eq!(c.fase(), FaseChamada::Inativo, "{:?}", c.atual());
    assert_eq!(c.toque.tocando(), None);
    assert_eq!(
        c.remoto(),
        ["dados 20"],
        "só os dados do \"Chamar de novo\", sem recusar"
    );
}

#[tokio::test(start_paused = true)]
async fn a_lista_da_sincronizacao_chega_sozinha_e_a_pendente_nova_toca() {
    let c = Cena::montar();
    dados_da_recebida(&c);

    c.sincronizou(vec![pendente(RECEBIDA, INICIO)]).await;

    tocando_so_pelos_dados(&c);
}

#[tokio::test(start_paused = true)]
async fn a_mesma_lista_de_novo_nao_toca_duas_vezes() {
    let c = Cena::montar();
    dados_da_recebida(&c);
    c.sincronizou(vec![pendente(RECEBIDA, INICIO)]).await;

    // O `Estado` da sincronização avisa a cada busca, mesmo com a lista igual.
    c.passar(segundos(8)).await;
    c.sincronizou(vec![pendente(RECEBIDA, INICIO)]).await;

    tocando_so_pelos_dados(&c);
}

#[tokio::test(start_paused = true)]
async fn com_25_s_a_pendente_ainda_toca() {
    assert_eq!(IDADE_MAXIMA_PENDENTE, time::Duration::seconds(25));
    let c = Cena::montar();
    dados_da_recebida(&c);
    c.passar(segundos(25)).await;

    c.sincronizou(vec![pendente(RECEBIDA, INICIO)]).await;

    tocando_so_pelos_dados(&c);
}

#[tokio::test(start_paused = true)]
async fn com_mais_de_25_s_vira_perdida_sem_recusar_e_o_51_atrasado_nao_toca() {
    let c = Cena::montar();
    dados_da_recebida(&c);
    c.passar(segundos(25) + UM_INSTANTE).await;

    c.sincronizou(vec![pendente(RECEBIDA, INICIO)]).await;
    nada_aconteceu(&c);

    // Lembrada como perdida: nem a próxima busca nem o 51 atrasado tocam.
    c.sincronizou(vec![pendente(RECEBIDA, INICIO)]).await;
    c.passar(segundos(60)).await;
    nada_aconteceu(&c);
    o_51_atrasado_nao_toca(&c).await;
}

#[tokio::test(start_paused = true)]
async fn a_idade_conta_da_hora_de_criacao_no_servidor() {
    let c = Cena::montar();
    dados_da_recebida(&c);
    c.sincronizou(vec![pendente(RECEBIDA, INICIO - time::Duration::seconds(30))])
        .await;
    nada_aconteceu(&c);

    let c = Cena::montar();
    dados_da_recebida(&c);
    c.sincronizou(vec![pendente(RECEBIDA, INICIO - time::Duration::seconds(10))])
        .await;
    tocando_so_pelos_dados(&c);
}

#[tokio::test(start_paused = true)]
async fn a_pendente_sem_a_hora_de_criacao_toca() {
    let c = Cena::montar();
    dados_da_recebida(&c);

    c.sincronizou(vec![ChamadaPendente {
        criado_em: None,
        ..pendente(RECEBIDA, INICIO)
    }])
    .await;

    tocando_so_pelos_dados(&c);
}

#[tokio::test(start_paused = true)]
async fn voltando_da_suspensao_em_10_s_a_pendente_toca() {
    let c = Cena::montar();
    dados_da_recebida(&c);
    c.pessoa_longe(Some(MotivoDoFechamento::Suspenso)).await;
    // A busca com o socket fechado pela regra D14 (ou a última antes de suspender) acha a pendente.
    c.sincronizou(vec![pendente(RECEBIDA, INICIO)]).await;
    nada_aconteceu(&c);

    c.passar(segundos(10)).await;
    c.pessoa_longe(None).await;
    c.sincronizou(vec![pendente(RECEBIDA, INICIO)]).await;

    tocando_so_pelos_dados(&c);
}

#[tokio::test(start_paused = true)]
async fn voltando_da_suspensao_em_40_s_nao_toca_nem_recusa() {
    let c = Cena::montar();
    dados_da_recebida(&c);
    c.pessoa_longe(Some(MotivoDoFechamento::Suspenso)).await;

    c.passar(segundos(40)).await;
    c.pessoa_longe(None).await;
    c.sincronizou(vec![pendente(RECEBIDA, INICIO)]).await;
    nada_aconteceu(&c);
    o_51_atrasado_nao_toca(&c).await;
}

#[tokio::test(start_paused = true)]
async fn a_lista_de_antes_de_o_gerenciador_nascer_tambem_conta() {
    let c = Cena::montar_com_pendentes(Some(vec![pendente(RECEBIDA, INICIO)]));
    dados_da_recebida(&c);
    rodar().await;

    tocando_so_pelos_dados(&c);
}

#[tokio::test(start_paused = true)]
async fn a_lista_sem_a_que_toca_e_o_fim_da_sessao_nao_param_o_toque() {
    let c = Cena::montar();
    dados_da_recebida(&c);
    c.sincronizou(vec![pendente(RECEBIDA, INICIO)]).await;

    // Quem para é o 52, o 53/54 ou o tempo, não a lista.
    c.sincronizou(Vec::new()).await;
    c.pendentes.send_replace(None);
    rodar().await;

    tocando_so_pelos_dados(&c);
}

#[tokio::test(start_paused = true)]
async fn sem_o_gerenciador_ninguem_ouve_a_lista() {
    let c = Cena::montar();
    assert_eq!(c.pendentes.receiver_count(), 1, "o gerenciador ouve a sincronização");
    let Cena { g, pendentes, .. } = c;

    drop(g);
    rodar().await;

    assert_eq!(pendentes.receiver_count(), 0, "a tarefa das pendentes acabou com ele");
}
