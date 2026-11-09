//! Os tipos do domínio do Conversa (≈ `:core:model` do Kotlin): conversas, mensagens, conteúdos,
//! usuários, chamadas, atividades… e as regras puras sobre eles (bolhas, menções, ordenação).
//! Sem rede, sem banco e sem Iron (doc 07 §2).

mod relogio;

pub use relogio::{Relogio, RelogioDoSistema};

#[cfg(test)]
mod regras {
    include!("../../regras-de-dependencia.rs");

    #[test]
    fn respeita_as_regras_de_dependencia() {
        conferir_dependencias(env!("CARGO_PKG_NAME"), include_str!("../Cargo.toml"));
    }
}
