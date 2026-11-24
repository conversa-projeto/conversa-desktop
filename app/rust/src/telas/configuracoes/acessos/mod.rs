//! Pessoas › Usuários das Configurações (TODO 8.11 e 8.12, FC-808, FC-813, CFG-08, AUT-09; ≈ K
//! `feature/config` `AcessosTela.kt`, `AcessosViewModel`; W `components/ConfiguracaoAcessos.vue`):
//! a lista de pessoas e bots, que se abre na pessoa com as permissões dela, as de administração e
//! as de uso nos grupos do web. Quem mostra é o [`ligacao`]; as regras puras ficam no
//! `conversa_modelo::acessos`, e a rede no `AdministracaoRepositorio`.
//!
//! - **Lida do servidor** (`GET /permissoes`) a cada vez que a aba aparece.
//! - **Cada caixa vai na hora**: `PUT` (marcar) ou `DELETE` (desmarcar) `/permissao/usuario`; a
//!   caixa trava até a resposta e, recusada, volta, com o erro do servidor. Deu certo, as minhas
//!   permissões são lidas de novo (as abas das Configurações acompanham).
//! - **As próprias marcadas ficam travadas** (o servidor recusa retirar).

pub mod ligacao;

use std::sync::Arc;

use conversa_dados::{AdministracaoRepositorio, Estado, Nucleo};
use conversa_modelo::acessos::{AcessosDoSistema, propria_marcada};
use tokio::sync::watch;

use super::sistema::texto_do_erro;
use crate::telas::login::nome_do_servidor;

/// O que a aba mostra.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct EstadoDosAcessos {
    /// "Carregando..." até o servidor responder.
    pub carregando: bool,
    /// O `GET /permissoes` (`None`: não veio).
    pub acessos: Option<AcessosDoSistema>,
    /// A caixa indo ao servidor (a pessoa e o código): ela trava até a resposta.
    pub alterando: Option<(i64, String)>,
    /// O erro da leitura ou da mudança, como veio.
    pub erro: Option<String>,
}

impl EstadoDosAcessos {
    /// A caixa do `codigo` da pessoa `usuario_id` não deixa mudar: indo ao servidor, ou a própria
    /// marcada de quem está na sessão (`eu`).
    pub fn travada(&self, usuario_id: i64, codigo: &str, eu: Option<i64>) -> bool {
        let indo = self
            .alterando
            .as_ref()
            .is_some_and(|(id, c)| *id == usuario_id && c == codigo);
        let propria = self
            .acessos
            .as_ref()
            .and_then(|a| a.pessoas.iter().find(|p| p.id == usuario_id))
            .is_some_and(|p| propria_marcada(p, eu, codigo));
        indo || propria
    }
}

/// O ViewModel de Pessoas › Usuários: um por vez que a aba aparece (cai com o form).
#[derive(Clone)]
pub struct AcessosViewModel {
    nucleo: Nucleo,
    repositorio: AdministracaoRepositorio,
    estado: Arc<Estado<EstadoDosAcessos>>,
    eu: Option<i64>,
}

impl AcessosViewModel {
    /// A lista da sessão de agora, já pedida ao servidor.
    pub fn new(nucleo: Nucleo) -> Self {
        let repositorio = AdministracaoRepositorio::new(
            nucleo.api().clone(),
            nucleo.permissoes().clone(),
            nucleo.recursos().clone(),
        );
        let eu = nucleo.sessao().atual().map(|s| s.usuario_id);
        let vm = Self {
            nucleo,
            repositorio,
            estado: Arc::new(Estado::new(EstadoDosAcessos {
                carregando: true,
                ..EstadoDosAcessos::default()
            })),
            eu,
        };
        vm.carregar();
        vm
    }

    pub fn estado(&self) -> watch::Receiver<EstadoDosAcessos> {
        self.estado.assinar()
    }

    /// Quem está na sessão (o "(você)" e as próprias travadas).
    pub fn eu(&self) -> Option<i64> {
        self.eu
    }

    fn carregar(&self) {
        let (repositorio, estado) = (self.repositorio.clone(), Arc::clone(&self.estado));
        let (servidor, padrao) = (
            nome_do_servidor(&self.nucleo),
            aylis::tr("Erro ao carregar as permissões"),
        );
        self.nucleo.rt().spawn(async move {
            let lidos = repositorio.acessos().await;
            estado.alterar(move |e| {
                e.carregando = false;
                match lidos {
                    Ok(acessos) => e.acessos = Some(acessos),
                    Err(erro) => e.erro = Some(texto_do_erro(&erro, &padrao, &servidor)),
                }
            });
        });
    }

    /// A pessoa tocou a caixa do `codigo` da pessoa `usuario_id`: marca se estava desmarcada, e
    /// desmarca se estava marcada. Carregando, com outra indo, ou travada, nada.
    pub fn alternar(&self, usuario_id: i64, codigo: &str) {
        let eu = self.eu;
        let mut marcar = None;
        self.estado.alterar(|e| {
            if e.carregando || e.alterando.is_some() || e.travada(usuario_id, codigo, eu) {
                return;
            }
            let Some(pessoa) = e
                .acessos
                .as_ref()
                .and_then(|a| a.pessoas.iter().find(|p| p.id == usuario_id))
            else {
                return;
            };
            marcar = Some(!pessoa.permissoes.contains(codigo));
            e.alterando = Some((usuario_id, codigo.to_owned()));
            e.erro = None;
        });
        let Some(marcar) = marcar else {
            return;
        };
        let (repositorio, estado) = (self.repositorio.clone(), Arc::clone(&self.estado));
        let (servidor, padrao) = (nome_do_servidor(&self.nucleo), aylis::tr("Erro ao alterar a permissão"));
        let codigo = codigo.to_owned();
        self.nucleo.rt().spawn(async move {
            let resultado = repositorio.alterar_permissao(usuario_id, &codigo, marcar).await;
            estado.alterar(move |e| {
                e.alterando = None;
                match resultado {
                    Ok(()) => {
                        if let Some(acessos) = e.acessos.as_mut() {
                            acessos.aplicar(usuario_id, &codigo, marcar);
                        }
                    }
                    Err(erro) => e.erro = Some(texto_do_erro(&erro, &padrao, &servidor)),
                }
            });
        });
    }
}
