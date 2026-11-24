//! O abridor falso dos testes (sem som, sem a saída de áudio): o [`crate::PlayerAudio`] dos testes
//! sem janela toca por ele. O teste diz a duração, faz a posição andar ([`AbridorFalso::avancar`]),
//! termina o som ([`AbridorFalso::terminar`]) e vê o que foi aberto.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::player::{AbridorDeAudio, AoTerminar, Tocador};

/// O abridor falso (clonar é barato: o mesmo estado).
#[derive(Clone, Default)]
pub struct AbridorFalso {
    interno: Arc<Mutex<Falso>>,
}

#[derive(Default)]
struct Falso {
    /// Os arquivos abertos, na ordem, com a extensão.
    abertos: Vec<(PathBuf, String)>,
    /// A duração dos próximos.
    duracao: Option<f64>,
    /// Os próximos não abrem.
    falhar: bool,
    /// O som aberto por último.
    atual: Option<Aberto>,
}

/// Um som aberto e o fim dele (o `on_end` do player).
#[derive(Clone)]
struct Aberto {
    som: Arc<Mutex<Som>>,
    ao_terminar: Arc<Mutex<AoTerminar>>,
}

#[derive(Debug, Default)]
struct Som {
    tocando: bool,
    posicao: f64,
    duracao: Option<f64>,
    /// A velocidade pedida pelo player (9.8; 1 ao abrir).
    velocidade: f64,
}

fn travar<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl AbridorFalso {
    /// O que abre os arquivos com a `duracao` (segundos).
    pub fn com_duracao(duracao: Option<f64>) -> Self {
        let falso = Self::default();
        travar(&falso.interno).duracao = duracao;
        falso
    }

    /// Os próximos arquivos não abrem (`true`) ou voltam a abrir.
    pub fn falhar(&self, falhar: bool) {
        travar(&self.interno).falhar = falhar;
    }

    /// Os arquivos abertos até agora, na ordem.
    pub fn abertos(&self) -> Vec<PathBuf> {
        travar(&self.interno).abertos.iter().map(|(a, _)| a.clone()).collect()
    }

    /// As extensões com que cada um abriu.
    pub fn extensoes(&self) -> Vec<String> {
        travar(&self.interno).abertos.iter().map(|(_, e)| e.clone()).collect()
    }

    /// O som aberto por último está tocando.
    pub fn tocando(&self) -> bool {
        self.som().is_some_and(|s| travar(&s).tocando)
    }

    /// A posição do som aberto por último.
    pub fn posicao(&self) -> f64 {
        self.som().map_or(0.0, |s| travar(&s).posicao)
    }

    /// A velocidade do som aberto por último (9.8; sem som, 1).
    pub fn velocidade(&self) -> f64 {
        self.som().map_or(1.0, |s| travar(&s).velocidade)
    }

    /// A posição do som aberto por último anda `segundos` do relógio do teste, se ele estiver
    /// tocando (vezes a velocidade: em 2x, o arquivo anda o dobro).
    pub fn avancar(&self, segundos: f64) {
        if let Some(som) = self.som() {
            let mut som = travar(&som);
            if som.tocando {
                som.posicao += segundos * som.velocidade;
            }
        }
    }

    /// O som aberto por último toca até o fim: para, e o fim é avisado (como o `on_end` do
    /// `AudioPlayer`, de outra thread).
    pub fn terminar(&self) {
        let atual = travar(&self.interno).atual.clone();
        if let Some(Aberto { som, ao_terminar }) = atual {
            {
                let mut som = travar(&som);
                som.tocando = false;
                som.posicao = som.duracao.unwrap_or(som.posicao);
            }
            (travar(&ao_terminar))();
        }
    }

    fn som(&self) -> Option<Arc<Mutex<Som>>> {
        travar(&self.interno).atual.as_ref().map(|a| Arc::clone(&a.som))
    }
}

impl AbridorDeAudio for AbridorFalso {
    fn abrir(&self, arquivo: &Path, extensao: &str, ao_terminar: AoTerminar) -> Result<Box<dyn Tocador>, String> {
        let mut falso = travar(&self.interno);
        falso.abertos.push((arquivo.to_path_buf(), extensao.to_string()));
        if falso.falhar {
            return Err("formato não reconhecido (falso)".into());
        }
        let som = Arc::new(Mutex::new(Som {
            duracao: falso.duracao,
            velocidade: 1.0,
            ..Som::default()
        }));
        falso.atual = Some(Aberto {
            som: Arc::clone(&som),
            ao_terminar: Arc::new(Mutex::new(ao_terminar)),
        });
        Ok(Box::new(TocadorFalso(som)))
    }
}

struct TocadorFalso(Arc<Mutex<Som>>);

impl Tocador for TocadorFalso {
    fn tocar(&self) {
        travar(&self.0).tocando = true;
    }

    fn pausar(&self) {
        travar(&self.0).tocando = false;
    }

    fn buscar(&self, segundos: f64) {
        travar(&self.0).posicao = segundos;
    }

    fn posicao(&self) -> f64 {
        travar(&self.0).posicao
    }

    fn duracao(&self) -> Option<f64> {
        travar(&self.0).duracao
    }

    fn definir_velocidade(&self, velocidade: f64) {
        travar(&self.0).velocidade = velocidade;
    }
}
