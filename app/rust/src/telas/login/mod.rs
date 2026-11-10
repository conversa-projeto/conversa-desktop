//! O ViewModel do login (`frmLogin`, TODO 2.2, FC-200, AUT-01; ≈ K `LoginViewModel.kt`, W
//! `LoginForm.vue`): a pessoa digita o usuário e a senha e entra.
//!
//! **A senha não fica no estado**: a tela lê o campo na hora do "Entrar" e a entrega ao
//! [`LoginViewModel::entrar`], que a passa ao núcleo e a larga (D13). Depois de entrar, a tela
//! limpa o campo e sai. O usuário começa com o último login digitado, como no Kotlin.
//!
//! O que mexe nos componentes do form (embutir na janela principal, mostrar o estado) está no
//! [`ligacao`]. O "Criar conta" é a 2.5.

pub mod ligacao;

use std::sync::Arc;

use conversa_dados::{Estado, Eventos, MotivoDoFim, Nucleo};
use conversa_rede::ErroApi;
use tokio::sync::{broadcast, watch};

/// O que a tela mostra.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EstadoDoLogin {
    /// O que está no campo do usuário.
    pub usuario: String,
    pub entrando: bool,
    pub erro: Option<ErroDoLogin>,
    /// O servidor atual (só o nome), embaixo do botão, com o "Trocar".
    pub servidor: String,
}

/// O aviso acima do botão.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroDoLogin {
    /// O usuário ou a senha em branco: nem chega ao servidor.
    Preencha,
    /// A sessão de antes expirou (o 401 ou o `exp` do token; 2.4): "Sua sessão expirou. Entre
    /// novamente." Some quando a pessoa digita.
    SessaoExpirou,
    /// A recusa do servidor ou a falha da rede, como veio (a tela escolhe o texto).
    Recusado(ErroApi),
}

/// O que acontece uma vez.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventoDoLogin {
    /// O login foi aceito e a sessão está guardada: a janela mostra a conta.
    Entrou,
}

pub struct LoginViewModel {
    nucleo: Nucleo,
    estado: Arc<Estado<EstadoDoLogin>>,
    eventos: Arc<Eventos<EventoDoLogin>>,
}

impl LoginViewModel {
    /// Começa com o último login digitado, o servidor atual e, se a sessão de antes expirou, o
    /// aviso (2.4; ≈ K `AvisoLogin.SESSAO_EXPIRADA`).
    pub fn new(nucleo: Nucleo) -> Self {
        let expirou = nucleo.sessao().ultimo_fim() == Some(MotivoDoFim::Expirou);
        let estado = EstadoDoLogin {
            usuario: nucleo.autenticacao().ultimo_login().unwrap_or_default(),
            servidor: nome_do_servidor(&nucleo),
            erro: expirou.then_some(ErroDoLogin::SessaoExpirou),
            ..EstadoDoLogin::default()
        };
        Self {
            estado: Arc::new(Estado::new(estado)),
            eventos: Arc::new(Eventos::new()),
            nucleo,
        }
    }

    pub fn estado(&self) -> watch::Receiver<EstadoDoLogin> {
        self.estado.assinar()
    }

    pub fn eventos(&self) -> broadcast::Receiver<EventoDoLogin> {
        self.eventos.assinar()
    }

    /// O campo do usuário mudou: tira o aviso.
    pub fn alterar_usuario(&self, texto: &str) {
        self.estado.alterar(|e| {
            e.usuario = texto.to_owned();
            e.erro = None;
        });
    }

    /// O campo da senha mudou: tira o aviso (a senha não vem: ela fica só no campo).
    pub fn alterar_senha(&self) {
        self.estado.alterar(|e| e.erro = None);
    }

    /// O servidor foi trocado pelo "Trocar": mostra o novo.
    pub fn atualizar_servidor(&self) {
        let servidor = nome_do_servidor(&self.nucleo);
        self.estado.alterar(|e| e.servidor = servidor);
    }

    /// "Entrar", com a `senha` lida do campo agora. Volta na hora; o resultado chega pelo estado
    /// (a recusa) ou pelo evento [`EventoDoLogin::Entrou`]. Um login por vez.
    pub fn entrar(&self, senha: String) {
        let atual = self.estado.atual();
        if atual.entrando {
            return;
        }
        if atual.usuario.trim().is_empty() || senha.is_empty() {
            self.estado.alterar(|e| e.erro = Some(ErroDoLogin::Preencha));
            return;
        }
        let mut comecou = false;
        self.estado.alterar(|e| {
            if !e.entrando {
                e.entrando = true;
                e.erro = None;
                comecou = true;
            }
        });
        if !comecou {
            return;
        }
        let (estado, eventos) = (Arc::clone(&self.estado), Arc::clone(&self.eventos));
        let autenticacao = self.nucleo.autenticacao().clone();
        self.nucleo.rt().spawn(async move {
            let resultado = autenticacao.entrar(&atual.usuario, &senha).await;
            drop(senha);
            match resultado {
                Ok(_) => {
                    estado.alterar(|e| e.entrando = false);
                    eventos.enviar(EventoDoLogin::Entrou);
                }
                Err(erro) => estado.alterar(|e| {
                    e.entrando = false;
                    e.erro = Some(ErroDoLogin::Recusado(erro));
                }),
            }
        });
    }
}

/// O nome do servidor atual (vazio sem servidor).
fn nome_do_servidor(nucleo: &Nucleo) -> String {
    nucleo
        .servidor()
        .atual()
        .and_then(|s| s.base().host_str().map(str::to_owned))
        .unwrap_or_default()
}

#[cfg(test)]
mod testes {
    use std::sync::Arc;
    use std::time::Duration;

    use conversa_dados::ConfigDoNucleo;
    use conversa_rede::ServerConfig;
    use conversa_rede::http::ConfigHttp;
    use conversa_sessao::PreferenciasStore;
    use conversa_testes::{RespostaFalsa, ServidorHttpFalso, fixtures};

    use super::*;

    const SENHA: &str = "senha-do-teste-do-viewmodel";

    fn runtime() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("runtime")
    }

    /// O núcleo com as preferências na `pasta` e o servidor falso salvo.
    fn nucleo(rt: &tokio::runtime::Runtime, pasta: &std::path::Path, servidor: &ServidorHttpFalso) -> Nucleo {
        let preferencias = Arc::new(PreferenciasStore::abrir(pasta.join("preferencias.json")).expect("preferências"));
        let nucleo = Nucleo::montar(
            rt.handle().clone(),
            ConfigDoNucleo {
                preferencias: Some(preferencias),
                http: ConfigHttp {
                    repetir_apos: Vec::new(),
                    ..ConfigHttp::default()
                },
                ..ConfigDoNucleo::default()
            },
        )
        .expect("núcleo");
        let config = ServerConfig::a_partir_de(&servidor.url("/")).expect("endereço");
        nucleo.servidor().salvar(config).expect("servidor");
        nucleo
    }

    fn esperar(rt: &tokio::runtime::Runtime, vm: &LoginViewModel, pronto: impl Fn(&EstadoDoLogin) -> bool) {
        let mut estado = vm.estado();
        rt.block_on(async {
            tokio::time::timeout(Duration::from_secs(5), estado.wait_for(|e| pronto(e)))
                .await
                .expect("o estado chegou")
                .expect("o canal está aberto");
        });
    }

    #[test]
    fn em_branco_pede_o_usuario_e_a_senha_sem_ir_ao_servidor() {
        let rt = runtime();
        let servidor = rt.block_on(ServidorHttpFalso::subir());
        let pasta = tempfile::tempdir().expect("pasta");
        let vm = LoginViewModel::new(nucleo(&rt, pasta.path(), &servidor));
        assert_eq!(vm.estado().borrow().servidor, "127.0.0.1");

        vm.entrar(SENHA.into());
        assert_eq!(vm.estado().borrow().erro, Some(ErroDoLogin::Preencha));
        vm.alterar_usuario("   ");
        assert_eq!(vm.estado().borrow().erro, None, "digitar tira o aviso");
        vm.entrar(SENHA.into());
        assert_eq!(vm.estado().borrow().erro, Some(ErroDoLogin::Preencha));
        vm.alterar_usuario("ana.souza");
        vm.entrar(String::new());
        assert_eq!(vm.estado().borrow().erro, Some(ErroDoLogin::Preencha));
        vm.alterar_senha();
        assert_eq!(vm.estado().borrow().erro, None);
        assert!(servidor.recebidas_em("POST", "/api/login").is_empty());
    }

    #[test]
    fn a_recusa_mostra_o_erro_e_libera_o_botao() {
        let rt = runtime();
        let servidor = rt.block_on(ServidorHttpFalso::subir());
        let pasta = tempfile::tempdir().expect("pasta");
        let vm = LoginViewModel::new(nucleo(&rt, pasta.path(), &servidor));
        // A resposta demora: o segundo clique chega com o primeiro login no caminho.
        servidor.responder(
            RespostaFalsa::json(401, r#"{"error":"Senha incorreta!"}"#).com_atraso(Duration::from_millis(300)),
        );
        vm.alterar_usuario("ana.souza");
        vm.entrar(SENHA.into());
        assert!(vm.estado().borrow().entrando, "o botão espera");
        vm.entrar(SENHA.into()); // não manda outro login
        esperar(&rt, &vm, |e| !e.entrando);
        let Some(ErroDoLogin::Recusado(erro)) = vm.estado().borrow().erro.clone() else {
            panic!("a recusa no estado");
        };
        assert_eq!(erro.texto_do_servidor(), Some("Senha incorreta!"));
        assert_eq!(servidor.recebidas_em("POST", "/api/login").len(), 1);
    }

    #[test]
    fn entrar_avisa_e_o_proximo_comeca_com_o_ultimo_login() {
        let rt = runtime();
        let servidor = rt.block_on(ServidorHttpFalso::subir());
        let pasta = tempfile::tempdir().expect("pasta");
        let nucleo = nucleo(&rt, pasta.path(), &servidor);
        let vm = LoginViewModel::new(nucleo.clone());
        assert_eq!(
            vm.estado().borrow().usuario,
            "",
            "sem login guardado, o campo vem vazio"
        );
        let mut eventos = vm.eventos();
        servidor.responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
        vm.alterar_usuario("Ana.Souza");
        vm.entrar(SENHA.into());
        let evento = rt
            .block_on(async { tokio::time::timeout(Duration::from_secs(5), eventos.recv()).await })
            .expect("chegou")
            .expect("canal aberto");
        assert_eq!(evento, EventoDoLogin::Entrou);
        assert!(!vm.estado().borrow().entrando);
        assert!(nucleo.sessao().atual().is_some(), "a sessão está guardada");

        let de_novo = LoginViewModel::new(nucleo);
        assert_eq!(de_novo.estado().borrow().usuario, "Ana.Souza");
    }
}
