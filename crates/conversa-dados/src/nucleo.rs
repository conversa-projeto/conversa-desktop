use std::fmt;
use std::sync::Arc;

use conversa_rede::http::{ClienteHttp, ConfigHttp};
use conversa_rede::tls::Tls;
use conversa_rede::{AvisoDeSessao, ConversaApi, Token};
use conversa_registro::Registro;
use conversa_sessao::PreferenciasStore;
use tokio::runtime::Handle;

use crate::Estado;
use crate::servidor::ServidorRepositorio;

/// O que o `main` entrega ao núcleo. Cresce a cada etapa (o servidor e as preferências na 1.13;
/// o banco e a sessão com o login, na Etapa 2).
#[derive(Clone, Default)]
pub struct ConfigDoNucleo {
    /// O registro do app, se ligou (o `Sigilo` dele recebe o token da sessão; a tela "Registro do
    /// app" lê os arquivos dele, Etapa 8).
    pub registro: Option<Registro>,
    /// As preferências do app (o endereço do servidor, 1.13). `None`: só na memória (os testes, ou
    /// a pasta que não abriu: o assistente aparece a cada abertura).
    pub preferencias: Option<Arc<PreferenciasStore>>,
    /// Os prazos e as repetições do cliente HTTP (o padrão é o do Kotlin).
    pub http: ConfigHttp,
}

impl ConfigDoNucleo {
    /// A do app: o `registro` e as preferências do usuário
    /// (`%APPDATA%\Conversa\preferencias.json`). Se as preferências não abrirem, o app segue só
    /// com a memória (o assistente do servidor aparece a cada abertura) e o motivo vai ao
    /// registro.
    pub fn do_sistema(registro: Option<Registro>) -> Self {
        let preferencias = match PreferenciasStore::abrir_padrao() {
            Ok(preferencias) => Some(Arc::new(preferencias)),
            Err(erro) => {
                tracing::error!(%erro, "as preferências não abriram: o app segue sem gravá-las");
                None
            }
        };
        Self {
            registro,
            preferencias,
            http: ConfigHttp::default(),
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
    /// O token da sessão, que o cliente HTTP lê a cada requisição. Quem põe é o login (Etapa 2).
    token: Arc<Estado<Option<Token>>>,
    sessao: AvisoDeSessao,
    http: ClienteHttp,
    api: ConversaApi,
}

impl Nucleo {
    /// Monta o núcleo sobre o runtime `rt` (o `tokio` *multi-thread* do `main`, doc 07 D7): o
    /// servidor salvo, o TLS do sistema e **um** cliente HTTP, que lê o servidor e o token a cada
    /// requisição.
    pub fn montar(rt: Handle, config: ConfigDoNucleo) -> Result<Nucleo, ErroDoNucleo> {
        let servidor = ServidorRepositorio::carregar(config.preferencias.clone());
        let tls = Tls::do_sistema().map_err(|erro| ErroDoNucleo::Tls(erro.to_string()))?;
        let token: Arc<Estado<Option<Token>>> = Arc::new(Estado::new(None));
        let sessao = AvisoDeSessao::new();
        let http = ClienteHttp::novo(
            &tls,
            config.http.clone(),
            servidor.endereco_da_api(),
            {
                let token = Arc::clone(&token);
                move || token.atual()
            },
            sessao.clone(),
        )
        .map_err(|erro| ErroDoNucleo::Http(erro.to_string()))?;
        let api = ConversaApi::new(http.clone());
        Ok(Nucleo {
            interno: Arc::new(Interno {
                rt,
                config,
                servidor,
                token,
                sessao,
                http,
                api,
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

    /// O aviso de sessão expirada (o 401 de uma requisição que levou o token).
    pub fn sessao(&self) -> &AvisoDeSessao {
        &self.interno.sessao
    }

    /// Troca o token que vai nas requisições (o login e o "Sair da conta", Etapa 2).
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
