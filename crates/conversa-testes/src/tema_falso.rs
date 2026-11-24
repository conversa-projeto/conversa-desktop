//! O tema dos apps do Windows de mentira (TODO 8.13): o teste diz se os apps estão no escuro e
//! troca o tema como o `WM_SETTINGCHANGE` do Windows avisaria. Nada lê nem escreve o registro.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use conversa_sistema::tema_do_windows::{AvisoDoTema, EscutaDoTema, TemaDoWindows};

type Aviso = Arc<dyn Fn() + Send + Sync>;

#[derive(Default)]
struct Estado {
    escuro: Option<bool>,
    /// As escutas vivas (o número de cada uma e o aviso dela).
    escutas: Vec<(u64, Aviso)>,
    proxima: u64,
    leituras: usize,
}

/// O tema de mentira. Clonar dá o mesmo (o teste fica com um, o app com o outro).
#[derive(Clone, Default)]
pub struct TemaDoWindowsFalso {
    estado: Arc<Mutex<Estado>>,
}

impl TemaDoWindowsFalso {
    /// Com os apps no escuro (`Some(true)`), no claro (`Some(false)`) ou sem o valor (`None`).
    pub fn novo(escuro: Option<bool>) -> Self {
        let falso = Self::default();
        falso.estado().escuro = escuro;
        falso
    }

    fn estado(&self) -> MutexGuard<'_, Estado> {
        self.estado.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A pessoa trocou o modo dos apps: o valor novo, e o aviso a cada escuta viva (fora da trava,
    /// como da thread da janela do Windows).
    pub fn trocar(&self, escuro: Option<bool>) {
        let avisos: Vec<Aviso> = {
            let mut estado = self.estado();
            estado.escuro = escuro;
            estado.escutas.iter().map(|(_, aviso)| Arc::clone(aviso)).collect()
        };
        for aviso in avisos {
            aviso();
        }
    }

    /// Quantas escutas estão vivas.
    pub fn escutas(&self) -> usize {
        self.estado().escutas.len()
    }

    /// Quantas vezes o tema foi lido.
    pub fn leituras(&self) -> usize {
        self.estado().leituras
    }
}

impl TemaDoWindows for TemaDoWindowsFalso {
    fn apps_no_escuro(&self) -> Option<bool> {
        let mut estado = self.estado();
        estado.leituras += 1;
        estado.escuro
    }

    fn escutar(&self, aviso: AvisoDoTema) -> Option<Box<dyn EscutaDoTema>> {
        let mut estado = self.estado();
        let numero = estado.proxima;
        estado.proxima += 1;
        estado.escutas.push((numero, Arc::from(aviso)));
        Some(Box::new(EscutaFalsa {
            estado: Arc::clone(&self.estado),
            numero,
        }))
    }
}

/// A escuta de mentira: cair tira o aviso dela.
struct EscutaFalsa {
    estado: Arc<Mutex<Estado>>,
    numero: u64,
}

impl EscutaDoTema for EscutaFalsa {}

impl Drop for EscutaFalsa {
    fn drop(&mut self) {
        self.estado
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .escutas
            .retain(|(numero, _)| *numero != self.numero);
    }
}
