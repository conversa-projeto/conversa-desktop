//! A reação do núcleo aos eventos do sistema (TODO 1.18, FC-116; DSK-24). Os eventos chegam por
//! canal, do `conversa-sistema` (o Windows; o *fake* nos testes): cada um vai ao registro, com a
//! hora da linha, e o que muda algo reabre o socket na hora ou busca de novo o que se perdeu.
//!
//! | Evento | O que o núcleo faz |
//! |---|---|
//! | retomou | reabre o socket na hora: o de antes da suspensão morreu, mesmo que pareça aberto (a conexão nova ressincroniza, 1.15) |
//! | rede voltou | reabre na hora (o endereço pode ter mudado; a conexão nova ressincroniza) |
//! | sessão desbloqueada | com o socket aberto, ressincroniza; fora do ar, reabre na hora |
//! | suspendeu, sessão bloqueada, rede caiu | só o registro: fechar o socket nesses casos é a regra D14 (FC-609, 2.17) |
//!
//! O bloqueio e o desbloqueio também vão ao uso do app, pelo `Nucleo::ouvir_o_sistema`: bloqueada,
//! a minha presença vai inativa e sem conversa (2.16, `crate::uso`).
//!
//! Sem token, reabrir não faz nada (o `reconectar_agora` só vale com sessão).

use conversa_modelo::sistema::EventoDoSistema;
use conversa_rede::RealtimeClient;
use conversa_rede::tempo_real::EstadoConexao;
use tokio::runtime::Handle;
use tokio::sync::broadcast;
use tokio::sync::broadcast::error::RecvError;
use tokio::task::JoinHandle;

use crate::SyncManager;

/// O que o núcleo faz com um evento do sistema.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReacaoAoSistema {
    /// Só o registro.
    Nenhuma,
    /// Reabrir o socket agora, sem esperar o *backoff* (a conexão nova ressincroniza).
    Reconectar,
    /// Buscar de novo o que pode ter se perdido (o socket continua aberto).
    Ressincronizar,
}

impl ReacaoAoSistema {
    /// O que fazer com `evento`, com o socket em `estado`.
    pub fn para(evento: EventoDoSistema, estado: EstadoConexao) -> Self {
        match evento {
            EventoDoSistema::Retomou | EventoDoSistema::RedeVoltou => Self::Reconectar,
            EventoDoSistema::SessaoDesbloqueada if estado == EstadoConexao::Conectado => Self::Ressincronizar,
            EventoDoSistema::SessaoDesbloqueada => Self::Reconectar,
            EventoDoSistema::Suspendeu | EventoDoSistema::SessaoBloqueada | EventoDoSistema::RedeCaiu => Self::Nenhuma,
        }
    }

    /// O nome no registro.
    pub fn nome(self) -> &'static str {
        match self {
            Self::Nenhuma => "nenhuma",
            Self::Reconectar => "reconectar agora",
            Self::Ressincronizar => "ressincronizar",
        }
    }
}

/// Ouve `eventos` no runtime `rt` e reage até o canal fechar. Sem a sincronização (antes de ela
/// entrar no núcleo, Etapa 2), o desbloqueio com o socket aberto só vai ao registro.
pub fn reagir_ao_sistema(
    rt: &Handle,
    mut eventos: broadcast::Receiver<EventoDoSistema>,
    tempo_real: RealtimeClient,
    sincronizacao: Option<SyncManager>,
) -> JoinHandle<()> {
    let rt_da_tarefa = rt.clone();
    rt.spawn(async move {
        loop {
            match eventos.recv().await {
                Ok(evento) => reagir(&rt_da_tarefa, evento, &tempo_real, sincronizacao.as_ref()),
                Err(RecvError::Lagged(perdidos)) => {
                    // Não se sabe o que se perdeu: reabrir (que ressincroniza) é o mais seguro.
                    tracing::warn!(perdidos, "o núcleo perdeu eventos do sistema: reconectar agora");
                    tempo_real.reconectar_agora();
                }
                Err(RecvError::Closed) => break,
            }
        }
        tracing::debug!("os eventos do sistema acabaram");
    })
}

fn reagir(rt: &Handle, evento: EventoDoSistema, tempo_real: &RealtimeClient, sincronizacao: Option<&SyncManager>) {
    let estado = tempo_real.estado();
    let reacao = ReacaoAoSistema::para(evento, estado);
    tracing::info!(
        evento = evento.nome(),
        reacao = reacao.nome(),
        socket = ?estado,
        "evento do sistema"
    );
    match reacao {
        ReacaoAoSistema::Nenhuma => {}
        ReacaoAoSistema::Reconectar => tempo_real.reconectar_agora(),
        // Numa tarefa à parte: a próxima mudança não espera a sincronização terminar.
        ReacaoAoSistema::Ressincronizar => {
            if let Some(sincronizacao) = sincronizacao.cloned() {
                rt.spawn(async move { sincronizacao.ressincronizar().await });
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_tabela_das_reacoes() {
        use EstadoConexao::{Aguardando, Conectado, Conectando, Desconectado};
        use EventoDoSistema::*;
        for estado in [Desconectado, Conectando, Conectado, Aguardando] {
            assert_eq!(
                ReacaoAoSistema::para(Retomou, estado),
                ReacaoAoSistema::Reconectar,
                "{estado:?}"
            );
            assert_eq!(
                ReacaoAoSistema::para(RedeVoltou, estado),
                ReacaoAoSistema::Reconectar,
                "{estado:?}"
            );
            for evento in [Suspendeu, SessaoBloqueada, RedeCaiu] {
                assert_eq!(
                    ReacaoAoSistema::para(evento, estado),
                    ReacaoAoSistema::Nenhuma,
                    "{evento:?} {estado:?}"
                );
            }
        }
        assert_eq!(
            ReacaoAoSistema::para(SessaoDesbloqueada, Conectado),
            ReacaoAoSistema::Ressincronizar
        );
        for estado in [Desconectado, Conectando, Aguardando] {
            assert_eq!(
                ReacaoAoSistema::para(SessaoDesbloqueada, estado),
                ReacaoAoSistema::Reconectar,
                "{estado:?}"
            );
        }
    }
}
