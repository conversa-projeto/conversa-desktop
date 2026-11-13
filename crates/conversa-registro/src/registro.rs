use std::collections::VecDeque;
use std::fmt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, TryLockError};
use std::time::Duration;

use tracing_subscriber::layer::SubscriberExt;

use crate::{ArquivosDoRegistro, CamadaDoRegistro, Nivel, Sigilo, linha_do_registro};

/// Quantas linhas esperam o disco, no máximo (uma rajada de erros não come a memória).
const CAPACIDADE_FILA: usize = 20_000;
/// Quantas linhas a thread grava de uma vez.
const LOTE: usize = 500;
/// Quanto o *panic* espera o arquivo ficar livre antes de desistir (a mensagem padrão do Rust, no
/// terminal, sai de qualquer jeito).
pub const PRAZO_DO_PANICO: Duration = Duration::from_secs(1);

/// O registro do app (≈ `Registro` do Kotlin): as linhas entram numa fila e uma thread só, a
/// `registro`, grava nos [`ArquivosDoRegistro`]. Quem registra não espera o disco.
///
/// Os clones são o mesmo registro. No app há um só, criado no começo do `main` por
/// [`Registro::iniciar`]; os testes criam o deles com [`Registro::novo`].
#[derive(Clone)]
pub struct Registro {
    interno: Arc<Interno>,
}

struct Interno {
    arquivos: ArquivosDoRegistro,
    sigilo: Sigilo,
    fila: Mutex<VecDeque<String>>,
    tem_linha: Condvar,
    descartadas: AtomicUsize,
    /// Fica com a thread enquanto ela grava um lote tirado da fila: o [`Registro::descarregar`]
    /// espera esse lote antes de gravar o dele (a ordem das linhas fica a de entrada). A ordem das
    /// travas é sempre a fila, depois esta.
    gravando: Mutex<()>,
}

/// Por que o registro não ligou.
#[derive(Debug)]
pub enum ErroAoIniciar {
    /// Sem `%LOCALAPPDATA%` (nem `$HOME` fora do Windows): não há onde gravar.
    SemPasta,
    /// Já havia um assinante do `tracing` no processo (o registro liga uma vez só).
    JaIniciado,
    /// Não deu para criar a thread que grava.
    Thread(std::io::Error),
}

impl fmt::Display for ErroAoIniciar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroAoIniciar::SemPasta => f.write_str("sem pasta para o registro do app (LOCALAPPDATA)"),
            ErroAoIniciar::JaIniciado => f.write_str("o registro do app já foi iniciado neste processo"),
            ErroAoIniciar::Thread(e) => write!(f, "não deu para criar a thread do registro: {e}"),
        }
    }
}

impl std::error::Error for ErroAoIniciar {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ErroAoIniciar::Thread(e) => Some(e),
            _ => None,
        }
    }
}

/// `%LOCALAPPDATA%\Conversa\registro` (fora do Windows, `$XDG_STATE_HOME/conversa/registro` ou
/// `~/.local/state/conversa/registro`).
pub fn pasta_padrao() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("Conversa").join("registro"))
    }
    #[cfg(not(windows))]
    {
        std::env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local").join("state")))
            .map(|p| p.join("conversa").join("registro"))
    }
}

impl Registro {
    /// Liga o registro do app: os arquivos em [`pasta_padrao`], a camada do `tracing` como assinante
    /// do processo e a captura de *panic*. Uma vez, no começo do `main`, antes do Aylis e do tokio. No
    /// build de desenvolvimento, as mesmas linhas (já com o [`Sigilo`]) também saem no terminal.
    pub fn iniciar() -> Result<Registro, ErroAoIniciar> {
        let pasta = pasta_padrao().ok_or(ErroAoIniciar::SemPasta)?;
        let registro = Registro::novo(ArquivosDoRegistro::do_sistema(pasta), Sigilo::new())?;
        let assinante = tracing_subscriber::registry().with(registro.camada(cfg!(debug_assertions)));
        tracing::subscriber::set_global_default(assinante).map_err(|_| ErroAoIniciar::JaIniciado)?;
        registro.capturar_panicos();
        tracing::info!(pasta = %registro.arquivos().pasta().display(), "registro do app iniciado");
        Ok(registro)
    }

    /// Um registro com a thread que grava, sem ligar nada no processo (para os testes, e para o
    /// [`iniciar`](Self::iniciar)).
    pub fn novo(arquivos: ArquivosDoRegistro, sigilo: Sigilo) -> Result<Registro, ErroAoIniciar> {
        let registro = Registro {
            interno: Arc::new(Interno {
                arquivos,
                sigilo,
                fila: Mutex::new(VecDeque::new()),
                tem_linha: Condvar::new(),
                descartadas: AtomicUsize::new(0),
                gravando: Mutex::new(()),
            }),
        };
        let da_thread = registro.clone();
        std::thread::Builder::new()
            .name("registro".into())
            .spawn(move || da_thread.gravar_sempre())
            .map_err(ErroAoIniciar::Thread)?;
        Ok(registro)
    }

    /// O [`Sigilo`] das linhas: quem conhece um segredo em uso (o token, a credencial do TURN) o
    /// guarda aqui.
    pub fn sigilo(&self) -> &Sigilo {
        &self.interno.sigilo
    }

    pub fn arquivos(&self) -> &ArquivosDoRegistro {
        &self.interno.arquivos
    }

    /// A camada do `tracing` que escreve neste registro (com `ecoar`, também no terminal).
    pub fn camada(&self, ecoar: bool) -> CamadaDoRegistro {
        CamadaDoRegistro::new(self.clone(), ecoar)
    }

    /// Monta a linha com o momento local e o [`Sigilo`].
    pub fn linha(&self, nivel: Nivel, area: &str, thread: &str, mensagem: &str) -> String {
        linha_do_registro(
            self.arquivos().agora_local(),
            nivel,
            Some(area),
            thread,
            mensagem,
            self.sigilo(),
        )
    }

    /// Põe a linha na fila. Com a fila cheia (rajada de erros), descarta e avisa depois quantas foram.
    pub fn anotar(&self, linha: String) {
        let mut fila = self.fila();
        if fila.len() >= CAPACIDADE_FILA {
            self.interno.descartadas.fetch_add(1, Ordering::Relaxed);
            return;
        }
        fila.push_back(linha);
        drop(fila);
        self.interno.tem_linha.notify_one();
    }

    /// Grava agora, na thread de quem chamou, o que está na fila e a `linha` (o processo pode morrer
    /// em seguida: um *panic*). Não espera o lote que a thread do registro estiver gravando, e desiste
    /// do arquivo depois de [`PRAZO_DO_PANICO`]: um *panic* de dentro de uma gravação tem a trava na
    /// mão, e esperar por ela pararia o app em vez de deixá-lo cair.
    pub fn anotar_agora(&self, linha: String) {
        let mut lote: Vec<String> = match self.interno.fila.try_lock() {
            Ok(mut fila) => fila.drain(..).collect(),
            Err(TryLockError::Poisoned(envenenada)) => envenenada.into_inner().drain(..).collect(),
            Err(TryLockError::WouldBlock) => Vec::new(),
        };
        lote.push(linha);
        self.arquivos().escrever_sem_esperar(&lote, PRAZO_DO_PANICO);
    }

    /// Grava agora o que está na fila, depois do lote que a thread estiver gravando, e fecha o
    /// arquivo (no fim do `main`, e nos testes antes de ler o arquivo).
    pub fn descarregar(&self) {
        let mut fila = self.fila();
        let lote: Vec<String> = fila.drain(..).collect();
        let _gravando = self.interno.gravando.lock().unwrap_or_else(PoisonError::into_inner);
        drop(fila);
        self.arquivos().escrever(&lote);
        self.arquivos().fechar();
    }

    /// Um *panic* vai para o arquivo na hora, com a mensagem, o lugar e a pilha, e depois segue para
    /// o tratamento que já havia (o padrão escreve no terminal).
    pub fn capturar_panicos(&self) {
        let registro = self.clone();
        let anterior = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let thread = std::thread::current();
            let nome = thread.name().unwrap_or("sem-nome");
            let payload = info.payload();
            let mensagem = payload
                .downcast_ref::<&str>()
                .copied()
                .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
                .unwrap_or("(sem mensagem)");
            let lugar = info
                .location()
                .map(|l| format!(" em {}:{}", l.file(), l.line()))
                .unwrap_or_default();
            let pilha = std::backtrace::Backtrace::force_capture();
            let texto = format!("Erro não tratado (panic){lugar}: {mensagem}\nPilha:\n{pilha}");
            registro.anotar_agora(registro.linha(Nivel::Falha, "falha", nome, texto.trim_end()));
            anterior(info);
        }));
    }

    fn gravar_sempre(&self) {
        self.arquivos().limpar_antigos();
        loop {
            let mut fila = self.fila();
            while fila.is_empty() {
                fila = self
                    .interno
                    .tem_linha
                    .wait(fila)
                    .unwrap_or_else(PoisonError::into_inner);
            }
            let quantas = fila.len().min(LOTE);
            let mut lote: Vec<String> = fila.drain(..quantas).collect();
            // Pega a trava da gravação antes de soltar a fila: quem descarrega espera este lote.
            let gravando = self.interno.gravando.lock().unwrap_or_else(PoisonError::into_inner);
            drop(fila);
            let perdidas = self.interno.descartadas.swap(0, Ordering::Relaxed);
            if perdidas > 0 {
                let aviso = format!("{perdidas} linhas descartadas (fila cheia)");
                lote.insert(0, self.linha(Nivel::Aviso, "registro", "registro", &aviso));
            }
            self.arquivos().escrever(&lote);
            drop(gravando);
        }
    }

    fn fila(&self) -> MutexGuard<'_, VecDeque<String>> {
        self.interno.fila.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
