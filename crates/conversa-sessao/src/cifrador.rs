//! Cifrar e decifrar a sessão (≈ `Cifrador.kt`). No Windows, a DPAPI no escopo do usuário: a chave é
//! a da conta do Windows, então o arquivo copiado para outra conta ou outro computador não se abre.
//! O `Cifrador` é um *trait* para os testes usarem um falso.

use std::fmt;

/// Cifra e decifra bytes.
pub trait Cifrador: Send + Sync {
    fn cifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra>;
    fn decifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra>;
}

/// A cifra recusou (chave de outra conta, arquivo alterado, sistema sem cofre). O texto diz o código,
/// nunca os dados.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErroCifra(pub String);

impl fmt::Display for ErroCifra {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ErroCifra {}

/// A DPAPI do Windows (`CryptProtectData`/`CryptUnprotectData`), no escopo do usuário, sem janela
/// (`CRYPTPROTECT_UI_FORBIDDEN`) e com uma entropia própria do app: outro programa da mesma conta que
/// chame a DPAPI sem ela não decifra o arquivo (o `ASSOCIADO` do Kotlin).
#[cfg(windows)]
#[derive(Debug, Clone)]
pub struct Dpapi {
    entropia: Vec<u8>,
}

#[cfg(windows)]
impl Dpapi {
    /// A da sessão do Conversa.
    pub fn da_sessao() -> Self {
        Dpapi {
            entropia: b"conversa.sessao".to_vec(),
        }
    }

    /// Com outra entropia (os testes mostram que a errada não decifra).
    pub fn com_entropia(entropia: &[u8]) -> Self {
        Dpapi {
            entropia: entropia.to_vec(),
        }
    }
}

#[cfg(windows)]
mod dpapi {
    use windows::Win32::Foundation::{HLOCAL, LocalFree};
    use windows::Win32::Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
    };
    use windows::core::PCWSTR;

    use super::{Cifrador, Dpapi, ErroCifra};

    /// A fatia como o `CRYPT_INTEGER_BLOB` de entrada. A API só lê a entrada (o `*mut` é da
    /// assinatura dela).
    fn blob(dados: &[u8]) -> Result<CRYPT_INTEGER_BLOB, ErroCifra> {
        let tamanho = u32::try_from(dados.len()).map_err(|_| ErroCifra("dados grandes demais para a DPAPI".into()))?;
        Ok(CRYPT_INTEGER_BLOB {
            cbData: tamanho,
            pbData: dados.as_ptr().cast_mut(),
        })
    }

    /// Copia a saída da DPAPI e a devolve ao sistema (`LocalFree`).
    ///
    /// # Safety
    /// `saida` veio preenchida por `CryptProtectData`/`CryptUnprotectData` com sucesso: `pbData` aponta
    /// para `cbData` bytes alocados com `LocalAlloc` (ou é nulo).
    unsafe fn copiar_e_liberar(saida: CRYPT_INTEGER_BLOB) -> Vec<u8> {
        if saida.pbData.is_null() {
            return Vec::new();
        }
        // SAFETY: pela pré-condição, `pbData` vale para `cbData` bytes.
        let bytes = unsafe { std::slice::from_raw_parts(saida.pbData, saida.cbData as usize) }.to_vec();
        // SAFETY: a memória é da DPAPI, que pede o `LocalFree`; nada mais a usa depois daqui.
        unsafe { LocalFree(Some(HLOCAL(saida.pbData.cast()))) };
        bytes
    }

    fn erro(acao: &str, e: &windows::core::Error) -> ErroCifra {
        ErroCifra(format!("a DPAPI não conseguiu {acao} (0x{:08X})", e.code().0))
    }

    impl Cifrador for Dpapi {
        fn cifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
            let entrada = blob(dados)?;
            let entropia = blob(&self.entropia)?;
            let mut saida = CRYPT_INTEGER_BLOB::default();
            // SAFETY: a entrada e a entropia apontam para fatias vivas durante a chamada; a saída é
            // preenchida pela API e liberada no `copiar_e_liberar`.
            unsafe {
                CryptProtectData(
                    &entrada,
                    PCWSTR::null(),
                    Some(&entropia),
                    None,
                    None,
                    CRYPTPROTECT_UI_FORBIDDEN,
                    &mut saida,
                )
            }
            .map_err(|e| erro("cifrar", &e))?;
            // SAFETY: a chamada deu certo, então a saída é da DPAPI.
            Ok(unsafe { copiar_e_liberar(saida) })
        }

        fn decifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
            let entrada = blob(dados)?;
            let entropia = blob(&self.entropia)?;
            let mut saida = CRYPT_INTEGER_BLOB::default();
            // SAFETY: como no `cifrar`.
            unsafe {
                CryptUnprotectData(
                    &entrada,
                    None,
                    Some(&entropia),
                    None,
                    None,
                    CRYPTPROTECT_UI_FORBIDDEN,
                    &mut saida,
                )
            }
            .map_err(|e| erro("decifrar", &e))?;
            // SAFETY: a chamada deu certo, então a saída é da DPAPI.
            Ok(unsafe { copiar_e_liberar(saida) })
        }
    }
}

#[cfg(all(test, windows))]
mod testes {
    use super::*;

    #[test]
    fn a_dpapi_cifra_e_decifra() {
        let dpapi = Dpapi::da_sessao();
        let cifrado = dpapi.cifrar(b"token-de-teste").expect("cifrar");
        assert!(!cifrado.windows(14).any(|w| w == b"token-de-teste"));
        assert_eq!(dpapi.decifrar(&cifrado).expect("decifrar"), b"token-de-teste");
        assert_eq!(
            dpapi.decifrar(&dpapi.cifrar(b"").expect("vazio")).expect("decifrar"),
            b""
        );
    }

    #[test]
    fn outra_entropia_ou_um_byte_trocado_nao_decifra() {
        let cifrado = Dpapi::da_sessao().cifrar(b"token-de-teste").expect("cifrar");
        let erro = Dpapi::com_entropia(b"outro.app")
            .decifrar(&cifrado)
            .expect_err("outra entropia");
        assert!(
            erro.to_string().starts_with("a DPAPI não conseguiu decifrar (0x"),
            "{erro}"
        );

        let mut alterado = cifrado.clone();
        let meio = alterado.len() / 2;
        alterado[meio] ^= 0x01;
        Dpapi::da_sessao().decifrar(&alterado).expect_err("byte trocado");
        Dpapi::da_sessao().decifrar(b"lixo").expect_err("lixo");
    }
}
