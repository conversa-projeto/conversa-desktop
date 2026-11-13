//! Se a pessoa está usando o computador, e onde o app está (TODO 2.16 e 2.17, FC-215, FC-609,
//! DSK-34, DSK-35; ≈ K `core/data` `presenca/UsoDoApp.kt` e o `MonitorPrimeiroPlano` da
//! `ConexaoTempoReal.kt`). É a entrada da minha presença (o WS 63, `crate::presenca`) e da regra
//! D14 (`crate::conexao`).
//!
//! - **A janela à mostra:** o app diz ([`UsoDoApp::definir_janela_a_mostra`]): minimizar e voltar
//!   (o `on_minimize` e o `on_restore` do form) e, na 2.19, a bandeja.
//! - **A sessão do Windows bloqueada:** os eventos do sistema da 1.18, o `SessaoBloqueada` e o
//!   `SessaoDesbloqueada` ([`UsoDoApp::ouvir_o_bloqueio`]).
//! - **A conversa aberta:** a tela da conversa diz (Etapa 3; com várias janelas, a da janela
//!   ativa: E4, Etapa 9).
//! - **Parado e longe**, pelo tempo sem teclado nem mouse nesta sessão do Windows (o
//!   `GetLastInputInfo`, doc 08 §2.2; o web e o Kotlin contam só o que acontece na página e no
//!   app):
//!   - **parado** ([`ConfigDoUso::parado_depois`], 30 s): a minha presença vai ausente. Só vale com
//!     a janela à mostra: escondida, a presença já vai inativa, e a volta começa em uso (o `pausar`
//!     do Kotlin);
//!   - **longe** ([`ConfigDoUso::longe_depois`], 10 min, 2.17): a regra D14 fecha o socket. Vale
//!     também com a janela escondida (na bandeja, a pessoa pode estar longe do mesmo jeito).
//!
//!   O sistema é lido num laço leve ([`UsoDoApp::medir_a_entrada`]): de novo quando o próximo
//!   limite venceria (os 30 s à mostra, os 10 min escondida); parado ou longe, a cada
//!   [`ConfigDoUso::conferir_parado_a_cada`] (a volta aparece logo, como o `marcarUso` do web, e a
//!   primeira entrada reabre o socket). Com a sessão bloqueada, o laço só espera a volta (a
//!   presença vai inativa e a regra já fecha pelo bloqueio). Sem a fonte (os testes, ou o sistema
//!   que não diz), nunca parado nem longe.

use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::time::Duration;

use conversa_modelo::conexao::TEMPO_LONGE;
use conversa_modelo::presenca::{SituacaoDoApp, TEMPO_PARADO};
use conversa_modelo::sistema::EventoDoSistema;
use tokio::runtime::Handle;
use tokio::sync::broadcast;
use tokio::sync::broadcast::error::RecvError;
use tokio::task::JoinHandle;

use crate::Estado;

/// Há quantos segundos não chega teclado nem mouse (`None`: o sistema não diz). O app passa o do
/// `conversa-sistema`, de que o núcleo não depende (doc 07 §2).
pub type SegundosSemEntrada = Arc<dyn Fn() -> Option<u64> + Send + Sync>;

/// Os tempos do uso.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigDoUso {
    /// Sem entrada por isso, parado ([`TEMPO_PARADO`], 30 s).
    pub parado_depois: Duration,
    /// Sem entrada por isso, longe ([`TEMPO_LONGE`], 10 min): a regra D14 fecha o socket.
    pub longe_depois: Duration,
    /// Parado ou longe, de quanto em quanto ler a entrada de novo (1 s).
    pub conferir_parado_a_cada: Duration,
}

impl Default for ConfigDoUso {
    fn default() -> Self {
        Self {
            parado_depois: TEMPO_PARADO,
            longe_depois: TEMPO_LONGE,
            conferir_parado_a_cada: Duration::from_secs(1),
        }
    }
}

/// O uso do app. Clonar é barato (os clones são o mesmo).
#[derive(Clone)]
pub struct UsoDoApp {
    interno: Arc<Interno>,
}

struct Interno {
    rt: Handle,
    config: ConfigDoUso,
    situacao: Estado<SituacaoDoApp>,
    parado: Estado<bool>,
    longe: Estado<bool>,
    /// O laço que lê a entrada, se alguém deu a fonte.
    medicao: Mutex<Option<JoinHandle<()>>>,
    /// A tarefa que ouve o bloqueio da sessão, se alguém deu os eventos.
    bloqueio: Mutex<Option<JoinHandle<()>>>,
}

impl Drop for Interno {
    fn drop(&mut self) {
        for tarefa in [&mut self.medicao, &mut self.bloqueio] {
            if let Some(tarefa) = tarefa.get_mut().unwrap_or_else(PoisonError::into_inner).take() {
                tarefa.abort();
            }
        }
    }
}

/// Uma leitura da entrada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Leitura {
    parado: bool,
    longe: bool,
}

impl UsoDoApp {
    /// À mostra, desbloqueado, sem conversa e em uso, até alguém dizer o contrário.
    pub fn new(rt: Handle, config: ConfigDoUso) -> Self {
        Self {
            interno: Arc::new(Interno {
                rt,
                config,
                situacao: Estado::new(SituacaoDoApp::default()),
                parado: Estado::new(false),
                longe: Estado::new(false),
                medicao: Mutex::new(None),
                bloqueio: Mutex::new(None),
            }),
        }
    }

    /// A janela, a sessão do Windows e a conversa aberta.
    pub fn situacao(&self) -> &Estado<SituacaoDoApp> {
        &self.interno.situacao
    }

    /// Sem entrada há [`ConfigDoUso::parado_depois`] ou mais, com o app à mostra.
    pub fn parado(&self) -> &Estado<bool> {
        &self.interno.parado
    }

    /// Sem entrada há [`ConfigDoUso::longe_depois`] ou mais, à mostra ou não (com a sessão
    /// desbloqueada).
    pub fn longe(&self) -> &Estado<bool> {
        &self.interno.longe
    }

    /// A janela à mostra (`false`: minimizada ou escondida na bandeja).
    pub fn definir_janela_a_mostra(&self, a_mostra: bool) {
        if self.interno.situacao.atual().janela_a_mostra != a_mostra {
            self.interno.situacao.alterar(|s| s.janela_a_mostra = a_mostra);
        }
    }

    /// A sessão do Windows bloqueada ou não.
    pub fn definir_sessao_bloqueada(&self, bloqueada: bool) {
        if self.interno.situacao.atual().sessao_bloqueada != bloqueada {
            self.interno.situacao.alterar(|s| s.sessao_bloqueada = bloqueada);
        }
    }

    /// A conversa aberta na tela (`None`: nenhuma).
    pub fn definir_conversa_aberta(&self, conversa: Option<i64>) {
        if self.interno.situacao.atual().conversa_aberta != conversa {
            self.interno.situacao.alterar(|s| s.conversa_aberta = conversa);
        }
    }

    /// Lê a entrada por `fonte` daqui em diante, e o parado e o longe passam a valer. Chamar de
    /// novo troca a fonte.
    pub fn medir_a_entrada(&self, fonte: SegundosSemEntrada) {
        let fraco = Arc::downgrade(&self.interno);
        let mut situacao = self.interno.situacao.assinar();
        let config = self.interno.config;
        let tarefa = self.interno.rt.spawn(async move {
            loop {
                let agora = *situacao.borrow_and_update();
                let Some(espera) = medir(&fraco, &agora, &fonte, config) else {
                    break;
                };
                match espera {
                    Some(espera) => {
                        tokio::select! {
                            () = tokio::time::sleep(espera) => {}
                            mudou = situacao.changed() => if mudou.is_err() { break },
                        }
                    }
                    None => {
                        if situacao.changed().await.is_err() {
                            break;
                        }
                    }
                }
            }
        });
        trocar(&self.interno.medicao, tarefa);
    }

    /// O bloqueio da sessão pelos eventos do sistema daqui em diante (o `Nucleo::ouvir_o_sistema`
    /// passa os mesmos que reabrem o socket). Chamar de novo troca a fonte.
    pub fn ouvir_o_bloqueio(&self, mut eventos: broadcast::Receiver<EventoDoSistema>) {
        let fraco = Arc::downgrade(&self.interno);
        let tarefa = self.interno.rt.spawn(async move {
            loop {
                let bloqueada = match eventos.recv().await {
                    Ok(EventoDoSistema::SessaoBloqueada) => true,
                    Ok(EventoDoSistema::SessaoDesbloqueada) => false,
                    Ok(_) => continue,
                    // Sem saber o que se perdeu, o próximo bloqueio ou desbloqueio acerta.
                    Err(RecvError::Lagged(perdidos)) => {
                        tracing::warn!(perdidos, "o uso do app ficou para trás nos eventos do sistema");
                        continue;
                    }
                    Err(RecvError::Closed) => break,
                };
                let Some(interno) = fraco.upgrade() else { break };
                UsoDoApp { interno }.definir_sessao_bloqueada(bloqueada);
            }
        });
        trocar(&self.interno.bloqueio, tarefa);
    }
}

/// Uma volta do laço da entrada: põe o parado e o longe e devolve quanto esperar até a próxima
/// (`Some(None)`: até a situação mudar; `None`: o uso já foi solto).
fn medir(
    fraco: &Weak<Interno>,
    agora: &SituacaoDoApp,
    fonte: &SegundosSemEntrada,
    config: ConfigDoUso,
) -> Option<Option<Duration>> {
    let interno = fraco.upgrade()?;
    let (leitura, espera) = if agora.sessao_bloqueada {
        // Bloqueada: a presença vai inativa e a regra D14 já fecha pelo bloqueio; a volta começa
        // em uso.
        (Leitura::default(), None)
    } else {
        match fonte() {
            Some(segundos) => proxima_conferencia(Duration::from_secs(segundos), agora.janela_a_mostra, config),
            // O sistema não disse agora: tenta de novo quando os 30 s venceriam.
            None => (Leitura::default(), Some(config.parado_depois)),
        }
    };
    interno.parado.definir(leitura.parado);
    interno.longe.definir(leitura.longe);
    Some(espera)
}

/// Com `sem_entrada` e a janela `a_mostra` ou não: parado, longe, e quando ler de novo.
fn proxima_conferencia(sem_entrada: Duration, a_mostra: bool, config: ConfigDoUso) -> (Leitura, Option<Duration>) {
    let leitura = Leitura {
        // Escondida, o parado não muda a presença (ela já vai inativa).
        parado: a_mostra && sem_entrada >= config.parado_depois,
        longe: sem_entrada >= config.longe_depois,
    };
    let espera = if leitura.parado || leitura.longe {
        config.conferir_parado_a_cada
    } else if a_mostra {
        config.parado_depois - sem_entrada
    } else {
        config.longe_depois - sem_entrada
    };
    (leitura, Some(espera))
}

fn trocar(lugar: &Mutex<Option<JoinHandle<()>>>, tarefa: JoinHandle<()>) {
    let antiga = lugar.lock().unwrap_or_else(PoisonError::into_inner).replace(tarefa);
    if let Some(antiga) = antiga {
        antiga.abort();
    }
}

#[cfg(test)]
mod testes {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use tokio::time::Instant;

    use super::*;

    /// A última entrada no relógio do tokio (parado nos testes): o teste "mexe" e o tempo passa.
    struct Teclado {
        ultima: Mutex<Instant>,
        leituras: AtomicUsize,
    }

    impl Teclado {
        fn novo() -> Arc<Self> {
            Arc::new(Self {
                ultima: Mutex::new(Instant::now()),
                leituras: AtomicUsize::new(0),
            })
        }

        fn mexer(&self) {
            *self.ultima.lock().expect("teclado") = Instant::now();
        }

        fn fonte(self: &Arc<Self>) -> SegundosSemEntrada {
            let teclado = Arc::clone(self);
            Arc::new(move || {
                teclado.leituras.fetch_add(1, Ordering::SeqCst);
                Some(teclado.ultima.lock().expect("teclado").elapsed().as_secs())
            })
        }

        fn leituras(&self) -> usize {
            self.leituras.load(Ordering::SeqCst)
        }
    }

    /// Deixa o tempo passar (o relógio parado anda sozinho até lá) e as tarefas rodarem.
    async fn passar(tempo: Duration) {
        tokio::time::sleep(tempo).await;
        for _ in 0..10 {
            tokio::task::yield_now().await;
        }
    }

    fn uso() -> UsoDoApp {
        UsoDoApp::new(Handle::current(), ConfigDoUso::default())
    }

    #[tokio::test(start_paused = true)]
    async fn parado_depois_de_30_s_sem_entrada_e_a_entrada_volta_em_ate_1_s() {
        let uso = uso();
        let teclado = Teclado::novo();
        uso.medir_a_entrada(teclado.fonte());
        passar(Duration::ZERO).await;
        assert!(!uso.parado().atual(), "acabou de mexer");

        passar(Duration::from_secs(29)).await;
        assert!(!uso.parado().atual(), "29 s: ainda em uso");
        passar(Duration::from_millis(1_100)).await;
        assert!(uso.parado().atual(), "30 s sem entrada: parado");
        assert!(!uso.longe().atual(), "parado ainda não é longe");
        // Parado, só uma leitura por segundo (não um laço apertado).
        let antes = teclado.leituras();
        passar(Duration::from_secs(10)).await;
        assert!(
            (9..=11).contains(&(teclado.leituras() - antes)),
            "{}",
            teclado.leituras() - antes
        );

        teclado.mexer();
        passar(Duration::from_millis(1_100)).await;
        assert!(!uso.parado().atual(), "mexeu: em uso em até 1 s");
        // Em uso, a próxima leitura é quando os 30 s venceriam.
        let antes = teclado.leituras();
        passar(Duration::from_secs(20)).await;
        assert_eq!(teclado.leituras(), antes, "sem leitura no meio dos 30 s");

        // Mexer no meio adia: os 30 s contam da última entrada.
        teclado.mexer();
        passar(Duration::from_secs(25)).await;
        assert!(!uso.parado().atual(), "25 s depois de mexer");
        passar(Duration::from_secs(6)).await;
        assert!(uso.parado().atual(), "31 s depois de mexer");
    }

    #[tokio::test(start_paused = true)]
    async fn longe_aos_10_min_sem_entrada_e_a_primeira_entrada_volta_em_ate_1_s() {
        let uso = uso();
        let teclado = Teclado::novo();
        uso.medir_a_entrada(teclado.fonte());
        passar(Duration::from_secs(599)).await;
        assert!(uso.parado().atual());
        assert!(!uso.longe().atual(), "9 min 59 s: ainda não");
        passar(Duration::from_millis(1_100)).await;
        assert!(uso.longe().atual(), "10 min sem entrada: longe");

        teclado.mexer();
        passar(Duration::from_millis(1_100)).await;
        assert!(!uso.longe().atual(), "a primeira entrada, em até 1 s");
        assert!(!uso.parado().atual());
    }

    #[tokio::test(start_paused = true)]
    async fn escondido_le_so_para_os_10_min_e_bloqueado_nao_le() {
        let uso = uso();
        let teclado = Teclado::novo();
        uso.medir_a_entrada(teclado.fonte());
        passar(Duration::from_secs(31)).await;
        assert!(uso.parado().atual());

        uso.definir_janela_a_mostra(false);
        passar(Duration::ZERO).await;
        assert!(
            !uso.parado().atual(),
            "minimizada: o parado não vale (o `pausar` do Kotlin)"
        );
        // Escondida, a próxima leitura é quando os 10 min venceriam.
        let antes = teclado.leituras();
        passar(Duration::from_secs(560)).await;
        assert_eq!(teclado.leituras(), antes, "escondida, sem leitura antes dos 10 min");
        assert!(!uso.longe().atual());
        passar(Duration::from_secs(10)).await;
        assert!(uso.longe().atual(), "10 min sem entrada, mesmo escondida: longe");
        assert!(!uso.parado().atual(), "escondida, o parado continua sem valer");
        // Longe, uma leitura por segundo: a primeira entrada aparece logo.
        let antes = teclado.leituras();
        passar(Duration::from_secs(10)).await;
        assert!(
            (9..=11).contains(&(teclado.leituras() - antes)),
            "{}",
            teclado.leituras() - antes
        );
        teclado.mexer();
        passar(Duration::from_millis(1_100)).await;
        assert!(!uso.longe().atual());

        // Voltou (pela bandeja, sem mexer há 40 s): lê de novo na hora.
        passar(Duration::from_secs(40)).await;
        uso.definir_janela_a_mostra(true);
        passar(Duration::ZERO).await;
        assert!(uso.parado().atual(), "voltou sem ninguém mexer: parado");
        teclado.mexer();
        passar(Duration::from_millis(1_100)).await;
        assert!(!uso.parado().atual());

        uso.definir_sessao_bloqueada(true);
        passar(Duration::from_secs(120)).await;
        assert!(!uso.parado().atual(), "bloqueada: o parado não vale");
        let antes = teclado.leituras();
        passar(Duration::from_secs(900)).await;
        assert_eq!(teclado.leituras(), antes, "bloqueada, o laço só espera");
        assert!(!uso.longe().atual(), "bloqueada, a regra já fecha pelo bloqueio");
        uso.definir_sessao_bloqueada(false);
        teclado.mexer();
        passar(Duration::ZERO).await;
        assert!(!uso.parado().atual());
        assert!(!uso.longe().atual());
    }

    #[tokio::test(start_paused = true)]
    async fn sem_a_fonte_nunca_parado_e_o_sistema_que_nao_diz_tambem() {
        let uso = uso();
        passar(Duration::from_secs(120)).await;
        assert!(!uso.parado().atual(), "sem fonte");

        let leituras = Arc::new(AtomicUsize::new(0));
        uso.medir_a_entrada({
            let leituras = Arc::clone(&leituras);
            Arc::new(move || {
                leituras.fetch_add(1, Ordering::SeqCst);
                None
            })
        });
        passar(Duration::from_secs(100)).await;
        assert!(!uso.parado().atual(), "o sistema não diz");
        assert!(!uso.longe().atual(), "o sistema não diz");
        assert_eq!(leituras.load(Ordering::SeqCst), 4, "de 30 em 30 s: 0, 30, 60 e 90");
    }

    #[tokio::test(start_paused = true)]
    async fn a_fonte_nova_troca_a_antiga() {
        let uso = uso();
        let um = Teclado::novo();
        uso.medir_a_entrada(um.fonte());
        passar(Duration::ZERO).await;
        let outro = Teclado::novo();
        uso.medir_a_entrada(outro.fonte());
        passar(Duration::from_secs(31)).await;
        let leituras_do_um = um.leituras();
        passar(Duration::from_secs(60)).await;
        assert_eq!(um.leituras(), leituras_do_um, "a antiga parou");
        assert!(outro.leituras() > 1);
        assert!(uso.parado().atual());
    }

    #[tokio::test(start_paused = true)]
    async fn o_bloqueio_vem_dos_eventos_do_sistema() {
        let uso = uso();
        let (envio, eventos) = broadcast::channel(8);
        uso.ouvir_o_bloqueio(eventos);
        envio.send(EventoDoSistema::SessaoBloqueada).expect("ouvindo");
        passar(Duration::ZERO).await;
        assert!(uso.situacao().atual().sessao_bloqueada);
        // Os outros eventos não mexem no bloqueio.
        for evento in [
            EventoDoSistema::Suspendeu,
            EventoDoSistema::Retomou,
            EventoDoSistema::RedeCaiu,
        ] {
            envio.send(evento).expect("ouvindo");
        }
        passar(Duration::ZERO).await;
        assert!(uso.situacao().atual().sessao_bloqueada);
        envio.send(EventoDoSistema::SessaoDesbloqueada).expect("ouvindo");
        passar(Duration::ZERO).await;
        assert!(!uso.situacao().atual().sessao_bloqueada);
    }

    #[test]
    fn a_proxima_conferencia() {
        let config = ConfigDoUso::default();
        let s = Duration::from_secs;
        let em_uso = Leitura::default();
        let parado = Leitura {
            parado: true,
            longe: false,
        };
        let longe_a_mostra = Leitura {
            parado: true,
            longe: true,
        };
        let longe_escondida = Leitura {
            parado: false,
            longe: true,
        };
        // À mostra: o próximo limite é o dos 30 s; parado ou longe, de segundo em segundo.
        assert_eq!(proxima_conferencia(s(0), true, config), (em_uso, Some(s(30))));
        assert_eq!(proxima_conferencia(s(29), true, config), (em_uso, Some(s(1))));
        assert_eq!(proxima_conferencia(s(30), true, config), (parado, Some(s(1))));
        assert_eq!(proxima_conferencia(s(599), true, config), (parado, Some(s(1))));
        assert_eq!(proxima_conferencia(s(600), true, config), (longe_a_mostra, Some(s(1))));
        assert_eq!(
            proxima_conferencia(s(3_600), true, config),
            (longe_a_mostra, Some(s(1)))
        );
        // Escondida: o parado não vale, e o próximo limite é o dos 10 min.
        assert_eq!(proxima_conferencia(s(0), false, config), (em_uso, Some(s(600))));
        assert_eq!(proxima_conferencia(s(31), false, config), (em_uso, Some(s(569))));
        assert_eq!(
            proxima_conferencia(s(600), false, config),
            (longe_escondida, Some(s(1)))
        );
    }
}
