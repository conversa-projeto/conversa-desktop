//! A Privacidade na aba Conta › Privacidade das Configurações (TODO 8.16, FC-810, CFG-09; ≈ K
//! `feature/config` `PrivacidadeTela.kt`, o `PrivacidadeViewModel`; W
//! `components/ConfiguracaoPrivacidade.vue`): "Aparecer offline", "Mostrar o visto por último" e
//! "Mostrar quando estou na conversa", no quadro "Status" da 2.22. Quem mostra é o [`ligacao`]; as
//! regras puras ficam no `conversa_modelo::privacidade`, e a rede no `PerfilRepositorio`.
//!
//! - **Lida do servidor** (`GET /usuario/privacidade`) a cada vez que a aba aparece, como o
//!   `onMounted` do web: as chaves valem para todos os aparelhos da conta.
//! - **Muda na hora** (o `PATCH /usuario` só com a chave tocada): a chave fica com o valor novo e
//!   todas travam até a resposta; se o servidor recusar, a chave volta e o erro aparece, como o
//!   web e o Kotlin.
//! - **Aparecendo offline**, as outras duas ficam travadas (não valem); sem a permissão
//!   `privacidade`, as três travam, com o aviso do web.

pub mod ligacao;

use std::sync::Arc;

use conversa_dados::{Estado, Nucleo, PerfilRepositorio};
use conversa_modelo::privacidade::{OpcaoPrivacidade, Privacidade};
use tokio::sync::watch;

use super::perfil::texto_do_perfil;
use crate::telas::login::nome_do_servidor;

/// O que a aba mostra (≈ K `PrivacidadeUiState`).
#[derive(Debug, Clone, PartialEq)]
pub struct EstadoDaPrivacidade {
    /// "Carregando..." até o servidor responder.
    pub carregando: bool,
    pub privacidade: Privacidade,
    /// Uma mudança indo ao servidor: as três chaves travam.
    pub salvando: bool,
    /// O erro do servidor (ou da rede), como veio.
    pub erro: Option<String>,
}

impl Default for EstadoDaPrivacidade {
    fn default() -> Self {
        Self {
            carregando: true,
            privacidade: Privacidade::default(),
            salvando: false,
            erro: None,
        }
    }
}

/// O ViewModel da Privacidade: um por vez que a aba aparece (cai quando ela sai).
#[derive(Clone)]
pub struct PrivacidadeViewModel {
    nucleo: Nucleo,
    perfil: PerfilRepositorio,
    estado: Arc<Estado<EstadoDaPrivacidade>>,
}

impl PrivacidadeViewModel {
    /// A Privacidade da sessão de agora, já pedida ao servidor.
    pub fn new(nucleo: Nucleo) -> Self {
        let perfil = PerfilRepositorio::new(nucleo.api().clone(), nucleo.sessao().clone(), nucleo.anexos().clone());
        let vm = Self {
            nucleo,
            perfil,
            estado: Arc::new(Estado::new(EstadoDaPrivacidade::default())),
        };
        vm.carregar();
        vm
    }

    pub fn estado(&self) -> watch::Receiver<EstadoDaPrivacidade> {
        self.estado.assinar()
    }

    fn carregar(&self) {
        let (perfil, estado) = (self.perfil.clone(), Arc::clone(&self.estado));
        let (servidor, padrao) = (
            nome_do_servidor(&self.nucleo),
            aylis::tr("Erro ao carregar a privacidade"),
        );
        self.nucleo.rt().spawn(async move {
            let lida = perfil.privacidade().await;
            estado.alterar(move |e| {
                e.carregando = false;
                match lida {
                    Ok(privacidade) => e.privacidade = privacidade,
                    Err(erro) => e.erro = Some(texto_do_perfil(&erro, &padrao, &servidor)),
                }
            });
        });
    }

    /// A pessoa tocou a `opcao`: o valor novo vale na hora e vai ao servidor; recusado, volta.
    /// Carregando, com outra indo ou com o mesmo valor, nada.
    pub fn alterar(&self, opcao: OpcaoPrivacidade, valor: bool) {
        let mut anterior = None;
        self.estado.alterar(|e| {
            if e.carregando || e.salvando || e.privacidade.valor(opcao) == valor {
                return;
            }
            anterior = Some(e.privacidade);
            e.privacidade = e.privacidade.com(opcao, valor);
            e.salvando = true;
            e.erro = None;
        });
        let Some(anterior) = anterior else {
            return;
        };
        let (perfil, estado) = (self.perfil.clone(), Arc::clone(&self.estado));
        let (servidor, padrao) = (
            nome_do_servidor(&self.nucleo),
            aylis::tr("Erro ao salvar a privacidade"),
        );
        self.nucleo.rt().spawn(async move {
            let resultado = perfil.alterar_privacidade(opcao, valor).await;
            estado.alterar(move |e| {
                e.salvando = false;
                if let Err(erro) = resultado {
                    e.privacidade = anterior;
                    e.erro = Some(texto_do_perfil(&erro, &padrao, &servidor));
                }
            });
        });
    }
}
