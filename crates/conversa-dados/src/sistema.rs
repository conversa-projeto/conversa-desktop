//! A reação do núcleo aos eventos do sistema (TODO 1.18 e 2.17, FC-116, FC-609; DSK-24). Os
//! eventos chegam por canal, do `conversa-sistema` (o Windows; o *fake* nos testes): cada um vai ao
//! registro, com a hora da linha, e o que muda algo reabre o socket na hora ou busca de novo o que
//! se perdeu.
//!
//! | Evento | O que o núcleo faz |
//! |---|---|
//! | suspendeu, sessão bloqueada | com a regra D14 valendo, ela fecha o socket (2.17, `crate::conexao`); sem ela, só o registro |
//! | retomou | com a regra D14 valendo e o aviso da suspensão, ela reabre; senão, reabre o socket na hora: o de antes da suspensão morreu, mesmo que pareça aberto (a conexão nova ressincroniza, 1.15) |
//! | sessão desbloqueada | com a regra D14 valendo, ela reabre; senão, com o socket aberto, ressincroniza, e fora do ar, reabre na hora |
//! | rede voltou | reabre na hora (o endereço pode ter mudado; a conexão nova ressincroniza) |
//! | rede caiu | só o registro |
//!
//! A regra D14 vale com sessão e sem chamada (`ConexaoTempoReal::regra_vale`). A suspensão vai à
//! conexão por aqui, na mesma tarefa que decide a reação: ao retomar, ela sabe se a regra tinha
//! fechado o socket. O bloqueio e o desbloqueio vão ao uso do app, pelo `Nucleo::ouvir_o_sistema`:
//! bloqueada, a minha presença vai inativa e sem conversa (2.16, `crate::uso`), e a regra fecha.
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
use crate::conexao::ConexaoTempoReal;

/// O que o núcleo faz com um evento do sistema.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReacaoAoSistema {
    /// Só o registro.
    Nenhuma,
    /// Reabrir o socket agora, sem esperar o *backoff* (a conexão nova ressincroniza).
    Reconectar,
    /// Buscar de novo o que pode ter se perdido (o socket continua aberto).
    Ressincronizar,
    /// A regra D14 fecha ou reabre o socket (2.17): aqui, só o registro.
    PelaRegraD14,
}

impl ReacaoAoSistema {
    /// O que fazer com `evento`, com o socket em `estado`; `pela_regra` diz que a regra D14 cuida
    /// dele (ela vale, e, ao retomar, tinha fechado o socket pela suspensão).
    pub fn para(evento: EventoDoSistema, estado: EstadoConexao, pela_regra: bool) -> Self {
        match evento {
            EventoDoSistema::Suspendeu
            | EventoDoSistema::SessaoBloqueada
            | EventoDoSistema::Retomou
            | EventoDoSistema::SessaoDesbloqueada
                if pela_regra =>
            {
                Self::PelaRegraD14
            }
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
            Self::PelaRegraD14 => "a regra D14",
        }
    }
}

/// Ouve `eventos` no runtime `rt` e reage até o canal fechar. Sem a sincronização (sem o banco), o
/// desbloqueio com o socket aberto só vai ao registro; sem a `conexao`, a regra D14 não vale.
pub fn reagir_ao_sistema(
    rt: &Handle,
    mut eventos: broadcast::Receiver<EventoDoSistema>,
    tempo_real: RealtimeClient,
    sincronizacao: Option<SyncManager>,
    conexao: Option<ConexaoTempoReal>,
) -> JoinHandle<()> {
    let rt_da_tarefa = rt.clone();
    rt.spawn(async move {
        loop {
            match eventos.recv().await {
                Ok(evento) => reagir(
                    &rt_da_tarefa,
                    evento,
                    &tempo_real,
                    sincronizacao.as_ref(),
                    conexao.as_ref(),
                ),
                Err(RecvError::Lagged(perdidos)) => {
                    // Não se sabe o que se perdeu: reabrir (que ressincroniza) é o mais seguro. Se a
                    // tarefa roda, o computador está acordado: a suspensão perdida não segura a regra.
                    tracing::warn!(perdidos, "o núcleo perdeu eventos do sistema: reconectar agora");
                    if let Some(conexao) = &conexao {
                        conexao.definir_suspenso(false);
                    }
                    tempo_real.reconectar_agora();
                }
                Err(RecvError::Closed) => break,
            }
        }
        tracing::debug!("os eventos do sistema acabaram");
    })
}

fn reagir(
    rt: &Handle,
    evento: EventoDoSistema,
    tempo_real: &RealtimeClient,
    sincronizacao: Option<&SyncManager>,
    conexao: Option<&ConexaoTempoReal>,
) {
    let estado = tempo_real.estado();
    let pela_regra = conexao.is_some_and(|conexao| {
        let vale = conexao.regra_vale();
        match evento {
            EventoDoSistema::Suspendeu => {
                conexao.definir_suspenso(true);
                vale
            }
            // Só se a regra tinha fechado: sem o aviso da suspensão, o socket de antes ficou.
            EventoDoSistema::Retomou => conexao.definir_suspenso(false) && vale,
            EventoDoSistema::SessaoBloqueada | EventoDoSistema::SessaoDesbloqueada => vale,
            EventoDoSistema::RedeCaiu | EventoDoSistema::RedeVoltou => false,
        }
    });
    let reacao = ReacaoAoSistema::para(evento, estado, pela_regra);
    tracing::info!(
        evento = evento.nome(),
        reacao = reacao.nome(),
        socket = ?estado,
        "evento do sistema"
    );
    match reacao {
        ReacaoAoSistema::Nenhuma | ReacaoAoSistema::PelaRegraD14 => {}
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
            // Sem a regra D14 (sem sessão, ou com chamada): a tabela da 1.18.
            assert_eq!(
                ReacaoAoSistema::para(Retomou, estado, false),
                ReacaoAoSistema::Reconectar,
                "{estado:?}"
            );
            for evento in [Suspendeu, SessaoBloqueada, RedeCaiu] {
                assert_eq!(
                    ReacaoAoSistema::para(evento, estado, false),
                    ReacaoAoSistema::Nenhuma,
                    "{evento:?} {estado:?}"
                );
            }
            // A rede é sempre da reação, com a regra ou sem.
            for pela_regra in [false, true] {
                assert_eq!(
                    ReacaoAoSistema::para(RedeVoltou, estado, pela_regra),
                    ReacaoAoSistema::Reconectar,
                    "{estado:?}"
                );
                assert_eq!(
                    ReacaoAoSistema::para(RedeCaiu, estado, pela_regra),
                    ReacaoAoSistema::Nenhuma
                );
            }
            // Com a regra: ela fecha e reabre.
            for evento in [Suspendeu, SessaoBloqueada, Retomou, SessaoDesbloqueada] {
                assert_eq!(
                    ReacaoAoSistema::para(evento, estado, true),
                    ReacaoAoSistema::PelaRegraD14,
                    "{evento:?} {estado:?}"
                );
            }
        }
        assert_eq!(
            ReacaoAoSistema::para(SessaoDesbloqueada, Conectado, false),
            ReacaoAoSistema::Ressincronizar
        );
        for estado in [Desconectado, Conectando, Aguardando] {
            assert_eq!(
                ReacaoAoSistema::para(SessaoDesbloqueada, estado, false),
                ReacaoAoSistema::Reconectar,
                "{estado:?}"
            );
        }
        assert_eq!(ReacaoAoSistema::PelaRegraD14.nome(), "a regra D14");
    }
}
