//! O que a câmera da chamada decide sem a câmera (TODO 6.18): qual abrir, em que formato, e a
//! conversão dos quadros da webcam (NV12 ou YUY2, o que o Media Foundation entrega) para o I420 da
//! libwebrtc. A captura de verdade fica no `camera_nativa` (feature `nativa`, Windows).

use conversa_modelo::perifericos::CameraListada;

/// A câmera a abrir: a escolhida nas Configurações › Chamadas e dispositivos (DSK-30), se está
/// ligada; senão (ou sem escolha), a primeira da lista, a padrão do Windows. Sem câmera, `None`.
pub fn camera_para_abrir<'a>(escolhida: Option<&str>, cameras: &'a [CameraListada]) -> Option<&'a CameraListada> {
    escolhida
        .and_then(|id| cameras.iter().find(|camera| camera.id == id))
        .or_else(|| cameras.first())
}

/// Como a câmera entrega os pixels num formato.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TipoDePixel {
    Nv12,
    Yuy2,
    /// Comprimido (MJPG, H264) ou outro: o leitor do Media Foundation decodifica.
    Outro,
}

impl TipoDePixel {
    /// A preferência no empate: o que já vem pronto para o I420 primeiro.
    fn ordem(self) -> u8 {
        match self {
            Self::Nv12 => 0,
            Self::Yuy2 => 1,
            Self::Outro => 2,
        }
    }
}

/// Um formato que a câmera oferece.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FormatoDaCamera {
    pub largura: u32,
    pub altura: u32,
    /// Quadros por segundo (0 quando a câmera não diz).
    pub quadros: f64,
    pub tipo: TipoDePixel,
}

/// O formato mais perto do pedido (a resolução e os quadros da qualidade escolhida): primeiro o
/// tamanho (o menor que cobre o pedido; se nenhum cobre, o maior abaixo dele), depois os quadros
/// (os que alcançam o pedido, os mais perto dele) e, no empate, o NV12, o YUY2 e os outros.
pub fn escolher_formato(formatos: &[FormatoDaCamera], (largura, altura): (u32, u32), quadros: u32) -> Option<usize> {
    let pedido_area = u64::from(largura) * u64::from(altura);
    // Milésimos de quadro, para comparar sem `f64`.
    let pedido_quadros = i64::from(quadros) * 1000;
    let chave = |f: &FormatoDaCamera| {
        let area = u64::from(f.largura) * u64::from(f.altura);
        let tamanho = if f.largura >= largura && f.altura >= altura {
            (0u8, area - pedido_area)
        } else {
            (1u8, pedido_area.saturating_sub(area))
        };
        // Com folga de meio quadro (as câmeras dizem 29,97 para 30).
        let tem = (f.quadros.max(0.0) * 1000.0).round() as i64;
        let ritmo = if tem + 500 >= pedido_quadros {
            (0u8, (tem - pedido_quadros).abs())
        } else {
            (1u8, pedido_quadros - tem)
        };
        (tamanho, ritmo, f.tipo.ordem())
    };
    formatos
        .iter()
        .enumerate()
        .filter(|(_, f)| f.largura > 0 && f.altura > 0)
        .min_by_key(|(_, f)| chave(f))
        .map(|(i, _)| i)
}

/// Um quadro cru da câmera: os bytes, o passo de cada linha (em bytes) e o tamanho.
#[derive(Debug, Clone, Copy)]
pub struct QuadroCru<'a> {
    pub dados: &'a [u8],
    pub passo: usize,
    pub largura: usize,
    pub altura: usize,
}

/// Os três planos do I420 de destino, com os passos (o `I420Buffer` da libwebrtc).
#[derive(Debug)]
pub struct PlanosI420<'a> {
    pub y: &'a mut [u8],
    pub passo_y: usize,
    pub u: &'a mut [u8],
    pub passo_u: usize,
    pub v: &'a mut [u8],
    pub passo_v: usize,
}

/// O tamanho do I420 de um quadro: a largura e a altura pares (o I420 divide a cor em blocos de
/// 2×2; a coluna ou a linha que sobra fica de fora).
pub fn tamanho_par(largura: usize, altura: usize) -> (usize, usize) {
    (largura & !1, altura & !1)
}

fn cabe(destino: &PlanosI420<'_>, (largura, altura): (usize, usize)) -> bool {
    let (meia_l, meia_a) = (largura / 2, altura / 2);
    let plano =
        |tamanho: usize, passo: usize, l: usize, a: usize| a == 0 || (passo >= l && tamanho >= passo * (a - 1) + l);
    plano(destino.y.len(), destino.passo_y, largura, altura)
        && plano(destino.u.len(), destino.passo_u, meia_l, meia_a)
        && plano(destino.v.len(), destino.passo_v, meia_l, meia_a)
}

/// NV12 (o plano Y e, logo depois de `altura` linhas, o plano UV entrelaçado, com o mesmo passo)
/// → I420, no [`tamanho_par`]. `false` (nada escrito) se o quadro ou o destino forem curtos.
pub fn nv12_para_i420(quadro: QuadroCru<'_>, destino: &mut PlanosI420<'_>) -> bool {
    let (largura, altura) = tamanho_par(quadro.largura, quadro.altura);
    if largura == 0 || altura == 0 || quadro.passo < largura || !cabe(destino, (largura, altura)) {
        return false;
    }
    let inicio_uv = quadro.passo * quadro.altura;
    let fim = inicio_uv + quadro.passo * (altura / 2 - 1) + largura;
    if quadro.dados.len() < fim {
        return false;
    }
    for linha in 0..altura {
        let origem = &quadro.dados[linha * quadro.passo..][..largura];
        destino.y[linha * destino.passo_y..][..largura].copy_from_slice(origem);
    }
    for linha in 0..altura / 2 {
        let origem = &quadro.dados[inicio_uv + linha * quadro.passo..][..largura];
        let u = &mut destino.u[linha * destino.passo_u..][..largura / 2];
        let v = &mut destino.v[linha * destino.passo_v..][..largura / 2];
        for (i, par) in origem.as_chunks::<2>().0.iter().enumerate() {
            u[i] = par[0];
            v[i] = par[1];
        }
    }
    true
}

/// YUY2 (Y0 U Y1 V a cada dois pixels, uma linha inteira de cor por linha) → I420, no
/// [`tamanho_par`]: a cor de cada bloco 2×2 é a média das duas linhas. `false` (nada escrito) se o
/// quadro ou o destino forem curtos.
pub fn yuy2_para_i420(quadro: QuadroCru<'_>, destino: &mut PlanosI420<'_>) -> bool {
    let (largura, altura) = tamanho_par(quadro.largura, quadro.altura);
    if largura == 0 || altura == 0 || quadro.passo < largura * 2 || !cabe(destino, (largura, altura)) {
        return false;
    }
    if quadro.dados.len() < quadro.passo * (altura - 1) + largura * 2 {
        return false;
    }
    let linha_de = |linha: usize| &quadro.dados[linha * quadro.passo..][..largura * 2];
    for linha in 0..altura {
        let y = &mut destino.y[linha * destino.passo_y..][..largura];
        for (i, pixel) in linha_de(linha).as_chunks::<2>().0.iter().enumerate() {
            y[i] = pixel[0];
        }
    }
    let media = |a: u8, b: u8| (u16::from(a) + u16::from(b)).div_ceil(2) as u8;
    for linha in 0..altura / 2 {
        let (cima, baixo) = (linha_de(linha * 2), linha_de(linha * 2 + 1));
        let u = &mut destino.u[linha * destino.passo_u..][..largura / 2];
        let v = &mut destino.v[linha * destino.passo_v..][..largura / 2];
        for (i, (a, b)) in cima.as_chunks::<4>().0.iter().zip(baixo.as_chunks::<4>().0).enumerate() {
            u[i] = media(a[1], b[1]);
            v[i] = media(a[3], b[3]);
        }
    }
    true
}

#[cfg(test)]
mod testes {
    use super::*;

    fn camera(id: &str) -> CameraListada {
        CameraListada {
            id: id.into(),
            nome: format!("Câmera {id}"),
        }
    }

    #[test]
    fn abre_a_escolhida_se_esta_ligada_e_senao_a_primeira() {
        let cameras = [camera("a"), camera("b")];
        assert_eq!(camera_para_abrir(Some("b"), &cameras).map(|c| c.id.as_str()), Some("b"));
        assert_eq!(
            camera_para_abrir(Some("sumiu"), &cameras).map(|c| c.id.as_str()),
            Some("a")
        );
        assert_eq!(camera_para_abrir(None, &cameras).map(|c| c.id.as_str()), Some("a"));
        assert_eq!(camera_para_abrir(Some("a"), &[]), None);
    }

    fn formato(largura: u32, altura: u32, quadros: f64, tipo: TipoDePixel) -> FormatoDaCamera {
        FormatoDaCamera {
            largura,
            altura,
            quadros,
            tipo,
        }
    }

    #[test]
    fn o_formato_e_o_tamanho_pedido_com_os_quadros_e_o_nv12_no_empate() {
        use TipoDePixel::*;
        let formatos = [
            formato(640, 480, 30.0, Yuy2),
            formato(1280, 720, 10.0, Yuy2),
            formato(1280, 720, 30.0, Outro),
            formato(1280, 720, 29.97, Nv12),
            formato(1920, 1080, 30.0, Outro),
        ];
        // 720p a 24: os de 30 alcançam; o NV12 (29,97) e o MJPG (30) ficam perto, e o 29,97 está
        // mais perto do 24.
        assert_eq!(escolher_formato(&formatos, (1280, 720), 24), Some(3));
        // 360p: o menor que cobre é o 640×480.
        assert_eq!(escolher_formato(&formatos, (640, 360), 15), Some(0));
        // 1080p: o próprio, mesmo comprimido.
        assert_eq!(escolher_formato(&formatos, (1920, 1080), 24), Some(4));
        // Uma câmera só de 480p, para 720p: o maior abaixo.
        let pequena = [formato(320, 240, 30.0, Yuy2), formato(640, 480, 30.0, Yuy2)];
        assert_eq!(escolher_formato(&pequena, (1280, 720), 24), Some(1));
        // O empate de tamanho e de quadros fica com o NV12.
        let empate = [formato(1280, 720, 30.0, Yuy2), formato(1280, 720, 30.0, Nv12)];
        assert_eq!(escolher_formato(&empate, (1280, 720), 30), Some(1));
        assert_eq!(escolher_formato(&[], (1280, 720), 30), None);
        assert_eq!(escolher_formato(&[formato(0, 0, 30.0, Nv12)], (1280, 720), 30), None);
    }

    /// Os planos de um I420 `largura`×`altura` com passos maiores que a linha (como os da
    /// libwebrtc podem ter).
    fn destino(largura: usize, altura: usize) -> (Vec<u8>, Vec<u8>, Vec<u8>, usize, usize) {
        let (passo_y, passo_c) = (largura + 3, largura / 2 + 1);
        (
            vec![0; passo_y * altura],
            vec![0; passo_c * altura / 2],
            vec![0; passo_c * altura / 2],
            passo_y,
            passo_c,
        )
    }

    #[test]
    fn o_nv12_separa_o_u_e_o_v_e_respeita_os_passos() {
        // 4×2 com passo 6: Y 0..8, UV (10,20),(11,21).
        let passo = 6;
        let mut dados = vec![0xEE; passo * 3];
        dados[..4].copy_from_slice(&[1, 2, 3, 4]);
        dados[6..10].copy_from_slice(&[5, 6, 7, 8]);
        dados[12..16].copy_from_slice(&[10, 20, 11, 21]);
        let (mut y, mut u, mut v, passo_y, passo_c) = destino(4, 2);
        let mut planos = PlanosI420 {
            y: &mut y,
            passo_y,
            u: &mut u,
            passo_u: passo_c,
            v: &mut v,
            passo_v: passo_c,
        };
        let quadro = QuadroCru {
            dados: &dados,
            passo,
            largura: 4,
            altura: 2,
        };
        assert!(nv12_para_i420(quadro, &mut planos));
        assert_eq!(&y[..4], &[1, 2, 3, 4]);
        assert_eq!(&y[passo_y..passo_y + 4], &[5, 6, 7, 8]);
        assert_eq!(&u[..2], &[10, 11]);
        assert_eq!(&v[..2], &[20, 21]);
    }

    #[test]
    fn o_yuy2_tira_o_y_e_faz_a_media_da_cor_das_duas_linhas() {
        // 4×2, passo 8: Y0 U Y1 V.
        let dados = [
            1, 100, 2, 200, 3, 110, 4, 210, //
            5, 102, 6, 202, 7, 111, 8, 211,
        ];
        let (mut y, mut u, mut v, passo_y, passo_c) = destino(4, 2);
        let mut planos = PlanosI420 {
            y: &mut y,
            passo_y,
            u: &mut u,
            passo_u: passo_c,
            v: &mut v,
            passo_v: passo_c,
        };
        let quadro = QuadroCru {
            dados: &dados,
            passo: 8,
            largura: 4,
            altura: 2,
        };
        assert!(yuy2_para_i420(quadro, &mut planos));
        assert_eq!(&y[..4], &[1, 2, 3, 4]);
        assert_eq!(&y[passo_y..passo_y + 4], &[5, 6, 7, 8]);
        assert_eq!(&u[..2], &[101, 111]);
        assert_eq!(&v[..2], &[201, 211]);
    }

    #[test]
    fn o_tamanho_impar_perde_a_ultima_coluna_e_o_quadro_curto_nao_escreve() {
        assert_eq!(tamanho_par(641, 361), (640, 360));
        // 3×3 em NV12 (passo 4): sai 2×2.
        let mut dados = vec![9u8; 4 * 3 + 4 * 2];
        dados[12] = 50;
        dados[13] = 60;
        let (mut y, mut u, mut v, passo_y, passo_c) = destino(2, 2);
        let mut planos = PlanosI420 {
            y: &mut y,
            passo_y,
            u: &mut u,
            passo_u: passo_c,
            v: &mut v,
            passo_v: passo_c,
        };
        let quadro = QuadroCru {
            dados: &dados,
            passo: 4,
            largura: 3,
            altura: 3,
        };
        assert!(nv12_para_i420(quadro, &mut planos));
        assert_eq!((u[0], v[0]), (50, 60));
        // Curto: nada escrito.
        let curto = QuadroCru {
            dados: &dados[..6],
            ..quadro
        };
        u[0] = 0;
        let mut planos = PlanosI420 {
            y: &mut y,
            passo_y,
            u: &mut u,
            passo_u: passo_c,
            v: &mut v,
            passo_v: passo_c,
        };
        assert!(!nv12_para_i420(curto, &mut planos));
        assert!(!yuy2_para_i420(curto, &mut planos));
        assert_eq!(u[0], 0);
    }
}
