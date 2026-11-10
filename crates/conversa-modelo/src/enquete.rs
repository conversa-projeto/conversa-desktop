//! A enquete (votação em grupo; ≈ K `core/model` `Outros.kt`; doc 01 §10.12). As regras de votar e
//! de prazo entram com a votação (Etapa 7).

use time::OffsetDateTime;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Enquete {
    pub id: i64,
    pub conversa_id: i64,
    pub mensagem_id: Option<i64>,
    pub pergunta: String,
    pub multipla: bool,
    pub criado_por: Option<i64>,
    pub opcoes: Vec<OpcaoEnquete>,
    /// Pessoas distintas que votaram (na múltipla, cada uma conta uma vez).
    pub total_votantes: i32,
    /// As opções em que o usuário da sessão votou.
    pub meus_votos: Vec<i64>,
    /// A data final, ou nenhuma.
    pub encerra_em: Option<OffsetDateTime>,
    /// Quando foi encerrada à mão, antes do prazo.
    pub encerrada_em: Option<OffsetDateTime>,
    /// Encerrada na hora da leitura (à mão ou prazo vencido).
    pub encerrada: bool,
    /// Aberta, e eu criei a votação ou o grupo.
    pub pode_encerrar: bool,
    /// Aberta, e eu criei a votação.
    pub pode_alterar_prazo: bool,
}

impl Enquete {
    /// O servidor não avisa quando o prazo passa: com a bolha aberta, `encerra_em <= agora` já é
    /// encerrada.
    pub fn fechada(&self, agora: OffsetDateTime) -> bool {
        self.encerrada || self.encerra_em.is_some_and(|prazo| prazo <= agora)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpcaoEnquete {
    pub id: i64,
    pub texto: String,
    pub votantes: Vec<Votante>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Votante {
    pub id: i64,
    pub nome: String,
}
