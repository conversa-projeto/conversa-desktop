//! O "Baixar" e o "Salvar como" dos anexos (TODO 4.10, FC-407, ANX-09, DSK-31; doc 07 §3.5; K
//! `DownloadsRepositorio.kt`): o arquivo do cache é **copiado** (nunca movido: o cache continua
//! com o original) para a pasta `Downloads\Conversa` ou para onde a pessoa escolheu, e a cópia
//! ganha a marca da internet (o *stream* `Zone.Identifier`, com a zona 3): o Windows e o Office
//! tratam o arquivo como baixado (o SmartScreen, o modo protegido).
//!
//! - **A pasta:** a `Downloads` do Windows (a pasta conhecida, que a pessoa pode ter mudado de
//!   lugar), com a `Conversa` dentro ([`pasta_do_conversa`]).
//! - **O nome:** o do servidor, sanitizado ([`nome_de_arquivo_seguro`]); o que já existe ganha o
//!   número, `relatorio (1).pdf` ([`nome_sem_repetir`]). O arquivo igual que já está lá é
//!   reaproveitado: baixar duas vezes não deixa duas cópias.
//! - **A cópia** vai para um arquivo criado na hora (`create_new`: nada é sobrescrito no
//!   caminho), e a que falha no meio é apagada.
//!
//! É disco: fora da thread da tela (o app chama no `spawn_blocking`).

use std::fs::{self, File, OpenOptions};
use std::io::{self, BufReader, Read};
use std::path::{Path, PathBuf};

use conversa_modelo::caminho_de_anexo::{nome_de_arquivo_seguro, nome_sem_repetir};

/// A pasta do app dentro da `Downloads`.
pub const PASTA_DO_APP: &str = "Conversa";

/// Quantos nomes com número ([`nome_sem_repetir`]) a cópia tenta antes de desistir.
const TENTATIVAS_DE_NOME: u32 = 1000;

/// O texto da marca da internet: a zona 3 (Internet), sem o endereço de onde veio (a URL
/// assinada daria o anexo a quem lesse o arquivo; S4).
pub const MARCA_DA_INTERNET: &str = "[ZoneTransfer]\r\nZoneId=3\r\n";

/// O nome do *stream* da marca da internet.
pub const STREAM_DA_MARCA: &str = "Zone.Identifier";

/// A pasta `Downloads` da pessoa (`None`: o sistema não deu).
pub fn pasta_de_downloads() -> Option<PathBuf> {
    imp::pasta_de_downloads()
}

/// A `Downloads\Conversa`, onde o "Baixar" salva (`None`: sem a `Downloads`).
pub fn pasta_do_conversa() -> Option<PathBuf> {
    pasta_de_downloads().map(|pasta| pasta.join(PASTA_DO_APP))
}

/// Copia `origem` (o arquivo do cache) para a `pasta` com o `nome` sanitizado, sem repetir o nome
/// de outro arquivo, e põe a marca da internet. O arquivo igual que já está lá com esse nome (ou
/// com um dos números) é reaproveitado. Devolve o caminho da cópia.
pub fn salvar_copia(origem: &Path, pasta: &Path, nome: &str) -> io::Result<PathBuf> {
    fs::create_dir_all(pasta)?;
    let seguro = nome_de_arquivo_seguro(nome);
    for vez in 0..TENTATIVAS_DE_NOME {
        let destino = pasta.join(nome_sem_repetir(&seguro, vez));
        match OpenOptions::new().write(true).create_new(true).open(&destino) {
            Ok(arquivo) => {
                copiar_para(origem, arquivo, &destino)?;
                marcar(&destino);
                return Ok(destino);
            }
            Err(erro) if erro.kind() == io::ErrorKind::AlreadyExists => {
                if mesmo_conteudo(origem, &destino)? {
                    marcar(&destino);
                    return Ok(destino);
                }
            }
            Err(erro) => return Err(erro),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "a pasta já tem arquivos demais com esse nome",
    ))
}

/// Copia `origem` para o `destino` que a pessoa escolheu no "Salvar como" (o diálogo do sistema
/// já perguntou se substitui), passando por um temporário na mesma pasta: o arquivo de antes só
/// sai quando a cópia terminou. Põe a marca da internet.
pub fn salvar_copia_em(origem: &Path, destino: &Path) -> io::Result<()> {
    let pasta = destino
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "o destino não tem pasta"))?;
    let nome = destino
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "o destino não tem nome"))?;
    for vez in 0..TENTATIVAS_DE_NOME {
        let mut parcial = nome.to_os_string();
        parcial.push(format!(".{vez}.parcial"));
        let parcial = pasta.join(parcial);
        match OpenOptions::new().write(true).create_new(true).open(&parcial) {
            Ok(arquivo) => {
                copiar_para(origem, arquivo, &parcial)?;
                if let Err(erro) = fs::rename(&parcial, destino) {
                    let _ = fs::remove_file(&parcial);
                    return Err(erro);
                }
                marcar(destino);
                return Ok(());
            }
            Err(erro) if erro.kind() == io::ErrorKind::AlreadyExists => {}
            Err(erro) => return Err(erro),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "não deu para criar o temporário",
    ))
}

/// Põe a marca da internet em `caminho` (o *stream* [`STREAM_DA_MARCA`] com a
/// [`MARCA_DA_INTERNET`]). Fora do Windows, nada.
pub fn marcar_como_da_internet(caminho: &Path) -> io::Result<()> {
    imp::marcar_como_da_internet(caminho)
}

/// A marca da internet de `caminho`, se tem (`None`: sem a marca, ou fora do Windows).
pub fn marca_da_internet(caminho: &Path) -> Option<String> {
    imp::marca_da_internet(caminho)
}

/// A marca que não pegou (o disco sem *streams*, como o FAT de um *pendrive*) não desfaz a cópia:
/// fica no registro, como no navegador.
fn marcar(caminho: &Path) {
    if let Err(erro) = marcar_como_da_internet(caminho) {
        tracing::warn!(tipo = ?erro.kind(), "o arquivo salvo ficou sem a marca da internet");
    }
}

/// Copia `origem` para o `arquivo` recém-criado em `caminho`; se falhar, apaga o `caminho`.
fn copiar_para(origem: &Path, mut arquivo: File, caminho: &Path) -> io::Result<()> {
    let resultado = File::open(origem)
        .and_then(|mut entrada| io::copy(&mut entrada, &mut arquivo))
        .and_then(|_| arquivo.sync_all());
    drop(arquivo);
    if let Err(erro) = resultado {
        let _ = fs::remove_file(caminho);
        return Err(erro);
    }
    Ok(())
}

/// Os dois arquivos têm os mesmos bytes (o tamanho primeiro, depois o conteúdo).
fn mesmo_conteudo(a: &Path, b: &Path) -> io::Result<bool> {
    if fs::metadata(a)?.len() != fs::metadata(b)?.len() {
        return Ok(false);
    }
    let (mut a, mut b) = (BufReader::new(File::open(a)?), BufReader::new(File::open(b)?));
    let (mut pedaco_a, mut pedaco_b) = (vec![0u8; 64 * 1024], vec![0u8; 64 * 1024]);
    loop {
        let lidos = a.read(&mut pedaco_a)?;
        if lidos == 0 {
            return Ok(true);
        }
        b.read_exact(&mut pedaco_b[..lidos])?;
        if pedaco_a[..lidos] != pedaco_b[..lidos] {
            return Ok(false);
        }
    }
}

#[cfg(windows)]
mod imp {
    use std::ffi::OsString;
    use std::io;
    use std::os::windows::ffi::OsStringExt;
    use std::path::{Path, PathBuf};

    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{FOLDERID_Downloads, KNOWN_FOLDER_FLAG, SHGetKnownFolderPath};

    use super::{MARCA_DA_INTERNET, STREAM_DA_MARCA};

    pub fn pasta_de_downloads() -> Option<PathBuf> {
        // SAFETY: o texto devolvido é do COM, copiado e liberado com o `CoTaskMemFree`.
        unsafe {
            let texto = SHGetKnownFolderPath(&FOLDERID_Downloads, KNOWN_FOLDER_FLAG(0), None).ok()?;
            let copia = OsString::from_wide(texto.as_wide());
            CoTaskMemFree(Some(texto.0.cast_const().cast()));
            (!copia.is_empty()).then(|| PathBuf::from(copia))
        }
    }

    /// O caminho do *stream* da marca: `arquivo:Zone.Identifier`.
    fn caminho_da_marca(caminho: &Path) -> PathBuf {
        let mut texto = caminho.as_os_str().to_os_string();
        texto.push(":");
        texto.push(STREAM_DA_MARCA);
        PathBuf::from(texto)
    }

    pub fn marcar_como_da_internet(caminho: &Path) -> io::Result<()> {
        std::fs::write(caminho_da_marca(caminho), MARCA_DA_INTERNET)
    }

    pub fn marca_da_internet(caminho: &Path) -> Option<String> {
        std::fs::read_to_string(caminho_da_marca(caminho)).ok()
    }
}

#[cfg(not(windows))]
mod imp {
    use std::io;
    use std::path::{Path, PathBuf};

    /// Fora do Windows (D4), a `Downloads` da pasta pessoal.
    pub fn pasta_de_downloads() -> Option<PathBuf> {
        std::env::var_os("HOME").map(|casa| PathBuf::from(casa).join("Downloads"))
    }

    pub fn marcar_como_da_internet(_caminho: &Path) -> io::Result<()> {
        Ok(())
    }

    pub fn marca_da_internet(_caminho: &Path) -> Option<String> {
        None
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Uma pasta só do teste, apagada no fim.
    struct Pasta(PathBuf);

    impl Pasta {
        fn nova(nome: &str) -> Self {
            let pasta = std::env::temp_dir().join(format!("conversa-arquivos-{nome}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&pasta);
            fs::create_dir_all(&pasta).expect("a pasta do teste");
            Self(pasta)
        }
    }

    impl Drop for Pasta {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn cache(pasta: &Pasta, bytes: &[u8]) -> PathBuf {
        let caminho = pasta.0.join("cache-original");
        fs::write(&caminho, bytes).expect("o original");
        caminho
    }

    #[test]
    fn a_copia_vai_para_a_pasta_com_o_nome_seguro_e_o_cache_fica() {
        let pasta = Pasta::nova("copia");
        let origem = cache(&pasta, b"o conteudo do anexo");
        let destino = pasta.0.join("Downloads").join(PASTA_DO_APP);
        let salvo = salvar_copia(&origem, &destino, "..\\rel:atorio.pdf").expect("salvo");
        assert_eq!(salvo, destino.join("rel_atorio.pdf"), "sem subir de pasta, sem o `:`");
        assert_eq!(fs::read(&salvo).expect("a cópia"), b"o conteudo do anexo");
        assert_eq!(
            fs::read(&origem).expect("o cache"),
            b"o conteudo do anexo",
            "o cache fica"
        );
        if cfg!(windows) {
            let marca = marca_da_internet(&salvo).expect("a marca da internet");
            assert!(marca.contains("ZoneId=3"), "{marca}");
            // Só a zona: nem o endereço do anexo (a URL assinada) nem o de onde veio.
            assert_eq!(marca, MARCA_DA_INTERNET, "a marca sem a URL assinada");
            assert!(!marca.contains("Url") && !marca.contains("http"), "{marca}");
            assert!(marca_da_internet(&origem).is_none(), "o cache não ganha a marca");
        }
    }

    #[test]
    fn o_nome_que_ja_existe_ganha_o_numero_e_o_igual_e_reaproveitado() {
        let pasta = Pasta::nova("numero");
        let origem = cache(&pasta, b"versao nova");
        let destino = pasta.0.join("saida");
        fs::create_dir_all(&destino).expect("a pasta");
        fs::write(destino.join("relatorio.pdf"), b"outra coisa").expect("o que já estava");
        let salvo = salvar_copia(&origem, &destino, "relatorio.pdf").expect("salvo");
        assert_eq!(salvo, destino.join("relatorio (1).pdf"));
        assert_eq!(
            fs::read(destino.join("relatorio.pdf")).expect("o de antes"),
            b"outra coisa"
        );
        // De novo: o mesmo conteúdo já está no "(1)".
        let de_novo = salvar_copia(&origem, &destino, "relatorio.pdf").expect("salvo de novo");
        assert_eq!(de_novo, salvo, "sem outra cópia");
        assert_eq!(fs::read_dir(&destino).expect("a pasta").count(), 2);
        // Do mesmo tamanho, mas diferente: outro número.
        let mesmo_tamanho = cache(&pasta, b"versao NOVA");
        let terceiro = salvar_copia(&mesmo_tamanho, &destino, "relatorio.pdf").expect("o terceiro");
        assert_eq!(terceiro, destino.join("relatorio (2).pdf"));
    }

    #[test]
    fn o_salvar_como_troca_o_arquivo_escolhido_e_marca() {
        let pasta = Pasta::nova("como");
        let origem = cache(&pasta, b"o anexo inteiro");
        let destino = pasta.0.join("meu nome.pdf");
        fs::write(&destino, b"o antigo").expect("o que a pessoa vai substituir");
        salvar_copia_em(&origem, &destino).expect("salvo");
        assert_eq!(fs::read(&destino).expect("a cópia"), b"o anexo inteiro");
        let sobra: Vec<_> = fs::read_dir(&pasta.0)
            .expect("a pasta")
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().ends_with(".parcial"))
            .collect();
        assert!(sobra.is_empty(), "sem o temporário");
        if cfg!(windows) {
            assert!(marca_da_internet(&destino).is_some_and(|m| m.contains("ZoneId=3")));
        }
    }

    #[test]
    fn a_copia_que_falha_nao_deixa_arquivo() {
        let pasta = Pasta::nova("falha");
        let sumiu = pasta.0.join("nao-existe");
        let destino = pasta.0.join("saida");
        assert!(salvar_copia(&sumiu, &destino, "x.txt").is_err());
        assert_eq!(
            fs::read_dir(&destino).expect("a pasta").count(),
            0,
            "o arquivo vazio saiu"
        );
        assert!(salvar_copia_em(&sumiu, &destino.join("y.txt")).is_err());
        assert_eq!(fs::read_dir(&destino).expect("a pasta").count(), 0, "sem o temporário");
    }

    #[test]
    #[cfg(windows)]
    fn a_pasta_do_conversa_fica_na_downloads() {
        let pasta = pasta_do_conversa().expect("a Downloads");
        assert!(pasta.ends_with(PASTA_DO_APP));
        assert!(pasta.is_absolute());
    }
}
