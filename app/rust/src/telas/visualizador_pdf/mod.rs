//! O visualizador de PDF (TODO 4.18, FC-411, ANX-06; W `components/VisualizadorPdf.vue`, K
//! `feature/chat` `VisualizadorPdf.kt`): o `frmVisualizadorPdf`, com o `DocViewer` do Aylis, por
//! cima da janela inteira (o `fixed inset-0` do web), com o nome, a página, o zoom, o "Baixar", o
//! "Abrir" (no programa do sistema) e o "Fechar (Esc)".
//!
//! As regras ficam aqui, sem mexer nos componentes; o que mexe neles, no [`ligacao`]. A entrada é
//! o [`ligacao::abrir`], com o arquivo que o `DownloadsRepositorio::baixar` deixou no cache.

pub mod ligacao;

use conversa_modelo::caminho_de_anexo::nome_de_arquivo_seguro;

/// O menor zoom dos botões (W `ZOOM_MIN`): a página na metade da largura.
pub const ZOOM_MINIMO: f32 = 0.5;
/// O maior zoom dos botões (W `ZOOM_MAX`).
pub const ZOOM_MAXIMO: f32 = 3.0;
/// Quanto cada clique no "Diminuir" e no "Aumentar" muda (W `ZOOM_PASSO`).
pub const PASSO_DO_ZOOM: f32 = 0.25;
/// O zoom do "Ajustar à largura" (o clique no número): 100%.
pub const ZOOM_NA_LARGURA: f32 = 1.0;
/// A página em 100%, no web, fica entre estas larguras (W `medirLarguraBase`): numa janela larga,
/// 900 px no meio, e não a largura inteira.
const LARGURA_DA_PAGINA: (f32, f32) = (240.0, 900.0);
/// A margem das páginas, dos dois lados juntos: os 24 px do web e os 12 + 12 do `DocViewer`.
const MARGEM_DAS_PAGINAS: f32 = 24.0;
/// A menor área das páginas que o `DocViewer` considera.
const MENOR_AREA_DO_DOCVIEWER: f32 = 50.0;
/// Os limites do zoom do `DocViewer` (ele corta o que passar).
const ZOOM_DO_DOCVIEWER: (f32, f32) = (0.25, 6.0);
/// O fim do nome que o `DocViewer` lê como PDF (ele escolhe o formato pela extensão).
const EXTENSAO_DO_PDF: &str = ".pdf";
/// A folga das contas com o zoom (o da roda com o Ctrl, do `DocViewer`, anda de 10% em 10%).
const FOLGA_DO_ZOOM: f32 = 0.001;

/// O zoom depois de `passos` cliques (negativos no "Diminuir"), entre o [`ZOOM_MINIMO`] e o
/// [`ZOOM_MAXIMO`] (W `mudarZoom`).
pub fn zoom_com_o_passo(atual: f32, passos: i8) -> f32 {
    (atual + PASSO_DO_ZOOM * f32::from(passos)).clamp(ZOOM_MINIMO, ZOOM_MAXIMO)
}

/// Quanto o zoom do `DocViewer` vale para cada 1 do zoom do web, nas páginas de `largura` px. O
/// `DocViewer` põe, no zoom 1, a página na largura da área menos a margem; o web, em 100%, nessa
/// largura, mas entre 240 e 900 px.
pub fn fator_da_largura(largura: f32) -> f32 {
    let area = (largura - MARGEM_DAS_PAGINAS).max(MENOR_AREA_DO_DOCVIEWER);
    area.clamp(LARGURA_DA_PAGINA.0, LARGURA_DA_PAGINA.1) / area
}

/// O zoom do visualizador: o que a barra mostra e os botões mudam (o do web, `pedido`) e o que foi
/// posto no `DocViewer` (`aplicado`, o pedido vezes o [`fator_da_largura`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zoom {
    pub pedido: f32,
    pub aplicado: f32,
}

impl Default for Zoom {
    fn default() -> Self {
        Zoom {
            pedido: ZOOM_NA_LARGURA,
            aplicado: ZOOM_NA_LARGURA,
        }
    }
}

impl Zoom {
    /// O `pedido` nas páginas de `largura` px.
    pub fn com(pedido: f32, largura: f32) -> Zoom {
        let aplicado = (pedido * fator_da_largura(largura)).clamp(ZOOM_DO_DOCVIEWER.0, ZOOM_DO_DOCVIEWER.1);
        Zoom { pedido, aplicado }
    }

    /// 100% (o PDF que acabou de abrir, o "Ajustar à largura").
    pub fn na_largura(largura: f32) -> Zoom {
        Zoom::com(ZOOM_NA_LARGURA, largura)
    }

    /// Depois de `passos` cliques no "Diminuir" (negativos) ou no "Aumentar".
    pub fn com_o_passo(self, passos: i8, largura: f32) -> Zoom {
        Zoom::com(zoom_com_o_passo(self.pedido, passos), largura)
    }

    /// O `DocViewer` está com o zoom `atual` nas páginas de `largura` px: se ele mudou (a roda com
    /// o Ctrl), o novo passa a ser o pedido; se não, o pedido fica, e a largura (a janela que mudou
    /// de tamanho) diz o aplicado.
    pub fn seguir(self, atual: f32, largura: f32) -> Zoom {
        if (atual - self.aplicado).abs() > FOLGA_DO_ZOOM {
            Zoom {
                pedido: atual / fator_da_largura(largura),
                aplicado: atual,
            }
        } else {
            Zoom::com(self.pedido, largura)
        }
    }
}

/// O "Diminuir" vale (W `:disabled="zoom <= ZOOM_MIN"`).
pub fn pode_diminuir(zoom: f32) -> bool {
    zoom > ZOOM_MINIMO + FOLGA_DO_ZOOM
}

/// O "Aumentar" vale (W `:disabled="zoom >= ZOOM_MAX"`).
pub fn pode_aumentar(zoom: f32) -> bool {
    zoom < ZOOM_MAXIMO - FOLGA_DO_ZOOM
}

/// O número do zoom, no botão do "Ajustar à largura" (W `Math.round(zoom * 100)%`).
pub fn texto_do_zoom(zoom: f32) -> String {
    format!("{}%", (zoom * 100.0).round())
}

/// A página à mostra (a partir de 1) e o total (W `{{ paginaAtual }} / {{ totalPaginas }}`).
pub fn texto_das_paginas(atual: usize, total: usize) -> String {
    format!("{atual} / {total}")
}

/// O nome do arquivo que o visualizador e o programa do sistema abrem: o do servidor saneado
/// ([`nome_de_arquivo_seguro`]) e sempre terminado em `.pdf`. O `DocViewer` lê pela extensão, e o
/// "Abrir" do sistema nunca recebe outra: o anexo com o nome `contrato.exe` não roda, abre no
/// leitor de PDF como `contrato.exe.pdf`.
pub fn nome_do_aberto(nome: &str) -> String {
    let seguro = nome_de_arquivo_seguro(nome);
    if seguro.to_lowercase().ends_with(EXTENSAO_DO_PDF) {
        seguro
    } else {
        nome_de_arquivo_seguro(&format!("{seguro}{EXTENSAO_DO_PDF}"))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_zoom_anda_de_25_em_25_entre_50_e_300() {
        assert_eq!(zoom_com_o_passo(1.0, 1), 1.25);
        assert_eq!(zoom_com_o_passo(1.0, -1), 0.75);
        assert_eq!(zoom_com_o_passo(0.75, -1), 0.5);
        assert_eq!(zoom_com_o_passo(0.5, -1), 0.5, "não passa do mínimo");
        assert_eq!(zoom_com_o_passo(2.9, 1), 3.0, "nem do máximo");
        // O da roda com o Ctrl (de 10% em 10%) segue do ponto onde está.
        assert_eq!(zoom_com_o_passo(1.21, 1), 1.46);
        assert!(!pode_diminuir(0.5) && pode_diminuir(0.75) && !pode_diminuir(0.3));
        assert!(!pode_aumentar(3.0) && pode_aumentar(2.75) && !pode_aumentar(4.0));
    }

    #[test]
    fn em_100_a_pagina_fica_entre_240_e_900_px_como_no_web() {
        // Janela larga: 900 px, não a largura inteira.
        let zoom = Zoom::na_largura(1100.0);
        assert!((zoom.aplicado * (1100.0 - 24.0) - 900.0).abs() < 0.01, "{zoom:?}");
        assert_eq!(zoom.pedido, 1.0);
        // Estreita: a largura da área.
        assert_eq!(Zoom::na_largura(624.0).aplicado, 1.0);
        // Estreita demais: 240 px, com rolagem para o lado.
        assert!((Zoom::na_largura(144.0).aplicado * 120.0 - 240.0).abs() < 0.01);
        // O passo anda no pedido, e o aplicado segue a largura.
        let maior = zoom.com_o_passo(2, 1100.0);
        assert_eq!(maior.pedido, 1.5);
        assert!((maior.aplicado - 1.5 * zoom.aplicado).abs() < 0.0001);
    }

    #[test]
    fn a_barra_segue_a_roda_com_o_ctrl_e_a_janela_que_muda() {
        let zoom = Zoom::na_largura(1100.0);
        // A roda com o Ctrl: o DocViewer foi a 110% do aplicado; o pedido acompanha.
        let roda = zoom.seguir(zoom.aplicado * 1.1, 1100.0);
        assert!((roda.pedido - 1.1).abs() < 0.0001, "{roda:?}");
        // Nada mudou: fica.
        assert_eq!(zoom.seguir(zoom.aplicado, 1100.0), zoom);
        // A janela mudou de largura: o pedido fica, o aplicado é o da largura nova.
        assert_eq!(zoom.seguir(zoom.aplicado, 624.0), Zoom::com(1.0, 624.0));
        // O DocViewer corta o que passa dos limites dele.
        assert_eq!(Zoom::com(3.0, 70.0).aplicado, 6.0);
    }

    #[test]
    fn os_numeros_da_barra_sao_os_do_web() {
        assert_eq!(texto_do_zoom(1.0), "100%");
        assert_eq!(texto_do_zoom(0.5), "50%");
        assert_eq!(texto_do_zoom(1.2100001), "121%");
        assert_eq!(texto_do_zoom(0.125), "13%", "a metade sobe, como o Math.round");
        assert_eq!(texto_das_paginas(1, 3), "1 / 3");
    }

    #[test]
    fn o_nome_do_aberto_e_saneado_e_termina_em_pdf() {
        assert_eq!(nome_do_aberto("contrato.pdf"), "contrato.pdf");
        assert_eq!(nome_do_aberto("Contrato.PDF"), "Contrato.PDF");
        assert_eq!(nome_do_aberto("contrato"), "contrato.pdf");
        assert_eq!(nome_do_aberto("contrato.exe"), "contrato.exe.pdf");
        assert_eq!(nome_do_aberto("contrato.pdf."), "contrato.pdf");
        assert_eq!(nome_do_aberto("..\\..\\notas: março.pdf"), "notas_ março.pdf");
        assert_eq!(nome_do_aberto(""), "arquivo.pdf");
        assert_eq!(nome_do_aberto("CON"), "_CON.pdf");
        let longo = format!("{}.pdf", "a".repeat(300));
        let aberto = nome_do_aberto(&longo);
        assert!(aberto.ends_with(".pdf") && aberto.chars().count() <= 150, "{aberto}");
    }
}
