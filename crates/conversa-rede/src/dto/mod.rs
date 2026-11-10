//! Os DTOs do contrato (doc 01; ≈ K `*Dtos.kt`), com os nomes do JSON do servidor, num espaço só
//! (como o pacote `dto` do Kotlin): `dto::MensagemDto`, `dto::IceDto`…
//!
//! - a 1.8 trouxe os da sessão; a 1.10, o resto, com os conversores tolerantes de [`crate::json`]
//!   (id em número ou texto, `null` e campo ausente viram o padrão, as datas do servidor), os
//!   mapeadores para o `conversa-modelo` (`para_modelo`) e os JSON dentro do texto (o tipo 6 e o
//!   tipo 9);
//! - cada DTO tem um teste de desserialização com uma *fixture* (`tests/desserializacao.rs`);
//! - o que leva senha, token, chave ou URL assinada tem o `Debug` sem o valor (CLAUDE.md,
//!   "Segurança"); o texto das mensagens aparece no `Debug`: DTO não vai ao registro.

mod anexo;
mod chamada;
mod conversa;
mod ia;
mod localizacao;
mod mapeadores;
mod mensagem;
mod pastas;
mod sessao;
mod sistema;
mod usuario;

pub use anexo::*;
pub use chamada::*;
pub use conversa::*;
pub use ia::*;
pub use localizacao::{ler_localizacao, localizacao_para_json};
pub use mapeadores::ler_chamada_da_mensagem;
pub use mensagem::*;
pub use pastas::*;
pub use sessao::*;
pub use sistema::*;
pub use usuario::*;
