//! Os papéis dos periféricos de áudio no Windows (TODO 8.20, FC-818; o contorno da IR-128): o
//! microfone e a saída **padrão** (o papel `eConsole`) e os de **comunicação** (`eCommunications`),
//! as etiquetas "Padrão" e "Comunicação" do web. O `aylis-media` só marca a saída padrão.
//!
//! Pelo `IMMDeviceEnumerator::GetDefaultAudioEndpoint`, com o nome amigável do aparelho
//! (`PKEY_Device_FriendlyName`, o mesmo que o `cpal` do `aylis-media` usa como nome): o app junta
//! os dois pelo nome. Só lê; nada abre o microfone. O que não sai (sem aparelho, COM recusado)
//! fica `None`.

use conversa_modelo::perifericos::PapeisDoWindows;

/// Os papéis de agora (nos outros sistemas, nenhum).
pub fn papeis_do_windows() -> PapeisDoWindows {
    #[cfg(windows)]
    {
        windows_impl::papeis()
    }
    #[cfg(not(windows))]
    {
        PapeisDoWindows::default()
    }
}

#[cfg(windows)]
mod windows_impl {
    use conversa_modelo::perifericos::PapeisDoWindows;
    use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
    use windows::Win32::Media::Audio::{
        EDataFlow, ERole, IMMDeviceEnumerator, MMDeviceEnumerator, eCapture, eCommunications, eConsole, eRender,
    };
    use windows::Win32::System::Com::StructuredStorage::{PropVariantClear, PropVariantToStringAlloc};
    use windows::Win32::System::Com::{
        CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, STGM_READ,
    };

    pub(super) fn papeis() -> PapeisDoWindows {
        // SAFETY: inicia o COM nesta thread (a do `spawn_blocking`); o `S_FALSE` (já iniciado) e o
        // `RPC_E_CHANGED_MODE` (outro modelo) também deixam usar. Só desfaz o que iniciou.
        let iniciado = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let papeis = ler();
        if iniciado.is_ok() {
            // SAFETY: par do `CoInitializeEx` que deu certo, na mesma thread.
            unsafe { CoUninitialize() };
        }
        papeis
    }

    fn ler() -> PapeisDoWindows {
        // SAFETY: a classe do enumerador do áudio do Windows, pedida pela interface dela.
        let enumerador: windows::core::Result<IMMDeviceEnumerator> =
            unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) };
        let enumerador = match enumerador {
            Ok(e) => e,
            Err(erro) => {
                tracing::info!(%erro, "os papéis dos periféricos não foram lidos");
                return PapeisDoWindows::default();
            }
        };
        let nome = |sentido: EDataFlow, papel: ERole| nome_do_padrao(&enumerador, sentido, papel);
        PapeisDoWindows {
            microfone_padrao: nome(eCapture, eConsole),
            microfone_comunicacao: nome(eCapture, eCommunications),
            saida_padrao: nome(eRender, eConsole),
            saida_comunicacao: nome(eRender, eCommunications),
        }
    }

    /// O nome amigável do aparelho padrão do `papel` (sem aparelho, `None`).
    fn nome_do_padrao(enumerador: &IMMDeviceEnumerator, sentido: EDataFlow, papel: ERole) -> Option<String> {
        // SAFETY: o enumerador vale; sem aparelho no papel, volta o erro `E_NOTFOUND`.
        let aparelho = unsafe { enumerador.GetDefaultAudioEndpoint(sentido, papel) }.ok()?;
        // SAFETY: o aparelho vale; só leitura.
        let propriedades = unsafe { aparelho.OpenPropertyStore(STGM_READ) }.ok()?;
        // SAFETY: a chave é uma constante do Windows; o valor volta como um PROPVARIANT nosso.
        let mut valor = unsafe { propriedades.GetValue(&PKEY_Device_FriendlyName) }.ok()?;
        // SAFETY: o valor acabou de vir; o texto alocado é nosso e sai pelo `CoTaskMemFree`.
        let texto = unsafe { PropVariantToStringAlloc(&valor) }.ok().and_then(|pwstr| {
            // SAFETY: o `PWSTR` terminado em nulo que o Windows alocou.
            let lido = unsafe { pwstr.to_string() }.ok();
            // SAFETY: alocado pelo `PropVariantToStringAlloc`, com o alocador do COM.
            unsafe { CoTaskMemFree(Some(pwstr.0.cast())) };
            lido
        });
        // SAFETY: o PROPVARIANT é nosso; limpar solta o que ele guarda.
        let _ = unsafe { PropVariantClear(&mut valor) };
        texto.filter(|t| !t.trim().is_empty())
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Só lê: com ou sem aparelho, não cai, e o nome que vier não é vazio.
    #[test]
    fn ler_os_papeis_nao_cai() {
        let papeis = papeis_do_windows();
        for nome in [
            &papeis.microfone_padrao,
            &papeis.microfone_comunicacao,
            &papeis.saida_padrao,
            &papeis.saida_comunicacao,
        ]
        .into_iter()
        .flatten()
        {
            assert!(!nome.trim().is_empty());
        }
    }
}
