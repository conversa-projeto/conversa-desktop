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

use aylis::core::Theme;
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
}
