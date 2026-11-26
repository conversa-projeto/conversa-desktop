//! Teste da 8.18 e da 8.19 (`TODO.md`, FC-815, FC-817; S40): o "Novo usuário" e o ramal da pessoa
//! não levam as senhas ao registro, nem a da conta nova nem as do ramal e do TURN, no aceito e no
//! recusado. A captura é a do `tracing` inteiro, antes da redação do `conversa-registro`: se o
//! código mandasse a senha, o teste veria.
//!
//! Num binário só dele, começando pela captura (`conversa_testes::RegistroCapturado`).

use conversa_dados::{ConfigDoNucleo, Nucleo, PessoasRepositorio};
use conversa_modelo::Segredo;
use conversa_modelo::administracao::{NovoUsuario, RamalNoFormulario};
use conversa_modelo::sessao::Sessao;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_testes::{RegistroCapturado, RespostaFalsa, ServidorHttpFalso, fixtures};

const SENHA_DA_CONTA: &str = "senha-da-conta-que-nao-vai-ao-registro";
const SENHA_DO_RAMAL: &str = "senha-do-ramal-que-nao-vai-ao-registro";
const SENHA_DO_TURN: &str = "senha-do-turn-que-nao-vai-ao-registro";

#[tokio::test]
async fn o_registro_nao_tem_as_senhas_da_conta_nova_nem_do_ramal() {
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
            token: Segredo::new("tok-das-pessoas".to_owned()),
            usuario_id: 7,
            nome: "Ana Souza".into(),
            email: Some("ana@exemplo.test".into()),
            telefone: None,
            avatar_identificador: None,
            dispositivo_id: Some(12),
        })
        .await;
    let pessoas = PessoasRepositorio::new(nucleo.api().clone());

    // O "Novo usuário", recusado e aceito.
    let novo = NovoUsuario {
        nome: "Carla Dias".into(),
        login: "carla".into(),
        email: "carla@exemplo.test".into(),
        senha: SENHA_DA_CONTA.into(),
        ..NovoUsuario::default()
    };
    servidor.responder(RespostaFalsa::json(400, r#"{"error":"Login já cadastrado!"}"#));
    assert!(pessoas.criar(&novo).await.is_err());
    servidor.responder(RespostaFalsa::json(200, &fixtures::ler("usuario-novo.json")));
    pessoas.criar(&novo).await.expect("criada");

    // O ramal com as duas senhas, recusado e aceito.
    let ramal = RamalNoFormulario {
        sip_user: "1001".into(),
        sip_password: SENHA_DO_RAMAL.into(),
        domain: "pbx.test".into(),
        ws_server: "wss://pbx.test:8089/ws".into(),
        turn_server: "turns:pbx.test:443".into(),
        turn_user: "webrtc".into(),
        turn_password: SENHA_DO_TURN.into(),
        ..RamalNoFormulario::default()
    };
    servidor.responder(RespostaFalsa::json(400, r#"{"error":"Domínio SIP inválido."}"#));
    assert!(pessoas.salvar_ramal(8, &ramal).await.is_err());
    servidor.responder(RespostaFalsa::json(200, &fixtures::ler("sip-usuario.json")));
    pessoas.salvar_ramal(8, &ramal).await.expect("salvo");

    let linhas = registro.linhas();
    assert!(
        !registro.com("o usuário novo não foi criado").is_empty()
            && !registro.com("o administrador criou um usuário").is_empty()
            && !registro.com("o ramal da pessoa não foi salvo").is_empty()
            && !registro.com("o administrador salvou o ramal de uma pessoa").is_empty()
            && !registro.com("usuario/novo").is_empty()
            && !registro.com("sip/usuario").is_empty(),
        "os pedidos foram registrados (senão o teste não prova nada): {linhas:#?}"
    );
    for segredo in [SENHA_DA_CONTA, SENHA_DO_RAMAL, SENHA_DO_TURN] {
        let com = registro.com(segredo);
        assert!(com.is_empty(), "{segredo} no registro: {com:#?}");
    }
}
