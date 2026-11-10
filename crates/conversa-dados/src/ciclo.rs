//! O ciclo da sessão (TODO 2.3, FC-201; ≈ K `IniciadorSessao` em `sessao/CicloSessao.kt`): o
//! que roda a cada início de sessão, no login e ao abrir o app com a sessão guardada.
//!
//! Na 2.3, só o `PATCH /dispositivo` (AUT-04; doc 01 §7.3): o nome do computador, o modelo, a
//! versão do sistema e a plataforma, para a lista de aparelhos da conta. O socket do tempo real
//! entra aqui na 2.7 e a sincronização na Etapa 2.
//!
//! Uma sessão conta como nova quando muda a conta ou o dispositivo: salvar de novo a mesma não
//! repete o `PATCH`. A falha só vai ao registro (como no Kotlin): o app segue, e a próxima sessão
//! tenta de novo.

use conversa_modelo::dispositivo::DescricaoDoAparelho;
use conversa_modelo::sessao::Sessao;
use tokio::runtime::Handle;
use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::AutenticacaoRepositorio;

/// A conta e o dispositivo da sessão: o que faz uma sessão contar como nova.
type Chave = Option<(i64, Option<i64>)>;

fn chave(sessao: &Option<Sessao>) -> Chave {
    sessao.as_ref().map(|s| (s.usuario_id, s.dispositivo_id))
}

/// Ouve a `sessao` no runtime `rt` e, a cada sessão nova, manda o `aparelho` ao servidor. A
/// tarefa não termina sozinha (quem guarda a sessão vive com o núcleo): quem a criou a aborta.
pub(crate) fn iniciar(
    rt: &Handle,
    mut sessao: watch::Receiver<Option<Sessao>>,
    autenticacao: AutenticacaoRepositorio,
    aparelho: DescricaoDoAparelho,
) -> JoinHandle<()> {
    rt.spawn(async move {
        let mut anterior: Chave = None;
        loop {
            let atual = chave(&sessao.borrow_and_update());
            if atual != anterior {
                anterior = atual;
                if atual.is_some() {
                    // A falha já foi ao registro; o app segue sem a linha atualizada.
                    let _ = autenticacao.registrar_dispositivo(&aparelho).await;
                }
            }
            if sessao.changed().await.is_err() {
                break;
            }
        }
    })
}
