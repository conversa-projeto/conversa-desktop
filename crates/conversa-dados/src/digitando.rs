//! O aviso de que estou digitando numa conversa (3.17, FC-312, ENV-15; ≈ K `ChatViewModel`
//! `aoDigitar`, W `stores/chat.ts` `enviarDigitando`; doc 01 §15.3).
//!
//! - No máximo um aviso a cada [`INTERVALO_DOS_AVISOS`] (2,5 s, o `DIGITANDO_DEBOUNCE_MS` do web):
//!   o primeiro sai na hora e abre a janela; o que chega com ela aberta não se perde, sai quando
//!   ela fecha e abre outra (o último é adiado, não descartado).
//! - A mensagem que vai fecha a janela sem mandar o pendente, e o próximo aviso sai na hora
//!   ([`AvisoDeDigitando::reiniciar`], o `limparDigitandoConversaAtiva` do web).
//! - O mesmo molde serve ao aviso de gravando (o `enviarGravando` do web), que chega com a
//!   gravação de áudio: o [`AvisoDeDigitando::novo`] recebe o que avisar.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::Duration;

use conversa_rede::ConversaApi;
use tokio::runtime::Handle;
use tokio::task::AbortHandle;

/// O intervalo mínimo entre dois avisos (como o web e o Kotlin).
pub const INTERVALO_DOS_AVISOS: Duration = Duration::from_millis(2500);

/// Os avisos de uma conversa aberta. Solto, a janela aberta fecha sem mandar o pendente.
pub struct AvisoDeDigitando {
    interno: Arc<Interno>,
}

struct Interno {
    rt: Handle,
    intervalo: Duration,
    avisar: Box<dyn Fn() + Send + Sync>,
    janela: Mutex<Janela>,
}

#[derive(Default)]
struct Janela {
    /// O número da janela aberta e a tarefa que espera o fim dela (o fim com um número velho não
    /// faz nada).
    aberta: Option<(u64, AbortHandle)>,
    ultima: u64,
    /// Pediram um aviso com a janela aberta: ele sai quando ela fecha.
    pendente: bool,
}

impl Drop for Interno {
    fn drop(&mut self) {
        if let Some((_, tarefa)) = trava(&self.janela).aberta.take() {
            tarefa.abort();
        }
    }
}

impl AvisoDeDigitando {
    /// Os avisos com `avisar` (que não pode esperar: quem chama é a thread da tela), no máximo um
    /// a cada `intervalo`, sobre o runtime `rt`.
    pub fn novo(rt: Handle, intervalo: Duration, avisar: impl Fn() + Send + Sync + 'static) -> Self {
        Self {
            interno: Arc::new(Interno {
                rt,
                intervalo,
                avisar: Box::new(avisar),
                janela: Mutex::default(),
            }),
        }
    }

    /// O de digitando na conversa `conversa_id`: o `POST /conversa/digitando`, fora da thread de
    /// quem chama. A falha fica sem efeito (o web a ignora): o próximo aviso tenta de novo.
    pub fn da_conversa(rt: Handle, api: ConversaApi, conversa_id: i64) -> Self {
        let tarefas = rt.clone();
        Self::novo(rt, INTERVALO_DOS_AVISOS, move || {
            let api = api.clone();
            tarefas.spawn(async move {
                if let Err(erro) = api.avisar_digitando(conversa_id).await {
                    tracing::debug!(conversa_id, "o aviso de digitando não foi: {}", erro.para_registro());
                }
            });
        })
    }

    /// A pessoa digitou: o aviso sai agora ou, com a janela aberta, quando ela fechar.
    pub fn avisar(&self) {
        let mut janela = trava(&self.interno.janela);
        if janela.aberta.is_some() {
            janela.pendente = true;
            return;
        }
        abrir(&self.interno, &mut janela);
    }

    /// A mensagem foi: a janela fecha sem mandar o pendente (só o fim dela o manda), e o próximo
    /// aviso sai na hora (o `abrir` zera o pendente).
    pub fn reiniciar(&self) {
        if let Some((_, tarefa)) = trava(&self.interno.janela).aberta.take() {
            tarefa.abort();
        }
    }
}

/// Manda o aviso e abre a janela.
fn abrir(interno: &Arc<Interno>, janela: &mut Janela) {
    janela.pendente = false;
    (interno.avisar)();
    janela.ultima += 1;
    let numero = janela.ultima;
    // A tarefa não segura os avisos: soltos, eles fecham a janela.
    let fraco = Arc::downgrade(interno);
    let espera = interno.intervalo;
    let tarefa = interno.rt.spawn(async move {
        tokio::time::sleep(espera).await;
        fechar(&fraco, numero);
    });
    janela.aberta = Some((numero, tarefa.abort_handle()));
}

/// A janela `numero` fechou: o pendente sai e abre outra.
fn fechar(fraco: &Weak<Interno>, numero: u64) {
    let Some(interno) = fraco.upgrade() else {
        return;
    };
    let mut janela = trava(&interno.janela);
    if janela.aberta.as_ref().is_none_or(|(aberta, _)| *aberta != numero) {
        return;
    }
    janela.aberta = None;
    if janela.pendente {
        abrir(&interno, &mut janela);
    }
}

fn trava<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod testes {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    /// Os avisos, que só contam quantos foram.
    fn contados() -> (AvisoDeDigitando, Arc<AtomicUsize>) {
        let quantos = Arc::new(AtomicUsize::new(0));
        let contador = Arc::clone(&quantos);
        let avisos = AvisoDeDigitando::novo(Handle::current(), INTERVALO_DOS_AVISOS, move || {
            contador.fetch_add(1, Ordering::SeqCst);
        });
        (avisos, quantos)
    }

    /// Espera até `ms` milissegundos depois de `inicio` (o relógio do tokio, parado no teste).
    async fn ate(inicio: tokio::time::Instant, ms: u64) {
        tokio::time::sleep_until(inicio + Duration::from_millis(ms)).await;
        // As tarefas que acordaram no mesmo instante andam antes de conferir.
        for _ in 0..10 {
            tokio::task::yield_now().await;
        }
    }

    #[tokio::test(start_paused = true)]
    async fn um_aviso_por_janela_e_o_ultimo_adiado_nao_perdido() {
        let inicio = tokio::time::Instant::now();
        let (avisos, quantos) = contados();
        let quantos = || quantos.load(Ordering::SeqCst);

        // As três teclas juntas: um aviso na hora, e o resto fica para o fim da janela.
        avisos.avisar();
        avisos.avisar();
        avisos.avisar();
        assert_eq!(quantos(), 1);
        ate(inicio, 2499).await;
        assert_eq!(quantos(), 1, "a janela ainda aberta");
        ate(inicio, 2501).await;
        assert_eq!(quantos(), 2, "o pendente sai quando a janela fecha");
        // Sem tecla na segunda janela, o fim dela não manda nada.
        ate(inicio, 5001).await;
        assert_eq!(quantos(), 2);
        ate(inicio, 9000).await;
        assert_eq!(quantos(), 2);
        // Com a janela fechada, a tecla seguinte avisa na hora.
        avisos.avisar();
        assert_eq!(quantos(), 3);
    }

    #[tokio::test(start_paused = true)]
    async fn digitando_sem_parar_avisa_a_cada_dois_segundos_e_meio() {
        let inicio = tokio::time::Instant::now();
        let (avisos, quantos) = contados();
        // Uma tecla a cada 100 ms por 10 s (a última aos 9,9 s).
        for passo in 0..100 {
            ate(inicio, passo * 100).await;
            avisos.avisar();
        }
        // Aos 0, 2,5, 5 e 7,5 s; o da última janela sai aos 10 s.
        assert_eq!(quantos.load(Ordering::SeqCst), 4);
        ate(inicio, 10_001).await;
        assert_eq!(quantos.load(Ordering::SeqCst), 5);
        ate(inicio, 20_000).await;
        assert_eq!(quantos.load(Ordering::SeqCst), 5, "parou de digitar, parou de avisar");
    }

    #[tokio::test(start_paused = true)]
    async fn a_mensagem_que_vai_descarta_o_pendente_e_o_proximo_sai_na_hora() {
        let inicio = tokio::time::Instant::now();
        let (avisos, quantos) = contados();
        let quantos = || quantos.load(Ordering::SeqCst);
        avisos.avisar();
        ate(inicio, 1000).await;
        avisos.avisar();
        ate(inicio, 1500).await;
        avisos.reiniciar();
        ate(inicio, 2501).await;
        assert_eq!(quantos(), 1, "o pendente não sai depois da mensagem");
        // Depois da mensagem, a tecla avisa na hora, mesmo dentro dos 2,5 s do último.
        let (avisos, contador) = contados();
        avisos.avisar();
        ate(inicio, 3000).await;
        avisos.reiniciar();
        avisos.avisar();
        assert_eq!(contador.load(Ordering::SeqCst), 2);
        // A janela nova é a que vale: o fim da antiga (aberta aos 2,5 s) não a fecha antes da hora.
        ate(inicio, 4000).await;
        avisos.avisar();
        ate(inicio, 5100).await;
        assert_eq!(
            contador.load(Ordering::SeqCst),
            2,
            "a janela aberta aos 3 s vai até os 5,5 s"
        );
        ate(inicio, 5501).await;
        assert_eq!(contador.load(Ordering::SeqCst), 3);
    }

    #[tokio::test(start_paused = true)]
    async fn soltos_os_avisos_o_pendente_nao_sai() {
        let inicio = tokio::time::Instant::now();
        let (avisos, quantos) = contados();
        avisos.avisar();
        avisos.avisar();
        drop(avisos);
        ate(inicio, 10_000).await;
        assert_eq!(quantos.load(Ordering::SeqCst), 1);
    }
}
