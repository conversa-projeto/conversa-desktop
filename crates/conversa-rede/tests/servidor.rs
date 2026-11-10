//! Testes da 1.13 (`TODO.md`, FC-105): o "Testar conexão" com o cliente do app.
//! - um servidor TLS de certificado autoassinado dá o certificado recusado (o guia do mkcert), e
//!   o *handshake* não termina;
//! - um endereço `http://` não é testado: nada sai;
//! - o `GET /recursos` lê o que o servidor tem, com o token.
//!
//! Com o servidor de desenvolvimento no ar, `cargo test -p conversa-rede --test servidor --
//! --ignored` confere o resultado "é o Conversa" de verdade, pela CA do mkcert.

mod comum;

use std::time::Duration;

use comum::autoassinado::ServidorAutoassinado;
use comum::{Cenario, TOKEN};
use conversa_rede::dto::RecursosDto;
use conversa_rede::http::{ClienteHttp, ConfigHttp};
use conversa_rede::tls::{MotivoDoCertificado, Tls};
use conversa_rede::{AvisoDeSessao, ResultadoDoTeste, ServerConfig, testar_servidor};
use conversa_testes::RespostaFalsa;

/// O cliente do app, sem servidor configurado e sem token (é a tela do primeiro uso).
fn cliente() -> ClienteHttp {
    ClienteHttp::novo(
        &Tls::do_sistema().expect("tls"),
        ConfigHttp {
            repetir_apos: Vec::new(),
            ..ConfigHttp::default()
        },
        || None,
        || None,
        AvisoDeSessao::new(),
    )
    .expect("cliente")
}

fn config(texto: &str) -> ServerConfig {
    ServerConfig::a_partir_de(texto).expect("endereço válido")
}

#[tokio::test]
async fn certificado_autoassinado_e_recusado_com_o_motivo() {
    let servidor = ServidorAutoassinado::subir().await;
    let resultado = testar_servidor(&cliente(), &config(&format!("127.0.0.1:{}", servidor.porta))).await;
    match resultado {
        ResultadoDoTeste::Certificado(recusa) => {
            assert_eq!(
                recusa.motivo,
                MotivoDoCertificado::AutoridadeDesconhecida,
                "{}",
                recusa.detalhe
            );
        }
        outro => panic!("esperava o certificado recusado, veio {outro:?}"),
    }
    assert_eq!(servidor.concluidos(), 0, "o handshake não pode terminar");
}

#[tokio::test]
async fn http_nao_e_testado_e_nada_sai() {
    let cenario = Cenario::novo().await;
    cenario.servidor.responder(RespostaFalsa::json(401, r#"{"error":"x"}"#));
    let resultado = testar_servidor(&cenario.http, &config(&cenario.servidor.url("/"))).await;
    assert_eq!(resultado, ResultadoDoTeste::SemTls);
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(cenario.servidor.recebidas().is_empty());
}

#[tokio::test]
async fn recursos_le_o_que_o_servidor_tem_com_o_token() {
    let cenario = Cenario::novo().await;
    cenario.servidor.responder(RespostaFalsa::json(
        200,
        r#"{"transcricao":true,"ia":false,"conhecimento":true}"#,
    ));
    let recursos = cenario.api.recursos().await.expect("recursos");
    assert_eq!(
        recursos,
        RecursosDto {
            transcricao: true,
            ia: false,
            conhecimento: true,
        }
    );
    let recebida = cenario.servidor.esperar(1).await;
    assert_eq!(recebida.metodo, "GET");
    assert_eq!(recebida.caminho(), "/api/recursos");
    assert_eq!(
        recebida.cabecalho("authorization"),
        Some(format!("Bearer {TOKEN}").as_str())
    );
}

/// O servidor de desenvolvimento (`docs/desenvolvimento/servidor-de-dev.md` §2). Só um GET sem
/// o token: não é um login e não cria dispositivo. `CONVERSA_SERVIDOR` troca o endereço (padrão
/// `https://localhost`).
#[tokio::test]
#[ignore = "precisa do servidor de desenvolvimento no ar e da CA do mkcert instalada"]
async fn o_servidor_de_desenvolvimento_e_o_conversa() {
    let endereco = std::env::var("CONVERSA_SERVIDOR").unwrap_or_else(|_| "https://localhost".into());
    let resultado = testar_servidor(&cliente(), &config(&endereco)).await;
    assert_eq!(resultado, ResultadoDoTeste::Conversa);
}
