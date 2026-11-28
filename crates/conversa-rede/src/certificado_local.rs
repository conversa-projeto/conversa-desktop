//! A confiança no certificado do servidor **de rede local** pela fixação da impressão digital
//! (*trust on first use*), por decisão do responsável em 2026-11-28 (registro
//! `docs/historico/2026-11-28-60-certificado-local-automatico.md`): o servidor de
//! desenvolvimento em `https://10.0.5.78/`, com o certificado do mkcert, conecta sem copiar o
//! `rootCA.pem` para o computador.
//!
//! **A validação não é desligada.** O [`VerificadorComFixacaoLocal`] pergunta primeiro ao
//! verificador do sistema (o `rustls-platform-verifier`, o mesmo de sempre), e o que ele aceita
//! passa como antes. Só quando ele recusa, e só nos dois casos abaixo, a cadeia até uma
//! autoridade é trocada pela impressão guardada:
//! - o host é de rede local ([`host_local`]): `localhost`, os IPs privados (`10/8`, `172.16/12`,
//!   `192.168/16`, `127/8`, `::1`, `fc00::/7`) e os nomes `.local`, `.lan`, `.test` e
//!   `.home.arpa`. Em qualquer outro host, a recusa do sistema fica;
//! - a recusa é por **autoridade desconhecida** (autoassinado, a CA do mkcert não instalada) ou
//!   por **nome que não bate**. Vencido, ainda não válido, revogado, uso errado, assinatura ou
//!   codificação ruins: recusa como antes.
//!
//! Então:
//! - sem impressão guardada para o host: aceita, **guarda o SHA-256 do certificado folha** e
//!   avisa no registro (o host e a impressão);
//! - com a mesma impressão: aceita;
//! - com outra: **recusa** ([`CertificadoLocalMudou`], o
//!   [`MotivoDoCertificado::CertificadoLocalMudou`](crate::tls::MotivoDoCertificado)), até a
//!   pessoa esquecer a guardada (Configurações › Servidor, "Esquecer este certificado").
//!
//! A validade do certificado folha é conferida aqui também (vencido recusa, mesmo quando o
//! sistema reclamou primeiro da autoridade), e a assinatura do *handshake* continua com o
//! `rustls` (os `verify_tls1*_signature` vão ao verificador do sistema): quem responde tem a
//! chave do certificado fixado.
//!
//! **Fora da rede local** (ajuste do responsável no mesmo dia: "a rede dele é confiável"), a
//! autoridade desconhecida (só ela) também pode ser fixada, mas **com a confirmação da pessoa**:
//! sem impressão guardada, a conexão é recusada com o [`CertificadoAConfirmar`] (o host e a
//! impressão), e a tela do servidor pergunta "Confiar neste certificado?". Com "Confiar", a
//! impressão é guardada e a conexão segue pela mesma regra (a mesma passa, outra recusa).
//!
//! As impressões ficam nas preferências do computador, por host ([`ImpressoesGuardadas`]; a do
//! app é a do `conversa-dados`). A impressão não é segredo: pode ir ao registro e à tela.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;
use std::net::IpAddr;
use std::sync::{Arc, Mutex, PoisonError};

use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{CertificateError, DigitallySignedStruct, OtherError, SignatureScheme};
use sha2::{Digest, Sha256};

/// Onde ficam as impressões dos certificados locais aceitos, por host ([`chave_do_host`]).
pub trait ImpressoesGuardadas: Send + Sync + fmt::Debug {
    /// A impressão guardada para o `host` (`AB:CD:…`, o [`impressao_sha256`]).
    fn impressao(&self, host: &str) -> Option<String>;
    /// Guarda a `impressao` do `host`. Não gravar não impede a conexão (o registro conta).
    fn guardar(&self, host: &str, impressao: &str);
    /// Esquece a do `host`: a próxima conexão aceita e guarda de novo.
    fn esquecer(&self, host: &str);
}

/// As impressões só na memória: as dos testes, e a do núcleo sem as preferências.
#[derive(Debug, Default)]
pub struct ImpressoesNaMemoria {
    guardadas: Mutex<BTreeMap<String, String>>,
}

impl ImpressoesGuardadas for ImpressoesNaMemoria {
    fn impressao(&self, host: &str) -> Option<String> {
        let guardadas = self.guardadas.lock().unwrap_or_else(PoisonError::into_inner);
        guardadas.get(&chave_do_host(host)).cloned()
    }

    fn guardar(&self, host: &str, impressao: &str) {
        let mut guardadas = self.guardadas.lock().unwrap_or_else(PoisonError::into_inner);
        guardadas.insert(chave_do_host(host), impressao.to_owned());
    }

    fn esquecer(&self, host: &str) {
        let mut guardadas = self.guardadas.lock().unwrap_or_else(PoisonError::into_inner);
        guardadas.remove(&chave_do_host(host));
    }
}

/// A chave de um host nas [`ImpressoesGuardadas`]: em minúsculas, sem os colchetes do IPv6 e sem
/// o ponto final (`[::1]`, `::1` e `Servidor.LAN.` são `::1` e `servidor.lan`).
pub fn chave_do_host(host: &str) -> String {
    let host = host.trim().trim_start_matches('[').trim_end_matches(']');
    let host = host.strip_suffix('.').unwrap_or(host);
    match host.parse::<IpAddr>() {
        Ok(ip) => ip.to_string(),
        Err(_) => host.to_ascii_lowercase(),
    }
}

/// O host de rede local, onde a fixação vale (a regra está no começo do módulo).
pub fn host_local(host: &str) -> bool {
    let chave = chave_do_host(host);
    if let Ok(ip) = chave.parse::<IpAddr>() {
        return ip_local(ip);
    }
    chave == "localhost"
        || [".local", ".lan", ".test", ".home.arpa"]
            .iter()
            .any(|fim| chave.len() > fim.len() && chave.ends_with(fim))
}

fn ip_local(ip: IpAddr) -> bool {
    match ip {
        // `is_private` é 10/8, 172.16/12 e 192.168/16.
        IpAddr::V4(v4) => v4.is_private() || v4.is_loopback(),
        // `::1` e `fc00::/7` (os endereços locais únicos).
        IpAddr::V6(v6) => v6.is_loopback() || (v6.segments()[0] & 0xfe00) == 0xfc00,
    }
}

/// O host de um `ServerName` do `rustls`, como a [`chave_do_host`].
fn host_do_nome(nome: &ServerName<'_>) -> Option<String> {
    match nome {
        ServerName::DnsName(dns) => Some(chave_do_host(dns.as_ref())),
        ServerName::IpAddress(ip) => Some(IpAddr::from(*ip).to_string()),
        _ => None,
    }
}

/// O SHA-256 do certificado (o DER inteiro), em hexadecimal maiúsculo com `:` entre os bytes, como
/// o navegador e o `openssl x509 -fingerprint -sha256` mostram.
pub fn impressao_sha256(certificado: &[u8]) -> String {
    let resumo = Sha256::digest(certificado);
    let partes: Vec<String> = resumo.iter().map(|byte| format!("{byte:02X}")).collect();
    partes.join(":")
}

/// O certificado de um host não é o que foi fixado (o local, ou o confiado): a conexão foi recusada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CertificadoLocalMudou {
    pub host: String,
    pub guardada: String,
    pub recebida: String,
}

impl fmt::Display for CertificadoLocalMudou {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "o certificado de {} mudou: o guardado é {}, o recebido é {}",
            self.host, self.guardada, self.recebida
        )
    }
}

impl Error for CertificadoLocalMudou {}

/// O certificado de autoridade desconhecida de um host fora da rede local, sem impressão
/// guardada: a conexão foi recusada, e a tela do servidor pergunta "Confiar neste certificado?".
/// Com "Confiar", a impressão vai para as [`ImpressoesGuardadas`] e a próxima conexão passa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CertificadoAConfirmar {
    pub host: String,
    pub impressao: String,
}

impl fmt::Display for CertificadoAConfirmar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "o certificado de {} (SHA-256 {}) não é de uma autoridade conhecida: falta a pessoa confiar",
            self.host, self.impressao
        )
    }
}

impl Error for CertificadoAConfirmar {}

/// Como a impressão entra nas guardadas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fixacao {
    /// Na primeira conexão, sozinha: a rede local.
    Automatica,
    /// Só com o "Confiar" da pessoa: os outros hosts.
    Confirmada,
}

/// O verificador do Conversa: o do sistema e, na recusa dele num host local, a fixação.
#[derive(Debug)]
pub struct VerificadorComFixacaoLocal {
    sistema: Arc<dyn ServerCertVerifier>,
    guardadas: Arc<dyn ImpressoesGuardadas>,
}

impl VerificadorComFixacaoLocal {
    pub fn new(sistema: Arc<dyn ServerCertVerifier>, guardadas: Arc<dyn ImpressoesGuardadas>) -> Self {
        Self { sistema, guardadas }
    }

    /// A regra da fixação para o certificado que o sistema recusou com `recusa`.
    fn fixar(
        &self,
        certificado: &CertificateDer<'_>,
        host: &str,
        agora: UnixTime,
        recusa: rustls::Error,
        fixacao: Fixacao,
    ) -> Result<ServerCertVerified, rustls::Error> {
        let (inicio, fim) =
            validade(certificado.as_ref()).ok_or(rustls::Error::InvalidCertificate(CertificateError::BadEncoding))?;
        let agora = i64::try_from(agora.as_secs()).unwrap_or(i64::MAX);
        if agora > fim {
            return Err(rustls::Error::InvalidCertificate(CertificateError::Expired));
        }
        if agora < inicio {
            return Err(rustls::Error::InvalidCertificate(CertificateError::NotValidYet));
        }
        let recebida = impressao_sha256(certificado.as_ref());
        match self.guardadas.impressao(host) {
            None if fixacao == Fixacao::Confirmada => {
                let confirmar = CertificadoAConfirmar {
                    host: host.to_owned(),
                    impressao: recebida,
                };
                tracing::warn!(
                    servidor = host,
                    impressao = %confirmar.impressao,
                    "certificado de autoridade desconhecida: a pessoa decide se confia"
                );
                Err(rustls::Error::InvalidCertificate(CertificateError::Other(OtherError(
                    Arc::new(confirmar),
                ))))
            }
            None => {
                self.guardadas.guardar(host, &recebida);
                tracing::warn!(
                    servidor = host,
                    impressao = %recebida,
                    recusa_do_sistema = %recusa,
                    "certificado de rede local aceito na primeira conexão e fixado pela impressão SHA-256"
                );
                Ok(ServerCertVerified::assertion())
            }
            Some(guardada) if guardada == recebida => Ok(ServerCertVerified::assertion()),
            Some(guardada) => {
                let mudou = CertificadoLocalMudou {
                    host: host.to_owned(),
                    guardada,
                    recebida,
                };
                tracing::warn!(
                    servidor = host,
                    guardada = %mudou.guardada,
                    recebida = %mudou.recebida,
                    "o certificado fixado mudou: conexão recusada"
                );
                Err(rustls::Error::InvalidCertificate(CertificateError::Other(OtherError(
                    Arc::new(mudou),
                ))))
            }
        }
    }
}

/// A configuração do `rustls` com o [`VerificadorComFixacaoLocal`] sobre o verificador do sistema
/// (o mesmo provedor `ring` e as mesmas versões do [`Tls::do_sistema`](crate::tls::Tls)). O único
/// lugar do *workspace* que troca o verificador (o teste `certificado_sempre_validado` confere).
pub(crate) fn config_com_fixacao_local(
    guardadas: Arc<dyn ImpressoesGuardadas>,
) -> Result<rustls::ClientConfig, rustls::Error> {
    let provedor = Arc::new(rustls::crypto::ring::default_provider());
    let sistema = rustls_platform_verifier::Verifier::new(Arc::clone(&provedor))?;
    let verificador = VerificadorComFixacaoLocal::new(Arc::new(sistema), guardadas);
    Ok(rustls::ClientConfig::builder_with_provider(provedor)
        .with_safe_default_protocol_versions()?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(verificador))
        .with_no_client_auth())
}

/// A autoridade desconhecida (o autoassinado, a CA não instalada): o que um host fora da rede
/// local pode fixar, com a confirmação da pessoa.
fn desconhecido(recusa: &rustls::Error) -> bool {
    matches!(
        recusa,
        rustls::Error::InvalidCertificate(CertificateError::UnknownIssuer)
    )
}

/// A recusa do sistema que a fixação pode substituir: a autoridade ou o nome.
fn substituivel(recusa: &rustls::Error) -> bool {
    matches!(
        recusa,
        rustls::Error::InvalidCertificate(
            CertificateError::UnknownIssuer
                | CertificateError::NotValidForName
                | CertificateError::NotValidForNameContext { .. }
        )
    )
}

impl ServerCertVerifier for VerificadorComFixacaoLocal {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp_response: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        let recusa = match self
            .sistema
            .verify_server_cert(end_entity, intermediates, server_name, ocsp_response, now)
        {
            Ok(aceito) => return Ok(aceito),
            Err(recusa) => recusa,
        };
        match host_do_nome(server_name) {
            Some(host) if host_local(&host) && substituivel(&recusa) => {
                self.fixar(end_entity, &host, now, recusa, Fixacao::Automatica)
            }
            // Fora da rede local, só a autoridade desconhecida, e a pessoa confirma antes.
            Some(host) if desconhecido(&recusa) => self.fixar(end_entity, &host, now, recusa, Fixacao::Confirmada),
            _ => Err(recusa),
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        self.sistema.verify_tls12_signature(message, cert, dss)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        self.sistema.verify_tls13_signature(message, cert, dss)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.sistema.supported_verify_schemes()
    }

    fn requires_raw_public_keys(&self) -> bool {
        self.sistema.requires_raw_public_keys()
    }
}

/// O `notBefore` e o `notAfter` do certificado (segundos Unix), lidos do DER: `Certificate` →
/// `TBSCertificate` → (`[0] version`), `serialNumber`, `signature`, `issuer`, `validity`.
fn validade(der: &[u8]) -> Option<(i64, i64)> {
    let (certificado, _) = elemento(der, 0x30)?;
    let (tbs, _) = elemento(certificado, 0x30)?;
    let mut resto = tbs;
    if resto.first() == Some(&0xA0) {
        resto = elemento(resto, 0xA0)?.1;
    }
    resto = elemento(resto, 0x02)?.1; // serialNumber
    resto = elemento(resto, 0x30)?.1; // signature
    resto = elemento(resto, 0x30)?.1; // issuer
    let (validade, _) = elemento(resto, 0x30)?;
    let (inicio, resto) = tempo(validade)?;
    let (fim, _) = tempo(resto)?;
    Some((inicio, fim))
}

/// Um elemento DER com a `etiqueta`: o conteúdo e o que vem depois.
fn elemento(der: &[u8], etiqueta: u8) -> Option<(&[u8], &[u8])> {
    let (&primeiro, resto) = der.split_first()?;
    if primeiro != etiqueta {
        return None;
    }
    let (&tamanho, mut resto) = resto.split_first()?;
    let tamanho = if tamanho < 0x80 {
        usize::from(tamanho)
    } else {
        let bytes = usize::from(tamanho & 0x7f);
        if bytes == 0 || bytes > 4 || resto.len() < bytes {
            return None;
        }
        let (numero, depois) = resto.split_at(bytes);
        resto = depois;
        numero.iter().fold(0usize, |n, &b| (n << 8) | usize::from(b))
    };
    if resto.len() < tamanho {
        return None;
    }
    Some(resto.split_at(tamanho))
}

/// Um `Time` do X.509: o `UTCTime` (`AAMMDDHHMMSSZ`) ou o `GeneralizedTime` (`AAAAMMDDHHMMSSZ`).
fn tempo(der: &[u8]) -> Option<(i64, &[u8])> {
    let (etiqueta, digitos_do_ano) = match der.first()? {
        0x17 => (0x17, 2),
        0x18 => (0x18, 4),
        _ => return None,
    };
    let (texto, resto) = elemento(der, etiqueta)?;
    let texto = std::str::from_utf8(texto).ok()?;
    let texto = texto.strip_suffix('Z')?;
    if texto.len() != digitos_do_ano + 10 || !texto.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let numero = |de: usize, ate: usize| texto.get(de..ate)?.parse::<i32>().ok();
    let mut ano = numero(0, digitos_do_ano)?;
    if digitos_do_ano == 2 {
        // RFC 5280 §4.1.2.5.1: 50 a 99 são 1950 a 1999.
        ano += if ano >= 50 { 1900 } else { 2000 };
    }
    let d = digitos_do_ano;
    let mes = time::Month::try_from(u8::try_from(numero(d, d + 2)?).ok()?).ok()?;
    let dia = u8::try_from(numero(d + 2, d + 4)?).ok()?;
    let hora = u8::try_from(numero(d + 4, d + 6)?).ok()?;
    let minuto = u8::try_from(numero(d + 6, d + 8)?).ok()?;
    let segundo = u8::try_from(numero(d + 8, d + 10)?).ok()?;
    let data = time::Date::from_calendar_date(ano, mes, dia).ok()?;
    let horario = time::Time::from_hms(hora, minuto, segundo).ok()?;
    Some((
        time::PrimitiveDateTime::new(data, horario)
            .assume_utc()
            .unix_timestamp(),
        resto,
    ))
}

#[cfg(test)]
mod testes {
    use super::*;

    /// O "sistema" que recusa tudo com `recusa` (como o do Windows com um autoassinado) ou aceita.
    #[derive(Debug)]
    struct SistemaFalso(Option<CertificateError>);

    impl ServerCertVerifier for SistemaFalso {
        fn verify_server_cert(
            &self,
            _: &CertificateDer<'_>,
            _: &[CertificateDer<'_>],
            _: &ServerName<'_>,
            _: &[u8],
            _: UnixTime,
        ) -> Result<ServerCertVerified, rustls::Error> {
            match &self.0 {
                None => Ok(ServerCertVerified::assertion()),
                Some(recusa) => Err(rustls::Error::InvalidCertificate(recusa.clone())),
            }
        }
        fn verify_tls12_signature(
            &self,
            _: &[u8],
            _: &CertificateDer<'_>,
            _: &DigitallySignedStruct,
        ) -> Result<HandshakeSignatureValid, rustls::Error> {
            Err(rustls::Error::General("não usado".into()))
        }
        fn verify_tls13_signature(
            &self,
            _: &[u8],
            _: &CertificateDer<'_>,
            _: &DigitallySignedStruct,
        ) -> Result<HandshakeSignatureValid, rustls::Error> {
            Err(rustls::Error::General("não usado".into()))
        }
        fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
            Vec::new()
        }
    }

    fn autoassinado(validade: Option<(i32, i32)>) -> CertificateDer<'static> {
        let mut params = rcgen::CertificateParams::new(vec!["localhost".to_string()]).expect("parâmetros");
        if let Some((de, ate)) = validade {
            params.not_before = rcgen::date_time_ymd(de, 1, 1);
            params.not_after = rcgen::date_time_ymd(ate, 1, 1);
        }
        let chave = rcgen::KeyPair::generate().expect("chave");
        params.self_signed(&chave).expect("certificado").der().clone()
    }

    fn verificador(recusa: Option<CertificateError>) -> (VerificadorComFixacaoLocal, Arc<ImpressoesNaMemoria>) {
        let guardadas = Arc::new(ImpressoesNaMemoria::default());
        let v = VerificadorComFixacaoLocal::new(
            Arc::new(SistemaFalso(recusa)),
            Arc::clone(&guardadas) as Arc<dyn ImpressoesGuardadas>,
        );
        (v, guardadas)
    }

    fn verificar(
        v: &VerificadorComFixacaoLocal,
        certificado: &CertificateDer<'_>,
        host: &str,
    ) -> Result<ServerCertVerified, rustls::Error> {
        let nome = ServerName::try_from(host.to_string()).expect("nome");
        v.verify_server_cert(certificado, &[], &nome, &[], UnixTime::now())
    }

    fn motivo(erro: rustls::Error) -> CertificateError {
        match erro {
            rustls::Error::InvalidCertificate(c) => c,
            outro => panic!("esperava o certificado recusado: {outro:?}"),
        }
    }

    #[test]
    fn os_hosts_de_rede_local() {
        for host in [
            "localhost",
            "LocalHost.",
            "10.0.5.78",
            "10.255.255.255",
            "172.16.0.1",
            "172.31.255.254",
            "192.168.0.10",
            "127.0.0.1",
            "127.8.9.10",
            "::1",
            "[::1]",
            "fc00::1",
            "fd12:3456::1",
            "servidor.local",
            "conversa.lan",
            "dev.test",
            "casa.home.arpa",
        ] {
            assert!(host_local(host), "{host} é local");
        }
        for host in [
            "conversa.empresa.com.br",
            "8.8.8.8",
            "172.15.0.1",
            "172.32.0.1",
            "192.169.0.1",
            "11.0.0.1",
            "169.254.1.1",
            "2001:db8::1",
            "fe80::1",
            "local",
            "test",
            "lan",
            "localhost.empresa.com",
            "servidor.local.empresa.com",
            "minhalan",
        ] {
            assert!(!host_local(host), "{host} não é local");
        }
    }

    #[test]
    fn a_chave_do_host() {
        assert_eq!(chave_do_host("[::1]"), "::1");
        assert_eq!(chave_do_host("Servidor.LAN."), "servidor.lan");
        assert_eq!(chave_do_host("10.0.5.78"), "10.0.5.78");
        assert_eq!(chave_do_host("0:0:0:0:0:0:0:1"), "::1");
    }

    #[test]
    fn host_local_desconhecido_aceita_e_guarda() {
        let (v, guardadas) = verificador(Some(CertificateError::UnknownIssuer));
        let certificado = autoassinado(None);
        verificar(&v, &certificado, "10.0.5.78").expect("aceito na primeira vez");
        assert_eq!(
            guardadas.impressao("10.0.5.78"),
            Some(impressao_sha256(certificado.as_ref()))
        );
        // O nome que não bate (a CA do mkcert instalada, o IP fora do certificado) também.
        let (v, guardadas) = verificador(Some(CertificateError::NotValidForName));
        verificar(&v, &certificado, "servidor.lan").expect("aceito");
        assert!(guardadas.impressao("servidor.lan").is_some());
    }

    #[test]
    fn a_mesma_impressao_aceita_e_outra_recusa() {
        let (v, guardadas) = verificador(Some(CertificateError::UnknownIssuer));
        let primeiro = autoassinado(None);
        verificar(&v, &primeiro, "10.0.5.78").expect("primeira vez");
        verificar(&v, &primeiro, "10.0.5.78").expect("a mesma impressão");

        let outro = autoassinado(None);
        let recusa = motivo(verificar(&v, &outro, "10.0.5.78").expect_err("outro certificado"));
        let CertificateError::Other(OtherError(causa)) = recusa else {
            panic!("esperava o certificado local que mudou: {recusa:?}");
        };
        let mudou = causa
            .downcast_ref::<CertificadoLocalMudou>()
            .expect("o CertificadoLocalMudou");
        assert_eq!(mudou.host, "10.0.5.78");
        assert_eq!(mudou.guardada, impressao_sha256(primeiro.as_ref()));
        assert_eq!(mudou.recebida, impressao_sha256(outro.as_ref()));
        // A guardada não muda com a recusa.
        assert_eq!(
            guardadas.impressao("10.0.5.78"),
            Some(impressao_sha256(primeiro.as_ref()))
        );
    }

    #[test]
    fn esquecer_volta_ao_comeco() {
        let (v, guardadas) = verificador(Some(CertificateError::UnknownIssuer));
        let primeiro = autoassinado(None);
        let outro = autoassinado(None);
        verificar(&v, &primeiro, "::1").expect("primeira vez");
        verificar(&v, &outro, "::1").expect_err("mudou");
        guardadas.esquecer("[::1]");
        assert_eq!(guardadas.impressao("::1"), None);
        verificar(&v, &outro, "::1").expect("depois do esquecer, aceita de novo");
        assert_eq!(guardadas.impressao("::1"), Some(impressao_sha256(outro.as_ref())));
    }

    #[test]
    fn host_publico_desconhecido_recusa_e_pede_a_confirmacao() {
        let (v, guardadas) = verificador(Some(CertificateError::UnknownIssuer));
        let certificado = autoassinado(None);
        for host in ["conversa.empresa.com.br", "8.8.8.8"] {
            let recusa = motivo(verificar(&v, &certificado, host).expect_err("público"));
            let CertificateError::Other(OtherError(causa)) = recusa else {
                panic!("{host}: esperava o certificado a confirmar: {recusa:?}");
            };
            let confirmar = causa
                .downcast_ref::<CertificadoAConfirmar>()
                .expect("o CertificadoAConfirmar");
            assert_eq!(confirmar.host, host);
            assert_eq!(confirmar.impressao, impressao_sha256(certificado.as_ref()));
            // Sem o "Confiar" (o "Cancelar"), nada é guardado e continua recusado.
            assert_eq!(guardadas.impressao(host), None);
            verificar(&v, &certificado, host).expect_err("ainda recusado");
        }
    }

    #[test]
    fn host_publico_confiar_fixa_e_aceita_e_a_mudanca_recusa() {
        let (v, guardadas) = verificador(Some(CertificateError::UnknownIssuer));
        let certificado = autoassinado(None);
        let host = "conversa.empresa.com.br";
        // O "Confiar": a impressão que a tela mostrou vai para as guardadas.
        guardadas.guardar(host, &impressao_sha256(certificado.as_ref()));
        verificar(&v, &certificado, host).expect("confiado");
        let outro = autoassinado(None);
        let recusa = motivo(verificar(&v, &outro, host).expect_err("mudou"));
        let CertificateError::Other(OtherError(causa)) = recusa else {
            panic!("esperava o certificado que mudou: {recusa:?}");
        };
        assert!(causa.downcast_ref::<CertificadoLocalMudou>().is_some());
    }

    #[test]
    fn host_publico_com_outra_recusa_fica_como_hoje() {
        let certificado = autoassinado(None);
        for recusa in [
            CertificateError::NotValidForName,
            CertificateError::Expired,
            CertificateError::Revoked,
        ] {
            let (v, guardadas) = verificador(Some(recusa.clone()));
            guardadas.guardar("conversa.empresa.com.br", &impressao_sha256(certificado.as_ref()));
            assert_eq!(
                motivo(verificar(&v, &certificado, "conversa.empresa.com.br").expect_err("recusado")),
                recusa
            );
        }
    }

    #[test]
    fn vencido_ou_ainda_nao_valido_recusa_no_host_local() {
        let (v, guardadas) = verificador(Some(CertificateError::UnknownIssuer));
        let vencido = autoassinado(Some((2020, 2021)));
        assert_eq!(
            motivo(verificar(&v, &vencido, "10.0.5.78").expect_err("vencido")),
            CertificateError::Expired
        );
        let futuro = autoassinado(Some((2090, 2091)));
        assert_eq!(
            motivo(verificar(&v, &futuro, "10.0.5.78").expect_err("futuro")),
            CertificateError::NotValidYet
        );
        assert_eq!(guardadas.impressao("10.0.5.78"), None, "nada guardado");
        // O vencido que o sistema já reconheceu como vencido também não passa.
        let (v, _) = verificador(Some(CertificateError::Expired));
        assert_eq!(
            motivo(verificar(&v, &vencido, "10.0.5.78").expect_err("vencido")),
            CertificateError::Expired
        );
    }

    #[test]
    fn as_outras_recusas_do_sistema_ficam_no_host_local() {
        let certificado = autoassinado(None);
        for recusa in [
            CertificateError::Revoked,
            CertificateError::InvalidPurpose,
            CertificateError::BadSignature,
            CertificateError::BadEncoding,
            CertificateError::NotValidYet,
        ] {
            let (v, guardadas) = verificador(Some(recusa.clone()));
            assert_eq!(
                motivo(verificar(&v, &certificado, "localhost").expect_err("recusado")),
                recusa
            );
            assert_eq!(guardadas.impressao("localhost"), None);
        }
    }

    #[test]
    fn o_que_o_sistema_aceita_passa_sem_guardar() {
        let (v, guardadas) = verificador(None);
        verificar(&v, &autoassinado(None), "10.0.5.78").expect("aceito pelo sistema");
        assert_eq!(guardadas.impressao("10.0.5.78"), None);
    }

    #[test]
    fn a_validade_lida_do_der() {
        let (inicio, fim) = validade(autoassinado(Some((2020, 2049))).as_ref()).expect("UTCTime");
        assert_eq!(inicio, 1_577_836_800); // 2020-01-01
        assert_eq!(fim, 2_493_072_000); // 2049-01-01
        // A partir de 2050, o GeneralizedTime.
        let (_, fim) = validade(autoassinado(Some((2020, 2051))).as_ref()).expect("GeneralizedTime");
        assert_eq!(fim, 2_556_144_000); // 2051-01-01
        let padrao = validade(autoassinado(None).as_ref()).expect("o padrão do rcgen");
        let agora = i64::try_from(UnixTime::now().as_secs()).expect("cabe");
        assert!(padrao.0 < agora && agora < padrao.1);
        assert_eq!(validade(b"nada"), None);
        assert_eq!(validade(&[]), None);
    }

    #[test]
    fn a_impressao_e_o_sha256_com_dois_pontos() {
        // SHA-256 de "abc" (FIPS 180-2).
        assert_eq!(
            impressao_sha256(b"abc"),
            "BA:78:16:BF:8F:01:CF:EA:41:41:40:DE:5D:AE:22:23:B0:03:61:A3:96:17:7A:9C:B4:10:FF:61:F2:00:15:AD"
        );
    }
}
