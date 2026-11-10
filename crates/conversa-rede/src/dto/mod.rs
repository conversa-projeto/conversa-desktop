//! Os DTOs do contrato (doc 01; ≈ K `*Dtos.kt`), com os nomes do JSON do servidor.
//!
//! Na 1.8 entram os da sessão, que a `ConversaApi` já usa. A 1.10 traz o resto, os conversores
//! tolerantes (id em número ou texto, `null`, campo ausente), as datas e um teste de
//! desserialização por DTO com uma *fixture* real.
//!
//! O que leva senha ou token tem o `Debug` sem o valor (CLAUDE.md, "Segurança").

mod sessao;

pub use sessao::{CadastroDto, CadastroRequisicao, DispositivoDto, LoginRequisicao, LoginResposta, UsuarioDto};
