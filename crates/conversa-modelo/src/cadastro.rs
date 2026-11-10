//! A conta nova no `PUT /usuario` (TODO 2.5, FC-203, AUT-02; doc 01 §2.5; ≈ K
//! `CadastroViewModel`): os limites das colunas e o que o app confere antes de mandar.
//!
//! O servidor confere o login repetido (400) e o tamanho da senha (400), mas não os tamanhos dos
//! outros campos nem o e-mail repetido: acima do limite da coluna, ou com o e-mail de outra conta,
//! a resposta é um 500 com o texto do Postgres (S7). Por isso o app corta e confere antes.

/// `usuario.nome`: `varchar(100)`.
pub const LIMITE_NOME: usize = 100;
/// `usuario.login`: `varchar(50)`.
pub const LIMITE_LOGIN: usize = 50;
/// `usuario.email`: `varchar(100)`.
pub const LIMITE_EMAIL: usize = 100;
/// O mínimo da senha: o do servidor (de 4 a 72) e o `minlength="4"` do web.
pub const SENHA_MINIMA: usize = 4;

/// O que impede o cadastro de ir ao servidor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProblemaDoCadastro {
    /// Algum campo em branco (a senha só de espaços vale: ela vai como foi digitada).
    Preencha,
    /// O e-mail sem o formato `nome@dominio.algo`.
    EmailInvalido,
    /// A senha com menos de [`SENHA_MINIMA`] caracteres.
    SenhaCurta,
}

/// Confere os campos como o Kotlin, nesta ordem: em branco, o e-mail e a senha.
pub fn conferir(nome: &str, login: &str, email: &str, senha: &str) -> Result<(), ProblemaDoCadastro> {
    if nome.trim().is_empty() || login.trim().is_empty() || email.trim().is_empty() || senha.is_empty() {
        return Err(ProblemaDoCadastro::Preencha);
    }
    if !email_valido(email.trim()) {
        return Err(ProblemaDoCadastro::EmailInvalido);
    }
    if senha.chars().count() < SENHA_MINIMA {
        return Err(ProblemaDoCadastro::SenhaCurta);
    }
    Ok(())
}

/// O formato do e-mail do Kotlin (`[^@\s]+@[^@\s]+\.[^@\s]+`, o texto inteiro): uma arroba só,
/// nada em branco, algo antes dela e, depois, um ponto com algo dos dois lados.
pub fn email_valido(email: &str) -> bool {
    if email.chars().any(char::is_whitespace) {
        return false;
    }
    let Some((nome, dominio)) = email.split_once('@') else {
        return false;
    };
    if nome.is_empty() || dominio.contains('@') {
        return false;
    }
    // Um ponto que não seja o primeiro nem o último caractere do domínio.
    dominio
        .char_indices()
        .any(|(i, c)| c == '.' && i > 0 && i + 1 < dominio.len())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn confere_em_branco_o_email_e_a_senha_nesta_ordem() {
        let ok = |nome, login, email, senha| conferir(nome, login, email, senha);
        assert_eq!(ok("", "ana", "x", "1"), Err(ProblemaDoCadastro::Preencha));
        assert_eq!(ok("Ana", "   ", "ana@x.com", "1234"), Err(ProblemaDoCadastro::Preencha));
        assert_eq!(ok("Ana", "ana", " ", "1234"), Err(ProblemaDoCadastro::Preencha));
        assert_eq!(ok("Ana", "ana", "ana@x.com", ""), Err(ProblemaDoCadastro::Preencha));
        assert_eq!(ok("Ana", "ana", "ana", "1"), Err(ProblemaDoCadastro::EmailInvalido));
        assert_eq!(
            ok("Ana", "ana", "ana@x.com", "123"),
            Err(ProblemaDoCadastro::SenhaCurta)
        );
        // Os espaços das pontas do e-mail não contam (o núcleo os tira).
        assert_eq!(ok("Ana", "ana", "  ana@x.com ", "1234"), Ok(()));
        // A senha só de espaços vale, e um emoji conta como um caractere.
        assert_eq!(ok("Ana", "ana", "ana@x.com", "    "), Ok(()));
        assert_eq!(
            ok("Ana", "ana", "ana@x.com", "🔑🔑🔑"),
            Err(ProblemaDoCadastro::SenhaCurta)
        );
    }

    #[test]
    fn o_formato_do_email_e_o_do_kotlin() {
        for valido in [
            "ana@x.com",
            "a@b.c",
            "ana.souza@empresa.com.br",
            "a+b@x.y.z",
            "ana@x..com",
        ] {
            assert!(email_valido(valido), "{valido} vale");
        }
        for invalido in [
            "",
            "ana",
            "@x.com",
            "ana@",
            "ana@x",
            "ana@.com",
            "ana@x.",
            "ana@@x.com",
            "a@b@c.d",
            "ana souza@x.com",
            "ana@x.com\t",
        ] {
            assert!(!email_valido(invalido), "{invalido:?} não vale");
        }
    }
}
