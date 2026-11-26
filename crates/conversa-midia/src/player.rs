//! O `PlayerAudio` (TODO 4.8, FC-405, ANX-10; ≈ K `core/media` `PlayerAudio.kt`; W
//! `composables/useAudioManager.ts`): o *player* único do app, **um áudio por vez**. Tocar outro
//! para o anterior; sair da conversa e entrar numa chamada (Etapa 6: o `GerenciadorChamadas` guarda
//! um clone e chama [`PlayerAudio::parar`]) param o que toca.
//!
//! Quem toca de verdade é um [`Tocador`], aberto por um [`AbridorDeAudio`]: no app, o
//! [`AbridorDoSistema`] (o `AudioPlayer` do `aylis-media` com a [`crate::FonteOpus`] para o Opus
//! do web, o contorno da IR-07); nos testes, o [`crate::AbridorFalso`], sem som nenhum.
//!
//! O arquivo abre numa thread própria (o `AudioPlayer::open` espera a saída de áudio responder):
//! quem chama [`PlayerAudio::tocar`] nunca espera. Enquanto abre, o [`EstadoAudio::abrindo`]. O que
//! acontece uma vez (o áudio que tocou até o fim, o que não abriu) fica em
//! [`PlayerAudio::avisos`], para a tela ler junto com o estado (a cada 200 ms enquanto toca, como
//! o `INTERVALO_POSICAO_MS` do Kotlin).

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use aylis_media::{AudioOpener, AudioPlayer, AudioSource};

use crate::fonte_opus::abrir_fonte;
use crate::velocidade::{FonteAcelerada, VelocidadeCompartilhada};

/// Chamado (em outra thread) quando o som toca até o fim.
pub type AoTerminar = Box<dyn Fn() + Send>;

/// O som aberto de um arquivo, parado até [`Tocador::tocar`].
pub trait Tocador: Send {
    fn tocar(&self);
    fn pausar(&self);
    /// Vai para `segundos` (a próxima leitura começa ali), sem mudar se toca ou não.
    fn buscar(&self, segundos: f64);
    /// Em segundos: o que já saiu no alto-falante.
    fn posicao(&self) -> f64;
    fn duracao(&self) -> Option<f64>;
    /// Toca na `velocidade` (1, 1,5, 2 ou 3; 9.8), com o tom preservado, de onde está. O padrão
    /// não muda nada (o tocador sem velocidade).
    fn definir_velocidade(&self, _velocidade: f64) {}
}

/// Abre os arquivos de áudio (o do sistema, ou o falso dos testes).
pub trait AbridorDeAudio: Send + Sync {
    /// Abre `arquivo` (da extensão `extensao`, sem o ponto; o cache guarda os anexos sem ela), com
    /// `ao_terminar` para quando o som acabar. Espera a saída de áudio: chamado fora da tela.
    fn abrir(&self, arquivo: &Path, extensao: &str, ao_terminar: AoTerminar) -> Result<Box<dyn Tocador>, String>;
}

/// O áudio no alto-falante do sistema: o `AudioPlayer` do `aylis-media` (cpal, a mistura a 48 kHz,
/// a posição e o fim), com a [`crate::FonteOpus`] para o Opus do web e o `SymphoniaSource` do
/// Aylis para o resto ([`crate::abrir_fonte`]). O arquivo é lido inteiro (as mensagens de voz são
/// pequenas) na thread do áudio. A fonte passa pela [`FonteAcelerada`] (a velocidade, 9.8: o
/// contorno da IR-09), que em 1x não muda nada.
#[derive(Debug, Clone, Copy, Default)]
pub struct AbridorDoSistema;

impl AbridorDeAudio for AbridorDoSistema {
    fn abrir(&self, arquivo: &Path, extensao: &str, ao_terminar: AoTerminar) -> Result<Box<dyn Tocador>, String> {
        let (arquivo, extensao) = (arquivo.to_path_buf(), extensao.to_string());
        let velocidade = VelocidadeCompartilhada::nova(1.0);
        let da_fonte = velocidade.clone();
        let abridor: AudioOpener = Box::new(move || {
            let bytes = std::fs::read(&arquivo).map_err(|erro| format!("o arquivo não abriu: {erro}"))?;
            let fonte = abrir_fonte(bytes, &extensao)?;
            Ok(Box::new(FonteAcelerada::nova(fonte, da_fonte)) as Box<dyn AudioSource>)
        });
        let player = AudioPlayer::open(abridor, Some(ao_terminar))?;
        Ok(Box::new(TocadorDoSistema {
            player,
            velocidade,
            base: Mutex::new(0.0),
        }))
    }
}

/// O `AudioPlayer` com a velocidade. A posição dele conta o que saiu no alto-falante desde a
/// última busca; o tempo do arquivo é a `base` (onde a busca deixou) mais esse tanto vezes a
/// velocidade. Trocar a velocidade busca o ponto de agora, para a conta recomeçar nela.
struct TocadorDoSistema {
    player: AudioPlayer,
    velocidade: VelocidadeCompartilhada,
    /// O tempo do arquivo na última busca (em segundos).
    base: Mutex<f64>,
}

impl TocadorDoSistema {
    fn base(&self) -> MutexGuard<'_, f64> {
        self.base.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Tocador for TocadorDoSistema {
    fn tocar(&self) {
        self.player.play();
    }

    fn pausar(&self) {
        self.player.pause();
    }

    fn buscar(&self, segundos: f64) {
        *self.base() = segundos.max(0.0);
        self.player.seek(segundos);
    }

    fn posicao(&self) -> f64 {
        let base = *self.base();
        let tocado = (self.player.position() - base).max(0.0);
        base + tocado * self.velocidade.ler()
    }

    fn duracao(&self) -> Option<f64> {
        self.player.duration()
    }

    fn definir_velocidade(&self, velocidade: f64) {
        if (self.velocidade.ler() - velocidade).abs() < 1e-9 {
            return;
        }
        let agora = self.posicao();
        self.velocidade.definir(velocidade);
        self.buscar(agora);
    }
}

/// O que o player está tocando (K `EstadoAudio`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct EstadoAudio {
    /// O áudio no player (a chave da tela, `conversa_modelo::audio::chave_do_audio`).
    pub chave: Option<String>,
    /// O arquivo ainda está abrindo.
    pub abrindo: bool,
    pub tocando: bool,
    /// Em segundos. Volta a 0 quando o áudio termina (como o web).
    pub posicao: f64,
    /// A do arquivo, quando ele já abriu.
    pub duracao: Option<f64>,
}

/// O que aconteceu uma vez no player (K `terminados` e `falhas`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AvisoDoPlayer {
    /// O áudio desta chave tocou até o fim (parar ou trocar não conta): a conversa toca o próximo
    /// (ANX-19).
    Terminou(String),
    /// O áudio desta chave não abriu (o arquivo, o formato, a saída de áudio).
    Falhou(String),
}

/// O player único do app (ver o módulo). Clonar é barato: os clones são o mesmo player.
#[derive(Clone)]
pub struct PlayerAudio {
    interno: Arc<Interno>,
}

struct Interno {
    abridor: Arc<dyn AbridorDeAudio>,
    estado: Mutex<Dentro>,
}

#[derive(Default)]
struct Dentro {
    /// Cada [`PlayerAudio::tocar`] e cada [`PlayerAudio::parar`] mudam: o arquivo que abre depois
    /// de outro pedido, e o fim de um áudio que já saiu do player, não contam.
    geracao: u64,
    chave: Option<String>,
    tocador: Option<Box<dyn Tocador>>,
    abrindo: bool,
    tocando: bool,
    /// Tocou até o fim: parado no começo.
    terminou: bool,
    avisos: Vec<AvisoDoPlayer>,
    /// A velocidade de todos os áudios (9.8): o que abrir já toca nela.
    velocidade: f64,
}

impl PlayerAudio {
    /// O player que abre os arquivos com o `abridor`.
    pub fn novo(abridor: Arc<dyn AbridorDeAudio>) -> Self {
        Self {
            interno: Arc::new(Interno {
                abridor,
                estado: Mutex::new(Dentro {
                    velocidade: 1.0,
                    ..Dentro::default()
                }),
            }),
        }
    }

    /// O do app: o alto-falante do sistema ([`AbridorDoSistema`]).
    pub fn do_sistema() -> Self {
        Self::novo(Arc::new(AbridorDoSistema))
    }

    /// Começa `arquivo` do início (a `extensao` diz o formato), no lugar do que estiver tocando
    /// (que para na hora). O arquivo abre numa thread própria e toca assim que abrir, se nada
    /// mais foi pedido no meio.
    pub fn tocar(&self, chave: &str, arquivo: &Path, extensao: &str) {
        let geracao = {
            let mut dentro = self.interno.travar();
            dentro.geracao += 1;
            dentro.tocador = None;
            dentro.chave = Some(chave.to_string());
            dentro.abrindo = true;
            dentro.tocando = false;
            dentro.terminou = false;
            dentro.geracao
        };
        let interno = Arc::clone(&self.interno);
        let pedido = Pedido {
            geracao,
            chave: chave.to_string(),
            arquivo: arquivo.to_path_buf(),
            extensao: extensao.to_string(),
        };
        let aberta = std::thread::Builder::new()
            .name("conversa-audio".into())
            .spawn(move || interno.abrir(pedido));
        if let Err(erro) = aberta {
            tracing::warn!(%erro, "a thread do áudio não abriu");
            self.interno.falhou(geracao, chave);
        }
    }

    /// Pausa (o mesmo áudio continua no player).
    pub fn pausar(&self) {
        let mut dentro = self.interno.travar();
        if let Some(tocador) = &dentro.tocador {
            tocador.pausar();
        }
        dentro.tocando = false;
    }

    /// Continua de onde parou (do começo, se tinha terminado).
    pub fn continuar(&self) {
        let mut dentro = self.interno.travar();
        let Some(tocador) = &dentro.tocador else {
            return;
        };
        if dentro.terminou {
            tocador.buscar(0.0);
        }
        tocador.tocar();
        dentro.tocando = true;
        dentro.terminou = false;
    }

    /// A velocidade de todos os áudios (9.8, ANX-18): vale na hora para o que está no player, de
    /// onde ele está, e para os que abrirem depois.
    pub fn definir_velocidade(&self, velocidade: f64) {
        let mut dentro = self.interno.travar();
        if (dentro.velocidade - velocidade).abs() < 1e-9 {
            return;
        }
        dentro.velocidade = velocidade;
        if let Some(tocador) = &dentro.tocador {
            tocador.definir_velocidade(velocidade);
        }
    }

    /// A velocidade de agora (1x até a primeira troca).
    pub fn velocidade(&self) -> f64 {
        self.interno.travar().velocidade
    }

    /// Pula para `segundos` no áudio do player, tocando ou não.
    pub fn buscar(&self, segundos: f64) {
        let mut dentro = self.interno.travar();
        if let Some(tocador) = &dentro.tocador {
            tocador.buscar(segundos.max(0.0));
            dentro.terminou = false;
        }
    }

    /// Para e tira o áudio do player (a conversa que fecha, a chamada que começa).
    pub fn parar(&self) {
        let mut dentro = self.interno.travar();
        dentro.geracao += 1;
        dentro.tocador = None;
        dentro.chave = None;
        dentro.abrindo = false;
        dentro.tocando = false;
        dentro.terminou = false;
    }

    /// O estado de agora, com a posição lida do tocador.
    pub fn estado(&self) -> EstadoAudio {
        let dentro = self.interno.travar();
        let tocador = dentro.tocador.as_ref();
        EstadoAudio {
            chave: dentro.chave.clone(),
            abrindo: dentro.abrindo,
            tocando: dentro.tocando,
            posicao: if dentro.terminou {
                0.0
            } else {
                tocador.map_or(0.0, |t| t.posicao().max(0.0))
            },
            duracao: tocador.and_then(|t| t.duracao()).filter(|d| d.is_finite() && *d > 0.0),
        }
    }

    /// O que aconteceu desde a última leitura, na ordem (e sai daqui).
    pub fn avisos(&self) -> Vec<AvisoDoPlayer> {
        std::mem::take(&mut self.interno.travar().avisos)
    }
}

/// Um [`PlayerAudio::tocar`] a caminho da thread que abre o arquivo.
struct Pedido {
    geracao: u64,
    chave: String,
    arquivo: PathBuf,
    extensao: String,
}

impl Interno {
    fn travar(&self) -> MutexGuard<'_, Dentro> {
        self.estado.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Na thread do pedido: abre o arquivo e, se nada mais foi pedido no meio, toca.
    fn abrir(self: Arc<Self>, pedido: Pedido) {
        let fraco: Weak<Interno> = Arc::downgrade(&self);
        let geracao = pedido.geracao;
        let ao_terminar: AoTerminar = Box::new(move || {
            if let Some(interno) = fraco.upgrade() {
                interno.terminou(geracao);
            }
        });
        let aberto = self.abridor.abrir(&pedido.arquivo, &pedido.extensao, ao_terminar);
        let mut dentro = self.travar();
        if dentro.geracao != geracao {
            // Outro áudio (ou o parar) veio enquanto este abria: este cai sem tocar.
            return;
        }
        dentro.abrindo = false;
        match aberto {
            Ok(tocador) => {
                if (dentro.velocidade - 1.0).abs() > 1e-9 {
                    tocador.definir_velocidade(dentro.velocidade);
                }
                tocador.tocar();
                dentro.tocador = Some(tocador);
                dentro.tocando = true;
            }
            Err(erro) => {
                // O motivo é técnico (o formato, a saída de áudio); o caminho e o nome ficam de fora.
                tracing::warn!(erro = %erro, extensao = %pedido.extensao, "o áudio não tocou");
                drop(dentro);
                self.falhou(geracao, &pedido.chave);
            }
        }
    }

    fn falhou(&self, geracao: u64, chave: &str) {
        let mut dentro = self.travar();
        if dentro.geracao != geracao {
            return;
        }
        dentro.chave = None;
        dentro.abrindo = false;
        dentro.tocando = false;
        dentro.avisos.push(AvisoDoPlayer::Falhou(chave.to_string()));
    }

    /// O som do pedido `geracao` acabou (na thread do áudio): parado no começo, e o aviso.
    fn terminou(&self, geracao: u64) {
        let mut dentro = self.travar();
        if dentro.geracao != geracao {
            return;
        }
        let Some(chave) = dentro.chave.clone() else {
            return;
        };
        dentro.tocando = false;
        dentro.terminou = true;
        dentro.avisos.push(AvisoDoPlayer::Terminou(chave));
    }
}
