//! A sessão de quem entrou (TODO 2.2, FC-200; ≈ K `SessaoRepositorio.kt`).
//!
//! A sessão fica cifrada no [`SessaoStore`] (o token com a DPAPI, 1.12) e na memória, para o
//! cliente HTTP, que lê o token a cada requisição. Ao abrir o app, a guardada volta, e a pessoa
//! entra direto, sem a senha. O token em uso também fica no [`Sigilo`] do registro: se ele aparecer
//! em alguma linha, vira `***`.
//!
//! O fim da sessão (o 401, o vencimento e o "Sair da conta") é a 2.4.

use std::sync::Arc;

use conversa_modelo::sessao::Sessao;
use conversa_rede::Token;
use conversa_registro::Sigilo;
use conversa_sessao::{ErroSessao, SessaoStore};
use tokio::sync::watch;

use crate::Estado;

/// A chave do token da sessão no [`Sigilo`].
const SEGREDO_DA_SESSAO: &str = "sessao";

/// A sessão de agora. Clonar é barato (o mesmo estado).
#[derive(Clone)]
pub struct SessaoRepositorio {
    atual: Arc<Estado<Option<Sessao>>>,
    /// O token que o cliente HTTP manda (o mesmo estado do núcleo).
    token: Arc<Estado<Option<Token>>>,
    /// `None`: só na memória (os testes, ou o cofre que não abriu: a pessoa entra de novo a cada
    /// abertura).
    store: Option<Arc<SessaoStore>>,
    sigilo: Option<Sigilo>,
}

impl SessaoRepositorio {
    /// Lê a sessão guardada e põe o token dela nas requisições. A que não se lê (o arquivo de
    /// outra conta do Windows, ou de outra versão) conta como nenhuma: a pessoa entra de novo.
    pub(crate) fn carregar(
        store: Option<Arc<SessaoStore>>,
        token: Arc<Estado<Option<Token>>>,
        sigilo: Option<Sigilo>,
    ) -> Self {
        let guardada = match store.as_ref().map(|s| s.ler()) {
            Some(Ok(sessao)) => sessao,
            Some(Err(erro)) => {
                tracing::warn!(%erro, "a sessão guardada não se lê: a pessoa entra de novo");
                None
            }
            None => None,
        };
        match &guardada {
            Some(sessao) => tracing::info!(
                usuario = sessao.usuario_id,
                dispositivo = ?sessao.dispositivo_id,
                "sessão guardada"
            ),
            None => tracing::info!("sem sessão guardada"),
        }
        let repositorio = Self {
            atual: Arc::new(Estado::new(None)),
            token,
            store,
            sigilo,
        };
        repositorio.usar(guardada);
        repositorio
    }

    /// A sessão de agora (`None`: ninguém entrou, a tela de login).
    pub fn atual(&self) -> Option<Sessao> {
        self.atual.atual()
    }

    /// A sessão de agora e cada troca (entrar; a 2.4 acrescenta o fim).
    pub fn assinar(&self) -> watch::Receiver<Option<Sessao>> {
        self.atual.assinar()
    }

    /// A sessão nova do login: vale na hora (o token nas requisições) e fica guardada para a
    /// próxima abertura. Se o cofre não gravar, a sessão vale até fechar o app, e o motivo vai
    /// para o registro: a pessoa entra de novo na próxima vez.
    pub async fn salvar(&self, sessao: Sessao) {
        tracing::info!(
            usuario = sessao.usuario_id,
            dispositivo = ?sessao.dispositivo_id,
            "sessão nova"
        );
        self.usar(Some(sessao.clone()));
        let Some(store) = self.store.clone() else {
            return;
        };
        let gravou = tokio::task::spawn_blocking(move || store.salvar(&sessao)).await;
        match gravou {
            Ok(Ok(())) => {}
            Ok(Err(erro)) => avisar_que_nao_gravou(&erro),
            Err(erro) => tracing::error!(%erro, "a gravação da sessão não terminou"),
        }
    }

    /// Põe a sessão (ou nenhuma) em uso: o token nas requisições e no [`Sigilo`].
    fn usar(&self, sessao: Option<Sessao>) {
        let token = sessao.as_ref().map(|s| s.token.valor().to_string());
        if let Some(sigilo) = &self.sigilo {
            sigilo.guardar(SEGREDO_DA_SESSAO, token.as_deref());
        }
        self.token.definir(token.map(Token::new));
        self.atual.definir(sessao);
    }
}

fn avisar_que_nao_gravou(erro: &ErroSessao) {
    tracing::error!(%erro, "a sessão não foi guardada: vale até fechar o app");
}
