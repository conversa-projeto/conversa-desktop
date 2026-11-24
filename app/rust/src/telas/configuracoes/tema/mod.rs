//! O tema do app na aba Aparência › Tema (TODO 8.13, FC-805, CFG-02, DSK-13; ≈ K `core/model`
//! `Aparencia.kt` e o `EscolherTema` do `ConfiguracoesTela.kt`; W `composables/useTheme.ts`):
//! "Claro", "Escuro" ou "Seguir o Windows", em todas as janelas do app (a principal, os
//! visualizadores, a chamada recebida), guardado neste computador (o
//! `conversa_dados::AparenciaRepositorio`). Quem aplica e escuta o Windows é o [`ligacao`].
//!
//! **O escuro** é o claro do projeto com as cores escuras: os estilos (`themes/conversa-claro.json`)
//! só usam os nomes da paleta, e a paleta do projeto já tem o valor escuro de cada cor (o
//! `docs/design/cores.md` §7.2 e §7.8). O `themes/conversa-escuro.json` diz só o que muda: o nome,
//! o tema base do Aylis (o "Windows 11 Dark", para as cores que a paleta não cobre) e o "escuro".
//! O Aylis não deixa um tema do projeto partir de outro do projeto (o `base` só aceita os da
//! biblioteca; IR-82): o app monta o escuro com o [`montar_o_escuro`].
//!
//! **Os toasts** são os do Windows (5.3): seguem o tema do Windows, e não o do app.

pub mod ligacao;

use std::collections::HashSet;

use aylis::core::Theme;
use aylis::core::palette::Palette;
use conversa_modelo::aparencia::PreferenciaTema;

/// O arquivo do tema escuro, no pacote do projeto.
pub const ARQUIVO_DO_ESCURO: &str = "themes/conversa-escuro.json";

/// A posição do tema no seletor da aba ("Claro;Escuro;Seguir o Windows", a ordem do
/// [`PreferenciaTema::TODAS`]).
pub fn indice_do_tema(tema: PreferenciaTema) -> i64 {
    PreferenciaTema::TODAS
        .iter()
        .position(|t| *t == tema)
        .and_then(|i| i64::try_from(i).ok())
        .unwrap_or_default()
}

/// O tema da posição do seletor (`None`: fora dele).
pub fn tema_do_indice(indice: i64) -> Option<PreferenciaTema> {
    usize::try_from(indice)
        .ok()
        .and_then(|i| PreferenciaTema::TODAS.get(i).copied())
}

/// O tema escuro do app: o `claro` já montado pelo Aylis (os estilos, as fontes do projeto, as
/// medidas, as sombras e a mistura por classe) com o nome, a família, a forma, o "escuro" e as
/// cores do `cabecalho` (o `conversa-escuro.json` lido, com as do tema base escuro). A paleta do
/// projeto entra depois, no `Ui::set_theme`, com os valores escuros.
pub fn montar_o_escuro(claro: &Theme, cabecalho: &Theme) -> Theme {
    let mut escuro = claro.clone();
    escuro.name.clone_from(&cabecalho.name);
    escuro.family.clone_from(&cabecalho.family);
    escuro.look = cabecalho.look;
    escuro.dark = true;
    escuro.colors.clone_from(&cabecalho.colors);
    escuro
}

/// A paleta do projeto com as cores por cima (TODO 8.22, os temas prontos; 9.12, as cores da
/// pessoa): cada `(token, cor)` do `claro` troca o valor claro do token, e cada um do `escuro`, o
/// escuro. Os tokens são os do `docs/design/cores.md` (§7.8); um que a paleta não tem fica de fora
/// (nenhuma cor nova). Sem nada por cima, a paleta do projeto como é.
pub fn paleta_com_as_cores<'a>(
    projeto: &Palette,
    claro: impl IntoIterator<Item = (&'a str, &'a str)>,
    escuro: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> Palette {
    let mut paleta = projeto.clone();
    let por_modo: [(bool, Vec<(&str, &str)>); 2] = [
        (false, claro.into_iter().collect()),
        (true, escuro.into_iter().collect()),
    ];
    for (no_escuro, cores) in por_modo {
        for (token, valor) in cores {
            if let Some((_, cor)) = paleta.iter_mut().find(|(nome, _)| nome.as_str() == token) {
                if no_escuro {
                    cor.dark = valor.to_owned();
                } else {
                    cor.light = valor.to_owned();
                }
            }
        }
    }
    na_ordem_de_aplicar(paleta)
}

/// O nome da paleta que uma cor escrita cita (`primaria`, `erro/10` → `erro`); `None`: um hex.
fn nome_citado(valor: &str) -> Option<&str> {
    let valor = valor.trim();
    let nome = valor.rsplit_once('/').map_or(valor, |(nome, _)| nome.trim());
    (!nome.is_empty() && !nome.starts_with('#')).then_some(nome)
}

/// A paleta na ordem em que o Aylis a aplica sem errar sobre um tema que já tem a paleta de antes
/// (o `Ui::set_palette` aplica no tema em uso, no lugar): quem cita outro nome da paleta
/// (`"primary": "primaria"`, `"danger_soft": "erro/10"`) vem depois dele, senão pegaria o valor de
/// antes. A ordem do projeto fica no resto; uma citação em roda fica no fim, como estava.
pub fn na_ordem_de_aplicar(paleta: Palette) -> Palette {
    let nomes: HashSet<String> = paleta.iter().map(|(nome, _)| nome.clone()).collect();
    let mut feitos: HashSet<String> = HashSet::new();
    let mut saida: Palette = Vec::with_capacity(paleta.len());
    let mut pendentes = paleta;
    while !pendentes.is_empty() {
        let antes = pendentes.len();
        let mut resto = Vec::new();
        for (nome, cor) in pendentes {
            let pronto = [cor.light.as_str(), cor.dark.as_str()]
                .into_iter()
                .filter_map(nome_citado)
                .all(|citado| citado == nome || !nomes.contains(citado) || feitos.contains(citado));
            if pronto {
                feitos.insert(nome.clone());
                saida.push((nome, cor));
            } else {
                resto.push((nome, cor));
            }
        }
        if resto.len() == antes {
            saida.extend(resto);
            break;
        }
        pendentes = resto;
    }
    saida
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_seletor_tem_a_ordem_da_tela_e_recusa_o_que_esta_fora() {
        assert_eq!(indice_do_tema(PreferenciaTema::Claro), 0);
        assert_eq!(indice_do_tema(PreferenciaTema::Escuro), 1);
        assert_eq!(indice_do_tema(PreferenciaTema::Sistema), 2);
        for tema in PreferenciaTema::TODAS {
            assert_eq!(tema_do_indice(indice_do_tema(tema)), Some(tema));
        }
        assert_eq!(tema_do_indice(-1), None);
        assert_eq!(tema_do_indice(3), None);
    }

    #[test]
    fn o_escuro_leva_os_estilos_do_claro_e_as_cores_do_cabecalho() {
        let mut claro = Theme::light();
        claro.name = "Conversa Claro".into();
        claro.family = "Conversa".into();
        claro.colors.insert("fundo".into(), aylis::core::Color::WHITE);
        let mut cabecalho = Theme::dark();
        cabecalho.name = "Conversa Escuro".into();
        cabecalho.family = "Conversa".into();
        let escuro = montar_o_escuro(&claro, &cabecalho);
        assert_eq!(
            (escuro.name.as_str(), escuro.family.as_str(), escuro.dark),
            ("Conversa Escuro", "Conversa", true)
        );
        assert_eq!(escuro.colors, cabecalho.colors, "as cores são as do escuro");
        assert!(
            !escuro.colors.contains_key("fundo"),
            "a cor clara não fica (a paleta volta com a escura)"
        );
        assert_eq!(escuro.styles.len(), claro.styles.len(), "os estilos são os do claro");
        assert_eq!(escuro.fonts.len(), claro.fonts.len(), "as fontes são as do claro");
    }

    use aylis::core::palette::PaletteColor;

    /// Um recorte da paleta do projeto, na ordem do `.aylisproj` (o papel antes do token).
    fn paleta_do_projeto() -> Palette {
        vec![
            ("primary".into(), PaletteColor::same("primaria")),
            ("primaria".into(), PaletteColor::same("#007DFF")),
            ("danger_soft".into(), PaletteColor::by_mode("erro/16", "erro/10")),
            ("erro".into(), PaletteColor::by_mode("#EF5350", "#E53935")),
            ("bolha_propria".into(), PaletteColor::by_mode("#16406B", "#CFE7FF")),
        ]
    }

    /// Nenhuma cor por cima.
    fn nenhuma() -> Vec<(&'static str, &'static str)> {
        Vec::new()
    }

    fn valor<'a>(paleta: &'a Palette, nome: &str) -> &'a PaletteColor {
        &paleta.iter().find(|(n, _)| n == nome).expect("o nome na paleta").1
    }

    fn posicao(paleta: &Palette, nome: &str) -> usize {
        paleta.iter().position(|(n, _)| n == nome).expect("o nome na paleta")
    }

    #[test]
    fn as_cores_por_cima_trocam_so_o_modo_delas_e_nao_criam_token() {
        let paleta = paleta_com_as_cores(
            &paleta_do_projeto(),
            [
                ("primaria", "#00a884"),
                ("bolha_propria", "#d9fdd3"),
                ("cor_nova", "#123456"),
            ],
            [("bolha_propria", "#144d37")],
        );
        assert_eq!(valor(&paleta, "primaria"), &PaletteColor::by_mode("#007DFF", "#00a884"));
        assert_eq!(
            valor(&paleta, "bolha_propria"),
            &PaletteColor::by_mode("#144d37", "#d9fdd3")
        );
        assert_eq!(
            valor(&paleta, "erro"),
            &PaletteColor::by_mode("#EF5350", "#E53935"),
            "o resto fica"
        );
        assert!(!paleta.iter().any(|(n, _)| n == "cor_nova"), "nenhuma cor nova");
        assert_eq!(paleta.len(), paleta_do_projeto().len());
        let sem_nada = paleta_com_as_cores(&paleta_do_projeto(), nenhuma(), nenhuma());
        for (nome, cor) in paleta_do_projeto() {
            assert_eq!(valor(&sem_nada, &nome), &cor);
        }
    }

    #[test]
    fn quem_cita_outro_nome_da_paleta_vem_depois_dele() {
        let paleta = na_ordem_de_aplicar(paleta_do_projeto());
        assert!(posicao(&paleta, "primary") > posicao(&paleta, "primaria"));
        assert!(posicao(&paleta, "danger_soft") > posicao(&paleta, "erro"));
        assert_eq!(paleta.len(), paleta_do_projeto().len());
        // Aplicada num tema que já tem a paleta de antes, a cor nova chega ao papel que a cita.
        let mut tema = Theme::light();
        tema.apply_palette(&paleta_do_projeto());
        let nova = paleta_com_as_cores(
            &paleta_do_projeto(),
            [("primaria", "#00a884"), ("erro", "#112233")],
            nenhuma(),
        );
        tema.apply_palette(&nova);
        let verde = aylis::core::Color::rgb(0x00, 0xA8, 0x84);
        assert_eq!(tema.color("primaria"), verde);
        assert_eq!(tema.color("primary"), verde, "o papel do Aylis acompanha o token");
        assert_eq!(
            tema.color("danger_soft"),
            aylis::core::Color::rgb(0x11, 0x22, 0x33).with_opacity(0.10)
        );
    }
}
