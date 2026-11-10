//! A *query* das requisições, codificada pelo próprio cliente.

/// Codifica um nome ou um valor da *query*: o que não for letra ASCII, dígito ou `-._~` vira
/// `%XX` de cada byte do UTF-8. O espaço vira `%20`, e não `+`, que nem todo servidor lê como
/// espaço.
pub(crate) fn codificar(texto: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut saida = String::with_capacity(texto.len());
    for byte in texto.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            saida.push(char::from(byte));
        } else {
            saida.push('%');
            saida.push(char::from(HEX[usize::from(byte >> 4)]));
            saida.push(char::from(HEX[usize::from(byte & 0x0f)]));
        }
    }
    saida
}

/// A *query* inteira, na ordem dos pares.
pub(crate) fn montar(pares: &[(String, String)]) -> String {
    pares
        .iter()
        .map(|(nome, valor)| format!("{}={}", codificar(nome), codificar(valor)))
        .collect::<Vec<_>>()
        .join("&")
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn codifica_acentos_emoji_e_os_separadores() {
        assert_eq!(codificar("abc-._~09"), "abc-._~09");
        assert_eq!(codificar("reunião amanhã"), "reuni%C3%A3o%20amanh%C3%A3");
        assert_eq!(codificar("😀"), "%F0%9F%98%80");
        assert_eq!(codificar("a&b=c+d%e/f?g#h"), "a%26b%3Dc%2Bd%25e%2Ff%3Fg%23h");
        assert_eq!(codificar("1,2,3"), "1%2C2%2C3");
    }

    #[test]
    fn monta_os_pares_na_ordem() {
        let pares = [
            ("conversa".to_string(), "42".to_string()),
            ("texto".to_string(), "olá mundo".to_string()),
        ];
        assert_eq!(montar(&pares), "conversa=42&texto=ol%C3%A1%20mundo");
        assert_eq!(montar(&[]), "");
    }
}
