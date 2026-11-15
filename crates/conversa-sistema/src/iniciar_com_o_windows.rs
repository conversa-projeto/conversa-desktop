//! Iniciar com o Windows (TODO 5.7, FC-615, DSK-08; o contorno da IR-21 do doc 09): o valor
//! `Conversa` em `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`, com o caminho do
//! executável **entre aspas** (o caminho pode ter espaços: `C:\Program Files\…`) e o
//! [`ARGUMENTO_MINIMIZADO`], para o app abrir na bandeja, sem janela.
//!
//! Ligar grava o valor (o de antes, de outro caminho, é trocado), desligar o apaga, e
//! [`situacao`] diz se está ligado e se aponta para este executável. Quem liga e desliga é a tela
//! das Configurações (FC-804, Etapa 8); o padrão ligado é do instalador (FC-909, Etapa 9). Tudo
//! pelas [`ChavesDoUsuario`]: nos testes, um falso (nenhum teste escreve no registro).

use std::fmt;
use std::path::Path;

use crate::chaves_do_usuario::{ChavesDoUsuario, ErroDasChaves};

/// A chave do "iniciar com o Windows" do usuário (relativa ao `HKEY_CURRENT_USER`).
pub const CHAVE_DO_INICIAR: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";

/// O nome do valor do Conversa nela.
pub const NOME_NO_INICIAR: &str = "Conversa";

/// O argumento que abre o app só na bandeja, sem janela (o do iniciar com o Windows).
pub const ARGUMENTO_MINIMIZADO: &str = "--minimizado";

/// Por que o iniciar com o Windows não mudou.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroDoIniciar {
    /// O caminho do executável não serve: vazio, relativo ou com aspas (o Windows não aceita aspas
    /// em nome de arquivo; com elas, o comando sairia quebrado).
    CaminhoInvalido,
    /// O registro recusou.
    Registro(ErroDasChaves),
}

impl fmt::Display for ErroDoIniciar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CaminhoInvalido => f.write_str("o caminho do executável não serve para o iniciar com o Windows"),
            Self::Registro(erro) => erro.fmt(f),
        }
    }
}

impl std::error::Error for ErroDoIniciar {}

impl From<ErroDasChaves> for ErroDoIniciar {
    fn from(erro: ErroDasChaves) -> Self {
        Self::Registro(erro)
    }
}

/// Como está o iniciar com o Windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SituacaoDoIniciar {
    /// Sem o valor: o Conversa não abre com o Windows.
    Desligado,
    /// Ligado, abrindo este executável na bandeja.
    Ligado,
    /// Ligado, mas com outro comando (outro caminho, de uma instalação antiga ou de outra pasta,
    /// ou sem o [`ARGUMENTO_MINIMIZADO`]): ligar de novo o acerta.
    LigadoComOutroComando,
}

impl SituacaoDoIniciar {
    /// O Conversa abre com o Windows (com este executável ou com outro).
    pub fn ligado(self) -> bool {
        self != Self::Desligado
    }
}

/// O comando do valor: `"<exe>" --minimizado`. `None` se o caminho não serve (vazio, relativo ou com
/// aspas).
pub fn comando(exe: &Path) -> Option<String> {
    let caminho = caminho_que_serve(exe)?;
    Some(format!("\"{caminho}\" {ARGUMENTO_MINIMIZADO}"))
}

/// O caminho do `exe` para ir entre aspas num comando do registro (este e o do protocolo, 5.8):
/// `None` se vazio, relativo ou com aspas.
pub(crate) fn caminho_que_serve(exe: &Path) -> Option<&str> {
    let caminho = exe.to_str()?;
    if caminho.trim().is_empty() || caminho.contains('"') || !exe.is_absolute() {
        return None;
    }
    Some(caminho)
}

/// Liga (`true`) ou desliga o iniciar com o Windows para o executável `exe`.
pub fn definir(chaves: &dyn ChavesDoUsuario, exe: &Path, ligar: bool) -> Result<(), ErroDoIniciar> {
    if !ligar {
        chaves.apagar_valor(CHAVE_DO_INICIAR, NOME_NO_INICIAR)?;
        tracing::info!("o iniciar com o Windows foi desligado");
        return Ok(());
    }
    let comando = comando(exe).ok_or(ErroDoIniciar::CaminhoInvalido)?;
    chaves.gravar(CHAVE_DO_INICIAR, NOME_NO_INICIAR, &comando)?;
    tracing::info!("o iniciar com o Windows foi ligado (na bandeja, sem janela)");
    Ok(())
}

/// Se o iniciar com o Windows está ligado, e se com o comando deste `exe`.
pub fn situacao(chaves: &dyn ChavesDoUsuario, exe: &Path) -> Result<SituacaoDoIniciar, ErroDasChaves> {
    let gravado = chaves.ler(CHAVE_DO_INICIAR, NOME_NO_INICIAR)?;
    Ok(match gravado {
        None => SituacaoDoIniciar::Desligado,
        Some(valor) if comando(exe).is_some_and(|esperado| mesmo_comando(&valor, &esperado)) => {
            SituacaoDoIniciar::Ligado
        }
        Some(_) => SituacaoDoIniciar::LigadoComOutroComando,
    })
}

/// O caminho do Windows não diferencia maiúsculas (`C:\Program Files` = `c:\program files`).
pub(crate) fn mesmo_comando(gravado: &str, esperado: &str) -> bool {
    gravado.trim().to_lowercase() == esperado.to_lowercase()
}

// Os caminhos dos testes são do Windows (`C:\…` só é absoluto lá).
#[cfg(all(test, windows))]
mod testes {
    use std::path::PathBuf;

    use super::*;
    use crate::chaves_do_usuario::falso::ChavesNaMemoria;

    fn exe() -> PathBuf {
        PathBuf::from("C:\\Program Files\\Conversa\\conversa.exe")
    }

    #[test]
    fn o_valor_gravado_tem_o_caminho_entre_aspas_e_o_minimizado() {
        let chaves = ChavesNaMemoria::default();
        definir(&chaves, &exe(), true).expect("ligou");
        assert_eq!(
            chaves.todos(),
            [(
                "software\\microsoft\\windows\\currentversion\\run".to_string(),
                "conversa".to_string(),
                "\"C:\\Program Files\\Conversa\\conversa.exe\" --minimizado".to_string(),
            )],
            "só o valor do Conversa, na chave Run do usuário"
        );
        assert_eq!(situacao(&chaves, &exe()), Ok(SituacaoDoIniciar::Ligado));
    }

    #[test]
    fn ligar_e_desligar() {
        let chaves = ChavesNaMemoria::default();
        assert_eq!(situacao(&chaves, &exe()), Ok(SituacaoDoIniciar::Desligado));
        assert!(!situacao(&chaves, &exe()).expect("leu").ligado());

        definir(&chaves, &exe(), true).expect("ligou");
        assert!(situacao(&chaves, &exe()).expect("leu").ligado());
        // Ligar de novo não duplica nada.
        definir(&chaves, &exe(), true).expect("ligou de novo");
        assert_eq!(chaves.todos().len(), 1);

        definir(&chaves, &exe(), false).expect("desligou");
        assert_eq!(situacao(&chaves, &exe()), Ok(SituacaoDoIniciar::Desligado));
        assert!(chaves.todos().is_empty(), "desligar apaga o valor");
        // Desligar o que já está desligado não é erro.
        definir(&chaves, &exe(), false).expect("desligou de novo");
    }

    #[test]
    fn outro_caminho_conta_como_ligado_e_ligar_o_acerta() {
        let chaves = ChavesNaMemoria::default();
        chaves
            .gravar(
                CHAVE_DO_INICIAR,
                NOME_NO_INICIAR,
                "\"D:\\Antigo\\conversa.exe\" --minimizado",
            )
            .expect("gravou");
        assert_eq!(situacao(&chaves, &exe()), Ok(SituacaoDoIniciar::LigadoComOutroComando));
        assert!(situacao(&chaves, &exe()).expect("leu").ligado());
        // Sem o argumento também é outro comando (abriria com a janela).
        chaves
            .gravar(
                CHAVE_DO_INICIAR,
                NOME_NO_INICIAR,
                "\"C:\\Program Files\\Conversa\\conversa.exe\"",
            )
            .expect("gravou");
        assert_eq!(situacao(&chaves, &exe()), Ok(SituacaoDoIniciar::LigadoComOutroComando));
        definir(&chaves, &exe(), true).expect("ligou");
        assert_eq!(situacao(&chaves, &exe()), Ok(SituacaoDoIniciar::Ligado));
        // O Windows não diferencia maiúsculas no caminho.
        let em_minusculas = PathBuf::from("c:\\program files\\conversa\\CONVERSA.EXE");
        assert_eq!(situacao(&chaves, &em_minusculas), Ok(SituacaoDoIniciar::Ligado));
    }

    #[test]
    fn o_caminho_que_nao_serve_nao_vai_ao_registro() {
        let chaves = ChavesNaMemoria::default();
        for ruim in ["", "conversa.exe", "C:\\Conversa\\con\"versa.exe"] {
            assert_eq!(comando(Path::new(ruim)), None, "{ruim:?}");
            assert_eq!(
                definir(&chaves, Path::new(ruim), true),
                Err(ErroDoIniciar::CaminhoInvalido),
                "{ruim:?}"
            );
        }
        assert!(chaves.todos().is_empty());
        // Desligar não precisa do caminho.
        assert_eq!(definir(&chaves, Path::new(""), false), Ok(()));
    }

    #[test]
    fn a_recusa_do_registro_volta_como_erro() {
        let chaves = ChavesNaMemoria::default();
        *chaves.recusar.lock().expect("trava") = true;
        assert!(matches!(
            definir(&chaves, &exe(), true),
            Err(ErroDoIniciar::Registro(ErroDasChaves { codigo: 5, .. }))
        ));
        assert!(matches!(
            definir(&chaves, &exe(), false),
            Err(ErroDoIniciar::Registro(_))
        ));
    }
}
