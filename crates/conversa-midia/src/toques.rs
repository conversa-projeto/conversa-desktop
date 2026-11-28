//! Os toques da chamada, em laço (TODO 6.7, FC-706; W `composables/useCallPopup.ts`, o
//! `toque.mp3` da recebida e o `chamando.mp3` de quem liga, com `loop = true`): tocam até alguém
//! mandar parar. Quem decide **quando** é o `GerenciadorChamadas` (pelo `ToqueChamada` do
//! `conversa-chamada`); aqui só sai o som.
//!
//! Quem toca de verdade é uma [`SaidaEmLaco`]: no app, o [`LacoDoSistema`] (o `AudioPlayer` do
//! `aylis-media` com `set_looping`, numa thread própria, na saída escolhida ou na padrão); nos
//! testes, o [`LacoFalso`], que só conta. Nenhum teste toca som.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use aylis_media::{AudioOpener, AudioPlayer, OutputSpec};

use crate::fonte_opus::abrir_fonte;

/// O laço mais longo que uma thread de toque segura sozinha, se ninguém mandar parar (o toque da
/// chamada para aos 45 s; o "chamando", aos 45 s sem resposta).
const LACO_MAXIMO: Duration = Duration::from_secs(120);
/// De quanto em quanto a thread do toque olha se já mandaram parar.
const OLHADA: Duration = Duration::from_millis(50);

/// Os sons da chamada em laço.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SomEmLaco {
    /// A chamada recebida tocando aqui (W `public/toque.mp3`).
    Toque,
    /// Liguei e está chamando do outro lado (W `public/chamando.mp3`).
    Chamando,
    /// Entrei na chamada e ainda não chegou som de ninguém, até 10 s (W `public/aguardando.mp3`;
    /// TODO 6.23, CHA-27).
    Aguardando,
}

/// Quem toca os sons em laço (a do sistema, ou a falsa dos testes).
pub trait SaidaEmLaco: Send + Sync {
    /// Toca `som` em laço na saída `saida` (o nome do `AudioOutput`; `None`: a padrão), até o
    /// [`parar`](Self::parar) ou o próximo `tocar`, que troca um pelo outro. Não espera.
    fn tocar(&self, som: SomEmLaco, saida: Option<&str>);

    /// Para o que estiver tocando (sem nada tocando, nada muda).
    fn parar(&self);
}

/// Os toques no alto-falante do sistema: o `AudioPlayer` do `aylis-media` com o MP3 do web (pelo
/// `SymphoniaSource` do Aylis, [`crate::abrir_fonte`]) em laço, numa thread por toque. A saída
/// escolhida que não abre (o fone desligado) dá lugar à padrão. Um toque novo, e o `parar`, calam
/// o anterior: nunca dois por cima um do outro.
pub struct LacoDoSistema {
    toque: &'static [u8],
    chamando: &'static [u8],
    /// O `aguardando.mp3` (CHA-27), quando o app o tem nos recursos; sem ele, o som de espera não
    /// sai (e o que tocava para).
    aguardando: Option<&'static [u8]>,
    /// O número do toque mais novo (o `parar` também conta): a thread de um mais velho sai.
    vez: Arc<AtomicU64>,
}

impl LacoDoSistema {
    /// Com os bytes dos dois toques (o `toque.mp3` e o `chamando.mp3` dos recursos do app).
    pub fn new(toque: &'static [u8], chamando: &'static [u8]) -> Self {
        Self {
            toque,
            chamando,
            aguardando: None,
            vez: Arc::new(AtomicU64::new(0)),
        }
    }

    /// Com o som de espera da conexão (o `aguardando.mp3` dos recursos do app; TODO 6.23, CHA-27).
    #[must_use]
    pub fn com_aguardando(mut self, aguardando: &'static [u8]) -> Self {
        self.aguardando = Some(aguardando);
        self
    }
}

impl SaidaEmLaco for LacoDoSistema {
    fn tocar(&self, som: SomEmLaco, saida: Option<&str>) {
        let bytes = match som {
            SomEmLaco::Toque => self.toque,
            SomEmLaco::Chamando => self.chamando,
            SomEmLaco::Aguardando => match self.aguardando {
                Some(bytes) => bytes,
                None => {
                    tracing::debug!("sem o aguardando.mp3 nos recursos: o som de espera não sai");
                    self.parar();
                    return;
                }
            },
        };
        let vez = self.vez.fetch_add(1, Ordering::SeqCst) + 1;
        let atual = Arc::clone(&self.vez);
        let saida = saida.map(str::to_string);
        let criada = std::thread::Builder::new()
            .name("conversa-toque".into())
            .spawn(move || tocar_em_laco(bytes, saida.as_deref(), vez, &atual));
        if let Err(erro) = criada {
            tracing::warn!(%erro, "o toque não tocou: a thread não abriu");
        }
    }

    fn parar(&self) {
        self.vez.fetch_add(1, Ordering::SeqCst);
    }
}

/// Abre a saída e toca em laço até outro toque (ou o `parar`) mudar a vez, ou o prazo; soltar o
/// player o para. Se a vez mudou enquanto a saída abria, nem começa.
fn tocar_em_laco(bytes: &'static [u8], saida: Option<&str>, vez: u64, atual: &AtomicU64) {
    let abrir = |nome: &str| {
        let abridor: AudioOpener = Box::new(move || abrir_fonte(bytes.to_vec(), "mp3"));
        AudioPlayer::open_on(abridor, None, vec![OutputSpec::new(nome)])
    };
    let aberto = match saida.filter(|s| !s.is_empty()) {
        Some(nome) => abrir(nome).or_else(|erro| {
            tracing::info!(%erro, "a saída de áudio escolhida não abriu: o toque vai na padrão");
            abrir("")
        }),
        None => abrir(""),
    };
    let player = match aberto {
        Ok(player) => player,
        Err(erro) => {
            tracing::warn!(%erro, "o toque não tocou");
            return;
        }
    };
    if atual.load(Ordering::SeqCst) != vez {
        return;
    }
    player.set_looping(true);
    player.play();
    let prazo = Instant::now() + LACO_MAXIMO;
    while Instant::now() < prazo && atual.load(Ordering::SeqCst) == vez {
        std::thread::sleep(OLHADA);
    }
    player.stop();
}

/// O que o [`LacoFalso`] fez, na ordem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AcaoDoLaco {
    /// Tocaria `som` em laço, na saída dele.
    Tocou(SomEmLaco, Option<String>),
    Parou,
}

/// A saída em laço falsa dos testes: guarda o que tocaria e o que pararia, sem som nenhum.
/// Clonar é barato (o mesmo estado).
#[derive(Clone, Default)]
pub struct LacoFalso {
    acoes: Arc<Mutex<Vec<AcaoDoLaco>>>,
}

fn travar<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    // Envenenado = um *panic* com a trava presa, que não chegou a trocar o valor.
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl LacoFalso {
    /// O que ele fez, na ordem.
    pub fn acoes(&self) -> Vec<AcaoDoLaco> {
        travar(&self.acoes).clone()
    }

    /// O que estaria tocando agora (o último `tocar` sem `parar` depois).
    pub fn tocando(&self) -> Option<SomEmLaco> {
        match travar(&self.acoes).last() {
            Some(AcaoDoLaco::Tocou(som, _)) => Some(*som),
            _ => None,
        }
    }
}

impl SaidaEmLaco for LacoFalso {
    fn tocar(&self, som: SomEmLaco, saida: Option<&str>) {
        travar(&self.acoes).push(AcaoDoLaco::Tocou(som, saida.map(str::to_string)));
    }

    fn parar(&self) {
        travar(&self.acoes).push(AcaoDoLaco::Parou);
    }
}
