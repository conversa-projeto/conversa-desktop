//! Teste da 8.5 (`TODO.md`, FC-801, PES-02; ≈ K `MensagensRepositorio.pesquisar` +
//! `PesquisaViewModelTest.kt`): a pesquisa de mensagens no `MensagensRepositorio`, com o banco em
//! memória e o servidor falso do `conversa-testes` (nada sai da máquina).
//!
//! - o termo vai aparado no `texto`, com a `conversa` 0 (todas as conversas da conta);
//! - os resultados vêm como o servidor mandou (a ordem dele, outras conversas também), sem a do
//!   id ≤ 0, e não vão ao banco;
//! - o termo em branco não vai ao servidor (o 400 dele);
//! - a recusa do servidor volta como erro, com o texto dele.

use std::sync::Arc;

use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_testes::{RespostaFalsa, ServidorHttpFalso};

fn nucleo(servidor: &ServidorHttpFalso, banco: Arc<Banco>) -> Nucleo {
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            banco: Some(banco),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    let config = ServerConfig::a_partir_de(&servidor.url("/")).expect("endereço");
    nucleo.servidor().salvar(config).expect("servidor salvo");
    nucleo
}

/// Uma mensagem de texto da conversa `conversa_id`, como o `GET /pesquisar` manda.
fn resultado(id: i64, conversa_id: i64, texto: &str) -> serde_json::Value {
    serde_json::json!({
        "id": id, "remetente_id": 8, "remetente": "Bruno", "conversa_id": conversa_id,
        "inserida": format!("2026-11-20T12:00:{:02}.000Z", id.rem_euclid(60)),
        "conteudos": [{"id": 1000 + id, "ordem": 1, "tipo": 1, "conteudo": texto}],
    })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_pesquisa_vai_aparada_para_todas_as_conversas_e_volta_na_ordem_do_servidor() {
    let servidor = ServidorHttpFalso::subir().await;
    servidor.despachar(|r| match (r.metodo.as_str(), r.caminho()) {
        ("GET", "/api/pesquisar") => Some(RespostaFalsa::json(
            200,
            &serde_json::Value::from(vec![
                resultado(10, 44, "a reunião de amanhã"),
                resultado(-1, 44, "a minha reunião ainda saindo"),
                resultado(11, 42, "Reunião às 15h"),
                // O chat de uma ligação (outra conversa, fora da lista).
                resultado(12, 77, "reuniao no chat da ligação"),
            ])
            .to_string(),
        )),
        _ => None,
    });
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = nucleo(&servidor, Arc::clone(&banco));
    let mensagens = nucleo.mensagens().expect("com o banco");

    let achadas = mensagens.pesquisar("  reunião amanhã  ", 0).await.expect("a pesquisa");
    let resumo: Vec<(i64, i64)> = achadas.iter().map(|m| (m.id, m.conversa_id)).collect();
    assert_eq!(
        resumo,
        [(10, 44), (11, 42), (12, 77)],
        "sem a do id ≤ 0, na ordem do servidor"
    );

    let pedidos = servidor.recebidas_em("GET", "/api/pesquisar");
    assert_eq!(pedidos.len(), 1);
    assert_eq!(pedidos[0].parametro("texto").as_deref(), Some("reunião amanhã"));
    assert_eq!(pedidos[0].parametro("conversa").as_deref(), Some("0"));

    for conversa in [42, 44, 77] {
        assert!(
            banco.mensagens_da_conversa(conversa).expect("lê").is_empty(),
            "a pesquisa não grava no banco (conversa {conversa})"
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_termo_em_branco_nao_vai_ao_servidor() {
    let servidor = ServidorHttpFalso::subir().await;
    servidor.despachar(|_| Some(RespostaFalsa::json(200, "[]")));
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = nucleo(&servidor, banco);
    let mensagens = nucleo.mensagens().expect("com o banco");

    let achadas = mensagens.pesquisar("   ", 0).await.expect("sem erro");
    assert!(achadas.is_empty());
    assert!(servidor.recebidas_em("GET", "/api/pesquisar").is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_recusa_do_servidor_volta_como_erro_com_o_texto_dele() {
    let servidor = ServidorHttpFalso::subir().await;
    servidor.despachar(|r| match (r.metodo.as_str(), r.caminho()) {
        ("GET", "/api/pesquisar") => Some(RespostaFalsa::json(400, r#"{"error":"Texto inválido!"}"#)),
        _ => None,
    });
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = nucleo(&servidor, banco);
    let mensagens = nucleo.mensagens().expect("com o banco");

    let erro = mensagens.pesquisar("x", 0).await.expect_err("o 400");
    assert_eq!(erro.texto_do_servidor(), Some("Texto inválido!"));
}
