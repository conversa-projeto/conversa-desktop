//! A API REST do Conversa, tipada (≈ K `ConversaApi.kt`; doc 01 §4): um método por rota, com o
//! caminho relativo a `<base>/api/`, o DTO de ida e o de volta.
//!
//! Na 1.8, o esqueleto e as rotas da sessão. Cada etapa acrescenta as rotas que usa, no bloco da
//! área (como no Kotlin). O token, a *query*, os prazos e o registro são do [`ClienteHttp`]; cada
//! rota diz a sua [`Rota`] (autenticada, pública ou o login), que marca as públicas e classifica a
//! falha como [`ErroApi`] (1.9).

use serde::de::DeserializeOwned;

use crate::dto::{CadastroDto, CadastroRequisicao, LoginRequisicao, LoginResposta, RecursosDto, UsuarioDto};
use crate::erro::{ErroApi, Rota};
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
    pub async fn login(&self, corpo: &LoginRequisicao) -> Result<LoginResposta, ErroApi> {
        let resposta: LoginResposta = self
            .json(Rota::Login, Requisicao::api(Method::POST, "login").json(corpo))
            .await?;
        if resposta.token.esta_vazio() {
            tracing::warn!("o login respondeu 200 sem o token");
            return Err(ErroApi::RespostaInvalida {
                motivo: "o login veio sem o token".into(),
            });
        }
        Ok(resposta)
    }

    /// `GET /cadastro` (pública, §2.6): o cadastro pela tela de login está aberto?
    pub async fn cadastro(&self) -> Result<CadastroDto, ErroApi> {
        self.json(Rota::Publica, Ok(Requisicao::api(Method::GET, "cadastro")))
            .await
    }

    /// `PUT /usuario` (pública, §2.5). Não devolve token: depois, o login.
    pub async fn cadastrar(&self, corpo: &CadastroRequisicao) -> Result<UsuarioDto, ErroApi> {
        self.json(Rota::Publica, Requisicao::api(Method::PUT, "usuario").json(corpo))
            .await
    }

    /// `GET /usuario/permissoes` (linha 47 do §4): os códigos das permissões da conta, as de uso
    /// e as de administração (§13.1).
    pub async fn minhas_permissoes(&self) -> Result<Vec<String>, ErroApi> {
        self.json(
            Rota::Autenticada,
            Ok(Requisicao::api(Method::GET, "usuario/permissoes")),
        )
        .await
    }

    // --- Sistema (doc 01 §13) ---

    /// `GET /recursos` (§13.3; linha 75 do §4): o que está configurado no servidor (a transcrição,
    /// a IA de conversa e a base de conhecimento), para qualquer conta. Diz se está configurado,
    /// não se responde. Quem guarda e mostra é o FC-419; `conhecimento` não quer dizer `ia`
    /// (pegadinha 102).
    pub async fn recursos(&self) -> Result<RecursosDto, ErroApi> {
        self.json(Rota::Autenticada, Ok(Requisicao::api(Method::GET, "recursos")))
            .await
    }

    // --- Por baixo ---

    /// Envia a requisição de uma rota do tipo `rota` (a pública sem o token) e lê o JSON. A
    /// requisição chega como `Result` porque o corpo JSON pode não montar.
    async fn json<T: DeserializeOwned>(
        &self,
        rota: Rota,
        requisicao: Result<Requisicao, FalhaHttp>,
    ) -> Result<T, ErroApi> {
        let requisicao = requisicao.map_err(|falha| classificar(falha, rota))?;
        let requisicao = if rota.e_publica() {
            requisicao.publica()
        } else {
            requisicao
        };
        self.http
            .json(requisicao)
            .await
            .map_err(|falha| classificar(falha, rota))
    }
}

/// O [`ErroApi`] da falha, com o texto técnico do servidor no registro (a pessoa vê a mensagem
/// própria; o status já está na linha do cliente HTTP).
fn classificar(falha: FalhaHttp, rota: Rota) -> ErroApi {
    let erro = ErroApi::classificar(falha, rota);
    if erro.vale_registrar() {
        tracing::warn!("erro da API: {}", erro.para_registro());
    }
    erro
}
