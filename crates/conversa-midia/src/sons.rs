//! Os sons do app (TODO 5.2, FC-613, DSK-06, NOT-01; W `utils/sound.ts`, o
//! `playNotificationSound`): o som de mensagem **uma vez por lote** de mensagens de outra pessoa
//! que avisa ([`Aviso::Mostrar`] do núcleo, sem a arquivada nem a conversa aberta com a janela
//! focada), com o **mudo geral** e a **saída de áudio** escolhida (as duas nas preferências, que
//! valem para todas as contas). O toast vai em silêncio: o som é daqui (5.3). No "Não perturbe"
//! (5.10: o modo do app até o prazo, ou o "não incomodar", a apresentação e a tela cheia do
//! Windows; `conversa_sessao::NaoPerturbe::calado_agora`), nenhum som de mensagem.
//!
//! Quem toca de verdade é uma [`SaidaDeSom`]: no app, a [`SaidaDoSistema`] (o `AudioPlayer` do
//! `aylis-media`, numa thread própria, na saída escolhida ou na padrão); nos testes, a
//! [`SaidaFalsa`], que só conta. Nenhum teste toca som.
//!
//! O web não tem mudo nenhum, nem por conversa (o servidor não guarda "silenciada": S57). O mudo
//! daqui é do computador, como o volume do sistema.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use aylis_media::{AudioOpener, AudioPlayer, OutputSpec};
use conversa_dados::Aviso;
use conversa_sessao::{ErroPreferencias, NaoPerturbe, PreferenciasStore};
use tokio::runtime::Handle;
use tokio::sync::broadcast;
use tokio::sync::broadcast::error::RecvError;
use tokio::task::JoinHandle;

use crate::fonte_opus::abrir_fonte;

/// O som mais longo que uma thread de som espera (o de mensagem tem menos de 1 s).
const DURACAO_MAXIMA: Duration = Duration::from_secs(30);
/// De quanto em quanto a thread do som olha se outro tomou o lugar dela.
const OLHADA: Duration = Duration::from_millis(50);

/// Os sons do app. Os da chamada (`toque.mp3`, `chamando.mp3`, em laço) são os
/// [`SomEmLaco`](crate::SomEmLaco) (6.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Som {
    /// A mensagem nova (W `public/notification.mp3`).
    Mensagem,
}

/// Quem toca os sons (a do sistema, ou a falsa dos testes).
pub trait SaidaDeSom: Send + Sync {
    /// Toca `som` uma vez, na saída `saida` (o nome do `AudioOutput`; `None`: a padrão). Não
    /// espera: abrir a saída de áudio leva um tempo, e quem chama é o runtime do núcleo.
    fn tocar(&self, som: Som, saida: Option<&str>);
}

/// O mudo e a saída dos sons, como estão agora.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AjustesDosSons {
    pub mudo: bool,
    /// O nome da saída de áudio; `None`: a padrão do sistema.
    pub saida: Option<String>,
}

/// Os sons do app. Clonar é barato (os clones são o mesmo).
#[derive(Clone)]
pub struct Sons {
    interno: Arc<Interno>,
}

struct Interno {
    saida: Arc<dyn SaidaDeSom>,
    /// As preferências do app (o mudo e a saída ficam nelas). `None`: só na memória.
    preferencias: Option<Arc<PreferenciasStore>>,
    /// Sem as preferências, os ajustes desta abertura.
    na_memoria: Mutex<AjustesDosSons>,
    /// O "Não perturbe" (5.10): calado, o som de mensagem não sai. `None`: nunca calado.
    nao_perturbe: Option<NaoPerturbe>,
}

fn travar<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    // Envenenado = um *panic* com a trava presa, que não chegou a trocar o valor.
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Sons {
    /// Os sons pela `saida`, com o mudo e a saída das `preferencias` (sem elas, só na memória:
    /// com som, na saída padrão).
    pub fn novo(saida: Arc<dyn SaidaDeSom>, preferencias: Option<Arc<PreferenciasStore>>) -> Self {
        Self::montar(saida, preferencias, None)
    }

    /// Como o [`Sons::novo`], e calados no "Não perturbe" (5.10; o do núcleo,
    /// `Nucleo::nao_perturbe`): o modo do app até o prazo e o "não incomodar", a apresentação e a
    /// tela cheia do Windows.
    pub fn com_o_nao_perturbe(
        saida: Arc<dyn SaidaDeSom>,
        preferencias: Option<Arc<PreferenciasStore>>,
        nao_perturbe: NaoPerturbe,
    ) -> Self {
        Self::montar(saida, preferencias, Some(nao_perturbe))
    }

    fn montar(
        saida: Arc<dyn SaidaDeSom>,
        preferencias: Option<Arc<PreferenciasStore>>,
        nao_perturbe: Option<NaoPerturbe>,
    ) -> Self {
        Self {
            interno: Arc::new(Interno {
                saida,
                preferencias,
                na_memoria: Mutex::new(AjustesDosSons::default()),
                nao_perturbe,
            }),
        }
    }

    /// O mudo e a saída de agora (lidos das preferências a cada vez: a tela das Configurações pode
    /// mudá-las pelo [`Sons::definir_mudo`] e pelo [`Sons::definir_saida`]).
    pub fn ajustes(&self) -> AjustesDosSons {
        match &self.interno.preferencias {
            Some(preferencias) => {
                let p = preferencias.ler();
                AjustesDosSons {
                    mudo: p.sons_mudos,
                    saida: p.saida_dos_sons,
                }
            }
            None => travar(&self.interno.na_memoria).clone(),
        }
    }

    /// Liga (`true`) ou desliga o mudo, e grava nas preferências (o disco: fora da thread da tela).
    pub fn definir_mudo(&self, mudo: bool) -> Result<(), ErroPreferencias> {
        match &self.interno.preferencias {
            Some(preferencias) => preferencias.alterar(|p| p.sons_mudos = mudo),
            None => {
                travar(&self.interno.na_memoria).mudo = mudo;
                Ok(())
            }
        }
    }

    /// Escolhe a saída de áudio dos sons (`None` ou vazia: a padrão) e grava nas preferências (o
    /// disco: fora da thread da tela).
    pub fn definir_saida(&self, saida: Option<String>) -> Result<(), ErroPreferencias> {
        let saida = saida.filter(|s| !s.trim().is_empty());
        match &self.interno.preferencias {
            Some(preferencias) => preferencias.alterar(|p| p.saida_dos_sons = saida),
            None => {
                travar(&self.interno.na_memoria).saida = saida;
                Ok(())
            }
        }
    }

    /// O que o `aviso` do núcleo toca: o som de mensagem, uma vez, para cada lote que mostra
    /// alguma conversa (o web: um `playNotificationSound` por lote); nada com o mudo, nada no
    /// aviso que fecha. `true`: tocou.
    pub fn ao_avisar(&self, aviso: &Aviso) -> bool {
        let Aviso::Mostrar(conversas) = aviso else {
            return false;
        };
        if conversas.is_empty() {
            return false;
        }
        let ajustes = self.ajustes();
        if ajustes.mudo {
            tracing::debug!(conversas = conversas.len(), "lote de mensagens no mudo: sem som");
            return false;
        }
        if let Some(motivo) = self.interno.nao_perturbe.as_ref().and_then(NaoPerturbe::motivo_agora) {
            tracing::debug!(
                conversas = conversas.len(),
                motivo = motivo.nome(),
                "lote de mensagens no não perturbe: sem som"
            );
            return false;
        }
        self.interno.saida.tocar(Som::Mensagem, ajustes.saida.as_deref());
        true
    }

    /// Segue os `avisos` do núcleo (`Nucleo::avisos().assinar()`) no runtime `rt`, até o canal
    /// fechar. Quem chama guarda a tarefa (e a aborta no fim, se quiser).
    pub fn iniciar(&self, rt: &Handle, mut avisos: broadcast::Receiver<Aviso>) -> JoinHandle<()> {
        let sons = self.clone();
        rt.spawn(async move {
            loop {
                match avisos.recv().await {
                    Ok(aviso) => {
                        sons.ao_avisar(&aviso);
                    }
                    // Muitos lotes de uma vez (o canal encheu): os próximos ainda tocam.
                    Err(RecvError::Lagged(perdidos)) => {
                        tracing::debug!(perdidos, "avisos perdidos pelos sons");
                    }
                    Err(RecvError::Closed) => break,
                }
            }
        })
    }
}

/// Os sons no alto-falante do sistema: o `AudioPlayer` do `aylis-media` com o MP3 do web (pelo
/// `SymphoniaSource` do Aylis, [`crate::abrir_fonte`]), numa thread por som. A saída escolhida que
/// não abre (o fone desligado) dá lugar à padrão. Um som novo para o anterior que ainda toca, como
/// o `currentTime = 0` do web (nunca dois por cima um do outro).
pub struct SaidaDoSistema {
    mensagem: &'static [u8],
    /// O número do som mais novo: a thread de um som mais velho para o dela.
    vez: Arc<AtomicU64>,
}

impl SaidaDoSistema {
    /// Com os bytes do som de mensagem (o `notification.mp3` dos recursos do app).
    pub fn new(mensagem: &'static [u8]) -> Self {
        Self {
            mensagem,
            vez: Arc::new(AtomicU64::new(0)),
        }
    }
}

impl SaidaDeSom for SaidaDoSistema {
    fn tocar(&self, som: Som, saida: Option<&str>) {
        let bytes = match som {
            Som::Mensagem => self.mensagem,
        };
        let vez = self.vez.fetch_add(1, Ordering::SeqCst) + 1;
        let atual = Arc::clone(&self.vez);
        let saida = saida.map(str::to_string);
        let criada = std::thread::Builder::new()
            .name("conversa-som".into())
            .spawn(move || tocar_ate_o_fim(bytes, saida.as_deref(), vez, &atual));
        if let Err(erro) = criada {
            tracing::warn!(%erro, "o som não tocou: a thread não abriu");
        }
    }
}

/// Abre a saída, toca e espera o fim (ou um som mais novo, ou o prazo); soltar o player o para.
fn tocar_ate_o_fim(bytes: &'static [u8], saida: Option<&str>, vez: u64, atual: &AtomicU64) {
    let (fim, terminou) = mpsc::channel::<()>();
    let abrir = |nome: &str| {
        let fim = fim.clone();
        let abridor: AudioOpener = Box::new(move || abrir_fonte(bytes.to_vec(), "mp3"));
        let ao_terminar: Box<dyn Fn() + Send> = Box::new(move || {
            let _ = fim.send(());
        });
        AudioPlayer::open_on(abridor, Some(ao_terminar), vec![OutputSpec::new(nome)])
    };
    let aberto = match saida.filter(|s| !s.is_empty()) {
        Some(nome) => abrir(nome).or_else(|erro| {
            tracing::info!(%erro, "a saída de áudio escolhida não abriu: o som vai na padrão");
            abrir("")
        }),
        None => abrir(""),
    };
    let player = match aberto {
        Ok(player) => player,
        Err(erro) => {
            tracing::warn!(%erro, "o som não tocou");
            return;
        }
    };
    player.play();
    let prazo = Instant::now() + DURACAO_MAXIMA;
    while Instant::now() < prazo && atual.load(Ordering::SeqCst) == vez {
        match terminou.recv_timeout(OLHADA) {
            Ok(()) | Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => {}
        }
    }
}

/// Um som que a [`SaidaFalsa`] tocaria, com a saída dele.
pub type SomTocado = (Som, Option<String>);

/// A saída falsa dos testes: guarda o que tocaria, sem som nenhum. Clonar é barato (o mesmo
/// estado).
#[derive(Clone, Default)]
pub struct SaidaFalsa {
    tocados: Arc<Mutex<Vec<SomTocado>>>,
}

impl SaidaFalsa {
    /// O que tocou, na ordem, com a saída de cada um.
    pub fn tocados(&self) -> Vec<SomTocado> {
        travar(&self.tocados).clone()
    }

    /// Quantos sons tocaram.
    pub fn quantos(&self) -> usize {
        travar(&self.tocados).len()
    }
}

impl SaidaDeSom for SaidaFalsa {
    fn tocar(&self, som: Som, saida: Option<&str>) {
        travar(&self.tocados).push((som, saida.map(str::to_string)));
    }
}
