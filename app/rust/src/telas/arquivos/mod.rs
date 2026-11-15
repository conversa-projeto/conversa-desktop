//! O "Baixar", o "Salvar como" e o "Abrir" dos arquivos das mensagens (TODO 4.10, FC-407, ANX-09,
//! DSK-31; W `MessageList.vue` `baixarAnexo` e `useAttachments.ts` `abrirAnexo`; K
//! `DownloadsRepositorio.kt`, `LinhaArquivo` e os eventos `Salvo`/`DownloadFalhou`): as regras e os
//! textos, sem os componentes (a ligação está no [`ligacao`]).
//!
//! - **Baixar:** o anexo vem do cache (4.5; baixa se ainda não está) e é **copiado** para a
//!   `Downloads\Conversa` com a marca da internet e o nome sanitizado
//!   ([`conversa_sistema::arquivos::salvar_copia`]); o aviso "Arquivo salvo" oferece o "Abrir" e o
//!   "Abrir pasta" (o "Salvo em Downloads" com o "Abrir" do Kotlin).
//! - **Salvar como…:** o diálogo do sistema, com o nome sanitizado, na pasta do Conversa.
//! - **Abrir** (o PDF, o HTML e os do Office, como o web): o PDF abre no visualizador do app (4.18),
//!   com o arquivo do cache e o "Baixar" da linha; o HTML (4.21, ANX-07, doc 03 §7.12) e os do
//!   Office abrem no programa do sistema (o HTML, no navegador padrão) pela cópia para abrir, um
//!   arquivo temporário do cache: nada vai para a pasta `Downloads`, e o programa recebe só o
//!   caminho do arquivo, sem o endereço do servidor, o token nem cookie nenhum (o app não tem
//!   cookies; o navegador abre o `file://` numa origem só do arquivo, como o `iframe` sem o
//!   `allow-same-origin` do web). A cópia sempre termina na extensão do tipo, que não roda nada: o
//!   `relatorio.hta` com a extensão `html` abre como `relatorio.hta.html`, no navegador, sem a
//!   confirmação do tipo perigoso. O que não abre tem o texto do visualizador do web
//!   ([`texto_de_nao_abriu`]).
//! - **O tipo perigoso** ([`extensao_perigosa`]: o que roda ou instala algo) pede confirmação antes
//!   de salvar, e o aviso de salvo não oferece o "Abrir".
//! - **A falha** é o "Não foi possível baixar" do web, com o motivo para a pessoa
//!   ([`texto_do_erro`]); o técnico vai ao registro, sem o nome nem o identificador.
//! - **A cópia para abrir** ([`copia_para_abrir`]: o vídeo da 4.11, o PDF da 4.18, o HTML e os do
//!   Office) fica em `cache\abertos`, com o nome terminado na extensão do tipo
//!   ([`nome_para_abrir`]) e a mesma marca da internet do "Baixar".

pub mod ligacao;

use std::io;
use std::path::{Path, PathBuf};

use conversa_dados::{CacheDeAnexos, ErroDownload};
use conversa_modelo::caminho_de_anexo::{extensao_perigosa, nome_de_arquivo_seguro};
use conversa_sistema::arquivos::{marca_da_internet, marcar_como_da_internet};

use crate::componentes::dialogos::Confirmacao;
use crate::mensagens;
use crate::telas::chat::midia::TipoDoArquivo;

/// Por que o arquivo não foi salvo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroAoSalvar {
    /// O app está sem a pasta `Downloads` (o sistema não a deu).
    SemPasta,
    /// O anexo não veio do servidor (ou do cache).
    Download(ErroDownload),
    /// A cópia não foi gravada (a permissão, o disco cheio, o nome repetido demais).
    Gravar(io::ErrorKind),
}

impl ErroAoSalvar {
    /// Para o registro, sem o nome do arquivo, o caminho nem o identificador.
    pub fn para_registro(&self) -> String {
        match self {
            Self::SemPasta => "SemPasta".into(),
            Self::Download(erro) => format!("Download: {}", erro.para_registro()),
            Self::Gravar(tipo) => format!("Gravar: {tipo:?}"),
        }
    }
}

/// O título do aviso de falha (o do web).
pub fn titulo_do_erro() -> String {
    aylis::tr("Não foi possível baixar")
}

/// O texto do aviso de falha para a pessoa, com `endereco` (o nome do servidor) no da API.
pub fn texto_do_erro(erro: &ErroAoSalvar, endereco: &str) -> String {
    match erro {
        ErroAoSalvar::SemPasta => aylis::tr("A pasta Downloads não foi encontrada neste computador."),
        ErroAoSalvar::Gravar(io::ErrorKind::PermissionDenied) => {
            aylis::tr("O Conversa não tem permissão para gravar nessa pasta.")
        }
        ErroAoSalvar::Gravar(_) => aylis::tr("O arquivo não pôde ser gravado. Confira o espaço no disco."),
        ErroAoSalvar::Download(erro) => match erro {
            ErroDownload::Url(erro) | ErroDownload::Baixar(erro) => mensagens::erro_api(erro, endereco),
            ErroDownload::IdentificadorInvalido => aylis::tr("Este anexo não pode ser baixado."),
            ErroDownload::Corrompido => aylis::tr("O arquivo que chegou não é o que foi enviado. Tente de novo."),
            ErroDownload::Disco(_) => {
                aylis::tr("O anexo não pôde ser guardado no computador. Confira o espaço no disco.")
            }
            ErroDownload::SemCache => aylis::tr("A pasta dos anexos do Conversa não está disponível."),
            ErroDownload::Cancelado => aylis::tr("O download foi interrompido. Tente de novo."),
        },
    }
}

/// A mensagem do aviso "Arquivo salvo": o nome com que ficou e a pasta.
pub fn mensagem_do_salvo(caminho: &Path) -> String {
    let nome = caminho
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let pasta = caminho.parent().map(|p| p.display().to_string()).unwrap_or_default();
    aylis::tr_with("{0} foi salvo em {1}.", &[&nome, &pasta])
}

/// O aviso de salvo oferece o "Abrir" (o tipo perigoso não: fica só o "Abrir pasta").
pub fn oferece_abrir(caminho: &Path) -> bool {
    !extensao_perigosa(&caminho.to_string_lossy())
}

/// A confirmação antes de salvar o tipo perigoso (`nome` já sanitizado).
pub fn confirmacao_do_perigoso(nome: &str) -> Confirmacao {
    Confirmacao::new(
        aylis::tr("Baixar este arquivo?"),
        aylis::tr_with(
            "{0} pode instalar programas ou mudar o computador ao ser aberto. Só baixe se você confia em quem mandou.",
            &[&nome],
        ),
    )
    .confirmar_com(aylis::tr("Baixar"))
    .perigosa()
}

/// O nome da cópia para abrir: o do servidor saneado ([`nome_de_arquivo_seguro`]) e sempre
/// terminado em `.<extensao>` (a do tipo, sem o ponto). Quem abre pelo nome (o decodificador, o
/// programa do sistema) nunca recebe outra: o vídeo com o nome `jogo.exe` abre como
/// `jogo.exe.mp4`, no player.
pub fn nome_para_abrir(nome: &str, extensao: &str) -> String {
    let fim = format!(".{}", extensao.trim().trim_start_matches('.'));
    let seguro = nome_de_arquivo_seguro(nome);
    if seguro.to_lowercase().ends_with(&fim.to_lowercase()) {
        seguro
    } else {
        nome_de_arquivo_seguro(&format!("{seguro}{fim}"))
    }
}

/// A cópia do `arquivo` do cache com o `nome` (o de [`nome_para_abrir`]) em `cache\abertos`
/// ([`CacheDeAnexos::com_o_nome`]), para quem abre pelo nome, com a marca da internet do "Baixar"
/// (o `Zone.Identifier` com `ZoneId=3`, sem endereço): o programa do sistema a trata como o que
/// veio da internet. A marca que não pegou (o disco sem *streams*) não desfaz a cópia; a que já
/// está fica. Lê e grava o disco: fora da thread da tela.
pub fn copia_para_abrir(cache: &CacheDeAnexos, arquivo: &Path, nome: &str) -> io::Result<PathBuf> {
    let copia = cache.com_o_nome(arquivo, nome)?;
    if marca_da_internet(&copia).is_none()
        && let Err(erro) = marcar_como_da_internet(&copia)
    {
        tracing::warn!(tipo = ?erro.kind(), "a cópia para abrir ficou sem a marca da internet");
    }
    Ok(copia)
}

/// O texto do aviso do "Abrir" que o programa do sistema não abriu: o do visualizador do web
/// para o tipo (o `VisualizadorHtml`, o `VisualizadorOffice`).
pub fn texto_de_nao_abriu(tipo: TipoDoArquivo) -> String {
    match tipo {
        TipoDoArquivo::Html => aylis::tr("Não foi possível abrir o HTML. Tente baixar o arquivo."),
        TipoDoArquivo::Pdf => aylis::tr("Não foi possível abrir o PDF. Tente baixar o arquivo."),
        TipoDoArquivo::Office | TipoDoArquivo::Video | TipoDoArquivo::Outro => {
            aylis::tr("Não foi possível abrir o arquivo. Tente baixar.")
        }
    }
}

/// O ícone da linha do arquivo pelo tipo (W o ícone de documento; K `iconeDoArquivo`).
pub fn icone_do_arquivo(tipo: TipoDoArquivo) -> &'static str {
    match tipo {
        TipoDoArquivo::Pdf => "material:picture_as_pdf",
        TipoDoArquivo::Html | TipoDoArquivo::Office => "material:description",
        TipoDoArquivo::Video => "material:play_circle",
        TipoDoArquivo::Outro => "material:draft",
    }
}

#[cfg(test)]
mod testes {
    use std::path::PathBuf;

    use conversa_rede::ErroApi;

    use super::*;

    #[test]
    fn cada_falha_tem_o_seu_texto_sem_o_motivo_tecnico() {
        let erros = [
            ErroAoSalvar::SemPasta,
            ErroAoSalvar::Gravar(io::ErrorKind::PermissionDenied),
            ErroAoSalvar::Gravar(io::ErrorKind::StorageFull),
            ErroAoSalvar::Download(ErroDownload::IdentificadorInvalido),
            ErroAoSalvar::Download(ErroDownload::Corrompido),
            ErroAoSalvar::Download(ErroDownload::Disco("os error 112".into())),
            ErroAoSalvar::Download(ErroDownload::SemCache),
            ErroAoSalvar::Download(ErroDownload::Cancelado),
            ErroAoSalvar::Download(ErroDownload::Baixar(ErroApi::SemConexao {
                motivo: "connection refused".into(),
            })),
        ];
        let mut textos = std::collections::BTreeSet::new();
        for erro in &erros {
            let texto = texto_do_erro(erro, "conversa.exemplo");
            assert!(!texto.is_empty(), "{erro:?}");
            assert!(
                !texto.contains("112") && !texto.contains("refused"),
                "{erro:?}: {texto}"
            );
            textos.insert(texto);
        }
        assert_eq!(textos.len(), erros.len(), "dois erros com o mesmo texto: {textos:#?}");
        assert_eq!(titulo_do_erro(), "Não foi possível baixar");
    }

    #[test]
    fn o_aviso_de_salvo_diz_o_nome_e_a_pasta_e_o_perigoso_nao_abre() {
        let caminho = PathBuf::from("C:\\Users\\ana\\Downloads\\Conversa\\relatorio (1).pdf");
        let mensagem = mensagem_do_salvo(&caminho);
        assert!(mensagem.starts_with("relatorio (1).pdf foi salvo em "), "{mensagem}");
        assert!(oferece_abrir(&caminho));
        assert!(!oferece_abrir(Path::new("C:\\x\\instalador.exe")));
        let confirmacao = confirmacao_do_perigoso("instalador.exe");
        assert!(confirmacao.perigo);
        assert_eq!(confirmacao.confirmar, "Baixar");
        assert!(confirmacao.mensagem.contains("instalador.exe"));
    }

    #[test]
    fn o_nome_para_abrir_e_saneado_e_termina_na_extensao_do_tipo() {
        assert_eq!(nome_para_abrir("jogo.mp4", "mp4"), "jogo.mp4");
        assert_eq!(nome_para_abrir("Jogo.MP4", "mp4"), "Jogo.MP4");
        assert_eq!(nome_para_abrir("camera", ".webm"), "camera.webm");
        assert_eq!(nome_para_abrir("jogo.exe", "mp4"), "jogo.exe.mp4");
        assert_eq!(nome_para_abrir("..\\..\\gol: final.mov", "mov"), "gol_ final.mov");
        assert_eq!(nome_para_abrir("", "mp4"), "arquivo.mp4");
        assert_eq!(nome_para_abrir("CON", "mp4"), "_CON.mp4");
        let longo = format!("{}.mp4", "a".repeat(300));
        let aberto = nome_para_abrir(&longo, "mp4");
        assert!(aberto.ends_with(".mp4") && aberto.chars().count() <= 150, "{aberto}");
    }

    #[test]
    fn o_que_nao_abre_tem_o_texto_do_visualizador_do_web() {
        assert_eq!(
            texto_de_nao_abriu(TipoDoArquivo::Html),
            "Não foi possível abrir o HTML. Tente baixar o arquivo."
        );
        assert_eq!(
            texto_de_nao_abriu(TipoDoArquivo::Office),
            "Não foi possível abrir o arquivo. Tente baixar."
        );
        assert_eq!(
            texto_de_nao_abriu(TipoDoArquivo::Pdf),
            "Não foi possível abrir o PDF. Tente baixar o arquivo."
        );
    }

    #[test]
    fn cada_tipo_tem_o_seu_icone() {
        assert_eq!(icone_do_arquivo(TipoDoArquivo::Pdf), "material:picture_as_pdf");
        assert_eq!(icone_do_arquivo(TipoDoArquivo::Outro), "material:draft");
        assert_ne!(
            icone_do_arquivo(TipoDoArquivo::Video),
            icone_do_arquivo(TipoDoArquivo::Outro)
        );
    }
}
