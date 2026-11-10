//! Teste da 2.2 (`TODO.md`, FC-200; Q.2): o registro não tem a senha, nem no login aceito nem no
//! recusado. A captura é a do `tracing` inteiro, antes da redação do `conversa-registro`: se o
//! código mandasse a senha, o teste veria (o `Sigilo` não está aqui para esconder).
//!
//! Num binário só dele, começando pela captura (`conversa_testes::RegistroCapturado`).

use std::sync::Arc;

use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_sessao::{Cifrador, ErroCifra, PreferenciasStore, SessaoStore};
use conversa_testes::{RegistroCapturado, RespostaFalsa, ServidorHttpFalso, fixtures};

struct CifradorFalso;

impl Cifrador for CifradorFalso {
    fn cifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        Ok(dados.iter().map(|b| b ^ 0x5A).collect())
    }

    fn decifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        self.cifrar(dados)
    }
}

const SENHA: &str = "senha-que-nao-pode-ir-ao-registro";

#[tokio::test]
async fn o_registro_nao_tem_a_senha() {
    let (registro, _guarda) = RegistroCapturado::instalar();
    let servidor = ServidorHttpFalso::subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            preferencias: Some(Arc::new(
                PreferenciasStore::abrir(pasta.path().join("preferencias.json")).expect("preferências"),
            )),
            sessao: Some(Arc::new(SessaoStore::novo(
                pasta.path().join("sessao.dat"),
                CifradorFalso,
            ))),
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    let config = ServerConfig::a_partir_de(&servidor.url("/")).expect("endereço");
    nucleo.servidor().salvar(config).expect("servidor");

    // Recusado e aceito: os dois caminhos registram o login.
    servidor.responder(RespostaFalsa::json(401, r#"{"error":"Senha incorreta!"}"#));
    let recusado = nucleo.autenticacao().entrar("ana.souza", SENHA).await;
    assert!(recusado.is_err());
    servidor.responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
    nucleo.autenticacao().entrar("ana.souza", SENHA).await.expect("aceito");

    // O cadastro (2.5), recusado e aceito: nem a senha nem o e-mail vão ao registro.
    let email = "ana.que.nao.vai@exemplo.test";
    servidor.responder(RespostaFalsa::json(400, r#"{"error":"Login já cadastrado!"}"#));
    let recusado = nucleo.autenticacao().cadastrar("Ana", "ana.nova", email, SENHA).await;
    assert!(recusado.is_err());
    servidor.responder(RespostaFalsa::json(200, &fixtures::ler("usuario.json")));
    nucleo
        .autenticacao()
        .cadastrar("Ana", "ana.nova", email, SENHA)
        .await
        .expect("aceito");

    let linhas = registro.linhas();
    assert!(
        !registro.com("login").is_empty() && !registro.com("cadastro").is_empty(),
        "o login e o cadastro foram registrados (senão o teste não prova nada): {linhas:#?}"
    );
    let com_a_senha = registro.com(SENHA);
    assert!(com_a_senha.is_empty(), "a senha no registro: {com_a_senha:#?}");
    let com_o_email = registro.com(email);
    assert!(com_o_email.is_empty(), "o e-mail no registro: {com_o_email:#?}");
}
