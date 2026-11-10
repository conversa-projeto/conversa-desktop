//! O aviso global de sessão expirada (TODO 1.9, FC-109; ≈ K `EventosSessao`): o primeiro 401 de
//! uma rota autenticada, com um token, encerra a sessão para o app inteiro.
//!
//! A ordem importa (doc 08 §2.2, item 3): o WebSocket fecha **antes de tudo**, porque é o único
//! jeito de liberar o push dos outros aparelhos e de parar de usar o token vencido. Por isso há
//! duas partes:
//! - [`AvisoDeSessao::antes_de_tudo`]: ações curtas, chamadas na hora, na ordem em que foram
//!   registradas, antes de o erro voltar a quem fez a requisição (o `RealtimeClient` da 1.14 manda
//!   fechar o socket aqui);
//! - [`AvisoDeSessao::assinar`]: o aviso para o resto do app (a tela vai para o login), depois.
//!
//! Um aviso por token: vários 401 do mesmo token (requisições em paralelo) avisam uma vez só; o
//! token novo de um login avisa de novo quando vencer.

use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tokio::sync::broadcast;

use crate::token::Token;

/// A sessão acabou: o servidor recusou o token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessaoExpirada {
    /// O `{error}` do servidor ("Token inválido ou expirado"), quando veio.
    pub detalhe: Option<String>,
}

type Acao = Box<dyn Fn() + Send + Sync>;

/// O aviso de sessão expirada, um por processo (clonar divide o mesmo).
#[derive(Clone)]
pub struct AvisoDeSessao {
    interno: Arc<Interno>,
}

struct Interno {
    antes: Mutex<Vec<Acao>>,
    /// O último token que venceu (fica na memória, como na sessão; nunca no registro).
    ultimo: Mutex<Option<Token>>,
    canal: broadcast::Sender<SessaoExpirada>,
}

impl Default for AvisoDeSessao {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Debug for AvisoDeSessao {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AvisoDeSessao").finish_non_exhaustive()
    }
}

impl AvisoDeSessao {
    pub fn new() -> Self {
        let (canal, _) = broadcast::channel(8);
        Self {
            interno: Arc::new(Interno {
                antes: Mutex::new(Vec::new()),
                ultimo: Mutex::new(None),
                canal,
            }),
        }
    }

    /// Uma ação que roda na hora do aviso, antes de o erro voltar a quem chamou. Precisa ser
    /// curta e não pode esperar (manda um comando por canal, por exemplo), nem registrar outra
    /// ação.
    pub fn antes_de_tudo(&self, acao: impl Fn() + Send + Sync + 'static) {
        trava(&self.interno.antes).push(Box::new(acao));
    }

    /// Os avisos para o resto do app.
    pub fn assinar(&self) -> broadcast::Receiver<SessaoExpirada> {
        self.interno.canal.subscribe()
    }

    /// O servidor recusou `token`: avisa uma vez por token. Chamado pelo cliente HTTP no 401 de
    /// uma rota autenticada (e, na 1.14, pelo `RealtimeClient` no tipo 0).
    pub fn avisar(&self, token: &Token, detalhe: Option<String>) {
        {
            let mut ultimo = trava(&self.interno.ultimo);
            if ultimo.as_ref() == Some(token) {
                return;
            }
            *ultimo = Some(token.clone());
        }
        tracing::info!("sessão expirada: o servidor recusou o token");
        for acao in trava(&self.interno.antes).iter() {
            acao();
        }
        // Sem assinante, ninguém precisa saber: não é erro.
        let _ = self.interno.canal.send(SessaoExpirada { detalhe });
    }
}

fn trava<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn as_acoes_rodam_antes_do_aviso_e_uma_vez_por_token() {
        let aviso = AvisoDeSessao::new();
        let ordem = Arc::new(Mutex::new(Vec::new()));
        let mut receptor = aviso.assinar();
        for nome in ["socket", "segunda"] {
            let ordem = Arc::clone(&ordem);
            aviso.antes_de_tudo(move || trava(&ordem).push(nome));
        }

        aviso.avisar(&Token::new("a"), Some("Token inválido ou expirado".into()));
        aviso.avisar(&Token::new("a"), None);

        assert_eq!(*trava(&ordem), ["socket", "segunda"]);
        assert_eq!(
            receptor.try_recv().ok(),
            Some(SessaoExpirada {
                detalhe: Some("Token inválido ou expirado".into())
            })
        );
        assert!(receptor.try_recv().is_err(), "o mesmo token avisa uma vez só");

        aviso.avisar(&Token::new("b"), None);
        assert_eq!(trava(&ordem).len(), 4, "o token novo avisa de novo");
        assert_eq!(receptor.try_recv().ok(), Some(SessaoExpirada { detalhe: None }));
    }
}
