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
//!   com o arquivo do cache e o "Baixar" da linha; o HTML e os do Office salvam na pasta e abrem no
//!   programa do sistema.
//! - **O tipo perigoso** ([`extensao_perigosa`]: o que roda ou instala algo) pede confirmação antes
//!   de salvar, e o aviso de salvo não oferece o "Abrir".
//! - **A falha** é o "Não foi possível baixar" do web, com o motivo para a pessoa
//!   ([`texto_do_erro`]); o técnico vai ao registro, sem o nome nem o identificador.

pub mod ligacao;

use std::io;
use std::path::Path;

use conversa_dados::ErroDownload;
use conversa_modelo::caminho_de_anexo::extensao_perigosa;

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
    fn cada_tipo_tem_o_seu_icone() {
        assert_eq!(icone_do_arquivo(TipoDoArquivo::Pdf), "material:picture_as_pdf");
        assert_eq!(icone_do_arquivo(TipoDoArquivo::Outro), "material:draft");
        assert_ne!(
            icone_do_arquivo(TipoDoArquivo::Video),
            icone_do_arquivo(TipoDoArquivo::Outro)
        );
    }
}
