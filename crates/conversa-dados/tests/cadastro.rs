//! Teste da 2.5 (`TODO.md`, FC-203, AUT-02): o cadastro pela tela de login, com o servidor falso
//! do `conversa-testes` (nada sai da máquina). Os casos do `CadastroViewModelTest.kt` do Kotlin
//! que são do núcleo:
//! - o `PUT /usuario` sem os espaços das pontas, nos limites das colunas, sem o token e sem entrar;
//! - o e-mail repetido (o 500 do Postgres, S7) vira "E-mail já cadastrado";
//! - o login repetido e o cadastro fechado voltam com o texto do servidor;
//! - o `GET /cadastro` decide o "Criar conta", e sem resposta ele fica à mostra.
//!
//! O registro sem a senha está no `tests/login_registro.rs`, num binário só dele.

use std::path::Path;
use std::sync::Arc;

use conversa_dados::{ConfigDoNucleo, ErroCadastro, Nucleo};
use conversa_modelo::cadastro::{LIMITE_EMAIL, LIMITE_LOGIN, LIMITE_NOME};
use conversa_rede::http::ConfigHttp;
use conversa_rede::{ErroApi, ServerConfig};
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, fixtures};

struct CifradorFalso;

impl Cifrador for CifradorFalso {
    fn cifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        Ok(dados.iter().map(|b| b ^ 0x5A).collect())
    }

    fn decifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        self.cifrar(dados)
    }
}

const SENHA: &str = " senha do cadastro ";

fn nucleo(pasta: &Path, servidor: &ServidorHttpFalso) -> Nucleo {
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            preferencias: Some(Arc::new(
                PreferenciasStore::abrir(pasta.join("preferencias.json")).expect("preferências"),
            )),
            sessao: Some(Arc::new(SessaoStore::novo(pasta.join("sessao.dat"), CifradorFalso))),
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

fn conta_criada() -> RespostaFalsa {
    RespostaFalsa::json(200, &fixtures::ler("usuario.json"))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cadastrar_manda_os_campos_limpos_e_nos_limites_sem_token_e_nao_entra() {
    let servidor = ServidorHttpFalso::subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(pasta.path(), &servidor);

    servidor.responder(conta_criada());
    nucleo
        .autenticacao()
        .cadastrar("  Ana Souza ", " ana.souza ", " ana@exemplo.test ", SENHA)
        .await
        .expect("cadastro aceito");

    let pedidos = servidor.recebidas_em("PUT", "/api/usuario");
    assert_eq!(pedidos.len(), 1);
    assert_eq!(pedidos[0].cabecalho("authorization"), None, "a rota é pública");
    let corpo: serde_json::Value = serde_json::from_str(pedidos[0].corpo_texto().expect("corpo")).expect("JSON");
    assert_eq!(
        corpo,
        serde_json::json!({
            "nome": "Ana Souza",
            "login": "ana.souza",
            "email": "ana@exemplo.test",
            "senha": SENHA,
        }),
        "sem os espaços das pontas, a senha como foi digitada e sem o telefone"
    );
    // A conta nova não entra sozinha: o login vem depois, pela tela.
    assert!(nucleo.sessao().atual().is_none());
    assert!(servidor.recebidas_em("POST", "/api/login").is_empty());
    assert_eq!(nucleo.autenticacao().ultimo_login(), None);

    // Acima dos limites das colunas, corta contando caracteres (senão, o 500 do Postgres).
    servidor.responder(conta_criada());
    let longo = |n: usize| "Á".repeat(n + 10);
    nucleo
        .autenticacao()
        .cadastrar(&longo(LIMITE_NOME), &longo(LIMITE_LOGIN), &longo(LIMITE_EMAIL), SENHA)
        .await
        .expect("cadastro aceito");
    let pedidos = servidor.recebidas_em("PUT", "/api/usuario");
    let corpo: serde_json::Value = serde_json::from_str(pedidos[1].corpo_texto().expect("corpo")).expect("JSON");
    let tamanho = |campo: &str| corpo[campo].as_str().expect("texto").chars().count();
    assert_eq!(tamanho("nome"), LIMITE_NOME);
    assert_eq!(tamanho("login"), LIMITE_LOGIN);
    assert_eq!(tamanho("email"), LIMITE_EMAIL);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_email_repetido_vira_email_ja_cadastrado() {
    let servidor = ServidorHttpFalso::subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(pasta.path(), &servidor);
    let cadastrar = || nucleo.autenticacao().cadastrar("Ana", "ana", "ana@exemplo.test", SENHA);

    // O texto do Postgres, em inglês e em português: os dois citam a restrição do e-mail.
    for texto in [
        r#"{"error":"duplicate key value violates unique constraint \"usuario_email_key\""}"#,
        r#"{"error":"duplicar valor da chave viola a restrição de unicidade \"usuario_email_key\""}"#,
    ] {
        servidor.responder(RespostaFalsa::json(500, texto));
        assert_eq!(cadastrar().await, Err(ErroCadastro::EmailJaCadastrado));
    }

    // Outro 500 continua erro do servidor, sem o texto cru para a pessoa.
    servidor.responder(RespostaFalsa::json(
        500,
        r#"{"error":"value too long for type character varying(100)"}"#,
    ));
    let Err(ErroCadastro::Api(erro)) = cadastrar().await else {
        panic!("o 500 que não é do e-mail");
    };
    assert!(matches!(erro, ErroApi::Servidor { status: 500, .. }));
    assert_eq!(erro.texto_do_servidor(), None);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_login_repetido_e_o_cadastro_fechado_voltam_com_o_texto_do_servidor() {
    let servidor = ServidorHttpFalso::subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(pasta.path(), &servidor);

    for (status, texto) in [
        (400, "Login já cadastrado!"),
        (400, "A senha deve ter entre 4 e 72 caracteres!"),
        (
            403,
            "O cadastro está fechado: peça a um administrador para criar sua conta.",
        ),
    ] {
        servidor.responder(RespostaFalsa::json(
            status,
            &serde_json::json!({ "error": texto }).to_string(),
        ));
        let resultado = nucleo
            .autenticacao()
            .cadastrar("Ana", "ana", "ana@exemplo.test", SENHA)
            .await;
        let Err(ErroCadastro::Api(erro)) = resultado else {
            panic!("a recusa {status}: {resultado:?}");
        };
        assert_eq!(erro.texto_do_servidor(), Some(texto));
    }
    assert!(nucleo.sessao().atual().is_none());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_cadastro_aberto_segue_o_servidor_e_sem_resposta_fica_a_mostra() {
    let servidor = ServidorHttpFalso::subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(pasta.path(), &servidor);
    let autenticacao = nucleo.autenticacao();

    servidor.responder(RespostaFalsa::json(200, &fixtures::ler("cadastro-fechado.json")));
    assert!(!autenticacao.cadastro_aberto().await, "fechado pelo administrador");
    servidor.responder(RespostaFalsa::json(200, r#"{"aberto":true}"#));
    assert!(autenticacao.cadastro_aberto().await);
    // O servidor de antes da rota (404), o nginx sem a API e a conexão que cai: à mostra.
    servidor.responder(RespostaFalsa::json(
        404,
        r#"{"error":"Rota GET:/api/cadastro não encontrada"}"#,
    ));
    assert!(autenticacao.cadastro_aberto().await);
    servidor.responder(RespostaFalsa::html(502, "<html>Bad Gateway</html>"));
    assert!(autenticacao.cadastro_aberto().await);
    servidor.responder(RespostaFalsa::fechar_sem_responder());
    assert!(autenticacao.cadastro_aberto().await);

    let pedidos = servidor.recebidas_em("GET", "/api/cadastro");
    assert_eq!(pedidos.len(), 5);
    assert!(pedidos.iter().all(|p| p.cabecalho("authorization").is_none()));
}
