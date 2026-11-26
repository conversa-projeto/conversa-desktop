//! Teste da 8.15 e da 8.26 (`TODO.md`, FC-809, FC-424, ANX-13; ≈ K `AnexosDaConversaViewModelTest`;
//! doc 01 §8.5): a galeria pelo `GET /anexos`, com o servidor falso.
//!
//! - a primeira página vai com os seis parâmetros do web (`conversa`, `autor` 0, `direcao`, `tipos`
//!   em CSV, `antes` 0 e `limite` 60) e o token, e os itens chegam no modelo, na ordem do servidor,
//!   com o nome da conversa de cada um;
//! - o item com o identificador fora de `^[0-9a-f]{64}$` fica de fora (S45), mas conta para o fim
//!   da página e para o `antes` da próxima;
//! - a próxima página vai pelo `anexo_id` do último, e a que vem com menos de 60 é o fim;
//! - a conversa alheia (403) volta como erro.

use std::time::Duration;

use conversa_dados::{ConfigDoNucleo, GaleriaRepositorio, Nucleo};
use conversa_modelo::Segredo;
use conversa_modelo::anexos_da_conversa::{ConsultaDeAnexos, DirecaoAnexos, FiltroAnexos};
use conversa_modelo::mensagem::TipoConteudo;
use conversa_modelo::sessao::Sessao;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, sincronizacao_vazia};

const ROTA: &str = "/api/anexos";
const PRAZO: Duration = Duration::from_secs(5);
/// A conversa que o servidor falso recusa (a de outra pessoa).
const ALHEIA: i64 = 99;

/// Um identificador válido, diferente para cada `n`.
fn identificador(n: i64) -> String {
    format!("{n:064x}")
}

fn item(anexo_id: i64, ident: &str, tipo: i32, conversa: i64, descricao: Option<&str>) -> String {
    let descricao = descricao.map_or("null".to_owned(), |d| format!("\"{d}\""));
    format!(
        r#"{{"anexo_id":{anexo_id},"identificador":"{ident}","nome":"a{anexo_id}.pdf","extensao":"pdf","tamanho":2048,"criado_em":"2026-10-06T12:00:00.000Z","tipo":{tipo},"mensagem_id":{m},"conversa_id":{conversa},"conversa_descricao":{descricao},"autor_id":8,"autor_nome":"Bruno Lima","url":null}}"#,
        m = anexo_id * 10
    )
}

/// A primeira página (`antes` 0): 60 itens, de 200 a 141; o 199 com o identificador inválido; os
/// pares na direta 42, os ímpares no grupo 44 ("Projeto"). A próxima (`antes` 141): 5, de 140 a 136.
fn pagina(antes: i64) -> String {
    let (de, quantos) = if antes == 0 { (200, 60) } else { (antes - 1, 5) };
    let itens: Vec<String> = (0..quantos)
        .map(|i| {
            let id = de - i;
            let ident = if id == 199 {
                "../../fora-do-cache".to_owned()
            } else {
                identificador(id)
            };
            if id % 2 == 0 {
                item(id, &ident, 3, 42, None)
            } else {
                item(id, &ident, 2, 44, Some("Projeto"))
            }
        })
        .collect();
    format!("[{}]", itens.join(","))
}

async fn servidor() -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    http.despachar(move |r| {
        if r.metodo == "GET" && r.caminho() == ROTA {
            let conversa: i64 = r.parametro("conversa").and_then(|c| c.parse().ok()).unwrap_or(0);
            if conversa == ALHEIA {
                return Some(RespostaFalsa::json(403, r#"{"error":"Acesso negado!"}"#));
            }
            let antes: i64 = r.parametro("antes").and_then(|a| a.parse().ok()).unwrap_or(0);
            return Some(RespostaFalsa::json(200, &pagina(antes)));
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
            token: Segredo::new("tok-da-galeria".to_owned()),
            usuario_id: 7,
            nome: "Ana Souza".into(),
            email: None,
            telefone: None,
            avatar_identificador: None,
            dispositivo_id: Some(12),
        })
        .await;
    nucleo
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_primeira_pagina_de_todas_vai_com_os_parametros_do_web_e_deixa_de_fora_o_identificador_invalido() {
    let http = servidor().await;
    let nucleo = nucleo_na_conta(&http).await;
    let galeria = GaleriaRepositorio::new(nucleo.api().clone());

    let pagina = tokio::time::timeout(PRAZO, galeria.ler(ConsultaDeAnexos::default()))
        .await
        .expect("no prazo")
        .expect("a página vem");

    let pedidos = http.recebidas_em("GET", ROTA);
    assert_eq!(pedidos.len(), 1);
    let pedido = &pedidos[0];
    for (nome, valor) in [
        ("conversa", "0"),
        ("autor", "0"),
        ("direcao", ""),
        ("tipos", "2,3,4,5"),
        ("antes", "0"),
        ("limite", "60"),
    ] {
        assert_eq!(pedido.parametro(nome).as_deref(), Some(valor), "o parâmetro {nome}");
    }
    assert_eq!(pedido.cabecalho("authorization"), Some("Bearer tok-da-galeria"));

    assert_eq!(pagina.itens.len(), 59, "o 199 ficou de fora");
    assert!(pagina.itens.iter().all(|a| a.anexo_id != 199));
    assert!(!pagina.fim, "vieram 60: pode haver mais");
    assert_eq!(pagina.proximo_antes, 141, "o último que veio, mesmo com um recusado");
    let primeiro = &pagina.itens[0];
    assert_eq!(primeiro.anexo_id, 200);
    assert_eq!(primeiro.identificador.como_texto(), identificador(200));
    assert_eq!(
        (primeiro.tipo, primeiro.conversa_id, primeiro.mensagem_id),
        (TipoConteudo::Arquivo, 42, 2000)
    );
    assert_eq!(primeiro.nome_da_conversa(Some("Bruno Lima")), "Bruno Lima");
    let do_grupo = pagina.itens.iter().find(|a| a.conversa_id == 44).expect("um do grupo");
    assert_eq!(do_grupo.tipo, TipoConteudo::Imagem);
    assert_eq!(do_grupo.nome_da_conversa(None), "Projeto");
    assert_eq!((do_grupo.tamanho, do_grupo.autor_nome.as_str()), (2048, "Bruno Lima"));
    assert!(do_grupo.criado_em.is_some());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_proxima_pagina_vai_pelo_ultimo_e_a_curta_e_o_fim() {
    let http = servidor().await;
    let nucleo = nucleo_na_conta(&http).await;
    let galeria = GaleriaRepositorio::new(nucleo.api().clone());
    let consulta = ConsultaDeAnexos {
        conversa: 44,
        direcao: DirecaoAnexos::Recebidos,
        filtro: FiltroAnexos::Imagens,
        antes: 141,
    };

    let pagina = galeria.ler(consulta).await.expect("a página vem");

    let pedidos = http.recebidas_em("GET", ROTA);
    let pedido = pedidos.last().expect("o pedido");
    assert_eq!(pedido.parametro("conversa").as_deref(), Some("44"));
    assert_eq!(pedido.parametro("direcao").as_deref(), Some("recebidos"));
    assert_eq!(pedido.parametro("tipos").as_deref(), Some("2"));
    assert_eq!(pedido.parametro("antes").as_deref(), Some("141"));
    assert_eq!(
        pagina.itens.iter().map(|a| a.anexo_id).collect::<Vec<_>>(),
        [140, 139, 138, 137, 136]
    );
    assert!(pagina.fim, "vieram 5: acabou");
    assert_eq!(pagina.proximo_antes, 136);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_conversa_alheia_volta_como_erro() {
    let http = servidor().await;
    let nucleo = nucleo_na_conta(&http).await;
    let galeria = GaleriaRepositorio::new(nucleo.api().clone());

    let erro = galeria
        .ler(ConsultaDeAnexos {
            conversa: ALHEIA,
            ..ConsultaDeAnexos::default()
        })
        .await
        .expect_err("a conversa alheia é recusada");

    assert_eq!(erro.texto_do_servidor(), Some("Acesso negado!"));
}
