//! As atividades (TODO 8.4, FC-800, ATV-01, ATV-02, ATV-04, ATV-05; ≈ K `core/data`
//! `AtividadesRepositorio.kt` e W `stores/atividades.ts`; doc 01 §12), como o store do web:
//!
//! - o contador da aba (`GET /atividades/novas`): as **pendentes** (desde o servidor `ef13c22`,
//!   abrir a aba não zera nada), relido na ressincronização e a cada WS 61;
//! - a lista ([`AtividadesRepositorio::lista`]), na memória como no web: a primeira página
//!   (`GET /atividades?antes=0&limite=30`) no lugar do que havia, e as anteriores (`antes` = o id
//!   da última) perto do fim da lista; menos que uma página = chegou ao fim;
//! - a aba aberta ([`AtividadesRepositorio::abrir`]) relê a lista e o contador; com ela aberta, ou
//!   com lista já lida, o WS 61 (nova, concluída aqui ou em outro aparelho, lida no chat) relê a
//!   primeira página: a marca de pendente some sozinha;
//! - concluir à mão (`POST /atividade/concluir`), também ao abrir a chamada perdida (ATV-04): a
//!   marca some na hora e o contador desce;
//! - as minhas mensagens com reação que aparecem na tela (`POST /atividades/reacoes-vistas`,
//!   ATV-05): uma vez por quantidade de reações; a que falhou vai de novo na próxima vez.
//!
//! O `texto` das atividades é conteúdo de mensagem: nada dele vai ao registro.

use std::collections::HashSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use conversa_modelo::atividade::{ATIVIDADES_POR_PAGINA, Atividade};
use conversa_rede::{ConversaApi, ErroApi};

use crate::Estado;

/// Quantas mensagens vão, no máximo, num `POST /atividades/reacoes-vistas` (o limite do servidor).
pub const REACOES_VISTAS_POR_PEDIDO: usize = 200;

/// A lista da aba, como o store do web (`lista`, `carregando`, `fim`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListaDeAtividades {
    /// Da mais nova para a mais antiga, sem repetir id.
    pub itens: Vec<Atividade>,
    /// Lendo a primeira página ou a seguinte.
    pub carregando: bool,
    /// A primeira página já chegou alguma vez nesta sessão.
    pub lida: bool,
    /// A última página veio com menos que [`ATIVIDADES_POR_PAGINA`]: não há anteriores.
    pub fim: bool,
    /// A última leitura da primeira página falhou (a tela mostra o texto e o "Tentar de novo").
    pub erro: Option<ErroApi>,
}

pub struct AtividadesRepositorio {
    api: ConversaApi,
    novas: Estado<i32>,
    lista: Estado<ListaDeAtividades>,
    /// A aba está à mostra: o WS 61 relê a lista também.
    aberta: AtomicBool,
    /// A leitura mais nova da primeira página: a página seguinte que chega depois dela não entra
    /// (os ids mudaram), nem a primeira página de uma leitura mais velha.
    geracao: AtomicU64,
    /// As minhas mensagens (id, reações de outros) já mandadas como vistas.
    reacoes_avisadas: Mutex<HashSet<(i64, i64)>>,
}

impl AtividadesRepositorio {
    pub fn new(api: ConversaApi) -> Self {
        Self {
            api,
            novas: Estado::new(0),
            lista: Estado::new(ListaDeAtividades::default()),
            aberta: AtomicBool::new(false),
            geracao: AtomicU64::new(0),
            reacoes_avisadas: Mutex::new(HashSet::new()),
        }
    }

    /// O contador da aba: as pendentes.
    pub fn novas(&self) -> &Estado<i32> {
        &self.novas
    }

    /// A lista da aba.
    pub fn lista(&self) -> &Estado<ListaDeAtividades> {
        &self.lista
    }

    /// A aba está aberta.
    pub fn aberta(&self) -> bool {
        self.aberta.load(Ordering::Acquire)
    }

    /// `false` se a busca falhou (o contador fica como estava).
    pub async fn atualizar_novas(&self) -> bool {
        match self.api.atividades_novas().await {
            Ok(quantidade) => {
                self.novas.definir(quantidade.quantidade.max(0));
                true
            }
            Err(erro) => {
                tracing::info!("o contador das atividades não atualizou: {}", erro.para_registro());
                false
            }
        }
    }

    /// A primeira página, no lugar do que havia (W `carregar`). `false` se falhou: a lista de
    /// antes fica, com o erro.
    pub async fn carregar(&self) -> bool {
        let geracao = self.geracao.fetch_add(1, Ordering::AcqRel) + 1;
        self.lista.alterar(|l| l.carregando = true);
        let resposta = self.api.atividades(0, ATIVIDADES_POR_PAGINA).await;
        if self.geracao.load(Ordering::Acquire) != geracao {
            return false;
        }
        match resposta {
            Ok(pagina) => {
                let fim = pagina.len() < ATIVIDADES_POR_PAGINA as usize;
                let mut itens: Vec<Atividade> = Vec::with_capacity(pagina.len());
                for atividade in pagina.into_iter().map(|dto| dto.para_modelo()) {
                    if !itens.iter().any(|a| a.id == atividade.id) {
                        itens.push(atividade);
                    }
                }
                tracing::debug!(quantas = itens.len(), fim, "a primeira página das atividades chegou");
                self.lista.alterar(move |l| {
                    l.itens = itens;
                    l.fim = fim;
                    l.carregando = false;
                    l.lida = true;
                    l.erro = None;
                });
                true
            }
            Err(erro) => {
                tracing::info!("as atividades não vieram: {}", erro.para_registro());
                self.lista.alterar(move |l| {
                    l.carregando = false;
                    l.erro = Some(erro);
                });
                false
            }
        }
    }

    /// As anteriores à última da lista (perto do fim; W `carregarMais`). Nada com a lista no fim,
    /// vazia ou já lendo. `false` se nada entrou.
    pub async fn carregar_mais(&self) -> bool {
        let ultima = {
            let lista = self.lista.assinar();
            let lista = lista.borrow();
            if lista.fim || lista.carregando || !lista.lida {
                return false;
            }
            match lista.itens.last() {
                Some(ultima) => ultima.id,
                None => return false,
            }
        };
        let geracao = self.geracao.load(Ordering::Acquire);
        self.lista.alterar(|l| l.carregando = true);
        let resposta = self.api.atividades(ultima, ATIVIDADES_POR_PAGINA).await;
        if self.geracao.load(Ordering::Acquire) != geracao {
            // A primeira página foi relida no meio: ela manda (e já tirou o "carregando").
            return false;
        }
        match resposta {
            Ok(pagina) => {
                let fim = pagina.len() < ATIVIDADES_POR_PAGINA as usize;
                let novas: Vec<Atividade> = pagina.into_iter().map(|dto| dto.para_modelo()).collect();
                let mut entrou = false;
                self.lista.alterar(|l| {
                    for atividade in novas {
                        if !l.itens.iter().any(|a| a.id == atividade.id) {
                            l.itens.push(atividade);
                            entrou = true;
                        }
                    }
                    l.fim = fim;
                    l.carregando = false;
                });
                entrou
            }
            Err(erro) => {
                // Como o web: a lista fica, e a próxima rolagem tenta de novo.
                tracing::info!("as atividades anteriores não vieram: {}", erro.para_registro());
                self.lista.alterar(|l| l.carregando = false);
                false
            }
        }
    }

    /// A aba abriu: relê a lista e o contador (W `abrir`). `false` se a lista não veio.
    pub async fn abrir(&self) -> bool {
        self.aberta.store(true, Ordering::Release);
        let (lista, _) = tokio::join!(self.carregar(), self.atualizar_novas());
        lista
    }

    /// A aba saiu de vista (W `fechar`): o WS 61 volta a reler só o contador (e a lista já lida).
    pub fn fechar(&self) {
        self.aberta.store(false, Ordering::Release);
    }

    /// Conclui à mão (o ✓) ou ao abrir a chamada perdida (ATV-04; W `concluir`): a marca some na
    /// hora e o contador desce; as outras abas e aparelhos recebem o WS 61. A que não está na lista
    /// como pendente não vai.
    pub async fn concluir(&self, atividade_id: i64) -> Result<(), ErroApi> {
        let pendente = self
            .lista
            .assinar()
            .borrow()
            .itens
            .iter()
            .any(|a| a.id == atividade_id && a.pendente);
        if !pendente {
            return Ok(());
        }
        self.api.concluir_atividade(atividade_id).await?;
        let mut mudou = false;
        self.lista.alterar(|l| {
            if let Some(atividade) = l.itens.iter_mut().find(|a| a.id == atividade_id && a.pendente) {
                atividade.pendente = false;
                mudou = true;
            }
        });
        if mudou {
            self.novas.alterar(|n| *n = (*n - 1).max(0));
        }
        Ok(())
    }

    /// As minhas mensagens com reação de outra pessoa que apareceram na tela (ATV-05; K
    /// `reacoesVistas`): `vistas` com o id e quantas reações de outros cada uma tem. Uma vez por
    /// quantidade (uma reação nova manda de novo); a que falhou volta a ir na próxima vez. Devolve
    /// quantas atividades o servidor concluiu.
    pub async fn concluir_reacoes_vistas(&self, vistas: &[(i64, i64)]) -> i32 {
        let novas: Vec<(i64, i64)> = {
            let mut avisadas = trava(&self.reacoes_avisadas);
            vistas
                .iter()
                .copied()
                .filter(|&(id, reacoes)| id > 0 && reacoes > 0)
                .filter(|chave| avisadas.insert(*chave))
                .collect()
        };
        let mut concluidas = 0;
        for pedaco in novas.chunks(REACOES_VISTAS_POR_PEDIDO) {
            let ids: Vec<i64> = pedaco.iter().map(|&(id, _)| id).collect();
            match self.api.concluir_reacoes_vistas(ids).await {
                Ok(resposta) => concluidas += resposta.concluidas.max(0),
                Err(erro) => {
                    tracing::debug!("as reações vistas não foram: {}", erro.para_registro());
                    let mut avisadas = trava(&self.reacoes_avisadas);
                    for chave in pedaco {
                        avisadas.remove(chave);
                    }
                }
            }
        }
        concluidas
    }

    /// O WS 61: uma atividade nova ou concluída. Relê o contador e, com a aba aberta ou com lista
    /// já lida, a primeira página (W `aoReceberAviso`; K com a lista guardada).
    pub async fn ao_receber_aviso(&self) {
        let com_lista = self.aberta() || self.lista.assinar().borrow().lida;
        if com_lista {
            tokio::join!(self.atualizar_novas(), self.carregar());
        } else {
            self.atualizar_novas().await;
        }
    }

    /// Saiu da conta (o banco é limpo à parte): a lista, o contador e a aba voltam ao começo, e a
    /// leitura que estiver no caminho não entra.
    pub fn limpar(&self) {
        self.geracao.fetch_add(1, Ordering::AcqRel);
        self.aberta.store(false, Ordering::Release);
        self.novas.definir(0);
        self.lista.definir(ListaDeAtividades::default());
        trava(&self.reacoes_avisadas).clear();
    }
}

/// O conjunto das reações avisadas, mesmo envenenado (só guarda pares de números).
fn trava(conjunto: &Mutex<HashSet<(i64, i64)>>) -> std::sync::MutexGuard<'_, HashSet<(i64, i64)>> {
    conjunto.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}
