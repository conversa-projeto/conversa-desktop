//! As mensagens de uma conversa (TODO 3.3, FC-301, MSG-01; ≈ K `core/data`
//! `mensagens/MensagensRepositorio.kt`). O banco local é a fonte da tela; a rede só acrescenta.
//!
//! O `GET /mensagens` devolve no máximo 100, sempre da mais antiga para a mais nova, e **inclui** a
//! mensagem de referência (doc 01 §10.4):
//! - ao abrir, as [`RECENTES`] mais recentes (o que já está no banco aparece antes);
//! - rolou para cima, as [`PAGINA`] até a primeira salva, sem a repetida;
//! - depois de um salto (7.5), as [`PAGINA`] a partir da última salva, sem a repetida.
//!
//! A referência é a primeira (ou a última) mensagem do servidor já salva **na ordem do chat** (W
//! `utils/ordemMensagens.ts`): o servidor pagina pela posição dela. Veio menos que o pedido, a
//! conversa acabou para aquele lado ([`Pagina::ponta`]).
//!
//! Quem observa uma conversa ([`MensagensRepositorio::observar`]) recebe a lista do banco de agora
//! e de novo a cada escrita nas mensagens: as cargas daqui, a sincronização, o envio.
//!
//! As que eu vi ([`MensagensRepositorio::marcar_vistas`], 3.10) vão ao servidor uma por uma, e só
//! a que ele marcou fica vista no banco.

use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use conversa_banco::{Banco, Tabela};
use conversa_modelo::mensagem::Mensagem;
use conversa_rede::{ConversaApi, ErroApi};
use tokio::runtime::Handle;
use tokio::sync::{Notify, watch};
use tokio::task::AbortHandle;

use crate::canais::Estado;
use crate::mapeadores::{entidade_para_mensagem, mensagem_para_entidade};
use crate::no_banco::{Gravacao, no_banco, no_banco_da_conta};

/// Ao abrir a conversa: quantas das mais recentes.
pub const RECENTES: u32 = 80;
/// Rolando (para cima ou, depois de um salto, para baixo): quantas de cada vez, com a referência.
pub const PAGINA: u32 = 60;

/// A lista de uma conversa, na ordem do chat.
pub type ListaDeMensagens = Arc<Vec<Mensagem>>;

/// O que uma carga trouxe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pagina {
    /// Quantas mensagens chegaram, sem a de referência (que vem repetida).
    pub novas: usize,
    /// Veio menos que o pedido: não há mais nada para aquele lado (o começo da conversa, para
    /// cima; a mais nova, para baixo).
    pub ponta: bool,
}

/// As mensagens das conversas: as cargas pelo `GET /mensagens` e a lista de cada conversa aberta.
#[derive(Clone)]
pub struct MensagensRepositorio {
    interno: Arc<Interno>,
}

struct Interno {
    rt: Handle,
    api: ConversaApi,
    banco: Arc<Banco>,
    /// As conversas que alguma tela observa agora (as que caíram saem no próximo `observar`).
    observadas: Mutex<Vec<Weak<Observada>>>,
    /// As mensagens que foram (ou estão indo) como vistas nesta conta.
    vistas: Mutex<Vistas>,
}

/// As mensagens já pedidas como vistas (K `jaPedidas`; W `marcandoVisualizacao`). A tela pede de
/// novo a cada rolagem, e a lista dela chega um pouco depois do banco: sem isto, a mesma iria duas
/// vezes. A que falhou sai e pode ir de novo; tudo sai quando a conta muda (a geração do banco).
#[derive(Default)]
struct Vistas {
    geracao: u64,
    ids: HashSet<i64>,
}

/// As mensagens que um [`MensagensRepositorio::marcar_vistas`] reservou e o servidor ainda não
/// marcou: saem das [`Vistas`] quando ele termina, ou quando cai no meio (a tarefa abortada).
struct Reserva {
    interno: Arc<Interno>,
    pendentes: Vec<i64>,
}

impl Drop for Reserva {
    fn drop(&mut self) {
        let mut vistas = travar(&self.interno.vistas);
        for id in &self.pendentes {
            vistas.ids.remove(id);
        }
    }
}

/// Uma conversa observada: a lista dela e o aviso de que as mensagens do banco mudaram.
struct Observada {
    conversa_id: i64,
    lista: Estado<Option<ListaDeMensagens>>,
    mudou: Notify,
}

/// A lista de uma conversa enquanto alguém a guarda ([`MensagensRepositorio::observar`]). Cai com
/// quem a guarda (a tela fechou), e a releitura para.
pub struct Observacao {
    observada: Arc<Observada>,
    tarefa: AbortHandle,
}

impl Observacao {
    /// A lista na ordem do chat; `None` antes da primeira leitura do banco.
    pub fn assinar(&self) -> watch::Receiver<Option<ListaDeMensagens>> {
        self.observada.lista.assinar()
    }
}

impl Drop for Observacao {
    fn drop(&mut self) {
        self.tarefa.abort();
    }
}

fn travar<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl MensagensRepositorio {
    pub(crate) fn new(rt: Handle, api: ConversaApi, banco: Arc<Banco>) -> Self {
        let interno = Arc::new(Interno {
            rt,
            api,
            banco: Arc::clone(&banco),
            observadas: Mutex::new(Vec::new()),
            vistas: Mutex::new(Vistas::default()),
        });
        // Fraco: o aviso fica guardado no banco, que o `Interno` segura.
        let fraco: Weak<Interno> = Arc::downgrade(&interno);
        banco.ao_mudar(move |tabelas| {
            if tabelas.contains(&Tabela::Mensagem)
                && let Some(interno) = fraco.upgrade()
            {
                for observada in travar(&interno.observadas).iter().filter_map(Weak::upgrade) {
                    observada.mudou.notify_one();
                }
            }
        });
        Self { interno }
    }

    /// Passa a observar a conversa `conversa_id`: a lista do banco agora e a cada escrita nas
    /// mensagens, até a [`Observacao`] cair.
    pub fn observar(&self, conversa_id: i64) -> Observacao {
        let observada = Arc::new(Observada {
            conversa_id,
            lista: Estado::new(None),
            mudou: Notify::new(),
        });
        {
            let mut observadas = travar(&self.interno.observadas);
            observadas.retain(|o| o.strong_count() > 0);
            observadas.push(Arc::downgrade(&observada));
        }
        let tarefa = self
            .interno
            .rt
            .spawn(reler(Arc::clone(&self.interno.banco), Arc::clone(&observada)));
        Observacao {
            observada,
            tarefa: tarefa.abort_handle(),
        }
    }

    /// Ao abrir a conversa: as [`RECENTES`] mais recentes.
    pub async fn carregar_recentes(&self, conversa_id: i64) -> Result<Pagina, ErroApi> {
        self.trazer(conversa_id, 0, RECENTES, 0).await
    }

    /// Rolou para cima: as [`PAGINA`] até a primeira salva (a de referência vem repetida e não
    /// conta). Sem nenhuma salva, as recentes.
    pub async fn carregar_anteriores(&self, conversa_id: i64) -> Result<Pagina, ErroApi> {
        let primeira = no_banco(&self.interno.banco, "a primeira salva", move |b| {
            b.primeira_salva(conversa_id)
        })
        .await
        .flatten();
        match primeira {
            Some(primeira) => self.trazer(conversa_id, primeira, PAGINA, 0).await,
            None => self.carregar_recentes(conversa_id).await,
        }
    }

    /// Rolou para baixo depois de um salto (7.5): as [`PAGINA`] a partir da última salva. Sem
    /// nenhuma salva, as recentes.
    pub async fn carregar_seguintes(&self, conversa_id: i64) -> Result<Pagina, ErroApi> {
        let ultima = no_banco(&self.interno.banco, "a última salva", move |b| {
            b.ultima_salva(conversa_id)
        })
        .await
        .flatten();
        match ultima {
            Some(ultima) => self.trazer(conversa_id, ultima, 0, PAGINA).await,
            None => self.carregar_recentes(conversa_id).await,
        }
    }

    /// Eu vi as mensagens `ids` da conversa `conversa_id`, de outras pessoas (3.10, MSG-04; W
    /// `stores/chat.ts` `marcarVisualizadas`). Quem escolhe é a tela: só com a janela ativa, e só
    /// as de outros, não vistas, à mostra.
    ///
    /// - um `POST /mensagem/visualizar` por mensagem (a rota marca uma só, S9), na ordem;
    /// - a que já foi pedida nesta conta (marcada, ou ainda sem resposta) e a otimista (id
    ///   negativo) ficam de fora;
    /// - só **depois** da resposta a que o servidor marcou fica vista no banco, e as não lidas da
    ///   conversa descem (como o web). A que falhou fica como estava e vai de novo da próxima vez
    ///   que a tela pedir;
    /// - a resposta que chega depois de a conta sair não volta ao banco.
    ///
    /// Devolve quantas ficaram vistas.
    pub async fn marcar_vistas(&self, conversa_id: i64, ids: Vec<i64>) -> usize {
        let banco = &self.interno.banco;
        let geracao = banco.geracao();
        let mut reserva = {
            let mut vistas = travar(&self.interno.vistas);
            if vistas.geracao != geracao {
                *vistas = Vistas {
                    geracao,
                    ids: HashSet::new(),
                };
            }
            let pendentes: Vec<i64> = ids.into_iter().filter(|&id| id > 0 && vistas.ids.insert(id)).collect();
            Reserva {
                interno: Arc::clone(&self.interno),
                pendentes,
            }
        };
        if reserva.pendentes.is_empty() {
            return 0;
        }
        let mut marcadas = Vec::with_capacity(reserva.pendentes.len());
        for id in reserva.pendentes.clone() {
            match self.interno.api.visualizar_mensagem(conversa_id, id).await {
                Ok(()) => {
                    marcadas.push(id);
                    reserva.pendentes.retain(|&p| p != id);
                }
                Err(erro) => {
                    tracing::debug!(conversa_id, mensagem_id = id, %erro, "a mensagem não foi marcada como vista");
                }
            }
        }
        // As que falharam saem agora: a próxima vez que a tela pedir, vão de novo.
        drop(reserva);
        if marcadas.is_empty() {
            return 0;
        }
        let gravacao = no_banco_da_conta(banco, geracao, "as mensagens vistas", move |b| {
            b.marcar_vistas_por_mim(conversa_id, &marcadas)
        })
        .await;
        match gravacao {
            Gravacao::Feita(vistas) => {
                tracing::debug!(conversa_id, vistas, "mensagens vistas");
                vistas
            }
            Gravacao::DeOutraConta | Gravacao::Falhou => 0,
        }
    }

    /// Um `GET /mensagens` e a gravação no banco (a tela recebe pela releitura). A resposta que
    /// chega depois de a conta sair não é gravada (a geração, anotada antes de pedir).
    async fn trazer(&self, conversa_id: i64, referencia: i64, previas: u32, seguintes: u32) -> Result<Pagina, ErroApi> {
        let banco = &self.interno.banco;
        let geracao = banco.geracao();
        let lista = self
            .interno
            .api
            .mensagens(conversa_id, referencia, previas, seguintes)
            .await?;
        let ponta = lista.len() < previas.max(seguintes) as usize;
        let novas: Vec<_> = lista
            .into_iter()
            .filter(|m| m.id != referencia && m.conversa_id == conversa_id)
            .map(mensagem_para_entidade)
            .collect();
        let quantas = novas.len();
        tracing::debug!(
            conversa_id,
            referencia,
            previas,
            seguintes,
            quantas,
            ponta,
            "mensagens da conversa"
        );
        let gravacao = no_banco_da_conta(banco, geracao, "as mensagens da conversa", move |b| {
            b.salvar_completas(&novas)
        })
        .await;
        Ok(match gravacao {
            Gravacao::Feita(()) => Pagina { novas: quantas, ponta },
            // A conta saiu: não há mais o que buscar nesta conversa.
            Gravacao::DeOutraConta => Pagina { novas: 0, ponta: true },
            // O banco falhou (já foi ao registro): nada novo na tela, e a próxima rolagem tenta de
            // novo.
            Gravacao::Falhou => Pagina { novas: 0, ponta: false },
        })
    }
}

/// Lê a lista da conversa do banco e publica; de novo a cada aviso de mudança (os avisos que
/// chegam durante uma leitura viram uma leitura a mais, não uma por aviso).
async fn reler(banco: Arc<Banco>, observada: Arc<Observada>) {
    loop {
        let conversa_id = observada.conversa_id;
        let lista = no_banco(&banco, "as mensagens da conversa", move |b| {
            b.mensagens_da_conversa(conversa_id)
                .map(|lista| lista.into_iter().map(entidade_para_mensagem).collect::<Vec<_>>())
        })
        .await;
        if let Some(lista) = lista {
            observada.lista.definir(Some(Arc::new(lista)));
        }
        observada.mudou.notified().await;
    }
}
