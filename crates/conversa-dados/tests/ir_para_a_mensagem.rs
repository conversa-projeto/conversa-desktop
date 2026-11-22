//! Teste da 7.8 (`TODO.md`, FC-505, MSG-06; W `irParaMensagem` e `carregarContextoMensagem`; K
//! `MensagensRepositorio.trazerAte`): o [`MensagensRepositorio::trazer_ate`], com o banco em
//! memória e a [`ConversaFalsa`] no servidor falso do `conversa-testes` (nada sai da máquina).
//!
//! - a que já está no banco não pede nada; o id ≤ 0 também não;
//! - o contexto dela (30/30) diz se ela existe; sem ela, o contexto largo (120/120), e depois
//!   nada é gravado;
//! - o contexto que alcança a primeira salva é gravado; o que não alcança vem de trás para a
//!   frente, em páginas de 99 a partir da primeira salva, e o banco fica sem buraco;
//! - a de outra conversa (o servidor usa a referência só como data) não vale;
//! - a resposta que chega depois de a conta sair não é gravada.

use std::sync::Arc;
use std::time::Duration;

use conversa_banco::Banco;
use conversa_dados::{CONTEXTO, CONTEXTO_AMPLO, ConfigDoNucleo, ListaDeMensagens, Nucleo, PAGINA_DO_SALTO, RECENTES};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_testes::{ConversaFalsa, RequisicaoRecebida, RespostaFalsa, ServidorHttpFalso};
use tokio::sync::watch;

const PRAZO: Duration = Duration::from_secs(5);
const CONVERSA: i64 = 42;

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

/// O servidor com a conversa de `total` mensagens (só o `GET /mensagens` dela).
async fn servidor_com(total: i64) -> ServidorHttpFalso {
    let servidor = ServidorHttpFalso::subir().await;
    let conversa = ConversaFalsa::new(CONVERSA, total);
    servidor.despachar(move |r| conversa.responder(r));
    servidor
}

/// Espera a lista observada cumprir `pronto`.
async fn esperar(lista: &mut watch::Receiver<Option<ListaDeMensagens>>, pronto: impl Fn(&[i64]) -> bool) -> Vec<i64> {
    let espera = async {
        loop {
            {
                let atual = lista.borrow_and_update();
                if let Some(mensagens) = atual.as_ref() {
                    let ids: Vec<i64> = mensagens.iter().map(|m| m.id).collect();
                    if pronto(&ids) {
                        return ids;
                    }
                }
            }
            if lista.changed().await.is_err() {
                return Vec::new();
            }
        }
    };
    tokio::time::timeout(PRAZO, espera)
        .await
        .expect("a lista não chegou ao esperado")
}

/// A referência, as prévias e as seguintes de um `GET /mensagens`.
fn parametros(r: &RequisicaoRecebida) -> (i64, u32, u32) {
    let numero = |nome: &str| r.parametro(nome).and_then(|v| v.parse().ok()).unwrap_or(-1);
    assert_eq!(numero("conversa"), CONVERSA);
    (
        numero("mensagemreferencia"),
        u32::try_from(numero("mensagensprevias")).unwrap_or(u32::MAX),
        u32::try_from(numero("mensagensseguintes")).unwrap_or(u32::MAX),
    )
}

fn pedidos(servidor: &ServidorHttpFalso) -> Vec<(i64, u32, u32)> {
    servidor
        .recebidas_em("GET", "/api/mensagens")
        .iter()
        .map(parametros)
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_que_ja_esta_no_banco_e_o_id_local_nao_pedem_nada() {
    let servidor = servidor_com(200).await;
    let nucleo = nucleo(&servidor, Arc::new(Banco::em_memoria().expect("banco")));
    let mensagens = nucleo.mensagens().expect("com o banco");
    mensagens.carregar_recentes(CONVERSA).await.expect("as recentes");
    assert!(mensagens.trazer_ate(CONVERSA, 150).await.expect("sem rede"));
    assert!(!mensagens.trazer_ate(CONVERSA, 0).await.expect("sem rede"));
    assert!(!mensagens.trazer_ate(CONVERSA, -150).await.expect("sem rede"));
    assert_eq!(pedidos(&servidor), [(0, RECENTES, 0)], "só as recentes");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_contexto_que_alcanca_a_primeira_salva_e_gravado() {
    let servidor = servidor_com(200).await;
    let nucleo = nucleo(&servidor, Arc::new(Banco::em_memoria().expect("banco")));
    let mensagens = nucleo.mensagens().expect("com o banco");
    let observacao = mensagens.observar(CONVERSA);
    let mut lista = observacao.assinar();
    mensagens.carregar_recentes(CONVERSA).await.expect("as recentes");
    esperar(&mut lista, |l| l.len() == 80).await;

    // As recentes são 121..=200; a 100 com 30 de cada lado (71..=129) alcança a 121.
    assert!(mensagens.trazer_ate(CONVERSA, 100).await.expect("o contexto"));
    assert_eq!(
        esperar(&mut lista, |l| l.first() == Some(&71)).await,
        (71..=200).collect::<Vec<_>>(),
        "sem buraco"
    );
    assert_eq!(pedidos(&servidor), [(0, RECENTES, 0), (100, CONTEXTO, CONTEXTO)]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_longe_vem_de_tras_para_a_frente_sem_buraco() {
    let servidor = servidor_com(600).await;
    let nucleo = nucleo(&servidor, Arc::new(Banco::em_memoria().expect("banco")));
    let mensagens = nucleo.mensagens().expect("com o banco");
    let observacao = mensagens.observar(CONVERSA);
    let mut lista = observacao.assinar();
    mensagens.carregar_recentes(CONVERSA).await.expect("as recentes");
    esperar(&mut lista, |l| l.len() == 80).await;

    // As recentes são 521..=600; o contexto da 50 (21..=79) não as alcança e não é gravado: as
    // páginas de 99 descem da 521 até chegar a ela (31..=129 a traz).
    assert!(mensagens.trazer_ate(CONVERSA, 50).await.expect("as páginas"));
    assert_eq!(
        esperar(&mut lista, |l| l.first() == Some(&31)).await,
        (31..=600).collect::<Vec<_>>(),
        "sem buraco"
    );
    assert_eq!(
        pedidos(&servidor),
        [
            (0, RECENTES, 0),
            (50, CONTEXTO, CONTEXTO),
            (521, PAGINA_DO_SALTO, 0),
            (423, PAGINA_DO_SALTO, 0),
            (325, PAGINA_DO_SALTO, 0),
            (227, PAGINA_DO_SALTO, 0),
            (129, PAGINA_DO_SALTO, 0),
        ]
    );
    // De novo: já está no banco.
    assert!(mensagens.trazer_ate(CONVERSA, 50).await.expect("sem rede"));
    assert_eq!(pedidos(&servidor).len(), 7);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_que_nao_existe_tenta_o_contexto_largo_e_nada_e_gravado() {
    let servidor = servidor_com(200).await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = nucleo(&servidor, Arc::clone(&banco));
    let mensagens = nucleo.mensagens().expect("com o banco");
    mensagens.carregar_recentes(CONVERSA).await.expect("as recentes");
    assert!(!mensagens.trazer_ate(CONVERSA, 5000).await.expect("respondeu"));
    assert_eq!(
        pedidos(&servidor),
        [
            (0, RECENTES, 0),
            (5000, CONTEXTO, CONTEXTO),
            (5000, CONTEXTO_AMPLO, CONTEXTO_AMPLO),
        ]
    );
    assert_eq!(banco.mensagens_da_conversa(CONVERSA).expect("lê").len(), 80);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_conversa_vazia_no_banco_traz_as_recentes_antes() {
    let servidor = servidor_com(600).await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = nucleo(&servidor, Arc::clone(&banco));
    let mensagens = nucleo.mensagens().expect("com o banco");
    assert!(mensagens.trazer_ate(CONVERSA, 590).await.expect("o contexto"));
    let ids: Vec<i64> = banco
        .mensagens_da_conversa(CONVERSA)
        .expect("lê")
        .iter()
        .map(|m| m.mensagem.id)
        .collect();
    assert_eq!(ids, (521..=600).collect::<Vec<_>>(), "as recentes, e a 590 nelas");
    assert_eq!(pedidos(&servidor), [(590, CONTEXTO, CONTEXTO), (0, RECENTES, 0)]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_de_outra_conversa_nao_vale() {
    // O servidor usa a referência de outra conversa só como data: vêm as desta conversa em volta,
    // sem ela.
    let servidor = ServidorHttpFalso::subir().await;
    let conversa = ConversaFalsa::new(CONVERSA, 200);
    servidor.despachar(move |r| {
        let referencia = r.parametro("mensagemreferencia").and_then(|v| v.parse::<i64>().ok());
        if r.caminho() == "/api/mensagens" && referencia == Some(7777) {
            let lista: Vec<_> = (171..=200).map(|n| conversa.mensagem(n)).collect();
            return Some(RespostaFalsa::json(200, &serde_json::Value::from(lista).to_string()));
        }
        conversa.responder(r)
    });
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = nucleo(&servidor, Arc::clone(&banco));
    let mensagens = nucleo.mensagens().expect("com o banco");
    mensagens.carregar_recentes(CONVERSA).await.expect("as recentes");
    assert!(!mensagens.trazer_ate(CONVERSA, 7777).await.expect("respondeu"));
    assert!(banco.mensagem(7777).expect("lê").is_none());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_contexto_que_chega_depois_de_a_conta_sair_nao_e_gravado() {
    let servidor = ServidorHttpFalso::subir().await;
    let conversa = ConversaFalsa::new(CONVERSA, 200);
    servidor.despachar(move |r| {
        let atrasar = r.parametro("mensagemreferencia").as_deref() == Some("100");
        conversa.responder(r).map(|resposta| {
            if atrasar {
                resposta.com_atraso(Duration::from_millis(300))
            } else {
                resposta
            }
        })
    });
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = nucleo(&servidor, Arc::clone(&banco));
    let mensagens = nucleo.mensagens().expect("com o banco").clone();
    mensagens.carregar_recentes(CONVERSA).await.expect("as recentes");

    let salto = tokio::spawn(async move { mensagens.trazer_ate(CONVERSA, 100).await });
    while servidor.recebidas_em("GET", "/api/mensagens").len() < 2 {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    banco.apagar_tudo().expect("a conta saiu");
    let achou = salto.await.expect("a tarefa").expect("a resposta veio");
    assert!(!achou);
    assert!(
        banco.mensagens_da_conversa(CONVERSA).expect("lê").is_empty(),
        "nada da conta que saiu"
    );
}
