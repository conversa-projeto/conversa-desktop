//! Teste da 7.23 (`TODO.md`, FC-513, MSG-09; ≈ K `MensagensRepositorio.statusDetalhe`; W
//! `getDetalheStatusMensagem`): o [`MensagensRepositorio::status_detalhe`], com o servidor falso
//! do `conversa-testes` (nada sai da máquina).
//! - o `GET /mensagem/status/detalhe?id=` leva o id na consulta e volta com as datas de cada
//!   destinatário, na ordem do servidor (a *fixture* do doc 01);
//! - a recusa devolve o erro, sem nada no banco.

use std::sync::Arc;
use std::time::Duration;

use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, MensagensRepositorio, Nucleo};
use conversa_modelo::Segredo;
use conversa_modelo::detalhe_do_status::{SecaoStatus, StatusDestinatario, secoes_do_grupo};
use conversa_modelo::sessao::Sessao;
use conversa_rede::http::ConfigHttp;
use conversa_rede::{ErroApi, ServerConfig};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, fixtures};
use time::macros::datetime;

const EU: i64 = 7;
/// A minha mensagem do detalhe.
const MINHA: i64 = 500;
/// A que o servidor recusa (de outra pessoa: só o autor pede).
const DE_OUTRO: i64 = 501;
const PRAZO: Duration = Duration::from_secs(5);

async fn servidor() -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    http.despachar(|r| match (r.metodo.as_str(), r.caminho()) {
        ("GET", "/api/mensagem/status/detalhe") => match r.parametro("id")?.parse::<i64>().ok()? {
            MINHA => Some(RespostaFalsa::json(200, &fixtures::ler("mensagem-status-detalhe.json"))),
            _ => Some(RespostaFalsa::json(
                403,
                r#"{"error":"Só quem enviou a mensagem vê o detalhe."}"#,
            )),
        },
        _ => None,
    });
    http
}

fn sessao() -> Sessao {
    Sessao {
        token: Segredo::new("tok-7".to_string()),
        usuario_id: EU,
        nome: "Ana Souza".into(),
        email: None,
        telefone: None,
        avatar_identificador: None,
        dispositivo_id: Some(12),
    }
}

async fn montar(servidor: &ServidorHttpFalso) -> Nucleo {
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            banco: Some(Arc::new(Banco::em_memoria().expect("banco"))),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    nucleo
        .servidor()
        .salvar(ServerConfig::a_partir_de(&servidor.url("/")).expect("endereço"))
        .expect("servidor salvo");
    nucleo.sessao().salvar(sessao()).await;
    let mut atual = nucleo.usuario();
    tokio::time::timeout(PRAZO, atual.wait_for(|u| *u == Some(EU)))
        .await
        .expect("o usuário da sessão")
        .expect("o estado existe");
    nucleo
}

fn repositorio(nucleo: &Nucleo) -> MensagensRepositorio {
    nucleo.mensagens().expect("com banco").clone()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_detalhe_traz_as_datas_de_cada_destinatario_na_ordem_do_servidor() {
    let servidor = servidor().await;
    let nucleo = montar(&servidor).await;

    let detalhe = repositorio(&nucleo).status_detalhe(MINHA).await.expect("o detalhe");

    let pedidos = servidor.recebidas_em("GET", "/api/mensagem/status/detalhe");
    assert_eq!(pedidos.len(), 1);
    assert_eq!(
        pedidos[0].parametro("id").as_deref(),
        Some("500"),
        "o id vai na consulta"
    );
    assert_eq!(
        detalhe,
        [
            StatusDestinatario {
                usuario_id: 8,
                nome: "Bruno Lima".into(),
                recebida: Some(datetime!(2026-10-06 12:00:01 UTC)),
                visualizada: Some(datetime!(2026-10-06 12:03:00 UTC)),
                reproduzida: None,
            },
            StatusDestinatario {
                usuario_id: 9,
                nome: "Carla Dias".into(),
                recebida: None,
                visualizada: None,
                reproduzida: None,
            },
        ]
    );
    // No grupo: o Bruno viu; a Carla ainda não recebeu.
    let secoes: Vec<_> = secoes_do_grupo(&detalhe)
        .into_iter()
        .map(|(s, itens)| (s, itens.len()))
        .collect();
    assert_eq!(secoes, [(SecaoStatus::VisualizadaPor, 1), (SecaoStatus::Aguardando, 1)]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_recusa_do_servidor_volta_como_erro() {
    let servidor = servidor().await;
    let nucleo = montar(&servidor).await;

    let erro = repositorio(&nucleo)
        .status_detalhe(DE_OUTRO)
        .await
        .expect_err("recusada");
    assert_eq!(
        erro,
        ErroApi::Servidor {
            status: 403,
            detalhe: "Só quem enviou a mensagem vê o detalhe.".into(),
        },
        "o texto do servidor"
    );
}
