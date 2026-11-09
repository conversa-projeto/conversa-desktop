use std::sync::Arc;

use conversa_registro::Registro;
use tokio::runtime::Handle;

/// O que o `main` entrega ao núcleo. Cresce a cada etapa (a pasta do banco na 1.11, a sessão na
/// 1.12, o servidor na 1.13).
#[derive(Clone, Default)]
pub struct ConfigDoNucleo {
    /// O registro do app, se ligou (o `Sigilo` dele recebe o token da sessão, 1.12; a tela
    /// "Registro do app" lê os arquivos dele, Etapa 8).
    pub registro: Option<Registro>,
}

/// O núcleo do app (doc 07 §3.8): o runtime do `tokio` e o que roda nele (repositórios, o socket,
/// as chamadas, cada um ligado na etapa dele). Um só, montado no `main` antes do Iron; as telas o
/// recebem pelo `Ui` e cada ViewModel guarda um clone (os clones são o mesmo núcleo).
#[derive(Clone)]
pub struct Nucleo {
    interno: Arc<Interno>,
}

struct Interno {
    rt: Handle,
    config: ConfigDoNucleo,
}

impl Nucleo {
    /// Monta o núcleo sobre o runtime `rt` (o `tokio` *multi-thread* do `main`, doc 07 D7).
    pub fn montar(rt: Handle, config: ConfigDoNucleo) -> Nucleo {
        Nucleo {
            interno: Arc::new(Interno { rt, config }),
        }
    }

    /// O runtime do núcleo: rede, disco e tudo o que espera rodam aqui, nunca na thread da tela.
    pub fn rt(&self) -> &Handle {
        &self.interno.rt
    }

    pub fn registro(&self) -> Option<&Registro> {
        self.interno.config.registro.as_ref()
    }
}

impl std::fmt::Debug for Nucleo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Nucleo")
            .field("registro", &self.registro().is_some())
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn os_clones_sao_o_mesmo_nucleo_e_rodam_no_runtime_dado() {
        let rt = tokio::runtime::Builder::new_current_thread().build().expect("runtime");
        let nucleo = Nucleo::montar(rt.handle().clone(), ConfigDoNucleo::default());
        let clone = nucleo.clone();
        assert!(Arc::ptr_eq(&nucleo.interno, &clone.interno));
        assert!(clone.registro().is_none());
        let tarefa = clone.rt().spawn(async { 2 + 2 });
        assert_eq!(rt.block_on(tarefa).expect("a tarefa termina"), 4);
    }
}
