//! O certificado de rede local fixado pela impressão (registro `2026-11-28-60`), com servidores
//! TLS de verdade em `127.0.0.1` e o certificado autoassinado gerado na hora, pelo TLS do app
//! ([`Tls::com_certificado_local`]) e pelo verificador do sistema de verdade:
//! - o "Testar conexão", o REST (o mesmo `ClienteHttp` do WHIP/WHEP e dos anexos) e o WebSocket
//!   aceitam o desconhecido no host local e guardam a impressão; a mesma impressão passa;
//! - outro certificado no mesmo host é recusado com o [`MotivoDoCertificado::CertificadoLocalMudou`],
//!   e o "Esquecer" volta ao começo;
//! - num host público, o desconhecido é recusado com a impressão que a tela pergunta ("Confiar
//!   neste certificado?"); o "Cancelar" deixa recusado, e o "Confiar" fixa e aceita.
//!
//! As regras uma a uma (o vencido, as outras recusas do sistema, os hosts) estão nos testes do
//! `src/certificado_local.rs`.

mod comum;

use std::sync::Arc;

use comum::autoassinado::{Resposta, ServidorAutoassinado};
use conversa_rede::certificado_local::{ImpressoesGuardadas, ImpressoesNaMemoria, impressao_sha256};
use conversa_rede::http::{ClienteHttp, ConfigHttp};
use conversa_rede::tls::{ErroDeConexao, MotivoDoCertificado, Tls, certificado_recusado};
use conversa_rede::{AvisoDeSessao, ResultadoDoTeste, ServerConfig, testar_servidor};
use rustls::pki_types::ServerName;
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;

fn tls() -> (Tls, Arc<ImpressoesNaMemoria>) {
    let guardadas = Arc::new(ImpressoesNaMemoria::default());
    let tls = Tls::com_certificado_local(Arc::clone(&guardadas) as Arc<dyn ImpressoesGuardadas>).expect("o TLS do app");
    (tls, guardadas)
}

fn cliente(tls: &Tls) -> ClienteHttp {
    ClienteHttp::novo(
        tls,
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

fn config(servidor: &ServidorAutoassinado) -> ServerConfig {
    ServerConfig::a_partir_de(&format!("127.0.0.1:{}", servidor.porta)).expect("endereço válido")
}

#[tokio::test]
async fn o_testar_conexao_aceita_o_local_e_guarda_a_impressao() {
    let (tls, guardadas) = tls();
    let http = cliente(&tls);
    let servidor = ServidorAutoassinado::subir_com(Resposta::Conversa401).await;

    assert_eq!(
        testar_servidor(&http, &config(&servidor)).await,
        ResultadoDoTeste::Conversa
    );
    let impressao = impressao_sha256(servidor.certificado.as_ref());
    assert_eq!(guardadas.impressao("127.0.0.1"), Some(impressao.clone()));

    // A mesma impressão passa de novo (e continua a mesma guardada).
    assert_eq!(
        testar_servidor(&http, &config(&servidor)).await,
        ResultadoDoTeste::Conversa
    );
    assert_eq!(guardadas.impressao("127.0.0.1"), Some(impressao));
}

#[tokio::test]
async fn outro_certificado_no_mesmo_host_e_recusado_ate_esquecer() {
    let (tls, guardadas) = tls();
    let http = cliente(&tls);
    let primeiro = ServidorAutoassinado::subir_com(Resposta::Conversa401).await;
    assert_eq!(
        testar_servidor(&http, &config(&primeiro)).await,
        ResultadoDoTeste::Conversa
    );

    // Outro certificado no mesmo IP (outra porta: a impressão é por host).
    let outro = ServidorAutoassinado::subir_com(Resposta::Conversa401).await;
    match testar_servidor(&http, &config(&outro)).await {
        ResultadoDoTeste::Certificado(recusa) => {
            assert_eq!(
                recusa.motivo,
                MotivoDoCertificado::CertificadoLocalMudou,
                "{}",
                recusa.detalhe
            );
        }
        resultado => panic!("esperava o certificado que mudou, veio {resultado:?}"),
    }
    assert_eq!(outro.concluidos(), 0, "o handshake não pode terminar");
    // O REST direto (o mesmo cliente dos anexos e do WHIP/WHEP) também recusa.
    let url = format!("https://127.0.0.1:{}/storage/anexo", outro.porta);
    let erro = reqwest_do(&tls).get(&url).send().await.expect_err("recusado");
    assert_eq!(
        certificado_recusado(&erro).map(|r| r.motivo),
        Some(MotivoDoCertificado::CertificadoLocalMudou)
    );
    assert_eq!(
        guardadas.impressao("127.0.0.1"),
        Some(impressao_sha256(primeiro.certificado.as_ref())),
        "a guardada fica"
    );

    // "Esquecer este certificado": a próxima conexão aceita e guarda o novo.
    guardadas.esquecer("127.0.0.1");
    assert_eq!(
        testar_servidor(&http, &config(&outro)).await,
        ResultadoDoTeste::Conversa
    );
    assert_eq!(
        guardadas.impressao("127.0.0.1"),
        Some(impressao_sha256(outro.certificado.as_ref()))
    );
}

fn reqwest_do(tls: &Tls) -> reqwest::Client {
    tls.cliente_http().build().expect("o reqwest")
}

#[tokio::test]
async fn o_websocket_aceita_o_local_e_recusa_o_que_mudou() {
    let (tls, guardadas) = tls();
    let servidor = ServidorAutoassinado::subir_com(Resposta::WebSocket).await;
    let url = format!("wss://127.0.0.1:{}/ws/", servidor.porta);
    let mut ws = tls.abrir_websocket(&url).await.expect("o WebSocket no host local");
    let _ = ws.close(None).await;
    assert_eq!(
        guardadas.impressao("127.0.0.1"),
        Some(impressao_sha256(servidor.certificado.as_ref()))
    );

    let outro = ServidorAutoassinado::subir_com(Resposta::WebSocket).await;
    match tls
        .abrir_websocket(&format!("wss://127.0.0.1:{}/ws/", outro.porta))
        .await
    {
        Err(ErroDeConexao::Certificado(recusa)) => {
            assert_eq!(recusa.motivo, MotivoDoCertificado::CertificadoLocalMudou);
        }
        Err(outro) => panic!("esperava o certificado que mudou: {outro}"),
        Ok(_) => panic!("o certificado que mudou passou no WebSocket"),
    }
}

/// TCP e TLS ao servidor de teste com o `nome` no TLS (o TCP vai ao `127.0.0.1`).
async fn conectar_como(
    tls: &Tls,
    servidor: &ServidorAutoassinado,
    nome: &str,
) -> Result<(), conversa_rede::tls::CertificadoRecusado> {
    let tcp = TcpStream::connect(("127.0.0.1", servidor.porta)).await.expect("tcp");
    let nome_tls = ServerName::try_from(nome.to_string()).expect("nome");
    match TlsConnector::from(tls.config()).connect(nome_tls, tcp).await {
        Ok(_) => Ok(()),
        Err(erro) => Err(certificado_recusado(&erro).unwrap_or_else(|| panic!("{nome}: sem a recusa: {erro:?}"))),
    }
}

/// O mesmo servidor pelo nome de um host público: sem o "Confiar", recusado (com a impressão que
/// a tela pergunta), e nada guardado; o "Cancelar" deixa assim.
#[tokio::test]
async fn host_publico_desconhecido_pede_a_confirmacao_e_o_cancelar_recusa() {
    let (tls, guardadas) = tls();
    let servidor = ServidorAutoassinado::subir_com(Resposta::Conversa401).await;
    let impressao = impressao_sha256(servidor.certificado.as_ref());
    for nome in ["conversa.exemplo.com.br", "8.8.8.8"] {
        let recusa = conectar_como(&tls, &servidor, nome).await.expect_err("recusado");
        assert_eq!(
            recusa.motivo,
            MotivoDoCertificado::ConfiarNoCertificado,
            "{nome}: {recusa:?}"
        );
        assert_eq!(recusa.impressao.as_deref(), Some(impressao.as_str()));
        assert_eq!(guardadas.impressao(nome), None);
        // "Cancelar": nada muda, e a próxima conexão é recusada de novo.
        let recusa = conectar_como(&tls, &servidor, nome).await.expect_err("ainda recusado");
        assert_eq!(recusa.motivo, MotivoDoCertificado::ConfiarNoCertificado);
    }
    assert_eq!(servidor.concluidos(), 0, "o handshake não pode terminar");
}

/// "Confiar": a impressão perguntada é fixada para o host, a conexão passa, e outro certificado
/// depois é recusado como no caso local.
#[tokio::test]
async fn host_publico_confiar_fixa_e_aceita() {
    let (tls, guardadas) = tls();
    let servidor = ServidorAutoassinado::subir_com(Resposta::Conversa401).await;
    let nome = "conversa.exemplo.com.br";
    let recusa = conectar_como(&tls, &servidor, nome).await.expect_err("pergunta");
    guardadas.guardar(nome, &recusa.impressao.expect("a impressão"));
    conectar_como(&tls, &servidor, nome).await.expect("confiado");

    let outro = ServidorAutoassinado::subir_com(Resposta::Conversa401).await;
    let recusa = conectar_como(&tls, &outro, nome).await.expect_err("mudou");
    assert_eq!(recusa.motivo, MotivoDoCertificado::CertificadoLocalMudou);
}
