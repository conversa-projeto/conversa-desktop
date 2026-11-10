//! As pastas de mensagens da conversa direta e as sugestões da IA (≈ K `core/model` `Pastas.kt`;
//! doc 01 §10.17). A ordem, as cores e os limites entram com as pastas (Etapa 7).

/// Uma pasta: `dono_id` é quem criou (só ele renomeia, muda a cor, compartilha e exclui).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pasta {
    pub id: i64,
    pub conversa_id: i64,
    pub dono_id: i64,
    pub nome: String,
    /// "#rrggbb" ou "" (a cor principal do tema).
    pub cor: String,
    pub compartilhada: bool,
    /// Quantas mensagens estão nela (conta também as ocultas).
    pub mensagens: i32,
}

/// Uma mensagem que a IA sugere pôr numa pasta; `texto` é a prévia que foi para a IA.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SugestaoPasta {
    pub mensagem_id: i64,
    pub pasta_id: i64,
    pub autor: String,
    pub texto: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StatusSugestoes {
    Processando,
    Concluido,
    Erro,
}

/// Uma análise pedida (`POST /pastas/sugerir`): roda em segundo plano até sair de processando.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SugestoesPastas {
    pub id: String,
    pub status: StatusSugestoes,
    /// Quantas mensagens a IA olhou.
    pub analisadas: i32,
    pub sugestoes: Vec<SugestaoPasta>,
    /// A mensagem do servidor de IA quando deu erro.
    pub erro: String,
}
