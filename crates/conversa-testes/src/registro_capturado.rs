//! O registro (`tracing`) de um teste, capturado em texto: a mensagem e **todos** os campos de cada
//! evento, sem a redação do `conversa-registro`. Serve para provar que o código não manda ao
//! registro o que não pode (o token, a senha, o texto de uma mensagem): se mandasse, o `Sigilo`
//! esconderia parte, e o teste não veria o erro.
//!
//! Vale na thread do teste (`set_default`): use o `#[tokio::test]` de uma thread só, o padrão. E
//! comece o teste por ela, num binário em que nenhum teste sem captura passe pelos mesmos pontos
//! de registro (os do `conversa-rede` ficam todos no `tests/registro.rs`): o `tracing` guarda,
//! para cada ponto, se algum assinante o ouve, e um teste sem captura em outra thread, passando
//! por um ponto pela primeira vez bem na hora em que a captura começa, deixa o ponto marcado como
//! "ninguém ouve" (uma linha some do registro).

use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};

use tracing::field::{Field, Visit};
use tracing::subscriber::DefaultGuard;
use tracing::{Event, Subscriber};
use tracing_subscriber::layer::{Context, Layer, SubscriberExt};

/// As linhas que o teste registrou, uma por evento: `NIVEL alvo: mensagem campo=valor…`.
#[derive(Debug, Clone, Default)]
pub struct RegistroCapturado {
    linhas: Arc<Mutex<Vec<String>>>,
}

impl RegistroCapturado {
    /// Passa a capturar todos os níveis na thread atual, até o guarda ser largado.
    pub fn instalar() -> (Self, DefaultGuard) {
        let captura = Self::default();
        let assinante = tracing_subscriber::registry().with(Camada {
            linhas: Arc::clone(&captura.linhas),
        });
        let guarda = tracing::subscriber::set_default(assinante);
        (captura, guarda)
    }

    /// Passa a capturar todos os níveis em **todas** as threads do processo, até o fim dele (o
    /// `set_global_default`): para a sessão inteira do app, em que a rede, o banco e a fila
    /// registram nas threads do runtime do núcleo (TODO 3.24). O assinante global é um só por
    /// processo: um binário de teste só dele, com um teste só, que começa por aqui; `None` se já
    /// havia outro.
    pub fn instalar_em_todas_as_threads() -> Option<Self> {
        let captura = Self::default();
        let assinante = tracing_subscriber::registry().with(Camada {
            linhas: Arc::clone(&captura.linhas),
        });
        tracing::subscriber::set_global_default(assinante).ok()?;
        Some(captura)
    }

    pub fn linhas(&self) -> Vec<String> {
        self.linhas.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// As linhas que contêm `trecho`.
    pub fn com(&self, trecho: &str) -> Vec<String> {
        self.linhas()
            .into_iter()
            .filter(|linha| linha.contains(trecho))
            .collect()
    }

    /// As linhas dos eventos cujo alvo (o módulo) começa com `prefixo` (`"conversa_rede"`): sem
    /// as das bibliotecas, que também registram (o `hyper_util`, em `trace` e `debug`).
    pub fn do_alvo(&self, prefixo: &str) -> Vec<String> {
        self.linhas()
            .into_iter()
            .filter(|linha| {
                linha
                    .split_once(' ')
                    .is_some_and(|(_, resto)| resto.starts_with(prefixo))
            })
            .collect()
    }
}

struct Camada {
    linhas: Arc<Mutex<Vec<String>>>,
}

impl<S: Subscriber> Layer<S> for Camada {
    fn on_event(&self, evento: &Event<'_>, _contexto: Context<'_, S>) {
        let metadados = evento.metadata();
        let mut texto = Texto(format!("{} {}:", metadados.level(), metadados.target()));
        evento.record(&mut texto);
        self.linhas.lock().unwrap_or_else(PoisonError::into_inner).push(texto.0);
    }
}

struct Texto(String);

impl Visit for Texto {
    fn record_debug(&mut self, campo: &Field, valor: &dyn fmt::Debug) {
        if campo.name() == "message" {
            self.0.push_str(&format!(" {valor:?}"));
        } else {
            self.0.push_str(&format!(" {}={valor:?}", campo.name()));
        }
    }

    fn record_str(&mut self, campo: &Field, valor: &str) {
        if campo.name() == "message" {
            self.0.push(' ');
            self.0.push_str(valor);
        } else {
            self.0.push_str(&format!(" {}={valor}", campo.name()));
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn guarda_a_mensagem_e_os_campos() {
        let (captura, guarda) = RegistroCapturado::instalar();
        tracing::debug!(conversa = 8, texto = "oi", "mensagem {}", "nova");
        drop(guarda);
        tracing::info!("depois do guarda");
        let linhas = captura.linhas();
        assert_eq!(linhas.len(), 1, "{linhas:?}");
        assert!(
            linhas[0].starts_with("DEBUG conversa_testes::registro_capturado::testes:"),
            "{linhas:?}"
        );
        assert!(
            linhas[0].contains("mensagem nova") && linhas[0].contains("conversa=8") && linhas[0].contains("texto=oi"),
            "{linhas:?}"
        );
        assert_eq!(captura.com("conversa=8").len(), 1);
        assert_eq!(captura.do_alvo("conversa_testes").len(), 1);
        assert!(captura.do_alvo("hyper").is_empty());
    }
}
