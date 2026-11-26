//! Ligar a partir de uma conversa (TODO 6.6, FC-705; o porte do `LigarViewModelTest.kt`, mais a
//! direta, o grupo, o bot e a mídia ausente do app até a 6.4). Nada toca, nada abre o microfone:
//! são os falsos da [`Cena`], e os membros do grupo vêm de um falso aqui.

mod comum;

use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use comum::*;
use conversa_chamada::falsos::CHAMADA_INICIADA;
use conversa_chamada::{
    AvisoChamada, FaseChamada, Futuro, Ligar, MembrosDaConversa, MidiaLocal, TEMPO_SEM_RESPOSTA, Toque,
};
use conversa_modelo::chamada::TipoChamada;
use conversa_modelo::conversa::{Conversa, TipoConversa};
use conversa_rede::ErroApi;
use tokio::sync::watch;

const DIRETA: i64 = 42;
const GRUPO: i64 = 44;
const BOT: i64 = 50;

/// Os membros do grupo pelo que o teste diz; cada busca fica anotada.
#[derive(Default)]
struct MembrosFalsos {
    resposta: Mutex<Option<Result<Vec<i64>, ErroApi>>>,
    buscas: Mutex<Vec<i64>>,
}

impl MembrosFalsos {
    fn com(resposta: Result<Vec<i64>, ErroApi>) -> Arc<Self> {
        Arc::new(Self {
            resposta: Mutex::new(Some(resposta)),
            buscas: Mutex::default(),
        })
    }

    fn buscas(&self) -> Vec<i64> {
        self.buscas.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

impl MembrosDaConversa for MembrosFalsos {
    fn membros(&self, conversa_id: i64) -> Futuro<'_, Result<Vec<i64>, ErroApi>> {
        self.buscas
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(conversa_id);
        let resposta = self
            .resposta
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
            .unwrap_or_else(|| Ok(Vec::new()));
        Box::pin(async move { resposta })
    }
}

fn conversa(id: i64, tipo: TipoConversa, destinatario_id: Option<i64>) -> Conversa {
    Conversa {
        id,
        tipo,
        descricao: None,
        nome: None,
        destinatario_id,
        ultima_mensagem_id: 0,
        ultima_mensagem_em: None,
        ultima_mensagem_texto: None,
        nao_lidas: 0,
        fixada_ordem: None,
        arquivada_em: None,
        avatar_url: None,
        emoji: None,
        chamada: false,
    }
}

fn direta(com: i64) -> Conversa {
    conversa(DIRETA, TipoConversa::Direta, Some(com))
}

fn grupo() -> Conversa {
    conversa(GRUPO, TipoConversa::Grupo, None)
}

fn ligar(c: &Cena, membros: &Arc<MembrosFalsos>) -> Ligar {
    Ligar::new(c.g.clone(), Arc::clone(membros) as _, c.usuario.subscribe())
}

fn sem_bots() -> HashSet<i64> {
    HashSet::new()
}

// --- O `LigarViewModelTest.kt` ---

#[tokio::test(start_paused = true)]
async fn ligar_para_a_pessoa_e_voz_na_direta_com_ela_e_eu() {
    let c = Cena::montar();
    let membros = Arc::new(MembrosFalsos::default());

    ligar(&c, &membros).ligar_para_usuario(TERCEIRO, 3);
    rodar().await;

    assert_eq!(c.remoto(), ["iniciar audio [7, 9] conversa 3"]);
    assert_eq!(c.fase(), FaseChamada::Chamando);
    assert!(membros.buscas().is_empty(), "a pessoa não busca a conversa");
}

// --- A direta, o grupo e o histórico ---

#[tokio::test(start_paused = true)]
async fn a_direta_liga_para_o_outro_e_eu_sem_buscar_os_membros() {
    let c = Cena::montar();
    let membros = Arc::new(MembrosFalsos::default());

    ligar(&c, &membros).ligar(&direta(OUTRO), &sem_bots(), TipoChamada::Audio);
    rodar().await;

    assert_eq!(c.remoto(), ["iniciar audio [7, 8] conversa 42"]);
    assert!(membros.buscas().is_empty());
    assert_eq!(c.toque.tocando(), Some(Toque::Chamando), "o chamando.mp3 em laço");
}

#[tokio::test(start_paused = true)]
async fn o_grupo_busca_os_membros_e_liga_com_todos() {
    let c = Cena::montar();
    let membros = MembrosFalsos::com(Ok(vec![OUTRO, EU, TERCEIRO]));

    ligar(&c, &membros).ligar(&grupo(), &sem_bots(), TipoChamada::Video);
    rodar().await;

    assert_eq!(membros.buscas(), [GRUPO]);
    assert_eq!(c.remoto(), ["iniciar video [7, 8, 9] conversa 44"]);
    assert_eq!(c.atual().tipo, TipoChamada::Video);
}

#[tokio::test(start_paused = true)]
async fn os_membros_que_nao_vem_avisam_com_o_texto_do_servidor_e_nada_liga() {
    let c = Cena::montar();
    let texto = "Você não participa desta conversa.";
    let membros = MembrosFalsos::com(Err(ErroApi::Servidor {
        status: 403,
        detalhe: texto.into(),
    }));
    c.avisos();

    ligar(&c, &membros).ligar(&grupo(), &sem_bots(), TipoChamada::Audio);
    rodar().await;

    assert_eq!(c.avisos(), [AvisoChamada::Falhou(Some(texto.into()))]);
    assert!(c.remoto().is_empty());
    assert_eq!(c.fase(), FaseChamada::Inativo);
}

#[tokio::test(start_paused = true)]
async fn a_direta_com_um_bot_nao_liga() {
    let c = Cena::montar();
    let membros = Arc::new(MembrosFalsos::default());

    ligar(&c, &membros).ligar(&direta(BOT), &HashSet::from([BOT]), TipoChamada::Audio);
    rodar().await;

    assert!(c.remoto().is_empty(), "o bot nunca atende");
    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(c.toque.tocando(), None);
}

#[tokio::test(start_paused = true)]
async fn sem_a_conta_da_sessao_nada_liga() {
    let c = Cena::montar();
    let membros = MembrosFalsos::com(Ok(vec![EU, OUTRO]));
    let (_sem_ninguem, ninguem) = watch::channel(None);
    let ligar = Ligar::new(c.g.clone(), Arc::clone(&membros) as _, ninguem);

    ligar.ligar(&direta(OUTRO), &sem_bots(), TipoChamada::Audio);
    ligar.ligar(&grupo(), &sem_bots(), TipoChamada::Audio);
    ligar.ligar_para_usuario(OUTRO, DIRETA);
    rodar().await;

    assert!(c.remoto().is_empty());
    assert!(membros.buscas().is_empty());
}

#[tokio::test(start_paused = true)]
async fn ligar_novamente_do_historico_vai_com_os_mesmos_participantes_e_o_mesmo_tipo() {
    let c = Cena::montar();
    let membros = Arc::new(MembrosFalsos::default());

    ligar(&c, &membros).ligar_para(TipoChamada::Video, vec![EU, OUTRO, TERCEIRO], Some(GRUPO));
    rodar().await;

    assert_eq!(c.remoto(), ["iniciar video [7, 8, 9] conversa 44"]);
}

// --- A mídia ausente (o app até a 6.4) ---

#[tokio::test(start_paused = true)]
async fn sem_a_midia_o_video_vai_so_no_tipo_e_a_camera_nunca_abre() {
    let c = Cena::montar();
    c.midia.configurar(|m| {
        m.local = MidiaLocal::Nenhuma;
        m.ausente = true;
    });
    let membros = Arc::new(MembrosFalsos::default());

    ligar(&c, &membros).ligar(&direta(OUTRO), &sem_bots(), TipoChamada::Video);
    rodar().await;

    assert_eq!(c.remoto(), ["iniciar video [7, 8] conversa 42"]);
    let estado = c.atual();
    assert_eq!(estado.fase, FaseChamada::Chamando);
    assert_eq!(estado.chamada_id, Some(CHAMADA_INICIADA));
    assert_eq!(estado.tipo, TipoChamada::Video);
    assert_eq!(estado.midia_local, MidiaLocal::Nenhuma);
    assert!(!estado.camera_ligada && !estado.microfone_ligado);
    assert_eq!(c.midia(), ["abrir video=true"], "nada publicado, nada aberto");
    assert_eq!(c.toque.tocando(), Some(Toque::Chamando));
    assert!(c.avisos().is_empty(), "sem o aviso do microfone");
}

#[tokio::test(start_paused = true)]
async fn sem_a_midia_ninguem_atende_em_45_s_e_cancela() {
    let c = Cena::montar();
    c.midia.configurar(|m| {
        m.local = MidiaLocal::Nenhuma;
        m.ausente = true;
    });
    let membros = Arc::new(MembrosFalsos::default());
    ligar(&c, &membros).ligar(&direta(OUTRO), &sem_bots(), TipoChamada::Audio);
    rodar().await;

    c.passar(TEMPO_SEM_RESPOSTA + Duration::from_millis(1)).await;

    assert_eq!(c.remoto_com("cancelar"), ["cancelar 10"]);
    assert_eq!(c.fase(), FaseChamada::Inativo);
    assert_eq!(c.toque.tocando(), None, "o chamando.mp3 parou");
}
