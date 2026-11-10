//! A atividade da aba Atividades (≈ K `core/model` `Outros.kt`; doc 01 §12). O agrupamento por dia
//! e o selo entram com a aba (Etapa 8).

use time::OffsetDateTime;

use crate::chamada::TipoChamada;
use crate::conversa::TipoConversa;
use crate::mensagem::TipoConteudo;
use crate::protegido::UrlAssinada;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TipoAtividade {
    Reacao,
    Resposta,
    Mencao,
    ChamadaPerdida,
    /// Pediram a confirmação de leitura de uma mensagem.
    Confirmacao,
    Desconhecido,
}

impl TipoAtividade {
    pub fn de(codigo: i32) -> Self {
        match codigo {
            1 => Self::Reacao,
            2 => Self::Resposta,
            3 => Self::Mencao,
            4 => Self::ChamadaPerdida,
            5 => Self::Confirmacao,
            _ => Self::Desconhecido,
        }
    }

    pub fn codigo(self) -> i32 {
        match self {
            Self::Reacao => 1,
            Self::Resposta => 2,
            Self::Mencao => 3,
            Self::ChamadaPerdida => 4,
            Self::Confirmacao => 5,
            Self::Desconhecido => -1,
        }
    }
}

/// Uma atividade (`GET /atividades`). O `texto` é a prévia da mensagem: não vai ao registro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Atividade {
    pub id: i64,
    pub tipo: TipoAtividade,
    pub criado_em: Option<OffsetDateTime>,
    /// Pendente até ser concluída, sozinha (leu, confirmou, viu, abriu) ou à mão.
    pub pendente: bool,
    pub autor_id: Option<i64>,
    pub autor_nome: Option<String>,
    pub autor_avatar_url: Option<UrlAssinada>,
    pub conversa_id: Option<i64>,
    pub conversa_tipo: Option<TipoConversa>,
    pub conversa_descricao: Option<String>,
    pub mensagem_id: Option<i64>,
    pub conteudo_tipo: Option<TipoConteudo>,
    pub texto: Option<String>,
    pub chamada_id: Option<i64>,
    pub chamada_tipo: Option<TipoChamada>,
    pub emoji: Option<String>,
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn os_codigos_de_ida_e_volta() {
        for codigo in 1..=5 {
            assert_eq!(TipoAtividade::de(codigo).codigo(), codigo);
        }
        assert_eq!(TipoAtividade::de(0), TipoAtividade::Desconhecido);
    }
}
