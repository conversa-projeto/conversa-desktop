//! A sessão e as preferências (≈ `:core:datastore` do Kotlin). Só depende do `conversa-modelo`
//! (doc 07 §2).
//!
//! - [`SessaoStore`]: o token e os dados de quem entrou, cifrados com a DPAPI no escopo do usuário,
//!   em `%LOCALAPPDATA%\Conversa\sessao.dat`. **Nunca a senha**, nem com cifra reversível: nenhuma
//!   função recebe a senha (D13, DSK-23).
//! - [`PreferenciasStore`]: o que sobrevive ao "Sair da conta" (o servidor, o último login, o
//!   `dispositivo_id` de cada conta, o tema…), em `%APPDATA%\Conversa\preferencias.json`.
//! - [`expiracao`]: o `exp` do JWT, para o aviso antes de a sessão vencer (DSK-38).
//! - As duas gravações são atômicas (temporário + renomear): interrompidas, o arquivo fica como estava.

mod cifrador;
mod gravacao;
mod jwt;
pub mod nao_perturbe;
mod preferencias;
mod sessao_store;

#[cfg(windows)]
pub use cifrador::Dpapi;
pub use cifrador::{Cifrador, ErroCifra};
pub use jwt::{expiracao, expiracao_do_token};
pub use nao_perturbe::{FonteDaAtencao, NaoPerturbe};
pub use preferencias::{
    ErroPreferencias, Preferencias, PreferenciasStore, caminho_padrao_das_preferencias, chave_do_login,
};
pub use sessao_store::{ErroSessao, SessaoStore, caminho_padrao_da_sessao};

#[cfg(test)]
mod regras {
    include!("../../regras-de-dependencia.rs");

    #[test]
    fn respeita_as_regras_de_dependencia() {
        conferir_dependencias(env!("CARGO_PKG_NAME"), include_str!("../Cargo.toml"));
    }

    /// Nenhuma função do crate recebe a senha (D13): um parâmetro `senha` reprova. A regra é de
    /// revisão também; isto só pega o caso óbvio.
    #[test]
    fn nenhuma_funcao_recebe_a_senha() {
        let fontes = [
            include_str!("cifrador.rs"),
            include_str!("gravacao.rs"),
            include_str!("jwt.rs"),
            include_str!("preferencias.rs"),
            include_str!("sessao_store.rs"),
        ];
        for fonte in fontes {
            for linha in fonte.lines().filter(|l| l.contains("fn ")) {
                let minusculas = linha.to_lowercase();
                assert!(
                    !minusculas.contains("senha") && !minusculas.contains("password"),
                    "{linha}"
                );
            }
            assert!(!fonte.contains("senha:"), "um campo `senha`");
        }
    }
}
