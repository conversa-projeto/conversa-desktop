//! Teste da 2.2 (`TODO.md`, FC-200, AUT-01): o login guarda o token (cifrado), o dispositivo e o
//! login digitado; o app que reabre entra direto, sem a senha; a recusa não guarda nada. Os casos
//! do `AutenticacaoRepositorioTest.kt` do Kotlin que valem no desktop.
//!
//! O registro sem a senha está no `tests/login_registro.rs`, num binário só dele (a captura do
//! `tracing` pede isso: `conversa_testes::RegistroCapturado`).

use std::path::Path;
use std::sync::Arc;

use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::http::ConfigHttp;
use conversa_rede::{ErroApi, ServerConfig};
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, fixtures};

/// Cifrador de mentira: inverte bits (o arquivo não fica em texto puro).
struct CifradorFalso;

impl Cifrador for CifradorFalso {
    fn cifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        Ok(dados.iter().map(|b| b ^ 0x5A).collect())
    }

    fn decifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        self.cifrar(dados)
    }
}

/// Cifrador que demora, como um disco lento: a gravação do cofre leva um tempo.
struct CifradorLento;

impl Cifrador for CifradorLento {
    fn cifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        std::thread::sleep(std::time::Duration::from_millis(300));
        CifradorFalso.cifrar(dados)
    }

    fn decifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        CifradorFalso.decifrar(dados)
    }
}

const SENHA: &str = "senha-de-teste-que-nao-fica";
const TOKEN_DA_FIXTURE: &str =
    "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiI3IiwiaXNzIjoiY29udmVyc2EubG9naW4ifQ.YXNzaW5hdHVyYS1mYWxzYQ";

/// Um núcleo com o servidor falso, as preferências e o cofre na `pasta`: abrir de novo com a mesma
/// pasta é reabrir o app.
fn nucleo(pasta: &Path, servidor: &ServidorHttpFalso) -> Nucleo {
    let preferencias = Arc::new(PreferenciasStore::abrir(pasta.join("preferencias.json")).expect("preferências"));
    let sessao = Arc::new(SessaoStore::novo(pasta.join("sessao.dat"), CifradorFalso));
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            preferencias: Some(preferencias),
            sessao: Some(sessao),
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    if nucleo.servidor().atual().is_none() {
        let config = ServerConfig::a_partir_de(&servidor.url("/")).expect("endereço");
        nucleo.servidor().salvar(config).expect("servidor salvo");
    }
    nucleo
}

fn login_aceito() -> RespostaFalsa {
    RespostaFalsa::json(200, &fixtures::ler("login.json"))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn entrar_guarda_o_token_o_dispositivo_e_o_login_digitado() {
    let servidor = ServidorHttpFalso::subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(pasta.path(), &servidor);
    assert!(nucleo.sessao().atual().is_none(), "sem sessão, a tela de login");

    servidor.responder(login_aceito());
    let sessao = nucleo
        .autenticacao()
        .entrar("  Ana.Souza ", SENHA)
        .await
        .expect("login aceito");

    // O corpo: o login sem os espaços, a senha e, na primeira vez, sem o dispositivo.
    let login = servidor.recebidas_em("POST", "/api/login");
    assert_eq!(login.len(), 1);
    let corpo: serde_json::Value = serde_json::from_str(login[0].corpo_texto().expect("corpo")).expect("JSON");
    assert_eq!(corpo, serde_json::json!({"login": "Ana.Souza", "senha": SENHA}));

    // A sessão: a conta, o dispositivo devolvido e o token, que já vai nas requisições.
    assert_eq!((sessao.usuario_id, sessao.nome.as_str()), (7, "Ana Souza"));
    assert_eq!(sessao.dispositivo_id, Some(12));
    assert_eq!(nucleo.sessao().atual(), Some(sessao));
    servidor.responder(RespostaFalsa::json(200, r#"["enviar"]"#));
    nucleo.api().minhas_permissoes().await.expect("permissões");
    let depois = servidor.recebidas_em("GET", "/api/usuario/permissoes");
    assert_eq!(
        depois[0].cabecalho("authorization"),
        Some(format!("Bearer {TOKEN_DA_FIXTURE}").as_str())
    );

    // As preferências: o login digitado (para o campo) e o dispositivo da conta.
    assert_eq!(nucleo.autenticacao().ultimo_login().as_deref(), Some("Ana.Souza"));
    let preferencias = PreferenciasStore::abrir(pasta.path().join("preferencias.json")).expect("abre");
    assert_eq!(preferencias.ler().dispositivo_de("ana.souza"), Some(12));

    // Nada da senha no disco; o token, só cifrado.
    for arquivo in ["preferencias.json", "sessao.dat"] {
        let bruto = std::fs::read(pasta.path().join(arquivo)).expect("o arquivo existe");
        let texto = String::from_utf8_lossy(&bruto);
        assert!(!texto.contains(SENHA), "a senha no {arquivo}");
        assert!(!texto.contains(TOKEN_DA_FIXTURE), "o token em texto no {arquivo}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_proximo_login_reenvia_o_dispositivo_da_conta() {
    let servidor = ServidorHttpFalso::subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(pasta.path(), &servidor);
    servidor.responder(login_aceito());
    nucleo
        .autenticacao()
        .entrar("ana.souza", SENHA)
        .await
        .expect("primeiro");

    // Outro login da mesma conta (com outra caixa): o servidor reaproveita o dispositivo 12.
    servidor.responder(login_aceito());
    nucleo.autenticacao().entrar("Ana.Souza", SENHA).await.expect("segundo");
    let login = servidor.recebidas_em("POST", "/api/login");
    let corpo: serde_json::Value = serde_json::from_str(login[1].corpo_texto().expect("corpo")).expect("JSON");
    assert_eq!(corpo["dispositivo_id"], 12);
}

/// A correção da 2.5 (registro `2026-11-10-14`): a sessão só vale depois de gravada. A janela
/// mostra a conta assim que a sessão vale (2.4), e um fim logo depois do login não pode ser
/// desfeito por uma gravação atrasada.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn quem_ve_a_sessao_nova_ja_a_encontra_no_cofre() {
    let servidor = ServidorHttpFalso::subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let arquivo = pasta.path().join("sessao.dat");
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            sessao: Some(Arc::new(SessaoStore::novo(arquivo.clone(), CifradorLento))),
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    let config = ServerConfig::a_partir_de(&servidor.url("/")).expect("endereço");
    nucleo.servidor().salvar(config).expect("servidor salvo");

    let mut sessoes = nucleo.sessao().assinar();
    let vigia = tokio::spawn(async move {
        loop {
            if sessoes.borrow_and_update().is_some() {
                return arquivo.exists();
            }
            if sessoes.changed().await.is_err() {
                return false;
            }
        }
    });
    servidor.responder(login_aceito());
    nucleo
        .autenticacao()
        .entrar("ana.souza", SENHA)
        .await
        .expect("login aceito");
    assert!(
        vigia.await.expect("a vigia termina"),
        "a sessão valeu antes de o cofre ser gravado"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reabrir_o_app_entra_direto_sem_a_senha() {
    let servidor = ServidorHttpFalso::subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    {
        let primeiro = nucleo(pasta.path(), &servidor);
        servidor.responder(login_aceito());
        primeiro.autenticacao().entrar("ana.souza", SENHA).await.expect("login");
    } // "Sair do Conversa": o núcleo cai.

    let reaberto = nucleo(pasta.path(), &servidor);
    let sessao = reaberto.sessao().atual().expect("a sessão voltou do cofre");
    assert_eq!((sessao.usuario_id, sessao.dispositivo_id), (7, Some(12)));
    servidor.responder(RespostaFalsa::json(200, r#"["enviar"]"#));
    reaberto
        .api()
        .minhas_permissoes()
        .await
        .expect("permissões com o token guardado");
    let permissoes = servidor.recebidas_em("GET", "/api/usuario/permissoes");
    assert_eq!(
        permissoes[0].cabecalho("authorization"),
        Some(format!("Bearer {TOKEN_DA_FIXTURE}").as_str())
    );
    assert_eq!(
        servidor.recebidas_em("POST", "/api/login").len(),
        1,
        "sem login de novo"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_recusa_nao_guarda_nada() {
    let servidor = ServidorHttpFalso::subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(pasta.path(), &servidor);
    servidor.responder(RespostaFalsa::json(401, r#"{"error":"Senha incorreta!"}"#));
    let erro = nucleo
        .autenticacao()
        .entrar("ana.souza", "errada")
        .await
        .expect_err("recusado");
    // O 401 do login é o texto do servidor, e não a sessão que expirou.
    assert_eq!(erro.texto_do_servidor(), Some("Senha incorreta!"));
    assert!(nucleo.sessao().atual().is_none());
    assert!(!pasta.path().join("sessao.dat").exists(), "nenhuma sessão guardada");
    assert_eq!(nucleo.autenticacao().ultimo_login(), None);
}

/// ≈ K "login sem token é resposta inválida e não salva nada" (fecho da Etapa 2, 2.31): o 200 com o
/// token vazio ou sem ele não entra nem guarda nada.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_login_sem_o_token_nao_entra_nem_guarda_nada() {
    let servidor = ServidorHttpFalso::subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(pasta.path(), &servidor);
    servidor.responder(RespostaFalsa::json(200, r#"{"id":7,"nome":"Ana Souza","token":"  "}"#));
    servidor.responder(RespostaFalsa::json(200, r#"{"id":7,"nome":"Ana Souza"}"#));
    for caso in ["o token vazio", "sem o token"] {
        let erro = nucleo.autenticacao().entrar("ana.souza", SENHA).await.expect_err(caso);
        assert!(matches!(erro, ErroApi::RespostaInvalida { .. }), "{caso}: {erro:?}");
        assert!(nucleo.sessao().atual().is_none(), "{caso}: sem sessão");
        assert!(!pasta.path().join("sessao.dat").exists(), "{caso}: nada no cofre");
        assert_eq!(nucleo.autenticacao().ultimo_login(), None, "{caso}: o login não fica");
    }
    assert_eq!(servidor.recebidas_em("POST", "/api/login").len(), 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_limite_de_tentativas_pede_para_aguardar() {
    let servidor = ServidorHttpFalso::subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(pasta.path(), &servidor);
    // O nginx no limite de login (503 em HTML) e o 429 (doc 01 §2.1; S14).
    servidor.responder(RespostaFalsa::html(
        503,
        "<html>503 Service Temporarily Unavailable</html>",
    ));
    servidor.responder(RespostaFalsa::json(429, r#"{"error":"Muitas requisições"}"#));
    for _ in 0..2 {
        let erro = nucleo
            .autenticacao()
            .entrar("ana.souza", SENHA)
            .await
            .expect_err("no limite");
        assert_eq!(erro, ErroApi::MuitasTentativas);
    }
    assert!(nucleo.sessao().atual().is_none());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_sessao_ilegivel_conta_como_nenhuma() {
    let servidor = ServidorHttpFalso::subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    // O arquivo de outra conta do Windows (a DPAPI não decifra) ou estragado.
    std::fs::write(pasta.path().join("sessao.dat"), b"lixo que nao decifra").expect("grava");
    let nucleo = nucleo(pasta.path(), &servidor);
    assert!(nucleo.sessao().atual().is_none(), "a pessoa entra de novo");
}
