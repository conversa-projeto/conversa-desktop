//! O ViewModel do cadastro (`frmCadastro`, TODO 2.5, FC-203, AUT-02; ≈ K `CadastroViewModel.kt`,
//! W `RegisterForm.vue`): "Crie sua conta" com o nome, o usuário, o e-mail e a senha.
//!
//! - **A senha não fica no estado**, como no login: a tela lê o campo no "Cadastrar" e a entrega
//!   ao [`CadastroViewModel::cadastrar`], que a passa ao núcleo e a larga.
//! - **Antes de ir ao servidor**, as conferências do Kotlin (`conversa_modelo::cadastro`): em
//!   branco, o e-mail e a senha curta. Os limites das colunas ficam nos campos do form
//!   (`max_length`), e o núcleo corta de novo.
//! - **Aceito, não entra**: o servidor não devolve token. A tela volta ao login com o usuário no
//!   campo e o aviso "Conta criada com sucesso!" (Kotlin; o web mostra o aviso aqui e volta depois
//!   de 1,5 s).
//!
//! O que mexe nos componentes do form está no [`ligacao`].

pub mod ligacao;

use std::sync::Arc;

use conversa_dados::{ErroCadastro, Estado, Eventos, Nucleo};
use conversa_modelo::cadastro::{self, ProblemaDoCadastro};
use tokio::sync::{broadcast, watch};

use crate::telas::login::nome_do_servidor;

/// O que a tela mostra.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EstadoDoCadastro {
    pub nome: String,
    pub usuario: String,
    pub email: String,
    pub cadastrando: bool,
    pub erro: Option<ErroDoCadastro>,
    /// O servidor atual (só o nome), para o aviso do certificado recusado.
    pub servidor: String,
}

/// O aviso acima do botão.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroDoCadastro {
    /// Não foi ao servidor: em branco, o e-mail ou a senha curta.
    Conferencia(ProblemaDoCadastro),
    /// A recusa do servidor (o e-mail ou o login repetido, o cadastro fechado) ou a falha da rede.
    Recusado(ErroCadastro),
}

/// O que acontece uma vez.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventoDoCadastro {
    /// A conta foi criada: volta ao login com o `usuario` dela.
    Criada { usuario: String },
    /// "Já tem conta? Entrar": volta ao login sem criar.
    Voltar,
}

pub struct CadastroViewModel {
    nucleo: Nucleo,
    estado: Arc<Estado<EstadoDoCadastro>>,
    eventos: Arc<Eventos<EventoDoCadastro>>,
}

impl CadastroViewModel {
    pub fn new(nucleo: Nucleo) -> Self {
        let estado = EstadoDoCadastro {
            servidor: nome_do_servidor(&nucleo),
            ..EstadoDoCadastro::default()
        };
        Self {
            nucleo,
            estado: Arc::new(Estado::new(estado)),
            eventos: Arc::new(Eventos::new()),
        }
    }

    pub fn estado(&self) -> watch::Receiver<EstadoDoCadastro> {
        self.estado.assinar()
    }

    pub fn eventos(&self) -> broadcast::Receiver<EventoDoCadastro> {
        self.eventos.assinar()
    }

    /// O nome mudou: tira o aviso.
    pub fn alterar_nome(&self, texto: &str) {
        self.alterar(|e| &mut e.nome, texto);
    }

    /// O usuário mudou: tira o aviso.
    pub fn alterar_usuario(&self, texto: &str) {
        self.alterar(|e| &mut e.usuario, texto);
    }

    /// O e-mail mudou: tira o aviso.
    pub fn alterar_email(&self, texto: &str) {
        self.alterar(|e| &mut e.email, texto);
    }

    /// A senha mudou: tira o aviso (a senha não vem: ela fica só no campo).
    pub fn alterar_senha(&self) {
        self.estado.alterar(|e| e.erro = None);
    }

    /// "Já tem conta? Entrar" (fora de um cadastro em andamento).
    pub fn voltar(&self) {
        if !self.estado.atual().cadastrando {
            self.eventos.enviar(EventoDoCadastro::Voltar);
        }
    }

    /// "Cadastrar", com a `senha` lida do campo agora. Volta na hora; o resultado chega pelo
    /// estado (a recusa) ou pelo evento [`EventoDoCadastro::Criada`]. Um cadastro por vez.
    pub fn cadastrar(&self, senha: String) {
        let atual = self.estado.atual();
        if atual.cadastrando {
            return;
        }
        if let Err(problema) = cadastro::conferir(&atual.nome, &atual.usuario, &atual.email, &senha) {
            self.estado
                .alterar(|e| e.erro = Some(ErroDoCadastro::Conferencia(problema)));
            return;
        }
        let mut comecou = false;
        self.estado.alterar(|e| {
            if !e.cadastrando {
                e.cadastrando = true;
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
            let resultado = autenticacao
                .cadastrar(&atual.nome, &atual.usuario, &atual.email, &senha)
                .await;
            drop(senha);
            match resultado {
                Ok(()) => {
                    estado.alterar(|e| e.cadastrando = false);
                    eventos.enviar(EventoDoCadastro::Criada {
                        usuario: atual.usuario.trim().to_owned(),
                    });
                }
                Err(erro) => estado.alterar(|e| {
                    e.cadastrando = false;
                    e.erro = Some(ErroDoCadastro::Recusado(erro));
                }),
            }
        });
    }

    /// Troca o `campo` pelo `texto` e tira o aviso, se mudou (o mesmo texto de volta não muda).
    fn alterar(&self, campo: impl Fn(&mut EstadoDoCadastro) -> &mut String, texto: &str) {
        self.estado.alterar(|e| {
            if campo(e).as_str() != texto {
                *campo(e) = texto.to_owned();
                e.erro = None;
            }
        });
    }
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

    const SENHA: &str = "senha-do-teste-do-cadastro";

    fn runtime() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("runtime")
    }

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

    fn preencher(vm: &CadastroViewModel) {
        vm.alterar_nome("Ana Souza");
        vm.alterar_usuario("ana.souza");
        vm.alterar_email("ana@exemplo.test");
    }

    fn esperar(rt: &tokio::runtime::Runtime, vm: &CadastroViewModel, pronto: impl Fn(&EstadoDoCadastro) -> bool) {
        let mut estado = vm.estado();
        rt.block_on(async {
            tokio::time::timeout(Duration::from_secs(5), estado.wait_for(|e| pronto(e)))
                .await
                .expect("o estado chegou")
                .expect("o canal está aberto");
        });
    }

    #[test]
    fn as_conferencias_nao_vao_ao_servidor_e_digitar_tira_o_aviso() {
        let rt = runtime();
        let servidor = rt.block_on(ServidorHttpFalso::subir());
        let pasta = tempfile::tempdir().expect("pasta");
        let vm = CadastroViewModel::new(nucleo(&rt, pasta.path(), &servidor));
        let erro = || vm.estado().borrow().erro.clone();

        vm.cadastrar(SENHA.into());
        assert_eq!(erro(), Some(ErroDoCadastro::Conferencia(ProblemaDoCadastro::Preencha)));
        vm.alterar_nome("Ana Souza");
        assert_eq!(erro(), None, "digitar tira o aviso");
        vm.alterar_usuario("ana.souza");
        vm.alterar_email("ana");
        vm.cadastrar(SENHA.into());
        assert_eq!(
            erro(),
            Some(ErroDoCadastro::Conferencia(ProblemaDoCadastro::EmailInvalido))
        );
        vm.alterar_email("ana@exemplo.test");
        vm.cadastrar("123".into());
        assert_eq!(
            erro(),
            Some(ErroDoCadastro::Conferencia(ProblemaDoCadastro::SenhaCurta))
        );
        vm.alterar_senha();
        assert_eq!(erro(), None);
        assert!(servidor.recebidas_em("PUT", "/api/usuario").is_empty());
    }

    #[test]
    fn a_recusa_mostra_o_erro_e_libera_o_botao() {
        let rt = runtime();
        let servidor = rt.block_on(ServidorHttpFalso::subir());
        let pasta = tempfile::tempdir().expect("pasta");
        let vm = CadastroViewModel::new(nucleo(&rt, pasta.path(), &servidor));
        let mut eventos = vm.eventos();
        // A resposta demora: o segundo clique e o "Entrar" chegam com o cadastro no caminho.
        servidor.responder(
            RespostaFalsa::json(
                500,
                r#"{"error":"duplicate key value violates unique constraint \"usuario_email_key\""}"#,
            )
            .com_atraso(Duration::from_millis(300)),
        );
        preencher(&vm);
        vm.cadastrar(SENHA.into());
        assert!(vm.estado().borrow().cadastrando, "o botão espera");
        vm.cadastrar(SENHA.into()); // não manda outro
        vm.voltar(); // não sai no meio
        esperar(&rt, &vm, |e| !e.cadastrando);
        assert_eq!(
            vm.estado().borrow().erro,
            Some(ErroDoCadastro::Recusado(ErroCadastro::EmailJaCadastrado))
        );
        assert_eq!(servidor.recebidas_em("PUT", "/api/usuario").len(), 1);
        assert!(eventos.try_recv().is_err(), "nem criada nem voltar");
    }

    #[test]
    fn aceito_volta_ao_login_com_o_usuario_sem_entrar() {
        let rt = runtime();
        let servidor = rt.block_on(ServidorHttpFalso::subir());
        let pasta = tempfile::tempdir().expect("pasta");
        let nucleo = nucleo(&rt, pasta.path(), &servidor);
        let vm = CadastroViewModel::new(nucleo.clone());
        let mut eventos = vm.eventos();
        servidor.responder(RespostaFalsa::json(200, &fixtures::ler("usuario.json")));
        preencher(&vm);
        vm.alterar_usuario("  ana.souza ");
        vm.cadastrar(SENHA.into());
        let evento = rt
            .block_on(async { tokio::time::timeout(Duration::from_secs(5), eventos.recv()).await })
            .expect("chegou")
            .expect("canal aberto");
        assert_eq!(
            evento,
            EventoDoCadastro::Criada {
                usuario: "ana.souza".into()
            }
        );
        assert!(!vm.estado().borrow().cadastrando);
        assert!(nucleo.sessao().atual().is_none(), "o cadastro não entra");

        vm.voltar();
        let evento = rt
            .block_on(async { tokio::time::timeout(Duration::from_secs(5), eventos.recv()).await })
            .expect("chegou")
            .expect("canal aberto");
        assert_eq!(evento, EventoDoCadastro::Voltar);
    }
}
