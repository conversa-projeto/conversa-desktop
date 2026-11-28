//! Teste da 7.19 (`TODO.md`, FC-521, ENV-24; W `pedeConfirmacao` do `enviarMensagem`; doc 01
//! §10.14): o pedido de confirmação de leitura no envio, pelo `EnvioMensagens::com_confirmacao`,
//! com o banco local e o servidor falso do `conversa-testes` (nada sai da máquina).
//! - o `PUT /mensagem` leva `pede_confirmacao: true` e, com a lista, o `confirmacao_usuarios`;
//! - a otimista já tem a confirmação, sem ninguém (o chip "Aguardando confirmação");
//! - vale para o texto, a postagem, a agendada e a figurinha;
//! - o envio do núcleo (e a cópia sem pedido) continuam sem os dois campos.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use conversa_banco::Banco;
use conversa_dados::{ConfigDoEnvio, ConfigDoNucleo, ListaDeMensagens, Nucleo, Observacao};
use conversa_modelo::Segredo;
use conversa_modelo::confirmacao::{PedidoDeConfirmacao, ResumoConfirmacao, resumo_confirmacao};
use conversa_modelo::mensagem::Mensagem;
use conversa_modelo::sessao::Sessao;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_testes::{RelogioControlado, RequisicaoRecebida, RespostaFalsa, ServidorHttpFalso};
use time::OffsetDateTime;
use time::macros::datetime;
use tokio::sync::watch;

const EU: i64 = 7;
const CONVERSA: i64 = 44;
const PRAZO: Duration = Duration::from_secs(5);
const AGORA: OffsetDateTime = datetime!(2026-11-27 14:00:00 UTC);
/// O primeiro id que o servidor dá.
const PRIMEIRO_ID: i64 = 501;
/// A espera da resposta: o bastante para o teste olhar a otimista antes dela.
const LENTA: Duration = Duration::from_millis(400);

/// Os corpos dos `PUT /mensagem`, na ordem.
type Gravadas = Arc<Mutex<Vec<serde_json::Value>>>;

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

    fn corpos(&self) -> Vec<serde_json::Value> {
        self.gravadas.lock().expect("gravadas").clone()
    }
}

/// O `PUT /mensagem` grava e responde depois de [`LENTA`]; o `GET /mensagens` da real não acha
/// nada (a otimista fica com o id real).
fn responder(r: &RequisicaoRecebida, gravadas: &Mutex<Vec<serde_json::Value>>) -> Option<RespostaFalsa> {
    match (r.metodo.as_str(), r.caminho()) {
        ("PUT", "/api/mensagem") => {
            let corpo: serde_json::Value =
                serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("o corpo é JSON");
            let mut gravadas = gravadas.lock().expect("gravadas");
            let id = PRIMEIRO_ID + gravadas.len() as i64;
            gravadas.push(corpo);
            Some(
                RespostaFalsa::json(
                    200,
                    &format!(
                        r#"{{"id":{id},"usuario_id":{EU},"conversa_id":{CONVERSA},"inserida":"2026-11-27T14:00:01.000Z","alterada":null,"visivel_em":null,"excluida_em":null,"excluida_por":null,"mensagem_referencia":null}}"#
                    ),
                )
                .com_atraso(LENTA),
            )
        }
        ("GET", "/api/mensagens") => Some(RespostaFalsa::json(200, "[]")),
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

fn de_todos() -> Option<PedidoDeConfirmacao> {
    Some(PedidoDeConfirmacao { usuarios: None })
}

fn de(ids: &[i64]) -> Option<PedidoDeConfirmacao> {
    Some(PedidoDeConfirmacao {
        usuarios: Some(ids.to_vec()),
    })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_pedido_de_todos_vai_sem_lista_e_a_otimista_ja_aguarda_a_confirmacao() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor).await;
    let (_observacao, mut lista) = observar(&nucleo);
    let envio = nucleo.envio().expect("com banco");

    let id_local = envio
        .com_confirmacao(de_todos())
        .enviar_texto(CONVERSA, "Leiam o regulamento")
        .await
        .expect("na fila");

    // Antes da resposta: a otimista já pede, sem ninguém ("Aguardando confirmação").
    let antes = esperar(&mut lista, |l| l.iter().any(|m| m.id == id_local)).await;
    let otimista = antes.iter().find(|m| m.id == id_local).expect("a otimista");
    let confirmacao = otimista.confirmacao.as_ref().expect("a otimista pede a confirmação");
    assert!(confirmacao.usuarios.is_empty() && !confirmacao.confirmou && !confirmacao.pode_confirmar);
    assert_eq!(resumo_confirmacao(confirmacao), ResumoConfirmacao::Aguardando);

    esperar_os_puts(&servidor, 1).await;
    assert_eq!(
        servidor.corpos(),
        vec![serde_json::json!({
            "conversa_id": CONVERSA,
            "conteudos": [{"ordem": 1, "tipo": 1, "conteudo": "Leiam o regulamento"}],
            "pede_confirmacao": true,
        })]
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_lista_vai_no_confirmacao_usuarios_na_postagem_na_agendada_e_na_figurinha() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor).await;
    let (_observacao, mut lista) = observar(&nucleo);
    let envio = nucleo.envio().expect("com banco");

    let com_lista = envio.com_confirmacao(de(&[8, 9]));
    let id_local = com_lista
        .enviar_texto(CONVERSA, "Só vocês dois")
        .await
        .expect("na fila");
    let antes = esperar(&mut lista, |l| l.iter().any(|m| m.id == id_local)).await;
    let otimista = antes.iter().find(|m| m.id == id_local).expect("a otimista");
    assert_eq!(
        otimista.confirmacao.as_ref().map(|c| c.total),
        Some(2),
        "o total da lista"
    );

    envio
        .com_confirmacao(de(&[8]))
        .postar(CONVERSA, "Aviso", None, "Postagem com pedido", Vec::new(), false)
        .await
        .expect("na fila");
    envio
        .com_confirmacao(de_todos())
        .agendar(
            CONVERSA,
            None,
            "Agendada com pedido",
            Vec::new(),
            AGORA + time::Duration::hours(1),
        )
        .await
        .expect("na fila");
    envio
        .com_confirmacao(de(&[9]))
        .enviar_figurinha(CONVERSA, None, None, "noto/fogo")
        .await
        .expect("na fila");

    esperar_os_puts(&servidor, 4).await;
    let corpos = servidor.corpos();
    assert_eq!(corpos[0]["pede_confirmacao"], true);
    assert_eq!(corpos[0]["confirmacao_usuarios"], serde_json::json!([8, 9]));
    assert_eq!(corpos[1]["postagem"], serde_json::json!({"titulo": "Aviso"}));
    assert_eq!(corpos[1]["pede_confirmacao"], true);
    assert_eq!(corpos[1]["confirmacao_usuarios"], serde_json::json!([8]));
    assert!(corpos[2]["visivel_em"].is_string(), "a agendada: {}", corpos[2]);
    assert_eq!(corpos[2]["pede_confirmacao"], true);
    assert!(corpos[2].get("confirmacao_usuarios").is_none(), "de todos, sem lista");
    assert_eq!(corpos[3]["conteudos"][0]["tipo"], 7);
    assert_eq!(corpos[3]["confirmacao_usuarios"], serde_json::json!([9]));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_envio_do_nucleo_e_a_copia_sem_pedido_ficam_sem_os_campos() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor).await;
    let (_observacao, mut lista) = observar(&nucleo);
    let envio = nucleo.envio().expect("com banco");

    // A cópia com pedido não muda o envio de onde saiu.
    let _com_pedido = envio.com_confirmacao(de_todos());
    let comum = envio.enviar_texto(CONVERSA, "comum").await.expect("na fila");
    let sem = envio
        .com_confirmacao(None)
        .enviar_texto(CONVERSA, "sem pedido")
        .await
        .expect("na fila");
    let antes = esperar(&mut lista, |l| l.iter().any(|m| m.id == sem)).await;
    for id in [comum, sem] {
        let otimista = antes.iter().find(|m| m.id == id).expect("a otimista");
        assert_eq!(otimista.confirmacao, None);
    }

    esperar_os_puts(&servidor, 2).await;
    for corpo in servidor.corpos() {
        assert!(corpo.get("pede_confirmacao").is_none(), "{corpo}");
        assert!(corpo.get("confirmacao_usuarios").is_none(), "{corpo}");
    }
}
