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
//! e de novo a cada escrita nas mensagens: as cargas daqui, a sincronização, o envio. A releitura
//! vem depois da escrita; quem precisa da lista já com o que gravou espera por ela ([`EmDia`]).
//!
//! Ir para uma mensagem que a lista não tem ([`MensagensRepositorio::trazer_ate`], 7.8, FC-505): o
//! contexto dela, [`CONTEXTO`] de cada lado (senão [`CONTEXTO_AMPLO`]), diz se ela existe; o banco
//! continua sem buraco entre ela e as que já estavam (W `carregarContextoMensagem`; K `trazerAte`).
//!
//! As que eu vi ([`MensagensRepositorio::marcar_vistas`], 3.10) vão ao servidor uma por uma, e só
//! a que ele marcou fica vista no banco. As respostas das postagens que eu vi
//! ([`MensagensRepositorio::visualizar_postagens`], 3.12) vão por postagem, e o contador desce pelo
//! que o servidor marcou. O áudio que eu ouvi ([`MensagensRepositorio::marcar_reproduzida`], 4.8)
//! fica ouvido no banco na hora e vai ao servidor uma vez.

use std::collections::HashSet;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::Duration;

use conversa_banco::entidades::ReacaoEntidade;
use conversa_banco::{Banco, MensagemCompleta, Tabela};
use conversa_modelo::mensagem::{Mensagem, Reacao};
use conversa_modelo::reacoes::{alternar_reacao, emoji_aceito};
use conversa_rede::dto::UsuarioReacaoDto;
use conversa_rede::{ConversaApi, ErroApi};
use time::OffsetDateTime;
use tokio::runtime::Handle;
use tokio::sync::{Notify, watch};
use tokio::task::AbortHandle;

use crate::canais::Estado;
use crate::mapeadores::{entidade_para_mensagem, mensagem_para_entidade, so_as_do_servidor};
use crate::no_banco::{Gravacao, no_banco, no_banco_da_conta};

/// Ao abrir a conversa: quantas das mais recentes.
pub const RECENTES: u32 = 80;
/// Rolando (para cima ou, depois de um salto, para baixo): quantas de cada vez, com a referência.
pub const PAGINA: u32 = 60;
/// O máximo que [`EmDia::esperar`] espera a releitura.
pub const ESPERA_DA_RELEITURA: Duration = Duration::from_secs(2);
/// Ir para a mensagem (7.8): quantas de cada lado no contexto dela (W `irParaMensagem`, 30/30).
pub const CONTEXTO: u32 = 30;
/// O contexto de novo, mais largo, quando o primeiro não a trouxe (W `carregarContextoMensagem`,
/// 120/120).
pub const CONTEXTO_AMPLO: u32 = 120;
/// Ir para a mensagem: as páginas de trás para a frente, da primeira salva até ela (K
/// `PAGINA_SALTO`; o servidor manda até 100, a referência junto).
pub const PAGINA_DO_SALTO: u32 = 99;
/// Ir para a mensagem: até quantas páginas (K `MAXIMO_PAGINAS_SALTO`, perto de 2 000 mensagens).
pub const MAXIMO_DE_PAGINAS_DO_SALTO: usize = 20;

/// A lista de uma conversa, na ordem do chat.
pub type ListaDeMensagens = Arc<Vec<Mensagem>>;

/// As minhas respostas de postagem ainda na fila (enviando, ou que falharam) de uma conversa, da
/// mais antiga à mais nova (3.18; K `observarRespostasLocais`): ficam embaixo da postagem
/// (`postagem_id`), fora do fluxo do chat, até o servidor aceitar.
pub type RespostasLocais = Arc<Vec<Mensagem>>;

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
    /// As postagens com as respostas pedidas como vistas (K `postagensVistas`), pela chave.
    postagens: HashSet<PostagemAMostra>,
    /// As mensagens com o áudio marcado como ouvido (4.8; K `jaReproduzidas`).
    reproduzidas: HashSet<i64>,
}

impl Vistas {
    /// Esquece o que era da conta anterior, se a geração do banco mudou.
    fn da_geracao(&mut self, geracao: u64) {
        if self.geracao != geracao {
            *self = Vistas {
                geracao,
                ..Vistas::default()
            };
        }
    }
}

/// Uma postagem à mostra com respostas que eu não li (3.12, FC-316, MSG-22): o id dela e a
/// resposta mais recente que a lista conhece. Uma resposta nova muda a chave, e a postagem vai de
/// novo (K `visualizarPostagem`, o par `postagemId to ultimaResposta`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PostagemAMostra {
    pub postagem_id: i64,
    pub ultima_resposta: i64,
}

impl PostagemAMostra {
    /// A da mensagem, se ela é uma postagem do servidor com respostas não lidas (K
    /// `ChatViewModel.marcarLidas`; W `BolhaPostagem.vue`, `nao_lidas > 0`). Vale para a postagem
    /// de qualquer pessoa, a minha também: as respostas é que são de outros.
    pub fn da(mensagem: &Mensagem) -> Option<Self> {
        let postagem = mensagem.postagem.as_ref()?;
        (mensagem.id > 0 && postagem.nao_lidas > 0).then(|| Self {
            postagem_id: mensagem.id,
            ultima_resposta: postagem.ultimas.iter().map(|r| r.id).max().unwrap_or(0),
        })
    }
}

/// Uma postagem que um [`MensagensRepositorio::visualizar_postagens`] reservou e o servidor ainda
/// não marcou: sai das [`Vistas`] quando o pedido falha, ou quando ele cai no meio (a tarefa
/// abortada). Só mexe nas da mesma conta.
struct ReservaDePostagem {
    interno: Arc<Interno>,
    geracao: u64,
    chave: Option<PostagemAMostra>,
}

impl Drop for ReservaDePostagem {
    fn drop(&mut self) {
        if let Some(chave) = self.chave.take() {
            let mut vistas = travar(&self.interno.vistas);
            if vistas.geracao == self.geracao {
                vistas.postagens.remove(&chave);
            }
        }
    }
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
    /// Lida junto com a lista, e publicada antes dela.
    respostas: Estado<RespostasLocais>,
    mudou: Notify,
    /// Quantos avisos de mudança chegaram.
    avisos: AtomicU64,
    /// Até qual aviso a lista publicada já tem o banco: a releitura guarda quantos avisos havia
    /// quando começou e publica esse número depois da lista (ou da falha da leitura).
    lidos: watch::Sender<u64>,
}

/// Espera a lista de uma [`Observacao`] ficar em dia com o banco (3.15): quem gravou espera a
/// releitura que vem depois da gravação. A carga das recentes avisa que terminou só depois, e a
/// tela decide a linha "Últimas" com a lista que a carga trouxe, e não com a de antes.
#[derive(Clone)]
pub struct EmDia(Arc<Observada>);

impl EmDia {
    /// Até a lista publicada ter o que estava no banco agora (os avisos de até agora relidos),
    /// por no máximo [`ESPERA_DA_RELEITURA`]: o banco travado não segura quem espera.
    pub async fn esperar(&self) {
        let alvo = self.0.avisos.load(Ordering::SeqCst);
        let mut lidos = self.0.lidos.subscribe();
        let _ = tokio::time::timeout(ESPERA_DA_RELEITURA, lidos.wait_for(|&n| n >= alvo)).await;
    }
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

    /// As minhas respostas de postagem ainda na fila (3.18), relidas com a lista.
    pub fn assinar_respostas(&self) -> watch::Receiver<RespostasLocais> {
        self.observada.respostas.assinar()
    }

    /// Para esperar a lista ficar em dia com o banco depois de uma gravação ([`EmDia`]).
    pub fn em_dia(&self) -> EmDia {
        EmDia(Arc::clone(&self.observada))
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
                    observada.avisos.fetch_add(1, Ordering::SeqCst);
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
            respostas: Estado::new(RespostasLocais::default()),
            mudou: Notify::new(),
            avisos: AtomicU64::new(0),
            lidos: watch::Sender::new(0),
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

    /// Ir para a mensagem `mensagem_id` da conversa `conversa_id` (7.8, FC-505; W `irParaMensagem`
    /// e `carregarContextoMensagem`; K `irParaMensagem` e `trazerAte`). Devolve se ela ficou no banco,
    /// no fluxo do chat (a tela a acha pela releitura):
    ///
    /// - o id ≤ 0 (a marca do id local) não vai;
    /// - já no banco, nesta conversa: nada a buscar;
    /// - senão, o contexto dela, [`CONTEXTO`] de cada lado (senão [`CONTEXTO_AMPLO`]), diz se ela
    ///   existe nesta conversa (a de outra conversa, o servidor só usa como data, e ela não vem);
    /// - o banco não fica com buraco: o contexto que alcança a primeira salva é gravado; o que não
    ///   alcança, não, e as páginas de [`PAGINA_DO_SALTO`] vêm de trás para a frente, a partir da
    ///   primeira salva, até ela (no máximo [`MAXIMO_DE_PAGINAS_DO_SALTO`]);
    /// - a conversa sem nada no banco traz as recentes antes;
    /// - a resposta que chega depois de a conta sair não é gravada (a geração).
    pub async fn trazer_ate(&self, conversa_id: i64, mensagem_id: i64) -> Result<bool, ErroApi> {
        if mensagem_id <= 0 {
            return Ok(false);
        }
        if self.no_fluxo(conversa_id, mensagem_id).await {
            return Ok(true);
        }
        let banco = &self.interno.banco;
        let geracao = banco.geracao();
        let mut contexto = self.contexto(conversa_id, mensagem_id, CONTEXTO).await?;
        if !contexto.iter().any(|m| m.mensagem.id == mensagem_id) {
            contexto = self.contexto(conversa_id, mensagem_id, CONTEXTO_AMPLO).await?;
        }
        if !contexto.iter().any(|m| m.mensagem.id == mensagem_id) {
            // Sem o id da mensagem: ele pode ter vindo de um link de fora (5.8).
            tracing::debug!(conversa_id, "a mensagem não está no contexto da conversa");
            return Ok(false);
        }
        // A conta saiu no caminho: nada mais desta conversa.
        let saiu = || banco.geracao() != geracao;
        let mut primeira = self.primeira_salva(conversa_id).await;
        if primeira.is_none() && !saiu() {
            self.trazer_na_geracao(conversa_id, (0, RECENTES, 0), geracao).await?;
            if self.no_fluxo(conversa_id, mensagem_id).await {
                return Ok(true);
            }
            primeira = self.primeira_salva(conversa_id).await;
        }
        let Some(primeira) = primeira.filter(|_| !saiu()) else {
            return Ok(false);
        };
        if contexto.iter().any(|m| m.mensagem.id == primeira) {
            let gravacao = no_banco_da_conta(banco, geracao, "o contexto da mensagem", move |b| {
                b.salvar_completas(&contexto)
            })
            .await;
            return Ok(matches!(gravacao, Gravacao::Feita(())) && self.no_fluxo(conversa_id, mensagem_id).await);
        }
        let mut referencia = primeira;
        for _ in 0..MAXIMO_DE_PAGINAS_DO_SALTO {
            let pagina = self
                .trazer_na_geracao(conversa_id, (referencia, PAGINA_DO_SALTO, 0), geracao)
                .await?;
            if self.no_fluxo(conversa_id, mensagem_id).await {
                return Ok(true);
            }
            match self.primeira_salva(conversa_id).await {
                Some(nova) if !pagina.ponta && nova != referencia => referencia = nova,
                _ => return Ok(false),
            }
        }
        tracing::debug!(conversa_id, "a mensagem está longe demais da primeira salva");
        Ok(false)
    }

    /// O `GET /mensagens` em volta de `mensagem_id`, `lado` de cada lado, só desta conversa e sem as
    /// de id ≤ 0 (o mapeamento as deixa de fora).
    async fn contexto(&self, conversa_id: i64, mensagem_id: i64, lado: u32) -> Result<Vec<MensagemCompleta>, ErroApi> {
        let lista = self.interno.api.mensagens(conversa_id, mensagem_id, lado, lado).await?;
        Ok(lista
            .into_iter()
            .filter(|m| m.conversa_id == conversa_id)
            .filter_map(mensagem_para_entidade)
            .collect())
    }

    /// A mensagem `mensagem_id` da conversa `conversa_id`, do banco, no fluxo do chat (não a
    /// resposta de uma postagem): a citação do rascunho que volta (7.18; K `buscar`). `None`: não
    /// está no banco, é de outra conversa, ou o banco falhou (vai ao registro).
    pub async fn buscar(&self, conversa_id: i64, mensagem_id: i64) -> Option<Mensagem> {
        no_banco(&self.interno.banco, "a mensagem citada", move |b| {
            b.mensagem(mensagem_id)
        })
        .await
        .flatten()
        .filter(|m| m.mensagem.conversa_id == conversa_id && m.mensagem.postagem_id.is_none())
        .map(entidade_para_mensagem)
    }

    /// A mensagem `mensagem_id` está no banco, nesta conversa e no fluxo do chat (não é a resposta
    /// de uma postagem)?
    async fn no_fluxo(&self, conversa_id: i64, mensagem_id: i64) -> bool {
        no_banco(&self.interno.banco, "a mensagem do salto", move |b| {
            b.mensagem(mensagem_id)
        })
        .await
        .flatten()
        .is_some_and(|m| m.mensagem.conversa_id == conversa_id && m.mensagem.postagem_id.is_none())
    }

    /// A primeira mensagem do servidor já salva na conversa (a falha do banco vai ao registro).
    async fn primeira_salva(&self, conversa_id: i64) -> Option<i64> {
        no_banco(&self.interno.banco, "a primeira salva", move |b| {
            b.primeira_salva(conversa_id)
        })
        .await
        .flatten()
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
            vistas.da_geracao(geracao);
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

    /// Eu ouvi o áudio da mensagem `mensagem_id` de outra pessoa, na conversa `conversa_id` (4.8,
    /// ANX-10; K `marcarReproduzida`; W `useAudioPlayer.ts`, o `reproduzidaMarcada`). Quem escolhe é
    /// a tela: o primeiro *play* do áudio de outra pessoa, ainda não ouvido.
    ///
    /// - o botão deixa de ser verde na hora: o banco marca antes da resposta (como o web e o Kotlin);
    /// - um `POST /mensagem/reproduzir` por mensagem nesta conta; a otimista (id negativo) fica de
    ///   fora;
    /// - o que falhou pode ir de novo no próximo *play* (o banco continua marcado).
    ///
    /// Devolve se o servidor marcou.
    pub async fn marcar_reproduzida(&self, conversa_id: i64, mensagem_id: i64) -> bool {
        if mensagem_id <= 0 {
            return false;
        }
        let banco = &self.interno.banco;
        let geracao = banco.geracao();
        {
            let mut vistas = travar(&self.interno.vistas);
            vistas.da_geracao(geracao);
            if !vistas.reproduzidas.insert(mensagem_id) {
                return false;
            }
        }
        no_banco_da_conta(banco, geracao, "a mensagem ouvida", move |b| {
            b.marcar_reproduzida_por_mim(mensagem_id)
        })
        .await;
        match self.interno.api.reproduzir_mensagem(conversa_id, mensagem_id).await {
            Ok(()) => true,
            Err(erro) => {
                tracing::debug!(conversa_id, mensagem_id, %erro, "a mensagem não foi marcada como ouvida");
                let mut vistas = travar(&self.interno.vistas);
                if vistas.geracao == geracao {
                    vistas.reproduzidas.remove(&mensagem_id);
                }
                false
            }
        }
    }

    /// Todas as respostas da postagem `postagem_id` da conversa `conversa_id` (3.18, o "Ver todas";
    /// `GET /postagem/respostas`, doc 01 §10.15), da mais antiga à mais nova, com as ocultas (a
    /// tela mostra "Mensagem apagada"). Não vão ao banco: o resumo da postagem já traz as últimas
    /// (K `MensagensRepositorio.respostas`). A resposta de outra postagem ou de outra conversa fica
    /// de fora.
    pub async fn respostas_da_postagem(&self, conversa_id: i64, postagem_id: i64) -> Result<Vec<Mensagem>, ErroApi> {
        let lista = self.interno.api.respostas_da_postagem(postagem_id).await?;
        Ok(so_as_do_servidor(lista)
            .into_iter()
            .filter(|r| r.postagem_id == Some(postagem_id) && r.conversa_id == conversa_id)
            .map(|r| r.para_modelo())
            .collect())
    }

    /// A pesquisa de mensagens (8.5, FC-801, PES-02; `GET /pesquisar`, doc 01 §10.11; K
    /// `MensagensRepositorio.pesquisar`; W `pesquisarMensagens`): o `texto` aparado em todas as
    /// conversas da conta (`conversa_id` 0) ou numa só, com os chats das ligações feitas nela (que
    /// voltam com o `conversa_id` deles). No máximo 100, as mais recentes, da mais antiga para a mais
    /// nova. Não vão ao banco e nada é marcado. O texto em branco não vai ao servidor (o 400 dele)
    /// e volta a lista vazia. O texto pesquisado não vai ao registro.
    pub async fn pesquisar(&self, texto: &str, conversa_id: i64) -> Result<Vec<Mensagem>, ErroApi> {
        let Some(texto) = conversa_modelo::pesquisa::termo_da_pesquisa(texto) else {
            return Ok(Vec::new());
        };
        let lista = self
            .interno
            .api
            .pesquisar(&texto, conversa_id)
            .await
            .inspect_err(|erro| tracing::info!(conversa_id, "a pesquisa não veio: {}", erro.para_registro()))?;
        Ok(so_as_do_servidor(lista)
            .into_iter()
            .map(|dto| dto.para_modelo())
            .collect())
    }

    /// Eu vi as respostas das postagens à mostra na conversa `conversa_id` (3.12, FC-316, MSG-22
    /// mínimo; K `MensagensRepositorio.visualizarPostagem`; W `BolhaPostagem.vue`). As respostas
    /// ficam fora do fluxo do chat, mas contam nas não lidas da conversa: sem isto, o contador
    /// ficava preso. Quem escolhe é a tela, com a regra das vistas (a pessoa olhando, o fim da
    /// postagem à mostra).
    ///
    /// - um `POST /postagem/visualizar` por postagem;
    /// - a mesma [`PostagemAMostra`] (a postagem e a resposta mais recente) não vai de novo nesta
    ///   conta, nem com o pedido ainda no ar; uma resposta nova muda a chave e vai;
    /// - só **depois** da resposta as não lidas da conversa descem, pelas que o servidor marcou, e
    ///   a postagem é relida (o resumo dela, com as novas zeradas). A que falhou vai de novo no
    ///   pedido seguinte da tela;
    /// - a resposta que chega depois de a conta sair não volta ao banco.
    ///
    /// Devolve quantas respostas ficaram vistas.
    pub async fn visualizar_postagens(&self, conversa_id: i64, postagens: Vec<PostagemAMostra>) -> i32 {
        let banco = &self.interno.banco;
        let geracao = banco.geracao();
        let reservas: Vec<ReservaDePostagem> = {
            let mut vistas = travar(&self.interno.vistas);
            vistas.da_geracao(geracao);
            postagens
                .into_iter()
                .filter(|p| p.postagem_id > 0 && vistas.postagens.insert(*p))
                .map(|chave| ReservaDePostagem {
                    interno: Arc::clone(&self.interno),
                    geracao,
                    chave: Some(chave),
                })
                .collect()
        };
        let mut total = 0;
        for mut reserva in reservas {
            let Some(PostagemAMostra { postagem_id, .. }) = reserva.chave else {
                continue;
            };
            let vistas = match self.interno.api.visualizar_postagem(postagem_id).await {
                Ok(vistas) => vistas.max(0),
                Err(erro) => {
                    // A reserva cai aqui: a próxima vez que a tela pedir, vai de novo.
                    tracing::debug!(conversa_id, postagem_id, %erro, "as respostas da postagem não foram marcadas como vistas");
                    continue;
                }
            };
            // O servidor marcou: a chave fica, e a mesma não vai de novo.
            reserva.chave = None;
            let relida: Vec<_> = match self.interno.api.mensagens(conversa_id, postagem_id, 0, 0).await {
                Ok(lista) => lista
                    .into_iter()
                    .filter(|m| m.id == postagem_id && m.conversa_id == conversa_id)
                    .filter_map(mensagem_para_entidade)
                    .collect(),
                Err(erro) => {
                    // Só o contador muda; a postagem é relida no próximo WS 64 ou na sincronização.
                    tracing::debug!(conversa_id, postagem_id, %erro, "a postagem vista não foi relida");
                    Vec::new()
                }
            };
            let gravacao = no_banco_da_conta(banco, geracao, "a postagem vista", move |b| {
                b.descontar_nao_lidas(conversa_id, vistas)?;
                b.salvar_completas(&relida)
            })
            .await;
            match gravacao {
                Gravacao::Feita(()) => {
                    tracing::debug!(conversa_id, postagem_id, vistas, "respostas da postagem vistas");
                    total += vistas;
                }
                Gravacao::DeOutraConta | Gravacao::Falhou => {}
            }
        }
        total
    }

    /// A minha reação `emoji` na mensagem `mensagem_id` da conversa `conversa_id`, posta ou tirada
    /// (7.3, FC-501, ENV-17; K `MensagensRepositorio.reagir`; W `reagirMensagem`):
    ///
    /// - o emoji com mais de 10 *code points* não vai (o servidor daria 500; K `emojiAceito`);
    /// - a tela mostra na hora: o banco troca as reações pelas de [`alternar_reacao`] (comigo, `eu`
    ///   e `meu_nome`, reagindo `agora`) antes do `PUT /mensagem/reacao`;
    /// - a recusa (o limite de 5, a permissão, a rede) põe de volta as reações de antes;
    /// - bem ou mal, a mensagem é relida do servidor (as fotos e as horas de verdade de quem reagiu;
    ///   K `recarregar`). A releitura que falha deixa o que está no banco.
    ///
    /// Quem confere o limite antes, com o aviso do web, é a tela ([`pode_reagir`]).
    ///
    /// [`alternar_reacao`]: conversa_modelo::reacoes::alternar_reacao
    /// [`pode_reagir`]: conversa_modelo::reacoes::pode_reagir
    pub async fn reagir(
        &self,
        conversa_id: i64,
        mensagem_id: i64,
        emoji: &str,
        (eu, meu_nome): (i64, &str),
        agora: OffsetDateTime,
    ) -> Result<(), ErroApi> {
        if !emoji_aceito(emoji) {
            return Err(ErroApi::Interno {
                motivo: "o emoji passa de 10 code points".into(),
            });
        }
        let banco = &self.interno.banco;
        let geracao = banco.geracao();
        let (alternado, nome) = (emoji.to_owned(), meu_nome.to_owned());
        let antes = no_banco_da_conta(banco, geracao, "a reação na hora", move |b| {
            let Some(completa) = b.mensagem(mensagem_id)? else {
                return Ok(None);
            };
            let antes = completa.reacoes.clone();
            let atuais = entidade_para_mensagem(completa).reacoes;
            let novas = alternar_reacao(&atuais, &alternado, eu, &nome, agora);
            b.trocar_reacoes(mensagem_id, &reacoes_para_entidades(mensagem_id, &novas))?;
            Ok(Some(antes))
        })
        .await;
        let resultado = self
            .interno
            .api
            .reagir_mensagem(mensagem_id, emoji)
            .await
            .map(|resposta| {
                tracing::debug!(conversa_id, mensagem_id, acao = resposta.acao, "reação");
            });
        if let (Err(erro), Gravacao::Feita(Some(antes))) = (&resultado, antes) {
            tracing::debug!(conversa_id, mensagem_id, erro = %erro.para_registro(), "a reação não foi: volta a de antes");
            no_banco_da_conta(banco, geracao, "a reação de antes", move |b| {
                b.trocar_reacoes(mensagem_id, &antes)
            })
            .await;
        }
        self.reler_a_mensagem(conversa_id, mensagem_id, geracao).await;
        resultado
    }

    /// Oculta a minha mensagem `mensagem_id` da conversa `conversa_id` (7.5, FC-503, ENV-18; K
    /// `MensagensRepositorio.ocultar`; W `excluirMensagem`), pelo `DELETE /mensagem`:
    ///
    /// - com o `excluida_em` na resposta, ela continua na conversa, marcada como oculta (a tela
    ///   mostra "Mensagem oculta");
    /// - sem, era a agendada que ainda não tinha saído, e ela sai do banco (e da lista);
    /// - a recusa (a permissão, a rede) não muda nada.
    ///
    /// Só depois da resposta: a tela não esconde antes (W e K). Quem atualiza a lista das conversas
    /// (a prévia passa a dizer "Mensagem oculta") é a tela.
    pub async fn ocultar(&self, conversa_id: i64, mensagem_id: i64) -> Result<(), ErroApi> {
        let banco = &self.interno.banco;
        let geracao = banco.geracao();
        let resposta = self.interno.api.ocultar_mensagem(mensagem_id).await?;
        let excluida_em = resposta.excluida_em;
        tracing::debug!(conversa_id, mensagem_id, oculta = excluida_em.is_some(), "ocultada");
        no_banco_da_conta(banco, geracao, "a mensagem ocultada", move |b| match excluida_em {
            Some(quando) => b.atualizar_oculta(mensagem_id, Some(quando)),
            None => b.remover_mensagem(mensagem_id),
        })
        .await;
        Ok(())
    }

    /// "Confirmar leitura" no chip da bolha (7.19, FC-521, MSG-21; K
    /// `MensagensRepositorio.confirmarLeitura`; W `confirmarLeitura`): o `POST /mensagem/confirmar`
    /// e, aceito, a mensagem relida do servidor (o `confirmou`, a hora e o "N de T" de verdade). A
    /// caixa só fica marcada com a resposta (W: "A caixa só fica marcada quando o servidor
    /// confirma"). A recusa (o 403 de quem não está na lista, S25; a rede) não muda nada e volta
    /// com o texto do servidor.
    pub async fn confirmar_leitura(&self, conversa_id: i64, mensagem_id: i64) -> Result<(), ErroApi> {
        let geracao = self.interno.banco.geracao();
        self.interno.api.confirmar_leitura(mensagem_id).await?;
        tracing::debug!(conversa_id, mensagem_id, "leitura confirmada");
        self.reler_a_mensagem(conversa_id, mensagem_id, geracao).await;
        Ok(())
    }

    /// "Pedir confirmação de leitura" numa minha já enviada (7.26, FC-525, ENV-27; K
    /// `MensagensRepositorio.pedirConfirmacao`; W `pedirConfirmacaoDepois`): o `POST
    /// /mensagem/pedir-confirmacao` com `usuarios` (`None`: todos os outros membros) e, aceito, a
    /// mensagem relida do servidor (o chip "Aguardando confirmação" aparece com ela). O WS 65 que
    /// chega também relê ([`crate::SyncManager`]). A recusa não muda nada e volta com o texto do
    /// servidor.
    pub async fn pedir_confirmacao(
        &self,
        conversa_id: i64,
        mensagem_id: i64,
        usuarios: Option<Vec<i64>>,
    ) -> Result<(), ErroApi> {
        let geracao = self.interno.banco.geracao();
        let quantos = usuarios.as_ref().map(Vec::len);
        self.interno.api.pedir_confirmacao(mensagem_id, usuarios).await?;
        tracing::debug!(conversa_id, mensagem_id, ?quantos, "confirmação pedida");
        self.reler_a_mensagem(conversa_id, mensagem_id, geracao).await;
        Ok(())
    }

    /// O detalhe do status da minha mensagem `mensagem_id` (TODO 7.23, FC-513, MSG-09; K
    /// `MensagensRepositorio.statusDetalhe`): `GET /mensagem/status/detalhe`, uma linha por
    /// destinatário, com as datas, na ordem do servidor. Não vai ao banco: a tela pede quando o
    /// detalhe abre (W `onMounted`), e cada vez traz o de agora.
    pub async fn status_detalhe(
        &self,
        mensagem_id: i64,
    ) -> Result<Vec<conversa_modelo::detalhe_do_status::StatusDestinatario>, ErroApi> {
        let lista = self.interno.api.status_detalhe(mensagem_id).await?;
        Ok(lista
            .into_iter()
            .map(|d| conversa_modelo::detalhe_do_status::StatusDestinatario {
                usuario_id: d.usuario_id,
                nome: d.nome,
                recebida: d.recebida,
                visualizada: d.visualizada,
                reproduzida: d.reproduzida,
            })
            .collect())
    }

    /// A mensagem `mensagem_id` de novo do servidor (o `GET /mensagens` com ela de referência),
    /// gravada no banco se a conta ainda é a da `geracao`. A falha vai só ao registro.
    async fn reler_a_mensagem(&self, conversa_id: i64, mensagem_id: i64, geracao: u64) {
        let relida: Vec<_> = match self.interno.api.mensagens(conversa_id, mensagem_id, 0, 0).await {
            Ok(lista) => lista
                .into_iter()
                .filter(|m| m.id == mensagem_id && m.conversa_id == conversa_id)
                // A relida com o id ≤ 0 fica de fora, como no resto do mapeamento (`-39`).
                .filter_map(mensagem_para_entidade)
                .collect(),
            Err(erro) => {
                tracing::debug!(conversa_id, mensagem_id, erro = %erro.para_registro(), "a mensagem não foi relida");
                return;
            }
        };
        no_banco_da_conta(&self.interno.banco, geracao, "a mensagem relida", move |b| {
            b.salvar_completas(&relida)
        })
        .await;
    }

    /// Um `GET /mensagens` e a gravação no banco (a tela recebe pela releitura). A resposta que
    /// chega depois de a conta sair não é gravada (a geração, anotada antes de pedir).
    async fn trazer(&self, conversa_id: i64, referencia: i64, previas: u32, seguintes: u32) -> Result<Pagina, ErroApi> {
        let geracao = self.interno.banco.geracao();
        self.trazer_na_geracao(conversa_id, (referencia, previas, seguintes), geracao)
            .await
    }

    /// O [`Self::trazer`] com a geração anotada antes (a do começo de um salto, 7.8), e o pedido: a
    /// referência, as prévias e as seguintes.
    async fn trazer_na_geracao(
        &self,
        conversa_id: i64,
        (referencia, previas, seguintes): (i64, u32, u32),
        geracao: u64,
    ) -> Result<Pagina, ErroApi> {
        let banco = &self.interno.banco;
        let lista = self
            .interno
            .api
            .mensagens(conversa_id, referencia, previas, seguintes)
            .await?;
        let ponta = lista.len() < previas.max(seguintes) as usize;
        let novas: Vec<_> = lista
            .into_iter()
            .filter(|m| m.id != referencia && m.conversa_id == conversa_id)
            .filter_map(mensagem_para_entidade)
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

/// As reações do modelo de volta às linhas da tabela `reacao` (a ordem é a da lista), para a reação
/// na hora ([`MensagensRepositorio::reagir`]).
fn reacoes_para_entidades(mensagem_id: i64, reacoes: &[Reacao]) -> Vec<ReacaoEntidade> {
    reacoes
        .iter()
        .enumerate()
        .map(|(ordem, r)| {
            let usuarios: Vec<UsuarioReacaoDto> = r
                .usuarios
                .iter()
                .map(|u| UsuarioReacaoDto {
                    usuario_id: u.usuario_id,
                    nome: u.nome.clone(),
                    reagido_em: u.reagido_em,
                    avatar_url: u.avatar_url.clone(),
                })
                .collect();
            ReacaoEntidade {
                mensagem_id,
                emoji: r.emoji.clone(),
                quantidade: r.quantidade,
                reagiu: r.reagiu,
                usuarios_json: serde_json::to_string(&usuarios).unwrap_or_else(|_| "[]".into()),
                ordem: i32::try_from(ordem).unwrap_or(i32::MAX),
            }
        })
        .collect()
}

/// Lê a lista da conversa do banco e publica; de novo a cada aviso de mudança (os avisos que
/// chegam durante uma leitura viram uma leitura a mais, não uma por aviso). Depois de cada
/// leitura, até qual aviso ela foi ([`EmDia`]).
async fn reler(banco: Arc<Banco>, observada: Arc<Observada>) {
    loop {
        let conversa_id = observada.conversa_id;
        let avisos = observada.avisos.load(Ordering::SeqCst);
        let lidas = no_banco(&banco, "as mensagens da conversa", move |b| {
            let modelos = |lista: Vec<_>| lista.into_iter().map(entidade_para_mensagem).collect::<Vec<_>>();
            Ok((
                modelos(b.mensagens_da_conversa(conversa_id)?),
                modelos(b.respostas_locais(conversa_id)?),
            ))
        })
        .await;
        if let Some((lista, respostas)) = lidas {
            // As respostas antes: quem ouve as duas, ao ver a lista nova, já tem as respostas dela.
            observada.respostas.definir(Arc::new(respostas));
            observada.lista.definir(Some(Arc::new(lista)));
        }
        observada.lidos.send_if_modified(|lidos| {
            let avancou = avisos > *lidos;
            if avancou {
                *lidos = avisos;
            }
            avancou
        });
        observada.mudou.notified().await;
    }
}
