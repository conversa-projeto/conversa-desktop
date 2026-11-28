//! A máquina de estados da chamada (TODO 6.2, FC-700; o porte do `GerenciadorChamadasTest.kt`):
//! todas as transições, com os eventos repetidos e fora de ordem, no tempo pausado do `tokio`.
//! As diferenças do desktop: o toque dura 45 s (E1, S44), a pendente antiga não é recusada, o
//! toque, os toasts e as janelas são peças que o gerenciador manda, e o fim da sessão chega pelo
//! `Encerramento` do núcleo.

mod comum;

use std::time::Duration;

use comum::*;
use conversa_chamada::falsos::{CHAMADA_INICIADA, CONVERSA_DO_CHAT, com_status};
use conversa_chamada::{
    AvisoChamada, ESPERA_ENCERRAR, ESPERA_PUBLICAR_ANTES, EtapaVideo, Exibicao, FaseChamada, INTERVALO_MONITOR,
    MidiaLocal, ModoExibicao, PONTEIRO_SOME, PedidoVideo, TEMPO_PEDIDO_VIDEO, TEMPO_SEM_RESPOSTA, TEMPO_TOCANDO, Toque,
    convidados_aguardando,
};
use conversa_modelo::chamada::StatusParticipante::{Entrou, Pendente, Recusou, Saiu};
use conversa_modelo::chamada::{StatusChamada, TipoChamada};
use conversa_rede::ErroApi;
use serde_json::json;
use std::collections::BTreeSet;

const UM_INSTANTE: Duration = Duration::from_millis(1);

fn segundos(s: u64) -> Duration {
    Duration::from_secs(s)
}

fn proibido(texto: &str) -> ErroApi {
    ErroApi::Servidor {
        status: 403,
        detalhe: texto.into(),
    }
}

// --- Ligar ---

#[tokio::test(start_paused = true)]
async fn ligar_abre_a_midia_cria_a_chamada_comigo_na_lista_e_publica() {
    let c = Cena::montar();
    c.ligando(&[OUTRO]).await;

    assert_eq!(c.remoto(), ["iniciar audio [7, 8] conversa 42"]);
    assert_eq!(c.midia(), ["abrir video=false", "publicar 10"]);
    let estado = c.atual();
    assert_eq!(estado.chamada_id, Some(CHAMADA_INICIADA));
    assert_eq!(estado.remetente_id, Some(EU));
    assert_eq!(estado.midia_local, MidiaLocal::Audio);
    assert_eq!(c.ativa(), Some(true), "a regra D14 deixa o socket aberto");
    assert_eq!(c.toque.tocando(), Some(Toque::Chamando));
}

#[tokio::test(start_paused = true)]
async fn ligar_com_chamada_em_andamento_avisa_e_nao_chama_o_servidor() {
    let c = Cena::montar();
    c.ligando(&[OUTRO]).await;
    c.avisos();

    c.g.ligar(TipoChamada::Video, vec![TERCEIRO], None);
    rodar().await;

    assert_eq!(c.avisos(), [AvisoChamada::JaEmChamada]);
    assert_eq!(c.remoto_com("iniciar").len(), 1);
}

#[tokio::test(start_paused = true)]
async fn ligar_sem_microfone_volta_a_inativo_e_avisa() {
    let c = Cena::montar();
    c.midia.configurar(|m| m.local = MidiaLocal::Nenhuma);

    c.g.ligar(TipoChamada::Audio, vec![OUTRO], None);
    rodar().await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(c.avisos(), [AvisoChamada::MicrofoneIndisponivel]);
    assert!(c.remoto().is_empty());
    assert_eq!(c.ativa(), Some(false));
}

#[tokio::test(start_paused = true)]
async fn ligar_de_video_sem_camera_segue_so_com_audio() {
    let c = Cena::montar();
    c.midia.configurar(|m| m.local = MidiaLocal::Audio);

    c.g.ligar(TipoChamada::Video, vec![OUTRO], None);
    rodar().await;

    let estado = c.atual();
    assert_eq!(estado.fase, FaseChamada::Chamando);
    assert_eq!(estado.midia_local, MidiaLocal::Audio);
    assert!(!estado.camera_ligada);
    assert_eq!(c.remoto(), ["iniciar video [7, 8] conversa -"]);
}

#[tokio::test(start_paused = true)]
async fn servidor_recusa_iniciar_inativo_midia_fechada_e_aviso_com_o_motivo() {
    let c = Cena::montar();
    let texto = "Você não tem permissão para: fazer chamadas de áudio.";
    c.remoto.falhar(|f| f.iniciar = Some(proibido(texto)));

    c.g.ligar(TipoChamada::Audio, vec![OUTRO], None);
    rodar().await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert!(c.midia().contains(&"encerrar".to_owned()));
    assert_eq!(c.avisos(), [AvisoChamada::Falhou(Some(texto.into()))]);
    assert_eq!(c.ativa(), Some(false));
}

#[tokio::test(start_paused = true)]
async fn o_erro_do_servidor_sem_texto_para_a_pessoa_vira_falhou_sem_detalhe() {
    let c = Cena::montar();
    c.remoto.falhar(|f| {
        f.iniciar = Some(ErroApi::Servidor {
            status: 500,
            detalhe: "Erro interno".into(),
        })
    });

    c.g.ligar(TipoChamada::Audio, vec![OUTRO], None);
    rodar().await;

    assert_eq!(c.avisos(), [AvisoChamada::Falhou(None)]);
}

#[tokio::test(start_paused = true)]
async fn falha_ao_publicar_nao_derruba_a_chamada() {
    let c = Cena::montar();
    c.midia.configurar(|m| m.publicar_falha = true);
    c.ligando(&[OUTRO]).await;
    assert_eq!(c.atual().chamada_id, Some(CHAMADA_INICIADA));
}

#[tokio::test(start_paused = true)]
async fn chamando_54_de_outro_fica_ativa_com_cronometro_e_assina_quem_entrou() {
    let c = Cena::montar();
    c.ligando(&[OUTRO]).await;
    c.passar(Duration::from_millis(1_500)).await;
    c.remoto.mudar_status(CHAMADA_INICIADA, OUTRO, Entrou);

    c.entrou(CHAMADA_INICIADA, OUTRO).await;

    let estado = c.atual();
    assert_eq!(estado.fase, FaseChamada::Ativa);
    assert_eq!(estado.ativa_desde, Some(INICIO + Duration::from_millis(1_500)));
    assert!(c.midia().contains(&"sincronizar [8]".to_owned()));
    assert_eq!(c.toque.tocando(), None, "o chamando para ao atender do outro lado");
}

#[tokio::test(start_paused = true)]
async fn chamando_desligar_cancela_no_servidor_e_passa_por_encerrando() {
    let c = Cena::montar();
    c.ligando(&[OUTRO]).await;
    c.remoto.portao_cancelar.fechar();

    c.g.desligar();
    rodar().await;

    assert_eq!(c.fase(), FaseChamada::Encerrando);
    assert_eq!(c.midia().last().map(String::as_str), Some("encerrar"));
    assert_eq!(c.toque.tocando(), None);
    c.remoto.portao_cancelar.abrir();
    rodar().await;
    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert!(c.remoto().contains(&"cancelar 10".to_owned()));
    assert_eq!(c.ativa(), Some(false));
}

#[tokio::test(start_paused = true)]
async fn desligar_enquanto_o_servidor_cria_a_chamada_cancela_a_que_nasceu() {
    let c = Cena::montar();
    c.remoto.portao_iniciar.fechar();
    c.g.ligar(TipoChamada::Audio, vec![OUTRO], None);
    rodar().await;

    c.g.desligar();
    rodar().await;
    assert_eq!(c.fase(), FaseChamada::Inativo);

    c.remoto.portao_iniciar.abrir();
    rodar().await;
    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert!(c.remoto().contains(&"cancelar 10".to_owned()));
    assert!(c.midia_com("publicar").is_empty());
}

#[tokio::test(start_paused = true)]
async fn chamando_ninguem_atende_em_45_s_cancela() {
    let c = Cena::montar();
    c.ligando(&[OUTRO]).await;

    assert_eq!(TEMPO_SEM_RESPOSTA, segundos(45));
    c.passar(segundos(44)).await;
    assert_eq!(c.fase(), FaseChamada::Chamando, "antes dos 45 s, continua");
    c.passar(segundos(1) + UM_INSTANTE).await;

    assert!(c.remoto().contains(&"cancelar 10".to_owned()));
    assert_eq!(c.fase(), FaseChamada::Inativo);
}

#[tokio::test(start_paused = true)]
async fn chamando_1_para_1_53_do_outro_encerra_sem_chamar_acao_no_servidor() {
    let c = Cena::montar();
    c.ligando(&[OUTRO]).await;
    c.remoto.mudar_status(CHAMADA_INICIADA, OUTRO, Recusou);

    c.recusou(CHAMADA_INICIADA, OUTRO).await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    let acoes: Vec<String> = c
        .remoto()
        .into_iter()
        .filter(|l| !l.starts_with("iniciar") && !l.starts_with("dados"))
        .collect();
    assert!(acoes.is_empty(), "{acoes:?}");
}

#[tokio::test(start_paused = true)]
async fn chamando_em_grupo_um_recusa_e_outro_ainda_toca_continua_chamando() {
    let c = Cena::montar();
    c.ligando(&[OUTRO, TERCEIRO]).await;
    c.remoto.mudar_status(CHAMADA_INICIADA, OUTRO, Recusou);

    c.recusou(CHAMADA_INICIADA, OUTRO).await;
    assert_eq!(c.fase(), FaseChamada::Chamando);

    c.remoto.mudar_status(CHAMADA_INICIADA, TERCEIRO, Recusou);
    c.recusou(CHAMADA_INICIADA, TERCEIRO).await;
    assert_eq!(c.fase(), FaseChamada::Inativo);
}

#[tokio::test(start_paused = true)]
async fn chamando_54_perdido_o_monitor_ve_que_entrou_e_fica_ativa() {
    let c = Cena::montar();
    c.ligando(&[OUTRO]).await;
    c.remoto.mudar_status(CHAMADA_INICIADA, OUTRO, Entrou);

    c.passar(INTERVALO_MONITOR + UM_INSTANTE).await;

    assert_eq!(c.fase(), FaseChamada::Ativa);
}

#[tokio::test(start_paused = true)]
async fn chamando_52_encerra() {
    let c = Cena::montar();
    c.ligando(&[OUTRO]).await;

    c.finalizada(CHAMADA_INICIADA).await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(c.midia().last().map(String::as_str), Some("encerrar"));
}

// --- A recebida ---

#[tokio::test(start_paused = true)]
async fn _51_busca_os_dados_e_toca_com_o_tipo_da_chamada() {
    let c = Cena::montar();
    c.tocando(TipoChamada::Video, vec![p(OUTRO, Entrou)]).await;

    let estado = c.atual();
    assert_eq!(estado.fase, FaseChamada::Recebendo);
    assert_eq!(estado.tipo, TipoChamada::Video);
    assert_eq!(estado.remetente_id, Some(OUTRO));
    assert_eq!(c.ativa(), Some(true));
    // O "está tocando" (a 6.7 abre a janela da recebida por aqui), sem publicar nada (S48).
    assert_eq!(c.toque.tocando(), Some(Toque::Recebida));
    assert!(c.midia().is_empty(), "nada da mídia enquanto toca: {:?}", c.midia());
}

#[tokio::test(start_paused = true)]
async fn _51_duplicado_busca_os_dados_uma_vez_so() {
    let c = Cena::montar();
    c.tocando_do_outro().await;
    c.recebida(RECEBIDA, OUTRO).await;

    assert_eq!(c.remoto(), ["dados 20"]);
    assert!(c.atual().tocando());
}

#[tokio::test(start_paused = true)]
async fn _51_durante_outra_chamada_recusa_como_nao_atendeu_sem_tocar() {
    let c = Cena::montar();
    c.ligando(&[OUTRO]).await;

    c.recebida(RECEBIDA, TERCEIRO).await;

    assert!(c.remoto().contains(&"recusar 20 nao_atendeu".to_owned()));
    assert_eq!(c.atual().chamada_id, Some(CHAMADA_INICIADA));
    assert_eq!(c.fase(), FaseChamada::Chamando);
}

#[tokio::test(start_paused = true)]
async fn _51_enquanto_outra_toca_recusa_a_segunda_como_nao_atendeu() {
    let c = Cena::montar();
    c.tocando_do_outro().await;

    c.recebida(99, TERCEIRO).await;

    assert!(c.remoto().contains(&"recusar 99 nao_atendeu".to_owned()));
    assert_eq!(c.atual().chamada_id, Some(RECEBIDA));
}

#[tokio::test(start_paused = true)]
async fn _51_da_minha_propria_chamada_e_ignorado() {
    let c = Cena::montar();

    c.recebida(RECEBIDA, EU).await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert!(c.remoto().is_empty());
}

#[tokio::test(start_paused = true)]
async fn _51_que_chega_depois_do_52_da_mesma_chamada_nao_toca() {
    let c = Cena::montar();

    c.finalizada(RECEBIDA).await;
    c.recebida(RECEBIDA, OUTRO).await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert!(c.remoto().is_empty());
}

#[tokio::test(start_paused = true)]
async fn _51_de_chamada_ja_encerrada_ou_ja_atendida_em_outro_aparelho_nao_toca() {
    let c = Cena::montar();
    c.remoto.definir_dados(chamada(
        RECEBIDA,
        TipoChamada::Audio,
        vec![p(OUTRO, Entrou), p(EU, Pendente)],
        StatusChamada::Cancelada,
        OUTRO,
    ));
    c.recebida(RECEBIDA, OUTRO).await;
    assert_eq!(c.fase(), FaseChamada::Inativo);

    c.remoto.definir_dados(chamada(
        30,
        TipoChamada::Audio,
        vec![p(OUTRO, Entrou), p(EU, Entrou)],
        StatusChamada::EmAndamento,
        OUTRO,
    ));
    c.recebida(30, OUTRO).await;
    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert!(
        !c.diario.linhas().iter().any(|l| l.starts_with("toque: tocar")),
        "nada tocou"
    );
}

#[tokio::test(start_paused = true)]
async fn _51_sem_conseguir_os_dados_nao_toca_e_a_pendente_pode_tentar_de_novo() {
    let c = Cena::montar();
    c.recebida(RECEBIDA, OUTRO).await;
    assert_eq!(c.fase(), FaseChamada::Inativo);

    c.remoto.definir_dados(chamada(
        RECEBIDA,
        TipoChamada::Audio,
        vec![p(OUTRO, Entrou), p(EU, Pendente)],
        StatusChamada::Pendente,
        OUTRO,
    ));
    c.g.avaliar_pendentes(vec![pendente(RECEBIDA, INICIO)]);
    rodar().await;
    assert!(c.atual().tocando());
}

#[tokio::test(start_paused = true)]
async fn _45_s_tocando_recusa_como_nao_atendeu() {
    let c = Cena::montar();
    c.tocando_do_outro().await;

    // Os 45 s do desktop (E1, S44): mais que os 30 s do celular e do web.
    assert_eq!(TEMPO_TOCANDO, segundos(45));
    c.passar(segundos(44)).await;
    assert!(c.atual().tocando(), "aos 44 s, ainda toca (o celular toca 30 s: E1)");
    assert!(c.remoto_com("recusar").is_empty());
    c.passar(segundos(1) + UM_INSTANTE).await;

    assert_eq!(c.remoto_com("recusar"), ["recusar 20 nao_atendeu"]);
    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(c.toque.tocando(), None);
}

#[tokio::test(start_paused = true)]
async fn recusar_para_de_tocar_e_manda_um_unico_recusar() {
    let c = Cena::montar();
    c.tocando_do_outro().await;

    c.g.recusar();
    c.g.recusar();
    c.g.desligar();
    rodar().await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(c.remoto_com("recusar"), ["recusar 20"]);
    // O 53 do próprio recusar, que volta pelo socket, não muda nada.
    c.recusou(RECEBIDA, EU).await;
    assert_eq!(c.fase(), FaseChamada::Inativo);
    c.passar(TEMPO_TOCANDO + UM_INSTANTE).await;
    assert_eq!(c.remoto_com("recusar").len(), 1);
}

#[tokio::test(start_paused = true)]
async fn recusou_em_outro_aparelho_53_com_o_meu_id_para_de_tocar_sem_chamar_o_servidor() {
    let c = Cena::montar();
    c.tocando_do_outro().await;

    c.recusou(RECEBIDA, EU).await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(c.remoto(), ["dados 20"]);
}

#[tokio::test(start_paused = true)]
async fn atendeu_em_outro_aparelho_54_com_o_meu_id_para_de_tocar() {
    let c = Cena::montar();
    c.tocando_do_outro().await;

    c.entrou(RECEBIDA, EU).await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(c.remoto(), ["dados 20"]);
}

#[tokio::test(start_paused = true)]
async fn pendente_que_chega_depois_de_recusar_nao_toca_de_novo() {
    let c = Cena::montar();
    c.tocando_do_outro().await;
    c.g.recusar();
    rodar().await;

    c.g.avaliar_pendentes(vec![pendente(RECEBIDA, INICIO)]);
    rodar().await;
    c.recebida(RECEBIDA, OUTRO).await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
}

#[tokio::test(start_paused = true)]
async fn chamar_de_novo_51_depois_de_recusar_toca_de_novo_quando_o_servidor_diz_que_fui_chamado_outra_vez() {
    let c = Cena::montar();
    c.tocando_do_outro().await;
    c.g.recusar();
    rodar().await;
    assert_eq!(c.fase(), FaseChamada::Inativo);

    // O outro clicou em "Chamar de novo": pendente outra vez, com a recusa anterior registrada.
    let mut recusada = c.remoto.dados_de(RECEBIDA).expect("dados");
    recusada.status = StatusChamada::EmAndamento;
    for participante in recusada.participantes.iter_mut().filter(|p| p.usuario_id == EU) {
        participante.status = Pendente;
        participante.recusou_em = Some(INICIO);
    }
    c.remoto.definir_dados(recusada);
    c.recebida(RECEBIDA, OUTRO).await;

    assert!(c.atual().tocando());
    assert_eq!(c.atual().chamada_id, Some(RECEBIDA));
}

#[tokio::test(start_paused = true)]
async fn _51_repetido_depois_de_recusar_sem_recusa_registrada_no_servidor_nao_toca() {
    let c = Cena::montar();
    c.tocando_do_outro().await;
    c.g.recusar();
    rodar().await;

    // O servidor ainda não processou a recusa (ou é o 51 da primeira vez, repetido).
    c.recebida(RECEBIDA, OUTRO).await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
}

#[tokio::test(start_paused = true)]
async fn chamar_de_novo_numa_chamada_que_ja_acabou_nao_toca() {
    let c = Cena::montar();
    c.tocando_do_outro().await;
    c.g.recusar();
    rodar().await;
    let mut recusada = c.remoto.dados_de(RECEBIDA).expect("dados");
    recusada.status = StatusChamada::Encerrada;
    for participante in recusada.participantes.iter_mut().filter(|p| p.usuario_id == EU) {
        participante.status = Pendente;
        participante.recusou_em = Some(INICIO);
    }
    c.remoto.definir_dados(recusada);

    c.recebida(RECEBIDA, OUTRO).await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
}

#[tokio::test(start_paused = true)]
async fn _52_enquanto_toca_para_de_tocar() {
    let c = Cena::montar();
    c.tocando_do_outro().await;

    c.finalizada(RECEBIDA).await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(c.toque.tocando(), None);
}

// --- Atender ---

#[tokio::test(start_paused = true)]
async fn atender_conectando_entrar_publicar_ativa_e_assinar_quem_ligou() {
    let c = Cena::montar();
    c.tocando(TipoChamada::Video, vec![p(OUTRO, Entrou)]).await;
    c.remoto.portao_entrar.fechar();

    c.g.atender(false);
    rodar().await;
    assert_eq!(c.fase(), FaseChamada::Conectando);
    assert_eq!(c.toque.tocando(), None, "o toque para ao atender");
    // O meu próprio 54 chega enquanto conecto: não é "atendeu em outro aparelho".
    c.entrou(RECEBIDA, EU).await;
    assert_eq!(c.fase(), FaseChamada::Conectando);
    // Publica antes do `entrar` (FC-729): o web que ligou já recebe o áudio. Só depois do clique.
    assert!(c.midia().contains(&"publicar 20".to_owned()));
    assert!(c.remoto().contains(&"entrar 20".to_owned()));

    c.remoto.portao_entrar.abrir();
    rodar().await;

    let estado = c.atual();
    assert_eq!(estado.fase, FaseChamada::Ativa);
    assert_eq!(estado.midia_local, MidiaLocal::AudioVideo);
    assert!(estado.camera_ligada);
    let midia = c.midia();
    let posicao = |linha: &str| midia.iter().position(|l| l == linha);
    assert!(posicao("abrir video=true") < posicao("publicar 20"));
    assert!(posicao("publicar 20") < posicao("sincronizar [8]"));
    // O toque não recusa mais depois de atender.
    c.passar(TEMPO_TOCANDO + UM_INSTANTE).await;
    assert!(c.remoto_com("recusar").is_empty());
}

#[tokio::test(start_paused = true)]
async fn atender_so_assistindo_entra_com_a_camera_desligada() {
    let c = Cena::montar();
    c.tocando(TipoChamada::Video, vec![p(OUTRO, Entrou)]).await;

    c.g.atender(true);
    rodar().await;

    assert!(c.midia().contains(&"camera false".to_owned()));
    assert!(!c.atual().camera_ligada);
    assert_eq!(c.fase(), FaseChamada::Ativa);
}

#[tokio::test(start_paused = true)]
async fn atender_sem_microfone_nem_camera_entra_so_recebendo_e_nao_publica() {
    let c = Cena::montar();
    c.midia.configurar(|m| m.local = MidiaLocal::Nenhuma);
    c.tocando_do_outro().await;

    c.g.atender(false);
    rodar().await;

    assert_eq!(c.fase(), FaseChamada::Ativa);
    assert!(!c.atual().microfone_ligado);
    assert!(c.midia_com("publicar").is_empty());
}

#[tokio::test(start_paused = true)]
async fn _52_durante_o_atender_encerra_e_nao_fica_ativa() {
    let c = Cena::montar();
    c.tocando_do_outro().await;
    c.remoto.portao_entrar.fechar();
    c.g.atender(false);
    rodar().await;

    c.finalizada(RECEBIDA).await;
    c.remoto.portao_entrar.abrir();
    rodar().await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    // A publicação feita antes do `entrar` (FC-729) é desfeita pelo encerrar.
    let midia = c.midia();
    let publicar = midia.iter().position(|l| l == "publicar 20");
    let encerrar = midia.iter().rposition(|l| l == "encerrar");
    assert!(publicar.is_some() && publicar < encerrar, "{midia:?}");
}

#[tokio::test(start_paused = true)]
async fn atender_publicacao_lenta_nao_segura_o_entrar_mais_que_2_s() {
    let c = Cena::montar();
    c.tocando_do_outro().await;
    c.midia.portao_publicar.fechar();

    c.g.atender(false);
    rodar().await;
    assert!(c.remoto_com("entrar").is_empty());

    c.passar(ESPERA_PUBLICAR_ANTES + UM_INSTANTE).await;
    assert_eq!(c.remoto_com("entrar"), ["entrar 20"]);
    // Ativa só quando a publicação termina.
    assert_eq!(c.fase(), FaseChamada::Conectando);
    c.midia.portao_publicar.abrir();
    rodar().await;
    assert_eq!(c.fase(), FaseChamada::Ativa);
}

#[tokio::test(start_paused = true)]
async fn entrar_recusado_pelo_servidor_volta_a_inativo_e_avisa() {
    let c = Cena::montar();
    c.tocando_do_outro().await;
    c.remoto.falhar(|f| {
        f.entrar = Some(ErroApi::Servidor {
            status: 404,
            detalhe: "Chamada não encontrada!".into(),
        })
    });
    c.avisos();

    c.g.atender(false);
    rodar().await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(
        c.avisos(),
        [AvisoChamada::Falhou(Some("Chamada não encontrada!".into()))]
    );
}

#[tokio::test(start_paused = true)]
async fn atender_so_vale_enquanto_toca() {
    let c = Cena::montar();
    c.g.atender(false);
    rodar().await;
    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert!(c.remoto().is_empty());

    // Buscando os dados (ainda não toca): também não.
    c.remoto.portao_dados.fechar();
    c.remoto.definir_dados(chamada(
        RECEBIDA,
        TipoChamada::Audio,
        vec![p(OUTRO, Entrou), p(EU, Pendente)],
        StatusChamada::Pendente,
        OUTRO,
    ));
    c.recebida(RECEBIDA, OUTRO).await;
    c.g.atender(false);
    rodar().await;
    assert_eq!(c.fase(), FaseChamada::Recebendo);
    assert!(c.remoto_com("entrar").is_empty());
}

#[tokio::test(start_paused = true)]
async fn desligar_conectando_sai_da_chamada() {
    let c = Cena::montar();
    c.tocando_do_outro().await;
    c.remoto.portao_entrar.fechar();
    c.g.atender(false);
    rodar().await;
    assert_eq!(c.fase(), FaseChamada::Conectando);

    c.g.desligar();
    rodar().await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(c.remoto_com("sair"), ["sair 20"]);
    c.remoto.portao_entrar.abrir();
    rodar().await;
    assert_eq!(c.fase(), FaseChamada::Inativo, "o entrar que volta depois não reabre");
}

// --- Ativa ---

#[tokio::test(start_paused = true)]
async fn _55_do_unico_outro_confere_os_dados_e_sai_o_servidor_nao_manda_52() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    c.remoto.mudar_status(RECEBIDA, OUTRO, Saiu);

    c.saiu(RECEBIDA, OUTRO).await;

    assert!(c.midia().contains(&"desconectar 8".to_owned()));
    assert!(c.remoto().contains(&"sair 20".to_owned()));
    assert_eq!(c.fase(), FaseChamada::Inativo);
}

#[tokio::test(start_paused = true)]
async fn _55_em_grupo_com_alguem_ainda_na_chamada_so_solta_quem_saiu() {
    let c = Cena::montar();
    c.ativa_recebida(vec![p(OUTRO, Entrou), p(TERCEIRO, Entrou)]).await;
    c.remoto.mudar_status(RECEBIDA, TERCEIRO, Saiu);

    c.saiu(RECEBIDA, TERCEIRO).await;

    assert!(c.midia().contains(&"desconectar 9".to_owned()));
    assert_eq!(c.fase(), FaseChamada::Ativa);
    assert!(!c.remoto().contains(&"sair 20".to_owned()));
}

#[tokio::test(start_paused = true)]
async fn desligar_na_chamada_corta_a_midia_antes_e_manda_um_unico_sair() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    c.remoto.portao_sair.fechar();

    c.g.desligar();
    c.g.desligar();
    rodar().await;
    assert_eq!(c.fase(), FaseChamada::Encerrando);
    assert_eq!(c.midia().last().map(String::as_str), Some("encerrar"));
    assert_eq!(c.ativa(), Some(true), "encerrando, o socket ainda fica");

    c.remoto.portao_sair.abrir();
    rodar().await;
    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(c.remoto_com("sair"), ["sair 20"]);
    assert_eq!(c.ativa(), Some(false));
}

#[tokio::test(start_paused = true)]
async fn servidor_lento_ao_sair_encerrando_dura_no_maximo_3_s() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    c.remoto.portao_sair.fechar();

    c.g.desligar();
    rodar().await;
    c.passar(ESPERA_ENCERRAR - Duration::from_millis(100)).await;
    assert_eq!(c.fase(), FaseChamada::Encerrando);
    c.passar(Duration::from_millis(100) + UM_INSTANTE).await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
}

#[tokio::test(start_paused = true)]
async fn _52_na_chamada_ativa_encerra() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;

    c.finalizada(RECEBIDA).await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(c.ativa(), Some(false));
    c.finalizada(RECEBIDA).await;
    assert_eq!(c.fase(), FaseChamada::Inativo);
}

#[tokio::test(start_paused = true)]
async fn monitor_a_cada_4_s_sincroniza_e_sai_se_o_55_se_perdeu() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    c.passar(segundos(10)).await;
    let sincronizacoes = c.midia_com("sincronizar").len();

    c.passar(INTERVALO_MONITOR).await;
    assert_eq!(c.midia_com("sincronizar").len(), sincronizacoes + 1);

    c.remoto.mudar_status(RECEBIDA, OUTRO, Saiu);
    c.passar(INTERVALO_MONITOR).await;
    assert!(c.remoto().contains(&"sair 20".to_owned()));
    assert_eq!(c.fase(), FaseChamada::Inativo);
}

#[tokio::test(start_paused = true)]
async fn _51_da_chamada_em_que_estou_alguem_adicionado_so_sincroniza() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    c.passar(Duration::from_millis(3_500)).await;
    let mut dados = c.remoto.dados_de(RECEBIDA).expect("dados");
    dados.participantes.push(p(TERCEIRO, Entrou));
    c.remoto.definir_dados(dados);

    c.recebida(RECEBIDA, OUTRO).await;

    assert!(c.remoto_com("recusar").is_empty());
    assert_eq!(c.midia().last().map(String::as_str), Some("sincronizar [8, 9]"));
    assert_eq!(c.fase(), FaseChamada::Ativa);
}

#[tokio::test(start_paused = true)]
async fn _56_em_chamada_de_audio_pergunta_e_em_15_s_fica_so_assistindo() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;

    c.video_ativado(RECEBIDA, OUTRO).await;
    assert_eq!(
        c.atual().pedido_video,
        Some(PedidoVideo {
            usuario_id: OUTRO,
            nome: "Usuário 8".into()
        })
    );

    c.passar(TEMPO_PEDIDO_VIDEO + UM_INSTANTE).await;

    let estado = c.atual();
    assert_eq!(estado.pedido_video, None);
    assert_eq!(estado.tipo, TipoChamada::Video);
    assert!(!estado.camera_ligada);
    assert!(c.midia().contains(&"ativar_video false".to_owned()));
    assert!(c.remoto_com("video").is_empty());
}

#[tokio::test(start_paused = true)]
async fn _56_respondido_com_transmitir_tambem_liga_a_camera_sem_reanunciar() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    c.video_ativado(RECEBIDA, OUTRO).await;

    c.g.responder_video(true);
    rodar().await;

    assert!(c.atual().camera_ligada);
    assert!(c.midia().contains(&"ativar_video true".to_owned()));
    assert!(c.remoto_com("video").is_empty());
    // O temporizador de 15 s não age de novo.
    c.passar(TEMPO_PEDIDO_VIDEO + UM_INSTANTE).await;
    assert_eq!(c.midia_com("ativar_video").len(), 1);
}

#[tokio::test(start_paused = true)]
async fn _56_em_chamada_de_video_so_reassina_quem_republicou() {
    let c = Cena::montar();
    c.tocando(TipoChamada::Video, vec![p(OUTRO, Entrou)]).await;
    c.g.atender(false);
    rodar().await;

    c.video_ativado(RECEBIDA, OUTRO).await;

    assert!(c.midia().contains(&"reassinar 8".to_owned()));
    assert_eq!(c.atual().pedido_video, None);
}

#[tokio::test(start_paused = true)]
async fn ligar_o_video_anuncia_uma_vez_mesmo_com_clique_duplo() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    c.midia.portao_video.fechar();

    c.g.ligar_video();
    c.g.ligar_video();
    rodar().await;
    c.midia.portao_video.abrir();
    rodar().await;

    assert_eq!(c.midia_com("ativar_video").len(), 1);
    assert_eq!(c.remoto_com("video"), ["video 20"]);
    assert_eq!(c.atual().tipo, TipoChamada::Video);
}

#[tokio::test(start_paused = true)]
async fn a_chamada_de_audio_que_ganha_video_passa_a_video_tambem_nos_dados() {
    // CHA-16: o `POST /chamada/video` grava `tipo = 2` no servidor; os dados daqui acompanham
    // (a janela, o histórico e a bolha leem o tipo deles).
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    assert_eq!(c.atual().dados.map(|d| d.tipo), Some(TipoChamada::Audio));

    c.g.ligar_video();
    rodar().await;

    let estado = c.atual();
    assert_eq!(estado.tipo, TipoChamada::Video);
    assert_eq!(estado.dados.map(|d| d.tipo), Some(TipoChamada::Video));
    assert_eq!(c.remoto_com("video"), ["video 20"]);

    // Do outro lado: "Apenas assistir" também passa os dados a vídeo, sem anunciar de novo.
    let outro = Cena::montar();
    outro.ativa_com_o_outro().await;
    outro.video_ativado(RECEBIDA, OUTRO).await;
    outro.g.responder_video(false);
    rodar().await;
    assert_eq!(outro.atual().dados.map(|d| d.tipo), Some(TipoChamada::Video));
    assert!(outro.remoto_com("video").is_empty());
}

#[tokio::test(start_paused = true)]
async fn ligar_o_video_mostra_as_etapas_e_some_no_fim() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    c.midia.portao_video.fechar();
    c.midia.portao_recebendo.fechar();

    c.g.ligar_video();
    rodar().await;
    assert_eq!(c.atual().etapa_video, Some(EtapaVideo::Enviando));

    c.midia.portao_video.abrir();
    rodar().await;
    assert_eq!(c.atual().etapa_video, Some(EtapaVideo::Recebendo));

    c.midia.portao_recebendo.abrir();
    rodar().await;
    assert_eq!(c.atual().etapa_video, None);
    assert_eq!(c.atual().tipo, TipoChamada::Video);
}

#[tokio::test(start_paused = true)]
async fn desligar_enquanto_liga_o_video_nao_deixa_etapa_para_a_proxima_chamada() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    c.midia.portao_video.fechar();

    c.g.ligar_video();
    rodar().await;
    c.g.desligar();
    rodar().await;
    c.midia.portao_video.abrir();
    c.passar(segundos(5)).await;

    assert_eq!(c.atual().etapa_video, None);
    assert_eq!(c.fase(), FaseChamada::Inativo);
}

#[tokio::test(start_paused = true)]
async fn _57_chat_guarda_a_conversa_do_chat_da_chamada() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;

    c.sinal(RECEBIDA, OUTRO, json!({"acao": "chat", "conversa_id": 77}))
        .await;

    assert_eq!(c.atual().conversa_chat_id, Some(77));
}

#[tokio::test(start_paused = true)]
async fn _57_chat_sem_conversa_valida_e_ignorado() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;

    c.sinal(RECEBIDA, OUTRO, json!({"acao": "chat", "conversa_id": 0}))
        .await;
    c.sinal(RECEBIDA, OUTRO, json!({"acao": "chat", "conversa_id": "x"}))
        .await;
    c.sinal(RECEBIDA, OUTRO, json!({"acao": "chat"})).await;
    assert_eq!(c.atual().conversa_chat_id, None);
    // O meu próprio sinal (de outro aparelho) também não.
    c.sinal(RECEBIDA, EU, json!({"acao": "chat", "conversa_id": 5})).await;
    assert_eq!(c.atual().conversa_chat_id, None);
    // A ação que o app não conhece passa sem mudar nada.
    let antes = c.atual();
    c.sinal(RECEBIDA, OUTRO, json!({"acao": "nova", "x": 1})).await;
    assert_eq!(c.atual(), antes);
}

#[tokio::test(start_paused = true)]
async fn microfone_liga_e_desliga() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;

    c.g.alternar_microfone();
    rodar().await;
    assert!(!c.atual().microfone_ligado);
    c.g.alternar_microfone();
    rodar().await;

    assert!(c.atual().microfone_ligado);
    assert_eq!(c.midia_com("microfone"), ["microfone false", "microfone true"]);
}

/// O som dos outros (a pílula "Som", TODO 6.15): começa ligado, alterna só com chamada e não mexe
/// no microfone; a chamada seguinte começa com ele ligado de novo.
#[tokio::test(start_paused = true)]
async fn o_som_dos_outros_liga_e_desliga_so_na_chamada() {
    let c = Cena::montar();
    c.g.alternar_som();
    rodar().await;
    assert!(c.atual().som_ligado, "sem chamada, nada muda");
    assert!(c.midia_com("som").is_empty());

    c.ativa_com_o_outro().await;
    assert!(c.atual().som_ligado);
    c.g.alternar_som();
    rodar().await;
    let atual = c.atual();
    assert!(!atual.som_ligado);
    assert!(atual.microfone_ligado, "o microfone continua");
    assert!(atual.resumo_para_registro().contains("som mudo"));
    c.g.alternar_som();
    rodar().await;
    assert!(c.atual().som_ligado);
    assert_eq!(c.midia_com("som"), ["som false", "som true"]);

    c.g.alternar_som();
    rodar().await;
    c.g.desligar();
    rodar().await;
    assert_eq!(c.atual().fase, FaseChamada::Inativo);
    assert!(c.atual().som_ligado, "a próxima chamada começa com o som");
}

#[tokio::test(start_paused = true)]
async fn a_camera_so_alterna_com_ela_aberta() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    // A chamada de áudio abriu só o microfone.
    c.g.alternar_camera();
    rodar().await;
    assert!(c.midia_com("camera").is_empty());
    assert!(!c.atual().camera_ligada);

    let v = Cena::montar();
    v.tocando(TipoChamada::Video, vec![p(OUTRO, Entrou)]).await;
    v.g.atender(false);
    rodar().await;
    v.g.alternar_camera();
    rodar().await;
    assert!(!v.atual().camera_ligada);
    v.g.alternar_camera();
    rodar().await;
    assert!(v.atual().camera_ligada);
    assert_eq!(v.midia_com("camera"), ["camera false", "camera true"]);
}

#[tokio::test(start_paused = true)]
async fn eventos_de_outra_chamada_nao_mexem_na_atual() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    let antes = c.remoto().len();

    c.saiu(99, OUTRO).await;
    c.recusou(99, OUTRO).await;
    c.entrou(99, OUTRO).await;
    c.finalizada(99).await;
    c.video_ativado(99, OUTRO).await;
    c.sinal(99, OUTRO, json!({"acao": "chat", "conversa_id": 5})).await;

    assert_eq!(c.fase(), FaseChamada::Ativa);
    assert_eq!(c.atual().conversa_chat_id, None);
    assert_eq!(c.remoto().len(), antes);
}

#[tokio::test(start_paused = true)]
async fn eventos_sem_chamada_nao_abrem_nada() {
    let c = Cena::montar();

    c.recusou(RECEBIDA, OUTRO).await;
    c.entrou(RECEBIDA, OUTRO).await;
    c.saiu(RECEBIDA, OUTRO).await;
    c.video_ativado(RECEBIDA, OUTRO).await;
    c.sinal(RECEBIDA, OUTRO, json!({"acao": "tela", "ativa": true})).await;
    c.recusou(RECEBIDA, EU).await;
    c.entrou(RECEBIDA, EU).await;

    assert_eq!(c.atual(), conversa_chamada::EstadoChamada::default());
    assert!(c.diario.linhas().is_empty(), "{:?}", c.diario.linhas());
}

// --- As pendentes e a sessão ---

#[tokio::test(start_paused = true)]
async fn pendente_recente_toca_e_repetida_nao_duplica() {
    let c = Cena::montar();
    c.remoto.definir_dados(chamada(
        RECEBIDA,
        TipoChamada::Audio,
        vec![p(OUTRO, Entrou), p(EU, Pendente)],
        StatusChamada::Pendente,
        OUTRO,
    ));
    c.passar(segundos(10)).await;

    c.g.avaliar_pendentes(vec![pendente(RECEBIDA, INICIO)]);
    rodar().await;
    c.g.avaliar_pendentes(vec![pendente(RECEBIDA, INICIO)]);
    rodar().await;

    assert!(c.atual().tocando());
    assert_eq!(c.remoto(), ["dados 20"]);
}

#[tokio::test(start_paused = true)]
async fn pendente_com_mais_de_25_s_vira_perdida_sem_tocar_e_sem_recusar() {
    let c = Cena::montar();
    c.passar(segundos(30)).await;

    c.g.avaliar_pendentes(vec![pendente(RECEBIDA, INICIO)]);
    rodar().await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    // O web e o Kotlin recusam; o desktop não, para não cortar o toque do celular (E1, S44).
    assert!(c.remoto().is_empty(), "{:?}", c.remoto());
    // E o 51 atrasado dela também não toca.
    c.recebida(RECEBIDA, OUTRO).await;
    assert_eq!(c.fase(), FaseChamada::Inativo);
}

#[tokio::test(start_paused = true)]
async fn o_fim_da_sessao_encerra_a_chamada_e_fecha_a_midia_sem_rest() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    let antes = c.remoto().len();

    let chamada = c.g.para_o_fim_da_sessao().upgrade().expect("o gerenciador vive");
    chamada.encerrar_pelo_fim_da_sessao().await;

    assert_eq!(c.fase(), FaseChamada::Inativo, "acabou antes de o futuro terminar");
    assert_eq!(c.midia().last().map(String::as_str), Some("encerrar"));
    assert_eq!(c.ativa(), Some(false));
    rodar().await;
    assert_eq!(c.remoto().len(), antes, "nada vai ao servidor");
}

#[tokio::test(start_paused = true)]
async fn o_fim_da_sessao_tocando_lembra_a_chamada_e_o_51_atrasado_nao_toca() {
    let c = Cena::montar();
    c.tocando_do_outro().await;

    let chamada = c.g.para_o_fim_da_sessao().upgrade().expect("o gerenciador vive");
    chamada.encerrar_pelo_fim_da_sessao().await;
    // A conta de volta (ou outra sessão da mesma) e o 51 repetido da chamada que tocava.
    c.recebida(RECEBIDA, OUTRO).await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    // Os dados de novo só para ver se foi o "Chamar de novo" (FC-726): não foi, não toca.
    assert_eq!(c.remoto(), ["dados 20", "dados 20"]);
    assert!(c.remoto_com("recusar").is_empty());
}

#[tokio::test(start_paused = true)]
async fn o_fim_da_sessao_sem_chamada_nao_faz_nada_e_o_gerenciador_que_saiu_nao_e_chamado() {
    let c = Cena::montar();
    let chamada = c.g.para_o_fim_da_sessao();
    chamada.upgrade().expect("vive").encerrar_pelo_fim_da_sessao().await;
    assert!(c.diario.linhas().is_empty());

    drop(c);
    // A tarefa do socket, abortada com o gerenciador, sai na próxima volta do runtime.
    rodar().await;
    assert!(chamada.upgrade().is_none(), "o núcleo guarda só a referência fraca");
}

// --- Adicionar à chamada (6.13) ---

#[tokio::test(start_paused = true)]
async fn adicionar_manda_um_put_por_pessoa_e_atualiza_os_dados() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;

    c.g.adicionar(vec![TERCEIRO, 40, TERCEIRO]);
    rodar().await;

    assert_eq!(c.remoto_com("adicionar"), ["adicionar 20 9", "adicionar 20 40"]);
    assert_eq!(c.remoto().last().map(String::as_str), Some("dados 20"));
    let ids: Vec<i64> = c
        .atual()
        .dados
        .expect("dados")
        .participantes
        .iter()
        .map(|p| p.usuario_id)
        .collect();
    assert!(ids.contains(&TERCEIRO) && ids.contains(&40), "{ids:?}");
}

#[tokio::test(start_paused = true)]
async fn adicionar_recusado_avisa_com_o_texto_do_servidor() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    c.remoto
        .falhar(|f| f.adicionar = Some(proibido("Você não pode adicionar pessoas.")));
    c.avisos();

    c.g.adicionar(vec![TERCEIRO]);
    rodar().await;

    assert_eq!(
        c.avisos(),
        [AvisoChamada::Falhou(Some("Você não pode adicionar pessoas.".into()))]
    );
}

#[tokio::test(start_paused = true)]
async fn adicionar_so_vale_com_a_chamada_ativa() {
    let c = Cena::montar();
    c.tocando_do_outro().await;

    c.g.adicionar(vec![TERCEIRO]);
    rodar().await;

    assert!(c.remoto_com("adicionar").is_empty());
}

// --- Chamar de novo (FC-726) ---

#[tokio::test(start_paused = true)]
async fn chamar_de_novo_usa_os_dados_que_o_servidor_devolve() {
    let c = Cena::montar();
    c.ativa_recebida(vec![p(OUTRO, Entrou), p(TERCEIRO, Recusou)]).await;

    let resultado = c.g.chamar_novamente(TERCEIRO).await;

    assert_eq!(resultado, Ok(()));
    assert_eq!(c.remoto().last().map(String::as_str), Some("chamar_novamente 20 9"));
    let terceiro = c
        .atual()
        .dados
        .and_then(|d| d.participantes.into_iter().find(|p| p.usuario_id == TERCEIRO))
        .map(|p| p.status);
    assert_eq!(terceiro, Some(Pendente));
}

#[tokio::test(start_paused = true)]
async fn chamar_de_novo_recusado_pelo_servidor_rele_os_dados_e_devolve_o_erro() {
    let c = Cena::montar();
    c.ativa_recebida(vec![p(OUTRO, Entrou), p(TERCEIRO, Recusou)]).await;
    let erro = ErroApi::Servidor {
        status: 400,
        detalhe: "Só dá para chamar de novo quem não atendeu".into(),
    };
    c.remoto.falhar(|f| f.chamar_novamente = Some(erro.clone()));
    // Enquanto isso, o terceiro entrou.
    c.remoto.mudar_status(RECEBIDA, TERCEIRO, Entrou);

    let resultado = c.g.chamar_novamente(TERCEIRO).await;

    assert_eq!(resultado, Err(erro));
    assert_eq!(c.remoto().last().map(String::as_str), Some("dados 20"));
    let terceiro = c
        .atual()
        .dados
        .and_then(|d| d.participantes.into_iter().find(|p| p.usuario_id == TERCEIRO))
        .map(|p| p.status);
    assert_eq!(terceiro, Some(Entrou));
}

#[tokio::test(start_paused = true)]
async fn chamar_de_novo_sem_chamada_nao_chama_o_servidor() {
    let c = Cena::montar();

    assert_eq!(c.g.chamar_novamente(TERCEIRO).await, Ok(()));
    assert!(c.remoto().is_empty());
}

#[tokio::test(start_paused = true)]
async fn _57_participantes_rele_os_dados_da_chamada() {
    let c = Cena::montar();
    c.ativa_recebida(vec![p(OUTRO, Entrou), p(TERCEIRO, Recusou)]).await;
    c.remoto.mudar_status(RECEBIDA, TERCEIRO, Pendente);

    c.sinal(RECEBIDA, OUTRO, json!({"acao": "participantes"})).await;

    assert_eq!(c.remoto().last().map(String::as_str), Some("dados 20"));
    let terceiro = c
        .atual()
        .dados
        .and_then(|d| d.participantes.into_iter().find(|p| p.usuario_id == TERCEIRO))
        .map(|p| p.status);
    assert_eq!(terceiro, Some(Pendente));
}

#[test]
fn convidados_aguardando_tocando_ou_que_nao_atenderam_sem_mim_sem_conectados_e_sem_quem_ja_entrou() {
    let mut entrou_e_recusou = p(41, Recusou);
    entrou_e_recusou.entrou_em = Some(INICIO);
    let dados = chamada(
        RECEBIDA,
        TipoChamada::Video,
        vec![
            p(EU, Entrou),
            p(OUTRO, Entrou),
            p(TERCEIRO, Recusou),
            p(40, Pendente),
            // Entrou, saiu e depois recusou o "Chamar de novo" de outro: não pode ser chamado de novo.
            entrou_e_recusou,
            p(42, Saiu),
            // Ainda pendente para o servidor, mas já conectado aqui.
            p(43, Pendente),
        ],
        StatusChamada::EmAndamento,
        OUTRO,
    );

    let conectados = BTreeSet::from([OUTRO, 43]);
    let aguardando: Vec<i64> = convidados_aguardando(Some(&dados), EU, &conectados)
        .iter()
        .map(|p| p.usuario_id)
        .collect();

    assert_eq!(aguardando, [TERCEIRO, 40]);
    assert!(convidados_aguardando(None, EU, &BTreeSet::new()).is_empty());
}

// --- A tela e o ponteiro dos outros (6.13) ---

#[tokio::test(start_paused = true)]
async fn tela_compartilhada_vai_para_o_destaque_e_ao_parar_volta_a_grade_sem_os_ponteiros_dela() {
    let c = Cena::montar();
    c.ativa_recebida(vec![p(OUTRO, Entrou), p(TERCEIRO, Entrou)]).await;

    c.sinal(RECEBIDA, OUTRO, json!({"acao": "tela", "ativa": true})).await;
    assert_eq!(c.atual().telas, BTreeSet::from([OUTRO]));
    assert_eq!(c.atual().exibicao, Exibicao::destaque(OUTRO));

    c.sinal(
        RECEBIDA,
        TERCEIRO,
        json!({"acao": "ponteiro", "alvo": OUTRO, "x": 0.25, "y": 0.5}),
    )
    .await;
    let ponteiro = c.atual().ponteiros.get(&TERCEIRO).cloned().expect("o ponteiro");
    assert_eq!(
        (ponteiro.alvo, ponteiro.x, ponteiro.nome.as_str()),
        (OUTRO, 0.25, "Usuário 9")
    );

    c.sinal(RECEBIDA, OUTRO, json!({"acao": "tela", "ativa": false})).await;
    assert!(c.atual().telas.is_empty());
    assert!(c.atual().ponteiros.is_empty());
    assert_eq!(c.atual().exibicao, Exibicao::default());
}

#[tokio::test(start_paused = true)]
async fn o_ponteiro_fora_da_imagem_fica_na_borda_e_quem_nao_esta_nos_dados_e_participante() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    c.sinal(RECEBIDA, OUTRO, json!({"acao": "tela", "ativa": true})).await;

    c.sinal(
        RECEBIDA,
        55,
        json!({"acao": "ponteiro", "alvo": OUTRO, "x": "1.7", "y": -3}),
    )
    .await;

    let ponteiro = c.atual().ponteiros.get(&55).cloned().expect("o ponteiro");
    assert_eq!((ponteiro.x, ponteiro.y), (1.0, 0.0));
    assert_eq!(ponteiro.nome, "Participante");
    assert_eq!(ponteiro.em, INICIO);
}

#[tokio::test(start_paused = true)]
async fn escolhendo_a_tela_aparece_ate_a_tela_chegar_a_escolha_fechar_ou_a_pessoa_sair() {
    let c = Cena::montar();
    c.ativa_recebida(vec![p(OUTRO, Entrou), p(TERCEIRO, Entrou)]).await;

    c.sinal(RECEBIDA, OUTRO, json!({"acao": "escolhendo", "ativa": true}))
        .await;
    c.sinal(RECEBIDA, TERCEIRO, json!({"acao": "escolhendo", "ativa": true}))
        .await;
    assert_eq!(c.atual().escolhendo_tela, BTreeSet::from([OUTRO, TERCEIRO]));
    // Escolheu: o aviso da tela substitui.
    c.sinal(RECEBIDA, OUTRO, json!({"acao": "tela", "ativa": true})).await;
    assert_eq!(c.atual().escolhendo_tela, BTreeSet::from([TERCEIRO]));
    // Fechou sem escolher.
    c.sinal(RECEBIDA, TERCEIRO, json!({"acao": "escolhendo", "ativa": false}))
        .await;
    assert!(c.atual().escolhendo_tela.is_empty());
    // Saiu da chamada no meio da escolha.
    c.sinal(RECEBIDA, TERCEIRO, json!({"acao": "escolhendo", "ativa": true}))
        .await;
    c.saiu(RECEBIDA, TERCEIRO).await;
    assert!(c.atual().escolhendo_tela.is_empty());
}

#[tokio::test(start_paused = true)]
async fn ver_a_tela_de_alguem_avisa_quem_compartilha_uma_vez_por_compartilhamento() {
    let c = Cena::montar();
    c.ativa_recebida(vec![p(OUTRO, Entrou), p(TERCEIRO, Entrou)]).await;

    // Sem a tela do Outro: nada vai.
    c.g.avisar_tela_vista(OUTRO);
    rodar().await;
    assert!(c.diario.de("sinal").is_empty());

    c.sinal(RECEBIDA, OUTRO, json!({"acao": "tela", "ativa": true})).await;
    c.g.avisar_tela_vista(OUTRO);
    c.g.avisar_tela_vista(OUTRO);
    rodar().await;
    assert_eq!(c.diario.de("sinal"), ["20 vendo 8"]);

    // Parou e voltou a compartilhar: avisa de novo.
    c.sinal(RECEBIDA, OUTRO, json!({"acao": "tela", "ativa": false})).await;
    c.sinal(RECEBIDA, OUTRO, json!({"acao": "tela", "ativa": true})).await;
    c.g.avisar_tela_vista(OUTRO);
    rodar().await;
    assert_eq!(c.diario.de("sinal"), ["20 vendo 8", "20 vendo 8"]);
}

#[tokio::test(start_paused = true)]
async fn o_aviso_da_tela_vista_com_o_socket_fechado_vai_na_proxima_vez() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    c.sinal(RECEBIDA, OUTRO, json!({"acao": "tela", "ativa": true})).await;
    c.sinais.definir_aberto(false);

    c.g.avisar_tela_vista(OUTRO);
    rodar().await;
    c.sinais.definir_aberto(true);
    c.g.avisar_tela_vista(OUTRO);
    rodar().await;

    assert_eq!(c.diario.de("sinal"), ["20 vendo 8 (fechado)", "20 vendo 8"]);
}

#[tokio::test(start_paused = true)]
async fn ponteiro_sem_posicao_sai_e_sem_atualizar_some_em_5_s() {
    let c = Cena::montar();
    c.ativa_recebida(vec![p(OUTRO, Entrou), p(TERCEIRO, Entrou)]).await;
    let ponteiro = |x: serde_json::Value| json!({"acao": "ponteiro", "alvo": OUTRO, "x": x, "y": 0.5});

    c.sinal(RECEBIDA, TERCEIRO, ponteiro(json!(0.1))).await;
    c.sinal(RECEBIDA, TERCEIRO, ponteiro(json!(null))).await;
    assert!(c.atual().ponteiros.is_empty());

    c.sinal(RECEBIDA, TERCEIRO, ponteiro(json!(0.2))).await;
    c.passar(segundos(3)).await;
    assert_eq!(c.atual().ponteiros.len(), 1);
    c.passar(Duration::from_secs(PONTEIRO_SOME.whole_seconds().unsigned_abs()))
        .await;
    assert!(c.atual().ponteiros.is_empty());
}

// --- Somente recepção (6.13) ---

#[tokio::test(start_paused = true)]
async fn quem_entrou_so_recebendo_ativa_o_microfone_e_passa_a_publicar() {
    let c = Cena::montar();
    c.midia.configurar(|m| m.local = MidiaLocal::Nenhuma);
    c.tocando(TipoChamada::Video, vec![p(OUTRO, Entrou)]).await;
    c.g.atender(false);
    rodar().await;
    assert_eq!(c.atual().midia_local, MidiaLocal::Nenhuma);

    c.midia.configurar(|m| m.local = MidiaLocal::AudioVideo);
    c.g.ativar_transmissao(false);
    rodar().await;

    assert_eq!(c.atual().midia_local, MidiaLocal::Audio);
    assert!(c.atual().microfone_ligado);
    let midia = c.midia();
    let abrir = midia.iter().rposition(|l| l == "abrir video=false");
    let publicar = midia.iter().rposition(|l| l == "publicar 20");
    assert!(abrir.is_some() && abrir < publicar, "{midia:?}");
}

#[tokio::test(start_paused = true)]
async fn ativar_a_camera_de_quem_so_recebia_publica_com_video() {
    let c = Cena::montar();
    c.midia.configurar(|m| m.local = MidiaLocal::Nenhuma);
    c.tocando(TipoChamada::Video, vec![p(OUTRO, Entrou)]).await;
    c.g.atender(false);
    rodar().await;

    c.midia.configurar(|m| m.local = MidiaLocal::AudioVideo);
    c.g.ativar_transmissao(true);
    rodar().await;

    assert_eq!(c.atual().midia_local, MidiaLocal::AudioVideo);
    assert!(c.atual().camera_ligada);
}

#[tokio::test(start_paused = true)]
async fn ativar_sem_conseguir_o_microfone_avisa_e_continua_so_recebendo() {
    let c = Cena::montar();
    c.midia.configurar(|m| m.local = MidiaLocal::Nenhuma);
    c.tocando_do_outro().await;
    c.g.atender(false);
    rodar().await;
    c.avisos();

    c.g.ativar_transmissao(false);
    rodar().await;

    assert_eq!(c.avisos(), [AvisoChamada::MicrofoneIndisponivel]);
    assert_eq!(c.atual().midia_local, MidiaLocal::Nenhuma);
}

// --- O chat da chamada (6.13) ---

#[tokio::test(start_paused = true)]
async fn garantir_o_chat_cria_uma_vez_e_depois_usa_a_conversa_guardada() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;

    let primeiro = c.g.garantir_chat().await;
    let segundo = c.g.garantir_chat().await;

    assert_eq!((primeiro, segundo), (Some(CONVERSA_DO_CHAT), Some(CONVERSA_DO_CHAT)));
    assert_eq!(c.remoto_com("chat"), ["chat 20"]);
    assert_eq!(c.atual().conversa_chat_id, Some(CONVERSA_DO_CHAT));
}

#[tokio::test(start_paused = true)]
async fn garantir_o_chat_sem_chamada_devolve_nada() {
    let c = Cena::montar();

    assert_eq!(c.g.garantir_chat().await, None);
    assert!(c.remoto().is_empty());
}

// --- O modo de exibição ---

#[tokio::test(start_paused = true)]
async fn apenas_assistir_abre_em_tela_unica_em_quem_ligou_o_video() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    c.video_ativado(RECEBIDA, OUTRO).await;

    c.g.responder_video(false);
    rodar().await;

    assert_eq!(c.atual().exibicao, Exibicao::unica(Some(OUTRO)));
}

#[tokio::test(start_paused = true)]
async fn transmitir_tambem_nao_muda_o_modo_de_exibicao() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    c.video_ativado(RECEBIDA, OUTRO).await;

    c.g.responder_video(true);
    rodar().await;

    assert_eq!(c.atual().exibicao, Exibicao::default());
}

#[tokio::test(start_paused = true)]
async fn atender_so_assistindo_uma_chamada_de_video_abre_em_tela_unica_em_quem_ligou() {
    let c = Cena::montar();
    c.tocando(TipoChamada::Video, vec![p(OUTRO, Entrou)]).await;

    c.g.atender(true);
    rodar().await;

    assert_eq!(c.atual().exibicao, Exibicao::unica(Some(OUTRO)));
}

#[tokio::test(start_paused = true)]
async fn atender_com_camera_fica_na_grade() {
    let c = Cena::montar();
    c.tocando(TipoChamada::Video, vec![p(OUTRO, Entrou)]).await;

    c.g.atender(false);
    rodar().await;

    assert_eq!(c.atual().exibicao, Exibicao::default());
}

#[tokio::test(start_paused = true)]
async fn exibir_destaque_trocar_o_destacado_voltar_a_grade_e_a_proxima_chamada_comeca_na_grade() {
    let c = Cena::montar();
    c.ativa_recebida(vec![p(OUTRO, Entrou), p(TERCEIRO, Entrou)]).await;

    c.g.exibir(ModoExibicao::Destaque, Some(OUTRO));
    rodar().await;
    assert_eq!(c.atual().exibicao, Exibicao::destaque(OUTRO));
    // Trocar só o modo mantém quem estava em destaque.
    c.g.exibir(ModoExibicao::Unica, None);
    rodar().await;
    assert_eq!(c.atual().exibicao, Exibicao::unica(Some(OUTRO)));
    c.g.exibir(ModoExibicao::Grade, Some(TERCEIRO));
    rodar().await;
    assert_eq!(c.atual().exibicao, Exibicao::default());

    c.g.exibir(ModoExibicao::Destaque, Some(TERCEIRO));
    rodar().await;
    c.finalizada(RECEBIDA).await;
    assert_eq!(c.atual().exibicao, Exibicao::default());
    // Sem chamada, o exibir não muda nada.
    c.g.exibir(ModoExibicao::Destaque, Some(TERCEIRO));
    rodar().await;
    assert_eq!(c.atual().exibicao, Exibicao::default());
}

// --- O desktop: o encerrar, o toque, o registro e o encerrando ---

#[tokio::test(start_paused = true)]
async fn o_encerrar_segue_a_ordem_e_a_segunda_vez_nao_faz_nada() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    c.diario.limpar();

    c.g.encerrar().await;
    c.g.encerrar().await;
    rodar().await;

    assert_eq!(
        c.diario.linhas(),
        [
            "midia: apagar_os_recursos",
            "midia: encerrar",
            "toque: parar",
            "toasts: fechar",
            // O estado muda por último: as janelas ainda veem a chamada.
            "janelas: fechar (fase ativa)",
        ]
    );
    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(c.ativa(), Some(false));
}

#[tokio::test(start_paused = true)]
async fn o_52_repetido_encerra_uma_vez_so() {
    let c = Cena::montar();
    c.tocando_do_outro().await;
    c.diario.limpar();

    c.finalizada(RECEBIDA).await;
    c.finalizada(RECEBIDA).await;

    assert_eq!(c.diario.de("midia"), ["apagar_os_recursos", "encerrar"]);
    assert_eq!(c.diario.de("janelas"), ["fechar (fase recebendo)"]);
    assert_eq!(c.diario.de("toasts"), ["fechar"]);
}

#[tokio::test(start_paused = true)]
async fn desligar_apaga_os_recursos_antes_de_soltar_a_midia_e_avisa_o_servidor_depois() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    c.diario.limpar();

    c.g.desligar();
    rodar().await;

    let linhas = c.diario.linhas();
    let posicao = |linha: &str| linhas.iter().position(|l| l == linha);
    assert!(
        posicao("midia: apagar_os_recursos") < posicao("midia: encerrar"),
        "{linhas:?}"
    );
    assert!(posicao("midia: encerrar") < posicao("remoto: sair 20"), "{linhas:?}");
    assert_eq!(c.fase(), FaseChamada::Inativo);
}

#[tokio::test(start_paused = true)]
async fn durante_o_encerrando_o_51_de_outra_e_ocupado_e_o_52_encerra_na_hora() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    c.remoto.portao_sair.fechar();
    c.g.desligar();
    rodar().await;
    assert_eq!(c.fase(), FaseChamada::Encerrando);

    c.recebida(99, TERCEIRO).await;
    assert_eq!(c.remoto_com("recusar"), ["recusar 99 nao_atendeu"]);
    assert_eq!(c.fase(), FaseChamada::Encerrando);

    c.finalizada(RECEBIDA).await;
    assert_eq!(c.fase(), FaseChamada::Inativo);
    c.remoto.portao_sair.abrir();
    rodar().await;
    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(c.remoto_com("sair"), ["sair 20"]);
}

#[tokio::test(start_paused = true)]
async fn o_toque_acompanha_o_estado() {
    let c = Cena::montar();
    c.tocando_do_outro().await;
    assert_eq!(c.diario.de("toque"), ["tocar recebida"]);

    c.g.atender(false);
    rodar().await;
    assert_eq!(c.diario.de("toque"), ["tocar recebida", "parar"]);
    assert_eq!(c.toque.tocando(), None);

    c.finalizada(RECEBIDA).await;
    // O encerrar para o toque de novo, na ordem dele (sem toque, nada muda no de verdade).
    assert_eq!(c.diario.de("toque"), ["tocar recebida", "parar", "parar"]);
}

#[tokio::test(start_paused = true)]
async fn a_regra_d14_liga_com_a_chamada_e_desliga_no_fim() {
    let c = Cena::montar();
    c.tocando_do_outro().await;
    c.g.atender(false);
    rodar().await;
    c.finalizada(RECEBIDA).await;
    c.ligando(&[OUTRO]).await;
    c.g.desligar();
    rodar().await;

    assert_eq!(*c.d14.lock().expect("d14"), [true, false, true, false]);
}

#[tokio::test(start_paused = true)]
async fn o_resumo_do_registro_nao_leva_nomes() {
    let c = Cena::montar();
    assert_eq!(c.atual().resumo_para_registro(), "sem chamada");
    c.ativa_com_o_outro().await;
    c.sinal(RECEBIDA, OUTRO, json!({"acao": "tela", "ativa": true})).await;

    let resumo = c.atual().resumo_para_registro();

    assert_eq!(
        resumo,
        "ativa chamada 20 (audio, ligou: 8); mídia audio, microfone ligado, câmera desligada; \
         participantes: 8 entrou, 7 pendente; compartilhando a tela: 8; exibição destaque"
    );
    assert!(!resumo.contains("Usuário"));
}

#[tokio::test(start_paused = true)]
async fn a_chamada_de_dados_trocados_no_monitor_fica_com_os_novos() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    let mut dados = com_status(&c.remoto.dados_de(RECEBIDA).expect("dados"), TERCEIRO, Entrou);
    dados.conversa_chat_id = Some(88);
    c.remoto.definir_dados(dados);

    c.passar(INTERVALO_MONITOR + UM_INSTANTE).await;

    assert_eq!(c.atual().conversa_chat_id, Some(88));
}
