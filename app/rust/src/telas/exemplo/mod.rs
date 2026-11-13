//! O ViewModel da tela de exemplo (`frmExemplo`, TODO 1.5): as últimas linhas do registro do app.
//! É o desenho de toda tela em pequeno: o estado num `Estado` do núcleo, a carga no `tokio` (o
//! disco numa thread de bloqueio) e o handler, que só pede.
//!
//! O que mexe nos componentes do form está no [`ligacao`].

pub mod ligacao;

use std::sync::Arc;

use conversa_dados::{Estado, Nucleo};
use conversa_registro::resumo_do_erro;
use tokio::sync::watch;

use super::EstadoDaTela;

/// Quantas linhas do fim do registro a tela mostra.
pub const LINHAS_DO_EXEMPLO: usize = 200;

pub type EstadoDoExemplo = EstadoDaTela<Vec<String>>;

pub struct ExemploViewModel {
    nucleo: Nucleo,
    estado: Arc<Estado<EstadoDoExemplo>>,
}

impl ExemploViewModel {
    pub fn new(nucleo: Nucleo) -> Self {
        Self {
            nucleo,
            estado: Arc::new(Estado::default()),
        }
    }

    pub fn estado(&self) -> watch::Receiver<EstadoDoExemplo> {
        self.estado.assinar()
    }

    /// Lê de novo as últimas linhas. Volta na hora: a leitura roda no `tokio`, e o resultado chega
    /// pelo estado.
    pub fn recarregar(&self) {
        self.estado
            .alterar(|atual| *atual = std::mem::take(atual).recarregando());
        let estado = Arc::clone(&self.estado);
        let registro = self.nucleo.registro().cloned();
        self.nucleo.rt().spawn(async move {
            let Some(registro) = registro else {
                estado.definir(EstadoDaTela::Erro(aylis::tr("O registro do app não está ligado.")));
                return;
            };
            let leitura =
                tokio::task::spawn_blocking(move || registro.arquivos().ultimas_linhas(LINHAS_DO_EXEMPLO)).await;
            let novo = match leitura {
                Ok(linhas) => EstadoDaTela::da_lista(linhas),
                Err(erro) => {
                    tracing::error!(erro = %resumo_do_erro(&erro), "não deu para ler o registro do app");
                    EstadoDaTela::Erro(aylis::tr("Não foi possível ler o registro do app."))
                }
            };
            estado.definir(novo);
        });
    }
}
