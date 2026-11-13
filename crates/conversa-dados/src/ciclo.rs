//! O ciclo da sessão (TODO 2.3 e 2.7, FC-201, FC-205; ≈ K `IniciadorSessao` em
//! `sessao/CicloSessao.kt`): o que acompanha cada sessão, no login e ao abrir o app com a sessão
//! guardada.
//!
//! - **O usuário da sessão**, que a sincronização, a presença e a conexão usam. O socket do tempo
//!   real liga depois de ele estar aqui (a decisão do socket, com a regra D14, é da
//!   `crate::conexao` desde a 2.17).
//! - **O `PATCH /dispositivo`** (2.3, AUT-04; doc 01 §7.3), quando o `main` deu o aparelho: o nome
//!   do computador, o modelo, a versão do sistema e a plataforma, para a lista de aparelhos da
//!   conta. Uma sessão conta como nova quando muda a conta ou o dispositivo: salvar de novo a
//!   mesma não repete o `PATCH`. A falha só vai ao registro (como no Kotlin): o app segue, e a
//!   próxima sessão tenta de novo.

use std::sync::Arc;

use conversa_modelo::dispositivo::DescricaoDoAparelho;
use conversa_modelo::sessao::Sessao;
use tokio::runtime::Handle;
use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::{AutenticacaoRepositorio, Estado};

/// A conta e o dispositivo da sessão: o que faz uma sessão contar como nova.
type Chave = Option<(i64, Option<i64>)>;

fn chave(sessao: &Option<Sessao>) -> Chave {
    sessao.as_ref().map(|s| (s.usuario_id, s.dispositivo_id))
}

/// O que o ciclo da sessão mexe.
pub(crate) struct CicloDaSessao {
    pub(crate) autenticacao: AutenticacaoRepositorio,
    /// `None`: sem o `PATCH /dispositivo` (os testes que não são dele).
    pub(crate) aparelho: Option<DescricaoDoAparelho>,
    pub(crate) usuario: Arc<Estado<Option<i64>>>,
}

/// Ouve a `sessao` no runtime `rt` e, a cada mudança, acerta o usuário e o aparelho. A tarefa não
/// termina sozinha (quem guarda a sessão vive com o núcleo): quem a criou a aborta.
pub(crate) fn iniciar(
    rt: &Handle,
    mut sessao: watch::Receiver<Option<Sessao>>,
    ciclo: CicloDaSessao,
) -> JoinHandle<()> {
    rt.spawn(async move {
        let mut anterior: Chave = None;
        loop {
            let atual = sessao.borrow_and_update().clone();
            ciclo.usuario.definir(atual.as_ref().map(|s| s.usuario_id));

            let nova = chave(&atual);
            if nova != anterior {
                anterior = nova;
                if let (Some(aparelho), true) = (&ciclo.aparelho, nova.is_some()) {
                    // A falha já foi ao registro; o app segue sem a linha atualizada.
                    let _ = ciclo.autenticacao.registrar_dispositivo(aparelho).await;
                }
            }
            if sessao.changed().await.is_err() {
                break;
            }
        }
    })
}
