//! Teste da 7.24 (`TODO.md`, FC-514, ENV-13; ≈ K `EnvioMensagensTest.kt`, o envio com o
//! `visivelEm`): o `EnvioMensagens::agendar`, com o banco local e o servidor falso do
//! `conversa-testes` (nada sai da máquina).
//! - o `PUT /mensagem` leva o `visivel_em` em ISO UTC, cortado no minuto (o `toISOString` do web);
//! - a otimista já guarda o horário (a tela a tira do chat até a hora), e a real também;
//! - a mensagem de agora continua sem o `visivel_em` no corpo;
//! - a agendada que responde a uma mensagem leva a citação e o horário juntos.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use conversa_banco::Banco;
use conversa_dados::{ConfigDoEnvio, ConfigDoNucleo, ListaDeMensagens, Nucleo, Observacao};
use conversa_modelo::Segredo;
use conversa_modelo::mensagem::Mensagem;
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
/// Amanhã às 08:00 em São Paulo, com segundos que o servidor cortaria.
const AMANHA_AS_8: OffsetDateTime = datetime!(2026-11-25 11:00:42 UTC);
/// O primeiro id que o servidor dá.
const PRIMEIRO_ID: i64 = 101;

/// Os corpos dos `PUT /mensagem`, na ordem.
type Corpos = Arc<Mutex<Vec<serde_json::Value>>>;

struct Servidor {
    http: ServidorHttpFalso,
    corpos: Corpos,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let corpos: Corpos = Arc::default();
        http.despachar({
            let corpos = Arc::clone(&corpos);
            move |r| responder(r, &corpos)
        });
        Self { http, corpos }
    }

    fn corpos(&self) -> Vec<serde_json::Value> {
        self.corpos.lock().expect("corpos").clone()
    }
}

/// A linha da mensagem `id` como o servidor devolve, com o `visivel_em` do corpo (§10.8: o autor
/// vê a agendada).
fn linha(id: i64, corpo: &serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "remetente_id": EU,
        "remetente": "Ana",
        "conversa_id": CONVERSA,
        "inserida": "2026-11-24T14:00:01.000Z",
        "visivel_em": corpo.get("visivel_em").cloned().unwrap_or(serde_json::Value::Null),
        "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": corpo["conteudos"][0]["conteudo"]}],
    })
}

fn responder(r: &RequisicaoRecebida, corpos: &Mutex<Vec<serde_json::Value>>) -> Option<RespostaFalsa> {
    match (r.metodo.as_str(), r.caminho()) {
        ("PUT", "/api/mensagem") => {
            let corpo: serde_json::Value =
                serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("o corpo é JSON");
            let mut corpos = corpos.lock().expect("corpos");
            let id = PRIMEIRO_ID + corpos.len() as i64;
            let resposta = linha(id, &corpo);
            corpos.push(corpo);
            Some(RespostaFalsa::json(200, &resposta.to_string()))
        }
        ("GET", "/api/mensagens") => {
            let referencia: i64 = r
                .parametro("mensagemreferencia")
                .and_then(|v| v.parse().ok())
                .unwrap_or_default();
            let corpos = corpos.lock().expect("corpos");
            let lista: Vec<serde_json::Value> = corpos
                .iter()
                .enumerate()
                .map(|(i, corpo)| (PRIMEIRO_ID + i as i64, corpo))
                .filter(|(id, _)| *id == referencia)
                .map(|(id, corpo)| linha(id, corpo))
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

/// O núcleo na conta, com o banco em memória, o relógio parado em [`AGORA`] e a fila depressa.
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

async fn esperar_os_puts(servidor: &Servidor, quantos: usize) -> Vec<serde_json::Value> {
    let prazo = tokio::time::Instant::now() + PRAZO;
    loop {
        let corpos = servidor.corpos();
        if corpos.len() >= quantos {
            return corpos;
        }
        assert!(
            tokio::time::Instant::now() < prazo,
            "os {quantos} PUT não chegaram em 5 s"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_agendada_leva_o_visivel_em_em_utc_cortado_no_minuto() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor).await;
    let (_observacao, mut lista) = observar(&nucleo);
    let envio = nucleo.envio().expect("com banco");

    let id_local = envio
        .agendar(CONVERSA, None, "  Bom dia!  ", Vec::new(), AMANHA_AS_8)
        .await
        .expect("na fila");

    assert!(id_local < 0, "a otimista tem o id local");
    let corpos = esperar_os_puts(&servidor, 1).await;
    assert_eq!(corpos[0]["visivel_em"], "2026-11-25T11:00:00.000Z");
    assert_eq!(corpos[0]["conversa_id"], CONVERSA);
    assert_eq!(corpos[0]["conteudos"][0]["conteudo"], "Bom dia!");
    assert!(
        corpos[0].get("postagem_id").is_none(),
        "a agendada nunca é resposta de postagem"
    );
    // A real também tem o horário: a tela a deixa fora do chat até a hora.
    let real = esperar(&mut lista, |l| l.iter().any(|m| m.id == PRIMEIRO_ID)).await;
    let real = real.iter().find(|m| m.id == PRIMEIRO_ID).expect("a real");
    assert_eq!(real.visivel_em, Some(datetime!(2026-11-25 11:00:00 UTC)));
    assert!(real.visivel_em > Some(AGORA));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_otimista_da_agendada_ja_tem_o_horario_e_a_ordem_dele() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor).await;
    let (_observacao, mut lista) = observar(&nucleo);
    let envio = nucleo.envio().expect("com banco");

    let id_local = envio
        .agendar(CONVERSA, None, "Lembrete", Vec::new(), AMANHA_AS_8)
        .await
        .expect("na fila");

    // A primeira lista com ela (antes ou depois de o servidor aceitar) já traz o horário.
    let com_ela = esperar(&mut lista, |l| {
        l.iter().any(|m| m.id == id_local || m.id == PRIMEIRO_ID)
    })
    .await;
    let ela = com_ela
        .iter()
        .find(|m| m.id == id_local || m.id == PRIMEIRO_ID)
        .expect("a agendada");
    assert!(ela.visivel_em.is_some_and(|v| v > AGORA));
    assert!(ela.data_efetiva() > AGORA, "a ordem é a do horário");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_mensagem_de_agora_continua_sem_o_visivel_em() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor).await;
    let envio = nucleo.envio().expect("com banco");

    envio
        .enviar_com_anexos(CONVERSA, "Agora", Vec::new())
        .await
        .expect("na fila");

    let corpos = esperar_os_puts(&servidor, 1).await;
    assert!(corpos[0].get("visivel_em").is_none(), "sem a chave: {}", corpos[0]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_agendada_que_responde_leva_a_citacao_e_o_horario() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor).await;
    let (_observacao, mut lista) = observar(&nucleo);
    let envio = nucleo.envio().expect("com banco");
    envio
        .enviar_com_anexos(CONVERSA, "Reunião amanhã?", Vec::new())
        .await
        .expect("na fila");
    let lista_com_a_primeira = esperar(&mut lista, |l| l.iter().any(|m| m.id == PRIMEIRO_ID)).await;
    let citada = lista_com_a_primeira
        .iter()
        .find(|m| m.id == PRIMEIRO_ID)
        .expect("a citada")
        .clone();

    envio
        .agendar(CONVERSA, Some(&citada), "Lembrando da reunião", Vec::new(), AMANHA_AS_8)
        .await
        .expect("na fila");

    let corpos = esperar_os_puts(&servidor, 2).await;
    assert_eq!(corpos[1]["visivel_em"], "2026-11-25T11:00:00.000Z");
    assert_eq!(corpos[1]["mensagem_referencia"]["tipo"], 1);
    assert_eq!(corpos[1]["mensagem_referencia"]["origem_mensagem_id"], PRIMEIRO_ID);
}
