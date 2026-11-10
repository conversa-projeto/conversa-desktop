//! O login (TODO 2.2, FC-200, AUT-01; ≈ K `AutenticacaoRepositorio.kt`).
//!
//! **A senha só passa por aqui a caminho do servidor**: não é guardada, nem no disco nem no
//! registro (D13). Ela vai no corpo do `POST /login`, cujo `Debug` mostra `***`, e some com ele.
//! O que fica é o token (no [`SessaoRepositorio`], cifrado com a DPAPI), o último login digitado e
//! o `dispositivo_id` da conta (nas preferências, DSK-40).
//!
//! O aparelho no `PATCH /dispositivo` é a 2.3 ([`AutenticacaoRepositorio::registrar_dispositivo`],
//! chamado pelo ciclo da sessão), o cadastro é a 2.5 e a saída é a 2.4.

use std::sync::Arc;

use conversa_modelo::Segredo;
use conversa_modelo::dispositivo::DescricaoDoAparelho;
use conversa_modelo::sessao::Sessao;
use conversa_rede::dto::{AlterarDispositivoRequisicao, LoginRequisicao};
use conversa_rede::{ConversaApi, ErroApi};
use conversa_sessao::PreferenciasStore;

use crate::SessaoRepositorio;

/// O login. Clonar é barato.
#[derive(Clone)]
pub struct AutenticacaoRepositorio {
    api: ConversaApi,
    sessao: SessaoRepositorio,
    /// `None`: só na memória (os testes, ou as preferências que não abriram).
    preferencias: Option<Arc<PreferenciasStore>>,
}

impl AutenticacaoRepositorio {
    pub(crate) fn new(
        api: ConversaApi,
        sessao: SessaoRepositorio,
        preferencias: Option<Arc<PreferenciasStore>>,
    ) -> Self {
        Self {
            api,
            sessao,
            preferencias,
        }
    }

    /// O último login digitado (só o login), para preencher o campo.
    pub fn ultimo_login(&self) -> Option<String> {
        self.preferencias.as_ref().and_then(|p| p.ler().ultimo_login)
    }

    /// `POST /login {login, senha, dispositivo_id}` (doc 01 §2.1).
    /// - o login vai sem os espaços das pontas;
    /// - o `dispositivo_id` é o guardado para esta conta, para o servidor reaproveitar o mesmo
    ///   registro do aparelho.
    ///
    /// Aceito, guarda a sessão, o dispositivo e o login digitado. A recusa volta como veio do
    /// servidor (a tela escolhe o texto).
    pub async fn entrar(&self, login: &str, senha: &str) -> Result<Sessao, ErroApi> {
        let usuario = login.trim().to_string();
        let guardado = self
            .preferencias
            .as_ref()
            .and_then(|p| p.ler().dispositivo_de(&usuario));
        // O login digitado ajuda a ver um teclado que trocou o texto; a senha, nunca.
        tracing::info!(usuario = %usuario, dispositivo = ?guardado, "login");
        let corpo = LoginRequisicao {
            login: usuario.clone(),
            senha: senha.to_string(),
            dispositivo_id: guardado,
        };
        let resposta = match self.api.login(&corpo).await {
            Ok(resposta) => resposta,
            Err(erro) => {
                tracing::info!(erro = %erro.para_registro(), "login recusado");
                return Err(erro);
            }
        };
        drop(corpo);

        let dispositivo_id = resposta.dispositivo.as_ref().map(|d| d.id).or(guardado);
        self.lembrar(&usuario, dispositivo_id).await;
        let sessao = Sessao {
            token: Segredo::new(resposta.token.valor()),
            usuario_id: resposta.id,
            nome: resposta.nome,
            email: resposta.email,
            telefone: resposta.telefone,
            avatar_identificador: resposta.avatar_identificador,
            dispositivo_id,
        };
        self.sessao.salvar(sessao.clone()).await;
        Ok(sessao)
    }

    /// `PATCH /dispositivo {id, nome, modelo, versao_so, plataforma}` (AUT-04; doc 01 §7.3; ≈ K
    /// `registrarDispositivo`): o `aparelho` cortado nos limites das colunas (acima deles, o
    /// servidor responde 500), sem o campo vazio e **sem o `token_fcm`** (o desktop não usa FCM).
    /// Sem sessão, ou sem o `dispositivo_id` (o servidor que não devolve), não manda nada. Quem
    /// chama a cada início de sessão é o ciclo da sessão do núcleo.
    pub async fn registrar_dispositivo(&self, aparelho: &DescricaoDoAparelho) -> Result<(), ErroApi> {
        let Some(id) = self.sessao.atual().and_then(|s| s.dispositivo_id) else {
            tracing::info!("a sessão não tem dispositivo: o aparelho não vai ao servidor");
            return Ok(());
        };
        let aparelho = aparelho.nos_limites();
        let corpo = AlterarDispositivoRequisicao {
            id,
            nome: preenchido(aparelho.nome),
            modelo: preenchido(aparelho.modelo),
            versao_so: preenchido(aparelho.versao_so),
            plataforma: preenchido(aparelho.plataforma),
        };
        match self.api.alterar_dispositivo(&corpo).await {
            Ok(_) => {
                tracing::info!(
                    dispositivo = id,
                    versao_so = ?corpo.versao_so,
                    plataforma = ?corpo.plataforma,
                    "aparelho registrado"
                );
                Ok(())
            }
            Err(erro) => {
                tracing::info!(dispositivo = id, erro = %erro.para_registro(), "o aparelho não foi registrado");
                Err(erro)
            }
        }
    }

    /// Guarda o login digitado e o dispositivo da conta. Sem gravar, o login segue: na próxima
    /// vez, o campo vem vazio e o servidor cria outro dispositivo.
    async fn lembrar(&self, usuario: &str, dispositivo_id: Option<i64>) {
        let Some(preferencias) = self.preferencias.clone() else {
            return;
        };
        let usuario = usuario.to_string();
        let gravou = tokio::task::spawn_blocking(move || {
            preferencias.alterar(|p| {
                p.ultimo_login = Some(usuario.clone());
                if let Some(id) = dispositivo_id {
                    p.guardar_dispositivo(&usuario, id);
                }
            })
        })
        .await;
        match gravou {
            Ok(Ok(())) => {}
            Ok(Err(erro)) => tracing::error!(%erro, "o login e o dispositivo não foram guardados"),
            Err(erro) => tracing::error!(%erro, "a gravação das preferências não terminou"),
        }
    }
}

/// O campo vazio não vai (o servidor guardaria o vazio no lugar do que já tem).
fn preenchido(texto: String) -> Option<String> {
    (!texto.is_empty()).then_some(texto)
}
