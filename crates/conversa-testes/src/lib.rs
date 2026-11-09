//! Apoio aos testes do núcleo (≈ `:core:testing` do Kotlin, `Testes.kt`):
//! - [`fixtures`]: os JSONs do contrato, em `testes/fixtures/`;
//! - [`RelogioControlado`]: a hora que só anda quando o teste manda.
//!
//! Para os *timers* do tokio (*backoff*, *ping*, *debounce*), o tempo virtual é o do próprio tokio:
//! `#[tokio::test(start_paused = true)]` e `tokio::time::advance` (≈ o `TestDispatcher` do Kotlin).
//! Os *fakes* da `ConversaApi` e do socket entram aqui quando eles existirem (`TODO.md` 1.8 e 1.14).

pub mod fixtures;
mod relogio;

pub use relogio::RelogioControlado;

#[cfg(test)]
mod regras {
    include!("../../regras-de-dependencia.rs");

    #[test]
    fn respeita_as_regras_de_dependencia() {
        conferir_dependencias(env!("CARGO_PKG_NAME"), include_str!("../Cargo.toml"));
    }

    #[test]
    #[should_panic(expected = "conversa-rede não pode depender de conversa-dados")]
    fn recusa_uma_dependencia_interna_fora_da_regra() {
        conferir_dependencias(
            "conversa-rede",
            "[dependencies]\nconversa-modelo.workspace = true\nconversa-dados = { path = \"../conversa-dados\" }\n",
        );
    }

    #[test]
    #[should_panic(expected = "conversa-dados não pode depender do Iron (iron)")]
    fn recusa_o_iron_no_nucleo() {
        conferir_dependencias(
            "conversa-dados",
            "[target.'cfg(windows)'.dependencies]\niron = { path = \"x\", default-features = false }\n",
        );
    }

    #[test]
    #[should_panic(expected = "conversa-rede não pode depender do Iron (iron-media)")]
    fn so_a_midia_e_o_webrtc_usam_o_iron_media() {
        conferir_dependencias("conversa-rede", "[dependencies]\niron-media = { path = \"x\" }\n");
    }

    #[test]
    fn aceita_o_iron_media_na_midia_e_os_testes_em_desenvolvimento() {
        conferir_dependencias(
            "conversa-midia",
            "[dependencies]\nconversa-dados.workspace = true\niron-media = { path = \"x\" }\n\n[dev-dependencies]\nconversa-testes.workspace = true\n",
        );
    }

    #[test]
    #[should_panic(expected = "não está nas regras de dependência")]
    fn um_crate_novo_precisa_entrar_nas_regras() {
        conferir_dependencias("conversa-novo", "[dependencies]\n");
    }

    #[test]
    #[should_panic(expected = "não é aceita")]
    fn recusa_a_forma_que_a_conferencia_nao_le() {
        conferir_dependencias("conversa-rede", "[dependencies.conversa-dados]\npath = \"x\"\n");
    }
}
