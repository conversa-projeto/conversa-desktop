//! O resumo da conversa pela IA (CON-14; ≈ K `core/model` `Resumo.kt`; doc 01 §13.5).

use std::time::Duration;

use time::OffsetDateTime;

/// A pausa entre as consultas do resumo em andamento (W `INTERVALO_CONSULTA_MS`, TODO 7.21).
pub const INTERVALO_CONSULTA_RESUMO: Duration = Duration::from_secs(2);

/// Os períodos, na ordem das pílulas do web. Código desconhecido = 24 h.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PeriodoResumo {
    Horas24,
    Dias7,
    Dias30,
    /// "Últimas 400 mensagens": sem limite de data.
    Recentes,
}

impl PeriodoResumo {
    /// Todos, na ordem das pílulas do web (W `PERIODOS`).
    pub const TODOS: [PeriodoResumo; 4] = [Self::Horas24, Self::Dias7, Self::Dias30, Self::Recentes];

    pub fn de(codigo: &str) -> Self {
        match codigo {
            "7d" => Self::Dias7,
            "30d" => Self::Dias30,
            "recentes" => Self::Recentes,
            _ => Self::Horas24,
        }
    }

    /// O que vai ao servidor.
    pub fn codigo(self) -> &'static str {
        match self {
            Self::Horas24 => "24h",
            Self::Dias7 => "7d",
            Self::Dias30 => "30d",
            Self::Recentes => "recentes",
        }
    }
}

/// Código desconhecido = processando.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StatusResumo {
    Processando,
    Concluido,
    Erro,
}

impl StatusResumo {
    pub fn de(codigo: &str) -> Self {
        match codigo {
            "concluido" => Self::Concluido,
            "erro" => Self::Erro,
            _ => Self::Processando,
        }
    }

    pub fn codigo(self) -> &'static str {
        match self {
            Self::Processando => "processando",
            Self::Concluido => "concluido",
            Self::Erro => "erro",
        }
    }
}

/// Um assunto: o que se disse, o que ficou pendente e as mensagens dele (em ordem crescente).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssuntoResumo {
    pub titulo: String,
    pub resumo: String,
    pub pendencias: Vec<String>,
    pub mensagens: Vec<i64>,
}

/// `mensagens` = quantas foram mandadas à IA; `erro` preenchido com o status de erro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResumoConversa {
    pub id: String,
    pub conversa_id: i64,
    pub periodo: PeriodoResumo,
    pub status: StatusResumo,
    pub mensagens: i32,
    pub assuntos: Vec<AssuntoResumo>,
    pub erro: String,
}

impl ResumoConversa {
    /// A IA ainda resume: a janela consulta de novo e as pílulas e o "Resumir" ficam desligados (W
    /// `processando`).
    pub fn processando(&self) -> bool {
        self.status == StatusResumo::Processando
    }
}

/// O último resumo da conversa guardado no banco local, com quando foi pedido (W `ResumoSalvo` do
/// `services/resumosSalvos.ts`; K `ResumoSalvo`): fechar a janela, ir à mensagem e voltar, ou
/// fechar o app, não o perde, e o que estava em andamento volta a ser acompanhado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResumoSalvo {
    pub resumo: ResumoConversa,
    /// Quando foi pedido (a linha "Resumo de dd/MM às HH:MM").
    pub gerado_em: OffsetDateTime,
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn as_pilulas_vao_na_ordem_do_web() {
        let codigos: Vec<&str> = PeriodoResumo::TODOS.iter().map(|p| p.codigo()).collect();
        assert_eq!(codigos, ["24h", "7d", "30d", "recentes"]);
    }

    #[test]
    fn os_codigos_de_ida_e_volta() {
        for periodo in [
            PeriodoResumo::Horas24,
            PeriodoResumo::Dias7,
            PeriodoResumo::Dias30,
            PeriodoResumo::Recentes,
        ] {
            assert_eq!(PeriodoResumo::de(periodo.codigo()), periodo);
        }
        for status in [StatusResumo::Processando, StatusResumo::Concluido, StatusResumo::Erro] {
            assert_eq!(StatusResumo::de(status.codigo()), status);
        }
        assert_eq!(PeriodoResumo::de("1a"), PeriodoResumo::Horas24);
        assert_eq!(StatusResumo::de("?"), StatusResumo::Processando);
    }
}
