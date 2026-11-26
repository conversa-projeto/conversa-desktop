//! Teste da 7.20 (`TODO.md`, FC-522, ENV-26; ≈ K `MensagensTest.kt`, o envio com
//! `PostagemEnvio.Nova`): a postagem nova do grupo pelo `EnvioMensagens::postar`, com o banco local
//! e o servidor falso do `conversa-testes` (nada sai da máquina).
//! - o `PUT /mensagem` leva a `postagem {titulo}` com o título aparado (e o vazio vai `{}`);
//! - a otimista já é o cartão da postagem (sem resposta) no fluxo do chat, e a real toma o lugar
//!   dela;
//! - o título longo vai cortado em 150; a postagem com a citação leva as duas;
//! - os outros envios continuam sem a `postagem`;
//! - a figurinha (7.13, `EnvioMensagens::enviar_figurinha`, pela mesma fila e o mesmo servidor
//!   falso): só a do catálogo vai, como o conteúdo tipo 7 sozinho; a desconhecida não sai.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use conversa_banco::Banco;
use conversa_dados::{ConfigDoEnvio, ConfigDoNucleo, ErroEnvio, ListaDeMensagens, Nucleo, Observacao};
use conversa_modelo::Segredo;
use conversa_modelo::mensagem::{Conteudo, Mensagem, Postagem, StatusTranscricao, TipoConteudo};
use conversa_modelo::sessao::Sessao;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_testes::{RelogioControlado, RequisicaoRecebida, RespostaFalsa, ServidorHttpFalso};
use time::OffsetDateTime;
use time::macros::datetime;
use tokio::sync::watch;

const EU: i64 = 7;
const CONVERSA: i64 = 42;
const PRAZO: Duration = Duration::from_secs(5);
const AGORA: OffsetDateTime = datetime!(2026-11-24 14:00:00 UTC);
/// O primeiro id que o servidor dá.
const PRIMEIRO_ID: i64 = 301;
/// A espera da resposta: o bastante para o teste olhar a otimista antes dela.
const LENTA: Duration = Duration::from_millis(400);

/// O que o servidor falso guardou: os corpos dos `PUT /mensagem`, com o id dado a cada um.
type Gravadas = Arc<Mutex<Vec<(i64, serde_json::Value)>>>;

struct Servidor {
    http: ServidorHttpFalso,
    gravadas: Gravadas,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let gravadas: Gravadas = Arc::default();
        http.despachar({
            let gravadas = Arc::clone(&gravadas);
            move |r| responder(r, &gravadas)
        });
        Self { http, gravadas }
    }

    /// Os corpos gravados, na ordem (uma cópia: a referência seguraria o cadeado).
    fn corpos(&self) -> Vec<serde_json::Value> {
        self.gravadas
            .lock()
            .expect("gravadas")
            .iter()
            .map(|(_, corpo)| corpo.clone())
            .collect()
    }
}

/// O `PUT /mensagem` grava e responde depois de [`LENTA`]; o `GET /mensagens` da real devolve a
/// mensagem gravada com a `postagem` do servidor (o resumo sem resposta) quando ela foi postada.
fn responder(r: &RequisicaoRecebida, gravadas: &Mutex<Vec<(i64, serde_json::Value)>>) -> Option<RespostaFalsa> {
    match (r.metodo.as_str(), r.caminho()) {
        ("PUT", "/api/mensagem") => {
            let corpo: serde_json::Value =
                serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("o corpo é JSON");
            let mut gravadas = gravadas.lock().expect("gravadas");
            let id = PRIMEIRO_ID + gravadas.len() as i64;
            gravadas.push((id, corpo));
            Some(
                RespostaFalsa::json(
                    200,
                    &format!(
                        r#"{{"id":{id},"usuario_id":{EU},"conversa_id":{CONVERSA},"inserida":"2026-11-24T14:00:01.000Z","alterada":null,"visivel_em":null,"excluida_em":null,"excluida_por":null,"mensagem_referencia":null}}"#
                    ),
                )
                .com_atraso(LENTA),
            )
        }
        ("GET", "/api/mensagens") => {
            let referencia: i64 = r
                .parametro("mensagemreferencia")
                .and_then(|v| v.parse().ok())
                .unwrap_or_default();
            let gravadas = gravadas.lock().expect("gravadas");
            let lista: Vec<serde_json::Value> = gravadas
                .iter()
                .filter(|(id, _)| *id == referencia)
                .map(|(id, corpo)| {
                    let mut real = serde_json::json!({
                        "id": id,
                        "remetente_id": EU,
                        "remetente": "Ana",
                        "conversa_id": CONVERSA,
                        "inserida": "2026-11-24T14:00:01.000Z",
                        "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": corpo["conteudos"][0]["conteudo"]}],
                    });
                    if let Some(postagem) = corpo.get("postagem") {
                        real["postagem"] = serde_json::json!({
                            "titulo": postagem.get("titulo").cloned().unwrap_or(serde_json::Value::Null),
                            "respostas": 0,
                            "nao_lidas": 0,
                            "ultimas": [],
                        });
                    }
                    real
                })
                .collect();
            Some(RespostaFalsa::json(200, &serde_json::Value::from(lista).to_string()))
        }
        ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, "[]")),
        _ => None,
    }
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

/// O núcleo na conta, com o banco em memória e o relógio parado em [`AGORA`].
async fn montar(servidor: &Servidor) -> Nucleo {
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            banco: Some(Arc::new(Banco::em_memoria().expect("banco"))),
            relogio: Some(Arc::new(RelogioControlado::em(AGORA))),
            envio: ConfigDoEnvio {
                primeira_espera: Duration::from_millis(50),
                espera_maxima: Duration::from_millis(200),
            },
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    nucleo
        .servidor()
        .salvar(ServerConfig::a_partir_de(&servidor.http.url("/")).expect("endereço"))
        .expect("servidor salvo");
    nucleo.sessao().salvar(sessao()).await;
    let mut atual = nucleo.usuario();
    tokio::time::timeout(PRAZO, atual.wait_for(|u| *u == Some(EU)))
        .await
        .expect("o usuário da sessão")
        .expect("o estado existe");
    nucleo
}

fn observar(nucleo: &Nucleo) -> (Observacao, watch::Receiver<Option<ListaDeMensagens>>) {
    let observacao = nucleo.mensagens().expect("com banco").observar(CONVERSA);
    let lista = observacao.assinar();
    (observacao, lista)
}

/// Espera a lista observada cumprir `pronto` e a devolve.
async fn esperar(
    lista: &mut watch::Receiver<Option<ListaDeMensagens>>,
    pronto: impl Fn(&[Mensagem]) -> bool,
) -> ListaDeMensagens {
    let espera = async {
        loop {
            {
                let atual = lista.borrow_and_update();
                if let Some(mensagens) = atual.as_ref()
                    && pronto(mensagens)
                {
                    return Arc::clone(mensagens);
                }
            }
            lista.changed().await.expect("a observação continua");
        }
    };
    tokio::time::timeout(PRAZO, espera)
        .await
        .expect("a lista não chegou ao esperado")
}

async fn esperar_os_puts(servidor: &Servidor, quantos: usize) {
    let prazo = tokio::time::Instant::now() + PRAZO;
    while servidor.corpos().len() < quantos {
        assert!(
            tokio::time::Instant::now() < prazo,
            "os {quantos} PUT não chegaram em 5 s"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

fn ids(lista: &[Mensagem]) -> Vec<i64> {
    lista.iter().map(|m| m.id).collect()
}

/// A mensagem citada (7.4): a do Bruno, com um texto.
fn citada(id: i64) -> Mensagem {
    Mensagem {
        id,
        remetente_id: 8,
        remetente: "Bruno".into(),
        conversa_id: CONVERSA,
        inserida: datetime!(2026-11-24 09:40:00 UTC),
        visivel_em: None,
        excluida_em: None,
        referencia: None,
        recebida: true,
        visualizada: true,
        reproduzida: false,
        conteudos: vec![Conteudo {
            id: Some(900),
            ordem: 1,
            tipo: TipoConteudo::Texto,
            conteudo: "Quem leva o bolo?".into(),
            nome: String::new(),
            extensao: String::new(),
            transcricao_status: StatusTranscricao::Nenhuma,
            transcricao: String::new(),
            chat_chamada_id: None,
            duracao: None,
            intensidade: None,
        }],
        reacoes: Vec::new(),
        enviando: false,
        falhou: false,
        postagem: None,
        confirmacao: None,
        postagem_id: None,
        pastas: Vec::new(),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_postagem_nova_vai_com_o_titulo_e_a_otimista_ja_e_o_cartao_no_fluxo() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor).await;
    let (_observacao, mut lista) = observar(&nucleo);
    let envio = nucleo.envio().expect("com banco");

    // Sem texto e sem arquivo, nada vai (nem como postagem).
    assert_eq!(
        envio.postar(CONVERSA, "Aviso", None, "   ", Vec::new(), false).await,
        Err(ErroEnvio::Vazia)
    );
    let id_local = envio
        .postar(
            CONVERSA,
            "  Reunião de sexta  ",
            None,
            " Pauta no anexo ",
            Vec::new(),
            false,
        )
        .await
        .expect("na fila");

    // Antes da resposta: a otimista no fluxo do chat (não embaixo de outra postagem), já com o
    // cartão da postagem, sem resposta.
    let antes = esperar(&mut lista, |l| ids(l) == [id_local]).await;
    let otimista = &antes[0];
    assert!(otimista.enviando);
    assert_eq!(otimista.postagem_id, None);
    assert_eq!(
        otimista.postagem,
        Some(Postagem {
            titulo: Some("Reunião de sexta".into()),
            respostas: 0,
            nao_lidas: 0,
            ultimas: Vec::new(),
        })
    );

    // A real toma o lugar dela, com a postagem do servidor.
    let depois = esperar(&mut lista, |l| ids(l) == [PRIMEIRO_ID]).await;
    assert!(!depois[0].enviando);
    assert_eq!(
        depois[0].postagem.as_ref().and_then(|p| p.titulo.as_deref()),
        Some("Reunião de sexta")
    );
    assert_eq!(
        servidor.corpos(),
        vec![serde_json::json!({
            "conversa_id": CONVERSA,
            "conteudos": [{"ordem": 1, "tipo": 1, "conteudo": "Pauta no anexo"}],
            "postagem": {"titulo": "Reunião de sexta"},
        })]
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sem_titulo_vai_a_postagem_vazia_o_longo_e_cortado_e_a_citacao_vai_junto() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor).await;
    let (_observacao, mut lista) = observar(&nucleo);
    let envio = nucleo.envio().expect("com banco");

    let sem_titulo = envio
        .postar(CONVERSA, "   ", None, "sem título", Vec::new(), false)
        .await
        .expect("na fila");
    let antes = esperar(&mut lista, |l| ids(l).contains(&sem_titulo)).await;
    let otimista = antes.iter().find(|m| m.id == sem_titulo).expect("a otimista");
    assert_eq!(otimista.postagem.as_ref().map(|p| p.titulo.clone()), Some(None));
    envio
        .postar(CONVERSA, &"t".repeat(200), None, "longo", Vec::new(), false)
        .await
        .expect("na fila");
    envio
        .postar(CONVERSA, "Bolo", Some(&citada(250)), "eu levo", Vec::new(), false)
        .await
        .expect("na fila");
    // A mensagem comum, depois, sai sem a postagem.
    envio.enviar_texto(CONVERSA, "comum").await.expect("na fila");

    esperar_os_puts(&servidor, 4).await;
    let corpos = servidor.corpos();
    assert_eq!(corpos[0]["postagem"], serde_json::json!({}));
    assert_eq!(corpos[1]["postagem"], serde_json::json!({"titulo": "t".repeat(150)}));
    assert_eq!(
        corpos[2],
        serde_json::json!({
            "conversa_id": CONVERSA,
            "conteudos": [{"ordem": 1, "tipo": 1, "conteudo": "eu levo"}],
            "mensagem_referencia": {"tipo": 1, "origem_mensagem_id": 250},
            "postagem": {"titulo": "Bolo"},
        })
    );
    assert_eq!(corpos[3].get("postagem"), None);
    assert_eq!(corpos[3].get("postagem_id"), None);
}

/// A figurinha (7.13): a do catálogo vai pela fila como o conteúdo tipo 7 sozinho, na ordem 1, sem
/// a `postagem`; a que não está no catálogo é recusada como vazia e não sai da máquina.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_figurinha_so_do_catalogo_vai_como_tipo_7_sozinha() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor).await;
    let envio = nucleo.envio().expect("com banco");

    let recusada = envio.enviar_figurinha(CONVERSA, None, None, "noto/nao-existe").await;
    assert!(matches!(recusada, Err(ErroEnvio::Vazia)), "{recusada:?}");
    let recusada = envio.enviar_figurinha(CONVERSA, None, None, "../../segredo").await;
    assert!(matches!(recusada, Err(ErroEnvio::Vazia)), "{recusada:?}");

    envio
        .enviar_figurinha(CONVERSA, None, None, "noto/fogo")
        .await
        .expect("na fila");
    esperar_os_puts(&servidor, 1).await;
    let corpos = servidor.corpos();
    assert_eq!(corpos.len(), 1, "só a do catálogo saiu: {corpos:?}");
    assert_eq!(
        corpos[0]["conteudos"],
        serde_json::json!([{"ordem": 1, "tipo": 7, "conteudo": "noto/fogo"}])
    );
    assert!(corpos[0].get("postagem").is_none_or(serde_json::Value::is_null));
}
