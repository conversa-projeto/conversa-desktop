//! As conversas da conta (≈ K `core/data` `ConversasRepositorio.kt`; CON-01, FC-204): a lista da
//! tela, que segue o banco local, e o `GET /conversas` que troca a cópia local.
//!
//! O banco é a fonte, como o Room no Kotlin: a cada escrita na tabela `conversa` (o `GET
//! /conversas` daqui, a ressincronização e os eventos do socket, 2.7, e o fim da sessão, que
//! apaga tudo), a lista é relida e publicada. Sem banco (os testes, ou o banco que não abriu), a
//! lista fica só na memória.
//!
//! A conversa direta (2.8, CON-06): [`ConversasRepositorio::obter_ou_criar_direta`].

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError, Weak};

use conversa_banco::{Banco, ConversaEntidade, Tabela};
use conversa_modelo::conversa::Conversa;
use conversa_modelo::lista::direta_com;
use conversa_rede::dto::{CriarConversaRequisicao, IncluirMembroRequisicao};
use conversa_rede::{ConversaApi, ErroApi};
use tokio::sync::watch;

use crate::Estado;
use crate::mapeadores::{conversa_para_entidade, entidade_para_conversa};
use crate::no_banco::no_banco;

/// O `tipo` da conversa direta no `PUT /conversa`.
const TIPO_DIRETA: i32 = 1;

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

/// A lista de conversas. Clonar é barato (a mesma lista).
#[derive(Clone)]
pub struct ConversasRepositorio {
    interno: Arc<Interno>,
}

struct Interno {
    api: ConversaApi,
    banco: Option<Arc<Banco>>,
    /// O usuário da sessão (o ciclo da sessão põe, 2.7).
    usuario: Arc<Estado<Option<i64>>>,
    lista: Estado<Vec<Conversa>>,
    /// A primeira carga desde o começo da sessão terminou (com ou sem sucesso): sem ela, a lista
    /// vazia é "carregando", e não "nenhuma conversa".
    carregada: Estado<bool>,
    /// A direta criada sem todos os membros, por contato (S8): a próxima tentativa termina esta.
    incompletas: Mutex<HashMap<i64, i64>>,
}

impl ConversasRepositorio {
    pub(crate) fn new(api: ConversaApi, banco: Option<Arc<Banco>>, usuario: Arc<Estado<Option<i64>>>) -> Self {
        let repositorio = Self {
            interno: Arc::new(Interno {
                api,
                banco: banco.clone(),
                usuario,
                lista: Estado::new(Vec::new()),
                carregada: Estado::new(false),
                incompletas: Mutex::new(HashMap::new()),
            }),
        };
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
    /// lista de antes fica.
    pub async fn atualizar(&self) -> Result<(), ErroApi> {
        let resultado = self.interno.api.conversas().await;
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
        match self.interno.banco.clone() {
            Some(banco) => {
                let gravou = no_banco(&banco, "conversas", {
                    let entidades = entidades.clone();
                    move |banco| banco.substituir_conversas(&entidades)
                })
                .await;
                // O banco que não gravou não deixa a tela sem a lista que chegou.
                if gravou.is_none() {
                    self.interno.publicar(entidades);
                }
            }
            None => self.interno.publicar(entidades),
        }
        self.interno.carregada.definir(true);
        Ok(())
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

/// Trava sem pânico: um pânico em outra thread com a trava na mão não apaga o que ela guarda.
fn trava<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}
