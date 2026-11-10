//! O aparelho no `PATCH /dispositivo` (TODO 2.3, FC-201, AUT-04; doc 01 §7.3): o que o app diz
//! do computador a cada início de sessão. O `conversa-sistema` monta a descrição; o núcleo a
//! manda, cortada nos limites das colunas (acima deles, o servidor responde 500).

/// `dispositivo.nome`: `varchar(50)`.
pub const LIMITE_NOME: usize = 50;
/// `dispositivo.modelo`: `varchar(50)`.
pub const LIMITE_MODELO: usize = 50;
/// `dispositivo.versao_so`: `varchar(15)` (`10.0.22621` cabe; `Windows 11 Pro 10.0.22621`, não).
pub const LIMITE_VERSAO_SO: usize = 15;
/// `dispositivo.plataforma`: `varchar(15)`.
pub const LIMITE_PLATAFORMA: usize = 15;

/// O que o desktop manda como `modelo` (o web não manda; o Android, o do aparelho).
pub const MODELO_DESKTOP: &str = "Desktop";

/// A descrição do aparelho. Vazio = não mandar o campo.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DescricaoDoAparelho {
    /// O nome do computador.
    pub nome: String,
    /// `Desktop`.
    pub modelo: String,
    /// A versão do sistema, só os números (`10.0.22621`).
    pub versao_so: String,
    /// `Windows` (depois, `Linux` e `macOS`).
    pub plataforma: String,
}

impl DescricaoDoAparelho {
    /// A descrição sem os espaços das pontas e cortada nos limites das colunas, contando
    /// caracteres (como o `varchar` do Postgres), sem partir um caractere ao meio.
    pub fn nos_limites(&self) -> Self {
        Self {
            nome: cortar(&self.nome, LIMITE_NOME),
            modelo: cortar(&self.modelo, LIMITE_MODELO),
            versao_so: cortar(&self.versao_so, LIMITE_VERSAO_SO),
            plataforma: cortar(&self.plataforma, LIMITE_PLATAFORMA),
        }
    }
}

/// `texto` sem os espaços das pontas e com no máximo `limite` caracteres (e sem espaço no fim
/// depois do corte).
pub fn cortar(texto: &str, limite: usize) -> String {
    let cortado: String = texto.trim().chars().take(limite).collect();
    cortado.trim_end().to_owned()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn corta_nos_limites_das_colunas_contando_caracteres() {
        let descricao = DescricaoDoAparelho {
            nome: format!("  {}  ", "Á".repeat(60)),
            modelo: MODELO_DESKTOP.into(),
            versao_so: "Windows 11 Pro 10.0.22621".into(),
            plataforma: "Windows".into(),
        }
        .nos_limites();
        assert_eq!(descricao.nome.chars().count(), LIMITE_NOME);
        assert!(descricao.nome.chars().all(|c| c == 'Á'), "sem os espaços das pontas");
        assert_eq!(descricao.modelo, "Desktop");
        assert_eq!(descricao.versao_so, "Windows 11 Pro");
        assert_eq!(descricao.plataforma, "Windows");
    }

    #[test]
    fn o_que_cabe_fica_como_esta() {
        assert_eq!(cortar("10.0.22621", LIMITE_VERSAO_SO), "10.0.22621");
        assert_eq!(cortar("123456789012345", LIMITE_VERSAO_SO), "123456789012345");
        assert_eq!(cortar("1234567890123456", LIMITE_VERSAO_SO), "123456789012345");
        // Um emoji conta como um caractere, e não é partido.
        assert_eq!(cortar(&"🖥".repeat(20), LIMITE_VERSAO_SO).chars().count(), 15);
        assert_eq!(cortar("   ", LIMITE_NOME), "");
    }
}
