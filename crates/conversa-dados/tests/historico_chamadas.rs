//! Teste da 6.16 (`TODO.md`, FC-715, CHA-22; ≈ K `ChamadasRepositorio.historico`): o histórico de
//! chamadas pelo `GET /chamadas`, com o servidor falso respondendo o JSON real
//! (`testes/fixtures/chamadas-historico.json`, do servidor de desenvolvimento, higienizado).
//!
//! - sem período, o pedido vai com `participante=0` e o `de` e o `ate` vazios, como o web, e as 25
//!   chegam no modelo, na ordem do servidor;
//! - com o período, o `de` vai como o começo do dia local em UTC e o `ate` como o dia UTC em que o
//!   dia local acaba; o que passa do fim local sai (S65);
//! - a recusa do servidor volta como erro.

use std::time::Duration;

use conversa_dados::{ConfigDoNucleo, HistoricoChamadasRepositorio, Nucleo};
use conversa_modelo::Segredo;
use conversa_modelo::chamada::{StatusChamada, TipoChamada};
use conversa_modelo::historico_chamadas::PeriodoDoHistorico;
use conversa_modelo::sessao::Sessao;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, fixtures, sincronizacao_vazia};
use time::macros::{date, offset};
use time::{OffsetDateTime, UtcOffset};

const ROTA: &str = "/api/chamadas";
const PRAZO: Duration = Duration::from_secs(5);

fn sao_paulo(_: OffsetDateTime) -> UtcOffset {
    offset!(-3)
}

/// O servidor falso: o histórico real no `GET /chamadas` (ou o `status` com o erro dele).
async fn servidor(status: u16) -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    let historico = fixtures::ler("chamadas-historico.json");
    http.despachar(move |r| {
        if r.metodo == "GET" && r.caminho() == ROTA {
            return Some(if status == 200 {
                RespostaFalsa::json(200, &historico)
            } else {
                RespostaFalsa::json(status, r#"{"error":"Sem permissão"}"#)
            });
        }
        sincronizacao_vazia(r).or_else(|| Some(RespostaFalsa::json(500, r#"{"error":"fora do teste"}"#)))
    });
    http
}

async fn nucleo_na_conta(http: &ServidorHttpFalso) -> Nucleo {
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
    nucleo
        .servidor()
        .salvar(ServerConfig::a_partir_de(&http.url("/")).expect("endereço"))
        .expect("salva");
    nucleo
        .sessao()
        .salvar(Sessao {
            token: Segredo::new("tok-do-historico".to_owned()),
            usuario_id: 1,
            nome: "Teste Android A".into(),
            email: None,
            telefone: None,
            avatar_identificador: None,
            dispositivo_id: Some(12),
        })
        .await;
    nucleo
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sem_periodo_vem_o_historico_real_na_ordem_do_servidor() {
    let http = servidor(200).await;
    let nucleo = nucleo_na_conta(&http).await;
    let repositorio = HistoricoChamadasRepositorio::new(nucleo.api().clone());

    let lista = tokio::time::timeout(PRAZO, repositorio.ler(PeriodoDoHistorico::default(), sao_paulo))
        .await
        .expect("no prazo")
        .expect("o histórico vem");

    let pedidos = http.recebidas_em("GET", ROTA);
    assert_eq!(pedidos.len(), 1);
    let pedido = &pedidos[0];
    assert_eq!(pedido.parametro("participante").as_deref(), Some("0"));
    assert_eq!(pedido.parametro("de").as_deref(), Some(""));
    assert_eq!(pedido.parametro("ate").as_deref(), Some(""));
    assert_eq!(
        pedido.cabecalho("authorization"),
        Some("Bearer tok-do-historico"),
        "a rota é autenticada"
    );

    assert_eq!(lista.len(), 25);
    let primeira = &lista[0];
    assert_eq!(primeira.id, 41);
    assert_eq!(primeira.tipo, TipoChamada::Video);
    assert_eq!(primeira.status, StatusChamada::Cancelada);
    assert_eq!(primeira.criado_por, Some(1));
    assert_eq!(
        primeira
            .participantes
            .iter()
            .map(|p| p.nome.as_str())
            .collect::<Vec<_>>(),
        ["Teste Android C", "Teste Android A"]
    );
    // A conta 1 ligou e cancelou; a 35 ficou tocando (status 1): perdida para ela, não para quem
    // ligou.
    assert!(primeira.perdida(35) && !primeira.perdida(1));
    assert_eq!(lista[5].duracao, Some(49));
    assert_eq!(lista[7].status, StatusChamada::Recusada);
    let datas: Vec<_> = lista.iter().filter_map(|c| c.criado_em).collect();
    assert_eq!(datas.len(), 25);
    assert!(datas.windows(2).all(|par| par[0] >= par[1]), "a mais recente primeiro");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_periodo_vai_pelos_dias_locais_e_o_que_passa_do_fim_sai() {
    let http = servidor(200).await;
    let nucleo = nucleo_na_conta(&http).await;
    let repositorio = HistoricoChamadasRepositorio::new(nucleo.api().clone());
    let lista_toda = repositorio
        .ler(PeriodoDoHistorico::default(), sao_paulo)
        .await
        .expect("o histórico vem");
    // O dia local da mais recente: o servidor falso manda tudo, e a tela fica só com as dele.
    let mais_recente = lista_toda[0].criado_em.expect("data");
    let dia = mais_recente.to_offset(offset!(-3)).date();
    let periodo = PeriodoDoHistorico {
        de: Some(dia),
        ate: Some(dia),
    };

    let lista = repositorio.ler(periodo, sao_paulo).await.expect("o histórico vem");

    let pedidos = http.recebidas_em("GET", ROTA);
    let pedido = pedidos.last().expect("o pedido com o período");
    let (de, ate) = periodo.consulta(sao_paulo);
    assert_eq!(pedido.parametro("de"), Some(de.clone()));
    assert_eq!(pedido.parametro("ate"), Some(ate));
    assert!(de.ends_with("T03:00:00"), "o começo do dia local em UTC: {de}");
    let do_dia = lista_toda
        .iter()
        .filter(|c| c.criado_em.is_some_and(|m| m.to_offset(offset!(-3)).date() == dia))
        .count();
    assert!(do_dia > 0 && do_dia < 25);
    assert_eq!(lista.len(), do_dia, "só as do dia local");
    assert!(lista.iter().all(|c| periodo.contem(c.criado_em, sao_paulo)));

    // Um período sem nenhuma: a lista vazia.
    let longe = PeriodoDoHistorico {
        de: Some(date!(2020 - 01 - 01)),
        ate: Some(date!(2020 - 01 - 02)),
    };
    assert!(repositorio.ler(longe, sao_paulo).await.expect("vem").is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_recusa_do_servidor_volta_como_erro() {
    let http = servidor(403).await;
    let nucleo = nucleo_na_conta(&http).await;
    let repositorio = HistoricoChamadasRepositorio::new(nucleo.api().clone());

    let erro = repositorio
        .ler(PeriodoDoHistorico::default(), sao_paulo)
        .await
        .expect_err("o 403 é erro");
    assert!(
        erro.to_string().contains("Sem permissão"),
        "o texto do servidor: {erro}"
    );
}
