//! O Sistema na aba Administração › Sistema das Configurações (TODO 8.11, FC-808, CFG-07; ≈ K
//! `feature/config` `SistemaTela.kt`; W `components/ConfiguracaoSistema.vue`, a parte "geral"):
//! os parâmetros que valem para todos (cadastro, Firebase, chamadas, transcrição e o bucket, só
//! leitura). Quem mostra é o [`ligacao`]; as regras puras ficam no `conversa_modelo::parametros`,
//! e a rede no `AdministracaoRepositorio`.
//!
//! - **Lido do servidor** (`GET /parametros`) a cada vez que a aba aparece, como o `onMounted` do
//!   web; sem resposta, o erro no lugar dos campos.
//! - **"Salvar" só com mudança**: vai o `PATCH /parametros` só com o que mudou; o que o servidor
//!   devolve volta aos campos, e os segredos digitados saem da tela ("Configurações salvas.").
//! - **A chave do Firebase nunca volta**: só "(configurada)"/"(não configurada)"; em branco mantém
//!   a salva. Nada dela vai ao registro.

pub mod ligacao;

use std::sync::Arc;

use conversa_dados::{AdministracaoRepositorio, Estado, Nucleo};
use conversa_modelo::parametros::{AlteracaoDosParametros, ParametrosDoSistema};
use conversa_rede::ErroApi;
use tokio::sync::watch;

use crate::mensagens;
use crate::telas::login::nome_do_servidor;

/// O texto de um erro da administração: o do servidor, quando é para a pessoa; senão, o `padrao`
/// (o servidor que falhou) ou o de rede.
pub(crate) fn texto_do_erro(erro: &ErroApi, padrao: &str, servidor: &str) -> String {
    if let Some(texto) = erro.texto_do_servidor() {
        return texto.to_owned();
    }
    match erro {
        ErroApi::Servidor { .. } => padrao.to_owned(),
        _ => mensagens::erro_api(erro, servidor),
    }
}

/// O que a aba mostra.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct EstadoDoSistema {
    /// "Carregando..." até o servidor responder.
    pub carregando: bool,
    /// O que o servidor tem (`None`: não veio).
    pub parametros: Option<ParametrosDoSistema>,
    /// Quantas vezes os parâmetros chegaram (a leitura e cada "Salvar" aceito): a tela repõe os
    /// campos quando muda.
    pub geracao: u64,
    /// O "Salvar" indo ao servidor.
    pub salvando: bool,
    /// "Configurações salvas." (até a próxima mudança).
    pub salvo: bool,
    /// O erro da leitura ou do salvar, como veio.
    pub erro: Option<String>,
}

/// O ViewModel do Sistema: um por vez que a aba aparece (cai com o form).
#[derive(Clone)]
pub struct SistemaViewModel {
    nucleo: Nucleo,
    repositorio: AdministracaoRepositorio,
    estado: Arc<Estado<EstadoDoSistema>>,
}

impl SistemaViewModel {
    /// O Sistema da sessão de agora, já pedido ao servidor.
    pub fn new(nucleo: Nucleo) -> Self {
        let repositorio = AdministracaoRepositorio::new(
            nucleo.api().clone(),
            nucleo.permissoes().clone(),
            nucleo.recursos().clone(),
        );
        let vm = Self {
            nucleo,
            repositorio,
            estado: Arc::new(Estado::new(EstadoDoSistema {
                carregando: true,
                ..EstadoDoSistema::default()
            })),
        };
        vm.carregar();
        vm
    }

    pub fn estado(&self) -> watch::Receiver<EstadoDoSistema> {
        self.estado.assinar()
    }

    fn carregar(&self) {
        let (repositorio, estado) = (self.repositorio.clone(), Arc::clone(&self.estado));
        let (servidor, padrao) = (
            nome_do_servidor(&self.nucleo),
            aylis::tr("Erro ao carregar as configurações"),
        );
        self.nucleo.rt().spawn(async move {
            let lidos = repositorio.parametros().await;
            estado.alterar(move |e| {
                e.carregando = false;
                match lidos {
                    Ok(parametros) => {
                        e.parametros = Some(parametros);
                        e.geracao = e.geracao.wrapping_add(1);
                    }
                    Err(erro) => e.erro = Some(texto_do_erro(&erro, &padrao, &servidor)),
                }
            });
        });
    }

    /// "Salvar": a `alteracao` vai ao servidor (vazia, com outro indo ou sem os parâmetros, nada).
    pub fn salvar(&self, alteracao: AlteracaoDosParametros) {
        if alteracao.vazia() {
            return;
        }
        let mut vai = false;
        self.estado.alterar(|e| {
            if e.salvando || e.parametros.is_none() {
                return;
            }
            vai = true;
            e.salvando = true;
            e.salvo = false;
            e.erro = None;
        });
        if !vai {
            return;
        }
        let (repositorio, estado) = (self.repositorio.clone(), Arc::clone(&self.estado));
        let (servidor, padrao) = (
            nome_do_servidor(&self.nucleo),
            aylis::tr("Erro ao salvar as configurações"),
        );
        self.nucleo.rt().spawn(async move {
            let resultado = repositorio.alterar_parametros(alteracao).await;
            estado.alterar(move |e| {
                e.salvando = false;
                match resultado {
                    Ok(parametros) => {
                        e.parametros = Some(parametros);
                        e.geracao = e.geracao.wrapping_add(1);
                        e.salvo = true;
                    }
                    Err(erro) => e.erro = Some(texto_do_erro(&erro, &padrao, &servidor)),
                }
            });
        });
    }

    /// A pessoa mexeu num campo: o "Configurações salvas." sai (o erro fica até o próximo salvar).
    pub fn mexeu(&self) {
        self.estado.alterar(|e| e.salvo = false);
    }
}
