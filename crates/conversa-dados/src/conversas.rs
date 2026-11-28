//! As conversas da conta (≈ K `core/data` `ConversasRepositorio.kt`; CON-01, FC-204): a lista da
//! tela, que segue o banco local, e o `GET /conversas` que troca a cópia local.
//!
//! O banco é a fonte, como o Room no Kotlin: a cada escrita na tabela `conversa` (o `GET
//! /conversas` daqui, a ressincronização e os eventos do socket, 2.7, e o fim da sessão, que
//! apaga tudo), a lista é relida e publicada. Sem banco (os testes, ou o banco que não abriu), a
//! lista fica só na memória.
//!
//! A conversa direta (2.8, CON-06): [`ConversasRepositorio::obter_ou_criar_direta`]. O grupo
//! (2.13, CON-07): [`ConversasRepositorio::criar_grupo`] e [`ConversasRepositorio::completar_grupo`]. Os
//! dados do grupo (2.14, CON-08): [`ConversasRepositorio::membros`],
//! [`ConversasRepositorio::renomear_grupo`], [`ConversasRepositorio::adicionar_membro`] e
//! [`ConversasRepositorio::sair_do_grupo`]; a imagem ou o emoji (2.23, CON-15):
//! [`ConversasRepositorio::alterar_avatar_do_grupo`] e o `avatar` da criação. Fixar,
//! desafixar e reordenar as fixadas (2.10, CON-03): [`ConversasRepositorio::fixar`],
//! [`ConversasRepositorio::desafixar`] e [`ConversasRepositorio::mover_fixada`]. Arquivar e
//! desarquivar (2.11, CON-04): [`ConversasRepositorio::arquivar`].
//!
//! As mudanças da lista da conta (as fixadas e o arquivar) valem na hora, na cópia local, e vão ao
//! servidor por uma fila, na ordem em que foram pedidas, cada uma depois da resposta da outra.
//! Duas mudanças seguidas não chegam trocadas ao servidor: o `PATCH` das fixadas leva a lista
//! inteira, e o último que chega fica valendo; o arquivar desfixa, e um "fixar" que chegasse depois
//! dele fixaria a arquivada. Depois de um erro, a recarga (o `GET /conversas`) espera o fim da fila
//! (`enviar_em_ordem`).

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError, Weak};

use conversa_banco::{Banco, ConversaEntidade, Tabela};
use conversa_modelo::Relogio;
use conversa_modelo::conversa::{Conversa, MembroConversa, ordenar_membros};
use conversa_modelo::lista::{direta_com, fixadas, fixadas_ao_desafixar, fixadas_ao_fixar, fixadas_ao_mover};
use conversa_rede::dto::{
    AlterarConversaRequisicao, ArquivarRequisicao, CriarConversaRequisicao, FixadasDto, IncluirMembroRequisicao,
    MembroDto,
};
use conversa_rede::{Campo, ConversaApi, ErroApi};
use time::OffsetDateTime;
use tokio::runtime::Handle;
use tokio::sync::{mpsc, oneshot, watch};

use crate::Estado;
use crate::mapeadores::{conversa_para_entidade, entidade_para_conversa};
use crate::no_banco::{Gravacao, no_banco, no_banco_da_conta};

/// O `tipo` da conversa direta no `PUT /conversa`.
const TIPO_DIRETA: i32 = 1;
/// O `tipo` do grupo no `PUT /conversa`.
const TIPO_GRUPO: i32 = 2;

/// Por que o grupo não ficou pronto (CON-07, S8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroDoGrupo {
    /// Sem sessão (a tela da conta não fica aberta sem ela).
    SemSessao,
    /// O grupo não foi criado: nada mudou no servidor (o 403 de quem não tem a permissão de uso
    /// `grupo`, por exemplo).
    Api(ErroApi),
    /// O grupo foi criado, mas nem todos entraram nele (S8: o servidor cria a conversa e põe os
    /// membros em pedidos separados). `faltam` são os que não entraram, na ordem do pedido; o
    /// [`ConversasRepositorio::completar_grupo`] põe só eles, no mesmo grupo.
    Incompleto {
        conversa_id: i64,
        faltam: Vec<i64>,
        erro: ErroApi,
    },
}

/// Por que a direta não abriu (CON-06, S8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroDaDireta {
    /// Sem sessão (a tela da conta não fica aberta sem ela).
    SemSessao,
    /// A conversa não foi criada: nada mudou no servidor.
    Api(ErroApi),
    /// A conversa foi criada, mas alguém não entrou nela (S8: o servidor cria a conversa e põe os
    /// membros em pedidos separados). Tentar de novo com o mesmo contato põe os membros nela,
    /// sem criar outra.
    Incompleta { conversa_id: i64, erro: ErroApi },
}

/// A imagem ou o emoji do grupo, no lugar da inicial (CON-15; ≈ K `AvatarGrupo`): um tira o
/// outro. "Remover" é a falta dos dois (`None`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AvatarDoGrupo {
    /// O id de um anexo de imagem meu, já enviado (o envio de anexo é da Etapa 4).
    Imagem(i64),
    Emoji(String),
}

/// O `PATCH /conversa` da imagem ou do emoji: os dois campos vão, um deles (ou os dois) `null`.
fn pedido_do_avatar(conversa_id: i64, avatar: Option<&AvatarDoGrupo>) -> AlterarConversaRequisicao {
    let (avatar_anexo_id, emoji) = match avatar {
        Some(AvatarDoGrupo::Imagem(anexo_id)) => (Campo::Valor(*anexo_id), Campo::Nulo),
        Some(AvatarDoGrupo::Emoji(emoji)) => (Campo::Nulo, Campo::Valor(emoji.clone())),
        None => (Campo::Nulo, Campo::Nulo),
    };
    AlterarConversaRequisicao {
        id: conversa_id,
        descricao: None,
        avatar_anexo_id,
        emoji,
    }
}

/// A lista de conversas. Clonar é barato (a mesma lista).
#[derive(Clone)]
pub struct ConversasRepositorio {
    interno: Arc<Interno>,
}

struct Interno {
    api: ConversaApi,
    banco: Option<Arc<Banco>>,
    /// A data da arquivada na cópia local (o servidor guarda a dele; a próxima carga a traz).
    relogio: Arc<dyn Relogio>,
    /// O usuário da sessão (o ciclo da sessão põe, 2.7).
    usuario: Arc<Estado<Option<i64>>>,
    lista: Estado<Vec<Conversa>>,
    /// A primeira carga desde o começo da sessão terminou (com ou sem sucesso): sem ela, a lista
    /// vazia é "carregando", e não "nenhuma conversa".
    carregada: Estado<bool>,
    /// A direta criada sem todos os membros, por contato (S8): a próxima tentativa termina esta.
    incompletas: Mutex<HashMap<i64, i64>>,
    /// Uma mudança da lista da conta por vez: a cópia local muda e o pedido entra na fila juntos,
    /// e a recarga do fim da fila não passa no meio de uma mudança.
    mudar: tokio::sync::Mutex<()>,
    /// A fila dos pedidos ao servidor (a tarefa `enviar_em_ordem`).
    fila: mpsc::UnboundedSender<NaFila>,
}

/// Uma mudança da lista da conta, a caminho do servidor.
#[derive(Debug)]
enum Pedido {
    /// `PATCH /conversa/fixadas` com a ordem inteira.
    Fixadas(Vec<i64>),
    /// `PATCH /conversa/arquivada`.
    Arquivar(ArquivarRequisicao),
}

impl Pedido {
    /// O que é, para o registro.
    fn nome(&self) -> &'static str {
        match self {
            Self::Fixadas(_) => "as fixadas",
            Self::Arquivar(ArquivarRequisicao { arquivada: true, .. }) => "arquivar",
            Self::Arquivar(_) => "desarquivar",
        }
    }
}

/// Um pedido na fila e quem espera a resposta dele.
struct NaFila {
    pedido: Pedido,
    resposta: oneshot::Sender<Result<(), ErroApi>>,
}

impl ConversasRepositorio {
    pub(crate) fn new(
        rt: &Handle,
        api: ConversaApi,
        banco: Option<Arc<Banco>>,
        usuario: Arc<Estado<Option<i64>>>,
        relogio: Arc<dyn Relogio>,
    ) -> Self {
        let (fila, pedidos) = mpsc::unbounded_channel();
        let repositorio = Self {
            interno: Arc::new(Interno {
                api,
                banco: banco.clone(),
                relogio,
                usuario,
                lista: Estado::new(Vec::new()),
                carregada: Estado::new(false),
                incompletas: Mutex::new(HashMap::new()),
                mudar: tokio::sync::Mutex::new(()),
                fila,
            }),
        };
        // Fraco: a fila acaba com o repositório (o último clone leva a ponta que manda).
        rt.spawn(enviar_em_ordem(Arc::downgrade(&repositorio.interno), pedidos));
        if let Some(banco) = banco {
            // Fraco: o aviso fica guardado no banco, que o `Interno` segura.
            let fraco: Weak<Interno> = Arc::downgrade(&repositorio.interno);
            banco.ao_mudar(move |tabelas| {
                if tabelas.contains(&Tabela::Conversa)
                    && let Some(interno) = fraco.upgrade()
                {
                    interno.reler();
                }
            });
        }
        repositorio
    }

    /// A lista de agora e cada mudança, sem ordem (a tela ordena: `conversa_modelo::lista`).
    pub fn assinar(&self) -> watch::Receiver<Vec<Conversa>> {
        self.interno.lista.assinar()
    }

    pub fn atuais(&self) -> Vec<Conversa> {
        self.interno.lista.atual()
    }

    /// A primeira carga da sessão já terminou (com ou sem sucesso).
    pub fn assinar_carregada(&self) -> watch::Receiver<bool> {
        self.interno.carregada.assinar()
    }

    /// Lê a cópia local (a lista aparece antes da rede, como no Kotlin).
    pub async fn carregar(&self) {
        let Some(banco) = self.interno.banco.clone() else {
            return;
        };
        if let Some(lista) = no_banco(&banco, "conversas", |banco| banco.conversas()).await {
            self.interno.publicar(lista);
        }
    }

    /// `GET /conversas` → troca a cópia local (quem não veio saiu: a conversa que a pessoa deixou,
    /// a apagada). Com banco, a lista nova chega pelo aviso dele. O erro volta para a tela, e a
    /// lista de antes fica. A resposta que chega depois de a conta sair é jogada fora: não volta
    /// à tela nem ao disco (a geração do banco, anotada antes do pedido).
    pub async fn atualizar(&self) -> Result<(), ErroApi> {
        let eu = self.interno.usuario.atual();
        let geracao = self.interno.banco.as_ref().map(|banco| banco.geracao());
        let resultado = self.interno.api.conversas().await;
        if self.interno.usuario.atual() != eu {
            tracing::info!("a conta saiu enquanto as conversas vinham: a resposta fica de fora");
            return Ok(());
        }
        let lista = match resultado {
            Ok(lista) => lista,
            Err(erro) => {
                tracing::info!("as conversas não atualizaram: {}", erro.para_registro());
                self.interno.carregada.definir(true);
                return Err(erro);
            }
        };
        tracing::debug!(quantas = lista.len(), "conversas");
        let entidades: Vec<ConversaEntidade> = lista.into_iter().map(conversa_para_entidade).collect();
        match (self.interno.banco.clone(), geracao) {
            (Some(banco), Some(geracao)) => {
                let gravou = no_banco_da_conta(&banco, geracao, "conversas", {
                    let entidades = entidades.clone();
                    move |banco| banco.substituir_conversas(&entidades)
                })
                .await;
                match gravou {
                    Gravacao::Feita(()) => {}
                    Gravacao::DeOutraConta => return Ok(()),
                    // O banco que não gravou não deixa a tela sem a lista que chegou.
                    Gravacao::Falhou => self.interno.publicar(entidades),
                }
            }
            _ => self.interno.publicar(entidades),
        }
        self.interno.carregada.definir(true);
        Ok(())
    }

    // --- Fixar (2.10, CON-03) ---

    /// Fixa a conversa: ela entra no fim das fixadas (≈ K `fixar`; W `fixarConversa`).
    pub async fn fixar(&self, id: i64) -> Result<(), ErroApi> {
        self.mudar_fixadas(|conversas| fixadas_ao_fixar(conversas, id)).await
    }

    /// Desafixa a conversa: as de baixo sobem.
    pub async fn desafixar(&self, id: i64) -> Result<(), ErroApi> {
        self.mudar_fixadas(|conversas| fixadas_ao_desafixar(conversas, id))
            .await
    }

    /// Leva a fixada `id` para antes de `alvo`, ou depois com `depois` (o arraste; W
    /// `moverFixada`).
    pub async fn mover_fixada(&self, id: i64, alvo: i64, depois: bool) -> Result<(), ErroApi> {
        self.mudar_fixadas(|conversas| fixadas_ao_mover(conversas, id, alvo, depois))
            .await
    }

    /// `PATCH /conversa/fixadas` com a lista inteira, na ordem que `calcular` dá a partir da lista
    /// de agora (≈ K e W `salvarFixadas`). A ordem nova vale na hora (o banco, que a lista segue)
    /// e vai ao servidor pela fila; se ele recusa, o `GET /conversas` do fim da fila traz a dele de
    /// volta, e o erro volta para quem pediu. Sem mudança, nada vai ao servidor.
    async fn mudar_fixadas(&self, calcular: impl FnOnce(&[Conversa]) -> Vec<i64>) -> Result<(), ErroApi> {
        let espera = {
            let _uma_por_vez = self.interno.mudar.lock().await;
            let atuais = self.atuais();
            let ordem = calcular(&atuais);
            if ordem == fixadas(&atuais) {
                return Ok(());
            }
            self.aplicar_fixadas(ordem.clone()).await;
            self.na_fila(Pedido::Fixadas(ordem))
        };
        resposta_da_fila(espera).await
    }

    /// Põe o pedido na fila, com a trava `mudar` na mão e logo depois de mudar a cópia local: a
    /// ordem da fila é a das mudanças.
    fn na_fila(&self, pedido: Pedido) -> oneshot::Receiver<Result<(), ErroApi>> {
        let (resposta, espera) = oneshot::channel();
        // Sem a tarefa da fila (o runtime acabou), a espera volta com o erro.
        let _ = self.interno.fila.send(NaFila { pedido, resposta });
        espera
    }

    /// Manda o pedido ao servidor (a tarefa da fila, um por vez).
    async fn enviar(&self, pedido: Pedido) -> Result<(), ErroApi> {
        match pedido {
            Pedido::Fixadas(ordem) => self
                .interno
                .api
                .ordenar_fixadas(&FixadasDto { conversas: ordem })
                .await
                .map(drop),
            Pedido::Arquivar(corpo) => self.interno.api.arquivar_conversa(&corpo).await.map(drop),
        }
    }

    /// A ordem das fixadas na cópia local: no banco (a lista chega pelo aviso dele) ou, sem
    /// ele, na lista da memória.
    async fn aplicar_fixadas(&self, ordem: Vec<i64>) {
        if let Some(banco) = self.interno.banco.clone() {
            let gravou = no_banco(&banco, "fixadas", {
                let ordem = ordem.clone();
                move |banco| banco.aplicar_fixadas(&ordem)
            })
            .await;
            if gravou.is_some() {
                return;
            }
        }
        self.interno.lista.alterar(|lista| ordenar_na_memoria(lista, &ordem));
    }

    // --- Arquivar (2.11, CON-04) ---

    /// Arquiva (`arquivada`) ou desarquiva a conversa (≈ K `arquivar`; W `arquivarConversa`): na
    /// hora na cópia local, com a data de agora (arquivar também desfixa, e as fixadas de baixo
    /// sobem), e o `PATCH /conversa/arquivada` pela fila; se o servidor recusa, o `GET /conversas`
    /// do fim da fila traz a lista dele de volta, e o erro volta para quem pediu. O pedido vai
    /// mesmo quando a cópia local já está assim, como no web e no Kotlin (ela pode estar atrasada).
    pub async fn arquivar(&self, id: i64, arquivada: bool) -> Result<(), ErroApi> {
        let espera = {
            let _uma_por_vez = self.interno.mudar.lock().await;
            let arquivada_em = arquivada.then(|| self.interno.relogio.agora());
            self.aplicar_arquivada(id, arquivada_em).await;
            self.na_fila(Pedido::Arquivar(ArquivarRequisicao {
                conversa: id,
                arquivada,
            }))
        };
        resposta_da_fila(espera).await
    }

    /// A arquivada na cópia local: no banco (que também desfixa) ou, sem ele, na lista da memória.
    async fn aplicar_arquivada(&self, id: i64, arquivada_em: Option<OffsetDateTime>) {
        if let Some(banco) = self.interno.banco.clone() {
            let gravou = no_banco(&banco, "arquivada", move |banco| {
                banco.marcar_arquivada(id, arquivada_em)
            })
            .await;
            if gravou.is_some() {
                return;
            }
        }
        let ordem = arquivada_em.map(|_| fixadas_ao_desafixar(&self.atuais(), id));
        self.interno.lista.alterar(|lista| {
            if let Some(conversa) = lista.iter_mut().find(|c| c.id == id) {
                conversa.arquivada_em = arquivada_em;
            }
            if let Some(ordem) = &ordem {
                ordenar_na_memoria(lista, ordem);
            }
        });
    }

    /// O id da conversa direta com o contato, criada se ainda não existe (≈ K
    /// `obterOuCriarDireta`; W `obterOuCriarConversaDireta`; CON-06):
    /// - a que já existe na lista (`tipo` 1 com o `destinatario_id` do contato), sem nada ir ao
    ///   servidor: ele não procura a existente ao criar (S8);
    /// - senão, `PUT /conversa {descricao:"", tipo:1}`, `PUT /conversa/usuario` para mim e para
    ///   o contato, nessa ordem, e o `GET /conversas` (a direta entra na lista com o nome dele).
    ///
    /// A falha depois de criar volta como [`ErroDaDireta::Incompleta`], e a conversa criada fica
    /// guardada: a próxima tentativa com o contato só põe os membros nela.
    pub async fn obter_ou_criar_direta(&self, contato_id: i64) -> Result<i64, ErroDaDireta> {
        if let Some(direta) = direta_com(&self.atuais(), contato_id) {
            return Ok(direta.id);
        }
        let Some(eu) = self.interno.usuario.atual() else {
            return Err(ErroDaDireta::SemSessao);
        };
        let incompleta = trava(&self.interno.incompletas).get(&contato_id).copied();
        let conversa_id = match incompleta {
            Some(conversa_id) => {
                tracing::info!(conversa = conversa_id, "a direta incompleta de antes: só os membros");
                conversa_id
            }
            None => {
                let criada = self
                    .interno
                    .api
                    .criar_conversa(&CriarConversaRequisicao {
                        descricao: Some(String::new()),
                        tipo: TIPO_DIRETA,
                    })
                    .await
                    .map_err(ErroDaDireta::Api)?;
                criada.id
            }
        };
        let membros = if contato_id == eu {
            vec![eu]
        } else {
            vec![eu, contato_id]
        };
        for usuario_id in membros {
            let incluido = self
                .interno
                .api
                .incluir_membro(&IncluirMembroRequisicao {
                    conversa_id,
                    usuario_id,
                })
                .await;
            if let Err(erro) = incluido {
                tracing::warn!(
                    conversa = conversa_id,
                    "a direta foi criada, mas os membros não entraram (S8): {}",
                    erro.para_registro()
                );
                trava(&self.interno.incompletas).insert(contato_id, conversa_id);
                return Err(ErroDaDireta::Incompleta { conversa_id, erro });
            }
        }
        trava(&self.interno.incompletas).remove(&contato_id);
        // A direta já existe: a recarga que falha não a desfaz (o erro já foi ao registro, e a
        // próxima recarga a traz).
        let _ = self.atualizar().await;
        Ok(conversa_id)
    }

    /// Cria o grupo `nome` com os `membros` (≈ K `criarGrupo`; W `criarGrupo`; CON-07):
    /// `PUT /conversa {descricao, tipo:2}`, o `PUT /conversa/usuario` para mim e para cada membro,
    /// um depois do outro, e o `GET /conversas` (o grupo entra na lista). Devolve o id do grupo.
    ///
    /// Eu entro também (o web e o Kotlin mandam; o servidor já põe quem cria e devolve o membro
    /// que já existe sem erro). Os membros vão um por vez, e não juntos como no web, para saber
    /// quem ficou de fora (S8): a falha depois de criar volta como [`ErroDoGrupo::Incompleto`],
    /// com os que faltam, e a lista é recarregada mesmo assim (o grupo existe, comigo nele).
    ///
    /// O `avatar` escolhido (2.23) vai depois dos membros e antes da recarga, como o web e o
    /// Kotlin: o grupo entra na lista já com ele. Se só ele falhar, o grupo fica pronto assim
    /// mesmo (Kotlin; a linha `WARN` vai ao registro). Com o grupo incompleto, ele vai no
    /// [`ConversasRepositorio::completar_grupo`].
    pub async fn criar_grupo(
        &self,
        nome: &str,
        membros: &[i64],
        avatar: Option<&AvatarDoGrupo>,
    ) -> Result<i64, ErroDoGrupo> {
        let Some(eu) = self.interno.usuario.atual() else {
            return Err(ErroDoGrupo::SemSessao);
        };
        let criado = self
            .interno
            .api
            .criar_conversa(&CriarConversaRequisicao {
                descricao: Some(nome.trim().to_owned()),
                tipo: TIPO_GRUPO,
            })
            .await
            .map_err(ErroDoGrupo::Api)?;
        let mut todos = vec![eu];
        for &membro in membros {
            if !todos.contains(&membro) {
                todos.push(membro);
            }
        }
        self.incluir_no_grupo(criado.id, &todos, avatar).await
    }

    /// O "Tentar de novo" do grupo incompleto (S8): põe os que `faltam` no grupo que já existe,
    /// sem criar outro, depois o `avatar` escolhido, e recarrega a lista.
    pub async fn completar_grupo(
        &self,
        conversa_id: i64,
        faltam: &[i64],
        avatar: Option<&AvatarDoGrupo>,
    ) -> Result<i64, ErroDoGrupo> {
        if self.interno.usuario.atual().is_none() {
            return Err(ErroDoGrupo::SemSessao);
        }
        self.incluir_no_grupo(conversa_id, faltam, avatar).await
    }

    /// Põe os membros no grupo, um por vez; no primeiro que falha, para e devolve ele e os de
    /// depois. Com todos dentro, o `avatar`. A lista é recarregada nos dois casos.
    async fn incluir_no_grupo(
        &self,
        conversa_id: i64,
        membros: &[i64],
        avatar: Option<&AvatarDoGrupo>,
    ) -> Result<i64, ErroDoGrupo> {
        for (feitos, &usuario_id) in membros.iter().enumerate() {
            let incluido = self
                .interno
                .api
                .incluir_membro(&IncluirMembroRequisicao {
                    conversa_id,
                    usuario_id,
                })
                .await;
            if let Err(erro) = incluido {
                let faltam = membros.get(feitos..).unwrap_or_default().to_vec();
                tracing::warn!(
                    conversa = conversa_id,
                    faltam = faltam.len(),
                    "o grupo foi criado, mas nem todos entraram (S8): {}",
                    erro.para_registro()
                );
                let _ = self.atualizar().await;
                return Err(ErroDoGrupo::Incompleto {
                    conversa_id,
                    faltam,
                    erro,
                });
            }
        }
        if let Some(avatar) = avatar
            && let Err(erro) = self
                .interno
                .api
                .alterar_conversa(&pedido_do_avatar(conversa_id, Some(avatar)))
                .await
        {
            tracing::warn!(
                conversa = conversa_id,
                "o grupo ficou pronto sem a imagem ou o emoji: {}",
                erro.para_registro()
            );
        }
        // O grupo já existe: a recarga que falha não o desfaz (o erro já foi ao registro).
        let _ = self.atualizar().await;
        Ok(conversa_id)
    }

    // --- Dados do grupo (2.14, CON-08) ---

    /// Os membros da conversa, pelo nome (`GET /conversa/usuarios`; ≈ K `membros`; W
    /// `carregarUsuariosConversa`). O servidor manda sem ordem; o Kotlin ordena pelo nome, e aqui
    /// também. Cada um leva o id do vínculo (o que o "Sair do grupo" tira).
    pub async fn membros(&self, conversa_id: i64) -> Result<Vec<MembroConversa>, ErroApi> {
        self.membros_e_criador(conversa_id).await.map(|(membros, _)| membros)
    }

    /// Os [`membros`](Self::membros) e o `usuario_id` de quem criou a conversa, se ainda estiver
    /// nela (o `criador` do `GET /conversa/usuarios`; S15): no grupo, só essa pessoa remove os
    /// outros.
    pub async fn membros_e_criador(&self, conversa_id: i64) -> Result<(Vec<MembroConversa>, Option<i64>), ErroApi> {
        let lista = self.interno.api.membros(conversa_id).await.inspect_err(|erro| {
            tracing::info!(
                conversa = conversa_id,
                "os membros não vieram: {}",
                erro.para_registro()
            );
        })?;
        let criador = lista.iter().find(|m| m.criador).map(|m| m.usuario_id);
        let mut membros: Vec<MembroConversa> = lista.into_iter().map(MembroDto::para_modelo).collect();
        ordenar_membros(&mut membros);
        Ok((membros, criador))
    }

    /// Tira outra pessoa do grupo (`DELETE /conversa/usuario?id=<vínculo>`; W
    /// `removerMembroGrupo`; S15): `vinculo` é o `vinculo_id` do [`MembroConversa`]. Só quem criou
    /// o grupo pode; o servidor recusa o resto com o motivo. A conversa continua na minha lista;
    /// quem chama pede os membros de novo.
    pub async fn remover_membro(&self, conversa_id: i64, vinculo: i64) -> Result<(), ErroApi> {
        self.interno
            .api
            .remover_vinculo(vinculo)
            .await
            .map(|_| ())
            .inspect_err(|erro| {
                tracing::info!(conversa = conversa_id, "o membro não saiu: {}", erro.para_registro());
            })
    }

    /// Renomeia o grupo (`PATCH /conversa {id, descricao}`; ≈ K `renomear`; W `renomearGrupo`),
    /// com o nome sem os espaços, e recarrega a lista. Devolve o nome que o servidor guardou.
    /// Quem chama confere o nome vazio (o servidor aceitaria).
    pub async fn renomear_grupo(&self, conversa_id: i64, nome: &str) -> Result<String, ErroApi> {
        let nome = nome.trim().to_owned();
        let alterada = self
            .interno
            .api
            .alterar_conversa(&AlterarConversaRequisicao {
                id: conversa_id,
                descricao: Some(nome.clone()),
                ..AlterarConversaRequisicao::default()
            })
            .await
            .inspect_err(|erro| {
                tracing::info!(
                    conversa = conversa_id,
                    "o grupo não foi renomeado: {}",
                    erro.para_registro()
                );
            })?;
        // O nome novo já vale no servidor: a recarga que falha não o desfaz.
        let _ = self.atualizar().await;
        Ok(alterada.descricao.unwrap_or(nome))
    }

    /// Troca a imagem ou o emoji do grupo (`PATCH /conversa {id, avatar_anexo_id, emoji}`, os dois
    /// campos, um deles `null`; `None` tira os dois; ≈ K `AvatarDoGrupo.alterar`; W
    /// `alterarAvatarGrupo`) e recarrega a lista, que o painel e a lista mostram. Os outros membros
    /// recebem o WS 40.
    pub async fn alterar_avatar_do_grupo(
        &self,
        conversa_id: i64,
        avatar: Option<&AvatarDoGrupo>,
    ) -> Result<(), ErroApi> {
        self.interno
            .api
            .alterar_conversa(&pedido_do_avatar(conversa_id, avatar))
            .await
            .inspect_err(|erro| {
                tracing::info!(
                    conversa = conversa_id,
                    "a imagem ou o emoji do grupo não mudou: {}",
                    erro.para_registro()
                );
            })?;
        // Já vale no servidor: a recarga que falha não desfaz (a próxima traz).
        let _ = self.atualizar().await;
        Ok(())
    }

    /// Põe a pessoa no grupo (`PUT /conversa/usuario`; ≈ K `adicionarMembro`; W
    /// `adicionarMembroGrupo`). A lista das conversas não muda; quem mostra os membros os pede de
    /// novo.
    pub async fn adicionar_membro(&self, conversa_id: i64, usuario_id: i64) -> Result<(), ErroApi> {
        self.interno
            .api
            .incluir_membro(&IncluirMembroRequisicao {
                conversa_id,
                usuario_id,
            })
            .await
            .map(|_| ())
            .inspect_err(|erro| {
                tracing::info!(conversa = conversa_id, "o membro não entrou: {}", erro.para_registro());
            })
    }

    /// Sai do grupo (`DELETE /conversa/usuario?id=<vínculo>`; ≈ K `sair`; S15): `meu_vinculo` é
    /// o id do **meu vínculo** (o `vinculo_id` do [`MembroConversa`]), e não o meu id. A conversa
    /// some da lista na hora (como o Kotlin, que a apaga do Room), e a lista é recarregada.
    pub async fn sair_do_grupo(&self, conversa_id: i64, meu_vinculo: i64) -> Result<(), ErroApi> {
        self.interno
            .api
            .remover_vinculo(meu_vinculo)
            .await
            .inspect_err(|erro| {
                tracing::info!(conversa = conversa_id, "não saiu do grupo: {}", erro.para_registro());
            })?;
        match self.interno.banco.clone() {
            Some(banco) => {
                no_banco(&banco, "sair do grupo", move |banco| {
                    banco.remover_conversa(conversa_id)
                })
                .await;
            }
            None => {
                let sem_ela = self.atuais().into_iter().filter(|c| c.id != conversa_id).collect();
                self.interno.lista.definir(sem_ela);
            }
        }
        // A conversa já saiu da lista: a recarga que falha não a traz de volta.
        let _ = self.atualizar().await;
        Ok(())
    }

    /// O fim da sessão (2.4): a lista some (o banco já foi apagado) e a próxima sessão começa
    /// "carregando".
    pub(crate) fn limpar(&self) {
        self.interno.carregada.definir(false);
        self.interno.lista.definir(Vec::new());
        trava(&self.interno.incompletas).clear();
    }
}

impl Interno {
    /// Relê o banco depois de uma escrita (na thread de quem escreveu, fora da trava dele).
    fn reler(&self) {
        let Some(banco) = &self.banco else {
            return;
        };
        match banco.conversas() {
            Ok(lista) => self.publicar(lista),
            Err(erro) => tracing::warn!(%erro, "a lista de conversas não foi relida"),
        }
    }

    fn publicar(&self, lista: Vec<ConversaEntidade>) {
        self.lista
            .definir(lista.into_iter().map(entidade_para_conversa).collect());
    }
}

/// A tarefa da fila: manda os pedidos na ordem, cada um depois da resposta do outro. Depois de um
/// erro, a recarga (o `GET /conversas`, que traz a lista do servidor de volta) espera o fim da
/// fila: os pedidos de depois já mudaram a lista local e vão mudar a do servidor, e a recarga no
/// meio apagaria da tela o que eles mudaram. Acaba com o repositório.
async fn enviar_em_ordem(fraco: Weak<Interno>, mut pedidos: mpsc::UnboundedReceiver<NaFila>) {
    let mut recarregar = false;
    while let Some(NaFila { pedido, resposta }) = pedidos.recv().await {
        let Some(interno) = fraco.upgrade() else {
            break;
        };
        let repositorio = ConversasRepositorio { interno };
        let nome = pedido.nome();
        let resultado = repositorio.enviar(pedido).await;
        if let Err(erro) = &resultado {
            tracing::info!("{nome}: o servidor não mudou: {}", erro.para_registro());
            recarregar = true;
        }
        if recarregar {
            // Com a trava das mudanças, nenhuma entra na fila entre olhar e recarregar.
            let _uma_por_vez = repositorio.interno.mudar.lock().await;
            if pedidos.is_empty() {
                recarregar = false;
                // A recarga que também falha deixa a lista local até a próxima carga (o erro dela
                // já foi ao registro).
                let _ = repositorio.atualizar().await;
            }
        }
        // Quem pediu pode já ter desistido de esperar: o pedido foi do mesmo jeito.
        let _ = resposta.send(resultado);
    }
}

/// A ordem das fixadas na lista da memória (posição = índice + 1); as outras ficam sem ordem.
fn ordenar_na_memoria(lista: &mut [Conversa], ordem: &[i64]) {
    for conversa in lista {
        conversa.fixada_ordem = ordem
            .iter()
            .position(|&id| id == conversa.id)
            .and_then(|posicao| i32::try_from(posicao + 1).ok());
    }
}

/// A resposta do servidor ao pedido da fila.
async fn resposta_da_fila(espera: oneshot::Receiver<Result<(), ErroApi>>) -> Result<(), ErroApi> {
    espera.await.unwrap_or_else(|_| {
        Err(ErroApi::Interno {
            motivo: "a fila da lista de conversas acabou antes da resposta".to_string(),
        })
    })
}

/// Trava sem pânico: um pânico em outra thread com a trava na mão não apaga o que ela guarda.
fn trava<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}
