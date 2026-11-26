//! O que o servidor tem ligado (TODO 4.12, FC-419, GER-08; ≈ K `core/data`
//! `sistema/RecursosRepositorio.kt`; W `composables/useRecursos.ts`; doc 01 §13.3): o
//! `GET /recursos` → `{transcricao, ia, conhecimento}`.
//!
//! - **Quando lê:** no começo de cada sessão e a cada reconexão do socket (S10: o administrador pode
//!   ter ligado ou desligado a IA ou o transcritor com o app aberto). A primeira conexão da sessão
//!   não lê de novo: a leitura do começo já cobre.
//! - **Sem resposta** (a API subindo, sem rede): tenta de novo a cada 30 s até conseguir, como o
//!   Kotlin, e fica o que já se sabia. A sessão que muda larga a tentativa.
//! - **Antes de chegar** (e sem sessão), [`None`]: ainda não se sabe. Quem usa decide: as funções de
//!   IA (as sugestões de pasta da 3.23, o resumo) só aparecem com `ia` lido como ligado; o
//!   "Transcrever" (4.13) fica como estava até saber, como no Kotlin.
//! - **Presos à sessão:** outra conta não herda os da anterior (o servidor é o mesmo, mas a leitura
//!   pede o token).
//!
//! O que o servidor diz é o que está configurado, não se o serviço responde: o 400 da IA ou do
//! transcritor continua valendo como recusa (doc 01 §13.3).

use std::sync::Arc;
use std::time::Duration;

use conversa_modelo::sistema::Recursos;
use conversa_rede::ConversaApi;
use conversa_rede::tempo_real::EstadoConexao;
use tokio::runtime::Handle;
use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::Estado;

/// Como os recursos são lidos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigDosRecursos {
    /// Ler a cada sessão e a cada reconexão (o app liga). Desligado: [`None`] sempre, e nada é
    /// pedido (os testes que não são dos recursos).
    pub ler: bool,
    /// Quanto esperar para tentar de novo depois de uma falha (30 s, o `INTERVALO_MS` do Kotlin).
    pub repetir_apos: Duration,
}

impl Default for ConfigDosRecursos {
    fn default() -> Self {
        Self {
            ler: false,
            repetir_apos: Duration::from_secs(30),
        }
    }
}

/// Os recursos do servidor da sessão de agora.
#[derive(Clone)]
pub struct RecursosRepositorio {
    interno: Arc<Interno>,
}

struct Interno {
    api: ConversaApi,
    config: ConfigDosRecursos,
    recursos: Estado<Option<Recursos>>,
}

impl RecursosRepositorio {
    pub(crate) fn new(api: ConversaApi, config: ConfigDosRecursos) -> Self {
        Self {
            interno: Arc::new(Interno {
                api,
                config,
                recursos: Estado::new(None),
            }),
        }
    }

    /// Os de agora: [`None`] enquanto não chegaram (e sem sessão).
    pub fn recursos(&self) -> &Estado<Option<Recursos>> {
        &self.interno.recursos
    }

    /// A IA do servidor está ligada (o `recursos.ia` do web): falso enquanto não se sabe.
    pub fn ia_ligada(&self) -> bool {
        self.interno.recursos.atual().is_some_and(|r| r.ia)
    }

    /// Lê de novo agora (o Sistema salvou os parâmetros: a IA ou o transcritor podem ter ligado ou
    /// desligado). `false` se não deu (fica o que já se sabia).
    pub async fn recarregar(&self) -> bool {
        self.ler().await
    }

    /// Um `GET /recursos`; `false` se não deu (fica o que já se sabia).
    async fn ler(&self) -> bool {
        match self.interno.api.recursos().await {
            Ok(dto) => {
                let recursos = Recursos {
                    transcricao: dto.transcricao,
                    ia: dto.ia,
                    conhecimento: dto.conhecimento,
                };
                tracing::info!(
                    transcricao = recursos.transcricao,
                    ia = recursos.ia,
                    conhecimento = recursos.conhecimento,
                    "os recursos do servidor chegaram"
                );
                self.interno.recursos.definir(Some(recursos));
                true
            }
            Err(erro) => {
                tracing::warn!(%erro, "os recursos do servidor não vieram: fica o que já se sabia");
                false
            }
        }
    }

    /// Lê até conseguir, com a pausa entre as tentativas.
    async fn ler_ate_conseguir(&self) {
        while !self.ler().await {
            tokio::time::sleep(self.interno.config.repetir_apos).await;
        }
    }

    /// A tarefa que lê no começo de cada sessão e a cada reconexão. Sem a leitura ligada, nenhuma.
    pub(crate) fn iniciar(
        &self,
        rt: &Handle,
        mut usuario: watch::Receiver<Option<i64>>,
        mut conexao: watch::Receiver<EstadoConexao>,
    ) -> Option<JoinHandle<()>> {
        if !self.interno.config.ler {
            return None;
        }
        let repositorio = self.clone();
        Some(rt.spawn(async move {
            let mut de_quem: Option<i64> = None;
            // A sessão já teve o socket conectado: o próximo `Conectado` é uma reconexão.
            let mut ja_conectou = false;
            let mut reconectou = false;
            loop {
                let agora = *usuario.borrow_and_update();
                let ler = if agora != de_quem {
                    // Sessão nova (ou nenhuma): nada da anterior fica, e a conexão de agora não
                    // conta como reconexão (a leitura do começo já cobre).
                    de_quem = agora;
                    ja_conectou = *conexao.borrow_and_update() == EstadoConexao::Conectado;
                    repositorio.interno.recursos.definir(None);
                    agora.is_some()
                } else {
                    agora.is_some() && reconectou
                };
                reconectou = false;
                if ler {
                    // A sessão que muda no meio larga a leitura (e as tentativas).
                    tokio::select! {
                        biased;
                        mudou = usuario.changed() => {
                            if mudou.is_err() {
                                return;
                            }
                            continue;
                        }
                        () = repositorio.ler_ate_conseguir() => {}
                    }
                }
                tokio::select! {
                    mudou = usuario.changed() => if mudou.is_err() { return },
                    mudou = conexao.changed() => match mudou {
                        Ok(()) => {
                            if *conexao.borrow_and_update() == EstadoConexao::Conectado {
                                reconectou = ja_conectou;
                                ja_conectou = true;
                            }
                        }
                        Err(_) => return,
                    },
                }
            }
        }))
    }
}
