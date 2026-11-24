//! "Reduzir animações" do sistema (TODO 7.13; o `prefers-reduced-motion` do web, o "Remover
//! animações" do Android no Kotlin): no Windows, o "Efeitos de animação" de Configurações ›
//! Acessibilidade › Efeitos visuais, lido pelo `SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION)`.
//! O contorno da IR-104 até o Aylis dizer isso (um serviço da plataforma).
//!
//! Lido a cada pergunta (a chamada é barata): a troca nas Configurações vale para a próxima
//! figurinha desenhada, sem aviso (o web também lê uma vez só, na montagem).

/// `true` quando o sistema pede menos animação. Fora do Windows, ou se a leitura falhar, `false`
/// (as figurinhas animam, como sem a preferência).
pub fn animacoes_reduzidas() -> bool {
    !efeitos_de_animacao_ligados().unwrap_or(true)
}

/// O "Efeitos de animação" do Windows: `Some(true)` ligado, `Some(false)` desligado, `None` sem
/// como ler.
#[cfg(windows)]
fn efeitos_de_animacao_ligados() -> Option<bool> {
    use windows::Win32::UI::WindowsAndMessaging::{
        SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
    };
    use windows::core::BOOL;

    let mut ligado = BOOL(1);
    // SAFETY: o `SPI_GETCLIENTAREAANIMATION` escreve um `BOOL` no `pvparam`, que aponta para
    // `ligado`, vivo durante a chamada; o `uiparam` é 0 e nada é gravado no perfil.
    let lido = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some((&raw mut ligado).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    match lido {
        Ok(()) => Some(ligado.as_bool()),
        Err(erro) => {
            tracing::warn!(%erro, "o \"Efeitos de animação\" do Windows não foi lido");
            None
        }
    }
}

#[cfg(not(windows))]
fn efeitos_de_animacao_ligados() -> Option<bool> {
    None
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_leitura_do_sistema_nao_falha_e_e_coerente() {
        // A máquina do teste pode ter qualquer uma das duas; o que importa é a leitura funcionar
        // (no Windows) e a resposta ser o contrário dela.
        let ligado = efeitos_de_animacao_ligados();
        #[cfg(windows)]
        assert!(ligado.is_some(), "o SystemParametersInfoW deveria responder");
        assert_eq!(animacoes_reduzidas(), !ligado.unwrap_or(true));
    }
}
