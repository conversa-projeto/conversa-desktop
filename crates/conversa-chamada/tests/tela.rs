//! A minha tela (TODO 6.31, FC-902, CHA-02, CHA-15; o `iniciarChamada(…, comTela)`, o
//! `compartilharTela` e o `pararCompartilhamento` do `stores/call.ts` do web): a escolha só pelo
//! clique, o `escolhendo` e o `tela` pelo sinal 57 (doc 01 §9.11), o "Vendo sua tela:" e o parar.
//! Nada é capturado de verdade: a [`CapturaFalsa`](conversa_chamada::falsos::CapturaFalsa) só
//! anota, e as linhas `captura: …` do diário provam que nada foi capturado antes da escolha.

mod comum;

use comum::*;
use conversa_chamada::falsos::CHAMADA_INICIADA;
use conversa_chamada::{AvisoChamada, FaseChamada, FonteDeTela, TipoDeFonte};
use conversa_modelo::chamada::StatusParticipante::Entrou;
use conversa_modelo::chamada::TipoChamada;
use serde_json::json;

fn monitor() -> FonteDeTela {
    FonteDeTela {
        tipo: TipoDeFonte::Monitor,
        id: 1,
        titulo: "Tela 1".into(),
    }
}

fn janela() -> FonteDeTela {
    FonteDeTela {
        tipo: TipoDeFonte::Janela,
        id: 501,
        titulo: "Bloco de Notas".into(),
    }
}

/// Atendi a recebida de vídeo do Outro: ativa, e o diário começa limpo.
async fn ativa_de_video(c: &Cena) {
    c.tocando(TipoChamada::Video, vec![p(OUTRO, Entrou)]).await;
    c.g.atender(false);
    rodar().await;
    c.remoto.mudar_status(RECEBIDA, EU, Entrou);
    assert_eq!(c.fase(), FaseChamada::Ativa);
    assert_eq!(c.atual().tipo, TipoChamada::Video);
    c.diario.limpar();
}

/// Na chamada de vídeo, compartilhando a janela do Bloco de Notas com o som.
async fn compartilhando(c: &Cena) {
    ativa_de_video(c).await;
    c.g.abrir_escolha_de_tela();
    rodar().await;
    c.g.escolher_tela(janela(), true);
    rodar().await;
    assert!(c.atual().telas.contains(&EU), "compartilhando: {:?}", c.atual());
}

// --- CHA-02: o "Compartilhar tela" do cabeçalho do chat ---

#[tokio::test(start_paused = true)]
async fn iniciar_compartilhando_abre_a_escolha_e_nada_mais() {
    let c = Cena::montar();

    c.g.ligar_com_tela(vec![OUTRO], Some(42));
    rodar().await;

    let escolha = c.atual().escolha_de_tela.expect("a escolha aberta");
    assert!(escolha.ao_ligar, "a escolha é a de antes de ligar");
    assert!(!escolha.procurando);
    assert_eq!(escolha.fontes, [monitor(), janela()]);
    assert_eq!(c.fase(), FaseChamada::Inativo, "nada foi chamado ainda");
    assert_eq!(c.diario.de("captura"), ["fontes"], "só listou: nada foi capturado");
    assert!(c.remoto().is_empty(), "nada foi ao servidor: {:?}", c.remoto());
    assert!(c.diario.de("sinal").is_empty(), "nenhum sinal sem chamada");
    assert!(c.midia().is_empty(), "nem o microfone abriu: {:?}", c.midia());
    assert_eq!(c.ativa(), None, "a regra D14 não muda sem chamada");
}

#[tokio::test(start_paused = true)]
async fn cancelar_a_escolha_do_chat_nao_chama_nem_envia_nada() {
    let c = Cena::montar();
    c.g.ligar_com_tela(vec![OUTRO], Some(42));
    rodar().await;

    c.g.cancelar_escolha_de_tela();
    rodar().await;

    assert_eq!(c.atual().escolha_de_tela, None);
    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(c.diario.de("captura"), ["fontes"], "nada foi capturado");
    assert!(c.remoto().is_empty(), "nada foi ao servidor: {:?}", c.remoto());
    assert!(c.diario.de("sinal").is_empty());
    assert!(c.midia().is_empty());

    // Escolher depois de cancelar não faz nada.
    c.g.escolher_tela(monitor(), false);
    rodar().await;
    assert_eq!(c.diario.de("captura"), ["fontes"]);
    assert!(c.remoto().is_empty());
}

#[tokio::test(start_paused = true)]
async fn escolher_no_chat_liga_o_video_ja_com_a_tela_e_avisa() {
    let c = Cena::montar();
    c.g.ligar_com_tela(vec![OUTRO], Some(42));
    rodar().await;

    c.g.escolher_tela(monitor(), false);
    rodar().await;

    assert_eq!(c.fase(), FaseChamada::Chamando);
    assert_eq!(c.atual().tipo, TipoChamada::Video);
    assert_eq!(c.atual().escolha_de_tela, None, "a escolha fechou");
    assert!(c.atual().telas.contains(&EU), "a chamada nasce compartilhando");
    assert_eq!(c.diario.de("captura"), ["fontes", "iniciar monitor 1 som=false"]);
    assert_eq!(c.remoto_com("iniciar"), ["iniciar video [7, 8] conversa 42"]);
    assert_eq!(
        c.midia_com("abrir"),
        ["abrir video=false"],
        "a câmera não abre: o vídeo é a tela"
    );
    assert_eq!(c.midia_com("tela"), ["tela true"]);
    assert_eq!(
        c.diario.de("sinal"),
        [format!("{CHAMADA_INICIADA} tela ativa=true")],
        "o aviso da tela vai com a chamada criada (sem o escolhendo: não havia chamada)"
    );
    // A captura começa antes de chamar, e o aviso só depois de a chamada existir.
    let linhas = c.diario.linhas();
    let posicao = |linha: &str| linhas.iter().position(|l| l.starts_with(linha)).expect(linha);
    assert!(posicao("captura: iniciar") < posicao("remoto: iniciar"));
    assert!(posicao("remoto: iniciar") < posicao("sinal: "));
}

#[tokio::test(start_paused = true)]
async fn a_chamada_com_a_tela_que_o_servidor_recusa_para_a_captura() {
    let c = Cena::montar();
    c.remoto.falhar(|f| {
        f.iniciar = Some(conversa_rede::ErroApi::SemConexao {
            motivo: "sem rede (teste)".into(),
        })
    });
    c.g.ligar_com_tela(vec![OUTRO], Some(42));
    rodar().await;
    c.g.escolher_tela(monitor(), false);
    rodar().await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(
        c.diario.de("captura"),
        ["fontes", "iniciar monitor 1 som=false", "parar"]
    );
    assert!(c.diario.de("sinal").is_empty(), "sem chamada, nenhum aviso");
}

#[tokio::test(start_paused = true)]
async fn iniciar_compartilhando_com_outra_chamada_avisa_e_nao_abre() {
    let c = Cena::montar();
    ativa_de_video(&c).await;
    let _ = c.avisos();

    c.g.ligar_com_tela(vec![TERCEIRO], Some(43));
    rodar().await;

    assert_eq!(c.avisos(), [AvisoChamada::JaEmChamada]);
    assert_eq!(c.atual().escolha_de_tela, None);
    assert!(c.diario.de("captura").is_empty());
}

#[tokio::test(start_paused = true)]
async fn sem_captura_o_compartilhar_avisa_e_nao_lista_nada() {
    let c = Cena::montar();
    c.captura.definir_ausente(true);

    c.g.ligar_com_tela(vec![OUTRO], Some(42));
    rodar().await;

    assert_eq!(c.avisos(), [AvisoChamada::TelaIndisponivel]);
    assert_eq!(c.atual().escolha_de_tela, None);
    assert!(c.diario.de("captura").is_empty(), "nem listou");
    assert!(c.remoto().is_empty());
    assert!(!c.g.pode_compartilhar_tela());
}

// --- CHA-15: o "Compartilhar tela" da janela da chamada ---

#[tokio::test(start_paused = true)]
async fn na_chamada_o_compartilhar_avisa_o_escolhendo_e_depois_a_tela() {
    let c = Cena::montar();
    ativa_de_video(&c).await;

    c.g.abrir_escolha_de_tela();
    rodar().await;

    let escolha = c.atual().escolha_de_tela.expect("a escolha aberta");
    assert!(!escolha.ao_ligar);
    assert_eq!(c.diario.de("sinal"), ["20 escolhendo ativa=true"]);
    assert_eq!(c.diario.de("captura"), ["fontes"], "só listou");
    assert!(!c.atual().telas.contains(&EU));

    c.g.escolher_tela(janela(), true);
    rodar().await;

    let atual = c.atual();
    assert!(atual.telas.contains(&EU));
    assert!(atual.som_da_tela, "com o som do computador (CHA-15)");
    assert_eq!(atual.escolha_de_tela, None);
    assert_eq!(c.diario.de("captura"), ["fontes", "iniciar janela 501 som=true"]);
    assert_eq!(c.midia_com("tela"), ["tela true"], "a tela no lugar da câmera");
    assert_eq!(
        c.diario.de("sinal"),
        ["20 escolhendo ativa=true", "20 tela ativa=true"],
        "o aviso da tela substitui o escolhendo"
    );
}

#[tokio::test(start_paused = true)]
async fn cancelar_na_chamada_so_desfaz_o_escolhendo() {
    let c = Cena::montar();
    ativa_de_video(&c).await;
    c.g.abrir_escolha_de_tela();
    rodar().await;

    c.g.cancelar_escolha_de_tela();
    rodar().await;

    assert_eq!(c.atual().escolha_de_tela, None);
    assert!(!c.atual().telas.contains(&EU));
    assert_eq!(c.diario.de("captura"), ["fontes"], "nada foi capturado");
    assert!(c.midia_com("tela").is_empty());
    assert_eq!(
        c.diario.de("sinal"),
        ["20 escolhendo ativa=true", "20 escolhendo ativa=false"],
        "nenhum aviso de tela"
    );
}

#[tokio::test(start_paused = true)]
async fn a_captura_que_falha_desfaz_o_escolhendo_e_avisa() {
    let c = Cena::montar();
    ativa_de_video(&c).await;
    let _ = c.avisos();
    c.captura.definir_falha(true);
    c.g.abrir_escolha_de_tela();
    rodar().await;

    c.g.escolher_tela(monitor(), false);
    rodar().await;

    assert_eq!(c.avisos(), [AvisoChamada::TelaIndisponivel]);
    assert!(!c.atual().telas.contains(&EU));
    assert!(c.midia_com("tela").is_empty());
    assert_eq!(
        c.diario.de("sinal"),
        ["20 escolhendo ativa=true", "20 escolhendo ativa=false"]
    );
}

#[tokio::test(start_paused = true)]
async fn a_fonte_que_nao_estava_na_escolha_e_recusada() {
    let c = Cena::montar();
    ativa_de_video(&c).await;
    c.g.abrir_escolha_de_tela();
    rodar().await;

    c.g.escolher_tela(
        FonteDeTela {
            tipo: TipoDeFonte::Janela,
            id: 999,
            titulo: "Outra".into(),
        },
        false,
    );
    rodar().await;

    assert_eq!(c.diario.de("captura"), ["fontes"], "nada foi capturado");
    assert!(c.atual().escolha_de_tela.is_some(), "a escolha continua aberta");
}

#[tokio::test(start_paused = true)]
async fn as_fontes_que_chegam_depois_de_cancelar_nao_reabrem_a_escolha() {
    let c = Cena::montar();
    ativa_de_video(&c).await;
    c.captura.portao_fontes.fechar();
    c.g.abrir_escolha_de_tela();
    rodar().await;
    assert!(c.atual().escolha_de_tela.as_ref().is_some_and(|e| e.procurando));

    c.g.cancelar_escolha_de_tela();
    rodar().await;
    c.captura.portao_fontes.abrir();
    rodar().await;

    assert_eq!(c.atual().escolha_de_tela, None);
}

#[tokio::test(start_paused = true)]
async fn na_chamada_de_audio_o_compartilhar_nao_abre() {
    let c = Cena::montar();
    c.ativa_com_o_outro().await;
    c.diario.limpar();

    c.g.abrir_escolha_de_tela();
    rodar().await;

    assert_eq!(c.atual().escolha_de_tela, None);
    assert!(c.diario.de("captura").is_empty());
    assert!(c.diario.de("sinal").is_empty());
}

#[tokio::test(start_paused = true)]
async fn vendo_sua_tela_marca_quem_ja_ve_e_parar_desliga() {
    let c = Cena::montar();
    compartilhando(&c).await;

    // O Outro já vê a minha tela; o aviso para a tela de outra pessoa não conta.
    c.sinal(RECEBIDA, OUTRO, json!({"acao": "vendo", "alvo": EU})).await;
    c.sinal(RECEBIDA, TERCEIRO, json!({"acao": "vendo", "alvo": OUTRO}))
        .await;
    assert_eq!(c.atual().vendo_minha_tela.iter().copied().collect::<Vec<_>>(), [OUTRO]);

    c.g.parar_tela();
    rodar().await;

    let atual = c.atual();
    assert!(!atual.telas.contains(&EU));
    assert!(!atual.som_da_tela);
    assert!(atual.vendo_minha_tela.is_empty());
    assert_eq!(c.fase(), FaseChamada::Ativa, "a chamada continua");
    assert_eq!(c.diario.de("captura").last().map(String::as_str), Some("parar"));
    assert_eq!(c.midia_com("tela"), ["tela true", "tela false"], "a câmera volta");
    assert_eq!(
        c.diario.de("sinal").last().map(String::as_str),
        Some("20 tela ativa=false")
    );

    // Parar de novo não faz nada.
    c.diario.limpar();
    c.g.parar_tela();
    rodar().await;
    assert!(c.diario.de("captura").is_empty());
    assert!(c.diario.de("sinal").is_empty());
    assert!(c.midia_com("tela").is_empty());
}

#[tokio::test(start_paused = true)]
async fn quem_entra_depois_sabe_da_minha_tela() {
    let c = Cena::montar();
    compartilhando(&c).await;
    c.diario.limpar();

    c.entrou(RECEBIDA, TERCEIRO).await;

    assert_eq!(c.diario.de("sinal"), ["20 tela ativa=true"]);
}

#[tokio::test(start_paused = true)]
async fn o_fim_da_chamada_para_a_captura() {
    let c = Cena::montar();
    compartilhando(&c).await;
    c.diario.limpar();

    c.finalizada(RECEBIDA).await;

    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(c.diario.de("captura"), ["parar"], "uma vez");
    assert!(c.atual().telas.is_empty());
}

// --- A regra de segurança (TODO 6.31, 6.35; o `CLAUDE.md`): nenhuma captura sem o clique ---

#[tokio::test(start_paused = true)]
async fn nenhuma_captura_sem_o_clique() {
    let c = Cena::montar();
    // Liguei de vídeo, atenderam, a outra pessoa compartilhou a tela, ligou o ponteiro e saiu: a
    // captura nunca foi chamada (nem para listar).
    c.g.ligar(TipoChamada::Video, vec![OUTRO], Some(42));
    rodar().await;
    c.remoto.mudar_status(CHAMADA_INICIADA, OUTRO, Entrou);
    c.entrou(CHAMADA_INICIADA, OUTRO).await;
    assert_eq!(c.fase(), FaseChamada::Ativa);
    c.sinal(CHAMADA_INICIADA, OUTRO, json!({"acao": "escolhendo", "ativa": true}))
        .await;
    c.sinal(CHAMADA_INICIADA, OUTRO, json!({"acao": "tela", "ativa": true}))
        .await;
    c.sinal(CHAMADA_INICIADA, OUTRO, json!({"acao": "vendo", "alvo": EU}))
        .await;
    // Escolher sem a escolha aberta (um clique perdido) também não captura.
    c.g.escolher_tela(monitor(), false);
    rodar().await;
    c.g.desligar();
    rodar().await;

    assert!(c.diario.de("captura").is_empty(), "{:?}", c.diario.de("captura"));
    assert!(c.midia_com("tela").is_empty());
    assert!(
        !c.diario.de("sinal").iter().any(|s| s.contains(" tela ")),
        "nenhum aviso de tela minha: {:?}",
        c.diario.de("sinal")
    );
}
