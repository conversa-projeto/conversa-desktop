//! A sessão de quem entrou (TODO 2.2, FC-200; ≈ K `SessaoRepositorio.kt`).
//!
//! A sessão fica cifrada no [`SessaoStore`] (o token com a DPAPI, 1.12) e na memória, para o
//! cliente HTTP, que lê o token a cada requisição. Ao abrir o app, a guardada volta, e a pessoa
//! entra direto, sem a senha. O token em uso também fica no [`Sigilo`] do registro: se ele aparecer
//! em alguma linha, vira `***`.
//!
//! O fim da sessão (o 401, o vencimento e o "Sair da conta", 2.4) passa pelo
//! [`SessaoRepositorio::encerrar`]; quem o chama, com o socket e os dados da conta, é o
//! encerramento do núcleo (`crate::fim`).

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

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
    /// Por que a última sessão acabou.
    fim: Arc<Mutex<Option<MotivoDoFim>>>,
    /// A vez de mudar a sessão em uso entre o [`atualizar`](Self::atualizar) e o fim dela.
    gravacao: Arc<Mutex<()>>,
}

/// Por que a sessão acabou (≈ K `MotivoFimSessao`): a tela de login avisa a que expirou.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotivoDoFim {
    /// A pessoa saiu da conta (ou trocou de servidor).
    Saiu,
    /// O servidor recusou o token (o 401) ou o `exp` dele passou: "Sua sessão expirou. Entre
    /// novamente."
    Expirou,
}

impl MotivoDoFim {
    /// O nome no registro.
    pub fn nome(self) -> &'static str {
        match self {
            Self::Saiu => "saiu",
            Self::Expirou => "expirou",
        }
    }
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
            fim: Arc::new(Mutex::new(None)),
            gravacao: Arc::new(Mutex::new(())),
        };
        repositorio.usar(guardada);
        repositorio
    }

    /// A sessão de agora (`None`: ninguém entrou, a tela de login).
    pub fn atual(&self) -> Option<Sessao> {
        self.atual.atual()
    }

    /// A sessão de agora e cada troca (entrar e o fim).
    pub fn assinar(&self) -> watch::Receiver<Option<Sessao>> {
        self.atual.assinar()
    }

    /// A sessão nova do login: fica guardada para a próxima abertura e, logo depois, vale (o token
    /// nas requisições). Se o cofre não gravar, a sessão vale até fechar o app, e o motivo vai
    /// para o registro: a pessoa entra de novo na próxima vez.
    pub async fn salvar(&self, sessao: Sessao) {
        tracing::info!(
            usuario = sessao.usuario_id,
            dispositivo = ?sessao.dispositivo_id,
            "sessão nova"
        );
        // Grava antes de publicar: quem vê a sessão (a janela, o fim da sessão da 2.4) já a encontra
        // no cofre, e um fim logo depois do login não é desfeito por uma gravação atrasada.
        if let Some(store) = self.store.clone() {
            let guardada = sessao.clone();
            let gravou = tokio::task::spawn_blocking(move || store.salvar(&guardada)).await;
            match gravou {
                Ok(Ok(())) => {}
                Ok(Err(erro)) => avisar_que_nao_gravou(&erro),
                Err(erro) => tracing::error!(%erro, "a gravação da sessão não terminou"),
            }
        }
        *trava(&self.fim) = None;
        self.usar(Some(sessao));
    }

    /// Muda os dados da sessão de agora (o nome, o e-mail e a foto do Perfil, 8.7) com `mudar`:
    /// vai ao cofre e vale. O token, a conta e o dispositivo ficam como estão (a sessão não conta
    /// como nova: nada de `PATCH /dispositivo` de novo). Sem sessão, ou com outra sessão quando
    /// chega a vez de gravar (saiu, ou saiu e entrou, no meio), nada muda: a conferência, a
    /// gravação e a troca ficam sob a mesma trava do fim da sessão, para o cofre apagado pelo
    /// "Sair da conta" não voltar com a sessão que acabou.
    pub async fn atualizar(&self, mudar: impl FnOnce(&mut Sessao)) {
        let Some(antes) = self.atual() else {
            return;
        };
        let mut sessao = antes.clone();
        mudar(&mut sessao);
        sessao.token = antes.token.clone();
        sessao.usuario_id = antes.usuario_id;
        sessao.dispositivo_id = antes.dispositivo_id;
        if sessao == antes {
            return;
        }
        let repositorio = self.clone();
        let feito = tokio::task::spawn_blocking(move || {
            let _vez = trava(&repositorio.gravacao);
            if repositorio.atual().as_ref() != Some(&antes) {
                return;
            }
            tracing::info!(usuario = sessao.usuario_id, "os dados da sessão mudaram");
            if let Some(store) = &repositorio.store
                && let Err(erro) = store.salvar(&sessao)
            {
                avisar_que_nao_gravou(&erro);
            }
            repositorio.usar(Some(sessao));
        })
        .await;
        if let Err(erro) = feito {
            tracing::error!(%erro, "a gravação dos dados da sessão não terminou");
        }
    }

    /// Por que a última sessão acabou (`None`: nenhuma acabou desde que o app abriu, ou já há uma
    /// nova). A tela de login mostra o aviso da que expirou.
    pub fn ultimo_fim(&self) -> Option<MotivoDoFim> {
        *trava(&self.fim)
    }

    /// Acaba com a sessão (2.4; ≈ K `SessaoRepositorio.encerrar`): o token sai das requisições e
    /// do [`Sigilo`], o cofre é apagado (o `dispositivo_id` fica nas preferências, DSK-40) e quem
    /// assina vê o `None` (a tela vai para o login). Quem fecha o socket e apaga os dados da conta
    /// antes e depois disto é o encerramento do núcleo (`crate::fim`). Sem sessão, nada muda.
    pub async fn encerrar(&self, motivo: MotivoDoFim) {
        let Some(sessao) = self.atual() else {
            return;
        };
        tracing::info!(usuario = sessao.usuario_id, motivo = motivo.nome(), "fim da sessão");
        *trava(&self.fim) = Some(motivo);
        {
            // A vez da gravação: um `atualizar` no meio não grava a sessão que acabou.
            let _vez = trava(&self.gravacao);
            self.usar(None);
        }
        let Some(store) = self.store.clone() else {
            return;
        };
        let apagou = tokio::task::spawn_blocking(move || store.limpar()).await;
        match apagou {
            Ok(Ok(())) => {}
            // O token vencido no disco não serve para nada (o servidor recusa), mas, na próxima
            // abertura, o app entraria com ele e cairia no 401 de novo.
            Ok(Err(erro)) => tracing::error!(%erro, "o cofre da sessão não foi apagado"),
            Err(erro) => tracing::error!(%erro, "o apagar do cofre da sessão não terminou"),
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

fn trava<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
