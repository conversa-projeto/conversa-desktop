//! A gravação atômica: o conteúdo vai para um temporário ao lado, vai ao disco (`sync_all`) e só então
//! toma o lugar do arquivo (renomear). Uma gravação interrompida deixa o arquivo como estava; o
//! temporário que sobrar é ignorado na leitura e trocado na próxima gravação.

use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// O temporário de `caminho`: o mesmo nome com `.tmp` no fim, na mesma pasta (renomear entre pastas
/// de volumes diferentes não seria atômico).
pub(crate) fn temporario(caminho: &Path) -> PathBuf {
    let mut nome = caminho.file_name().map(OsString::from).unwrap_or_default();
    nome.push(".tmp");
    caminho.with_file_name(nome)
}

/// Grava `conteudo` em `caminho` de forma atômica, criando a pasta.
pub(crate) fn gravar_atomico(caminho: &Path, conteudo: &[u8]) -> io::Result<()> {
    gravar_atomico_com(caminho, |arquivo| arquivo.write_all(conteudo))
}

/// O mesmo, com quem escreve recebido de fora (os testes interrompem no meio).
pub(crate) fn gravar_atomico_com(caminho: &Path, escrever: impl FnOnce(&mut File) -> io::Result<()>) -> io::Result<()> {
    if let Some(pasta) = caminho.parent()
        && !pasta.as_os_str().is_empty()
    {
        fs::create_dir_all(pasta)?;
    }
    let temporario = temporario(caminho);
    let resultado = (|| {
        let mut arquivo = File::create(&temporario)?;
        escrever(&mut arquivo)?;
        arquivo.sync_all()
    })();
    if let Err(e) = resultado {
        // O arquivo de verdade não foi tocado; o temporário pela metade sai.
        let _ = fs::remove_file(&temporario);
        return Err(e);
    }
    // No Windows, o `rename` troca o arquivo existente (`MoveFileExW` com `REPLACE_EXISTING`).
    fs::rename(&temporario, caminho)
}

/// Lê o arquivo; ausente é `None`.
pub(crate) fn ler_se_existir(caminho: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::read(caminho) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// Apaga o arquivo (e o temporário que tiver sobrado); ausente não é erro.
pub(crate) fn apagar(caminho: &Path) -> io::Result<()> {
    let _ = fs::remove_file(temporario(caminho));
    match fs::remove_file(caminho) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn grava_cria_a_pasta_e_troca_o_arquivo() {
        let pasta = tempfile::tempdir().expect("pasta");
        let caminho = pasta.path().join("Conversa").join("preferencias.json");
        gravar_atomico(&caminho, b"um").expect("gravar");
        gravar_atomico(&caminho, b"dois").expect("gravar de novo");
        assert_eq!(fs::read(&caminho).expect("ler"), b"dois");
        assert!(!temporario(&caminho).exists());
        assert_eq!(
            temporario(&caminho).file_name().and_then(|n| n.to_str()),
            Some("preferencias.json.tmp")
        );
    }

    #[test]
    fn a_gravacao_interrompida_nao_mexe_no_arquivo() {
        let pasta = tempfile::tempdir().expect("pasta");
        let caminho = pasta.path().join("preferencias.json");
        gravar_atomico(&caminho, br#"{"tema":"escuro"}"#).expect("gravar");

        let erro = gravar_atomico_com(&caminho, |arquivo| {
            arquivo.write_all(br#"{"tema":"cl"#)?;
            Err(io::Error::other("a energia acabou"))
        })
        .expect_err("interrompida");
        assert_eq!(erro.to_string(), "a energia acabou");
        assert_eq!(fs::read(&caminho).expect("ler"), br#"{"tema":"escuro"}"#);
        assert!(!temporario(&caminho).exists());
    }

    #[test]
    fn o_temporario_que_sobrou_nao_atrapalha() {
        let pasta = tempfile::tempdir().expect("pasta");
        let caminho = pasta.path().join("sessao.dat");
        // Um processo morto no meio da gravação deixou o temporário pela metade.
        fs::write(temporario(&caminho), b"pela met").expect("sobra");
        assert_eq!(ler_se_existir(&caminho).expect("ler"), None);
        gravar_atomico(&caminho, b"inteiro").expect("gravar");
        assert_eq!(ler_se_existir(&caminho).expect("ler").as_deref(), Some(&b"inteiro"[..]));

        fs::write(temporario(&caminho), b"outra sobra").expect("sobra");
        apagar(&caminho).expect("apagar");
        assert!(!caminho.exists() && !temporario(&caminho).exists());
        apagar(&caminho).expect("apagar de novo");
    }
}
