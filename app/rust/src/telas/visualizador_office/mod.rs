//! O visualizador do Office (TODO 4.25, FC-427, ANX-16; W `components/VisualizadorOffice.vue`): o
//! `frmVisualizadorOffice`, com o `DocViewer` do Aylis, por cima da janela inteira (o `fixed
//! inset-0` do web), com o nome, o "Baixar", o "Abrir" (no programa do sistema) e o "Fechar
//! (Esc)". O `DocViewer` mostra as planilhas do `.xlsx` (com as abas) e o texto do `.docx`
//! (parágrafos, títulos e tabelas, sem imagens; doc 04 §3.3); o `.pptx` é lido aqui ([`pptx`]) e
//! desenhado slide a slide, rolando (o `PptxScrollViewer` do web); o resto abre no programa do
//! sistema (E6), pela cópia para abrir da 4.21.
//!
//! As regras ficam aqui, sem mexer nos componentes; o que mexe neles, no [`ligacao`]. A entrada é
//! o [`ligacao::abrir`], com o arquivo que o `DownloadsRepositorio::baixar` deixou no cache.

pub mod ligacao;
pub mod pptx;

use crate::telas::arquivos::texto_de_nao_abriu;
use crate::telas::chat::midia::TipoDoArquivo;

/// As extensões que o "Abrir" mostra no app, as três do web (o `VisualizadorOffice`): o `.docx` e o
/// `.xlsx` pelo `DocViewer`, o `.pptx` pelo [`pptx`].
const NO_APP: [&str; 3] = ["docx", "xlsx", "pptx"];

/// O "Abrir" do arquivo com a `extensao` (minúscula, sem o ponto) mostra no visualizador do app:
/// o `.docx`, o `.xlsx` e o `.pptx`. O resto vai ao programa do sistema.
pub fn abre_no_app(extensao: &str) -> bool {
    NO_APP.contains(&extensao)
}

/// A cópia para abrir com o `nome` é uma apresentação (o [`pptx`] lê; o `DocViewer`, o resto).
pub fn e_apresentacao(nome: &str) -> bool {
    std::path::Path::new(nome)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("pptx"))
}

/// O texto de uma forma do slide nas marcas do `Label` do Aylis (`markup`): um parágrafo por
/// linha, com o recuo do nível, o marcador e cada trecho com o tamanho, a cor, o negrito, o
/// itálico e o sublinhado dele. O `<` do documento ganha um separador invisível depois, para não
/// virar marca.
pub fn marcacao(texto: &pptx::Texto) -> String {
    let numero = |v: f32| format!("{}", (v * 10.0).round() / 10.0);
    let mut saida = String::new();
    for (i, p) in texto.paragrafos.iter().enumerate() {
        if i > 0 {
            saida.push_str("<br>");
        }
        if p.trechos.iter().all(|t| t.texto.is_empty()) {
            // A linha vazia guarda a altura da letra dela.
            saida.push_str(&format!("<size={}> </size>", numero(p.tamanho)));
            continue;
        }
        saida.push_str(&"\u{2003}".repeat(usize::from(p.nivel)));
        if let Some(m) = &p.marcador {
            saida.push_str(&format!(
                "<size={}><color={}>{} </color></size>",
                numero(p.tamanho),
                p.cor.hex(),
                escapar(m)
            ));
        }
        for t in &p.trechos {
            if t.texto == "\n" {
                saida.push_str("<br>");
                continue;
            }
            let mut abre = format!("<size={}><color={}>", numero(t.tamanho), t.cor.hex());
            let mut fecha = String::new();
            for (liga, marca) in [(t.negrito, "b"), (t.italico, "i"), (t.sublinhado, "u")] {
                if liga {
                    abre.push_str(&format!("<{marca}>"));
                    fecha.insert_str(0, &format!("</{marca}>"));
                }
            }
            saida.push_str(&abre);
            saida.push_str(&escapar(&t.texto));
            saida.push_str(&fecha);
            saida.push_str("</color></size>");
        }
    }
    saida
}

/// O texto de uma forma com um jeito só (o título, a caixa de uma frase): o `Label` sem marcas,
/// que respeita o alinhamento (o com marcas desenha sempre à esquerda: pedido 31 ao Aylis).
#[derive(Debug, Clone, PartialEq)]
pub struct TextoUniforme {
    pub texto: String,
    pub tamanho: f32,
    pub negrito: bool,
    pub cor: pptx::Cor,
}

/// O [`TextoUniforme`] do `texto`, se todos os trechos com letra têm o mesmo tamanho, a mesma cor
/// e o mesmo negrito, sem itálico nem sublinhado (os parágrafos vazios não contam).
pub fn uniforme(texto: &pptx::Texto) -> Option<TextoUniforme> {
    let mut trechos = texto
        .paragrafos
        .iter()
        .flat_map(|p| &p.trechos)
        .filter(|t| !t.texto.trim().is_empty());
    let primeiro = trechos.next()?;
    let igual = |t: &pptx::Trecho| {
        t.tamanho == primeiro.tamanho
            && t.cor == primeiro.cor
            && t.negrito == primeiro.negrito
            && !t.italico
            && !t.sublinhado
    };
    if !igual(primeiro) || !trechos.all(igual) {
        return None;
    }
    if texto
        .paragrafos
        .iter()
        .any(|p| p.marcador.is_some() && p.cor != primeiro.cor)
    {
        return None;
    }
    let linhas: Vec<String> = texto
        .paragrafos
        .iter()
        .map(|p| {
            let mut linha = "\u{2003}".repeat(usize::from(p.nivel));
            if let Some(m) = &p.marcador {
                linha.push_str(m);
                linha.push(' ');
            }
            linha.push_str(&p.texto());
            linha
        })
        .collect();
    Some(TextoUniforme {
        texto: linhas.join("\n"),
        tamanho: primeiro.tamanho,
        negrito: primeiro.negrito,
        cor: primeiro.cor,
    })
}

/// O `<` seguido do separador de palavras invisível (U+2060): o `Label` não o toma por marca.
fn escapar(texto: &str) -> String {
    texto.replace('<', "<\u{2060}")
}

/// O que a pílula diz enquanto a cópia é feita e o `DocViewer` lê (o `etapa` do web, depois do
/// download).
pub fn texto_de_preparando() -> String {
    aylis::tr("Preparando o documento...")
}

/// O texto do web para o documento que não abre (o `erro` do `VisualizadorOffice`).
pub fn texto_de_nao_abriu_o_documento() -> String {
    texto_de_nao_abriu(TipoDoArquivo::Office)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn os_tres_do_office_abrem_no_app() {
        assert!(abre_no_app("docx"));
        assert!(abre_no_app("xlsx"));
        assert!(abre_no_app("pptx"));
        for fora in ["ppt", "pdf", "html", "odt", "doc", "xls", "", "DOCX"] {
            assert!(!abre_no_app(fora), "{fora:?} não abre no app");
        }
        assert!(e_apresentacao("slides.pptx") && e_apresentacao("SLIDES.PPTX"));
        assert!(!e_apresentacao("ata.docx") && !e_apresentacao("pptx"));
    }

    #[test]
    fn o_texto_do_slide_vira_as_marcas_do_label() {
        use pptx::{Alinhamento, Ancora, Cor, Paragrafo, Texto, Trecho};
        let trecho = |texto: &str, negrito: bool| Trecho {
            texto: texto.to_owned(),
            tamanho: 24.0,
            negrito,
            italico: false,
            sublinhado: negrito,
            cor: Cor::rgb(0x44, 0x72, 0xC4),
        };
        let paragrafo = |nivel, marcador: Option<&str>, trechos| Paragrafo {
            alinhamento: Alinhamento::Esquerda,
            nivel,
            marcador: marcador.map(str::to_owned),
            trechos,
            tamanho: 24.0,
            cor: Cor::rgb(0, 0, 0),
        };
        let texto = Texto {
            paragrafos: vec![
                paragrafo(0, Some("•"), vec![trecho("Meta: ", true), trecho("a < b", false)]),
                paragrafo(
                    1,
                    None,
                    vec![trecho("linha", false), trecho("\n", false), trecho("outra", false)],
                ),
                Paragrafo {
                    tamanho: 18.5,
                    ..paragrafo(0, None, Vec::new())
                },
            ],
            ancora: Ancora::Topo,
            margens: [0.0; 4],
            quebra: true,
        };
        assert_eq!(
            marcacao(&texto),
            "<size=24><color=#000000>• </color></size><size=24><color=#4472c4><b><u>Meta: </u></b></color></size>\
             <size=24><color=#4472c4>a <\u{2060} b</color></size><br>\u{2003}<size=24><color=#4472c4>linha</color></size>\
             <br><size=24><color=#4472c4>outra</color></size><br><size=18.5> </size>"
        );
    }

    #[test]
    fn o_texto_de_um_jeito_so_vai_sem_as_marcas() {
        use pptx::{Alinhamento, Ancora, Cor, Paragrafo, Texto, Trecho};
        let trecho = |texto: &str, tamanho: f32| Trecho {
            texto: texto.to_owned(),
            tamanho,
            negrito: true,
            italico: false,
            sublinhado: false,
            cor: Cor::rgb(0, 0, 0),
        };
        let paragrafo = |nivel, marcador: Option<&str>, trechos| Paragrafo {
            alinhamento: Alinhamento::Centro,
            nivel,
            marcador: marcador.map(str::to_owned),
            trechos,
            tamanho: 28.0,
            cor: Cor::rgb(0, 0, 0),
        };
        let mut texto = Texto {
            paragrafos: vec![
                paragrafo(0, Some("•"), vec![trecho("Um ", 28.0), trecho("<dois>", 28.0)]),
                paragrafo(0, None, Vec::new()),
                paragrafo(1, Some("–"), vec![trecho("três", 28.0)]),
            ],
            ancora: Ancora::Topo,
            margens: [0.0; 4],
            quebra: true,
        };
        assert_eq!(
            uniforme(&texto),
            Some(TextoUniforme {
                texto: "• Um <dois>\n\n\u{2003}– três".to_owned(),
                tamanho: 28.0,
                negrito: true,
                cor: Cor::rgb(0, 0, 0),
            })
        );
        // Outro tamanho num trecho: com as marcas.
        texto.paragrafos[2].trechos[0].tamanho = 20.0;
        assert_eq!(uniforme(&texto), None);
    }

    #[test]
    fn os_textos_sao_os_do_web() {
        assert_eq!(texto_de_preparando(), "Preparando o documento...");
        assert_eq!(
            texto_de_nao_abriu_o_documento(),
            "Não foi possível abrir o arquivo. Tente baixar."
        );
    }
}
