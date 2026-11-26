//! As linhas das tabelas (≈ `Entidades.kt`): a cópia do que veio do servidor, para abrir as telas sem
//! rede e atualizar aos poucos, mais o que só existe aqui (fila de envio, rascunho, resumo, cursor).
//! Os campos em `snake_case`; as colunas com os nomes do Room (`esquema`). As datas em UTC, gravadas
//! em milissegundos como no Room. Quem converte de e para o domínio é o `conversa-dados`.

use conversa_modelo::UrlAssinada;
use time::OffsetDateTime;

/// Uma conversa da lista (tabela `conversa`).
#[derive(Debug, Clone, PartialEq)]
pub struct ConversaEntidade {
    pub id: i64,
    pub tipo: i32,
    pub descricao: Option<String>,
    pub nome: Option<String>,
    pub destinatario_id: Option<i64>,
    pub ultima_mensagem_id: i64,
    pub ultima_mensagem_em: Option<OffsetDateTime>,
    pub ultima_mensagem_texto: Option<String>,
    pub nao_lidas: i32,
    pub fixada_ordem: Option<i32>,
    pub arquivada_em: Option<OffsetDateTime>,
    pub avatar_url: Option<UrlAssinada>,
    /// Grupo: emoji no lugar da inicial.
    pub emoji: Option<String>,
    /// Chat de uma ligação: seção "Chamadas (N)".
    pub chamada: bool,
}

/// Uma mensagem (tabela `mensagem`). `id` negativo = mensagem otimista ainda não confirmada pelo
/// servidor. A cadeia de referência (resposta/encaminhada, até 5 níveis) fica em JSON.
#[derive(Debug, Clone, PartialEq)]
pub struct MensagemEntidade {
    pub id: i64,
    pub conversa_id: i64,
    pub remetente_id: i64,
    pub remetente: String,
    pub inserida: OffsetDateTime,
    pub visivel_em: Option<OffsetDateTime>,
    pub excluida_em: Option<OffsetDateTime>,
    /// `coalesce(visivel_em, inserida)`: a ordem da conversa.
    pub data_efetiva: OffsetDateTime,
    pub referencia_json: Option<String>,
    pub recebida: bool,
    pub visualizada: bool,
    pub reproduzida: bool,
    pub enviando: bool,
    pub falhou: bool,
    /// `postagem` do servidor (título, contagens e as 2 últimas respostas), em JSON.
    pub postagem_json: Option<String>,
    /// `confirmacao` do servidor (lista e quem confirmou), em JSON.
    pub confirmacao_json: Option<String>,
    /// Resposta de postagem (7.13): só a minha, enquanto está na fila. Fica fora do fluxo do chat.
    pub postagem_id: Option<i64>,
    /// As pastas da mensagem (7.14); na coluna, os ids separados por vírgula (`""` sem pasta).
    pub pastas: Vec<i64>,
}

/// Um conteúdo da mensagem (tabela `conteudo`; chave: mensagem e ordem).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ConteudoEntidade {
    pub mensagem_id: i64,
    pub ordem: i32,
    pub id: Option<i64>,
    pub tipo: i32,
    pub conteudo: String,
    pub nome: String,
    pub extensao: String,
    pub transcricao_status: i32,
    pub transcricao: String,
    /// Na mensagem da ligação: o chat criado nela (FC-727 do Kotlin).
    pub chat_chamada_id: Option<i64>,
    /// Áudio: segundos (ANX-10).
    pub duracao: Option<f64>,
    /// Áudio: picos de 0 a 100; na coluna, em texto (`"12,40,…"`).
    pub intensidade: Option<Vec<i32>>,
}

/// Uma reação (tabela `reacao`; chave: mensagem e emoji). `ordem`: a posição que o servidor devolve
/// (a primeira reação de cada emoji vem antes).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ReacaoEntidade {
    pub mensagem_id: i64,
    pub emoji: String,
    pub quantidade: i32,
    pub reagiu: bool,
    pub usuarios_json: String,
    pub ordem: i32,
}

/// A mensagem com os conteúdos e as reações (o `@Relation` do Room), cada lista pela `ordem`.
#[derive(Debug, Clone, PartialEq)]
pub struct MensagemCompleta {
    pub mensagem: MensagemEntidade,
    pub conteudos: Vec<ConteudoEntidade>,
    pub reacoes: Vec<ReacaoEntidade>,
}

/// As pastas de uma mensagem, para pôr ou tirar sem reescrever a linha inteira (7.14).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PastasDaMensagem {
    pub id: i64,
    pub pastas: Vec<i64>,
}

/// Um contato (tabela `contato`). É também a tabela dos usuários: o Kotlin não tem outra, e o
/// usuário da sessão fica no `SessaoStore`.
#[derive(Debug, Clone, PartialEq)]
pub struct ContatoEntidade {
    pub id: i64,
    pub nome: String,
    pub login: String,
    pub email: Option<String>,
    pub telefone: Option<String>,
    pub avatar_url: Option<UrlAssinada>,
    /// Bot de IA (CON-16).
    pub bot: bool,
    /// "Usuário desde".
    pub criado_em: Option<OffsetDateTime>,
}

/// Uma atividade (tabela `atividade`).
#[derive(Debug, Clone, PartialEq)]
pub struct AtividadeEntidade {
    pub id: i64,
    pub tipo: i32,
    pub criado_em: Option<OffsetDateTime>,
    pub pendente: bool,
    pub autor_id: Option<i64>,
    pub autor_nome: Option<String>,
    pub autor_avatar_url: Option<UrlAssinada>,
    pub conversa_id: Option<i64>,
    pub conversa_tipo: Option<i32>,
    pub conversa_descricao: Option<String>,
    pub mensagem_id: Option<i64>,
    pub conteudo_tipo: Option<i32>,
    pub texto: Option<String>,
    pub chamada_id: Option<i64>,
    pub chamada_tipo: Option<i32>,
    pub emoji: Option<String>,
}

/// Uma chamada do histórico (tabela `chamada_historico`).
#[derive(Debug, Clone, PartialEq)]
pub struct ChamadaHistoricoEntidade {
    pub id: i64,
    pub tipo: i32,
    pub status: i32,
    pub criado_em: Option<OffsetDateTime>,
    pub criado_por: Option<i64>,
    pub conversa_id: Option<i64>,
    pub iniciada: Option<OffsetDateTime>,
    pub finalizada: Option<OffsetDateTime>,
    pub duracao_segundos: Option<i64>,
    pub participantes_json: String,
}

/// Uma mensagem esperando para ser enviada (tabela `envio_pendente`). `id_fila` 0 no
/// [`crate::Banco::inserir_envio`] = o banco escolhe (o `autoGenerate` do Room).
#[derive(Debug, Clone, PartialEq)]
pub struct EnvioPendenteEntidade {
    pub id_fila: i64,
    pub conversa_id: i64,
    /// Id negativo da mensagem otimista (único na fila).
    pub mensagem_id_local: i64,
    /// Corpo do `PUT /mensagem` (e anexos a enviar) em JSON.
    pub payload_json: String,
    pub tentativas: i32,
    pub criado_em: OffsetDateTime,
}

/// O último resumo de uma conversa por IA (tabela `resumo`; CON-14), por usuário, como o IndexedDB
/// do web: ir até a mensagem e voltar, ou fechar o app, não o perde. `json` é o `ResumoDto`.
#[derive(Debug, Clone, PartialEq)]
pub struct ResumoEntidade {
    pub usuario_id: i64,
    pub conversa_id: i64,
    pub json: String,
    pub gerado_em: OffsetDateTime,
}

/// O rascunho do campo de uma conversa (tabela `rascunho`; FC-519 do Kotlin): o texto (menções no
/// formato `@[Nome](id)`), a fila de anexos em JSON e a resposta ou encaminhamento pendente.
#[derive(Debug, Clone, PartialEq)]
pub struct RascunhoEntidade {
    /// A conta do rascunho (a chave é a conta e a conversa, como a do web; a versão 2 do esquema).
    pub usuario_id: i64,
    pub conversa_id: i64,
    pub texto: String,
    pub anexos_json: String,
    /// Código do tipo de referência pendente (`TipoReferencia`), ou nenhum.
    pub referencia_tipo: Option<i32>,
    pub referencia_mensagem_id: Option<i64>,
    pub atualizado_em: OffsetDateTime,
}
