//! Teste da 2.6 (`TODO.md`, FC-204, CON-01): o `ConversasRepositorio`, a lista de conversas que
//! a tela mostra. Ela segue o banco local (como o Room no Kotlin), e o `GET /conversas` troca a
//! cópia local. Com o servidor falso do `conversa-testes` (nada sai da máquina).

use std::sync::Arc;
use std::time::Duration;

use conversa_banco::{Banco, ConversaEntidade};
use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_modelo::conversa::{Conversa, TipoConversa};
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, fixtures};
use tokio::sync::watch;

const PRAZO: Duration = Duration::from_secs(5);

fn nucleo(servidor: &ServidorHttpFalso, banco: Option<Arc<Banco>>) -> Nucleo {
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            banco,
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    let config = ServerConfig::a_partir_de(&servidor.url("/")).expect("endereço");
    nucleo.servidor().salvar(config).expect("servidor salvo");
    nucleo
}

/// Espera a lista cumprir `pronto` (a publicação pelo aviso do banco é na hora, mas vem de outra
/// thread).
async fn esperar(lista: &mut watch::Receiver<Vec<Conversa>>, pronto: impl Fn(&[Conversa]) -> bool) -> Vec<Conversa> {
    let espera = async {
        loop {
            {
                let atual = lista.borrow_and_update();
                if pronto(&atual) {
                    return atual.clone();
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

fn ids(lista: &[Conversa]) -> Vec<i64> {
    let mut ids: Vec<i64> = lista.iter().map(|c| c.id).collect();
    ids.sort_unstable();
    ids
}

fn entidade(id: i64, descricao: &str) -> ConversaEntidade {
    ConversaEntidade {
        id,
        tipo: 2,
        descricao: Some(descricao.into()),
        nome: None,
        destinatario_id: None,
        ultima_mensagem_id: 0,
        ultima_mensagem_em: None,
        ultima_mensagem_texto: None,
        nao_lidas: 0,
        fixada_ordem: None,
        arquivada_em: None,
        avatar_url: None,
        emoji: None,
        chamada: false,
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn atualizar_traz_a_lista_do_servidor_para_o_banco_e_a_tela() {
    let servidor = ServidorHttpFalso::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = nucleo(&servidor, Some(Arc::clone(&banco)));
    let conversas = nucleo.conversas();
    assert!(!*conversas.assinar_carregada().borrow(), "antes da primeira carga");

    servidor.responder(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json")));
    conversas.atualizar().await.expect("a lista veio");

    assert_eq!(servidor.recebidas_em("GET", "/api/conversas").len(), 1);
    let lista = esperar(&mut conversas.assinar(), |l| l.len() == 3).await;
    assert_eq!(ids(&lista), [42, 43, 44]);
    let bruno = lista.iter().find(|c| c.id == 42).expect("a direta");
    assert_eq!(bruno.tipo, TipoConversa::Direta);
    assert_eq!(bruno.titulo(), "Bruno Lima");
    assert_eq!(bruno.ultima_mensagem_texto.as_deref(), Some("oi @[Ana](7)"));
    assert_eq!(bruno.nao_lidas, 3);
    assert_eq!(bruno.fixada_ordem, Some(1));
    assert!(lista.iter().find(|c| c.id == 43).expect("a arquivada").arquivada());
    assert!(*conversas.assinar_carregada().borrow());
    // A cópia local é a mesma.
    let no_banco: Vec<i64> = banco.conversas().expect("lê").iter().map(|e| e.id).collect();
    assert_eq!(no_banco, [42, 43, 44]);

    // A próxima carga troca tudo: quem não veio saiu (a conversa que a pessoa deixou).
    servidor.responder(RespostaFalsa::json(200, &fixtures::ler("conversas-atuais.json")));
    conversas.atualizar().await.expect("a lista veio");
    let lista = esperar(&mut conversas.assinar(), |l| ids(l) == [3, 15, 42]).await;
    let grupo = lista.iter().find(|c| c.id == 3).expect("o grupo");
    assert_eq!(grupo.titulo(), "Grupo criado pelo B", "a descrição aparada");
    let ligacao = lista.iter().find(|c| c.id == 15).expect("o chat da ligação");
    assert!(ligacao.chamada);
    assert_eq!(ligacao.emoji.as_deref(), Some("🎉"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_lista_segue_qualquer_escrita_no_banco() {
    let servidor = ServidorHttpFalso::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = nucleo(&servidor, Some(Arc::clone(&banco)));
    let mut lista = nucleo.conversas().assinar();

    // Outro caminho grava (a ressincronização, os eventos do socket da 2.7): a lista acompanha.
    banco
        .salvar_conversas(&[entidade(7, "Projeto"), entidade(8, "Família")])
        .expect("grava");
    let atual = esperar(&mut lista, |l| l.len() == 2).await;
    assert_eq!(ids(&atual), [7, 8]);
    banco.remover_conversa(7).expect("remove");
    let atual = esperar(&mut lista, |l| l.len() == 1).await;
    assert_eq!(ids(&atual), [8]);
    assert_eq!(
        servidor.recebidas_em("GET", "/api/conversas").len(),
        0,
        "nada foi à rede"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn carregar_mostra_a_copia_local_antes_da_rede() {
    let servidor = ServidorHttpFalso::subir().await;
    let pasta = tempfile::tempdir().expect("pasta");
    let arquivo = pasta.path().join("conversa.db");
    {
        let banco = Banco::abrir(&arquivo).expect("banco");
        banco.salvar_conversas(&[entidade(5, "Guardada")]).expect("grava");
    }
    // O app reabre: a lista da sessão anterior aparece sem esperar o servidor.
    let banco = Arc::new(Banco::abrir(&arquivo).expect("banco de novo"));
    let nucleo = nucleo(&servidor, Some(banco));
    assert!(nucleo.conversas().atuais().is_empty());
    nucleo.conversas().carregar().await;
    assert_eq!(ids(&nucleo.conversas().atuais()), [5]);
    assert!(
        !*nucleo.conversas().assinar_carregada().borrow(),
        "o cache não é a carga da sessão"
    );
    assert_eq!(servidor.recebidas_em("GET", "/api/conversas").len(), 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_erro_volta_para_a_tela_e_a_lista_de_antes_fica() {
    let servidor = ServidorHttpFalso::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = nucleo(&servidor, Some(Arc::clone(&banco)));
    servidor.responder(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json")));
    nucleo.conversas().atualizar().await.expect("a lista veio");
    esperar(&mut nucleo.conversas().assinar(), |l| l.len() == 3).await;

    servidor.responder(RespostaFalsa::json(500, r#"{"error":"falhou"}"#));
    assert!(nucleo.conversas().atualizar().await.is_err());
    assert_eq!(ids(&nucleo.conversas().atuais()), [42, 43, 44], "a lista de antes fica");
    assert_eq!(banco.conversas().expect("lê").len(), 3);
    assert!(
        *nucleo.conversas().assinar_carregada().borrow(),
        "a carga terminou, com erro"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sem_banco_a_lista_fica_na_memoria() {
    let servidor = ServidorHttpFalso::subir().await;
    let nucleo = nucleo(&servidor, None);
    servidor.responder(RespostaFalsa::json(200, &fixtures::ler("conversas.json")));
    nucleo.conversas().atualizar().await.expect("a lista veio");
    assert_eq!(nucleo.conversas().atuais().len(), 13);
    // O carregar sem banco não muda nada.
    nucleo.conversas().carregar().await;
    assert_eq!(nucleo.conversas().atuais().len(), 13);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sair_da_conta_esvazia_a_lista_e_a_proxima_sessao_comeca_carregando() {
    let servidor = ServidorHttpFalso::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = nucleo(&servidor, Some(Arc::clone(&banco)));
    servidor.responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
    nucleo
        .autenticacao()
        .entrar("ana.souza", "senha-do-teste-da-lista")
        .await
        .expect("login aceito");
    servidor.responder(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json")));
    nucleo.conversas().atualizar().await.expect("a lista veio");
    esperar(&mut nucleo.conversas().assinar(), |l| l.len() == 3).await;

    nucleo.sair_da_conta().await;

    assert!(nucleo.conversas().atuais().is_empty());
    assert!(banco.conversas().expect("lê").is_empty());
    assert!(!*nucleo.conversas().assinar_carregada().borrow());
}

/// A carga que estava no ar quando a sessão acabou não traz a lista de volta: os dados da conta
/// não voltam ao disco depois do "Sair da conta" (2.4, W2; achado no fecho da Etapa 2, 2.31).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_carga_no_ar_quando_a_sessao_acaba_nao_volta_ao_banco() {
    let servidor = ServidorHttpFalso::subir().await;
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = nucleo(&servidor, Some(Arc::clone(&banco)));
    servidor.responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
    nucleo
        .autenticacao()
        .entrar("ana.souza", "senha-do-teste-da-lista")
        .await
        .expect("login aceito");
    servidor.responder(
        RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json")).com_atraso(Duration::from_millis(400)),
    );
    let carga = tokio::spawn({
        let conversas = nucleo.conversas().clone();
        async move { conversas.atualizar().await }
    });
    // O pedido chegou ao servidor, e a resposta ainda não voltou: a sessão acaba no meio.
    let chegou = async {
        while servidor.recebidas_em("GET", "/api/conversas").is_empty() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(PRAZO, chegou).await.expect("o pedido chegou");
    nucleo.sair_da_conta().await;
    let _ = carga.await.expect("a carga terminou");

    // Um pouco depois, nada voltou.
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(banco.conversas().expect("lê").is_empty(), "a lista voltou ao banco");
    assert!(nucleo.conversas().atuais().is_empty(), "a lista voltou à tela");
}
