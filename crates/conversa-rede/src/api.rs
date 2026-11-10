//! A API REST do Conversa, tipada (≈ K `ConversaApi.kt`; doc 01 §4): um método por rota, com o
//! caminho relativo a `<base>/api/`, o DTO de ida e o de volta.
//!
//! Na 1.8, o esqueleto e as rotas da sessão. Cada etapa acrescenta as rotas que usa, no bloco da
//! área (como no Kotlin). O token, a *query*, os prazos e o registro são do [`ClienteHttp`]; as
//! rotas públicas são marcadas com [`Requisicao::publica`].

use crate::dto::{CadastroDto, CadastroRequisicao, LoginRequisicao, LoginResposta, UsuarioDto};
use crate::http::{ClienteHttp, FalhaHttp, Method, Requisicao};

/// As rotas do servidor. Clonar é barato (o mesmo [`ClienteHttp`]).
#[derive(Debug, Clone)]
pub struct ConversaApi {
    http: ClienteHttp,
}

impl ConversaApi {
    pub fn new(http: ClienteHttp) -> Self {
        Self { http }
    }

    /// O cliente de baixo, para o que não é rota da API (anexos, WHIP/WHEP).
    pub fn http(&self) -> &ClienteHttp {
        &self.http
    }

    // --- Sessão (doc 01 §2) ---

    /// `POST /login` (pública, §2.1). Sem token na resposta = resposta inválida (AUT-01).
    pub async fn login(&self, corpo: &LoginRequisicao) -> Result<LoginResposta, FalhaHttp> {
        let resposta: LoginResposta = self
            .http
            .json(Requisicao::api(Method::POST, "login").publica().json(corpo)?)
            .await?;
        if resposta.token.esta_vazio() {
            return Err(FalhaHttp::RespostaInvalida("o login veio sem o token".into()));
        }
        Ok(resposta)
    }

    /// `GET /cadastro` (pública, §2.6): o cadastro pela tela de login está aberto?
    pub async fn cadastro(&self) -> Result<CadastroDto, FalhaHttp> {
        self.http.json(Requisicao::api(Method::GET, "cadastro").publica()).await
    }

    /// `PUT /usuario` (pública, §2.5). Não devolve token: depois, o login.
    pub async fn cadastrar(&self, corpo: &CadastroRequisicao) -> Result<UsuarioDto, FalhaHttp> {
        self.http
            .json(Requisicao::api(Method::PUT, "usuario").publica().json(corpo)?)
            .await
    }

    /// `GET /usuario/permissoes` (linha 47 do §4): os códigos das permissões da conta, as de uso
    /// e as de administração (§13.1).
    pub async fn minhas_permissoes(&self) -> Result<Vec<String>, FalhaHttp> {
        self.http.json(Requisicao::api(Method::GET, "usuario/permissoes")).await
    }
}
