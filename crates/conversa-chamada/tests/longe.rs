//! A chamada recebida com a pessoa longe do computador (TODO 6.7, FC-706; E1 do doc 07 §11, o
//! contorno da S44 do doc 08): a sessão do Windows bloqueada, sem entrada há 10 min ou o
//! computador suspenso (a `pessoa_longe` do núcleo, que segue a regra D14 da 2.17 sem contar a
//! chamada). Longe, o desktop **não toca nem recusa**: quem decide é o celular (o primeiro aparelho
//! a recusar derruba o toque de todos, pegadinha 119 do doc 01). Com a pessoa no computador, os
//! 45 s tocando recusam como "não atendeu".
//!
//! No tempo pausado do `tokio`, com os falsos: nada toca, nada vai a um servidor.

mod comum;

use std::time::Duration;

use comum::*;
use conversa_chamada::{FaseChamada, TEMPO_TOCANDO, Toque};
use conversa_modelo::chamada::StatusParticipante::{Entrou, Pendente};
use conversa_modelo::chamada::{StatusChamada, TipoChamada};
use conversa_modelo::conexao::MotivoDoFechamento;

const UM_INSTANTE: Duration = Duration::from_millis(1);
const MOTIVOS: [MotivoDoFechamento; 3] = [
    MotivoDoFechamento::SessaoBloqueada,
    MotivoDoFechamento::Longe,
    MotivoDoFechamento::Suspenso,
];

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

#[tokio::test(start_paused = true)]
async fn com_a_pessoa_longe_o_51_nao_toca_nem_recusa() {
    for motivo in MOTIVOS {
        let c = Cena::montar();
        dados_da_recebida(&c);
        c.pessoa_longe(Some(motivo)).await;

        c.recebida(RECEBIDA, OUTRO).await;
        assert_eq!(c.fase(), FaseChamada::Inativo, "{motivo:?}");
        c.passar(TEMPO_TOCANDO + segundos(1)).await;

        assert!(c.diario.linhas().is_empty(), "{motivo:?}: {:?}", c.diario.linhas());
        assert_eq!(c.ativa(), None, "{motivo:?}: a regra D14 continua fechando o socket");
    }
}

#[tokio::test(start_paused = true)]
async fn com_a_pessoa_longe_a_pendente_nova_nao_toca_e_na_volta_ainda_toca() {
    let c = Cena::montar();
    dados_da_recebida(&c);
    c.pessoa_longe(Some(MotivoDoFechamento::SessaoBloqueada)).await;

    // A busca de 30 s com o socket fechado pela regra acha a pendente.
    c.g.avaliar_pendentes(vec![pendente(RECEBIDA, INICIO)]);
    rodar().await;
    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert!(c.remoto().is_empty(), "{:?}", c.remoto());

    // Desbloqueou aos 10 s: a pendente (ainda nova) da ressincronização toca.
    c.passar(segundos(10)).await;
    c.pessoa_longe(None).await;
    c.g.avaliar_pendentes(vec![pendente(RECEBIDA, INICIO)]);
    rodar().await;

    assert!(c.atual().tocando(), "{:?}", c.atual());
    assert_eq!(c.toque.tocando(), Some(Toque::Recebida));
    assert_eq!(c.remoto(), ["dados 20"]);
}

#[tokio::test(start_paused = true)]
async fn a_pessoa_que_sai_enquanto_toca_para_o_toque_sem_recusar() {
    for motivo in MOTIVOS {
        let c = Cena::montar();
        c.tocando_do_outro().await;
        c.passar(segundos(10)).await;
        c.diario.limpar();

        c.pessoa_longe(Some(motivo)).await;

        assert_eq!(c.fase(), FaseChamada::Inativo, "{motivo:?}");
        assert_eq!(
            c.diario.linhas(),
            [
                "midia: apagar_os_recursos",
                "midia: encerrar",
                "toque: parar",
                "toasts: fechar",
                "janelas: fechar (fase recebendo)",
            ],
            "{motivo:?}: para sem nada ao servidor"
        );
        assert_eq!(
            c.ativa(),
            Some(false),
            "{motivo:?}: sem chamada, a regra D14 volta a valer"
        );
        c.passar(TEMPO_TOCANDO).await;
        assert!(c.remoto_com("recusar").is_empty(), "{motivo:?}: nem aos 45 s");
    }
}

#[tokio::test(start_paused = true)]
async fn a_que_parou_com_a_pessoa_longe_toca_de_novo_se_ela_volta_a_tempo() {
    let c = Cena::montar();
    c.tocando_do_outro().await;
    c.passar(segundos(5)).await;
    c.pessoa_longe(Some(MotivoDoFechamento::SessaoBloqueada)).await;
    assert_eq!(c.fase(), FaseChamada::Inativo);

    // Voltou aos 15 s: a ressincronização da conexão nova acha a pendente com 15 s.
    c.passar(segundos(10)).await;
    c.pessoa_longe(None).await;
    c.g.avaliar_pendentes(vec![pendente(RECEBIDA, INICIO)]);
    rodar().await;

    assert!(c.atual().tocando(), "a chamada não ficou lembrada: toca de novo");
    assert!(c.remoto_com("recusar").is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_pessoa_que_sai_com_os_dados_a_caminho_nao_chega_a_tocar() {
    let c = Cena::montar();
    dados_da_recebida(&c);
    c.remoto.portao_dados.fechar();
    c.recebida(RECEBIDA, OUTRO).await;
    assert_eq!(c.fase(), FaseChamada::Recebendo);

    c.pessoa_longe(Some(MotivoDoFechamento::Longe)).await;
    assert_eq!(c.fase(), FaseChamada::Inativo);
    c.remoto.portao_dados.abrir();
    rodar().await;

    assert_eq!(c.fase(), FaseChamada::Inativo, "os dados que chegam depois não tocam");
    assert_eq!(c.diario.de("toque"), ["parar"], "nunca tocou");
    assert!(c.remoto_com("recusar").is_empty());
}

#[tokio::test(start_paused = true)]
async fn depois_de_atender_a_pessoa_longe_nao_muda_nada() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    let antes = c.atual();
    c.diario.limpar();

    c.pessoa_longe(Some(MotivoDoFechamento::SessaoBloqueada)).await;
    c.passar(TEMPO_TOCANDO + segundos(1)).await;

    assert_eq!(c.fase(), FaseChamada::Ativa);
    assert_eq!(c.atual().chamada_id, antes.chamada_id);
    assert!(c.remoto_com("recusar").is_empty());
    assert!(c.remoto_com("sair").is_empty());
    assert_eq!(c.ativa(), Some(true), "a chamada segura o socket aberto");
}

#[tokio::test(start_paused = true)]
async fn ocupado_com_a_pessoa_longe_ainda_recusa_a_outra() {
    // Numa chamada, a outra que chega é recusada como "não atendeu" (6.9), mesmo com a sessão
    // bloqueada no meio da chamada: quem está em chamada não está longe para quem liga.
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    c.pessoa_longe(Some(MotivoDoFechamento::SessaoBloqueada)).await;

    c.recebida(99, TERCEIRO).await;

    assert_eq!(c.remoto_com("recusar"), ["recusar 99 nao_atendeu"]);
    assert_eq!(c.fase(), FaseChamada::Ativa);
}

#[tokio::test(start_paused = true)]
async fn com_a_pessoa_no_computador_45_s_tocando_recusam_como_nao_atendeu() {
    let c = Cena::montar();
    // Esteve longe e voltou antes de a chamada chegar.
    c.pessoa_longe(Some(MotivoDoFechamento::Longe)).await;
    c.pessoa_longe(None).await;
    c.tocando_do_outro().await;

    c.passar(TEMPO_TOCANDO - UM_INSTANTE).await;
    assert!(c.atual().tocando(), "até os 45 s, toca");
    c.passar(UM_INSTANTE * 2).await;

    assert_eq!(c.remoto_com("recusar"), ["recusar 20 nao_atendeu"]);
    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(c.toque.tocando(), None);
}
