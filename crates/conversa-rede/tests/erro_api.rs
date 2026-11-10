//! Testes da 1.9 (`TODO.md`, FC-109; porte de K `ErroApiTest.kt` e do 401 de `RedeTest.kt`): a
//! `ConversaApi` contra o servidor HTTP falso, com cada resposta do servidor e do nginx virando o
//! seu `ErroApi`, e o aviso de sessão expirada (o socket fecha antes de o erro voltar; um aviso por
//! token; o login e as rotas públicas nunca avisam).

mod comum;

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use comum::{Cenario, login};
use conversa_rede::dto::CadastroRequisicao;
use conversa_rede::{ErroApi, SessaoExpirada, Token};
use conversa_testes::{RegistroCapturado, RespostaFalsa};

const VENCIDO: &str = r#"{"error":"Token inválido ou expirado"}"#;

fn sessao_expirada() -> ErroApi {
    ErroApi::SessaoExpirada {
        detalhe: Some("Token inválido ou expirado".into()),
    }
}

#[tokio::test]
async fn o_401_com_o_token_avisa_a_sessao_expirada_antes_de_o_erro_voltar() {
    let c = Cenario::novo().await;
    let mut avisos = c.sessao.assinar();
    let socket_fechado = Arc::new(Mutex::new(0));
    {
        let socket_fechado = Arc::clone(&socket_fechado);
        c.sessao
            .antes_de_tudo(move || *socket_fechado.lock().unwrap_or_else(PoisonError::into_inner) += 1);
    }
    let fechados = || *socket_fechado.lock().unwrap_or_else(PoisonError::into_inner);
    for _ in 0..3 {
        c.servidor.responder(RespostaFalsa::json(401, VENCIDO));
    }

    let erro = c.api.minhas_permissoes().await.expect_err("401");

    assert_eq!(fechados(), 1, "o socket fecha antes de o erro voltar a quem chamou");
    assert_eq!(erro, sessao_expirada());
    assert_eq!(
        avisos.try_recv().ok(),
        Some(SessaoExpirada {
            detalhe: Some("Token inválido ou expirado".into())
        })
    );

    // Outro 401 do mesmo token (uma requisição em paralelo): o erro, mas sem outro aviso.
    assert_eq!(c.api.minhas_permissoes().await, Err(sessao_expirada()));
    assert_eq!(fechados(), 1);
    assert!(avisos.try_recv().is_err(), "um aviso por token");

    // Entrou de novo e o token novo venceu: avisa de novo.
    c.trocar_token(Some(Token::new("tok-do-login-novo")));
    assert_eq!(c.api.minhas_permissoes().await, Err(sessao_expirada()));
    assert_eq!(fechados(), 2);
    assert!(avisos.try_recv().is_ok());
}

#[tokio::test]
async fn o_401_de_um_token_ja_trocado_nao_derruba_a_sessao_nova() {
    let c = Cenario::novo().await;
    let mut avisos = c.sessao.assinar();
    // O 401 do token velho chega devagar; no meio, a pessoa entrou de novo.
    c.servidor
        .responder(RespostaFalsa::json(401, VENCIDO).com_atraso(Duration::from_millis(300)));

    let (erro, ()) = tokio::join!(c.api.minhas_permissoes(), async {
        c.servidor.esperar(1).await;
        c.trocar_token(Some(Token::new("tok-do-login-novo")));
    });

    assert_eq!(erro, Err(sessao_expirada()));
    assert!(avisos.try_recv().is_err(), "a sessão nova continua");
}

#[tokio::test]
async fn sem_sessao_o_401_nao_avisa() {
    let c = Cenario::novo().await;
    let mut avisos = c.sessao.assinar();
    c.trocar_token(None);
    c.servidor
        .responder(RespostaFalsa::json(401, r#"{"error":"Token não informado"}"#));

    let erro = c.api.minhas_permissoes().await.expect_err("401");

    assert_eq!(
        erro,
        ErroApi::SessaoExpirada {
            detalhe: Some("Token não informado".into())
        }
    );
    assert!(avisos.try_recv().is_err());
}

#[tokio::test]
async fn o_401_do_login_e_a_senha_errada_e_nao_avisa() {
    let c = Cenario::novo().await;
    let mut avisos = c.sessao.assinar();
    c.servidor
        .responder(RespostaFalsa::json(401, r#"{"error":"Senha incorreta!"}"#));

    let erro = c.api.login(&login("x")).await.expect_err("senha errada");

    assert_eq!(
        erro,
        ErroApi::Servidor {
            status: 401,
            detalhe: "Senha incorreta!".into()
        }
    );
    assert_eq!(erro.texto_do_servidor(), Some("Senha incorreta!"));
    assert!(avisos.try_recv().is_err(), "o login é público: nunca avisa");
}

#[tokio::test]
async fn o_nginx_sem_a_api_e_o_limite_do_login() {
    let c = Cenario::novo().await;
    c.servidor
        .responder(RespostaFalsa::html(502, "<html><body>502 Bad Gateway</body></html>"));
    c.servidor.responder(RespostaFalsa::html(
        503,
        "<html>503 Service Temporarily Unavailable</html>",
    ));
    c.servidor.responder(RespostaFalsa::html(503, "<html>503</html>"));
    c.servidor.responder(RespostaFalsa::json(429, r#"{"error":"Calma"}"#));

    assert_eq!(
        c.api.minhas_permissoes().await,
        Err(ErroApi::ServidorIndisponivel { status: Some(502) })
    );
    assert_eq!(c.api.login(&login("x")).await, Err(ErroApi::MuitasTentativas));
    assert_eq!(
        c.api.cadastro().await,
        Err(ErroApi::ServidorIndisponivel { status: Some(503) }),
        "o 503 em HTML fora do login é o serviço fora"
    );
    assert_eq!(c.api.minhas_permissoes().await, Err(ErroApi::MuitasTentativas));
}

#[tokio::test]
async fn os_textos_do_servidor_para_a_pessoa() {
    let c = Cenario::novo().await;
    c.servidor.responder(RespostaFalsa::json(
        403,
        r#"{"error":"Você não tem permissão para: enviar imagens."}"#,
    ));
    c.servidor
        .responder(RespostaFalsa::json(400, r#"{"error":"Login já cadastrado!"}"#));

    let erro = c.api.minhas_permissoes().await.expect_err("403");
    assert_eq!(
        erro.texto_do_servidor(),
        Some("Você não tem permissão para: enviar imagens.")
    );

    let cadastro = CadastroRequisicao {
        nome: "Ana".into(),
        login: "ana".into(),
        email: "ana@x.com".into(),
        senha: "x".into(),
        telefone: None,
    };
    let erro = c.api.cadastrar(&cadastro).await.expect_err("400");
    assert_eq!(erro.texto_do_servidor(), Some("Login já cadastrado!"));
}

#[tokio::test]
async fn o_erro_cru_do_banco_vai_ao_registro_sem_os_valores_e_nao_a_tela() {
    let c = Cenario::novo().await;
    let (registro, _guarda) = RegistroCapturado::instalar();
    c.servidor.responder(RespostaFalsa::json(
        500,
        r#"{"error":"invalid input syntax for type integer: \"o segredo da reunião\""}"#,
    ));
    c.servidor.responder(RespostaFalsa::json(
        400,
        r#"{"error":"Campo \"conversa\" é obrigatório e não foi informado!"}"#,
    ));

    let erro = c.api.minhas_permissoes().await.expect_err("500");
    assert!(matches!(erro, ErroApi::Servidor { status: 500, .. }), "{erro:?}");
    assert_eq!(erro.texto_do_servidor(), None, "o 500 não vai para a tela");
    let erro = c.api.minhas_permissoes().await.expect_err("400");
    assert_eq!(
        erro.texto_do_servidor(),
        None,
        "a validação de esquema não vai para a tela"
    );

    let linhas = registro.com("erro da API");
    assert_eq!(linhas.len(), 2, "{linhas:#?}");
    assert!(linhas[0].starts_with("WARN "), "{linhas:#?}");
    assert!(
        linhas[0].contains(r#"Servidor 500: invalid input syntax for type integer: "…""#),
        "{linhas:#?}"
    );
    assert!(linhas[1].contains("Servidor 400: Campo"), "{linhas:#?}");
    let todas = registro.linhas();
    assert!(
        todas.iter().all(|linha| !linha.contains("segredo")),
        "o valor no registro: {todas:#?}"
    );
}

#[tokio::test]
async fn os_textos_da_pessoa_nao_vao_ao_registro_de_novo() {
    let c = Cenario::novo().await;
    let (registro, _guarda) = RegistroCapturado::instalar();
    c.servidor
        .responder(RespostaFalsa::json(401, r#"{"error":"Senha incorreta!"}"#));

    let _ = c.api.login(&login("x")).await;

    assert!(registro.com("erro da API").is_empty(), "{:#?}", registro.linhas());
}

#[tokio::test]
async fn sem_resposta_e_sem_servidor() {
    let c = Cenario::novo().await;
    c.servidor
        .responder(RespostaFalsa::json(200, "[]").com_atraso(Duration::from_secs(3)));

    assert!(
        matches!(c.api.minhas_permissoes().await, Err(ErroApi::SemConexao { .. })),
        "o prazo é sem conexão"
    );

    c.trocar_servidor(None);
    assert_eq!(c.api.minhas_permissoes().await, Err(ErroApi::ServidorNaoConfigurado));
}

#[tokio::test]
async fn resposta_que_o_app_nao_entende() {
    let c = Cenario::novo().await;
    c.servidor.responder(RespostaFalsa::json(200, r#"{"nao":"lista"}"#));
    c.servidor
        .responder(RespostaFalsa::json(200, r#"{"id":7,"nome":"Ana","token":""}"#));

    assert!(matches!(
        c.api.minhas_permissoes().await,
        Err(ErroApi::RespostaInvalida { .. })
    ));
    assert_eq!(
        c.api.login(&login("x")).await,
        Err(ErroApi::RespostaInvalida {
            motivo: "o login veio sem o token".into()
        })
    );
}
