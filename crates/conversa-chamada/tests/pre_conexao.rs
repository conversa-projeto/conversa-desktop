//! A chamada já conectada enquanto toca (TODO 6.23, FC-729, CHA-27; o protocolo do web, doc 03
//! §5.10, com a diferença E3 do desktop: a câmera nunca abre antes do clique), com a mídia falsa
//! no papel da que prepara a chamada (o `pre_conexao` ligado) e o tempo pausado do `tokio`:
//! - **tocando:** pré-assina, com o som dos outros desligado, quem já está; abre só o microfone,
//!   com a trilha desligada; publica mudo; nada vai ao servidor (continuo pendente);
//! - **atender:** só liga as trilhas (a voz sai no clique), sem publicar de novo; a câmera só abre
//!   agora; a publicação do toque a caminho é esperada, e a que falhou é refeita;
//! - **recusar, deixar passar, a desistência de quem ligou, a atendida em outro aparelho e a pessoa
//!   longe:** desfazem a pré-conexão (o `DELETE` e o `encerrar` da mídia);
//! - **quem está na chamada:** assina também quem ainda toca, de novo a cada volta do monitor, e
//!   solta quem recusou;
//! - **o `aguardando.mp3`:** ao entrar, e no 54 de quem atendeu a minha, até o primeiro áudio ou
//!   10 s; não toca com o áudio já chegando;
//! - sem a pré-conexão (a mídia do app hoje), nada disso acontece.
//!
//! Nada toca, nada abre o microfone, nada vai a um servidor.

mod comum;

use std::time::Duration;

use comum::*;
use conversa_chamada::falsos::CHAMADA_INICIADA;
use conversa_chamada::{
    ESPERA_CONEXAO, ESPERA_PUBLICAR_ANTES, Exibicao, FaseChamada, INTERVALO_MONITOR, MidiaLocal, TEMPO_TOCANDO, Toque,
};
use conversa_modelo::chamada::StatusParticipante::{Entrou, Pendente, Recusou};
use conversa_modelo::chamada::TipoChamada;
use conversa_modelo::conexao::MotivoDoFechamento;

const UM_INSTANTE: Duration = Duration::from_millis(1);

/// A cena com a mídia que prepara a chamada enquanto toca.
fn cena() -> Cena {
    let c = Cena::montar();
    c.midia.configurar(|m| m.pre_conexao = true);
    c
}

/// A posição da `linha` (com o nome da peça) no diário inteiro.
fn posicao(c: &Cena, linha: &str) -> Option<usize> {
    c.diario.linhas().iter().position(|l| l == linha)
}

/// O que a mídia fez depois da última vez que ela publicou.
fn midia_depois_de_publicar(c: &Cena) -> Vec<String> {
    let midia = c.midia();
    let publicou = midia.iter().rposition(|l| l.starts_with("publicar")).expect("publicou");
    midia[publicou + 1..].to_vec()
}

// --- Tocando ---

#[tokio::test(start_paused = true)]
async fn tocando_pre_assina_mudo_abre_so_o_microfone_desligado_e_publica_sem_avisar_o_servidor() {
    let c = cena();
    c.tocando_do_outro().await;

    assert_eq!(
        c.midia(),
        [
            "som false",
            "sincronizar [8]",
            "abrir video=false",
            "microfone false",
            "publicar 20"
        ]
    );
    assert_eq!(c.remoto(), ["dados 20"], "o servidor continua me vendo pendente");
    assert_eq!(c.fase(), FaseChamada::Recebendo);
    assert_eq!(c.toque.tocando(), Some(Toque::Recebida));
}

#[tokio::test(start_paused = true)]
async fn tocando_uma_de_video_a_camera_nao_abre_antes_do_clique() {
    let c = cena();
    c.tocando(TipoChamada::Video, vec![p(OUTRO, Entrou)]).await;

    let midia = c.midia();
    assert!(midia.contains(&"abrir video=false".to_owned()), "{midia:?}");
    assert!(midia.contains(&"publicar 20".to_owned()), "{midia:?}");
    assert!(
        !midia
            .iter()
            .any(|l| l == "abrir video=true" || l.starts_with("camera") || l.starts_with("ativar_video")),
        "a câmera ficou fechada (E3): {midia:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn tocando_sem_ninguem_na_chamada_nao_pre_assina_e_sem_microfone_nao_publica() {
    let c = cena();
    c.midia.configurar(|m| m.local = MidiaLocal::Nenhuma);
    c.tocando(TipoChamada::Audio, vec![p(OUTRO, Pendente)]).await;

    assert_eq!(c.midia(), ["som false", "abrir video=false"]);
}

// --- Atender ---

#[tokio::test(start_paused = true)]
async fn atender_so_liga_as_trilhas_antes_do_entrar_sem_publicar_de_novo() {
    let c = cena();
    c.tocando_do_outro().await;
    c.diario.limpar();

    c.g.atender(false);
    rodar().await;

    assert_eq!(c.fase(), FaseChamada::Ativa);
    assert_eq!(c.midia(), ["microfone true", "som true", "sincronizar [8]"]);
    assert!(posicao(&c, "midia: microfone true") < posicao(&c, "remoto: entrar 20"));
    let estado = c.atual();
    assert_eq!(estado.midia_local, MidiaLocal::Audio);
    assert!(estado.microfone_ligado);
    assert!(!estado.camera_ligada);
}

#[tokio::test(start_paused = true)]
async fn atender_uma_de_video_abre_a_camera_so_no_clique_e_republica_com_ela() {
    let c = cena();
    c.tocando(TipoChamada::Video, vec![p(OUTRO, Entrou)]).await;
    c.diario.limpar();

    c.g.atender(false);
    rodar().await;

    assert_eq!(c.fase(), FaseChamada::Ativa);
    assert_eq!(
        c.midia(),
        ["microfone true", "som true", "ativar_video true", "sincronizar [8]"]
    );
    assert!(posicao(&c, "midia: ativar_video true") < posicao(&c, "remoto: entrar 20"));
    let estado = c.atual();
    assert_eq!(estado.midia_local, MidiaLocal::AudioVideo);
    assert!(estado.camera_ligada);
}

#[tokio::test(start_paused = true)]
async fn atender_so_assistindo_uma_de_video_nunca_abre_a_camera() {
    let c = cena();
    c.tocando(TipoChamada::Video, vec![p(OUTRO, Entrou)]).await;
    c.diario.limpar();

    c.g.atender(true);
    rodar().await;

    assert_eq!(c.fase(), FaseChamada::Ativa);
    let midia = c.midia();
    assert!(
        !midia
            .iter()
            .any(|l| l.starts_with("abrir") || l.starts_with("camera") || l.starts_with("ativar_video")),
        "{midia:?}"
    );
    let estado = c.atual();
    assert!(!estado.camera_ligada);
    assert_eq!(estado.exibicao, Exibicao::unica(Some(OUTRO)));
}

#[tokio::test(start_paused = true)]
async fn atender_com_a_publicacao_do_toque_a_caminho_espera_por_ela_sem_segurar_o_entrar() {
    let c = cena();
    c.midia.portao_publicar.fechar();
    c.tocando_do_outro().await;

    c.g.atender(false);
    rodar().await;
    assert!(c.remoto_com("entrar").is_empty());

    c.passar(ESPERA_PUBLICAR_ANTES + UM_INSTANTE).await;
    assert_eq!(c.remoto_com("entrar"), ["entrar 20"]);
    assert_eq!(c.fase(), FaseChamada::Conectando, "ativa só com a publicação no ar");

    c.midia.portao_publicar.abrir();
    rodar().await;
    assert_eq!(c.fase(), FaseChamada::Ativa);
    assert_eq!(c.midia_com("publicar"), ["publicar 20"], "uma publicação só (S48)");
}

#[tokio::test(start_paused = true)]
async fn atender_com_a_publicacao_do_toque_que_falhou_publica_de_novo() {
    let c = cena();
    c.midia.configurar(|m| m.publicar_falha = true);
    c.tocando_do_outro().await;
    c.midia.configurar(|m| m.publicar_falha = false);

    c.g.atender(false);
    rodar().await;

    assert_eq!(c.fase(), FaseChamada::Ativa);
    assert_eq!(c.midia_com("publicar"), ["publicar 20", "publicar 20"]);
}

// --- Desfazer ---

#[tokio::test(start_paused = true)]
async fn recusar_desfaz_a_pre_conexao() {
    let c = cena();
    c.tocando_do_outro().await;

    c.g.recusar();
    rodar().await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(midia_depois_de_publicar(&c), ["apagar_os_recursos", "encerrar"]);
    assert_eq!(c.remoto_com("recusar"), ["recusar 20"]);
    assert!(c.remoto_com("entrar").is_empty());
}

#[tokio::test(start_paused = true)]
async fn recusar_com_a_publicacao_do_toque_a_caminho_nao_deixa_nada_de_pe() {
    let c = cena();
    c.midia.portao_publicar.fechar();
    c.tocando_do_outro().await;

    c.g.recusar();
    rodar().await;
    c.midia.portao_publicar.abrir();
    rodar().await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    let midia = c.midia();
    assert_eq!(midia.last().map(String::as_str), Some("encerrar"), "{midia:?}");
    assert!(!midia.contains(&"microfone true".to_owned()));
    assert_eq!(c.midia_com("publicar"), ["publicar 20"]);
}

#[tokio::test(start_paused = true)]
async fn tocar_sem_atender_desfaz_a_pre_conexao() {
    let c = cena();
    c.tocando_do_outro().await;

    c.passar(TEMPO_TOCANDO + UM_INSTANTE).await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(c.remoto_com("recusar"), ["recusar 20 nao_atendeu"]);
    assert_eq!(midia_depois_de_publicar(&c), ["apagar_os_recursos", "encerrar"]);
}

#[tokio::test(start_paused = true)]
async fn quem_ligou_desistir_desfaz_a_pre_conexao_sem_rest() {
    let c = cena();
    c.tocando_do_outro().await;

    c.finalizada(RECEBIDA).await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(midia_depois_de_publicar(&c), ["apagar_os_recursos", "encerrar"]);
    assert!(c.remoto_com("recusar").is_empty());
}

#[tokio::test(start_paused = true)]
async fn atendida_em_outro_aparelho_desfaz_a_publicacao_do_toque_e_nao_publica_mais() {
    // S48: a publicação muda daqui não pode ficar no caminho do aparelho que atendeu.
    let c = cena();
    c.tocando_do_outro().await;

    c.entrou(RECEBIDA, EU).await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(midia_depois_de_publicar(&c), ["apagar_os_recursos", "encerrar"]);
    assert_eq!(c.midia_com("publicar"), ["publicar 20"]);
    assert!(c.remoto_com("entrar").is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_pessoa_saindo_do_computador_desfaz_a_pre_conexao_sem_recusar() {
    let c = cena();
    c.tocando_do_outro().await;

    c.pessoa_longe(Some(MotivoDoFechamento::SessaoBloqueada)).await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(midia_depois_de_publicar(&c), ["apagar_os_recursos", "encerrar"]);
    assert!(c.remoto_com("recusar").is_empty());
}

// --- Quem está na chamada ---

#[tokio::test(start_paused = true)]
async fn quem_liga_pre_assina_quem_toca_e_tenta_de_novo_a_cada_volta_do_monitor() {
    let c = cena();
    c.ligando(&[OUTRO]).await;

    assert_eq!(c.midia(), ["abrir video=false", "publicar 10", "sincronizar [8]"]);

    c.passar(INTERVALO_MONITOR + UM_INSTANTE).await;
    assert_eq!(c.midia_com("sincronizar"), ["sincronizar [8]", "sincronizar [8]"]);
    assert_eq!(c.fase(), FaseChamada::Chamando);
}

#[tokio::test(start_paused = true)]
async fn quem_liga_solta_a_pre_assinatura_de_quem_recusou() {
    let c = cena();
    c.ligando(&[OUTRO, TERCEIRO]).await;
    assert_eq!(c.midia_com("sincronizar"), ["sincronizar [8, 9]"]);

    c.remoto.mudar_status(CHAMADA_INICIADA, TERCEIRO, Recusou);
    c.passar(INTERVALO_MONITOR + UM_INSTANTE).await;

    assert_eq!(
        c.midia_com("sincronizar").last().map(String::as_str),
        Some("sincronizar [8]")
    );
    assert_eq!(c.fase(), FaseChamada::Chamando, "o Outro ainda toca");
}

// --- O som de espera ---

#[tokio::test(start_paused = true)]
async fn ao_atender_o_aguardando_toca_ate_10_s_sem_som_de_ninguem() {
    let c = cena();
    c.tocando_do_outro().await;

    c.g.atender(false);
    rodar().await;
    assert_eq!(c.fase(), FaseChamada::Ativa);
    assert!(c.atual().aguardando_conexao);
    assert_eq!(c.toque.tocando(), Some(Toque::Aguardando));

    c.passar(ESPERA_CONEXAO - Duration::from_secs(1)).await;
    assert_eq!(c.toque.tocando(), Some(Toque::Aguardando), "ainda nos 10 s");

    c.passar(Duration::from_secs(1) + UM_INSTANTE).await;
    assert_eq!(c.toque.tocando(), None);
    assert!(!c.atual().aguardando_conexao);
    assert_eq!(c.fase(), FaseChamada::Ativa, "a chamada continua");
}

#[tokio::test(start_paused = true)]
async fn o_aguardando_para_no_primeiro_audio_que_chega() {
    let c = cena();
    c.tocando_do_outro().await;
    c.g.atender(false);
    rodar().await;
    assert_eq!(c.toque.tocando(), Some(Toque::Aguardando));

    c.passar(Duration::from_secs(3)).await;
    c.midia.chegou_audio();
    rodar().await;

    assert_eq!(c.toque.tocando(), None);
    assert!(!c.atual().aguardando_conexao);
    assert_eq!(c.fase(), FaseChamada::Ativa);
}

#[tokio::test(start_paused = true)]
async fn com_o_audio_ja_chegando_o_aguardando_nem_toca() {
    let c = cena();
    c.tocando_do_outro().await;
    c.midia.chegou_audio();

    c.g.atender(false);
    rodar().await;

    assert_eq!(c.fase(), FaseChamada::Ativa);
    assert_eq!(c.toque.tocando(), None);
    assert!(!c.diario.de("toque").contains(&"tocar aguardando".to_owned()));
}

#[tokio::test(start_paused = true)]
async fn quem_ligou_ouve_o_aguardando_no_54_de_quem_atendeu() {
    let c = cena();
    c.ligando(&[OUTRO]).await;
    assert_eq!(c.toque.tocando(), Some(Toque::Chamando));

    c.remoto.mudar_status(CHAMADA_INICIADA, OUTRO, Entrou);
    c.entrou(CHAMADA_INICIADA, OUTRO).await;
    assert_eq!(c.fase(), FaseChamada::Ativa);
    assert_eq!(c.toque.tocando(), Some(Toque::Aguardando));

    c.passar(ESPERA_CONEXAO + UM_INSTANTE).await;
    assert_eq!(c.toque.tocando(), None);
}

#[tokio::test(start_paused = true)]
async fn desligar_com_o_aguardando_tocando_cala_o_som() {
    let c = cena();
    c.tocando_do_outro().await;
    c.g.atender(false);
    rodar().await;
    assert_eq!(c.toque.tocando(), Some(Toque::Aguardando));

    c.g.desligar();
    rodar().await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(c.toque.tocando(), None);
}

// --- Sem a pré-conexão ---

#[tokio::test(start_paused = true)]
async fn sem_a_pre_conexao_nada_muda_nem_tocando_nem_ao_atender_nem_chamando() {
    // Tocando: nada abre nem publica até o clique; ao atender, sem o som de espera.
    let c = Cena::montar();
    c.tocando_do_outro().await;
    assert!(c.midia().is_empty(), "{:?}", c.midia());
    c.g.atender(false);
    rodar().await;
    assert_eq!(c.fase(), FaseChamada::Ativa);
    assert_eq!(c.toque.tocando(), None);
    assert!(!c.atual().aguardando_conexao);

    // Chamando: só quem entrou é assinado.
    let c = Cena::montar();
    c.ligando(&[OUTRO]).await;
    c.passar(INTERVALO_MONITOR + UM_INSTANTE).await;
    assert!(c.midia_com("sincronizar").is_empty());
}
