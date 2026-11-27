//! Apoio aos testes do núcleo (≈ `:core:testing` do Kotlin, `Testes.kt`):
//! - [`fixtures`]: os JSONs do contrato, em `testes/fixtures/`;
//! - [`RelogioControlado`]: a hora que só anda quando o teste manda;
//! - [`ServidorHttpFalso`]: o *fake* da `ConversaApi` (≈ o `MockWebServer`): o cliente HTTP de
//!   verdade aponta para ele, que responde o que o teste enfileirou (`TODO.md` 1.8) ou, com as
//!   requisições em paralelo, pelo caminho e pelos parâmetros (o despachante, 1.15);
//! - [`AnexosFalsos`]: as rotas de anexo e o armazenamento (o MinIO), como o servidor responde
//!   (`TODO.md` 4.2);
//! - [`ConversaFalsa`]: uma conversa com muitas mensagens, que o despachante do servidor falso
//!   responde no `GET /mensagens` como o servidor (a paginação, `TODO.md` 3.3);
//! - [`RegistroCapturado`]: o que o código mandou ao registro, sem a redação, para provar que o
//!   token, a senha e o texto das mensagens não vão para lá;
//! - [`SocketFalso`]: o *fake* do socket: o `RealtimeClient` de verdade abre por ele um
//!   WebSocket na memória, e o teste faz o papel do servidor (`TODO.md` 1.14);
//! - [`ServidorLento`]: o servidor que aceita e não responde por 30 s, nem o *handshake* do TLS
//!   (`TODO.md` 1.16: a tela continua respondendo enquanto a rede espera);
//! - [`SistemaFalso`]: o *fake* dos eventos do sistema (suspender, bloquear, a rede, a entrada e a
//!   atenção; `TODO.md` 1.18);
//! - [`AreaFalsa`]: o *fake* da área de transferência (o colar do campo, `TODO.md` 4.15);
//! - [`PiscarFalso`]: o *fake* do piscar da barra de tarefas (`TODO.md` 5.6).
//!
//! Para os *timers* do tokio (*backoff*, *ping*, *debounce*), o tempo virtual é o do próprio tokio:
//! `#[tokio::test(start_paused = true)]` e `tokio::time::advance` (≈ o `TestDispatcher` do Kotlin).
//!
//! É código de teste: aqui o pânico é a falha do teste (a checagem de produção sem `unwrap`,
//! `expect` e `panic` do `verificar.ps1`, FC-114, não vale para este crate).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "apoio de teste: o pânico é a falha do teste"
)]

mod anexos_falsos;
mod area_falsa;
mod conversa_falsa;
mod downloads_falsos;
pub mod fixtures;
mod piscar_falso;
mod registro_capturado;
mod relogio;
mod servidor_http;
mod servidor_lento;
mod sistema_falso;
mod socket_falso;

pub use anexos_falsos::{AnexosFalsos, ObjetoGuardado};
pub use area_falsa::AreaFalsa;
pub use conversa_falsa::ConversaFalsa;
pub use downloads_falsos::DownloadsFalsos;
pub use piscar_falso::{PedidoDePiscar, PiscarFalso};
pub use registro_capturado::RegistroCapturado;
pub use relogio::RelogioControlado;
pub use servidor_http::{RequisicaoRecebida, RespostaFalsa, ResumoFnv, ServidorHttpFalso, sincronizacao_vazia};
pub use servidor_lento::{DEMORA_DO_SERVIDOR_LENTO, ServidorLento};
pub use sistema_falso::SistemaFalso;
pub use socket_falso::{ConexaoFalsa, PRAZO_DO_SOCKET_FALSO, SocketFalso};
mod tema_falso;
pub use tema_falso::TemaDoWindowsFalso;
// As permissões do Windows falsas (8.9).
mod permissoes_falsas;
pub use permissoes_falsas::PermissoesFalsas;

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
    #[should_panic(expected = "conversa-dados não pode depender do Aylis (aylis)")]
    fn recusa_o_aylis_no_nucleo() {
        conferir_dependencias(
            "conversa-dados",
            "[target.'cfg(windows)'.dependencies]\naylis = { path = \"x\", default-features = false }\n",
        );
    }

    #[test]
    #[should_panic(expected = "conversa-rede não pode depender do Aylis (aylis-media)")]
    fn so_a_midia_e_o_webrtc_usam_o_aylis_media() {
        conferir_dependencias("conversa-rede", "[dependencies]\naylis-media = { path = \"x\" }\n");
    }

    #[test]
    fn aceita_o_aylis_media_na_midia_e_os_testes_em_desenvolvimento() {
        conferir_dependencias(
            "conversa-midia",
            "[dependencies]\nconversa-dados.workspace = true\naylis-media = { path = \"x\" }\n\n[dev-dependencies]\nconversa-testes.workspace = true\n",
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
