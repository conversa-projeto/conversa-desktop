//! O ciclo da sessão (TODO 2.3 e 2.7, FC-201, FC-205; ≈ K `IniciadorSessao` em
//! `sessao/CicloSessao.kt` e a parte da sessão da `ConexaoTempoReal.kt`): o que acompanha cada
//! sessão, no login e ao abrir o app com a sessão guardada.
//!
//! - **O socket do tempo real** (2.7, doc 07 §3.2): liga com o token de cada sessão nova (o
//!   `RealtimeClient` reabre quando o token muda, e o servidor não aceita outro login na mesma
//!   conexão) e desliga quando a sessão acaba. O fim da sessão já fecha o socket antes de tudo
//!   (`crate::fim`); aqui, o fechar de novo não muda nada. A regra D14 (fechar ao bloquear, ao
//!   suspender, depois de 10 min parado) entra na 2.17.
//! - **O usuário da sessão**, que a sincronização e a presença usam.
//! - **O `PATCH /dispositivo`** (2.3, AUT-04; doc 01 §7.3), quando o `main` deu o aparelho: o nome
//!   do computador, o modelo, a versão do sistema e a plataforma, para a lista de aparelhos da
//!   conta. Uma sessão conta como nova quando muda a conta ou o dispositivo: salvar de novo a
//!   mesma não repete o `PATCH`. A falha só vai ao registro (como no Kotlin): o app segue, e a
//!   próxima sessão tenta de novo.

use std::sync::Arc;

use conversa_modelo::dispositivo::DescricaoDoAparelho;
use conversa_modelo::sessao::Sessao;
use conversa_rede::{RealtimeClient, Token};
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
    pub(crate) tempo_real: RealtimeClient,
    pub(crate) usuario: Arc<Estado<Option<i64>>>,
}

/// Ouve a `sessao` no runtime `rt` e, a cada mudança, acerta o socket, o usuário e o aparelho. A
/// tarefa não termina sozinha (quem guarda a sessão vive com o núcleo): quem a criou a aborta.
pub(crate) fn iniciar(
    rt: &Handle,
    mut sessao: watch::Receiver<Option<Sessao>>,
    ciclo: CicloDaSessao,
) -> JoinHandle<()> {
    rt.spawn(async move {
        let mut anterior: Chave = None;
        let mut token_ligado: Option<Token> = None;
        loop {
            let atual = sessao.borrow_and_update().clone();
            ciclo.usuario.definir(atual.as_ref().map(|s| s.usuario_id));

            let token = atual.as_ref().map(|s| Token::new(s.token.valor()));
            if token != token_ligado {
                match &token {
                    Some(token) => ciclo.tempo_real.conectar(token.clone()),
                    None => ciclo.tempo_real.desconectar(),
                }
                token_ligado = token;
            }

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
