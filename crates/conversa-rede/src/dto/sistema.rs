//! As atividades, as permissões, os parâmetros, os recursos e o SIP (doc 01 §12, §13, §14; K
//! `SistemaDtos.kt`). Chaves, tokens e senhas são [`Segredo`]: o `Debug` não mostra.

use conversa_modelo::{Segredo, UrlAssinada};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use crate::json::{data_opcional, nulo_e_padrao, verdadeiro};

/// `GET /recursos`: o que está configurado no servidor (não diz se responde).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
pub struct RecursosDto {
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub transcricao: bool,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub ia: bool,
    /// A base de conhecimento dos bots; pode vir `true` com `ia: false` (doc 01 §13.3).
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub conhecimento: bool,
}

/// Um item de `GET /atividades`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct AtividadeDto {
    pub id: i64,
    pub tipo: i32,
    #[serde(default, deserialize_with = "data_opcional")]
    pub criado_em: Option<OffsetDateTime>,
    /// Desde `ef13c22`, no lugar do `nova`: pendente até concluir.
    #[serde(default, deserialize_with = "nulo_e_padrao")]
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

/// `GET /atividades/novas`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
pub struct QuantidadeDto {
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub quantidade: i32,
}

/// `POST /atividades/reacoes-vistas`: as minhas mensagens com reação que apareceram na tela.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReacoesVistasRequisicao {
    pub mensagens: Vec<i64>,
}

/// A resposta do `POST /atividades/reacoes-vistas` e do `POST /atividade/concluir`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
pub struct ConcluidasDto {
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub concluidas: i32,
}

/// A resposta do `POST /atividades/vistas`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
pub struct VistasDto {
    #[serde(default, deserialize_with = "data_opcional")]
    pub vistas_em: Option<OffsetDateTime>,
}

/// Uma permissão do sistema; `uso` separa as de uso das de administração.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PermissaoDto {
    pub codigo: String,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub descricao: String,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub uso: bool,
}

/// Um item de `usuarios` em `GET /permissoes`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct UsuarioPermissoesDto {
    pub id: i64,
    pub nome: String,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub login: String,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub permissoes: Vec<String>,
    /// "Usuário desde".
    #[serde(default, deserialize_with = "data_opcional")]
    pub criado_em: Option<OffsetDateTime>,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub bot: bool,
    /// Os bytes dos arquivos que a pessoa enviou (`float8`: número inteiro ou com fração).
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub espaco: f64,
}

/// `GET /permissoes`.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
pub struct PermissoesDto {
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub permissoes: Vec<PermissaoDto>,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub usuarios: Vec<UsuarioPermissoesDto>,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub modo_aberto: bool,
}

/// `PUT /permissao/usuario` (o corpo e a resposta); no `DELETE`, os dois vão na query.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissaoUsuarioDto {
    pub usuario_id: i64,
    pub codigo: String,
}

/// `PUT /usuario/novo` (doc 01 §2.6; permissão `permissoes`): a pessoa (nome, login, e-mail e
/// senha) ou o bot (nome e instruções). Sem `permissoes`, o servidor dá o padrão (a pessoa com todas
/// as de uso; o bot com o básico); a lista vazia criaria a conta sem nenhuma (pegadinha 104), por
/// isso ela só vai quando a tela escolher. A senha não aparece no `Debug`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct NovoUsuarioRequisicao {
    pub nome: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub login: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub senha: Option<Segredo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar_anexo_id: Option<i64>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub bot: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instrucoes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permissoes: Option<Vec<String>>,
}

/// A resposta do `PUT /usuario/novo`: `{id, nome, login, bot}` (o `login` do bot é o que o
/// servidor inventou, ou `null`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct NovoUsuarioDto {
    pub id: i64,
    pub nome: String,
    #[serde(default)]
    pub login: Option<String>,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub bot: bool,
}

/// `GET /parametros` e a resposta do `PATCH` (doc 01 §13.2). Chave e tokens nunca voltam: só o
/// `…_configurad…`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ParametrosDto {
    pub fcm_project_id: Option<String>,
    pub fcm_client_email: Option<String>,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub fcm_private_key_configurada: bool,
    #[serde(default = "verdadeiro::padrao", deserialize_with = "verdadeiro::ou_nulo")]
    pub turn_forcar_relay: bool,
    pub transcritor_url: Option<String>,
    pub transcritor_idioma: Option<String>,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub gravacao_dias: i32,
    pub s3_bucket: Option<String>,
    pub ia_url: Option<String>,
    pub ia_modelo: Option<String>,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub ia_token_configurado: bool,
    #[serde(default = "verdadeiro::padrao", deserialize_with = "verdadeiro::ou_nulo")]
    pub cadastro_aberto: bool,
    pub ia_modelo_embeddings: Option<String>,
    pub ia_embeddings_url: Option<String>,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub ia_embeddings_token_configurado: bool,
}

/// `PATCH /parametros`: só os campos alterados. Os tokens e a chave só são gravados (`""` apaga o
/// token de embeddings).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct AlterarParametrosRequisicao {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fcm_project_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fcm_client_email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fcm_private_key: Option<Segredo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn_forcar_relay: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcritor_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcritor_idioma: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gravacao_dias: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ia_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ia_modelo: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ia_token: Option<Segredo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cadastro_aberto: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ia_modelo_embeddings: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ia_embeddings_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ia_embeddings_token: Option<Segredo>,
}

/// `POST /parametros/ia/testar` (W `testarIa`): o que está na tela, antes de salvar. Sem o
/// `token`, o servidor usa o salvo.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct TestarIaRequisicao {
    pub url: String,
    pub modelo: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<Segredo>,
}

/// A resposta do teste da IA: `ok` com a `resposta` do modelo, ou o `erro`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
pub struct TesteIaDto {
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub ok: bool,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub resposta: String,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub erro: String,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub milissegundos: i64,
}

/// `POST /parametros/ia/testar-embeddings` (W `testarEmbeddings`): o `url` próprio (vazio, o da
/// IA, `url_ia`). Com endereço próprio, o `token` é o dos embeddings; sem, o da IA.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct TestarEmbeddingsRequisicao {
    pub url: String,
    pub url_ia: String,
    pub modelo: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<Segredo>,
}

/// A resposta do teste dos embeddings: `ok` com as `dimensoes` do vetor, ou o `erro`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
pub struct TesteEmbeddingsDto {
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub ok: bool,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub dimensoes: i64,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub erro: String,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub milissegundos: i64,
}

/// `GET /sip`: a linha ou `{}` (então tudo é opcional). Com o TURN do PABX, opcional, que a mídia
/// das chamadas SIP usa no lugar do TURN do Conversa (doc 01 §14.1). As duas senhas só vêm ao dono.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
pub struct SipDto {
    pub id: Option<i64>,
    pub usuario_id: Option<i64>,
    pub sip_user: Option<String>,
    pub auth_user: Option<String>,
    pub sip_password: Option<Segredo>,
    pub display_name: Option<String>,
    pub domain: Option<String>,
    pub ws_server: Option<String>,
    pub ativo: Option<bool>,
    pub turn_server: Option<String>,
    pub turn_user: Option<String>,
    pub turn_password: Option<Segredo>,
}

/// `GET /sip/usuario?usuario_id=` e a resposta do `PUT` (doc 01 §14.1; permissão `sip`): o ramal da
/// pessoa na visão do administrador, **sem as senhas** (S40): só `tem_senha` e `tem_senha_turn`.
/// Sem ramal, `{}` (então tudo é opcional; [`SipUsuarioDto::tem_ramal`] diz). Não há campo de senha
/// aqui: se o servidor mandasse uma, ela nem seria lida.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
pub struct SipUsuarioDto {
    pub id: Option<i64>,
    pub usuario_id: Option<i64>,
    pub sip_user: Option<String>,
    pub auth_user: Option<String>,
    pub display_name: Option<String>,
    pub domain: Option<String>,
    pub ws_server: Option<String>,
    pub turn_server: Option<String>,
    pub turn_user: Option<String>,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub ativo: bool,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub tem_senha: bool,
    #[serde(default, deserialize_with = "nulo_e_padrao")]
    pub tem_senha_turn: bool,
}

impl SipUsuarioDto {
    /// A pessoa tem ramal (o `temRamal` do web: o `{}` não tem `id`).
    pub fn tem_ramal(&self) -> bool {
        self.id.is_some()
    }
}

/// `PUT /sip/usuario` (doc 01 §14.1): cria ou altera o ramal da pessoa. É um "substituir": os
/// opcionais vazios vão `null` (como o web); as senhas `null` mantêm as salvas. O TURN sem servidor
/// não leva usuário nem senha. As senhas não aparecem no `Debug`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SalvarSipUsuarioRequisicao {
    pub usuario_id: i64,
    pub sip_user: String,
    pub sip_password: Option<Segredo>,
    pub domain: String,
    pub ws_server: String,
    pub auth_user: Option<String>,
    pub display_name: Option<String>,
    pub turn_server: Option<String>,
    pub turn_user: Option<String>,
    pub turn_password: Option<Segredo>,
    pub ativo: bool,
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn segredos_nao_aparecem_no_debug() {
        let sip: SipDto = serde_json::from_str(
            r#"{"sip_user":"200","sip_password":"senha-do-ramal","turn_password":"senha-do-turn"}"#,
        )
        .expect("sip");
        assert!(!format!("{sip:?}").contains("senha-do"));
        assert_eq!(sip.sip_password.as_ref().map(Segredo::valor), Some("senha-do-ramal"));

        let pedido = AlterarParametrosRequisicao {
            ia_token: Some(Segredo::new("token-da-ia")),
            ..Default::default()
        };
        assert!(!format!("{pedido:?}").contains("token-da-ia"));
        assert_eq!(
            serde_json::to_string(&pedido).expect("json"),
            r#"{"ia_token":"token-da-ia"}"#
        );
    }

    #[test]
    fn as_senhas_da_administracao_nao_aparecem_no_debug_e_o_padrao_nao_vai() {
        let pessoa = NovoUsuarioRequisicao {
            nome: "Carla".into(),
            login: Some("carla".into()),
            email: Some("carla@exemplo.test".into()),
            senha: Some(Segredo::new("senha-da-carla")),
            ..NovoUsuarioRequisicao::default()
        };
        assert!(!format!("{pessoa:?}").contains("senha-da-carla"));
        assert_eq!(
            serde_json::to_string(&pessoa).expect("json"),
            r#"{"nome":"Carla","login":"carla","email":"carla@exemplo.test","senha":"senha-da-carla"}"#,
            "sem bot, sem avatar e sem a lista de permissões (o padrão do servidor)"
        );
        let bot = NovoUsuarioRequisicao {
            nome: "Assistente".into(),
            bot: true,
            instrucoes: Some("Ajuda.".into()),
            ..NovoUsuarioRequisicao::default()
        };
        assert_eq!(
            serde_json::to_string(&bot).expect("json"),
            r#"{"nome":"Assistente","bot":true,"instrucoes":"Ajuda."}"#
        );

        let ramal = SalvarSipUsuarioRequisicao {
            usuario_id: 8,
            sip_user: "1001".into(),
            sip_password: Some(Segredo::new("senha-do-ramal")),
            domain: "pbx.test".into(),
            ws_server: "wss://pbx.test/ws".into(),
            auth_user: None,
            display_name: None,
            turn_server: None,
            turn_user: None,
            turn_password: Some(Segredo::new("senha-do-turn")),
            ativo: true,
        };
        assert!(!format!("{ramal:?}").contains("senha-do"));
    }
}
