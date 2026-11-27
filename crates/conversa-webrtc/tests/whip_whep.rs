//! O cliente WHIP/WHEP e o `GET /api/ice` (TODO 6.3 e 6.4, FC-702, FC-703): o porte do
//! `WhipWhepTest.kt` contra o servidor HTTP falso do `conversa-testes`, com o `ClienteHttp` de
//! verdade (o do app). Os testes de SDP e de codec do mesmo arquivo do Kotlin estão no `src/sdp.rs`;
//! o do `Location`, no `src/whip.rs`.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use conversa_rede::http::{ClienteHttp, ConfigHttp, Url};
use conversa_rede::tls::Tls;
use conversa_rede::{AvisoDeSessao, ConversaApi, Token};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso};
use conversa_webrtc::{ClienteWhipWhep, FalhaWhip, FonteDoIce, caminho_stream};

struct Cenario {
    servidor: ServidorHttpFalso,
    base: Arc<Mutex<Option<Url>>>,
    whip: ClienteWhipWhep,
    api: ConversaApi,
}

fn url(texto: &str) -> Url {
    Url::parse(texto).expect("URL")
}

impl Cenario {
    async fn novo() -> Self {
        let servidor = ServidorHttpFalso::subir().await;
        let api_base = url(&servidor.url("/api/"));
        let base = Arc::new(Mutex::new(Some(url(&servidor.url("/webrtc/")))));
        let http = ClienteHttp::novo(
            &Tls::do_sistema().expect("tls"),
            ConfigHttp {
                leitura: Duration::from_secs(2),
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            move || Some(api_base.clone()),
            || Some(Token::new("tok-da-sessao")),
            AvisoDeSessao::new(),
        )
        .expect("cliente");
        let whip = {
            let base = Arc::clone(&base);
            ClienteWhipWhep::new(http.clone(), move || {
                base.lock().unwrap_or_else(PoisonError::into_inner).clone()
            })
        };
        Self {
            servidor,
            base,
            whip,
            api: ConversaApi::new(http),
        }
    }
}

#[tokio::test]
async fn publicar_manda_a_oferta_como_application_sdp_no_caminho_do_stream_e_devolve_a_resposta_e_a_sessao() {
    let c = Cenario::novo().await;
    c.servidor.responder(
        RespostaFalsa::com_corpo(201, "application/sdp", b"v=0 resposta".to_vec())
            .cabecalho("Location", "/call-10-u-7/whip/abc"),
    );

    let sessao = c
        .whip
        .publicar(&caminho_stream(10, 7), "v=0 oferta")
        .await
        .expect("publicou");

    let pedido = c.servidor.esperar(1).await;
    assert_eq!(pedido.metodo, "POST");
    assert_eq!(pedido.caminho(), "/webrtc/call-10-u-7/whip");
    assert!(
        pedido
            .cabecalho("content-type")
            .is_some_and(|t| t.starts_with("application/sdp"))
    );
    assert_eq!(pedido.corpo_texto(), Some("v=0 oferta"));
    // Sem Bearer: o token só vai para a API.
    assert_eq!(pedido.cabecalho("authorization"), None);
    assert_eq!(sessao.resposta, "v=0 resposta");
    // O MediaMTX responde a partir da raiz dele; atrás do nginx a raiz é /webrtc/.
    assert_eq!(
        sessao.recurso.as_ref().map(Url::path),
        Some("/webrtc/call-10-u-7/whip/abc")
    );
}

#[tokio::test]
async fn assinar_com_404_vira_stream_ausente_e_outras_recusas_viram_recusa() {
    let c = Cenario::novo().await;
    c.servidor.responder(RespostaFalsa::vazia(404));
    c.servidor.responder(RespostaFalsa::vazia(406));

    let ausente = c.whip.assinar(&caminho_stream(10, 8), "oferta").await;
    let recusa = c.whip.assinar(&caminho_stream(10, 8), "oferta").await;

    assert_eq!(ausente, Err(FalhaWhip::StreamAusente));
    assert_eq!(recusa, Err(FalhaWhip::Recusa(406)));
    let pedido = c.servidor.esperar(1).await;
    assert_eq!(pedido.caminho(), "/webrtc/call-10-u-8/whep");
    assert_eq!(pedido.cabecalho("authorization"), None);
}

#[tokio::test]
async fn encerrar_faz_delete_na_sessao_e_ignora_falha() {
    let c = Cenario::novo().await;
    c.servidor.responder(RespostaFalsa::vazia(200));
    let recurso = url(&c.servidor.url("/webrtc/call-10-u-7/whip/abc"));

    c.whip.encerrar(recurso.clone()).await;
    let pedido = c.servidor.esperar(1).await;
    // Com o servidor fora do ar, o DELETE falha calado.
    drop(c.servidor);
    c.whip.encerrar(recurso).await;

    assert_eq!(pedido.metodo, "DELETE");
    assert_eq!(pedido.caminho(), "/webrtc/call-10-u-7/whip/abc");
    assert_eq!(pedido.cabecalho("authorization"), None);
}

/// Não está no Kotlin: sem servidor configurado, nada sai; trocar o servidor vale no pedido seguinte.
#[tokio::test]
async fn sem_servidor_nada_sai_e_a_base_e_lida_a_cada_pedido() {
    let c = Cenario::novo().await;
    *c.base.lock().unwrap_or_else(PoisonError::into_inner) = None;

    assert_eq!(
        c.whip.publicar("call-1-u-2", "oferta").await,
        Err(FalhaWhip::SemServidor)
    );

    let outro = ServidorHttpFalso::subir().await;
    outro.responder(RespostaFalsa::com_corpo(201, "application/sdp", b"v=0".to_vec()));
    *c.base.lock().unwrap_or_else(PoisonError::into_inner) = Some(url(&outro.url("/webrtc/")));
    let sessao = c.whip.publicar("call-1-u-2", "oferta").await.expect("publicou");

    // Sem `Location`, não há o que apagar depois.
    assert_eq!(sessao.recurso, None);
    assert_eq!(outro.esperar(1).await.caminho(), "/webrtc/call-1-u-2/whip");
    assert!(c.servidor.recebidas().is_empty());
}

/// O `GET /api/ice` (TODO 6.3): com o token (é rota da API), em camelCase, com o `urls` em lista ou
/// em texto e a política do servidor.
#[tokio::test]
async fn o_ice_vem_da_api_com_o_token_com_as_urls_e_a_politica() {
    let c = Cenario::novo().await;
    c.servidor.responder(RespostaFalsa::json(
        200,
        r#"{"iceServers":[{"urls":["turn:h:3478?transport=udp","turn:h:3478?transport=tcp"],"username":"1791:7","credential":"c"},{"urls":"turns:h:443?transport=tcp"}],"iceTransportPolicy":"relay"}"#,
    ));

    let ice = c.api.buscar().await;

    let pedido = c.servidor.esperar(1).await;
    assert_eq!((pedido.metodo.as_str(), pedido.caminho()), ("GET", "/api/ice"));
    assert_eq!(pedido.cabecalho("authorization"), Some("Bearer tok-da-sessao"));
    assert!(ice.somente_relay);
    let urls: Vec<Vec<String>> = ice.servidores.iter().map(|s| s.urls.clone()).collect();
    assert_eq!(
        urls,
        [
            vec![
                "turn:h:3478?transport=udp".to_owned(),
                "turn:h:3478?transport=tcp".to_owned()
            ],
            vec!["turns:h:443?transport=tcp".to_owned()]
        ]
    );
    assert_eq!(ice.servidores[0].usuario.as_deref(), Some("1791:7"));
    assert_eq!(ice.servidores[0].credencial.as_ref().map(|s| s.valor()), Some("c"));
}

/// Como o Kotlin: sem o `GET /api/ice`, a conexão segue sem TURN (e sem forçar o `relay`).
#[tokio::test]
async fn sem_o_ice_segue_sem_turn() {
    let c = Cenario::novo().await;
    c.servidor.responder(RespostaFalsa::json(500, r#"{"error":"falhou"}"#));

    let ice = c.api.buscar().await;

    assert!(ice.servidores.is_empty());
    assert!(!ice.somente_relay);
}
