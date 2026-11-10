use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};

use conversa_modelo::dispositivo::DescricaoDoAparelho;
use conversa_modelo::sistema::EventoDoSistema;
use conversa_rede::http::{ClienteHttp, ConfigHttp};
use conversa_rede::tempo_real::{AbrirSocket, ConfigTempoReal};
use conversa_rede::tls::Tls;
use conversa_rede::{AvisoDeSessao, ConversaApi, RealtimeClient, Token};
use conversa_registro::Registro;
use conversa_sessao::{PreferenciasStore, SessaoStore};
use tokio::runtime::Handle;
use tokio::sync::broadcast;
use tokio::task::JoinHandle;

use crate::autenticacao::AutenticacaoRepositorio;
use crate::servidor::ServidorRepositorio;
use crate::sessao::SessaoRepositorio;
use crate::sistema::reagir_ao_sistema;
use crate::{Estado, ciclo};

/// O que o `main` entrega ao núcleo. Cresce a cada etapa (o servidor e as preferências na 1.13;
/// o tempo real na 1.14; a sessão com o login na 2.2; o banco na Etapa 2).
#[derive(Clone, Default)]
pub struct ConfigDoNucleo {
    /// O registro do app, se ligou (o `Sigilo` dele recebe o token da sessão; a tela "Registro do
    /// app" lê os arquivos dele, Etapa 8).
    pub registro: Option<Registro>,
    /// As preferências do app (o endereço do servidor, 1.13). `None`: só na memória (os testes, ou
    /// a pasta que não abriu: o assistente aparece a cada abertura).
    pub preferencias: Option<Arc<PreferenciasStore>>,
    /// Onde a sessão fica guardada (o token com a DPAPI, 2.2). `None`: só na memória (os testes, ou
    /// o cofre que não abriu: a pessoa entra de novo a cada abertura).
    pub sessao: Option<Arc<SessaoStore>>,
    /// Os prazos e as repetições do cliente HTTP (o padrão é o do Kotlin).
    pub http: ConfigHttp,
    /// Os tempos do tempo real (o *ping* de 20 s, o *backoff*).
    pub tempo_real: ConfigTempoReal,
    /// Quem abre o socket. `None`: o TLS do sistema, só `wss://` (o app); os testes passam o
    /// socket falso do `conversa-testes`.
    pub abrir_socket: Option<Arc<dyn AbrirSocket>>,
    /// O computador no `PATCH /dispositivo` de cada início de sessão (2.3; o app passa o do
    /// `conversa-sistema`). `None`: o ciclo da sessão não manda o aparelho (os testes que não são
    /// dele).
    pub aparelho: Option<DescricaoDoAparelho>,
}

impl ConfigDoNucleo {
    /// A do app: o `registro`, as preferências do usuário (`%APPDATA%\Conversa\preferencias.json`)
    /// e o cofre da sessão (`%LOCALAPPDATA%\Conversa\sessao.dat`, com a DPAPI). O que não abrir
    /// fica só na memória, e o motivo vai ao registro: sem as preferências, o assistente do
    /// servidor aparece a cada abertura; sem o cofre, a pessoa entra de novo a cada abertura.
    pub fn do_sistema(registro: Option<Registro>) -> Self {
        let preferencias = match PreferenciasStore::abrir_padrao() {
            Ok(preferencias) => Some(Arc::new(preferencias)),
            Err(erro) => {
                tracing::error!(%erro, "as preferências não abriram: o app segue sem gravá-las");
                None
            }
        };
        let sessao = match SessaoStore::do_sistema() {
            Ok(store) => Some(Arc::new(store)),
            Err(erro) => {
                tracing::error!(%erro, "o cofre da sessão não abriu: a pessoa entra de novo a cada abertura");
                None
            }
        };
        Self {
            registro,
            preferencias,
            sessao,
            ..Self::default()
        }
    }
}

/// O núcleo não montou.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroDoNucleo {
    /// O TLS do sistema (as raízes, o `ring`) não abriu: sem ele não há rede nenhuma.
    Tls(String),
    /// O cliente HTTP não montou.
    Http(String),
}

impl fmt::Display for ErroDoNucleo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Tls(texto) => write!(f, "o TLS do sistema não abriu: {texto}"),
            Self::Http(texto) => write!(f, "o cliente HTTP não montou: {texto}"),
        }
    }
}

impl std::error::Error for ErroDoNucleo {}

/// O núcleo do app (doc 07 §3.8): o runtime do `tokio` e o que roda nele (repositórios, o socket,
/// as chamadas, cada um ligado na etapa dele). Um só, montado no `main` antes do Iron; as telas o
/// recebem pelo `Ui` e cada ViewModel guarda um clone (os clones são o mesmo núcleo).
#[derive(Clone)]
pub struct Nucleo {
    interno: Arc<Interno>,
}

struct Interno {
    rt: Handle,
    config: ConfigDoNucleo,
    servidor: ServidorRepositorio,
    /// O token da sessão, que o cliente HTTP lê a cada requisição. Quem põe é a
    /// [`SessaoRepositorio`].
    token: Arc<Estado<Option<Token>>>,
    aviso_de_sessao: AvisoDeSessao,
    sessao: SessaoRepositorio,
    autenticacao: AutenticacaoRepositorio,
    http: ClienteHttp,
    api: ConversaApi,
    tempo_real: RealtimeClient,
    /// A tarefa que reage aos eventos do sistema (1.18), se alguém os ligou.
    sistema: Mutex<Option<JoinHandle<()>>>,
    /// O ciclo da sessão (2.3), se o `main` deu o aparelho.
    ciclo: Option<JoinHandle<()>>,
}

impl Drop for Interno {
    fn drop(&mut self) {
        if let Some(tarefa) = self.sistema.get_mut().unwrap_or_else(PoisonError::into_inner).take() {
            tarefa.abort();
        }
        if let Some(tarefa) = self.ciclo.take() {
            tarefa.abort();
        }
    }
}

impl Nucleo {
    /// Monta o núcleo sobre o runtime `rt` (o `tokio` *multi-thread* do `main`, doc 07 D7): o
    /// servidor salvo, o TLS do sistema, **um** cliente HTTP, que lê o servidor e o token a cada
    /// requisição, e **um** socket do tempo real, que reconecta quando o servidor muda e fecha
    /// antes de tudo quando a sessão expira (ainda desligado: quem liga é o ciclo da sessão, 2.7). A
    /// sessão guardada volta aqui, com o token dela nas requisições (2.2), e, com o
    /// [`ConfigDoNucleo::aparelho`], o ciclo da sessão manda o computador a cada sessão nova (2.3).
    pub fn montar(rt: Handle, config: ConfigDoNucleo) -> Result<Nucleo, ErroDoNucleo> {
        let servidor = ServidorRepositorio::carregar(config.preferencias.clone());
        let tls = Tls::do_sistema().map_err(|erro| ErroDoNucleo::Tls(erro.to_string()))?;
        let token: Arc<Estado<Option<Token>>> = Arc::new(Estado::new(None));
        let aviso_de_sessao = AvisoDeSessao::new();
        let http = ClienteHttp::novo(
            &tls,
            config.http.clone(),
            servidor.endereco_da_api(),
            {
                let token = Arc::clone(&token);
                move || token.atual()
            },
            aviso_de_sessao.clone(),
        )
        .map_err(|erro| ErroDoNucleo::Http(erro.to_string()))?;
        let api = ConversaApi::new(http.clone());
        let sessao = SessaoRepositorio::carregar(
            config.sessao.clone(),
            Arc::clone(&token),
            config.registro.as_ref().map(|r| r.sigilo().clone()),
        );
        let autenticacao = AutenticacaoRepositorio::new(api.clone(), sessao.clone(), config.preferencias.clone());
        let abrir_socket = config
            .abrir_socket
            .clone()
            .unwrap_or_else(|| Arc::new(tls) as Arc<dyn AbrirSocket>);
        let tempo_real = RealtimeClient::novo(
            rt.clone(),
            abrir_socket,
            servidor.assinar(),
            aviso_de_sessao.clone(),
            config.tempo_real.clone(),
        );
        let ciclo = config
            .aparelho
            .clone()
            .map(|aparelho| ciclo::iniciar(&rt, sessao.assinar(), autenticacao.clone(), aparelho));
        // A ordem do começo fica no registro (e o teste `instancia_unica` do app confere que a
        // segunda instância sai antes daqui).
        tracing::info!(
            com_servidor = servidor.atual().is_some(),
            com_sessao = sessao.atual().is_some(),
            "núcleo montado"
        );
        Ok(Nucleo {
            interno: Arc::new(Interno {
                rt,
                config,
                servidor,
                token,
                aviso_de_sessao,
                sessao,
                autenticacao,
                http,
                api,
                tempo_real,
                sistema: Mutex::new(None),
                ciclo,
            }),
        })
    }

    /// O runtime do núcleo: rede, disco e tudo o que espera rodam aqui, nunca na thread da tela.
    pub fn rt(&self) -> &Handle {
        &self.interno.rt
    }

    pub fn registro(&self) -> Option<&Registro> {
        self.interno.config.registro.as_ref()
    }

    /// O servidor configurado: o de agora, a troca e o salvar (1.13).
    pub fn servidor(&self) -> &ServidorRepositorio {
        &self.interno.servidor
    }

    /// O cliente HTTP do app (o "Testar conexão", os anexos, o WHIP/WHEP).
    pub fn http(&self) -> &ClienteHttp {
        &self.interno.http
    }

    /// As rotas da API.
    pub fn api(&self) -> &ConversaApi {
        &self.interno.api
    }

    /// O tempo real: o socket único do app (1.14).
    pub fn tempo_real(&self) -> &RealtimeClient {
        &self.interno.tempo_real
    }

    /// O aviso de sessão expirada (o 401 de uma requisição que levou o token, o tipo 0 do socket).
    pub fn aviso_de_sessao(&self) -> &AvisoDeSessao {
        &self.interno.aviso_de_sessao
    }

    /// A sessão de quem entrou (2.2): a de agora, a troca e o salvar.
    pub fn sessao(&self) -> &SessaoRepositorio {
        &self.interno.sessao
    }

    /// O login (2.2).
    pub fn autenticacao(&self) -> &AutenticacaoRepositorio {
        &self.interno.autenticacao
    }

    /// Reage aos eventos do sistema (1.18, `crate::sistema`): o socket reabre na hora ao retomar, ao
    /// desbloquear e quando a rede volta, e cada evento vai ao registro. Chamar de novo troca a
    /// fonte. O desbloqueio com o socket aberto ressincroniza quando o `SyncManager` entrar no
    /// núcleo (Etapa 2); até lá, quem o tem usa o [`reagir_ao_sistema`].
    pub fn ouvir_o_sistema(&self, eventos: broadcast::Receiver<EventoDoSistema>) {
        let tarefa = reagir_ao_sistema(&self.interno.rt, eventos, self.interno.tempo_real.clone(), None);
        let antiga = self
            .interno
            .sistema
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .replace(tarefa);
        if let Some(antiga) = antiga {
            antiga.abort();
        }
    }

    /// Troca o token que vai nas requisições, sem mexer na sessão (os testes do núcleo; o app usa a
    /// [`SessaoRepositorio`]).
    pub fn definir_token(&self, token: Option<Token>) {
        self.interno.token.definir(token);
    }
}

impl fmt::Debug for Nucleo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Nucleo")
            .field("registro", &self.registro().is_some())
            .field("servidor", &self.servidor().atual())
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn os_clones_sao_o_mesmo_nucleo_e_rodam_no_runtime_dado() {
        let rt = tokio::runtime::Builder::new_current_thread().build().expect("runtime");
        let nucleo = Nucleo::montar(rt.handle().clone(), ConfigDoNucleo::default()).expect("núcleo");
        let clone = nucleo.clone();
        assert!(Arc::ptr_eq(&nucleo.interno, &clone.interno));
        assert!(clone.registro().is_none());
        assert!(clone.servidor().atual().is_none());
        let tarefa = clone.rt().spawn(async { 2 + 2 });
        assert_eq!(rt.block_on(tarefa).expect("a tarefa termina"), 4);
    }
}
