//! O campo de mensagem rico (ENV-21, ENV-28; FC-416; W `editor/pecas.ts`, o `blocosDoDocumento`,
//! e o `services/rascunhos.ts`): o texto com as peças (os arquivos, o código e a figurinha) no meio,
//! na ordem do campo.
//!
//! - [`trecho_do_envio`]: um trecho de texto entre peças do jeito que vai (as linhas sem os
//!   espaços do fim, sem as linhas vazias das pontas; só espaços não vai), como o `fecharTexto` do
//!   web.
//! - [`rascunho_do_campo`] e [`partes_do_rascunho`]: o documento do campo num texto só, para o
//!   rascunho (7.18), que guarda o texto e os arquivos: cada peça vira uma marca entre dois
//!   U+FFFC, com o JSON dela no meio. O texto da pessoa perde o U+FFFC que tiver (ele não se
//!   digita).

use serde::{Deserialize, Serialize};

use crate::codigo_no_campo::CodigoNoCampo;

/// A marca das peças no texto do rascunho (OBJECT REPLACEMENT CHARACTER).
pub const MARCA: char = '\u{FFFC}';

/// Uma peça do campo, como o rascunho a guarda.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PecaSalva {
    /// Um arquivo do computador, pelo caminho (o mesmo da lista de arquivos do rascunho).
    Arquivo(String),
    /// Um bloco de código, com a linguagem.
    Codigo { linguagem: String, codigo: String },
    /// Uma figurinha (`pacote/nome`).
    Figurinha(String),
}

impl PecaSalva {
    /// A peça de código do campo.
    pub fn do_codigo(peca: &CodigoNoCampo) -> Self {
        Self::Codigo {
            linguagem: peca.linguagem.clone(),
            codigo: peca.codigo.clone(),
        }
    }
}

/// Uma parte do documento do campo, na ordem: um trecho de texto ou uma peça.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParteDoCampo {
    Texto(String),
    Peca(PecaSalva),
}

/// O trecho `texto` (entre duas peças, ou o campo inteiro) do jeito que vai na mensagem: as
/// linhas sem os espaços e as tabulações do fim e sem as quebras de linha das pontas. Só
/// espaços: `None` (o trecho sai).
pub fn trecho_do_envio(texto: &str) -> Option<String> {
    let linhas: Vec<&str> = texto
        .split('\n')
        .map(|l| l.trim_end_matches([' ', '\t', '\r']))
        .collect();
    let junto = linhas.join("\n");
    let junto = junto.trim_matches('\n');
    (!junto.trim().is_empty()).then(|| junto.to_owned())
}

/// O documento do campo num texto só (o do rascunho): os trechos como estão (sem o U+FFFC) e
/// cada peça como `U+FFFC{json}U+FFFC`.
pub fn rascunho_do_campo(partes: &[ParteDoCampo]) -> String {
    let mut texto = String::new();
    for parte in partes {
        match parte {
            ParteDoCampo::Texto(t) => texto.extend(t.chars().filter(|&c| c != MARCA)),
            ParteDoCampo::Peca(peca) => {
                let Ok(json) = serde_json::to_string(&sem_marcas(peca)) else {
                    continue;
                };
                texto.push(MARCA);
                texto.push_str(&json);
                texto.push(MARCA);
            }
        }
    }
    texto
}

/// A peça sem o U+FFFC nos textos dela (o código colado com ele fecharia a marca antes da hora).
fn sem_marcas(peca: &PecaSalva) -> PecaSalva {
    let limpo = |s: &str| s.chars().filter(|&c| c != MARCA).collect::<String>();
    match peca {
        PecaSalva::Arquivo(c) => PecaSalva::Arquivo(limpo(c)),
        PecaSalva::Codigo { linguagem, codigo } => PecaSalva::Codigo {
            linguagem: limpo(linguagem),
            codigo: limpo(codigo),
        },
        PecaSalva::Figurinha(f) => PecaSalva::Figurinha(limpo(f)),
    }
}

/// O texto do rascunho de volta em partes, na ordem. Uma marca que não se lê (ou sem par) fica
/// fora; o rascunho antigo, sem marcas, é um trecho só.
pub fn partes_do_rascunho(texto: &str) -> Vec<ParteDoCampo> {
    let mut partes = Vec::new();
    let mut resto = texto;
    loop {
        let Some(inicio) = resto.find(MARCA) else {
            if !resto.is_empty() {
                partes.push(ParteDoCampo::Texto(resto.to_owned()));
            }
            break;
        };
        if inicio > 0 {
            partes.push(ParteDoCampo::Texto(resto[..inicio].to_owned()));
        }
        let depois = &resto[inicio + MARCA.len_utf8()..];
        let Some(fim) = depois.find(MARCA) else {
            // A marca sem par: o resto fica como texto, sem ela.
            if !depois.is_empty() {
                partes.push(ParteDoCampo::Texto(depois.to_owned()));
            }
            break;
        };
        if let Ok(peca) = serde_json::from_str::<PecaSalva>(&depois[..fim]) {
            partes.push(ParteDoCampo::Peca(peca));
        }
        resto = &depois[fim + MARCA.len_utf8()..];
    }
    // Dois trechos seguidos (a marca que não se leu entre eles) viram um.
    let mut juntas: Vec<ParteDoCampo> = Vec::with_capacity(partes.len());
    for parte in partes {
        match (juntas.last_mut(), parte) {
            (Some(ParteDoCampo::Texto(a)), ParteDoCampo::Texto(b)) => a.push_str(&b),
            (_, parte) => juntas.push(parte),
        }
    }
    juntas
}

/// Os caminhos dos arquivos do rascunho, na ordem em que aparecem.
pub fn arquivos_do_rascunho(partes: &[ParteDoCampo]) -> Vec<String> {
    partes
        .iter()
        .filter_map(|p| match p {
            ParteDoCampo::Peca(PecaSalva::Arquivo(caminho)) => Some(caminho.clone()),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_trecho_vai_como_o_do_web() {
        assert_eq!(
            trecho_do_envio("\n\n  olá  \nmundo\t\n\n").as_deref(),
            Some("  olá\nmundo")
        );
        assert_eq!(trecho_do_envio(" \n \t\n"), None);
        assert_eq!(trecho_do_envio(""), None);
        assert_eq!(
            trecho_do_envio("a\n\nb").as_deref(),
            Some("a\n\nb"),
            "a linha vazia do meio fica"
        );
    }

    #[test]
    fn o_rascunho_guarda_e_devolve_as_pecas_na_ordem() {
        let partes = vec![
            ParteDoCampo::Texto("oi @[Ana](3)\n".into()),
            ParteDoCampo::Peca(PecaSalva::Arquivo("C:\\fotos\\a.png".into())),
            ParteDoCampo::Texto("meio".into()),
            ParteDoCampo::Peca(PecaSalva::Codigo {
                linguagem: "rust".into(),
                codigo: "fn main() {}\n\u{FFFC}".into(),
            }),
            ParteDoCampo::Peca(PecaSalva::Figurinha("noto/fogo".into())),
        ];
        let texto = rascunho_do_campo(&partes);
        let mut esperadas = partes.clone();
        // O U+FFFC do código sai (fecharia a marca).
        esperadas[3] = ParteDoCampo::Peca(PecaSalva::Codigo {
            linguagem: "rust".into(),
            codigo: "fn main() {}\n".into(),
        });
        assert_eq!(partes_do_rascunho(&texto), esperadas);
        assert_eq!(arquivos_do_rascunho(&esperadas), vec!["C:\\fotos\\a.png".to_string()]);
    }

    #[test]
    fn o_rascunho_antigo_e_a_marca_estragada_ficam_como_texto() {
        assert_eq!(
            partes_do_rascunho("só texto"),
            vec![ParteDoCampo::Texto("só texto".into())]
        );
        assert_eq!(partes_do_rascunho(""), Vec::<ParteDoCampo>::new());
        let estragada = format!("a{MARCA}{{nada}}{MARCA}b{MARCA}sem par");
        assert_eq!(
            partes_do_rascunho(&estragada),
            vec![ParteDoCampo::Texto("absem par".into())]
        );
        // O U+FFFC digitado no texto não vira marca.
        let digitado = rascunho_do_campo(&[ParteDoCampo::Texto(format!("x{MARCA}y"))]);
        assert_eq!(partes_do_rascunho(&digitado), vec![ParteDoCampo::Texto("xy".into())]);
    }
}
