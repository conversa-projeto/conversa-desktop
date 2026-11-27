//! A aba Sobre das Configurações (TODO 9.3 e 9.5, FC-906, FC-907, DSK-20, DSK-32): a versão do
//! app, a tabela dos atalhos (8.10, toda no form) e os avisos de terceiros.
//!
//! - **A versão** é a do `Cargo.toml` do workspace (`CARGO_PKG_VERSION`), a mesma do
//!   `publish.version` do `Conversa.aylisproj`, que o `aylis-build` grava nos dados de versão do
//!   `.exe` e o `aylis-tool publish` no instalador (o teste `sobre.rs` confere os três).
//! - **Os avisos de terceiros** vêm do `app/avisos/terceiros.tsv`, gerado pelo
//!   `ferramentas/avisos-de-terceiros` a partir do `Cargo.lock` (o `cargo deny list`) e do
//!   `app/avisos/outros.json` (o binário da libwebrtc, as figurinhas, os ícones, a fonte), e
//!   embutido aqui. Os textos inteiros das licenças vão no `AVISOS-DE-TERCEIROS.txt`, ao lado do
//!   executável instalado. O teste `avisos_de_terceiros.rs` confere que a lista é a do grafo.

use std::sync::OnceLock;

use aylis::controls::VirtualList;
use aylis::prelude::*;

use crate::generated::{FrmConfiguracoesComponents, Label};

/// A versão do app: a do `Cargo.toml` do workspace.
pub const VERSAO: &str = env!("CARGO_PKG_VERSION");

/// A lista gerada (`ferramentas/avisos-de-terceiros`), embutida no executável.
const LISTA: &str = include_str!("../../../../avisos/terceiros.tsv");

/// Um componente de terceiros: um crate do `Cargo.lock` ou um binário, ícone, fonte ou figurinha.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AvisoDeTerceiro {
    pub nome: String,
    /// Vazia quando o componente não tem versão própria (os pacotes de ícones, a fonte).
    pub versao: String,
    /// A licença como o pacote declara (a expressão SPDX: `MIT OR Apache-2.0`).
    pub licenca: String,
    /// `crates.io`, `Aylis`, `Google`...: sem caminho da máquina.
    pub origem: String,
    /// `crate`, `binário`, `ícones`, `fonte`, `figurinhas`.
    pub tipo: String,
}

/// Lê o TSV da lista (as linhas com `#` são comentário; a linha incompleta fica de fora).
pub fn ler_a_lista(texto: &str) -> Vec<AvisoDeTerceiro> {
    texto
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .filter_map(|linha| {
            let mut campos = linha.split('\t').map(str::trim);
            let nome = campos.next().filter(|n| !n.is_empty())?.to_string();
            Some(AvisoDeTerceiro {
                nome,
                versao: campos.next()?.to_string(),
                licenca: campos.next()?.to_string(),
                origem: campos.next()?.to_string(),
                tipo: campos.next()?.to_string(),
            })
        })
        .collect()
}

/// Os avisos de terceiros embutidos no app, na ordem da lista (os binários e recursos primeiro).
pub fn avisos() -> &'static [AvisoDeTerceiro] {
    static AVISOS: OnceLock<Vec<AvisoDeTerceiro>> = OnceLock::new();
    AVISOS.get_or_init(|| ler_a_lista(LISTA))
}

/// "Versão 0.1.0".
pub fn texto_da_versao() -> String {
    aylis::tr_with("Versão {0}", &[&VERSAO])
}

/// "512 componentes".
pub fn texto_da_contagem(quantos: usize) -> String {
    aylis::tr_with("{0} componentes", &[&quantos])
}

/// O nome com a versão, quando há (`serde 1.0.228`; `Inter`).
pub fn nome_com_versao(aviso: &AvisoDeTerceiro) -> String {
    if aviso.versao.is_empty() {
        aviso.nome.clone()
    } else {
        format!("{} {}", aviso.nome, aviso.versao)
    }
}

/// A segunda linha: a origem e, fora dos crates, o tipo (`crates.io`; `Microsoft · ícones`).
pub fn origem_e_tipo(aviso: &AvisoDeTerceiro) -> String {
    if aviso.tipo == "crate" || aviso.tipo.is_empty() {
        aviso.origem.clone()
    } else {
        format!("{} · {}", aviso.origem, aviso.tipo)
    }
}

/// A aba à mostra: a versão, a contagem e a lista (as linhas à vista se preenchem pelo
/// `lstAvisos_bind`).
pub(crate) fn mostrar(ui: &mut Ui, c: &FrmConfiguracoesComponents) {
    c.lblVersao.set_text(ui, texto_da_versao());
    let quantos = avisos().len();
    c.lblQuantosAvisos.set_text(ui, texto_da_contagem(quantos));
    c.lstAvisos
        .set_item_count(ui, i64::try_from(quantos).unwrap_or(i64::MAX));
    let lista = c.lstAvisos.id;
    ui.poster().post(move |ui| {
        if ui.contains(lista) {
            VirtualList::refresh(ui, lista);
        }
    });
}

/// Preenche a linha `indice` da lista (o `on_bind`): o nome com a versão, a origem e a licença.
pub(crate) fn preencher(ui: &mut Ui, c: &FrmConfiguracoesComponents, indice: usize) {
    let lista = c.lstAvisos.id;
    let Some(aviso) = avisos().get(indice) else {
        return;
    };
    let pecas = [
        (c.lblNomeAviso.id, nome_com_versao(aviso)),
        (c.lblOrigemAviso.id, origem_e_tipo(aviso)),
        (c.lblLicencaAviso.id, aviso.licenca.clone()),
    ];
    for (modelo, texto) in pecas {
        if let Some(id) = VirtualList::part(ui, lista, indice, modelo) {
            Label { id }.set_text(ui, texto);
        }
    }
    ui.invalidate();
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_lista_le_as_linhas_e_pula_os_comentarios_e_as_incompletas() {
        let lista = ler_a_lista(
            "# comentário\n# nome\tversão\n\nserde\t1.0.0\tMIT OR Apache-2.0\tcrates.io\tcrate\nInter\t\tOFL-1.1\tThe Inter Project Authors\tfonte\nquebrada\t1.0\n",
        );
        assert_eq!(lista.len(), 2);
        assert_eq!(nome_com_versao(&lista[0]), "serde 1.0.0");
        assert_eq!(origem_e_tipo(&lista[0]), "crates.io");
        assert_eq!(nome_com_versao(&lista[1]), "Inter");
        assert_eq!(origem_e_tipo(&lista[1]), "The Inter Project Authors · fonte");
    }

    #[test]
    fn a_lista_embutida_tem_os_crates_e_os_recursos() {
        let avisos = avisos();
        assert!(avisos.len() > 100, "a lista gerada está embutida ({})", avisos.len());
        assert!(avisos.iter().any(|a| a.nome == "Inter" && a.licenca == "OFL-1.1"));
        assert!(avisos.iter().any(|a| a.tipo == "crate" && a.origem == "Aylis"));
    }
}
