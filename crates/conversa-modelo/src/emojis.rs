//! O seletor de emojis como o do web (TODO 7.28, FC-418, ENV-03, ENV-17; W
//! `composables/useEmojis.ts`, `components/EmojiPicker.vue`; K `core/model` `Emojis.kt`): os
//! "Recentes" e o que o seletor não pode oferecer.
//!
//! - **Recentes:** até [`MAXIMO_EMOJIS_RECENTES`], o último usado primeiro, sem repetir; sem nada
//!   usado ainda, começam pelos [`EMOJIS_POPULARES`] (a lista do web). Guardados no `sync_estado`
//!   na chave [`CHAVE_DOS_RECENTES`] (o web guarda no navegador, em `conversa.emojisRecentes`),
//!   como texto com os emojis separados por espaço: o formato do `recent` do `EmojiPicker` do
//!   Aylis.
//! - **Sem bandeiras:** o catálogo do web não tem o grupo das bandeiras (o Windows não as desenha:
//!   viram duas letras); o do Aylis tem (IR-13). Até a IR-13, a bandeira escolhida no seletor não é
//!   usada ([`e_bandeira`]).
//! - **Sem tom de pele e sem o FE0F que sobra:** a lista do Aylis já é a do web nisso (conferido na
//!   7.28); a reação não se divide da do web.

/// Quantos ficam em "Recentes" (W `MAXIMO_RECENTES`).
pub const MAXIMO_EMOJIS_RECENTES: usize = 32;

/// Sem nada usado ainda, os recentes começam por estes (W `POPULARES`, na ordem).
pub const EMOJIS_POPULARES: [&str; 16] = [
    "😂", "❤️", "😍", "🤣", "😊", "🙏", "😭", "😘", "👍", "😅", "🔥", "🥰", "😎", "💕", "🎉", "✨",
];

/// A chave dos recentes no `sync_estado` (o banco da conta: o "Sair da conta" apaga junto).
pub const CHAVE_DOS_RECENTES: &str = "emojis_recentes";

/// Os recentes guardados em `texto` (separados por espaço), sem repetir e até
/// [`MAXIMO_EMOJIS_RECENTES`]. Vazio, ou sem nenhum, os [`EMOJIS_POPULARES`].
pub fn recentes_do_texto(texto: Option<&str>) -> Vec<String> {
    let mut recentes: Vec<String> = Vec::new();
    for emoji in texto.unwrap_or_default().split_whitespace() {
        if recentes.len() == MAXIMO_EMOJIS_RECENTES {
            break;
        }
        if !recentes.iter().any(|r| r == emoji) {
            recentes.push(emoji.to_owned());
        }
    }
    if recentes.is_empty() {
        return EMOJIS_POPULARES.iter().map(|&e| e.to_owned()).collect();
    }
    recentes
}

/// O texto que guarda os `recentes` (e que o `recent` do `EmojiPicker` recebe).
pub fn texto_dos_recentes(recentes: &[String]) -> String {
    recentes.join(" ")
}

/// Usou `emoji`: vai para o começo dos recentes, sem repetir, até [`MAXIMO_EMOJIS_RECENTES`] (W
/// `registrarUso`; K `usarEmojiRecente`). O vazio e a bandeira não entram.
pub fn usar_emoji_recente(recentes: &[String], emoji: &str) -> Vec<String> {
    let emoji = emoji.trim();
    if emoji.is_empty() || e_bandeira(emoji) {
        return recentes.to_vec();
    }
    std::iter::once(emoji.to_owned())
        .chain(recentes.iter().filter(|r| r.as_str() != emoji).cloned())
        .take(MAXIMO_EMOJIS_RECENTES)
        .collect()
}

/// O emoji é uma bandeira (o grupo que o catálogo do web não tem): a de país (dois indicadores
/// regionais), a de região (🏴 com as etiquetas) e as outras do grupo (🏁 🚩 🎌 🏴 🏳️, com o arco-íris,
/// a trans e a pirata).
pub fn e_bandeira(emoji: &str) -> bool {
    let mut letras = emoji.chars();
    match letras.next() {
        Some('\u{1F1E6}'..='\u{1F1FF}') => true,
        Some('\u{1F3C1}' | '\u{1F6A9}' | '\u{1F38C}' | '\u{1F3F4}' | '\u{1F3F3}') => true,
        _ => false,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn lista(emojis: &[&str]) -> Vec<String> {
        emojis.iter().map(|&e| e.to_owned()).collect()
    }

    #[test]
    fn sem_nada_usado_os_recentes_sao_os_populares_do_web() {
        assert_eq!(recentes_do_texto(None), lista(&EMOJIS_POPULARES));
        assert_eq!(recentes_do_texto(Some("")), lista(&EMOJIS_POPULARES));
        assert_eq!(recentes_do_texto(Some("   ")), lista(&EMOJIS_POPULARES));
        assert_eq!(EMOJIS_POPULARES.len(), 16);
    }

    #[test]
    fn os_guardados_voltam_na_ordem_sem_repetir_e_ate_32() {
        assert_eq!(recentes_do_texto(Some("👍 😂 👍  🎉")), lista(&["👍", "😂", "🎉"]));
        let muitos: Vec<String> = (0..40)
            .map(|i| char::from_u32(0x1F600 + i).unwrap_or('?').to_string())
            .collect();
        let lidos = recentes_do_texto(Some(&muitos.join(" ")));
        assert_eq!(lidos.len(), MAXIMO_EMOJIS_RECENTES);
        assert_eq!(lidos[..], muitos[..MAXIMO_EMOJIS_RECENTES]);
    }

    #[test]
    fn o_texto_dos_recentes_volta_igual() {
        let recentes = lista(&["❤️", "👍", "🙂"]);
        assert_eq!(texto_dos_recentes(&recentes), "❤️ 👍 🙂");
        assert_eq!(recentes_do_texto(Some(&texto_dos_recentes(&recentes))), recentes);
    }

    #[test]
    fn usar_um_emoji_o_poe_no_comeco_sem_repetir() {
        let recentes = lista(&["😂", "👍", "🎉"]);
        assert_eq!(usar_emoji_recente(&recentes, "👍"), lista(&["👍", "😂", "🎉"]));
        assert_eq!(usar_emoji_recente(&recentes, "🙂"), lista(&["🙂", "😂", "👍", "🎉"]));
        assert_eq!(usar_emoji_recente(&recentes, "😂"), recentes, "o primeiro fica");
    }

    #[test]
    fn os_recentes_param_em_32_e_o_mais_antigo_sai() {
        let cheios: Vec<String> = (0..32)
            .map(|i| char::from_u32(0x1F600 + i).unwrap_or('?').to_string())
            .collect();
        let depois = usar_emoji_recente(&cheios, "🦜");
        assert_eq!(depois.len(), MAXIMO_EMOJIS_RECENTES);
        assert_eq!(depois[0], "🦜");
        assert_eq!(depois[31], cheios[30], "o 32º antigo saiu");
        assert!(!depois.contains(&cheios[31]));
    }

    #[test]
    fn a_bandeira_e_o_vazio_nao_entram_nos_recentes() {
        let recentes = lista(&["😂"]);
        for nao in [
            "🇧🇷",
            "🏁",
            "🚩",
            "🎌",
            "🏴",
            "🏳️",
            "🏳️‍🌈",
            "🏴‍☠️",
            "🏴\u{E0067}\u{E0062}\u{E0065}\u{E006E}\u{E0067}\u{E007F}",
            "",
            " ",
        ] {
            assert_eq!(usar_emoji_recente(&recentes, nao), recentes, "{nao:?}");
        }
    }

    #[test]
    fn so_as_bandeiras_contam_como_bandeira() {
        // A branca sem o FE0F também é bandeira.
        for sim in ["🇧🇷", "🇺🇸", "🏁", "🚩", "🎌", "🏴", "🏳️", "🏳", "🏳️‍⚧️", "🏴‍☠️"]
        {
            assert!(e_bandeira(sim), "{sim}");
        }
        // O ⛳ e o 🎏 têm bandeira no desenho, mas são de outros grupos.
        for nao in ["😀", "❤️", "👍", "🏠", "⛳", "🎏", "🔴", "A", ""] {
            assert!(!e_bandeira(nao), "{nao}");
        }
    }
}
