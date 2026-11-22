//! Teste da 8.7 (`TODO.md`, FC-802; Q.2): a troca de senha e a dos dados do Perfil não levam a
//! senha, nem a atual nem a nova, nem o e-mail novo, ao registro, no aceito e no recusado. A
//! captura é a do `tracing` inteiro, antes da redação do `conversa-registro`: se o código mandasse
//! a senha, o teste veria (o `Sigilo` não está aqui para esconder).
//!
//! Num binário só dele, começando pela captura (`conversa_testes::RegistroCapturado`).

use conversa_dados::{ConfigDoNucleo, Nucleo, PerfilRepositorio};
use conversa_modelo::Segredo;
use conversa_modelo::sessao::Sessao;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_testes::{RegistroCapturado, RespostaFalsa, ServidorHttpFalso, fixtures};

const ATUAL: &str = "senha-atual-que-nao-vai-ao-registro";
const NOVA: &str = "senha-nova-que-nao-vai-ao-registro";
const EMAIL: &str = "email.novo.que.nao.vai@exemplo.test";

#[tokio::test]
async fn o_registro_nao_tem_a_senha_nem_o_email_novo() {
    let (registro, _guarda) = RegistroCapturado::instalar();
    let servidor = ServidorHttpFalso::subir().await;
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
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
    nucleo
        .sessao()
        .salvar(Sessao {
            token: Segredo::new("tok-do-perfil".to_owned()),
            usuario_id: 7,
            nome: "Ana Souza".into(),
            email: Some("ana@exemplo.test".into()),
            telefone: None,
            avatar_identificador: None,
            dispositivo_id: Some(12),
        })
        .await;
    let perfil = PerfilRepositorio::new(nucleo.api().clone(), nucleo.sessao().clone(), nucleo.anexos().clone());

    // Recusada e aceita: os dois caminhos registram a troca.
    servidor.responder(RespostaFalsa::json(400, r#"{"error":"Senha atual incorreta!"}"#));
    assert!(perfil.alterar_senha(ATUAL, NOVA).await.is_err());
    servidor.responder(RespostaFalsa::json(200, "{}"));
    perfil.alterar_senha(ATUAL, NOVA).await.expect("aceita");

    // O e-mail novo, recusado e aceito.
    servidor.responder(RespostaFalsa::json(
        403,
        r#"{"error":"Você não tem permissão para: alterar o próprio e-mail e telefone."}"#,
    ));
    assert!(perfil.alterar_dados(None, Some(EMAIL.into())).await.is_err());
    let mut linha: serde_json::Value = serde_json::from_str(&fixtures::ler("usuario.json")).expect("a fixture");
    linha["email"] = EMAIL.into();
    servidor.responder(RespostaFalsa::json(200, &linha.to_string()));
    perfil.alterar_dados(None, Some(EMAIL.into())).await.expect("aceito");

    let linhas = registro.linhas();
    assert!(
        !registro.com("a senha não foi trocada").is_empty()
            && !registro.com("a senha foi trocada").is_empty()
            && !registro.com("alterar-senha").is_empty()
            && !registro.com("os dados do perfil foram salvos").is_empty(),
        "a troca foi registrada (senão o teste não prova nada): {linhas:#?}"
    );
    for segredo in [ATUAL, NOVA, EMAIL] {
        let com = registro.com(segredo);
        assert!(com.is_empty(), "{segredo} no registro: {com:#?}");
    }
}
