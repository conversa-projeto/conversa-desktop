//! A `MidiaWebRtc` com o HTTP de verdade (TODO 6.3 e 6.4): o motor falso, mas o `GET /api/ice`, o
//! WHIP, o WHEP e o `DELETE` pelo `ClienteHttp` do app, contra o servidor HTTP falso, no relógio de
//! verdade (uma repetição do WHEP só com áudio: 0,8 s). O `GET /api/ice` vem antes de cada conexão,
//! com o token; o MediaMTX nunca recebe o token; o `DELETE` vai ao `Location` de cada sessão.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use conversa_rede::http::{ClienteHttp, ConfigHttp, Url};
use conversa_rede::tls::Tls;
use conversa_rede::{AvisoDeSessao, ConversaApi, Token};
use conversa_testes::{RequisicaoRecebida, RespostaFalsa, ServidorHttpFalso};
use conversa_webrtc::falsos::{Diario, MotorFalso};
use conversa_webrtc::{ClienteWhipWhep, ConfigDaMidia, MidiaAberta, MidiaWebRtc, PoliticaIce, TipoDeConexao, ice};

fn url(texto: &str) -> Url {
    Url::parse(texto).expect("URL")
}

const ICE: &str = r#"{"iceServers":[{"urls":["turn:h:3478?transport=udp"],"username":"1791:1","credential":"credencial-do-turn"}],"iceTransportPolicy":"relay"}"#;

fn mediamtx(whep_do_7: Arc<AtomicUsize>) -> impl Fn(&RequisicaoRecebida) -> Option<RespostaFalsa> + Send + Sync {
    move |r| match (r.metodo.as_str(), r.caminho()) {
        ("GET", "/api/ice") => Some(RespostaFalsa::json(200, ICE)),
        ("POST", "/webrtc/call-10-u-1/whip") => Some(
            RespostaFalsa::com_corpo(201, "application/sdp", b"v=0 resposta do whip".to_vec())
                .cabecalho("Location", "/call-10-u-1/whip/s1"),
        ),
        // O 7 ainda não publicou na primeira vez.
        ("POST", "/webrtc/call-10-u-7/whep") if whep_do_7.fetch_add(1, Ordering::SeqCst) == 0 => {
            Some(RespostaFalsa::vazia(404))
        }
        ("POST", "/webrtc/call-10-u-7/whep") => Some(
            RespostaFalsa::com_corpo(201, "application/sdp", b"v=0 resposta do whep".to_vec())
                .cabecalho("Location", "/call-10-u-7/whep/s2"),
        ),
        ("DELETE", _) => Some(RespostaFalsa::vazia(200)),
        _ => None,
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn publica_e_assina_pelo_http_com_o_ice_antes_de_cada_conexao_e_apaga_as_sessoes_ao_sair() {
    let servidor = ServidorHttpFalso::subir().await;
    let whep_do_7 = Arc::new(AtomicUsize::new(0));
    servidor.despachar(mediamtx(Arc::clone(&whep_do_7)));
    let api_base = url(&servidor.url("/api/"));
    let webrtc = url(&servidor.url("/webrtc/"));
    let http = ClienteHttp::novo(
        &Tls::do_sistema().expect("tls"),
        ConfigHttp {
            repetir_apos: Vec::new(),
            ..ConfigHttp::default()
        },
        move || Some(api_base.clone()),
        || Some(Token::new("tok-da-sessao")),
        AvisoDeSessao::new(),
    )
    .expect("cliente");
    let motor = Arc::new(MotorFalso::new(Diario::default(), true, false));
    let midia = MidiaWebRtc::new(
        Arc::clone(&motor) as _,
        Arc::new(ClienteWhipWhep::new(http.clone(), move || Some(webrtc.clone()))),
        Arc::new(ConversaApi::new(http)),
        tokio::runtime::Handle::current(),
        ConfigDaMidia::default(),
    );

    assert_eq!(midia.abrir_local(false).await, MidiaAberta::Audio);
    midia.publicar(10, 1).await.expect("publicou");
    midia
        .sincronizar(10, BTreeSet::from([7]), false)
        .await
        .expect("sincronizou");
    let mut trilhas = midia.trilhas();
    tokio::time::timeout(
        Duration::from_secs(5),
        trilhas.wait_for(|t| t.remotos.get(&7).is_some_and(|r| r.conectado)),
    )
    .await
    .expect("o 7 conectou em 5 s")
    .expect("trilhas");
    midia.apagar_os_recursos();
    midia.encerrar();
    servidor.esperar(7).await;

    let pedidos: Vec<(String, String, Option<String>)> = servidor
        .recebidas()
        .iter()
        .map(|r| {
            (
                r.metodo.clone(),
                r.caminho().to_owned(),
                r.cabecalho("authorization").map(str::to_owned),
            )
        })
        .collect();
    let bearer = Some("Bearer tok-da-sessao".to_owned());
    let mut esperados = vec![
        ("GET".to_owned(), "/api/ice".to_owned(), bearer.clone()),
        ("POST".to_owned(), "/webrtc/call-10-u-1/whip".to_owned(), None),
        ("GET".to_owned(), "/api/ice".to_owned(), bearer),
        ("POST".to_owned(), "/webrtc/call-10-u-7/whep".to_owned(), None),
        ("POST".to_owned(), "/webrtc/call-10-u-7/whep".to_owned(), None),
    ];
    assert_eq!(pedidos[..5], esperados[..]);
    // Os dois DELETEs saem juntos, em qualquer ordem; cada um no `Location` da sua sessão.
    let mut deletes = pedidos[5..].to_vec();
    deletes.sort();
    esperados = vec![
        ("DELETE".to_owned(), "/webrtc/call-10-u-1/whip/s1".to_owned(), None),
        ("DELETE".to_owned(), "/webrtc/call-10-u-7/whep/s2".to_owned(), None),
    ];
    assert_eq!(deletes, esperados);

    // O ICE do servidor chegou à conexão, com o `relay`.
    let assinatura = &motor.conexoes_de("assinatura de 7")[0];
    assert_eq!(assinatura.tipo, TipoDeConexao::Assinatura { video: false });
    assert_eq!(ice::configuracao(&assinatura.ice).1, PoliticaIce::SoRelay);
    assert_eq!(assinatura.resposta().as_deref(), Some("v=0 resposta do whep"));
    // A oferta foi como `application/sdp`, inteira.
    let whip = &servidor.recebidas_em("POST", "/webrtc/call-10-u-1/whip")[0];
    assert_eq!(whip.corpo_texto(), Some("v=0 oferta da publicação"));
}
