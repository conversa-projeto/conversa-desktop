//! Teste da 3.3 (`TODO.md`, FC-301, MSG-01; ≈ K `MensagensRepositorio.kt`): o
//! `MensagensRepositorio`, com o banco em memória e a [`ConversaFalsa`] no servidor falso do
//! `conversa-testes` (nada sai da máquina).
//!
//! - abrir traz as 80 mais recentes; rolar para cima traz 60 até a primeira salva, sem a repetida,
//!   até vir menos que o pedido (o começo da conversa);
//! - depois de um salto, rolar para baixo traz 60 a partir da última salva, até a mais nova;
//! - quem observa a conversa recebe a lista do banco, na ordem do chat, a cada escrita (as cargas
//!   daqui e a de outro, como a sincronização);
//! - quem gravou e espera o [`conversa_dados::EmDia`] acha a lista já com o que gravou (3.15);
//! - a resposta que chega depois de a conta sair não é gravada;
//! - a mensagem do servidor com o id ≤ 0 (a marca da minha ainda saindo) fica de fora: no banco,
//!   nas respostas da postagem e na pasta aberta (as sobras da rodada 4, registro `2026-11-15-39`).

use std::sync::Arc;
use std::time::Duration;

use conversa_banco::{Banco, MensagemCompleta, MensagemEntidade};
use conversa_dados::{ConfigDoNucleo, ListaDeMensagens, Nucleo, PAGINA, Pagina, RECENTES};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_testes::{ConversaFalsa, RequisicaoRecebida, RespostaFalsa, ServidorHttpFalso};
use time::macros::datetime;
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
async fn abrir_traz_as_recentes_e_rolar_traz_as_anteriores_ate_o_comeco() {
    let servidor = servidor_com(200).await;
    let nucleo = nucleo(&servidor, Arc::new(Banco::em_memoria().expect("banco")));
    let mensagens = nucleo.mensagens().expect("com o banco, as mensagens");
    let observacao = mensagens.observar(CONVERSA);
    let mut lista = observacao.assinar();
    esperar(&mut lista, <[i64]>::is_empty).await;

    let pagina = mensagens.carregar_recentes(CONVERSA).await.expect("as recentes");
    assert_eq!(
        pagina,
        Pagina {
            novas: 80,
            ponta: false
        }
    );
    assert_eq!(
        esperar(&mut lista, |l| l.len() == 80).await,
        (121..=200).collect::<Vec<_>>()
    );
    assert_eq!(pedidos(&servidor), [(0, RECENTES, 0)]);

    // Para cima: 60 até a primeira salva, que vem junto e não conta.
    let pagina = mensagens.carregar_anteriores(CONVERSA).await.expect("as anteriores");
    assert_eq!(
        pagina,
        Pagina {
            novas: 59,
            ponta: false
        }
    );
    assert_eq!(
        esperar(&mut lista, |l| l.len() == 139).await,
        (62..=200).collect::<Vec<_>>()
    );
    let pagina = mensagens.carregar_anteriores(CONVERSA).await.expect("as anteriores");
    assert_eq!(
        pagina,
        Pagina {
            novas: 59,
            ponta: false
        }
    );
    // O começo: vieram 3 de 60.
    let pagina = mensagens.carregar_anteriores(CONVERSA).await.expect("as anteriores");
    assert_eq!(pagina, Pagina { novas: 2, ponta: true });
    assert_eq!(
        esperar(&mut lista, |l| l.len() == 200).await,
        (1..=200).collect::<Vec<_>>()
    );
    assert_eq!(
        pedidos(&servidor),
        [(0, RECENTES, 0), (121, PAGINA, 0), (62, PAGINA, 0), (3, PAGINA, 0)]
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sem_nada_salvo_as_anteriores_e_as_seguintes_sao_as_recentes() {
    let servidor = servidor_com(30).await;
    let nucleo = nucleo(&servidor, Arc::new(Banco::em_memoria().expect("banco")));
    let mensagens = nucleo.mensagens().expect("com o banco");

    let pagina = mensagens.carregar_anteriores(CONVERSA).await.expect("as recentes");
    assert_eq!(pagina, Pagina { novas: 30, ponta: true }, "a conversa inteira cabe");
    let outro = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo2 = self::nucleo(&servidor, outro);
    let pagina = nucleo2
        .mensagens()
        .expect("com o banco")
        .carregar_seguintes(CONVERSA)
        .await
        .expect("as recentes");
    assert_eq!(pagina, Pagina { novas: 30, ponta: true });
    assert_eq!(pedidos(&servidor), [(0, RECENTES, 0), (0, RECENTES, 0)]);
}

/// A mensagem `id` como a sincronização (ou um salto) a teria gravado.
fn salva(id: i64) -> MensagemCompleta {
    let data = datetime!(2026-11-01 00:00 UTC) + time::Duration::minutes(id);
    MensagemCompleta {
        mensagem: MensagemEntidade {
            id,
            conversa_id: CONVERSA,
            remetente_id: 8,
            remetente: "Bruno".into(),
            inserida: data,
            visivel_em: None,
            excluida_em: None,
            data_efetiva: data,
            referencia_json: None,
            recebida: true,
            visualizada: true,
            reproduzida: false,
            enviando: false,
            falhou: false,
            postagem_json: None,
            confirmacao_json: None,
            postagem_id: None,
            pastas: Vec::new(),
        },
        conteudos: Vec::new(),
        reacoes: Vec::new(),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn depois_de_um_salto_rolar_para_baixo_traz_as_seguintes_ate_a_mais_nova() {
    let servidor = servidor_com(200).await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = nucleo(&servidor, Arc::clone(&banco));
    let mensagens = nucleo.mensagens().expect("com o banco");
    // O salto trouxe da 50 à 60.
    banco
        .salvar_completas(&(50..=60).map(salva).collect::<Vec<_>>())
        .expect("salvar");
    let observacao = mensagens.observar(CONVERSA);
    let mut lista = observacao.assinar();
    esperar(&mut lista, |l| l.len() == 11).await;

    let pagina = mensagens.carregar_seguintes(CONVERSA).await.expect("as seguintes");
    assert_eq!(
        pagina,
        Pagina {
            novas: 59,
            ponta: false
        }
    );
    let pagina = mensagens.carregar_seguintes(CONVERSA).await.expect("as seguintes");
    assert_eq!(
        pagina,
        Pagina {
            novas: 59,
            ponta: false
        }
    );
    let pagina = mensagens.carregar_seguintes(CONVERSA).await.expect("as seguintes");
    assert_eq!(
        pagina,
        Pagina { novas: 22, ponta: true },
        "da 178 à 200: menos que o pedido"
    );
    assert_eq!(
        esperar(&mut lista, |l| l.len() == 151).await,
        (50..=200).collect::<Vec<_>>()
    );
    assert_eq!(
        pedidos(&servidor),
        [(60, 0, PAGINA), (119, 0, PAGINA), (178, 0, PAGINA)]
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn depois_da_espera_a_lista_ja_tem_o_que_a_carga_gravou() {
    let servidor = servidor_com(30).await;
    let nucleo = nucleo(&servidor, Arc::new(Banco::em_memoria().expect("banco")));
    let mensagens = nucleo.mensagens().expect("com o banco");
    let observacao = mensagens.observar(CONVERSA);
    let lista = observacao.assinar();
    let em_dia = observacao.em_dia();

    // Sem gravação nenhuma, a espera não segura (a primeira leitura basta).
    tokio::time::timeout(PRAZO, em_dia.esperar())
        .await
        .expect("sem gravação, não espera");

    // A carga grava as 30; depois da espera, a lista publicada já as tem, sem esperar mais nada.
    for _ in 0..5 {
        mensagens.carregar_recentes(CONVERSA).await.expect("as recentes");
        tokio::time::timeout(PRAZO, em_dia.esperar())
            .await
            .expect("a releitura vem");
        let ids: Option<Vec<i64>> = lista.borrow().as_ref().map(|l| l.iter().map(|m| m.id).collect());
        assert_eq!(ids, Some((1..=30).collect()), "a lista em dia com a carga");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_lista_segue_o_banco_e_a_observacao_cai_com_quem_a_guarda() {
    let servidor = servidor_com(10).await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = nucleo(&servidor, Arc::clone(&banco));
    let mensagens = nucleo.mensagens().expect("com o banco");
    let observacao = mensagens.observar(CONVERSA);
    let mut lista = observacao.assinar();
    esperar(&mut lista, <[i64]>::is_empty).await;

    // Outro escreve (a sincronização com uma mensagem nova; uma otimista saindo).
    banco.salvar_completas(&[salva(5)]).expect("salvar");
    assert_eq!(esperar(&mut lista, |l| !l.is_empty()).await, [5]);
    let mut otimista = salva(-1);
    otimista.mensagem.enviando = true;
    otimista.mensagem.inserida = datetime!(2026-10-01 00:00 UTC);
    otimista.mensagem.data_efetiva = otimista.mensagem.inserida;
    banco.salvar_completas(&[otimista, salva(3)]).expect("salvar");
    assert_eq!(
        esperar(&mut lista, |l| l.len() == 3).await,
        [3, 5, -1],
        "a otimista no fim"
    );
    let primeira = lista.borrow().clone().expect("a lista");
    assert!(primeira[2].enviando);
    assert_eq!(primeira[0].remetente, "Bruno");

    // A observação cai: a escrita seguinte não relê mais nada para ela.
    drop(observacao);
    banco.salvar_completas(&[salva(4)]).expect("salvar");
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(lista.borrow().as_ref().map(|l| l.len()), Some(3));
    // Outra observação da mesma conversa lê tudo de novo.
    let outra = mensagens.observar(CONVERSA);
    assert_eq!(esperar(&mut outra.assinar(), |l| l.len() == 4).await, [3, 4, 5, -1]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_resposta_que_chega_depois_de_a_conta_sair_nao_e_gravada() {
    let servidor = ServidorHttpFalso::subir().await;
    let conversa = ConversaFalsa::new(CONVERSA, 100);
    servidor.despachar(move |r| {
        conversa
            .responder(r)
            .map(|resposta| resposta.com_atraso(Duration::from_millis(300)))
    });
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = nucleo(&servidor, Arc::clone(&banco));
    let mensagens = nucleo.mensagens().expect("com o banco").clone();

    let carga = tokio::spawn(async move { mensagens.carregar_recentes(CONVERSA).await });
    while servidor.recebidas_em("GET", "/api/mensagens").is_empty() {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    banco.apagar_tudo().expect("a conta saiu");
    let pagina = carga.await.expect("a tarefa").expect("a resposta veio");
    assert_eq!(pagina, Pagina { novas: 0, ponta: true });
    assert!(
        banco.mensagens_da_conversa(CONVERSA).expect("lê").is_empty(),
        "nada da conta que saiu"
    );
}

/// Uma mensagem do Bruno na conversa, como o servidor manda, com um áudio no `local:` de um
/// arquivo do computador.
fn com_o_local(id: i64, segundo: i64, postagem_id: Option<i64>) -> serde_json::Value {
    serde_json::json!({
        "id": id, "remetente_id": 8, "remetente": "Bruno", "conversa_id": CONVERSA,
        "inserida": format!("2026-11-15T12:00:{segundo:02}.000Z"), "postagem_id": postagem_id,
        "conteudos": [{"id": 1000 + segundo, "ordem": 1, "tipo": 4, "conteudo": "local:C:/Users/ana/audio.webm"}],
    })
}

/// O id ≤ 0 é a marca da minha ainda saindo, e só com ele o `local:` vira o arquivo do computador.
/// A do servidor com esse id fica de fora nos três caminhos que trazem mensagens do servidor: o
/// `GET /mensagens` (que vai ao banco, onde trocaria a otimista de mesmo id), as respostas da
/// postagem (3.18) e a pasta aberta (3.22), que não vão ao banco.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_mensagem_do_servidor_com_o_id_negativo_fica_de_fora_no_banco_nas_respostas_e_na_pasta() {
    const POSTAGEM: i64 = 50;
    let servidor = ServidorHttpFalso::subir().await;
    let lista = |itens: Vec<serde_json::Value>| RespostaFalsa::json(200, &serde_json::Value::from(itens).to_string());
    servidor.despachar(move |r| match (r.metodo.as_str(), r.caminho()) {
        ("GET", "/api/mensagens") => Some(lista(vec![
            com_o_local(-1, 1, None),
            com_o_local(5, 2, None),
            com_o_local(0, 3, None),
        ])),
        ("GET", "/api/postagem/respostas") => Some(lista(vec![
            com_o_local(-2, 4, Some(POSTAGEM)),
            com_o_local(6, 5, Some(POSTAGEM)),
        ])),
        ("GET", "/api/pasta/mensagens") => Some(lista(vec![com_o_local(7, 6, None), com_o_local(-3, 7, None)])),
        _ => None,
    });
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = nucleo(&servidor, Arc::clone(&banco));
    let mensagens = nucleo.mensagens().expect("com o banco");

    mensagens.carregar_recentes(CONVERSA).await.expect("a resposta veio");
    let salvas: Vec<i64> = banco
        .mensagens_da_conversa(CONVERSA)
        .expect("lê")
        .iter()
        .map(|m| m.mensagem.id)
        .collect();
    assert_eq!(salvas, vec![5], "no banco, só a com o id do servidor");

    let respostas = mensagens
        .respostas_da_postagem(CONVERSA, POSTAGEM)
        .await
        .expect("as respostas");
    assert_eq!(respostas.iter().map(|m| m.id).collect::<Vec<_>>(), vec![6]);

    let da_pasta = nucleo
        .pastas()
        .expect("com o banco")
        .mensagens(3, 0)
        .await
        .expect("a pasta");
    assert_eq!(da_pasta.iter().map(|m| m.id).collect::<Vec<_>>(), vec![7]);
}
