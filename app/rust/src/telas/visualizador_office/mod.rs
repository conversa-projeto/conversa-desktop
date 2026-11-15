//! O visualizador do Office (TODO 4.25, FC-427, ANX-16; W `components/VisualizadorOffice.vue`): o
//! `frmVisualizadorOffice`, com o `DocViewer` do Aylis, por cima da janela inteira (o `fixed
//! inset-0` do web), com o nome, o "Baixar", o "Abrir" (no programa do sistema) e o "Fechar
//! (Esc)". O `DocViewer` mostra as planilhas do `.xlsx` (com as abas) e o texto do `.docx`
//! (parágrafos, títulos e tabelas, sem imagens; doc 04 §3.3); o `.pptx` e o resto abrem no
//! programa do sistema (E6), pela cópia para abrir da 4.21.
//!
//! As regras ficam aqui, sem mexer nos componentes; o que mexe neles, no [`ligacao`]. A entrada é
//! o [`ligacao::abrir`], com o arquivo que o `DownloadsRepositorio::baixar` deixou no cache.

pub mod ligacao;

use crate::telas::arquivos::texto_de_nao_abriu;
use crate::telas::chat::midia::TipoDoArquivo;

/// As extensões que o "Abrir" mostra no app: as do Office que o `DocViewer` lê (o web abre as três
/// no `VisualizadorOffice`; o `DocViewer` não lê o `.pptx`).
const NO_APP: [&str; 2] = ["docx", "xlsx"];

/// O "Abrir" do arquivo com a `extensao` (minúscula, sem o ponto) mostra no visualizador do app:
/// o `.docx` e o `.xlsx`. O `.pptx` e o resto vão ao programa do sistema.
pub fn abre_no_app(extensao: &str) -> bool {
    NO_APP.contains(&extensao)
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
    fn so_o_docx_e_o_xlsx_abrem_no_app() {
        assert!(abre_no_app("docx"));
        assert!(abre_no_app("xlsx"));
        for fora in ["pptx", "pdf", "html", "odt", "doc", "xls", "", "DOCX"] {
            assert!(!abre_no_app(fora), "{fora:?} não abre no app");
        }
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
