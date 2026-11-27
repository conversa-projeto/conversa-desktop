//! O microfone falso dos testes (TODO 4.9): nunca abre o microfone de verdade. Conta as aberturas e
//! os fechamentos (o teste confere que o microfone só fica aberto enquanto grava), pode falhar ao
//! abrir e grava cada trecho como um tom de 440 Hz em WAV, com a duração que o teste pedir. O nível
//! sobe e desce a cada leitura (a onda da barra nas fotos), sempre acima de 0.

use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use aylis_media::capture::write_wav;

use crate::gravador::{Captura, EntradasDeAudio, Microfone};

/// A taxa dos trechos do falso.
pub const TAXA_DO_MICROFONE_FALSO: u32 = 8000;

/// O microfone falso (clonar é barato: o mesmo estado).
#[derive(Clone)]
pub struct MicrofoneFalso {
    interno: Arc<Mutex<Falso>>,
}

struct Falso {
    aberturas: usize,
    fechamentos: usize,
    falhar: bool,
    /// A duração de cada trecho gravado (0: o trecho sem som).
    segundos: f64,
}

fn travar(m: &Mutex<Falso>) -> MutexGuard<'_, Falso> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Default for MicrofoneFalso {
    fn default() -> Self {
        Self::novo()
    }
}

impl MicrofoneFalso {
    /// O falso que abre e grava trechos de 1 s.
    pub fn novo() -> Self {
        Self {
            interno: Arc::new(Mutex::new(Falso {
                aberturas: 0,
                fechamentos: 0,
                falhar: false,
                segundos: 1.0,
            })),
        }
    }

    /// Os próximos não abrem (`true`: o microfone ocupado ou ausente) ou voltam a abrir.
    pub fn falhar(&self, falhar: bool) {
        travar(&self.interno).falhar = falhar;
    }

    /// Cada trecho gravado daqui em diante dura `segundos` (0: sem som).
    pub fn com_trechos_de(&self, segundos: f64) {
        travar(&self.interno).segundos = segundos.max(0.0);
    }

    /// Quantas vezes o microfone abriu.
    pub fn aberturas(&self) -> usize {
        travar(&self.interno).aberturas
    }

    /// Quantas vezes ele fechou.
    pub fn fechamentos(&self) -> usize {
        travar(&self.interno).fechamentos
    }

    /// O microfone está aberto agora.
    pub fn aberto(&self) -> bool {
        let falso = travar(&self.interno);
        falso.aberturas > falso.fechamentos
    }
}

impl Microfone for MicrofoneFalso {
    fn abrir(&self) -> Result<Box<dyn Captura>, String> {
        let mut falso = travar(&self.interno);
        if falso.falhar {
            return Err("o microfone falso não abriu".into());
        }
        falso.aberturas += 1;
        Ok(Box::new(CapturaFalsa {
            interno: Arc::clone(&self.interno),
            leituras: AtomicU32::new(0),
        }))
    }
}

/// As entradas falsas dos testes (TODO 8.20): a lista que o teste der, e cada abertura pelo nome
/// guardada (o vazio é o padrão) e feita no [`MicrofoneFalso`]. Os nomes de `recusar` não abrem
/// (o escolhido ocupado). Clonar é barato (o mesmo estado).
#[derive(Clone)]
pub struct EntradasFalsas {
    microfone: MicrofoneFalso,
    estado: Arc<Mutex<Entradas>>,
}

#[derive(Default)]
struct Entradas {
    ligadas: Vec<String>,
    recusar: Vec<String>,
    abertas: Vec<String>,
}

impl EntradasFalsas {
    pub fn novas(ligadas: &[&str], microfone: MicrofoneFalso) -> Self {
        Self {
            microfone,
            estado: Arc::new(Mutex::new(Entradas {
                ligadas: ligadas.iter().map(|n| (*n).to_owned()).collect(),
                ..Entradas::default()
            })),
        }
    }

    /// Troca as ligadas (o fone tirado, o novo ligado).
    pub fn ligar(&self, ligadas: &[&str]) {
        self.travar().ligadas = ligadas.iter().map(|n| (*n).to_owned()).collect();
    }

    /// O `nome` não abre daqui em diante.
    pub fn recusar(&self, nome: &str) {
        self.travar().recusar.push(nome.to_owned());
    }

    /// Os nomes pedidos, na ordem (o vazio: o padrão).
    pub fn abertas(&self) -> Vec<String> {
        self.travar().abertas.clone()
    }

    fn travar(&self) -> MutexGuard<'_, Entradas> {
        self.estado.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl EntradasDeAudio for EntradasFalsas {
    fn listar(&self) -> Vec<String> {
        self.travar().ligadas.clone()
    }

    fn abrir_pelo_nome(&self, nome: &str) -> Result<Box<dyn Captura>, String> {
        {
            let mut estado = self.travar();
            estado.abertas.push(nome.to_owned());
            if estado.recusar.iter().any(|r| r == nome) {
                return Err("a entrada falsa recusou".into());
            }
        }
        self.microfone.abrir()
    }
}

/// Um trecho do falso: soltá-lo fecha o microfone.
struct CapturaFalsa {
    interno: Arc<Mutex<Falso>>,
    /// Quantas vezes o nível foi lido.
    leituras: AtomicU32,
}

impl Drop for CapturaFalsa {
    fn drop(&mut self) {
        travar(&self.interno).fechamentos += 1;
    }
}

impl Captura for CapturaFalsa {
    fn nivel(&self) -> f32 {
        let n = self.leituras.fetch_add(1, Ordering::Relaxed) as f32;
        0.2 + 0.7 * ((n * 0.9).sin() * (n * 0.31).cos()).abs()
    }

    fn terminar(self: Box<Self>, destino: &Path) -> Result<f64, String> {
        let segundos = travar(&self.interno).segundos;
        let quantas = (segundos * f64::from(TAXA_DO_MICROFONE_FALSO)).round() as usize;
        let amostras: Vec<i16> = (0..quantas)
            .map(|i| {
                let t = i as f64 / f64::from(TAXA_DO_MICROFONE_FALSO);
                (0.5 * f64::from(i16::MAX) * (2.0 * std::f64::consts::PI * 440.0 * t).sin()) as i16
            })
            .collect();
        write_wav(destino, &amostras, TAXA_DO_MICROFONE_FALSO, 1)?;
        Ok(quantas as f64 / f64::from(TAXA_DO_MICROFONE_FALSO))
    }
}
