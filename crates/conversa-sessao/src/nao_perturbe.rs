//! O "Não perturbe" do app (TODO 5.10, FC-614, DSK-07; doc 07 D15): o modo com prazo, guardado no
//! [`PreferenciasStore`], junto com o estado do Windows (o "não incomodar", a apresentação e a tela
//! cheia), e o relógio por parâmetro. [`NaoPerturbe::calado_agora`] é **a** pergunta: o som de
//! mensagem (`conversa-midia`, 5.2) e o toast (5.3) a fazem antes de sair. As regras ficam no
//! `conversa_modelo::nao_perturbe`.
//!
//! O ligar e o desligar valem na hora (na memória); o [`NaoPerturbe::gravar`] leva o de agora ao
//! disco, e quem chama o roda fora da thread da tela (o padrão do "ocultar menu", 2.30).

use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use conversa_modelo::Relogio;
use conversa_modelo::nao_perturbe::{
    AvisoDaChamada, ChamadaNoSilencio, MotivoDoSilencio, PrazoDoNaoPerturbe, aviso_da_chamada, silencio,
};
use conversa_modelo::sistema::Atencao;
use time::{OffsetDateTime, UtcOffset};

use crate::preferencias::{ErroPreferencias, PreferenciasStore};

/// De onde vem o estado do Windows agora (no app, o `EventosDoSistema::atencao` do
/// `conversa-sistema`; nos testes, o falso).
pub type FonteDaAtencao = Arc<dyn Fn() -> Atencao + Send + Sync>;

/// O "Não perturbe" do app. Clonar é barato (os clones são o mesmo).
#[derive(Clone)]
pub struct NaoPerturbe {
    interno: Arc<Interno>,
}

struct Interno {
    preferencias: Option<Arc<PreferenciasStore>>,
    relogio: Arc<dyn Relogio>,
    estado: Mutex<Estado>,
    /// Sem ela, o Windows não cala (fora do Windows, e antes de o `main` ligar os eventos).
    atencao: Mutex<Option<FonteDaAtencao>>,
}

/// O que fica nas preferências.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Estado {
    /// O fim do prazo (segundos Unix).
    ate: Option<i64>,
    chamada: ChamadaNoSilencio,
}

impl fmt::Debug for NaoPerturbe {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NaoPerturbe")
            .field("estado", &*travar(&self.interno.estado))
            .finish_non_exhaustive()
    }
}

fn travar<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    // Envenenado = um *panic* com a trava presa, que não chegou a trocar o valor.
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl NaoPerturbe {
    /// O modo das `preferencias` (sem elas, só na memória: desligado), com o `relogio`.
    pub fn novo(preferencias: Option<Arc<PreferenciasStore>>, relogio: Arc<dyn Relogio>) -> Self {
        let estado = preferencias.as_ref().map_or_else(Estado::default, |p| {
            let p = p.ler();
            Estado {
                ate: p.nao_perturbe_ate,
                chamada: if p.chamada_so_pisca_no_silencio {
                    ChamadaNoSilencio::SoPiscar
                } else {
                    ChamadaNoSilencio::Tocar
                },
            }
        });
        Self {
            interno: Arc::new(Interno {
                preferencias,
                relogio,
                estado: Mutex::new(estado),
                atencao: Mutex::new(None),
            }),
        }
    }

    /// Passa a ouvir o estado do Windows pela `atencao` (lida a cada pergunta: é barata).
    pub fn ouvir_o_windows(&self, atencao: FonteDaAtencao) {
        *travar(&self.interno.atencao) = Some(atencao);
    }

    /// O estado do Windows chega ao modo (o [`Self::ouvir_o_windows`] foi chamado: no app, pelo
    /// `ouvir_o_sistema`). Sem ele, só o modo do app cala.
    pub fn ouve_o_windows(&self) -> bool {
        travar(&self.interno.atencao).is_some()
    }

    /// Liga o modo pelo `prazo` (o "até as 8h" no `fuso` local) e devolve o fim. Vale na hora; o
    /// disco é o [`Self::gravar`].
    pub fn ligar(&self, prazo: PrazoDoNaoPerturbe, fuso: UtcOffset) -> OffsetDateTime {
        let fim = prazo.fim(self.interno.relogio.agora(), fuso);
        travar(&self.interno.estado).ate = Some(fim.unix_timestamp());
        fim
    }

    /// Desliga o modo (vale na hora; o disco é o [`Self::gravar`]).
    pub fn desligar(&self) {
        travar(&self.interno.estado).ate = None;
    }

    /// Até quando o modo do app está ligado (`None`: desligado, ou o prazo já acabou).
    pub fn ligado_ate(&self) -> Option<OffsetDateTime> {
        let ate = travar(&self.interno.estado).ate?;
        let ate = OffsetDateTime::from_unix_timestamp(ate).ok()?;
        (self.interno.relogio.agora() < ate).then_some(ate)
    }

    /// O prazo guardado já acabou (o modo voltou sozinho, e as preferências ainda o têm).
    pub fn acabou_o_prazo(&self) -> bool {
        travar(&self.interno.estado).ate.is_some() && self.ligado_ate().is_none()
    }

    /// Por que o app está calado agora (`None`: não está): o modo do app até o fim do prazo, ou o
    /// Windows no "não incomodar", na apresentação ou com um app em tela cheia.
    pub fn motivo_agora(&self) -> Option<MotivoDoSilencio> {
        let atencao = travar(&self.interno.atencao)
            .clone()
            .map_or(Atencao::Livre, |atencao| atencao());
        silencio(self.ligado_ate(), atencao, self.interno.relogio.agora())
    }

    /// **O app está calado agora:** sem toast e sem som de mensagem (o modo do app e o Windows,
    /// juntos). O som da 5.2 e o toast da 5.3 perguntam aqui.
    pub fn calado_agora(&self) -> bool {
        self.motivo_agora().is_some()
    }

    /// A escolha da chamada no silêncio (tocar, o padrão, ou só piscar).
    pub fn chamada_no_silencio(&self) -> ChamadaNoSilencio {
        travar(&self.interno.estado).chamada
    }

    /// Escolhe a chamada no silêncio (vale na hora; o disco é o [`Self::gravar`]). A tela é das
    /// Configurações (Etapa 8).
    pub fn definir_chamada_no_silencio(&self, chamada: ChamadaNoSilencio) {
        travar(&self.interno.estado).chamada = chamada;
    }

    /// O que a chamada recebida faz agora (Etapa 6): tocar e piscar, ou só piscar (no silêncio, com
    /// a escolha de só piscar).
    pub fn aviso_da_chamada_agora(&self) -> AvisoDaChamada {
        aviso_da_chamada(self.motivo_agora(), self.chamada_no_silencio())
    }

    /// Leva o modo e a escolha de agora às preferências (o disco: fora da thread da tela). O prazo
    /// que acabou sai do arquivo. Sem as preferências, nada.
    pub fn gravar(&self) -> Result<(), ErroPreferencias> {
        let Some(preferencias) = &self.interno.preferencias else {
            return Ok(());
        };
        if self.acabou_o_prazo() {
            travar(&self.interno.estado).ate = None;
        }
        // Lido na hora de gravar: dois cliques seguidos deixam no arquivo o último.
        let estado = *travar(&self.interno.estado);
        preferencias.alterar(|p| {
            p.nao_perturbe_ate = estado.ate;
            p.chamada_so_pisca_no_silencio = estado.chamada == ChamadaNoSilencio::SoPiscar;
        })
    }
}

#[cfg(test)]
mod testes {
    use time::Duration;
    use time::macros::{datetime, offset};

    use super::*;

    /// Um relógio que o teste anda (o `RelogioControlado` do `conversa-testes` depende deste crate).
    struct RelogioDoTeste(Mutex<OffsetDateTime>);

    impl RelogioDoTeste {
        fn andar(&self, quanto: Duration) {
            let mut agora = travar(&self.0);
            *agora += quanto;
        }
    }

    impl Relogio for RelogioDoTeste {
        fn agora(&self) -> OffsetDateTime {
            *travar(&self.0)
        }
    }

    fn relogio() -> Arc<RelogioDoTeste> {
        Arc::new(RelogioDoTeste(Mutex::new(datetime!(2026-11-15 14:00 UTC))))
    }

    #[test]
    fn ligado_cala_ate_o_prazo_e_volta_sozinho() {
        let relogio = relogio();
        let modo = NaoPerturbe::novo(None, relogio.clone());
        assert!(!modo.calado_agora());
        let fim = modo.ligar(PrazoDoNaoPerturbe::UmaHora, offset!(-3));
        assert_eq!(fim, datetime!(2026-11-15 15:00 UTC));
        assert_eq!(modo.ligado_ate(), Some(fim));
        assert_eq!(modo.motivo_agora(), Some(MotivoDoSilencio::DoApp { ate: fim }));
        relogio.andar(Duration::minutes(59));
        assert!(modo.calado_agora());
        relogio.andar(Duration::minutes(1));
        assert!(!modo.calado_agora(), "no fim do prazo, volta sozinho");
        assert_eq!(modo.ligado_ate(), None);
        assert!(modo.acabou_o_prazo());
        // Desligar antes do prazo também volta.
        modo.ligar(PrazoDoNaoPerturbe::MeiaHora, offset!(-3));
        assert!(modo.calado_agora());
        modo.desligar();
        assert!(!modo.calado_agora());
        assert!(!modo.acabou_o_prazo());
    }

    #[test]
    fn o_windows_cala_junto_com_o_modo() {
        let relogio = relogio();
        let modo = NaoPerturbe::novo(None, relogio.clone());
        let windows = Arc::new(Mutex::new(Atencao::Livre));
        let fonte = Arc::clone(&windows);
        assert!(!modo.ouve_o_windows());
        modo.ouvir_o_windows(Arc::new(move || *travar(&fonte)));
        assert!(modo.ouve_o_windows());
        for (atencao, calado) in [
            (Atencao::Livre, false),
            (Atencao::Ausente, false),
            (Atencao::NaoPerturbe, true),
            (Atencao::Apresentacao, true),
            (Atencao::TelaCheia, true),
        ] {
            *travar(&windows) = atencao;
            assert_eq!(modo.calado_agora(), calado, "{atencao:?}");
        }
        *travar(&windows) = Atencao::Apresentacao;
        assert_eq!(
            modo.motivo_agora(),
            Some(MotivoDoSilencio::DoWindows(Atencao::Apresentacao))
        );
    }

    #[test]
    fn a_chamada_no_silencio_segue_a_escolha() {
        let modo = NaoPerturbe::novo(None, relogio());
        assert_eq!(modo.aviso_da_chamada_agora(), AvisoDaChamada::TocarEPiscar);
        modo.definir_chamada_no_silencio(ChamadaNoSilencio::SoPiscar);
        assert_eq!(
            modo.aviso_da_chamada_agora(),
            AvisoDaChamada::TocarEPiscar,
            "fora do silêncio, toca"
        );
        modo.ligar(PrazoDoNaoPerturbe::DuasHoras, offset!(-3));
        assert_eq!(modo.aviso_da_chamada_agora(), AvisoDaChamada::SoPiscar);
        modo.definir_chamada_no_silencio(ChamadaNoSilencio::Tocar);
        assert_eq!(modo.aviso_da_chamada_agora(), AvisoDaChamada::TocarEPiscar);
    }

    #[test]
    fn o_prazo_e_a_escolha_ficam_nas_preferencias() {
        let pasta = tempfile::tempdir().expect("pasta");
        let caminho = pasta.path().join("preferencias.json");
        let relogio = relogio();
        let preferencias = Arc::new(PreferenciasStore::abrir(caminho.clone()).expect("abre"));
        let modo = NaoPerturbe::novo(Some(Arc::clone(&preferencias)), relogio.clone());
        let fim = modo.ligar(PrazoDoNaoPerturbe::DuasHoras, offset!(-3));
        modo.definir_chamada_no_silencio(ChamadaNoSilencio::SoPiscar);
        assert_eq!(preferencias.ler().nao_perturbe_ate, None, "só o gravar vai ao disco");
        modo.gravar().expect("gravou");

        // O app aberto de novo: o modo continua até o prazo.
        let de_novo = NaoPerturbe::novo(
            Some(Arc::new(PreferenciasStore::abrir(caminho.clone()).expect("abre"))),
            relogio.clone(),
        );
        assert_eq!(de_novo.ligado_ate(), Some(fim));
        assert_eq!(de_novo.chamada_no_silencio(), ChamadaNoSilencio::SoPiscar);

        // O prazo acabou: o gravar tira o fim do arquivo.
        relogio.andar(Duration::hours(2));
        assert!(de_novo.acabou_o_prazo());
        de_novo.gravar().expect("gravou");
        let lidas = PreferenciasStore::abrir(caminho).expect("abre").ler();
        assert_eq!(lidas.nao_perturbe_ate, None);
        assert!(lidas.chamada_so_pisca_no_silencio);
        assert!(!de_novo.acabou_o_prazo());
    }
}
