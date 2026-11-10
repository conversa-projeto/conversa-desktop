//! Teste da 2.3 (`TODO.md`, FC-201, AUT-04): a cada sessão nova, o núcleo manda o computador no
//! `PATCH /dispositivo`, cortado nos limites das colunas e sem o `token_fcm`; no login e ao abrir o
//! app com a sessão guardada. Sem o `dispositivo_id`, nada vai; a falha não mexe na sessão.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_modelo::Segredo;
use conversa_modelo::dispositivo::DescricaoDoAparelho;
use conversa_modelo::sessao::Sessao;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, fixtures};
use serde_json::{Value, json};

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

const SENHA: &str = "senha-de-teste-que-nao-fica";
const TOKEN_DA_FIXTURE: &str =
    "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiI3IiwiaXNzIjoiY29udmVyc2EubG9naW4ifQ.YXNzaW5hdHVyYS1mYWxzYQ";
/// O `dispositivo.id` da *fixture* do login.
const DISPOSITIVO: i64 = 12;
/// Quanto esperar para dizer que uma requisição não veio.
const SEM_REQUISICAO: Duration = Duration::from_millis(300);

fn este_computador() -> DescricaoDoAparelho {
    DescricaoDoAparelho {
        nome: "PC-DA-ANA".into(),
        modelo: "Desktop".into(),
        versao_so: "10.0.22621".into(),
        plataforma: "Windows".into(),
    }
}

/// Um núcleo com o servidor falso, as preferências e o cofre na `pasta` (abrir de novo com a
/// mesma pasta é reabrir o app) e o `aparelho` no ciclo da sessão.
fn nucleo(pasta: &Path, servidor: &ServidorHttpFalso, aparelho: DescricaoDoAparelho) -> Nucleo {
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
            aparelho: Some(aparelho),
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

/// O login aceito pela *fixture* e o `PATCH /dispositivo` respondido com a linha (ou com
/// `status_do_patch`, se não for 200).
fn responder_login_e_dispositivo(servidor: &ServidorHttpFalso, status_do_patch: u16) {
    servidor.despachar(move |r| match (r.metodo.as_str(), r.caminho()) {
        ("POST", "/api/login") => Some(RespostaFalsa::json(200, &fixtures::ler("login.json"))),
        ("PATCH", "/api/dispositivo") if status_do_patch == 200 => Some(RespostaFalsa::json(
            200,
            r#"{"id":12,"nome":"PC-DA-ANA","modelo":"Desktop","versao_so":"10.0.22621","plataforma":"Windows","ativo":true}"#,
        )),
        ("PATCH", "/api/dispositivo") => Some(RespostaFalsa::json(
            status_do_patch,
            r#"{"error":"value too long for type character varying(15)"}"#,
        )),
        _ => None,
    });
}

/// Espera o `n`-ésimo `PATCH /dispositivo` e devolve o corpo dele.
async fn corpo_do_patch(servidor: &ServidorHttpFalso, n: usize) -> Value {
    let prazo = tokio::time::Instant::now() + Duration::from_secs(5);
    loop {
        let patches = servidor.recebidas_em("PATCH", "/api/dispositivo");
        if let Some(patch) = patches.get(n - 1) {
            assert_eq!(
                patch.cabecalho("authorization"),
                Some(format!("Bearer {TOKEN_DA_FIXTURE}").as_str()),
                "o PATCH vai com o token da sessão"
            );
            return serde_json::from_str(patch.corpo_texto().expect("corpo")).expect("JSON");
        }
        assert!(tokio::time::Instant::now() < prazo, "o PATCH {n} não chegou em 5 s");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_login_manda_o_computador_sem_o_token_fcm() {
    let servidor = ServidorHttpFalso::subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(pasta.path(), &servidor, este_computador());
    // Sem sessão, nada vai ao servidor.
    tokio::time::sleep(SEM_REQUISICAO).await;
    assert!(servidor.recebidas().is_empty(), "sem sessão, sem PATCH");

    responder_login_e_dispositivo(&servidor, 200);
    nucleo
        .autenticacao()
        .entrar("ana.souza", SENHA)
        .await
        .expect("login aceito");

    // O corpo inteiro: o id da sessão, os quatro campos e nada do `token_fcm`.
    let corpo = corpo_do_patch(&servidor, 1).await;
    assert_eq!(
        corpo,
        json!({
            "id": DISPOSITIVO,
            "nome": "PC-DA-ANA",
            "modelo": "Desktop",
            "versao_so": "10.0.22621",
            "plataforma": "Windows",
        })
    );
    // Um só: o token novo da mesma conta no mesmo dispositivo não conta como sessão nova.
    let sessao = nucleo.sessao().atual().expect("sessão");
    nucleo
        .sessao()
        .salvar(Sessao {
            token: Segredo::new("outro-token-da-mesma-conta"),
            ..sessao
        })
        .await;
    tokio::time::sleep(SEM_REQUISICAO).await;
    assert_eq!(servidor.recebidas_em("PATCH", "/api/dispositivo").len(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn abrir_com_a_sessao_guardada_manda_o_computador_sem_login() {
    let servidor = ServidorHttpFalso::subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    responder_login_e_dispositivo(&servidor, 200);
    {
        let primeiro = nucleo(pasta.path(), &servidor, este_computador());
        primeiro
            .autenticacao()
            .entrar("ana.souza", SENHA)
            .await
            .expect("login aceito");
        corpo_do_patch(&servidor, 1).await;
    }

    // Reabrir o app (a mesma pasta): a sessão volta e o computador vai de novo, sem o login.
    let _reaberto = nucleo(pasta.path(), &servidor, este_computador());
    let corpo = corpo_do_patch(&servidor, 2).await;
    assert_eq!(corpo["id"], json!(DISPOSITIVO));
    assert_eq!(
        servidor.recebidas_em("POST", "/api/login").len(),
        1,
        "sem login de novo"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn corta_nos_limites_das_colunas_e_nao_manda_o_vazio() {
    let servidor = ServidorHttpFalso::subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let aparelho = DescricaoDoAparelho {
        nome: format!("  {}  ", "Á".repeat(60)),
        modelo: "Desktop".into(),
        versao_so: "Windows 11 Pro 10.0.22621".into(),
        plataforma: "   ".into(),
    };
    let nucleo = nucleo(pasta.path(), &servidor, aparelho);
    responder_login_e_dispositivo(&servidor, 200);
    nucleo
        .autenticacao()
        .entrar("ana.souza", SENHA)
        .await
        .expect("login aceito");

    let corpo = corpo_do_patch(&servidor, 1).await;
    // 50 caracteres (não 50 bytes: o `varchar` do Postgres conta caracteres).
    assert_eq!(corpo["nome"], json!("Á".repeat(50)));
    // 15 caracteres, sem o espaço que sobrou no fim do corte.
    assert_eq!(corpo["versao_so"], json!("Windows 11 Pro"));
    // O vazio não vai (o servidor guardaria o vazio no lugar do que tem).
    assert!(corpo.get("plataforma").is_none(), "{corpo}");
    assert!(corpo.get("token_fcm").is_none(), "{corpo}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sem_o_dispositivo_na_resposta_do_login_nada_vai() {
    let servidor = ServidorHttpFalso::subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(pasta.path(), &servidor, este_computador());
    let mut login: Value = serde_json::from_str(&fixtures::ler("login.json")).expect("fixture");
    login.as_object_mut().expect("objeto").remove("dispositivo");
    let login = login.to_string();
    servidor.despachar(move |r| (r.caminho() == "/api/login").then(|| RespostaFalsa::json(200, &login)));

    let sessao = nucleo
        .autenticacao()
        .entrar("ana.souza", SENHA)
        .await
        .expect("login aceito");
    assert_eq!(sessao.dispositivo_id, None);
    tokio::time::sleep(SEM_REQUISICAO).await;
    assert!(servidor.recebidas_em("PATCH", "/api/dispositivo").is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_erro_do_patch_nao_mexe_na_sessao() {
    let servidor = ServidorHttpFalso::subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = nucleo(pasta.path(), &servidor, este_computador());
    responder_login_e_dispositivo(&servidor, 500);
    let sessao = nucleo
        .autenticacao()
        .entrar("ana.souza", SENHA)
        .await
        .expect("login aceito");

    corpo_do_patch(&servidor, 1).await;
    tokio::time::sleep(SEM_REQUISICAO).await;
    // A sessão segue, com o token nas requisições, e o PATCH não se repete sozinho.
    assert_eq!(nucleo.sessao().atual(), Some(sessao));
    assert_eq!(servidor.recebidas_em("PATCH", "/api/dispositivo").len(), 1);
    servidor.responder(RespostaFalsa::json(200, r#"["enviar"]"#));
    nucleo.api().minhas_permissoes().await.expect("permissões");
}
