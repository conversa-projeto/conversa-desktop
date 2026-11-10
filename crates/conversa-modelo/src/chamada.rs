//! A chamada, a pendente, o histórico e os servidores ICE (≈ K `core/model` `Chamada.kt` e
//! `HistoricoChamadas.kt`; doc 01 §9). A máquina de estados da chamada é a Etapa 6.

use time::OffsetDateTime;

use crate::protegido::{Segredo, UrlAssinada};

/// 1 áudio, 2 vídeo (doc 01 §9.1). Código desconhecido = áudio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TipoChamada {
    Audio,
    Video,
}

impl TipoChamada {
    pub fn de(codigo: i32) -> Self {
        match codigo {
            2 => Self::Video,
            _ => Self::Audio,
        }
    }

    pub fn codigo(self) -> i32 {
        match self {
            Self::Audio => 1,
            Self::Video => 2,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StatusChamada {
    Pendente,
    Recusada,
    EmAndamento,
    Encerrada,
    Desconectada,
    Cancelada,
    Desconhecido,
}

impl StatusChamada {
    pub fn de(codigo: i32) -> Self {
        match codigo {
            1 => Self::Pendente,
            2 => Self::Recusada,
            3 => Self::EmAndamento,
            4 => Self::Encerrada,
            5 => Self::Desconectada,
            6 => Self::Cancelada,
            _ => Self::Desconhecido,
        }
    }

    pub fn codigo(self) -> i32 {
        match self {
            Self::Pendente => 1,
            Self::Recusada => 2,
            Self::EmAndamento => 3,
            Self::Encerrada => 4,
            Self::Desconectada => 5,
            Self::Cancelada => 6,
            Self::Desconhecido => -1,
        }
    }

    /// A chamada acabou (recusada, encerrada, desconectada ou cancelada).
    pub fn acabou(self) -> bool {
        matches!(
            self,
            Self::Recusada | Self::Encerrada | Self::Desconectada | Self::Cancelada
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StatusParticipante {
    Pendente,
    Recusou,
    Entrou,
    Saiu,
    Desconectou,
    Desconhecido,
}

impl StatusParticipante {
    pub fn de(codigo: i32) -> Self {
        match codigo {
            1 => Self::Pendente,
            2 => Self::Recusou,
            3 => Self::Entrou,
            4 => Self::Saiu,
            5 => Self::Desconectou,
            _ => Self::Desconhecido,
        }
    }

    pub fn codigo(self) -> i32 {
        match self {
            Self::Pendente => 1,
            Self::Recusou => 2,
            Self::Entrou => 3,
            Self::Saiu => 4,
            Self::Desconectou => 5,
            Self::Desconhecido => -1,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParticipanteChamada {
    pub usuario_id: i64,
    pub nome: String,
    pub status: StatusParticipante,
    pub entrou_em: Option<OffsetDateTime>,
    pub saiu_em: Option<OffsetDateTime>,
    /// Recusou ou deixou passar; continua preenchido depois de um "Chamar de novo" (doc 01 §9.14).
    pub recusou_em: Option<OffsetDateTime>,
}

/// Os dados da chamada (`PUT /chamada/iniciar`, `GET /chamada/dados`, doc 01 §9.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chamada {
    pub id: i64,
    pub tipo: TipoChamada,
    pub status: StatusChamada,
    pub criado_em: Option<OffsetDateTime>,
    pub criado_por: Option<i64>,
    pub iniciada: Option<OffsetDateTime>,
    pub finalizada: Option<OffsetDateTime>,
    pub conversa_chat_id: Option<i64>,
    pub participantes: Vec<ParticipanteChamada>,
}

/// A chamada tocando para o usuário (`GET /chamadas/pendentes`, doc 01 §9.6), sem participantes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChamadaPendente {
    pub id: i64,
    pub tipo: TipoChamada,
    pub status: StatusChamada,
    /// 0 quando a chamada não tem conversa.
    pub conversa_id: i64,
    pub criado_em: Option<OffsetDateTime>,
    pub criado_por: Option<i64>,
}

/// Os servidores ICE de `GET /ice` (doc 01 §9.5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServidoresIce {
    pub servidores: Vec<ServidorIce>,
    /// `iceTransportPolicy = relay`: a mídia só passa pelo TURN.
    pub somente_relay: bool,
}

/// Um servidor ICE. A credencial do TURN nunca vai ao registro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServidorIce {
    pub urls: Vec<String>,
    pub usuario: Option<String>,
    pub credencial: Option<Segredo>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParticipanteHistorico {
    pub usuario_id: i64,
    pub nome: String,
    pub status: StatusParticipante,
    pub avatar_url: Option<UrlAssinada>,
}

/// Uma chamada finalizada (`GET /chamadas`, doc 01 §9.7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChamadaHistorico {
    pub id: i64,
    pub tipo: TipoChamada,
    pub status: StatusChamada,
    pub criado_em: Option<OffsetDateTime>,
    pub criado_por: Option<i64>,
    /// A conversa de origem (`None` quando a chamada não veio de uma conversa).
    pub conversa_id: Option<i64>,
    /// Segundos; `None` se faltou o início ou o fim.
    pub duracao: Option<i64>,
    pub participantes: Vec<ParticipanteHistorico>,
    /// O chat da ligação (CHA-26), só para quem é membro dele.
    pub conversa_chat_id: Option<i64>,
}

impl ChamadaHistorico {
    /// Mais de duas pessoas: "Grupo (N)".
    pub fn grupo(&self) -> bool {
        self.participantes.len() > 2
    }

    pub fn efetuada(&self, eu: i64) -> bool {
        self.criado_por == Some(eu)
    }

    /// Quem aparece na linha: o outro participante (ou o primeiro, se só houver eu).
    pub fn outro(&self, eu: i64) -> Option<&ParticipanteHistorico> {
        self.participantes
            .iter()
            .find(|participante| participante.usuario_id != eu)
            .or_else(|| self.participantes.first())
    }

    /// Perdida: recebida e eu não entrei (fiquei tocando ou fui recusado sozinho). O web filtra
    /// pelo status 5, que o servidor nunca grava (doc 01 §9.1); aqui vale o que aconteceu comigo,
    /// como no Kotlin.
    pub fn perdida(&self, eu: i64) -> bool {
        if self.status == StatusChamada::Desconectada {
            return true;
        }
        if self.efetuada(eu) {
            return false;
        }
        let meu = self
            .participantes
            .iter()
            .find(|participante| participante.usuario_id == eu)
            .map(|participante| participante.status);
        matches!(meu, Some(StatusParticipante::Pendente | StatusParticipante::Recusou))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn participante(usuario_id: i64, status: StatusParticipante) -> ParticipanteHistorico {
        ParticipanteHistorico {
            usuario_id,
            nome: format!("P{usuario_id}"),
            status,
            avatar_url: None,
        }
    }

    fn historico(criado_por: i64, status: StatusChamada, eu: StatusParticipante) -> ChamadaHistorico {
        ChamadaHistorico {
            id: 1,
            tipo: TipoChamada::Audio,
            status,
            criado_em: None,
            criado_por: Some(criado_por),
            conversa_id: None,
            duracao: None,
            participantes: vec![participante(8, StatusParticipante::Saiu), participante(7, eu)],
            conversa_chat_id: None,
        }
    }

    #[test]
    fn os_codigos_de_ida_e_volta() {
        for codigo in 1..=6 {
            assert_eq!(StatusChamada::de(codigo).codigo(), codigo);
        }
        for codigo in 1..=5 {
            assert_eq!(StatusParticipante::de(codigo).codigo(), codigo);
        }
        assert_eq!(StatusChamada::de(9), StatusChamada::Desconhecido);
        assert_eq!(TipoChamada::de(2), TipoChamada::Video);
        assert_eq!(TipoChamada::de(0), TipoChamada::Audio);
        assert!(StatusChamada::Cancelada.acabou() && !StatusChamada::EmAndamento.acabou());
    }

    #[test]
    fn perdida_e_o_que_aconteceu_comigo() {
        let eu = 7;
        assert!(historico(8, StatusChamada::Encerrada, StatusParticipante::Pendente).perdida(eu));
        assert!(historico(8, StatusChamada::Encerrada, StatusParticipante::Recusou).perdida(eu));
        assert!(!historico(8, StatusChamada::Encerrada, StatusParticipante::Saiu).perdida(eu));
        assert!(!historico(eu, StatusChamada::Encerrada, StatusParticipante::Pendente).perdida(eu));
        assert!(historico(eu, StatusChamada::Desconectada, StatusParticipante::Saiu).perdida(eu));
        let chamada = historico(8, StatusChamada::Encerrada, StatusParticipante::Saiu);
        assert_eq!(chamada.outro(eu).map(|p| p.usuario_id), Some(8));
        assert!(!chamada.grupo());
    }
}
