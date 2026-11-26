//! Teste da 8.6 (`TODO.md`, FC-524, PES-01; W `chat.buscarNaConversa`; K
//! `MensagensRepositorio.pesquisar`): o [`conversa_dados::MensagensRepositorio::pesquisar`], com
//! o banco em memória e o servidor falso do `conversa-testes` (nada sai da máquina).
//!
//! - o pedido é o `GET /pesquisar?texto=&conversa=`, com o termo sem os espaços das pontas;
//! - as mensagens dos chats das ligações feitas na conversa (outro `conversa_id`) **ficam**: o
//!   servidor já filtra, e o cliente não filtra de novo (o erro do Android);
//! - a de id ≤ 0 sai; nada vai ao banco;
//! - o termo em branco não pede nada; o erro do servidor volta como erro.

use std::sync::Arc;

use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_rede::http::ConfigHttp;
use conversa_rede::{ErroApi, ServerConfig};
use conversa_testes::{ConversaFalsa, RespostaFalsa, ServidorHttpFalso};
use serde_json::Value;

/// A conversa pesquisada e o chat de uma ligação feita nela.
const CONVERSA: i64 = 42;
const CHAT_DA_LIGACAO: i64 = 77;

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

/// A mensagem `n` da conversa `conversa_id`, com o `texto`, como o servidor manda.
fn mensagem(conversa_id: i64, n: i64, texto: &str) -> Value {
    let mut m = ConversaFalsa::new(conversa_id, 100).mensagem(n);
    m["conteudos"] = serde_json::json!([{"id": 10_000 + n, "ordem": 1, "tipo": 1, "conteudo": texto}]);
    m
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pesquisa_a_conversa_e_os_chats_das_ligacoes_sem_filtrar_e_sem_gravar() {
    let servidor = ServidorHttpFalso::subir().await;
    let mut local = mensagem(CONVERSA, 10, "reunião local (não é do servidor)");
    local["id"] = Value::from(-3);
    let resposta = Value::from(vec![
        mensagem(CONVERSA, 5, "a reunião de ontem"),
        mensagem(CHAT_DA_LIGACAO, 9, "reunião no chat da ligação"),
        local,
        mensagem(CONVERSA, 12, "outra reunião"),
    ]);
    servidor.despachar(move |r| {
        (r.metodo == "GET" && r.caminho() == "/api/pesquisar").then(|| RespostaFalsa::json(200, &resposta.to_string()))
    });
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = nucleo(&servidor, Arc::clone(&banco));
    let mensagens = nucleo.mensagens().expect("com o banco");

    let achadas = mensagens
        .pesquisar("  reunião  ", CONVERSA)
        .await
        .expect("a resposta veio");
    let ids: Vec<(i64, i64)> = achadas.iter().map(|m| (m.id, m.conversa_id)).collect();
    assert_eq!(
        ids,
        [(5, CONVERSA), (9, CHAT_DA_LIGACAO), (12, CONVERSA)],
        "na ordem do servidor, com a do chat da ligação e sem a de id local"
    );

    let pedidos = servidor.recebidas_em("GET", "/api/pesquisar");
    assert_eq!(pedidos.len(), 1);
    assert_eq!(
        pedidos[0].parametro("texto").as_deref(),
        Some("reunião"),
        "sem os espaços das pontas"
    );
    assert_eq!(pedidos[0].parametro("conversa").as_deref(), Some("42"));
    let salvas = banco.mensagens_da_conversa(CONVERSA).expect("lê");
    assert!(salvas.is_empty(), "a pesquisa não vai ao banco");
    assert!(banco.mensagens_da_conversa(CHAT_DA_LIGACAO).expect("lê").is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_termo_em_branco_nao_pede_nada() {
    let servidor = ServidorHttpFalso::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = nucleo(&servidor, banco);
    let mensagens = nucleo.mensagens().expect("com o banco");

    for termo in ["", "   ", "\t\n"] {
        let achadas = mensagens.pesquisar(termo, CONVERSA).await.expect("vazio, sem erro");
        assert!(achadas.is_empty(), "{termo:?}");
    }
    assert!(
        servidor.recebidas_em("GET", "/api/pesquisar").is_empty(),
        "o servidor recusaria o texto em branco (400): nada vai"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_erro_do_servidor_volta_como_erro() {
    let servidor = ServidorHttpFalso::subir().await;
    servidor.despachar(|r| {
        (r.caminho() == "/api/pesquisar").then(|| RespostaFalsa::json(400, r#"{"error":"Texto inválido!"}"#))
    });
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = nucleo(&servidor, banco);
    let mensagens = nucleo.mensagens().expect("com o banco");

    let erro = mensagens.pesquisar("x", CONVERSA).await.expect_err("o 400 é erro");
    assert!(
        matches!(&erro, ErroApi::Servidor { status: 400, detalhe } if detalhe == "Texto inválido!"),
        "{erro:?}"
    );
}
