//! Teste da 1.13 (`TODO.md`, FC-105): trocar o servidor reconfigura o REST, o WebSocket e a mídia
//! sem reiniciar. O núcleo é um só, com o mesmo cliente HTTP: a requisição seguinte já vai para o
//! servidor novo, com o token, e quem assina o servidor (o WebSocket da 1.14, a mídia da Etapa 6)
//! recebe os endereços novos.

use std::time::Duration;

use conversa_dados::{ConfigDoNucleo, Nucleo, TrocaDeServidor};
use conversa_rede::http::ConfigHttp;
use conversa_rede::{ErroApi, ServerConfig, Token};
use conversa_sessao::PreferenciasStore;
use conversa_testes::{RespostaFalsa, ServidorHttpFalso};

fn config(texto: &str) -> ServerConfig {
    ServerConfig::a_partir_de(texto).expect("endereço válido")
}

fn nucleo() -> Nucleo {
    Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn trocar_o_servidor_reconfigura_rest_websocket_e_midia_sem_reiniciar() {
    let primeiro = ServidorHttpFalso::subir().await;
    let segundo = ServidorHttpFalso::subir().await;
    let nucleo = nucleo();
    nucleo.definir_token(Some(Token::new("tok-da-sessao")));

    // Sem servidor, nada sai.
    assert!(matches!(
        nucleo.api().minhas_permissoes().await,
        Err(ErroApi::ServidorNaoConfigurado)
    ));

    let mut assinatura = nucleo.servidor().assinar();
    assert_eq!(
        nucleo.servidor().salvar(config(&primeiro.url("/"))).ok(),
        Some(TrocaDeServidor::Primeiro)
    );
    primeiro.responder(RespostaFalsa::json(200, r#"["enviar"]"#));
    assert_eq!(
        nucleo.api().minhas_permissoes().await.expect("permissões"),
        vec!["enviar"]
    );
    assinatura.changed().await.expect("avisou");
    let ws_do_primeiro = assinatura.borrow_and_update().as_ref().map(|c| c.ws().to_string());
    assert_eq!(ws_do_primeiro, Some(format!("ws://127.0.0.1:{}/ws/", primeiro.porta())));

    // Troca: o mesmo núcleo, o mesmo cliente.
    let troca = nucleo.servidor().salvar(config(&segundo.url("/"))).ok();
    assert_eq!(
        troca,
        Some(TrocaDeServidor::Outro {
            anterior: config(&primeiro.url("/"))
        })
    );
    segundo.responder(RespostaFalsa::json(200, r#"["ligar"]"#));
    assert_eq!(
        nucleo.api().minhas_permissoes().await.expect("permissões"),
        vec!["ligar"]
    );

    // O REST foi para o segundo, com o token; o primeiro só recebeu a dele.
    let recebida = segundo.esperar(1).await;
    assert_eq!(recebida.caminho(), "/api/usuario/permissoes");
    assert_eq!(recebida.cabecalho("authorization"), Some("Bearer tok-da-sessao"));
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(primeiro.recebidas().len(), 1);

    // O WebSocket e a mídia: quem assina recebe os endereços do segundo.
    assinatura.changed().await.expect("avisou a troca");
    let agora = assinatura.borrow_and_update().clone().expect("há servidor");
    assert_eq!(
        agora.ws().to_string(),
        format!("ws://127.0.0.1:{}/ws/", segundo.porta())
    );
    assert_eq!(
        agora.webrtc().to_string(),
        format!("http://127.0.0.1:{}/webrtc/", segundo.porta())
    );
    assert_eq!(nucleo.servidor().atual(), Some(agora));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_endereco_salvo_volta_ao_montar_o_nucleo_de_novo() {
    let pasta = tempfile::tempdir().expect("pasta");
    let caminho = pasta.path().join("preferencias.json");
    let abrir = || std::sync::Arc::new(PreferenciasStore::abrir(caminho.clone()).expect("preferências"));
    let primeiro = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            preferencias: Some(abrir()),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    primeiro
        .servidor()
        .salvar(config("conversa.empresa.com"))
        .expect("salva");
    drop(primeiro);

    let segundo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            preferencias: Some(abrir()),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    assert_eq!(
        segundo.servidor().atual(),
        Some(config("https://conversa.empresa.com/"))
    );
}
