//! Os anexos que a pessoa manda (Etapa 4; ≈ K `core/data` `anexos/`): o arquivo do computador
//! escolhido para uma mensagem ([`AnexoLocal`], com o tipo pelo conteúdo, TODO 4.4).

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use conversa_modelo::mensagem::TipoConteudo;
use conversa_modelo::tipo_de_anexo::{LIMITE_DA_EXTENSAO, TAMANHO_DA_CABECA, TipoDoArquivo, classificar_arquivo};

/// O máximo da coluna `nome` do anexo no servidor (`varchar(255)`, doc 01 §8.1).
pub const LIMITE_DO_NOME: usize = 255;

/// Um arquivo do computador pronto para entrar numa mensagem (≈ K `AnexoLocal` do
/// `FontesArquivo.kt`): onde está, o nome que vai ao servidor, o tamanho e o que ele é.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnexoLocal {
    /// De onde o envio lê.
    pub caminho: PathBuf,
    /// O nome do `PUT /anexo` e da bolha: o do arquivo, pelo [`nome_seguro`].
    pub nome: String,
    pub tamanho: u64,
    /// Imagem (2), arquivo (3, o vídeo inclusive), áudio (4) ou gravação (5).
    pub tipo: TipoConteudo,
    /// A extensão do `PUT /anexo` (vazia: sem extensão), pelo conteúdo (`conversa-modelo`
    /// `tipo_de_anexo`).
    pub extensao: String,
    pub mime: &'static str,
}

impl AnexoLocal {
    /// Lê o tamanho e o começo do arquivo em `caminho` e diz o que ele é (TODO 4.4): a gravação do
    /// microfone (`gravacao`) é sempre 5; o resto, pela assinatura do conteúdo e, sem ela, pela
    /// extensão. Só os primeiros 64 KiB são lidos. É disco: fora da thread da tela.
    pub fn descrever(caminho: &Path, gravacao: bool) -> io::Result<AnexoLocal> {
        let dados = fs::metadata(caminho)?;
        if !dados.is_file() {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "não é um arquivo"));
        }
        let mut cabeca = Vec::with_capacity(TAMANHO_DA_CABECA.min(usize::try_from(dados.len()).unwrap_or(usize::MAX)));
        File::open(caminho)?
            .take(TAMANHO_DA_CABECA as u64)
            .read_to_end(&mut cabeca)?;
        let nome = nome_seguro(&caminho.file_name().map(|n| n.to_string_lossy()).unwrap_or_default());
        let TipoDoArquivo { tipo, extensao, mime } = classificar_arquivo(&nome, &cabeca, gravacao);
        Ok(AnexoLocal {
            caminho: caminho.to_path_buf(),
            nome,
            tamanho: dados.len(),
            tipo,
            extensao,
            mime,
        })
    }

    /// Quem recebe mostra como vídeo (o arquivo com a extensão de vídeo).
    pub fn eh_video(&self) -> bool {
        TipoDoArquivo {
            tipo: self.tipo,
            extensao: self.extensao.clone(),
            mime: self.mime,
        }
        .eh_video()
    }
}

/// Só o nome do arquivo (≈ K `nomeSeguro`): sem a pasta, sem caracteres de controle nem `:`, nunca
/// vazio, `.` ou `..` (vira "arquivo"), e com até [`LIMITE_DO_NOME`] caracteres, guardando a
/// extensão.
pub fn nome_seguro(nome: &str) -> String {
    let arquivo = nome.rsplit(['/', '\\']).next().unwrap_or(nome);
    let limpo: String = arquivo.chars().filter(|c| !c.is_control() && *c != ':').collect();
    let limpo = limpo.trim();
    if limpo.is_empty() || limpo.chars().all(|c| c == '.') {
        return "arquivo".to_owned();
    }
    if limpo.chars().count() <= LIMITE_DO_NOME {
        return limpo.to_owned();
    }
    let (radical, extensao) = match limpo.rsplit_once('.') {
        Some((radical, extensao)) if !radical.is_empty() && extensao.chars().count() <= LIMITE_DA_EXTENSAO => {
            (radical, Some(extensao))
        }
        _ => (limpo, None),
    };
    let cabe = LIMITE_DO_NOME - extensao.map_or(0, |e| e.chars().count() + 1);
    let mut curto: String = radical.chars().take(cabe).collect::<String>().trim_end().to_owned();
    if let Some(extensao) = extensao {
        curto.push('.');
        curto.push_str(extensao);
    }
    curto
}

#[cfg(test)]
mod testes {
    use super::*;

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01";

    #[test]
    fn descreve_o_arquivo_pelo_conteudo() {
        let pasta = tempfile::tempdir().expect("pasta temporária");
        let caminho = pasta.path().join("foto.txt");
        fs::write(&caminho, PNG).expect("grava");
        let anexo = AnexoLocal::descrever(&caminho, false).expect("descreve");
        assert_eq!(
            anexo,
            AnexoLocal {
                caminho: caminho.clone(),
                nome: "foto.txt".into(),
                tamanho: PNG.len() as u64,
                tipo: TipoConteudo::Imagem,
                extensao: "png".into(),
                mime: "image/png",
            }
        );
        let gravacao = pasta.path().join("gravacao.ogg");
        fs::write(&gravacao, b"OggS\0\x02").expect("grava");
        assert_eq!(
            AnexoLocal::descrever(&gravacao, true).expect("descreve").tipo,
            TipoConteudo::GravacaoAudio
        );
    }

    #[test]
    fn o_arquivo_grande_tem_o_tamanho_todo_e_o_tipo_pelo_comeco() {
        let pasta = tempfile::tempdir().expect("pasta temporária");
        let caminho = pasta.path().join("filme.bin");
        let mut conteudo = b"\0\0\0\x18ftypisom\0\0\0\0isomiso2".to_vec();
        conteudo.resize(3 * TAMANHO_DA_CABECA + 7, 0);
        fs::write(&caminho, &conteudo).expect("grava");
        let anexo = AnexoLocal::descrever(&caminho, false).expect("descreve");
        assert_eq!(anexo.tamanho, conteudo.len() as u64);
        assert_eq!((anexo.tipo, anexo.extensao.as_str()), (TipoConteudo::Arquivo, "mp4"));
        assert!(anexo.eh_video());
    }

    #[test]
    fn pasta_e_arquivo_que_nao_existe_nao_sao_anexo() {
        let pasta = tempfile::tempdir().expect("pasta temporária");
        let erro = AnexoLocal::descrever(pasta.path(), false).expect_err("pasta");
        assert_eq!(erro.kind(), io::ErrorKind::InvalidInput);
        assert!(AnexoLocal::descrever(&pasta.path().join("sumiu.pdf"), false).is_err());
    }

    #[test]
    fn o_nome_seguro_nunca_sai_da_pasta() {
        assert_eq!(nome_seguro("../../segredo.txt"), "segredo.txt");
        assert_eq!(nome_seguro("C:\\Windows\\a.exe"), "a.exe");
        assert_eq!(nome_seguro(".."), "arquivo");
        assert_eq!(nome_seguro("."), "arquivo");
        assert_eq!(nome_seguro("  "), "arquivo");
        assert_eq!(nome_seguro("nota\u{0}fiscal.pdf"), "notafiscal.pdf");
        assert_eq!(nome_seguro("a:b.txt"), "ab.txt");
        assert_eq!(nome_seguro(".bashrc"), ".bashrc");
        assert_eq!(nome_seguro("Relatório de março.docx"), "Relatório de março.docx");
    }

    #[test]
    fn o_nome_comprido_encurta_e_guarda_a_extensao() {
        let comprido = format!("{}.pdf", "ã".repeat(400));
        let curto = nome_seguro(&comprido);
        assert_eq!(curto.chars().count(), LIMITE_DO_NOME);
        assert!(curto.ends_with("ãã.pdf"), "{curto}");
        let sem_extensao = "b".repeat(300);
        assert_eq!(nome_seguro(&sem_extensao), "b".repeat(LIMITE_DO_NOME));
        // A "extensão" comprida demais não é extensão: corta no fim.
        let falsa = format!("a.{}", "c".repeat(300));
        assert_eq!(nome_seguro(&falsa).chars().count(), LIMITE_DO_NOME);
    }
}
