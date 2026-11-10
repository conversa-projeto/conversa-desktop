//! O ViewModel do assistente do servidor (`frmServidor`, TODO 1.13, FC-105, DSK-01; ≈ K
//! `ServidorViewModel.kt`): a pessoa digita o endereço, testa e salva. **Salvar sempre testa
//! antes**: só grava o endereço que respondeu como um servidor Conversa.
//!
//! Diferenças do Kotlin: sem o "Confiar neste certificado" (no desktop, o certificado é sempre
//! validado pelo sistema: no desenvolvimento, pela CA do mkcert) e sem tentar o `http` quando o
//! `https` falha (o app só conecta com TLS: [`ResultadoDoTeste::SemTls`]).
//!
//! O que mexe nos componentes do form (e abre o assistente) está no [`ligacao`].

pub mod ligacao;

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use conversa_dados::{Estado, Eventos, Nucleo, TrocaDeServidor};
use conversa_rede::{ResultadoDoTeste, ServerConfig, testar_servidor};
use tokio::sync::{broadcast, watch};

/// O que a tela mostra.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EstadoDoServidor {
    /// O que está no campo.
    pub endereco: String,
    /// O endereço como será usado (a base normalizada), para mostrar embaixo do campo.
    pub normalizado: Option<String>,
    pub testando: bool,
    pub salvando: bool,
    pub aviso: Option<AvisoDoServidor>,
}

impl EstadoDoServidor {
    /// Testando ou salvando: os botões esperam.
    pub fn ocupado(&self) -> bool {
        self.testando || self.salvando
    }
}

/// O aviso embaixo do campo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AvisoDoServidor {
    /// O que foi digitado não é um endereço.
    EnderecoInvalido,
    /// O resultado do teste, com o servidor testado (o aviso do certificado cita o endereço).
    Teste {
        servidor: ServerConfig,
        resultado: ResultadoDoTeste,
    },
    /// Respondeu como o Conversa, mas o endereço não foi gravado nas preferências.
    NaoGravou,
}

/// O que acontece uma vez.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventoDoServidor {
    /// O endereço foi salvo: o assistente fecha.
    Salvo(TrocaDeServidor),
}

/// Quem testa um endereço (o [`testar_servidor`] com o cliente do núcleo; nos testes, um falso).
pub type Testador = Arc<dyn Fn(ServerConfig) -> Pin<Box<dyn Future<Output = ResultadoDoTeste> + Send>> + Send + Sync>;

pub struct ServidorViewModel {
    nucleo: Nucleo,
    testador: Testador,
    estado: Arc<Estado<EstadoDoServidor>>,
    eventos: Arc<Eventos<EventoDoServidor>>,
}

impl ServidorViewModel {
    /// O do app: testa pelo cliente HTTP do núcleo e começa com o servidor salvo, se houver.
    pub fn new(nucleo: Nucleo) -> Self {
        let http = nucleo.http().clone();
        let testador: Testador = Arc::new(move |servidor: ServerConfig| {
            let http = http.clone();
            Box::pin(async move { testar_servidor(&http, &servidor).await })
        });
        Self::com_testador(nucleo, testador)
    }

    pub fn com_testador(nucleo: Nucleo, testador: Testador) -> Self {
        let vm = Self {
            estado: Arc::new(Estado::default()),
            eventos: Arc::new(Eventos::new()),
            nucleo,
            testador,
        };
        if let Some(atual) = vm.nucleo.servidor().atual() {
            vm.alterar_endereco(atual.base().as_str());
        }
        vm
    }

    pub fn estado(&self) -> watch::Receiver<EstadoDoServidor> {
        self.estado.assinar()
    }

    pub fn eventos(&self) -> broadcast::Receiver<EventoDoServidor> {
        self.eventos.assinar()
    }

    /// O campo mudou: tira o aviso e mostra como o endereço será usado.
    pub fn alterar_endereco(&self, texto: &str) {
        let normalizado = ServerConfig::a_partir_de(texto).map(|c| c.base().to_string());
        self.estado.alterar(|e| {
            e.endereco = texto.to_owned();
            e.normalizado = normalizado;
            e.aviso = None;
        });
    }

    /// "Testar conexão". Volta na hora; o resultado chega pelo estado.
    pub fn testar(&self) {
        let Some(servidor) = self.config_ou_aviso() else {
            return;
        };
        if !self.comecar(|e| e.testando = true) {
            return;
        }
        let (estado, testador) = (Arc::clone(&self.estado), Arc::clone(&self.testador));
        self.nucleo.rt().spawn(async move {
            let resultado = testador(servidor.clone()).await;
            estado.alterar(|e| {
                e.testando = false;
                e.aviso = Some(AvisoDoServidor::Teste { servidor, resultado });
            });
        });
    }

    /// "Salvar": testa e, se for um servidor Conversa, grava e avisa [`EventoDoServidor::Salvo`].
    pub fn salvar(&self) {
        let Some(servidor) = self.config_ou_aviso() else {
            return;
        };
        if !self.comecar(|e| e.salvando = true) {
            return;
        }
        let (estado, eventos, testador) = (
            Arc::clone(&self.estado),
            Arc::clone(&self.eventos),
            Arc::clone(&self.testador),
        );
        let repositorio = self.nucleo.servidor().clone();
        self.nucleo.rt().spawn(async move {
            let resultado = testador(servidor.clone()).await;
            if resultado != ResultadoDoTeste::Conversa {
                estado.alterar(|e| {
                    e.salvando = false;
                    e.aviso = Some(AvisoDoServidor::Teste { servidor, resultado });
                });
                return;
            }
            // As preferências são um arquivo: fora das threads do tokio.
            let gravacao = tokio::task::spawn_blocking(move || repositorio.salvar(servidor)).await;
            match gravacao {
                Ok(Ok(troca)) => {
                    estado.alterar(|e| e.salvando = false);
                    eventos.enviar(EventoDoServidor::Salvo(troca));
                }
                Ok(Err(erro)) => {
                    tracing::error!(%erro, "o endereço do servidor não foi gravado");
                    estado.alterar(|e| {
                        e.salvando = false;
                        e.aviso = Some(AvisoDoServidor::NaoGravou);
                    });
                }
                Err(erro) => {
                    tracing::error!(%erro, "a gravação do endereço do servidor parou");
                    estado.alterar(|e| {
                        e.salvando = false;
                        e.aviso = Some(AvisoDoServidor::NaoGravou);
                    });
                }
            }
        });
    }

    /// O endereço do campo, ou o aviso de endereço inválido.
    fn config_ou_aviso(&self) -> Option<ServerConfig> {
        let config = ServerConfig::a_partir_de(&self.estado.atual().endereco);
        if config.is_none() {
            self.estado
                .alterar(|e| e.aviso = Some(AvisoDoServidor::EnderecoInvalido));
        }
        config
    }

    /// Marca o começo de um teste ou de um salvar, se nada estiver em andamento.
    fn comecar(&self, marcar: impl FnOnce(&mut EstadoDoServidor)) -> bool {
        let mut comecou = false;
        self.estado.alterar(|e| {
            if !e.ocupado() {
                marcar(e);
                e.aviso = None;
                comecou = true;
            }
        });
        comecou
    }
}

#[cfg(test)]
mod testes {
    use std::sync::Mutex;
    use std::time::Duration;

    use conversa_dados::ConfigDoNucleo;
    use tokio::sync::Notify;

    use super::*;

    fn runtime() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("runtime")
    }

    fn nucleo(rt: &tokio::runtime::Runtime) -> Nucleo {
        Nucleo::montar(rt.handle().clone(), ConfigDoNucleo::default()).expect("núcleo")
    }

    /// Um testador que responde `resultado` e guarda os endereços testados.
    fn testador(resultado: ResultadoDoTeste, testados: Arc<Mutex<Vec<String>>>) -> Testador {
        Arc::new(move |servidor: ServerConfig| {
            testados
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .push(servidor.to_string());
            let resultado = resultado.clone();
            Box::pin(async move { resultado })
        })
    }

    /// Espera o estado ficar como `pronto` quer.
    fn esperar(rt: &tokio::runtime::Runtime, vm: &ServidorViewModel, pronto: impl Fn(&EstadoDoServidor) -> bool) {
        let mut estado = vm.estado();
        rt.block_on(async {
            tokio::time::timeout(Duration::from_secs(5), estado.wait_for(|e| pronto(e)))
                .await
                .expect("o estado chegou")
                .expect("o canal está aberto");
        });
    }

    #[test]
    fn digitar_mostra_como_sera_usado_e_tira_o_aviso() {
        let rt = runtime();
        let vm = ServidorViewModel::com_testador(nucleo(&rt), testador(ResultadoDoTeste::Conversa, Arc::default()));
        vm.testar();
        assert_eq!(vm.estado().borrow().aviso, Some(AvisoDoServidor::EnderecoInvalido));
        vm.alterar_endereco("conversa.empresa.com/api");
        let estado = vm.estado().borrow().clone();
        assert_eq!(estado.normalizado.as_deref(), Some("https://conversa.empresa.com/"));
        assert_eq!(estado.aviso, None);
        vm.alterar_endereco("com espaco");
        assert_eq!(vm.estado().borrow().normalizado, None);
    }

    #[test]
    fn testar_mostra_o_resultado_e_nao_salva() {
        let rt = runtime();
        let nucleo = nucleo(&rt);
        let testados = Arc::new(Mutex::new(Vec::new()));
        let vm = ServidorViewModel::com_testador(
            nucleo.clone(),
            testador(ResultadoDoTeste::NaoEConversa, Arc::clone(&testados)),
        );
        vm.alterar_endereco("x");
        vm.testar();
        esperar(&rt, &vm, |e| !e.testando && e.aviso.is_some());
        assert_eq!(
            vm.estado().borrow().aviso,
            Some(AvisoDoServidor::Teste {
                servidor: ServerConfig::a_partir_de("x").expect("válido"),
                resultado: ResultadoDoTeste::NaoEConversa,
            })
        );
        assert_eq!(*testados.lock().expect("lista"), vec!["https://x/"]);
        assert_eq!(nucleo.servidor().atual(), None);
    }

    #[test]
    fn salvar_testa_antes_e_so_grava_o_conversa() {
        let rt = runtime();
        let nucleo = nucleo(&rt);
        let testados = Arc::new(Mutex::new(Vec::new()));

        // Não é o Conversa: não grava e mostra o porquê.
        let recusa = ServidorViewModel::com_testador(
            nucleo.clone(),
            testador(ResultadoDoTeste::Indisponivel, Arc::clone(&testados)),
        );
        recusa.alterar_endereco("x");
        recusa.salvar();
        esperar(&rt, &recusa, |e| !e.salvando && e.aviso.is_some());
        assert_eq!(nucleo.servidor().atual(), None);

        // É o Conversa: grava, e o evento fecha o assistente.
        let vm = ServidorViewModel::com_testador(
            nucleo.clone(),
            testador(ResultadoDoTeste::Conversa, Arc::clone(&testados)),
        );
        let mut eventos = vm.eventos();
        vm.alterar_endereco("conversa.empresa.com");
        vm.salvar();
        let evento = rt
            .block_on(async { tokio::time::timeout(Duration::from_secs(5), eventos.recv()).await })
            .expect("chegou")
            .expect("canal aberto");
        assert_eq!(evento, EventoDoServidor::Salvo(TrocaDeServidor::Primeiro));
        assert_eq!(
            nucleo.servidor().atual(),
            ServerConfig::a_partir_de("conversa.empresa.com")
        );
        assert!(!vm.estado().borrow().salvando);
        assert_eq!(testados.lock().expect("lista").len(), 2, "salvar sempre testa");

        // Abrir de novo começa com o servidor salvo no campo.
        let de_novo = ServidorViewModel::com_testador(nucleo, testador(ResultadoDoTeste::Conversa, Arc::default()));
        assert_eq!(de_novo.estado().borrow().endereco, "https://conversa.empresa.com/");
    }

    #[test]
    fn um_teste_por_vez() {
        let rt = runtime();
        let liberar = Arc::new(Notify::new());
        let chamadas = Arc::new(Mutex::new(0));
        let testador: Testador = {
            let (liberar, chamadas) = (Arc::clone(&liberar), Arc::clone(&chamadas));
            Arc::new(move |_| {
                *chamadas.lock().unwrap_or_else(std::sync::PoisonError::into_inner) += 1;
                let liberar = Arc::clone(&liberar);
                Box::pin(async move {
                    liberar.notified().await;
                    ResultadoDoTeste::Conversa
                })
            })
        };
        let vm = ServidorViewModel::com_testador(nucleo(&rt), testador);
        vm.alterar_endereco("x");
        vm.testar();
        esperar(&rt, &vm, |e| e.testando);
        vm.testar();
        vm.salvar();
        liberar.notify_one();
        esperar(&rt, &vm, |e| !e.ocupado());
        assert_eq!(*chamadas.lock().expect("contador"), 1);
    }
}
