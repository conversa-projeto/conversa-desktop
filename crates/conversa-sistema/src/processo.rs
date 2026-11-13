//! O processo no Windows (TODO 1.17, FC-115): o AppUserModelID (o contorno da IR-23), o nome que
//! o toast e a barra de tarefas mostram e o que agrupa as janelas do app. Trazer a janela para a
//! frente é do Aylis (`WindowCommand::Show`).

/// O que deu errado ao marcar o AppUserModelID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroDoAumid {
    /// De 1 a 128 caracteres, sem espaço (as regras do Windows).
    Invalido,
    /// O Windows recusou (o código do erro).
    Sistema(i32),
}

impl std::fmt::Display for ErroDoAumid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalido => f.write_str("AppUserModelID inválido"),
            Self::Sistema(codigo) => write!(f, "o Windows recusou o AppUserModelID (0x{codigo:08X})"),
        }
    }
}

impl std::error::Error for ErroDoAumid {}

fn validar_aumid(aumid: &str) -> Result<(), ErroDoAumid> {
    let tamanho = aumid.chars().count();
    if (1..=128).contains(&tamanho) && !aumid.chars().any(|c| c.is_whitespace() || c == '\0') {
        Ok(())
    } else {
        Err(ErroDoAumid::Invalido)
    }
}

#[cfg(windows)]
mod windows_impl {
    use std::ffi::c_void;

    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{GetCurrentProcessExplicitAppUserModelID, SetCurrentProcessExplicitAppUserModelID};
    use windows::core::HSTRING;

    use super::{ErroDoAumid, validar_aumid};

    /// Marca o AppUserModelID do processo. Vem antes de qualquer janela (o Windows lê ao criar o
    /// botão na barra de tarefas).
    pub fn marcar_aumid(aumid: &str) -> Result<(), ErroDoAumid> {
        validar_aumid(aumid)?;
        // SAFETY: o texto vale até o fim da chamada.
        unsafe { SetCurrentProcessExplicitAppUserModelID(&HSTRING::from(aumid)) }
            .map_err(|e| ErroDoAumid::Sistema(e.code().0))
    }

    /// O AppUserModelID marcado no processo (`None` se nenhum).
    pub fn aumid_do_processo() -> Option<String> {
        // SAFETY: o texto devolvido é do COM, liberado com o `CoTaskMemFree` depois da cópia.
        unsafe {
            let texto = GetCurrentProcessExplicitAppUserModelID().ok()?;
            let copia = texto.to_string().ok();
            CoTaskMemFree(Some(texto.0.cast_const().cast::<c_void>()));
            copia
        }
    }
}

#[cfg(windows)]
pub use windows_impl::{aumid_do_processo, marcar_aumid};

/// Fora do Windows, nada a marcar (D4).
#[cfg(not(windows))]
pub fn marcar_aumid(aumid: &str) -> Result<(), ErroDoAumid> {
    validar_aumid(aumid)
}

#[cfg(not(windows))]
pub fn aumid_do_processo() -> Option<String> {
    None
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_aumid_segue_as_regras_do_windows() {
        assert_eq!(validar_aumid("Conversa.Desktop"), Ok(()));
        assert_eq!(validar_aumid(""), Err(ErroDoAumid::Invalido));
        assert_eq!(validar_aumid("Conversa Desktop"), Err(ErroDoAumid::Invalido));
        assert_eq!(validar_aumid(&"x".repeat(129)), Err(ErroDoAumid::Invalido));
    }
}
