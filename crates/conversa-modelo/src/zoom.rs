//! O zoom da interface (TODO 8.21, FC-820, DSK-27): o tamanho de tudo nas janelas do app, como o
//! zoom do navegador, sem mudar o tamanho da janela. Quem aumenta e diminui é o Aylis (Ctrl+=,
//! Ctrl+−, Ctrl+0 e Ctrl+roda, de 10 em 10%); aqui fica o valor guardado nas preferências, em
//! porcento, e os limites do app.

/// O zoom normal (100%).
pub const ZOOM_PADRAO: u16 = 100;
/// O menor zoom do app: abaixo disto o texto do chat fica ilegível.
pub const ZOOM_MINIMO: u16 = 50;
/// O maior zoom do app: acima disto a janela mínima (720×480) não cabe nada.
pub const ZOOM_MAXIMO: u16 = 300;

/// O porcento do fator do Aylis (1.0 = 100%), arredondado (os passos de 0,1 em `f32` acumulam
/// erro: 1,2000000476 é 120%) e dentro dos limites do app. Um fator inválido é o normal.
pub fn percentual_do_fator(fator: f32) -> u16 {
    if !fator.is_finite() {
        return ZOOM_PADRAO;
    }
    let percentual = (f64::from(fator) * 100.0).round();
    if percentual <= f64::from(ZOOM_MINIMO) {
        ZOOM_MINIMO
    } else if percentual >= f64::from(ZOOM_MAXIMO) {
        ZOOM_MAXIMO
    } else {
        // Dentro dos limites: cabe no `u16`.
        percentual as u16
    }
}

/// O fator do Aylis para o `percentual` (já dentro dos limites).
pub fn fator_do_percentual(percentual: u16) -> f32 {
    f32::from(percentual.clamp(ZOOM_MINIMO, ZOOM_MAXIMO)) / 100.0
}

/// O zoom guardado nas preferências, dentro dos limites (um arquivo mexido à mão não deixa o app
/// minúsculo nem gigante); sem nada guardado, o normal.
pub fn zoom_guardado(guardado: Option<u16>) -> u16 {
    guardado.map_or(ZOOM_PADRAO, |p| p.clamp(ZOOM_MINIMO, ZOOM_MAXIMO))
}

/// O fator `fator` (o do Aylis agora) está fora dos limites do app: o app volta ao limite.
pub fn fora_dos_limites(fator: f32) -> bool {
    !fator.is_finite()
        || f64::from(fator) * 100.0 < f64::from(ZOOM_MINIMO) - 0.5
        || f64::from(fator) * 100.0 > f64::from(ZOOM_MAXIMO) + 0.5
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_porcento_arredonda_os_passos_do_aylis_e_fica_nos_limites() {
        assert_eq!(percentual_do_fator(1.0), 100);
        let mut fator = 1.0_f32;
        for _ in 0..5 {
            fator += 0.1;
        }
        assert_eq!(percentual_do_fator(fator), 150, "cinco Ctrl+= a partir do normal");
        assert_eq!(percentual_do_fator(0.9), 90);
        assert_eq!(percentual_do_fator(0.25), ZOOM_MINIMO);
        assert_eq!(percentual_do_fator(5.0), ZOOM_MAXIMO);
        assert_eq!(percentual_do_fator(f32::NAN), ZOOM_PADRAO);
        assert_eq!(percentual_do_fator(f32::INFINITY), ZOOM_PADRAO);
    }

    #[test]
    fn o_guardado_volta_ao_fator_e_o_fora_dos_limites_e_corrigido() {
        assert_eq!(zoom_guardado(None), 100);
        assert_eq!(zoom_guardado(Some(150)), 150);
        assert_eq!(zoom_guardado(Some(10)), ZOOM_MINIMO);
        assert_eq!(zoom_guardado(Some(900)), ZOOM_MAXIMO);
        assert!((fator_do_percentual(150) - 1.5).abs() < f32::EPSILON);
        assert!((fator_do_percentual(20) - 0.5).abs() < f32::EPSILON);
        assert_eq!(percentual_do_fator(fator_do_percentual(130)), 130);

        assert!(!fora_dos_limites(1.0));
        assert!(!fora_dos_limites(0.5));
        assert!(!fora_dos_limites(3.0));
        assert!(fora_dos_limites(0.4));
        assert!(fora_dos_limites(3.1));
        assert!(fora_dos_limites(f32::NAN));
    }
}
