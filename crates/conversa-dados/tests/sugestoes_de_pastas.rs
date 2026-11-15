//! As sugestões de pasta da IA (TODO 3.23, FC-225, CON-18; doc 01 §10.17.1; W `stores/pastas.ts`,
//! K `PastasViewModel`): o `PastasRepositorio` do `SyncManager`, com um servidor falso que responde
//! como o `src/sugestoesPastas.ts`.
//! - o `POST /pastas/sugerir` leva as ignoradas da pessoa na conversa, e o `GET /pastas/sugestao`
//!   consulta a análise pelo `id`, depois da pausa, até ela sair de `processando`;
//! - a recusa do servidor (sem pasta, a IA desligada), a análise perdida (404) e o `erro` da IA
//!   encerram, com o texto do servidor;
//! - as ignoradas ficam no `sync_estado`, por pessoa e conversa, sem repetir e com as últimas
//!   2000; a lista estragada vale vazia; dois "Ignorar" juntos não perdem nenhum; o "Sair da
//!   conta" (o banco apagado) as leva junto.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, ConfigSincronizacao, Estado, Nucleo, SyncManager, chave_das_ignoradas};
use conversa_modelo::pasta::{StatusSugestoes, SugestaoPasta, SugestoesPastas};
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_rede::{ErroApi, ServerConfig, Token};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, SocketFalso};
use serde_json::{Value, json};

const EU: i64 = 7;
const BRUNO: i64 = 8;
/// A direta com o Bruno.
const DIRETA: i64 = 42;
const OUTRA_DIRETA: i64 = 44;
/// A pausa entre as consultas, curta no teste (no app, 2 s).
const PAUSA: Duration = Duration::from_millis(100);
/// Quanto esperar para ter certeza de que algo **não** foi pedido.
const NADA_ACONTECE: Duration = Duration::from_millis(300);
const SEM_PASTA: &str = "Crie uma pasta antes de pedir sugestões.";
const VENCIDA: &str = "Sugestão não encontrada (pode ter expirado). Peça de novo.";

/// O que o servidor falso responde: o `POST` e cada `GET`, na ordem (o último se repete).
struct Roteiro {
    pedir: (u16, Value),
    consultas: Vec<(u16, Value)>,
}

fn analise(status: &str, analisadas: i32, sugestoes: Value, erro: &str) -> Value {
    json!({
        "id": "3f1c-a1", "conversa_id": DIRETA, "status": status, "analisadas": analisadas,
        "sugestoes": sugestoes, "erro": erro,
    })
}

fn processando() -> Value {
    analise("processando", 0, json!([]), "")
}

fn pronta() -> Value {
    analise(
        "concluido",
        12,
        json!([
            {"mensagem_id": 101, "pasta_id": 1, "autor": "Bruno Lima", "texto": "o contrato novo"},
            {"mensagem_id": 105, "pasta_id": 2, "autor": "Ana Souza", "texto": "bolo de cenoura"},
        ]),
        "",
    )
}

struct Ambiente {
    http: ServidorHttpFalso,
    roteiro: Arc<Mutex<Roteiro>>,
    _nucleo: Nucleo,
    banco: Arc<Banco>,
    sync: SyncManager,
}

async fn ambiente() -> Ambiente {
    let http = ServidorHttpFalso::subir().await;
    let roteiro = Arc::new(Mutex::new(Roteiro {
        pedir: (200, processando()),
        consultas: vec![(200, processando()), (200, pronta())],
    }));
    http.despachar({
        let roteiro = Arc::clone(&roteiro);
        move |r| {
            let mut roteiro = roteiro.lock().expect("o roteiro");
            let (status, corpo) = match (r.metodo.as_str(), r.caminho()) {
                ("POST", "/api/pastas/sugerir") => roteiro.pedir.clone(),
                ("GET", "/api/pastas/sugestao") if roteiro.consultas.len() > 1 => roteiro.consultas.remove(0),
                ("GET", "/api/pastas/sugestao") => roteiro.consultas.first().cloned()?,
                _ => (500, json!({"error": "fora do teste"})),
            };
            Some(RespostaFalsa::json(status, &corpo.to_string()))
        }
    });
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            abrir_socket: Some(SocketFalso::novo() as Arc<dyn AbrirSocket>),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    nucleo
        .servidor()
        .salvar(ServerConfig::a_partir_de(&http.url("/")).expect("endereço"))
        .expect("salva");
    nucleo.definir_token(Some(Token::new("tok-da-sessao")));
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let sync = SyncManager::novo(
        tokio::runtime::Handle::current(),
        nucleo.api().clone(),
        nucleo.tempo_real().clone(),
        Arc::clone(&banco),
        Arc::new(Estado::new(Some(EU))),
        ConfigSincronizacao::default(),
    );
    Ambiente {
        http,
        roteiro,
        _nucleo: nucleo,
        banco,
        sync,
    }
}

/// O que o `sugerir` publicou, com o instante de cada um.
type Publicado = Vec<(Instant, Result<SugestoesPastas, ErroApi>)>;

impl Ambiente {
    fn roteiro(&self, pedir: (u16, Value), consultas: Vec<(u16, Value)>) {
        *self.roteiro.lock().expect("o roteiro") = Roteiro { pedir, consultas };
    }

    /// Roda o "Sugerir pastas" até o fim e devolve o que ele publicou.
    async fn sugerir(&self, usuario_id: i64) -> Publicado {
        let publicado = Arc::new(Mutex::new(Vec::new()));
        let guardar = Arc::clone(&publicado);
        tokio::time::timeout(
            Duration::from_secs(5),
            self.sync.pastas().sugerir(usuario_id, DIRETA, PAUSA, move |r| {
                guardar.lock().expect("o publicado").push((Instant::now(), r));
            }),
        )
        .await
        .expect("a análise termina");
        std::mem::take(&mut *publicado.lock().expect("o publicado"))
    }

    fn pedidos(&self) -> Vec<Value> {
        self.http
            .recebidas_em("POST", "/api/pastas/sugerir")
            .iter()
            .map(|r| serde_json::from_str(r.corpo_texto().unwrap_or("null")).expect("o corpo"))
            .collect()
    }

    fn consultas(&self) -> Vec<String> {
        self.http
            .recebidas_em("GET", "/api/pastas/sugestao")
            .iter()
            .map(|r| r.parametro("id").unwrap_or_default())
            .collect()
    }

    fn guardado(&self, usuario_id: i64, conversa_id: i64) -> Option<String> {
        self.banco
            .ler_estado(&chave_das_ignoradas(usuario_id, conversa_id))
            .expect("o banco")
    }
}

fn status(publicado: &Publicado) -> Vec<String> {
    publicado
        .iter()
        .map(|(_, r)| match r {
            Ok(a) => format!("{:?}", a.status),
            Err(erro) => format!("erro: {}", erro.texto_do_servidor().unwrap_or("(sem texto)")),
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_analise_leva_as_ignoradas_e_e_consultada_depois_da_pausa_ate_ficar_pronta() {
    let amb = ambiente().await;
    let pastas = amb.sync.pastas();
    pastas.ignorar_sugestoes(EU, DIRETA, &[101, 102]).await;
    pastas.ignorar_sugestoes(EU, DIRETA, &[102, 103]).await;
    pastas.ignorar_sugestoes(EU, OUTRA_DIRETA, &[900]).await;
    pastas.ignorar_sugestoes(BRUNO, DIRETA, &[800]).await;

    let publicado = amb.sugerir(EU).await;
    assert_eq!(status(&publicado), ["Processando", "Processando", "Concluido"]);
    assert_eq!(
        amb.pedidos(),
        [json!({"conversa_id": DIRETA, "ignorar": [101, 102, 103]})],
        "as ignoradas desta pessoa nesta conversa"
    );
    assert_eq!(amb.consultas(), ["3f1c-a1", "3f1c-a1"], "pelo id da análise");
    for par in publicado.windows(2) {
        assert!(par[1].0 - par[0].0 >= PAUSA, "com a pausa entre as consultas");
    }
    let Ok(ultima) = &publicado[2].1 else {
        panic!("a análise pronta");
    };
    assert_eq!(ultima.analisadas, 12);
    assert_eq!(
        ultima.sugestoes,
        [
            SugestaoPasta {
                mensagem_id: 101,
                pasta_id: 1,
                autor: "Bruno Lima".into(),
                texto: "o contrato novo".into(),
            },
            SugestaoPasta {
                mensagem_id: 105,
                pasta_id: 2,
                autor: "Ana Souza".into(),
                texto: "bolo de cenoura".into(),
            },
        ]
    );
    tokio::time::sleep(NADA_ACONTECE).await;
    assert_eq!(amb.consultas().len(), 2, "pronta: para de consultar");

    // Já pronta no pedido (nada a analisar): nenhuma consulta. A outra pessoa leva as dela.
    amb.roteiro((200, analise("concluido", 0, json!([]), "")), vec![]);
    let publicado = amb.sugerir(BRUNO).await;
    assert_eq!(status(&publicado), ["Concluido"]);
    assert_eq!(amb.pedidos()[1], json!({"conversa_id": DIRETA, "ignorar": [800]}));
    tokio::time::sleep(NADA_ACONTECE).await;
    assert_eq!(amb.consultas().len(), 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_recusa_a_analise_perdida_e_o_erro_da_ia_encerram_com_o_texto_do_servidor() {
    let amb = ambiente().await;

    // Sem pasta que eu enxergue na conversa: o 400 encerra, sem consultar. Sem ignoradas, `[]`.
    amb.roteiro((400, json!({"error": SEM_PASTA})), vec![]);
    let publicado = amb.sugerir(EU).await;
    assert_eq!(status(&publicado), [format!("erro: {SEM_PASTA}")]);
    assert_eq!(amb.pedidos(), [json!({"conversa_id": DIRETA, "ignorar": []})]);
    assert!(amb.consultas().is_empty());

    // O servidor reiniciou e a análise se perdeu: o 404 encerra.
    amb.roteiro((200, processando()), vec![(404, json!({"error": VENCIDA}))]);
    let publicado = amb.sugerir(EU).await;
    assert_eq!(
        status(&publicado),
        ["Processando".to_owned(), format!("erro: {VENCIDA}")]
    );
    tokio::time::sleep(NADA_ACONTECE).await;
    assert_eq!(amb.consultas().len(), 1, "a perdida não é consultada de novo");

    // A IA respondeu com erro: o texto dela vem no `erro`.
    amb.roteiro(
        (200, processando()),
        vec![(200, analise("erro", 0, json!([]), "A IA não respondeu."))],
    );
    let publicado = amb.sugerir(EU).await;
    assert_eq!(status(&publicado), ["Processando", "Erro"]);
    let Ok(com_erro) = &publicado[1].1 else {
        panic!("a análise com erro");
    };
    assert_eq!(com_erro.status, StatusSugestoes::Erro);
    assert_eq!(com_erro.erro, "A IA não respondeu.");
    tokio::time::sleep(NADA_ACONTECE).await;
    assert_eq!(amb.consultas().len(), 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn as_ignoradas_ficam_por_pessoa_e_conversa_com_as_ultimas_2000_e_saem_com_a_conta() {
    let amb = ambiente().await;
    let pastas = amb.sync.pastas();

    // No `sync_estado`, uma lista JSON por pessoa e conversa, sem repetir.
    pastas.ignorar_sugestoes(EU, DIRETA, &[5, 3, 5]).await;
    pastas.ignorar_sugestoes(EU, DIRETA, &[]).await;
    assert_eq!(amb.guardado(EU, DIRETA).as_deref(), Some("[5,3]"));
    assert_eq!(chave_das_ignoradas(EU, DIRETA), "sugestoes_ignoradas.7.42");
    assert_eq!(amb.guardado(BRUNO, DIRETA), None);
    assert_eq!(pastas.sugestoes_ignoradas(EU, OUTRA_DIRETA).await, Vec::<i64>::new());

    // As últimas 2000: as mais antigas saem.
    let muitas: Vec<i64> = (1000..2999).collect();
    pastas.ignorar_sugestoes(EU, DIRETA, &muitas).await;
    let guardadas = pastas.sugestoes_ignoradas(EU, DIRETA).await;
    assert_eq!(guardadas.len(), 2000);
    assert_eq!(&guardadas[..2], [3, 1000], "o 5 saiu primeiro");
    assert_eq!(guardadas.last(), Some(&2998));

    // A lista estragada vale vazia, e o próximo "Ignorar" começa de novo.
    amb.banco
        .gravar_estado(&chave_das_ignoradas(EU, OUTRA_DIRETA), "não é lista")
        .expect("grava");
    assert!(pastas.sugestoes_ignoradas(EU, OUTRA_DIRETA).await.is_empty());
    amb.banco
        .gravar_estado(&chave_das_ignoradas(EU, OUTRA_DIRETA), r#"[1,"x",2.5,3]"#)
        .expect("grava");
    assert_eq!(
        pastas.sugestoes_ignoradas(EU, OUTRA_DIRETA).await,
        [1, 3],
        "só os números"
    );
    amb.banco
        .gravar_estado(&chave_das_ignoradas(EU, OUTRA_DIRETA), "{}")
        .expect("grava");
    pastas.ignorar_sugestoes(EU, OUTRA_DIRETA, &[7]).await;
    assert_eq!(amb.guardado(EU, OUTRA_DIRETA).as_deref(), Some("[7]"));

    // Vários "Ignorar" juntos: nenhum se perde.
    let juntos: Vec<_> = (0..20)
        .map(|i| {
            let sync = amb.sync.clone();
            tokio::spawn(async move { sync.pastas().ignorar_sugestoes(BRUNO, DIRETA, &[i]).await })
        })
        .collect();
    for tarefa in juntos {
        tarefa.await.expect("a tarefa");
    }
    let mut do_bruno = pastas.sugestoes_ignoradas(BRUNO, DIRETA).await;
    do_bruno.sort_unstable();
    assert_eq!(do_bruno, (0..20).collect::<Vec<i64>>());

    // O "Sair da conta" apaga o banco: as ignoradas vão junto.
    let banco = Arc::clone(&amb.banco);
    tokio::task::spawn_blocking(move || banco.apagar_tudo())
        .await
        .expect("a tarefa")
        .expect("apaga");
    assert!(pastas.sugestoes_ignoradas(EU, DIRETA).await.is_empty());
    assert_eq!(amb.guardado(BRUNO, DIRETA), None);
}
