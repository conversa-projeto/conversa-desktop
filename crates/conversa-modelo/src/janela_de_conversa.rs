//! A janela de conversa separada (TODO 9.6, FC-903, CON-10, DSK-16; doc 03 §7.5; W `App.vue`, o
//! `abrirChatPopup`): o tamanho dela, o lugar da primeira abertura (centrada sobre a janela
//! principal, como o `window.open` do web) e o lugar lembrado de cada conversa, nas preferências
//! deste computador. Sem Aylis: o app converte de e para o lugar da janela dele.
//!
//! As coordenadas são as do sistema, em pixels físicos da área de trabalho (o monitor à esquerda do
//! principal tem `x` negativo).

use serde::{Deserialize, Serialize};

/// O tamanho da janela na primeira abertura, em pontos (W 900×700).
pub const LARGURA: u32 = 900;
pub const ALTURA: u32 = 700;

/// Onde a janela de uma conversa estava quando fechou (pixels físicos): a próxima abre ali.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LugarDaJanela {
    pub x: i32,
    pub y: i32,
    pub largura: u32,
    pub altura: u32,
    pub maximizada: bool,
}

/// Um retângulo da área útil de um monitor (pixels físicos): `(x, y, largura, altura)`.
pub type AreaUtil = (i32, i32, u32, u32);

/// O lugar da primeira abertura: o tamanho [`LARGURA`]×[`ALTURA`] na `escala` do monitor da janela
/// principal, centrado sobre ela (`dona`). A janela principal menor que a nova fica no meio dela
/// do mesmo jeito (a nova passa das bordas), como o web.
pub fn centrada_sobre(dona: LugarDaJanela, escala: f64) -> LugarDaJanela {
    let escala = if escala.is_finite() && escala > 0.0 {
        escala
    } else {
        1.0
    };
    let largura = em_pixels(LARGURA, escala);
    let altura = em_pixels(ALTURA, escala);
    let x = i64::from(dona.x) + (i64::from(dona.largura) - i64::from(largura)) / 2;
    let y = i64::from(dona.y) + (i64::from(dona.altura) - i64::from(altura)) / 2;
    LugarDaJanela {
        x: saturar(x),
        y: saturar(y),
        largura,
        altura,
        maximizada: false,
    }
}

/// O lugar guardado ainda serve: a barra de título (120×40 a partir do canto) cai na área útil de
/// algum monitor ligado, e o tamanho não é zero. Sem a lista dos monitores (os testes sem janela,
/// antes de a plataforma informar), serve. O monitor desligado deixa a janela abrir como na
/// primeira vez, como o Windows faz.
pub fn lugar_serve(lugar: &LugarDaJanela, areas: &[AreaUtil]) -> bool {
    if lugar.largura == 0 || lugar.altura == 0 {
        return false;
    }
    if areas.is_empty() {
        return true;
    }
    let largura_da_barra = i64::from(lugar.largura.max(120));
    areas.iter().any(|&(x, y, w, h)| {
        let esquerda = i64::from(lugar.x).max(i64::from(x));
        let direita = (i64::from(lugar.x) + largura_da_barra).min(i64::from(x) + i64::from(w));
        let topo = i64::from(lugar.y).max(i64::from(y));
        let baixo = (i64::from(lugar.y) + 40).min(i64::from(y) + i64::from(h));
        direita - esquerda >= 120 && baixo - topo >= 40
    })
}

/// A chave da conversa nas preferências (o id em texto: o JSON só tem chaves de texto).
pub fn chave_da_conversa(conversa_id: i64) -> String {
    conversa_id.to_string()
}

fn em_pixels(pontos: u32, escala: f64) -> u32 {
    let pixels = (f64::from(pontos) * escala).round();
    if pixels >= f64::from(u32::MAX) {
        u32::MAX
    } else if pixels <= 0.0 {
        0
    } else {
        // O valor cabe no u32 (conferido acima).
        pixels as u32
    }
}

fn saturar(valor: i64) -> i32 {
    i32::try_from(valor).unwrap_or(if valor < 0 { i32::MIN } else { i32::MAX })
}

#[cfg(test)]
mod testes {
    use super::*;

    fn lugar(x: i32, y: i32, largura: u32, altura: u32) -> LugarDaJanela {
        LugarDaJanela {
            x,
            y,
            largura,
            altura,
            maximizada: false,
        }
    }

    #[test]
    fn a_primeira_abre_com_900_por_700_no_meio_da_principal() {
        let nova = centrada_sobre(lugar(100, 50, 1100, 720), 1.0);
        assert_eq!(nova, lugar(200, 60, 900, 700));
    }

    #[test]
    fn a_escala_do_monitor_aumenta_o_tamanho_em_pixels() {
        let nova = centrada_sobre(lugar(0, 0, 2000, 1400), 1.5);
        assert_eq!((nova.largura, nova.altura), (1350, 1050));
        assert_eq!((nova.x, nova.y), (325, 175));
    }

    #[test]
    fn a_principal_menor_que_a_nova_fica_no_meio_mesmo_assim() {
        let nova = centrada_sobre(lugar(100, 100, 720, 480), 1.0);
        assert_eq!((nova.x, nova.y), (10, -10));
    }

    #[test]
    fn a_escala_estranha_vale_um() {
        assert_eq!(
            centrada_sobre(lugar(0, 0, 900, 700), f64::NAN),
            centrada_sobre(lugar(0, 0, 900, 700), 1.0)
        );
        assert_eq!(
            centrada_sobre(lugar(0, 0, 900, 700), 0.0),
            centrada_sobre(lugar(0, 0, 900, 700), 1.0)
        );
    }

    #[test]
    fn o_lugar_guardado_serve_com_a_barra_num_monitor() {
        let monitores = [(0, 0, 1920, 1040)];
        assert!(lugar_serve(&lugar(100, 100, 900, 700), &monitores));
        // Metade para fora, a barra ainda à vista.
        assert!(lugar_serve(&lugar(1700, 100, 900, 700), &monitores));
    }

    #[test]
    fn o_lugar_do_monitor_desligado_nao_serve() {
        let monitores = [(0, 0, 1920, 1040)];
        assert!(!lugar_serve(&lugar(2200, 100, 900, 700), &monitores));
        assert!(!lugar_serve(&lugar(100, -500, 900, 700), &monitores));
    }

    #[test]
    fn o_lugar_sem_tamanho_nao_serve_e_sem_monitores_serve() {
        assert!(!lugar_serve(&lugar(0, 0, 0, 700), &[]));
        assert!(lugar_serve(&lugar(5000, 5000, 900, 700), &[]));
    }

    #[test]
    fn o_lugar_vai_e_volta_pelo_json() {
        let guardado = LugarDaJanela {
            maximizada: true,
            ..lugar(-1280, 20, 900, 700)
        };
        let json = serde_json::to_string(&guardado).unwrap_or_default();
        let lido: LugarDaJanela = serde_json::from_str(&json).unwrap_or_default();
        assert_eq!(lido, guardado);
        assert_eq!(chave_da_conversa(42), "42");
    }
}
