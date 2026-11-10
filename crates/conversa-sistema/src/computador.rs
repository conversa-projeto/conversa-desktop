//! O computador no `PATCH /dispositivo` (TODO 2.3, FC-201, AUT-04; doc 01 §7.3): o nome, o modelo
//! `Desktop`, a versão do sistema (só os números, `10.0.22621`) e a plataforma `Windows`. Quem
//! corta nos limites das colunas é o núcleo ([`DescricaoDoAparelho::nos_limites`]).
//!
//! O nome é o do computador na rede (`GetComputerNameExW` com o nome DNS, que guarda as
//! maiúsculas e minúsculas); a versão vem do `RtlGetVersion`, que não depende do manifesto do
//! executável (o `GetVersionEx` mente sem ele). O que não sair fica vazio, e o campo não vai.

use conversa_modelo::dispositivo::{DescricaoDoAparelho, MODELO_DESKTOP};

/// A descrição deste computador.
pub fn descricao() -> DescricaoDoAparelho {
    DescricaoDoAparelho {
        nome: nome_do_computador(),
        modelo: MODELO_DESKTOP.to_owned(),
        versao_so: versao_do_sistema(),
        plataforma: plataforma().to_owned(),
    }
}

/// O nome do sistema, como o contrato pede (`Windows`; depois, `Linux` e `macOS`).
pub fn plataforma() -> &'static str {
    match std::env::consts::OS {
        "windows" => "Windows",
        "macos" => "macOS",
        "linux" => "Linux",
        outro => outro,
    }
}

#[cfg(windows)]
fn nome_do_computador() -> String {
    use windows::Win32::System::SystemInformation::{ComputerNameDnsHostname, GetComputerNameExW};
    use windows::core::PWSTR;

    let mut tamanho = 0u32;
    // A primeira chamada só diz o tamanho (e "falha" com ERROR_MORE_DATA).
    // SAFETY: sem buffer, a função só escreve o tamanho no `tamanho`, que vive até o fim.
    let _ = unsafe { GetComputerNameExW(ComputerNameDnsHostname, None, &mut tamanho) };
    if tamanho == 0 {
        return nome_pela_variavel();
    }
    let mut buffer = vec![0u16; tamanho as usize];
    // SAFETY: o buffer tem `tamanho` posições, o que a própria função pediu; ela escreve no
    // máximo isso e põe no `tamanho` quantas usou, sem o zero do fim.
    let lido = unsafe { GetComputerNameExW(ComputerNameDnsHostname, Some(PWSTR(buffer.as_mut_ptr())), &mut tamanho) };
    match lido {
        Ok(()) => {
            let usados = (tamanho as usize).min(buffer.len());
            let nome = String::from_utf16_lossy(&buffer[..usados]);
            if nome.trim().is_empty() {
                nome_pela_variavel()
            } else {
                nome
            }
        }
        Err(erro) => {
            tracing::warn!(%erro, "o nome do computador não saiu da API: vai o da variável");
            nome_pela_variavel()
        }
    }
}

#[cfg(not(windows))]
fn nome_do_computador() -> String {
    nome_pela_variavel()
}

/// O nome pela variável de ambiente (`COMPUTERNAME` no Windows, `HOSTNAME` nos outros).
fn nome_pela_variavel() -> String {
    ["COMPUTERNAME", "HOSTNAME"]
        .iter()
        .find_map(|v| std::env::var(v).ok().filter(|n| !n.trim().is_empty()))
        .unwrap_or_default()
}

#[cfg(windows)]
fn versao_do_sistema() -> String {
    use windows::Wdk::System::SystemServices::RtlGetVersion;
    use windows::Win32::System::SystemInformation::OSVERSIONINFOW;

    let mut info = OSVERSIONINFOW {
        dwOSVersionInfoSize: std::mem::size_of::<OSVERSIONINFOW>() as u32,
        ..OSVERSIONINFOW::default()
    };
    // SAFETY: `info` é um OSVERSIONINFOW com o tamanho preenchido, como a função pede, e vive até
    // o fim da chamada.
    let status = unsafe { RtlGetVersion(&mut info) };
    if status.is_ok() {
        format!("{}.{}.{}", info.dwMajorVersion, info.dwMinorVersion, info.dwBuildNumber)
    } else {
        tracing::warn!(status = status.0, "a versão do Windows não saiu");
        String::new()
    }
}

#[cfg(not(windows))]
fn versao_do_sistema() -> String {
    String::new()
}

#[cfg(test)]
mod testes {
    use conversa_modelo::dispositivo::{LIMITE_PLATAFORMA, LIMITE_VERSAO_SO};

    use super::*;

    #[test]
    fn descreve_este_computador() {
        let descricao = descricao();
        assert!(!descricao.nome.trim().is_empty(), "o nome do computador");
        assert_eq!(descricao.modelo, "Desktop");
        assert!(descricao.plataforma.chars().count() <= LIMITE_PLATAFORMA);
        if cfg!(windows) {
            assert_eq!(descricao.plataforma, "Windows");
            // Só os números, e cabendo na coluna sem corte: `10.0.22621`.
            let partes: Vec<&str> = descricao.versao_so.split('.').collect();
            assert_eq!(partes.len(), 3, "{}", descricao.versao_so);
            assert!(
                partes
                    .iter()
                    .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
            );
            assert!(descricao.versao_so.chars().count() <= LIMITE_VERSAO_SO);
            assert!(
                descricao.versao_so.starts_with("10.0."),
                "Windows 10 e 11: {}",
                descricao.versao_so
            );
        }
    }
}
