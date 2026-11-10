//! As conversas da conta (≈ K `core/data` `ConversasRepositorio.kt`; CON-01, FC-204): a lista da
//! tela, que segue o banco local, e o `GET /conversas` que troca a cópia local.
//!
//! O banco é a fonte, como o Room no Kotlin: a cada escrita na tabela `conversa` (o `GET
//! /conversas` daqui, a ressincronização e os eventos do socket, 2.7, e o fim da sessão, que
//! apaga tudo), a lista é relida e publicada. Sem banco (os testes, ou o banco que não abriu), a
//! lista fica só na memória.

use std::sync::{Arc, Weak};

use conversa_banco::{Banco, ConversaEntidade, Tabela};
use conversa_modelo::conversa::Conversa;
use conversa_rede::{ConversaApi, ErroApi};
use tokio::sync::watch;

use crate::Estado;
use crate::mapeadores::{conversa_para_entidade, entidade_para_conversa};
use crate::no_banco::no_banco;

/// A lista de conversas. Clonar é barato (a mesma lista).
#[derive(Clone)]
pub struct ConversasRepositorio {
    interno: Arc<Interno>,
}

struct Interno {
    api: ConversaApi,
    banco: Option<Arc<Banco>>,
    lista: Estado<Vec<Conversa>>,
    /// A primeira carga desde o começo da sessão terminou (com ou sem sucesso): sem ela, a lista
    /// vazia é "carregando", e não "nenhuma conversa".
    carregada: Estado<bool>,
}

impl ConversasRepositorio {
    pub(crate) fn new(api: ConversaApi, banco: Option<Arc<Banco>>) -> Self {
        let repositorio = Self {
            interno: Arc::new(Interno {
                api,
                banco: banco.clone(),
                lista: Estado::new(Vec::new()),
                carregada: Estado::new(false),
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

    /// O fim da sessão (2.4): a lista some (o banco já foi apagado) e a próxima sessão começa
    /// "carregando".
    pub(crate) fn limpar(&self) {
        self.interno.carregada.definir(false);
        self.interno.lista.definir(Vec::new());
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
