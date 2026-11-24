//! Teste da 8.18 e da 8.19 (`TODO.md`, FC-815, FC-817): o `AdministracaoRepositorio` com o
//! servidor falso (nenhuma conta de verdade muda).
//!
//! - as pessoas vêm do `GET /permissoes`, com o "Usuário desde", a marca de bot e o espaço;
//! - o "Novo usuário" vai no `PUT /usuario/novo` sem a lista de permissões (o padrão do servidor):
//!   a pessoa com login, e-mail e senha; o bot só com as instruções; a recusa volta com o texto do
//!   servidor;
//! - o ramal da pessoa vem do `GET /sip/usuario?usuario_id=` (o `{}` é "sem ramal"), vai no `PUT`
//!   com as senhas vazias `null` (mantêm as salvas) e sai no `DELETE`; a resposta do `PUT` sem
//!   ramal é inválida.

use std::path::Path;
use std::sync::Arc;

use conversa_dados::{AdministracaoRepositorio, ConfigDoNucleo, Nucleo};
use conversa_modelo::Segredo;
use conversa_modelo::administracao::{NovoUsuario, RamalNoFormulario};
use conversa_modelo::sessao::Sessao;
use conversa_rede::http::ConfigHttp;
use conversa_rede::{ErroApi, ServerConfig};
use conversa_sessao::{Cifrador, ErroCifra, SessaoStore};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, fixtures, sincronizacao_vazia};

const EU: i64 = 7;
const LOGIN_REPETIDO: &str = "Login já cadastrado!";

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

/// O servidor falso: as pessoas da *fixture*; o `PUT /usuario/novo` que recusa o login "repetido";
/// o ramal só da pessoa 8 (a 9 recebe o `{}`, também no `PUT`, como uma resposta quebrada).
async fn subir() -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    let pessoas = fixtures::ler("permissoes-uso.json");
    let ramal = fixtures::ler("sip-usuario.json");
    let criado = fixtures::ler("usuario-novo.json");
    http.despachar(move |r| match (r.metodo.as_str(), r.caminho()) {
        ("GET", "/api/permissoes") => Some(RespostaFalsa::json(200, &pessoas)),
        ("PUT", "/api/usuario/novo") => {
            let corpo: serde_json::Value = serde_json::from_str(r.corpo_texto().unwrap_or("{}")).ok()?;
            if corpo["login"] == "repetido" {
                return Some(RespostaFalsa::json(
                    400,
                    &serde_json::json!({ "error": LOGIN_REPETIDO }).to_string(),
                ));
            }
            if corpo["bot"] == true {
                return Some(RespostaFalsa::json(
                    200,
                    r#"{"id":42,"nome":"Assistente","login":null,"bot":true}"#,
                ));
            }
            Some(RespostaFalsa::json(200, &criado))
        }
        ("GET", "/api/sip/usuario") => Some(if r.parametro("usuario_id").as_deref() == Some("8") {
            RespostaFalsa::json(200, &ramal)
        } else {
            RespostaFalsa::json(200, "{}")
        }),
        ("PUT", "/api/sip/usuario") => {
            let corpo: serde_json::Value = serde_json::from_str(r.corpo_texto().unwrap_or("{}")).ok()?;
            Some(if corpo["usuario_id"] == 8 {
                RespostaFalsa::json(200, &ramal)
            } else {
                RespostaFalsa::json(200, "{}")
            })
        }
        ("DELETE", "/api/sip/usuario") => Some(RespostaFalsa::json(200, "{}")),
        _ => sincronizacao_vazia(r),
    });
    http
}

fn sessao() -> Sessao {
    Sessao {
        token: Segredo::new("tok-da-administracao".to_owned()),
        usuario_id: EU,
        nome: "Ana Souza".into(),
        email: Some("ana@exemplo.test".into()),
        telefone: None,
        avatar_identificador: None,
        dispositivo_id: Some(12),
    }
}

/// O núcleo com o servidor falso, o cofre na `pasta` e a sessão da Ana; a administração dele.
async fn administracao(http: &ServidorHttpFalso, pasta: &Path) -> (Nucleo, AdministracaoRepositorio) {
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            sessao: Some(Arc::new(SessaoStore::novo(pasta.join("sessao.dat"), CifradorFalso))),
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    nucleo
        .servidor()
        .salvar(ServerConfig::a_partir_de(&http.url("/")).expect("endereço"))
        .expect("servidor salvo");
    nucleo.sessao().salvar(sessao()).await;
    let administracao = AdministracaoRepositorio::new(nucleo.api().clone());
    (nucleo, administracao)
}

/// Os corpos dos pedidos `metodo caminho`, na ordem.
fn corpos(http: &ServidorHttpFalso, metodo: &str, caminho: &str) -> Vec<serde_json::Value> {
    http.recebidas_em(metodo, caminho)
        .into_iter()
        .map(|r| serde_json::from_str(r.corpo_texto().unwrap_or("null")).expect("corpo JSON"))
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn as_pessoas_vem_do_get_permissoes_com_o_bot_e_o_espaco() {
    let http = subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let (_nucleo, administracao) = administracao(&http, pasta.path()).await;

    let pessoas = administracao.pessoas().await.expect("as pessoas");
    let nomes: Vec<_> = pessoas
        .usuarios
        .iter()
        .map(|u| (u.id, u.nome.as_str(), u.bot))
        .collect();
    assert_eq!(nomes, [(7, "Ana Souza", false), (40, "Assistente", true)]);
    assert!(pessoas.usuarios[0].criado_em.is_some());
    assert!((pessoas.usuarios[0].espaco - 1_048_576.5).abs() < f64::EPSILON);
    assert_eq!(http.recebidas_em("GET", "/api/permissoes").len(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_usuario_novo_vai_sem_a_lista_de_permissoes_e_a_recusa_volta_com_o_texto() {
    let http = subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let (_nucleo, administracao) = administracao(&http, pasta.path()).await;

    let pessoa = NovoUsuario {
        nome: " Carla Dias ".into(),
        login: "carla".into(),
        email: "carla@exemplo.test".into(),
        senha: "1234".into(),
        ..NovoUsuario::default()
    };
    let criada = administracao.criar(&pessoa).await.expect("a pessoa criada");
    assert_eq!(
        (criada.id, criada.login.as_deref(), criada.bot),
        (41, Some("carla"), false)
    );

    let bot = NovoUsuario {
        nome: "Assistente".into(),
        bot: true,
        instrucoes: "Responde com educação.".into(),
        ..NovoUsuario::default()
    };
    let criado = administracao.criar(&bot).await.expect("o bot criado");
    assert_eq!((criado.id, criado.login, criado.bot), (42, None, true));

    let repetido = NovoUsuario {
        login: "repetido".into(),
        ..pessoa
    };
    let erro = administracao.criar(&repetido).await.expect_err("o login repetido");
    assert_eq!(erro.texto_do_servidor(), Some(LOGIN_REPETIDO));

    assert_eq!(
        corpos(&http, "PUT", "/api/usuario/novo")[..2],
        [
            serde_json::json!({
                "nome": "Carla Dias", "login": "carla", "email": "carla@exemplo.test", "senha": "1234"
            }),
            serde_json::json!({ "nome": "Assistente", "bot": true, "instrucoes": "Responde com educação." }),
        ]
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_ramal_vem_sem_as_senhas_e_o_vazio_e_sem_ramal() {
    let http = subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let (_nucleo, administracao) = administracao(&http, pasta.path()).await;

    let ramal = administracao.ramal(8).await.expect("o ramal").expect("a 8 tem ramal");
    assert_eq!(ramal.sip_user.as_deref(), Some("1001"));
    assert!(ramal.tem_senha && ramal.tem_senha_turn);
    assert_eq!(
        administracao.ramal(9).await.expect("o ramal"),
        None,
        "o {{}} é sem ramal"
    );
    let pedidos: Vec<_> = http
        .recebidas_em("GET", "/api/sip/usuario")
        .into_iter()
        .map(|r| r.parametro("usuario_id"))
        .collect();
    assert_eq!(pedidos, [Some("8".to_owned()), Some("9".to_owned())]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn salvar_o_ramal_manda_as_senhas_vazias_nulas_e_excluir_apaga() {
    let http = subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let (_nucleo, administracao) = administracao(&http, pasta.path()).await;

    let formulario = RamalNoFormulario {
        sip_user: "1001".into(),
        domain: "pbx.test".into(),
        ws_server: "wss://pbx.test:8089/ws".into(),
        turn_server: "turns:pbx.test:443".into(),
        turn_user: "webrtc".into(),
        turn_password: "nova-do-turn".into(),
        ..RamalNoFormulario::default()
    };
    let salvo = administracao.salvar_ramal(8, &formulario).await.expect("o ramal salvo");
    assert!(salvo.tem_ramal() && salvo.tem_senha);
    assert_eq!(
        corpos(&http, "PUT", "/api/sip/usuario"),
        [serde_json::json!({
            "usuario_id": 8, "sip_user": "1001", "sip_password": null, "domain": "pbx.test",
            "ws_server": "wss://pbx.test:8089/ws", "auth_user": null, "display_name": null,
            "turn_server": "turns:pbx.test:443", "turn_user": "webrtc", "turn_password": "nova-do-turn",
            "ativo": true
        })]
    );

    // A resposta sem ramal: inválida (o "O ramal não foi salvo." do web).
    let erro = administracao
        .salvar_ramal(9, &formulario)
        .await
        .expect_err("a resposta vazia");
    assert!(matches!(erro, ErroApi::RespostaInvalida { .. }), "{erro:?}");

    administracao.excluir_ramal(8).await.expect("o ramal excluído");
    let excluidos: Vec<_> = http
        .recebidas_em("DELETE", "/api/sip/usuario")
        .into_iter()
        .map(|r| r.parametro("usuario_id"))
        .collect();
    assert_eq!(excluidos, [Some("8".to_owned())]);
}
