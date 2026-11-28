//! O ViewModel do assistente do servidor (`frmServidor`, TODO 1.13, FC-105, DSK-01; ≈ K
//! `ServidorViewModel.kt`): a pessoa digita o endereço, testa e salva. **Salvar sempre testa
//! antes**: só grava o endereço que respondeu como um servidor Conversa.
//!
//! O certificado é validado pelo sistema primeiro. Na rede local, o que ele recusa pela
//! autoridade ou pelo nome é fixado pela impressão na primeira conexão; nos outros hosts, a
//! autoridade desconhecida pede o "Confiar neste certificado?" (como o Kotlin), e o que mudou
//! oferece o "Esquecer este certificado" (registro `2026-11-28-60`). Sem tentar o `http` quando o
//! `https` falha (o app só conecta com TLS: [`ResultadoDoTeste::SemTls`]).
//!
//! O que mexe nos componentes do form (e abre o assistente) está no [`ligacao`].

pub mod ligacao;

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use conversa_dados::{Estado, Eventos, Nucleo, TrocaDeServidor};
use conversa_rede::tls::MotivoDoCertificado;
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
    /// A impressão SHA-256 do certificado fixado do servidor testado, quando o teste passou por
    /// ela (a rede local ou o "Confiar"; registro `2026-11-28-60`): a tela mostra junto do OK.
    pub impressao_fixada: Option<String>,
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
    /// O certificado do servidor (fora da rede local) não é de uma autoridade conhecida: a tela
    /// pergunta "Confiar neste certificado?" com o host e a impressão. `salvar`: o pedido era o
    /// "Salvar" (com o "Confiar", ele continua; senão, o teste).
    ConfiarNoCertificado {
        host: String,
        impressao: String,
        salvar: bool,
    },
    /// O certificado fixado do host mudou: a tela oferece "Esquecer este certificado".
    CertificadoMudou { host: String },
}

/// O nome (ou o IP) do servidor, a chave da impressão fixada.
fn host_de(servidor: &ServerConfig) -> String {
    servidor.base().host_str().unwrap_or_default().to_owned()
}

/// O evento que o `resultado` pede (o certificado a confiar ou o que mudou), se pede.
fn evento_do_certificado(
    servidor: &ServerConfig,
    resultado: &ResultadoDoTeste,
    salvar: bool,
) -> Option<EventoDoServidor> {
    let ResultadoDoTeste::Certificado(recusa) = resultado else {
        return None;
    };
    match (recusa.motivo, &recusa.impressao) {
        (MotivoDoCertificado::ConfiarNoCertificado, Some(impressao)) => Some(EventoDoServidor::ConfiarNoCertificado {
            host: host_de(servidor),
            impressao: impressao.clone(),
            salvar,
        }),
        (MotivoDoCertificado::CertificadoLocalMudou, _) => Some(EventoDoServidor::CertificadoMudou {
            host: host_de(servidor),
        }),
        _ => None,
    }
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
        let (estado, eventos, testador) = (
            Arc::clone(&self.estado),
            Arc::clone(&self.eventos),
            Arc::clone(&self.testador),
        );
        let certificados = Arc::clone(self.nucleo.certificados());
        self.nucleo.rt().spawn(async move {
            let resultado = testador(servidor.clone()).await;
            let evento = evento_do_certificado(&servidor, &resultado, false);
            let impressao_fixada = (resultado == ResultadoDoTeste::Conversa)
                .then(|| certificados.impressao(&host_de(&servidor)))
                .flatten();
            estado.alterar(|e| {
                e.testando = false;
                e.impressao_fixada = impressao_fixada;
                e.aviso = Some(AvisoDoServidor::Teste { servidor, resultado });
            });
            if let Some(evento) = evento {
                eventos.enviar(evento);
            }
        });
    }

    /// "Confiar" no "Confiar neste certificado?": a `impressao` fica fixada para o `host` e o
    /// pedido continua (o "Salvar", se `salvar`; senão, o teste).
    pub fn confiar(&self, host: &str, impressao: &str, salvar: bool) {
        self.nucleo.certificados().guardar(host, impressao);
        tracing::warn!(servidor = host, %impressao, "certificado confiado pela pessoa e fixado");
        if salvar { self.salvar() } else { self.testar() }
    }

    /// "Esquecer este certificado": a impressão fixada do `host` sai, e o teste roda de novo (na
    /// rede local, fixa o novo; fora dela, pergunta de novo).
    pub fn esquecer_certificado(&self, host: &str) {
        self.nucleo.certificados().esquecer(host);
        tracing::warn!(servidor = host, "certificado fixado esquecido");
        self.testar();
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
        let nucleo = self.nucleo.clone();
        self.nucleo.rt().spawn(async move {
            let resultado = testador(servidor.clone()).await;
            if resultado != ResultadoDoTeste::Conversa {
                let evento = evento_do_certificado(&servidor, &resultado, true);
                estado.alterar(|e| {
                    e.salvando = false;
                    e.aviso = Some(AvisoDoServidor::Teste { servidor, resultado });
                });
                // Depois do estado: o "Confiar" pode salvar de novo na hora.
                if let Some(evento) = evento {
                    eventos.enviar(evento);
                }
                return;
            }
            // Outro servidor com a sessão aberta sai da conta antes (2.4).
            match nucleo.trocar_servidor(servidor).await {
                Ok(troca) => {
                    estado.alterar(|e| e.salvando = false);
                    eventos.enviar(EventoDoServidor::Salvo(troca));
                }
                Err(erro) => {
                    tracing::error!(%erro, "o endereço do servidor não foi gravado");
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

    /// Um testador como o TLS do app num host fora da rede local: sem a impressão fixada, a
    /// recusa que pede o "Confiar"; com ela, o Conversa; com outra, a que mudou.
    fn testador_com_certificado(nucleo: &Nucleo, impressao: &'static str) -> Testador {
        let certificados = Arc::clone(nucleo.certificados());
        Arc::new(move |servidor: ServerConfig| {
            let guardada = certificados.impressao(&host_de(&servidor));
            Box::pin(async move {
                let recusa = |motivo| {
                    ResultadoDoTeste::Certificado(conversa_rede::tls::CertificadoRecusado {
                        motivo,
                        detalhe: "teste".into(),
                        impressao: Some(impressao.into()),
                    })
                };
                match guardada.as_deref() {
                    None => recusa(MotivoDoCertificado::ConfiarNoCertificado),
                    Some(g) if g == impressao => ResultadoDoTeste::Conversa,
                    Some(_) => recusa(MotivoDoCertificado::CertificadoLocalMudou),
                }
            })
        })
    }

    fn proximo_evento(
        rt: &tokio::runtime::Runtime,
        eventos: &mut broadcast::Receiver<EventoDoServidor>,
    ) -> EventoDoServidor {
        rt.block_on(async { tokio::time::timeout(Duration::from_secs(5), eventos.recv()).await })
            .expect("chegou")
            .expect("canal aberto")
    }

    #[test]
    fn confiar_no_certificado_fixa_e_aceita_e_cancelar_recusa() {
        let rt = runtime();
        let nucleo = nucleo(&rt);
        let vm = ServidorViewModel::com_testador(nucleo.clone(), testador_com_certificado(&nucleo, "AA:BB"));
        let mut eventos = vm.eventos();
        vm.alterar_endereco("conversa.empresa.com");
        vm.testar();
        assert_eq!(
            proximo_evento(&rt, &mut eventos),
            EventoDoServidor::ConfiarNoCertificado {
                host: "conversa.empresa.com".into(),
                impressao: "AA:BB".into(),
                salvar: false,
            }
        );
        esperar(&rt, &vm, |e| !e.testando && e.aviso.is_some());

        // "Cancelar": nada é fixado e o teste continua recusado.
        assert_eq!(nucleo.certificados().impressao("conversa.empresa.com"), None);
        assert!(matches!(
            vm.estado().borrow().aviso,
            Some(AvisoDoServidor::Teste {
                resultado: ResultadoDoTeste::Certificado(_),
                ..
            })
        ));

        // "Confiar": fixa, testa de novo e passa, com a impressão na tela.
        vm.confiar("conversa.empresa.com", "AA:BB", false);
        esperar(&rt, &vm, |e| {
            !e.testando
                && matches!(
                    e.aviso,
                    Some(AvisoDoServidor::Teste {
                        resultado: ResultadoDoTeste::Conversa,
                        ..
                    })
                )
        });
        assert_eq!(vm.estado().borrow().impressao_fixada.as_deref(), Some("AA:BB"));
        assert_eq!(
            nucleo.certificados().impressao("conversa.empresa.com").as_deref(),
            Some("AA:BB")
        );

        // O "Salvar" que pediu o "Confiar" segue salvando.
        let outro = ServidorViewModel::com_testador(nucleo.clone(), testador_com_certificado(&nucleo, "CC:DD"));
        let mut eventos = outro.eventos();
        outro.alterar_endereco("outro.empresa.com");
        outro.salvar();
        assert!(matches!(
            proximo_evento(&rt, &mut eventos),
            EventoDoServidor::ConfiarNoCertificado { salvar: true, .. }
        ));
        outro.confiar("outro.empresa.com", "CC:DD", true);
        assert!(matches!(proximo_evento(&rt, &mut eventos), EventoDoServidor::Salvo(_)));
    }

    #[test]
    fn o_certificado_que_mudou_oferece_esquecer() {
        let rt = runtime();
        let nucleo = nucleo(&rt);
        nucleo.certificados().guardar("10.0.5.78", "VELHA");
        let vm = ServidorViewModel::com_testador(nucleo.clone(), testador_com_certificado(&nucleo, "NOVA"));
        let mut eventos = vm.eventos();
        vm.alterar_endereco("10.0.5.78");
        vm.testar();
        assert_eq!(
            proximo_evento(&rt, &mut eventos),
            EventoDoServidor::CertificadoMudou {
                host: "10.0.5.78".into()
            }
        );
        esperar(&rt, &vm, |e| !e.testando);
        vm.esquecer_certificado("10.0.5.78");
        assert_eq!(nucleo.certificados().impressao("10.0.5.78"), None);
        // Esquecido, o teste de novo pergunta (o falso não fixa sozinho).
        assert!(matches!(
            proximo_evento(&rt, &mut eventos),
            EventoDoServidor::ConfiarNoCertificado { .. }
        ));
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
