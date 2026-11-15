//! O fim da sessão (TODO 2.4, FC-202, AUT-03, AUT-05; ≈ K `SessaoRepositorio`, `LimpezaSessao`).
//! O 401, o vencimento do token e o "Sair da conta" acabam com a sessão pelo mesmo caminho, nesta
//! ordem:
//! 1. o socket fecha **antes de tudo** (doc 08 §2.2, item 3: é o que libera o push dos outros
//!    aparelhos e para de usar o token vencido);
//! 2. a chamada acaba (6.2, pela [`ChamadaDaSessao`] que o `GerenciadorChamadas` liga): a mídia, o
//!    toque, os toasts e as janelas dela, sem REST (como o `sair()` do web);
//! 3. os toasts de mensagem da conta fecham todos (5.5), antes de a tela ir para o login (como o
//!    `sair()` do web, que limpa tudo antes do `auth.logout()`); o que estava a caminho não sai, e
//!    sem a sessão nenhum sai (o `ToastsDeMensagem::emitir`);
//! 4. a sessão acaba ([`SessaoRepositorio::encerrar`]): o token sai das requisições, o cofre é
//!    apagado e a tela vai para o login;
//! 5. os dados da conta somem do computador: o banco local (as conversas, as mensagens, os
//!    rascunhos e os resumos, W2) e, depois dele, o cache de anexos (os baixados e as URLs
//!    assinadas, 4.6; o download no meio não entra). O contador zera (5.6).
//!
//! O `dispositivo_id` fica nas preferências (DSK-40). Como no Kotlin, o fim pelo 401 também
//! apaga os dados: no computador compartilhado, quem entra depois pode ser outra pessoa.
//!
//! - **O 401** (o primeiro de um token, pelo `AvisoDeSessao`): o socket já fechou na hora do 401;
//!   aqui, o resto.
//! - **O vencimento:** o servidor não renova o token (S13). Quando faltam 15 min para o `exp`, o
//!   aviso ([`Nucleo::vencimento`](crate::Nucleo::vencimento)); no `exp`, o fim, sem esperar o
//!   401. A hora é conferida a cada 30 s, pelo relógio do sistema: o *timer* do `tokio` não conta
//!   o tempo com o computador suspenso.
//! - **Nunca relogar sozinho** (S14): a senha não fica guardada, e o fim só leva ao login.
//! - **Os outros erros** (500, 502, sem rede) não acabam com a sessão: só o 401 e o `exp`.

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::time::Duration;

use conversa_banco::Banco;
use conversa_modelo::Relogio;
use conversa_modelo::sessao::Sessao;
use conversa_rede::{RealtimeClient, SessaoExpirada};
use time::OffsetDateTime;
use tokio::runtime::Handle;
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::{broadcast, watch};
use tokio::task::JoinHandle;

use crate::Estado;
use crate::conversas::ConversasRepositorio;
use crate::downloads::DownloadsRepositorio;
use crate::envio::EnvioMensagens;
use crate::sessao::{MotivoDoFim, SessaoRepositorio};
use crate::sincronizacao::SyncManager;
use crate::toasts::ToastsDeMensagem;

/// Quanto antes do `exp` o aviso aparece e de quanto em quanto a hora é conferida.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigDoVencimento {
    /// O aviso "Sua sessão vence às hh:mm" (15 min, DSK-38).
    pub aviso_antes: time::Duration,
    /// A conferência da hora (30 s; os testes usam menos).
    pub conferir_a_cada: Duration,
}

impl Default for ConfigDoVencimento {
    fn default() -> Self {
        Self {
            aviso_antes: time::Duration::minutes(15),
            conferir_a_cada: Duration::from_secs(30),
        }
    }
}

/// A chamada que acaba com a sessão (TODO 6.2): o `GerenciadorChamadas` do `conversa-chamada`, que
/// depende deste crate (por isso a interface fica aqui, e ele se liga pelo
/// [`Nucleo::ligar_a_chamada`](crate::Nucleo::ligar_a_chamada)).
pub trait ChamadaDaSessao: Send + Sync {
    /// A sessão acabou (o 401, o vencimento, o "Sair da conta"): a chamada termina aqui, sem REST.
    /// O futuro acaba com ela já sem chamada.
    fn encerrar_pelo_fim_da_sessao(&self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>>;
}

/// Onde a chamada se liga ao fim da sessão: vazio até o gerenciador se ligar. A referência é
/// fraca: o núcleo não segura o gerenciador. Clonar é barato (os clones são o mesmo lugar).
#[derive(Clone, Default)]
pub(crate) struct LugarDaChamada(Arc<Mutex<Option<Weak<dyn ChamadaDaSessao>>>>);

impl LugarDaChamada {
    pub(crate) fn ligar(&self, chamada: Weak<dyn ChamadaDaSessao>) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(chamada);
    }

    fn atual(&self) -> Option<Arc<dyn ChamadaDaSessao>> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()?
            .upgrade()
    }
}

/// Quem acaba com a sessão: o socket, a chamada, a sessão e os dados da conta. Clonar é barato.
#[derive(Clone)]
pub(crate) struct Encerramento {
    pub(crate) sessao: SessaoRepositorio,
    pub(crate) tempo_real: RealtimeClient,
    pub(crate) banco: Option<Arc<Banco>>,
    /// Os anexos baixados (4.6): o cache some depois do banco.
    pub(crate) downloads: DownloadsRepositorio,
    /// A lista de conversas da tela (2.6): some com os dados da conta.
    pub(crate) conversas: ConversasRepositorio,
    /// A sincronização (2.7): o que ela guarda só na memória (a presença, as atividades, as
    /// chamadas pendentes) some também.
    pub(crate) sincronizacao: Option<SyncManager>,
    /// A fila de envio (2.8, 4.2): a barra dos arquivos da conta que saiu some na hora (3.24).
    pub(crate) envio: Option<EnvioMensagens>,
    /// Os toasts de mensagem (5.5): os da conta fecham todos.
    pub(crate) toasts: Option<ToastsDeMensagem>,
    /// A chamada (6.2): acaba logo depois do socket.
    pub(crate) chamada: LugarDaChamada,
}

impl Encerramento {
    /// Acaba com a sessão de agora, pelo `motivo` (sem sessão, nada muda).
    pub(crate) async fn encerrar(&self, motivo: MotivoDoFim) {
        if self.sessao.atual().is_none() {
            return;
        }
        self.tempo_real.desconectar();
        if let Some(chamada) = self.chamada.atual() {
            chamada.encerrar_pelo_fim_da_sessao().await;
        }
        // Os toasts da conta somem antes do login (e o que estava a caminho não sai).
        if let Some(toasts) = &self.toasts {
            toasts.fechar_todos();
        }
        self.sessao.encerrar(motivo).await;
        self.apagar_os_dados_da_conta().await;
        if let Some(envio) = &self.envio {
            envio.limpar_o_progresso();
        }
        match self.downloads.limpar().await {
            Ok(()) => tracing::info!("o cache de anexos da conta foi apagado"),
            Err(erro) => tracing::warn!(%erro, "o cache de anexos da conta não foi apagado por inteiro"),
        }
        self.conversas.limpar();
        if let Some(sincronizacao) = &self.sincronizacao {
            sincronizacao.limpar();
        }
    }

    async fn apagar_os_dados_da_conta(&self) {
        let Some(banco) = self.banco.clone() else {
            return;
        };
        let apagou = tokio::task::spawn_blocking(move || banco.apagar_tudo()).await;
        match apagou {
            Ok(Ok(())) => tracing::info!("os dados da conta foram apagados do computador"),
            Ok(Err(erro)) => tracing::error!(%erro, "o banco da conta não foi apagado"),
            Err(erro) => tracing::error!(%erro, "o apagar do banco da conta não terminou"),
        }
    }
}

/// Acaba com a sessão a cada aviso de sessão expirada (o 401 de uma rota autenticada, o tipo 0
/// do socket). A tarefa não termina sozinha: quem a criou a aborta.
pub(crate) fn encerrar_no_401(
    rt: &Handle,
    mut avisos: broadcast::Receiver<SessaoExpirada>,
    encerramento: Encerramento,
) -> JoinHandle<()> {
    rt.spawn(async move {
        // Perder avisos não muda nada: qualquer um deles acaba com a sessão. O canal fechado
        // (o núcleo acabou) termina a tarefa.
        while let Ok(_) | Err(RecvError::Lagged(_)) = avisos.recv().await {
            encerramento.encerrar(MotivoDoFim::Expirou).await;
        }
    })
}

/// Vigia o `exp` do token de cada sessão: o aviso em `vencimento` quando falta pouco e o fim
/// quando passa. A sessão sem `exp` legível não vence por aqui (fica para o 401).
pub(crate) fn vigiar_o_vencimento(
    rt: &Handle,
    mut sessao: watch::Receiver<Option<Sessao>>,
    encerramento: Encerramento,
    vencimento: Arc<Estado<Option<OffsetDateTime>>>,
    relogio: Arc<dyn Relogio>,
    config: ConfigDoVencimento,
) -> JoinHandle<()> {
    rt.spawn(async move {
        loop {
            let exp = sessao.borrow_and_update().as_ref().and_then(conversa_sessao::expiracao);
            let Some(exp) = exp else {
                vencimento.definir(None);
                if sessao.changed().await.is_err() {
                    break;
                }
                continue;
            };
            let agora = relogio.agora();
            if agora >= exp {
                vencimento.definir(None);
                tracing::info!(%exp, "o token da sessão venceu");
                // A sessão muda para `None`, e a volta do laço espera a próxima.
                encerramento.encerrar(MotivoDoFim::Expirou).await;
                continue;
            }
            if exp - agora <= config.aviso_antes {
                if vencimento.definir(Some(exp)) {
                    tracing::info!(%exp, "a sessão vence logo");
                }
            } else {
                vencimento.definir(None);
            }
            tokio::select! {
                mudou = sessao.changed() => {
                    if mudou.is_err() {
                        break;
                    }
                }
                () = tokio::time::sleep(config.conferir_a_cada) => {}
            }
        }
    })
}
