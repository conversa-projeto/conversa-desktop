//! Os contatos (≈ K `core/data` `ContatosRepositorio.kt`; CON-11, FC-210): a cópia local de
//! `GET /usuario/contatos`, que hoje traz todas as contas, com a própria e os bots, e sem foto
//! (doc 01 §5.1).
//!
//! O banco é a fonte, como nas conversas (2.6): a ressincronização e o WS 66 trocam a cópia local
//! (1.15), e cada escrita na tabela `contato` relê a lista. As telas recebem os **outros**, sem o
//! próprio usuário e por nome (a "Nova conversa", a busca, o @); o Perfil lê o próprio
//! ([`ContatosRepositorio::eu`]).

use std::sync::{Arc, Weak};

use conversa_banco::{Banco, Tabela};
use conversa_modelo::conversa::Contato;
use conversa_rede::ConversaApi;
use tokio::sync::watch;

use crate::Estado;
use crate::mapeadores::{contato_para_entidade, entidade_para_contato};
use crate::no_banco::{Gravacao, no_banco, no_banco_da_conta};

/// Os contatos. Clonar é barato (a mesma lista).
#[derive(Clone)]
pub struct ContatosRepositorio {
    interno: Arc<Interno>,
}

struct Interno {
    api: ConversaApi,
    banco: Arc<Banco>,
    /// O usuário da sessão (o ciclo da sessão põe, 2.7).
    usuario: Arc<Estado<Option<i64>>>,
    /// Todos, como estão no banco.
    todos: Estado<Vec<Contato>>,
    /// Sem o próprio usuário.
    outros: Estado<Vec<Contato>>,
}

impl ContatosRepositorio {
    pub fn new(api: ConversaApi, banco: Arc<Banco>, usuario: Arc<Estado<Option<i64>>>) -> Self {
        let repositorio = Self {
            interno: Arc::new(Interno {
                api,
                banco: Arc::clone(&banco),
                usuario,
                todos: Estado::new(Vec::new()),
                outros: Estado::new(Vec::new()),
            }),
        };
        // Fraco: o aviso fica guardado no banco, que o `Interno` segura.
        let fraco: Weak<Interno> = Arc::downgrade(&repositorio.interno);
        banco.ao_mudar(move |tabelas| {
            if tabelas.contains(&Tabela::Contato)
                && let Some(interno) = fraco.upgrade()
            {
                interno.reler();
            }
        });
        repositorio
    }

    /// Os contatos sem o próprio usuário, por nome, e cada mudança.
    pub fn assinar_outros(&self) -> watch::Receiver<Vec<Contato>> {
        self.interno.outros.assinar()
    }

    pub fn outros(&self) -> Vec<Contato> {
        self.interno.outros.atual()
    }

    /// O próprio usuário, como está nos contatos ("Usuário desde" no Perfil). `None` sem sessão
    /// ou antes de a lista chegar.
    pub fn eu(&self) -> Option<Contato> {
        let eu = self.interno.usuario.atual()?;
        self.interno.todos.atual().into_iter().find(|c| c.id == eu)
    }

    /// Lê a cópia local e separa o próprio usuário de novo. A sincronização chama ao começar e a
    /// cada troca de sessão (a lista aparece antes da rede).
    pub async fn carregar(&self) {
        if let Some(lista) = no_banco(&self.interno.banco, "contatos", |banco| banco.contatos()).await {
            self.interno
                .publicar(lista.into_iter().map(entidade_para_contato).collect());
        }
    }

    /// Relê a lista inteira e troca a cópia local (quem não veio saiu). `false` se falhou, ou se a
    /// conta saiu enquanto a lista vinha (ela não volta ao disco: a geração do banco, anotada antes
    /// do pedido).
    pub async fn atualizar(&self) -> bool {
        let geracao = self.interno.banco.geracao();
        let lista = match self.interno.api.contatos().await {
            Ok(lista) => lista,
            Err(erro) => {
                tracing::info!("os contatos não atualizaram: {}", erro.para_registro());
                return false;
            }
        };
        let entidades: Vec<_> = lista.into_iter().map(contato_para_entidade).collect();
        let gravou = no_banco_da_conta(&self.interno.banco, geracao, "contatos", move |banco| {
            banco.substituir_contatos(&entidades)
        })
        .await;
        matches!(gravou, Gravacao::Feita(()))
    }
}

impl Interno {
    /// Relê o banco depois de uma escrita (na thread de quem escreveu, fora da trava dele).
    fn reler(&self) {
        match self.banco.contatos() {
            Ok(lista) => self.publicar(lista.into_iter().map(entidade_para_contato).collect()),
            Err(erro) => tracing::warn!(%erro, "os contatos não foram relidos"),
        }
    }

    fn publicar(&self, todos: Vec<Contato>) {
        let eu = self.usuario.atual();
        let outros: Vec<Contato> = todos.iter().filter(|c| Some(c.id) != eu).cloned().collect();
        self.todos.definir(todos);
        self.outros.definir(outros);
    }
}
