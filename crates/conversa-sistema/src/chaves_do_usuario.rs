//! As chaves do registro do Windows **do usuário** (`HKEY_CURRENT_USER`), atrás do *trait*
//! [`ChavesDoUsuario`]: o iniciar com o Windows (`…\CurrentVersion\Run`, TODO 5.7; o contorno da
//! IR-21) e o protocolo `conversa://` (`Software\Classes\conversa`, TODO 5.8; o contorno da IR-17)
//! leem e gravam por aqui.
//!
//! Só o app usa as [`do_sistema`] (as de verdade): os testes usam um falso, e **nenhum teste
//! escreve no registro** de quem roda. Só textos (`REG_SZ`), só no `HKEY_CURRENT_USER` (nada pede
//! administrador), e o caminho de cada chave é relativo a ele (`Software\…`). O nome vazio é o valor
//! "(Padrão)" da chave.

use std::fmt;

/// O que o app lê e grava no registro do usuário.
pub trait ChavesDoUsuario: Send + Sync {
    /// O texto do valor `nome` da `chave` (`None`: a chave ou o valor não existe).
    fn ler(&self, chave: &str, nome: &str) -> Result<Option<String>, ErroDasChaves>;

    /// Grava o texto `valor` em `nome`, criando a `chave` se ela não existe.
    fn gravar(&self, chave: &str, nome: &str, valor: &str) -> Result<(), ErroDasChaves>;

    /// Apaga o valor `nome` da `chave` (o que já não existe não é erro).
    fn apagar_valor(&self, chave: &str, nome: &str) -> Result<(), ErroDasChaves>;
}

/// O Windows recusou (o que se fazia e o código do erro).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErroDasChaves {
    pub acao: &'static str,
    pub codigo: i32,
}

impl fmt::Display for ErroDasChaves {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "o registro do Windows recusou {} (0x{:08X})", self.acao, self.codigo)
    }
}

impl std::error::Error for ErroDasChaves {}

/// As chaves de verdade deste computador (no Windows; nos outros sistemas, `None`: o iniciar com o
/// sistema e o protocolo de lá são outros, D4).
pub fn do_sistema() -> Option<std::sync::Arc<dyn ChavesDoUsuario>> {
    #[cfg(windows)]
    {
        Some(std::sync::Arc::new(windows_impl::ChavesDoWindows))
    }
    #[cfg(not(windows))]
    {
        None
    }
}

#[cfg(windows)]
mod windows_impl {
    use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, WIN32_ERROR};
    use windows::Win32::System::Registry::{
        HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
    };
    use windows::core::HSTRING;

    use super::{ChavesDoUsuario, ErroDasChaves};

    /// O maior texto lido (em `u16`): os valores do app são caminhos com argumentos.
    const MAXIMO_LIDO: u32 = 32 * 1024;

    fn erro(acao: &'static str, codigo: WIN32_ERROR) -> ErroDasChaves {
        ErroDasChaves {
            acao,
            codigo: codigo.to_hresult().0,
        }
    }

    /// As chaves do `HKEY_CURRENT_USER`.
    pub(super) struct ChavesDoWindows;

    impl ChavesDoUsuario for ChavesDoWindows {
        fn ler(&self, chave: &str, nome: &str) -> Result<Option<String>, ErroDasChaves> {
            let (chave, nome) = (HSTRING::from(chave), HSTRING::from(nome));
            let mut bytes = 0u32;
            // SAFETY: os nomes valem até o fim da chamada; sem destino, só o tamanho volta.
            let tamanho = unsafe {
                RegGetValueW(
                    HKEY_CURRENT_USER,
                    &chave,
                    &nome,
                    RRF_RT_REG_SZ,
                    None,
                    None,
                    Some(&mut bytes),
                )
            };
            if tamanho == ERROR_FILE_NOT_FOUND {
                return Ok(None);
            }
            if tamanho != ERROR_SUCCESS {
                return Err(erro("ler um valor", tamanho));
            }
            if bytes / 2 > MAXIMO_LIDO {
                return Err(erro("ler um valor grande demais", WIN32_ERROR(234)));
            }
            let mut texto = vec![0u16; (bytes as usize).div_ceil(2).max(1)];
            let mut bytes = (texto.len() * 2) as u32;
            // SAFETY: o destino tem `bytes` bytes, e o Windows não passa dele.
            let lido = unsafe {
                RegGetValueW(
                    HKEY_CURRENT_USER,
                    &chave,
                    &nome,
                    RRF_RT_REG_SZ,
                    None,
                    Some(texto.as_mut_ptr().cast()),
                    Some(&mut bytes),
                )
            };
            if lido == ERROR_FILE_NOT_FOUND {
                return Ok(None);
            }
            if lido != ERROR_SUCCESS {
                return Err(erro("ler um valor", lido));
            }
            texto.truncate(bytes as usize / 2);
            while texto.last() == Some(&0) {
                texto.pop();
            }
            Ok(Some(String::from_utf16_lossy(&texto)))
        }

        fn gravar(&self, chave: &str, nome: &str, valor: &str) -> Result<(), ErroDasChaves> {
            let (chave, nome) = (HSTRING::from(chave), HSTRING::from(nome));
            let dados: Vec<u16> = valor.encode_utf16().chain(std::iter::once(0)).collect();
            // SAFETY: os dados valem até o fim da chamada, com o tamanho em bytes (o nulo do fim
            // junto, como o `REG_SZ` pede).
            let gravado = unsafe {
                RegSetKeyValueW(
                    HKEY_CURRENT_USER,
                    &chave,
                    &nome,
                    REG_SZ.0,
                    Some(dados.as_ptr().cast()),
                    (dados.len() * 2) as u32,
                )
            };
            if gravado == ERROR_SUCCESS {
                Ok(())
            } else {
                Err(erro("gravar um valor", gravado))
            }
        }

        fn apagar_valor(&self, chave: &str, nome: &str) -> Result<(), ErroDasChaves> {
            let (chave, nome) = (HSTRING::from(chave), HSTRING::from(nome));
            // SAFETY: os nomes valem até o fim da chamada.
            let apagado = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, &chave, &nome) };
            if apagado == ERROR_SUCCESS || apagado == ERROR_FILE_NOT_FOUND {
                Ok(())
            } else {
                Err(erro("apagar um valor", apagado))
            }
        }
    }

    #[cfg(test)]
    mod testes {
        use super::*;

        /// Só lê (nenhum teste escreve no registro): o valor que não existe volta `None`.
        #[test]
        fn ler_o_que_nao_existe_e_nada() {
            let chaves = ChavesDoWindows;
            assert_eq!(
                chaves.ler(
                    "Software\\Microsoft\\Windows\\CurrentVersion\\Run",
                    "Conversa.Teste.Que.Nao.Existe.7f3a"
                ),
                Ok(None)
            );
            assert_eq!(
                chaves.ler("Software\\Conversa.Teste.Chave.Que.Nao.Existe.7f3a", ""),
                Ok(None)
            );
        }
    }
}

/// O falso dos testes deste crate: as chaves num mapa, sem o registro.
#[cfg(test)]
pub(crate) mod falso {
    use std::collections::BTreeMap;
    use std::sync::{Mutex, MutexGuard, PoisonError};

    use super::{ChavesDoUsuario, ErroDasChaves};

    /// (chave sem caixa, nome sem caixa) → valor: o registro não diferencia maiúsculas.
    #[derive(Debug, Default)]
    pub struct ChavesNaMemoria {
        valores: Mutex<BTreeMap<(String, String), String>>,
        pub recusar: Mutex<bool>,
    }

    impl ChavesNaMemoria {
        fn travar(&self) -> MutexGuard<'_, BTreeMap<(String, String), String>> {
            self.valores.lock().unwrap_or_else(PoisonError::into_inner)
        }

        fn chave(chave: &str, nome: &str) -> (String, String) {
            (chave.to_lowercase(), nome.to_lowercase())
        }

        /// Todos os valores, na ordem.
        pub fn todos(&self) -> Vec<(String, String, String)> {
            self.travar()
                .iter()
                .map(|((c, n), v)| (c.clone(), n.clone(), v.clone()))
                .collect()
        }

        fn recusando(&self) -> bool {
            *self.recusar.lock().unwrap_or_else(PoisonError::into_inner)
        }
    }

    impl ChavesDoUsuario for ChavesNaMemoria {
        fn ler(&self, chave: &str, nome: &str) -> Result<Option<String>, ErroDasChaves> {
            Ok(self.travar().get(&Self::chave(chave, nome)).cloned())
        }

        fn gravar(&self, chave: &str, nome: &str, valor: &str) -> Result<(), ErroDasChaves> {
            if self.recusando() {
                return Err(ErroDasChaves {
                    acao: "gravar um valor",
                    codigo: 5,
                });
            }
            self.travar().insert(Self::chave(chave, nome), valor.to_string());
            Ok(())
        }

        fn apagar_valor(&self, chave: &str, nome: &str) -> Result<(), ErroDasChaves> {
            if self.recusando() {
                return Err(ErroDasChaves {
                    acao: "apagar um valor",
                    codigo: 5,
                });
            }
            self.travar().remove(&Self::chave(chave, nome));
            Ok(())
        }
    }
}
