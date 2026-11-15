//! Teste da 3.9 (`TODO.md`, FC-307, ENV-01; ≈ K `EnvioMensagensTest.kt`): o `EnvioMensagens`, com o
//! banco local e o servidor falso do `conversa-testes` (nada sai da máquina).
//! - a otimista aparece na lista antes da rede e vira a real, sem ficar as duas;
//! - sem rede, a mensagem espera sem contar tentativa e sai quando o servidor volta, uma vez só e
//!   na ordem em que entrou;
//! - o servidor fora conta tentativas e, na quinta, desiste ("Reenviar" manda de novo);
//! - o 403 desiste na hora e manda o motivo; "Apagar" tira a mensagem e a linha da fila;
//! - a fila que ficou de uma abertura sai na seguinte, quando a sessão começa;
//! - a resposta que chega depois de a conta sair não volta ao banco;
//! - a resposta de postagem (3.18) fica fora do fluxo, embaixo da postagem, e sai da fila junto com
//!   a postagem relida;
//! - o `PUT` aceito com o id ≤ 0 (a marca da otimista) não vira a real: a otimista sai, sem sair de
//!   novo (as sobras da rodada 4, registro `2026-11-15-39`).

use std::sync::{Arc, Mutex};
use std::time::Duration;

use conversa_banco::Banco;
use conversa_dados::{ConfigDoEnvio, ConfigDoNucleo, ErroEnvio, ListaDeMensagens, MAX_TENTATIVAS, Nucleo, Observacao};
use conversa_modelo::Segredo;
use conversa_modelo::mensagem::Mensagem;
use conversa_modelo::sessao::Sessao;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::AbrirSocket;
use conversa_testes::{RelogioControlado, RequisicaoRecebida, RespostaFalsa, ServidorHttpFalso, SocketFalso};
use time::OffsetDateTime;
use time::macros::datetime;
use tokio::sync::watch;

const EU: i64 = 7;
const CONVERSA: i64 = 42;
const PRAZO: Duration = Duration::from_secs(5);
const AGORA: OffsetDateTime = datetime!(2026-11-13 14:00:00 UTC);
/// O primeiro id que o servidor dá.
const PRIMEIRO_ID: i64 = 101;
/// A espera da resposta lenta: o bastante para o teste olhar a otimista antes dela.
const LENTA: Duration = Duration::from_millis(400);
/// A postagem do Bruno na conversa (3.18): o `GET /mensagens` dela traz o resumo das respostas.
const POSTAGEM: i64 = 200;

/// Como o servidor falso responde ao `PUT /mensagem`.
#[derive(Debug, Clone)]
enum Modo {
    /// Grava e devolve a linha crua.
    Aceitar,
    /// Grava e devolve depois de [`LENTA`].
    Lento,
    /// Fecha a conexão sem responder e sem gravar (a rede caiu).
    SemRede,
    /// Responde com o status e o corpo, sem gravar.
    Erro(u16, &'static str),
    /// Aceita com este id, depois de [`LENTA`], sem gravar (o servidor nunca dá o id ≤ 0).
    ComOId(i64),
}

/// O que o servidor guarda: as mensagens gravadas (o id e o corpo) e quantos `PUT` chegaram.
#[derive(Default)]
struct Guardado {
    gravadas: Vec<(i64, serde_json::Value)>,
    puts: usize,
}

struct Servidor {
    http: ServidorHttpFalso,
    modo: Arc<Mutex<Modo>>,
    guardado: Arc<Mutex<Guardado>>,
    /// O `GET /mensagens` da real falha (a troca usa a otimista com o id real).
    real_falha: Arc<Mutex<bool>>,
}

impl Servidor {
    async fn subir(modo: Modo) -> Self {
        let http = ServidorHttpFalso::subir().await;
        let modo = Arc::new(Mutex::new(modo));
        let guardado: Arc<Mutex<Guardado>> = Arc::default();
        let real_falha = Arc::new(Mutex::new(false));
        http.despachar({
            let modo = Arc::clone(&modo);
            let guardado = Arc::clone(&guardado);
            let real_falha = Arc::clone(&real_falha);
            move |r| responder(r, &modo, &guardado, &real_falha)
        });
        Self {
            http,
            modo,
            guardado,
            real_falha,
        }
    }

    fn modo(&self, modo: Modo) {
        *self.modo.lock().expect("modo") = modo;
    }

    fn puts(&self) -> usize {
        self.guardado.lock().expect("guardado").puts
    }

    /// Os textos gravados, na ordem.
    fn textos(&self) -> Vec<String> {
        self.guardado
            .lock()
            .expect("guardado")
            .gravadas
            .iter()
            .map(|(_, corpo)| {
                corpo["conteudos"][0]["conteudo"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned()
            })
            .collect()
    }
}

fn responder(
    r: &RequisicaoRecebida,
    modo: &Mutex<Modo>,
    guardado: &Mutex<Guardado>,
    real_falha: &Mutex<bool>,
) -> Option<RespostaFalsa> {
    match (r.metodo.as_str(), r.caminho()) {
        ("PUT", "/api/mensagem") => {
            let mut guardado = guardado.lock().expect("guardado");
            guardado.puts += 1;
            let modo = modo.lock().expect("modo").clone();
            let gravar = |guardado: &mut Guardado| {
                let corpo: serde_json::Value =
                    serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("o corpo é JSON");
                let id = PRIMEIRO_ID + guardado.gravadas.len() as i64;
                guardado.gravadas.push((id, corpo));
                RespostaFalsa::json(
                    200,
                    &format!(
                        r#"{{"id":{id},"usuario_id":{EU},"conversa_id":{CONVERSA},"inserida":"2026-11-13T14:00:01.000Z","alterada":null,"visivel_em":null,"excluida_em":null,"excluida_por":null,"mensagem_referencia":null}}"#
                    ),
                )
            };
            Some(match modo {
                Modo::Aceitar => gravar(&mut guardado),
                Modo::Lento => gravar(&mut guardado).com_atraso(LENTA),
                Modo::SemRede => RespostaFalsa::fechar_sem_responder(),
                Modo::Erro(status, corpo) => RespostaFalsa::json(status, corpo),
                Modo::ComOId(id) => RespostaFalsa::json(
                    200,
                    &format!(
                        r#"{{"id":{id},"usuario_id":{EU},"conversa_id":{CONVERSA},"inserida":"2026-11-13T14:00:01.000Z","alterada":null,"visivel_em":null,"excluida_em":null,"excluida_por":null,"mensagem_referencia":null}}"#
                    ),
                )
                .com_atraso(LENTA),
            })
        }
        ("GET", "/api/mensagens") => {
            if *real_falha.lock().expect("real") {
                return Some(RespostaFalsa::json(500, r#"{"error":"erro interno"}"#));
            }
            let referencia: i64 = r
                .parametro("mensagemreferencia")
                .and_then(|v| v.parse().ok())
                .unwrap_or_default();
            let guardado = guardado.lock().expect("guardado");
            if referencia == POSTAGEM {
                return Some(RespostaFalsa::json(
                    200,
                    &serde_json::json!([postagem(&guardado)]).to_string(),
                ));
            }
            let lista: Vec<serde_json::Value> = guardado
                .gravadas
                .iter()
                .filter(|(id, _)| *id == referencia)
                .map(|(id, corpo)| {
                    serde_json::json!({
                        "id": id,
                        "remetente_id": EU,
                        "remetente": "Ana",
                        "conversa_id": CONVERSA,
                        "inserida": "2026-11-13T14:00:01.000Z",
                        "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": corpo["conteudos"][0]["conteudo"]}],
                    })
                })
                .collect();
            Some(RespostaFalsa::json(200, &serde_json::Value::from(lista).to_string()))
        }
        ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, "[]")),
        _ => None,
    }
}

/// A postagem do Bruno com o resumo das respostas gravadas para ela (§10.15): as 2 últimas.
fn postagem(guardado: &Guardado) -> serde_json::Value {
    let respostas: Vec<serde_json::Value> = guardado
        .gravadas
        .iter()
        .filter(|(_, corpo)| corpo["postagem_id"] == POSTAGEM)
        .map(|(id, corpo)| {
            serde_json::json!({
                "id": id,
                "remetente_id": EU,
                "remetente": "Ana",
                "conversa_id": CONVERSA,
                "postagem_id": POSTAGEM,
                "inserida": "2026-11-13T14:00:01.000Z",
                "conteudos": [{"id": 9000 + id, "ordem": 1, "tipo": 1, "conteudo": corpo["conteudos"][0]["conteudo"]}],
            })
        })
        .collect();
    let ultimas: Vec<serde_json::Value> = respostas.iter().rev().take(2).rev().cloned().collect();
    serde_json::json!({
        "id": POSTAGEM,
        "remetente_id": 8,
        "remetente": "Bruno",
        "conversa_id": CONVERSA,
        "inserida": "2026-11-13T13:00:00.000Z",
        "conteudos": [{"id": 9200, "ordem": 1, "tipo": 1, "conteudo": "Reunião na sexta"}],
        "postagem": {"titulo": "Aviso", "respostas": respostas.len(), "nao_lidas": 0, "ultimas": ultimas},
    })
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

/// A fila tentando de novo depressa (50 ms, até 200 ms).
fn depressa() -> ConfigDoEnvio {
    ConfigDoEnvio {
        primeira_espera: Duration::from_millis(50),
        espera_maxima: Duration::from_millis(200),
    }
}

/// O núcleo na conta, com o `banco`, o relógio parado em [`AGORA`] e a fila [`depressa`].
async fn montar(servidor: &Servidor, banco: Arc<Banco>) -> Nucleo {
    montar_com(servidor, banco, depressa(), None).await
}

/// O núcleo na conta, com a `envio` e, se vier, o `socket` falso do tempo real.
async fn montar_com(
    servidor: &Servidor,
    banco: Arc<Banco>,
    envio: ConfigDoEnvio,
    socket: Option<Arc<SocketFalso>>,
) -> Nucleo {
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            banco: Some(banco),
            relogio: Some(Arc::new(RelogioControlado::em(AGORA))),
            envio,
            abrir_socket: socket.map(|s| s as Arc<dyn AbrirSocket>),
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

fn banco() -> Arc<Banco> {
    Arc::new(Banco::em_memoria().expect("banco"))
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

async fn esperar_que(descricao: &str, condicao: impl Fn() -> bool) {
    let prazo = tokio::time::Instant::now() + PRAZO;
    while !condicao() {
        assert!(tokio::time::Instant::now() < prazo, "não aconteceu em 5 s: {descricao}");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

fn ids(lista: &[Mensagem]) -> Vec<i64> {
    lista.iter().map(|m| m.id).collect()
}

fn texto(m: &Mensagem) -> &str {
    m.conteudos.first().map_or("", |c| c.conteudo.as_str())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_otimista_aparece_antes_da_rede_e_vira_a_real_sem_ficar_as_duas() {
    let servidor = Servidor::subir(Modo::Lento).await;
    let banco = banco();
    let nucleo = montar(&servidor, Arc::clone(&banco)).await;
    let (_observacao, mut lista) = observar(&nucleo);
    let envio = nucleo.envio().expect("com banco");

    // Só espaços não vai; o texto vai sem os espaços das pontas.
    assert_eq!(envio.enviar_texto(CONVERSA, "  \n ").await, Err(ErroEnvio::Vazia));
    let id_local = envio.enviar_texto(CONVERSA, "  Oi, Bruno!\n ").await.expect("na fila");
    assert_eq!(id_local, -1);

    // Antes da resposta (a lenta): a otimista, minha, saindo.
    let antes = esperar(&mut lista, |l| ids(l) == [-1]).await;
    let otimista = &antes[0];
    assert!(otimista.enviando && !otimista.falhou);
    assert_eq!((otimista.remetente_id, otimista.remetente.as_str()), (EU, "Ana"));
    assert_eq!(texto(otimista), "Oi, Bruno!");
    assert_eq!(otimista.inserida, AGORA);
    // O PUT no ar (a resposta é a lenta): a lista continua com a otimista.
    esperar_que("o PUT no ar", || servidor.puts() == 1).await;
    assert_eq!(
        lista.borrow().as_ref().map(|l| ids(l)),
        Some(vec![-1]),
        "a otimista enquanto o servidor não responde"
    );

    // A resposta troca a otimista pela real, de uma vez: a lista nunca tem as duas.
    let depois = esperar(&mut lista, |l| {
        assert!(l.len() <= 1, "a otimista e a real juntas: {:?}", ids(l));
        ids(l) == [PRIMEIRO_ID]
    })
    .await;
    assert!(!depois[0].enviando && !depois[0].falhou);
    assert_eq!(texto(&depois[0]), "Oi, Bruno!");
    // Uma cópia: a referência seguraria o cadeado do servidor até o fim do teste.
    let corpo = servidor.guardado.lock().expect("guardado").gravadas[0].1.clone();
    assert_eq!(
        corpo,
        serde_json::json!({"conversa_id": CONVERSA, "conteudos": [{"ordem": 1, "tipo": 1, "conteudo": "Oi, Bruno!"}]})
    );
    assert!(banco.envios_pendentes().expect("fila").is_empty());
    // Depois de enviar, a lista das conversas (a última mensagem e a ordem).
    esperar_que("a lista das conversas pedida", || {
        !servidor.http.recebidas_em("GET", "/api/conversas").is_empty()
    })
    .await;
    assert_eq!(servidor.puts(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sem_rede_espera_e_sai_quando_o_servidor_volta_uma_vez_e_na_ordem() {
    let servidor = Servidor::subir(Modo::SemRede).await;
    let banco = banco();
    let nucleo = montar(&servidor, Arc::clone(&banco)).await;
    let (_observacao, mut lista) = observar(&nucleo);
    let envio = nucleo.envio().expect("com banco");
    envio.enviar_texto(CONVERSA, "primeira").await.expect("na fila");
    envio.enviar_texto(CONVERSA, "segunda").await.expect("na fila");

    // Várias voltas sem rede: as duas continuam saindo, sem contar tentativa. Só a primeira da
    // fila tenta (a segunda espera atrás dela).
    esperar_que("três tentativas sem rede", || servidor.puts() >= 3).await;
    let otimistas = esperar(&mut lista, |l| ids(l) == [-1, -2]).await;
    assert!(otimistas.iter().all(|m| m.enviando && !m.falhou));
    let fila = banco.envios_pendentes().expect("fila");
    assert_eq!(fila.iter().map(|e| e.tentativas).collect::<Vec<_>>(), [0, 0]);

    // O servidor volta: as duas saem, uma vez cada, na ordem.
    servidor.modo(Modo::Aceitar);
    let reais = esperar(&mut lista, |l| ids(l) == [PRIMEIRO_ID, PRIMEIRO_ID + 1]).await;
    assert_eq!(reais.iter().map(texto).collect::<Vec<_>>(), ["primeira", "segunda"]);
    assert_eq!(servidor.textos(), ["primeira", "segunda"]);
    assert!(banco.envios_pendentes().expect("fila").is_empty());
    // Nada mais sai depois.
    let puts = servidor.puts();
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(servidor.puts(), puts);
    assert_eq!(servidor.textos().len(), 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_socket_que_conecta_manda_a_fila_sem_esperar_o_relogio() {
    let servidor = Servidor::subir(Modo::SemRede).await;
    let socket = SocketFalso::novo();
    socket.segurar_as_aberturas(true);
    // A espera do relógio é longa: o que manda antes dela é o socket.
    let longa = ConfigDoEnvio {
        primeira_espera: Duration::from_secs(60),
        espera_maxima: Duration::from_secs(60),
    };
    let banco = banco();
    let nucleo = montar_com(&servidor, Arc::clone(&banco), longa, Some(Arc::clone(&socket))).await;
    let (_observacao, mut lista) = observar(&nucleo);
    nucleo
        .envio()
        .expect("com banco")
        .enviar_texto(CONVERSA, "quando conectar")
        .await
        .expect("na fila");
    esperar_que("a tentativa sem rede", || servidor.puts() >= 1).await;
    // O aviso da mensagem nova pode chegar com a passada da abertura ainda rodando: aí vem mais
    // uma tentativa logo em seguida (sem rede, nada grava). Depois dela, a fila espera.
    tokio::time::sleep(Duration::from_millis(200)).await;
    let tentativas = servidor.puts();
    servidor.modo(Modo::Aceitar);
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(servidor.puts(), tentativas, "espera o relógio (60 s) ou o socket");

    // O socket conecta (o servidor responde de novo): a fila sai na hora.
    // A conexão falsa fica viva até o fim: sem ela, o servidor falso fecha o socket.
    let conexao = socket.proxima().await;
    conexao.liberar();
    let enviada = esperar(&mut lista, |l| ids(l) == [PRIMEIRO_ID]).await;
    assert_eq!(texto(&enviada[0]), "quando conectar");
    assert_eq!(servidor.textos(), ["quando conectar"]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_servidor_fora_desiste_na_quinta_e_reenviar_manda_de_novo() {
    let servidor = Servidor::subir(Modo::Erro(502, r#"{"error":"Bad Gateway"}"#)).await;
    let banco = banco();
    let nucleo = montar(&servidor, Arc::clone(&banco)).await;
    let (_observacao, mut lista) = observar(&nucleo);
    let envio = nucleo.envio().expect("com banco");
    envio.enviar_texto(CONVERSA, "vai na quinta?").await.expect("na fila");

    let falhou = esperar(&mut lista, |l| l.first().is_some_and(|m| m.falhou)).await;
    assert!(!falhou[0].enviando);
    assert_eq!(servidor.puts(), MAX_TENTATIVAS as usize);
    // Desistiu: nenhuma tentativa a mais.
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(servidor.puts(), MAX_TENTATIVAS as usize);
    assert_eq!(banco.envios_pendentes().expect("fila").len(), 1, "continua na fila");

    // "Reenviar", com o servidor de volta e a real que não vem: fica a otimista com o id real.
    servidor.modo(Modo::Aceitar);
    *servidor.real_falha.lock().expect("real") = true;
    envio.reenviar(-1).await;
    let enviada = esperar(&mut lista, |l| ids(l) == [PRIMEIRO_ID]).await;
    assert!(!enviada[0].enviando && !enviada[0].falhou);
    assert_eq!(texto(&enviada[0]), "vai na quinta?");
    assert_eq!(
        enviada[0].inserida,
        datetime!(2026-11-13 14:00:01 UTC),
        "a data do servidor"
    );
    assert!(banco.envios_pendentes().expect("fila").is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_403_desiste_na_hora_com_o_motivo_e_apagar_tira_da_fila() {
    let servidor = Servidor::subir(Modo::Erro(
        403,
        r#"{"error":"Você não tem permissão para: usar emojis."}"#,
    ))
    .await;
    let banco = banco();
    let nucleo = montar(&servidor, Arc::clone(&banco)).await;
    let (_observacao, mut lista) = observar(&nucleo);
    let envio = nucleo.envio().expect("com banco");
    let mut recusas = envio.recusas();
    envio.enviar_texto(CONVERSA, "Oi 😀").await.expect("na fila");

    let recusa = tokio::time::timeout(PRAZO, recusas.recv())
        .await
        .expect("a recusa")
        .expect("o canal");
    assert_eq!(recusa.conversa_id, CONVERSA);
    assert_eq!(recusa.motivo, "Você não tem permissão para: usar emojis.");
    esperar(&mut lista, |l| l.first().is_some_and(|m| m.falhou && !m.enviando)).await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(servidor.puts(), 1, "o 403 não repete");

    // "Apagar": sai do chat e da fila, e nada mais vai ao servidor.
    envio.descartar(-1).await;
    esperar(&mut lista, <[Mensagem]>::is_empty).await;
    assert!(banco.envios_pendentes().expect("fila").is_empty());
    assert_eq!(servidor.puts(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_fila_que_ficou_sai_na_abertura_seguinte() {
    // A primeira abertura: o arquivo do banco, e a mensagem sem rede.
    let pasta = tempfile::tempdir().expect("pasta");
    let arquivo = pasta.path().join("conversa.db");
    let servidor = Servidor::subir(Modo::SemRede).await;
    {
        let banco = Arc::new(Banco::abrir(&arquivo).expect("banco"));
        let nucleo = montar(&servidor, Arc::clone(&banco)).await;
        nucleo
            .envio()
            .expect("com banco")
            .enviar_texto(CONVERSA, "ficou na fila")
            .await
            .expect("na fila");
        esperar_que("a tentativa sem rede", || servidor.puts() >= 1).await;
        // O app fecha.
    }
    tokio::time::sleep(Duration::from_millis(100)).await;
    let puts = servidor.puts();
    servidor.modo(Modo::Aceitar);
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(servidor.puts(), puts, "com o app fechado, nada sai");

    // A abertura seguinte: o mesmo arquivo; a sessão começa e a fila sai sozinha.
    let banco = Arc::new(Banco::abrir(&arquivo).expect("banco de novo"));
    assert_eq!(banco.envios_pendentes().expect("fila").len(), 1);
    let nucleo = montar(&servidor, Arc::clone(&banco)).await;
    let (_observacao, mut lista) = observar(&nucleo);
    let enviada = esperar(&mut lista, |l| ids(l) == [PRIMEIRO_ID]).await;
    assert_eq!(texto(&enviada[0]), "ficou na fila");
    assert_eq!(servidor.textos(), ["ficou na fila"]);
    assert!(banco.envios_pendentes().expect("fila").is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_resposta_depois_de_a_conta_sair_nao_volta_ao_banco() {
    let servidor = Servidor::subir(Modo::Lento).await;
    let banco = banco();
    let nucleo = montar(&servidor, Arc::clone(&banco)).await;
    nucleo
        .envio()
        .expect("com banco")
        .enviar_texto(CONVERSA, "saindo")
        .await
        .expect("na fila");
    esperar_que("o PUT no ar", || servidor.puts() == 1).await;
    nucleo.sair_da_conta().await;
    // A resposta chega depois: a real não entra, e a fila (apagada com a conta) continua vazia.
    tokio::time::sleep(LENTA + Duration::from_millis(300)).await;
    assert!(banco.mensagens_da_conversa(CONVERSA).expect("chat").is_empty());
    assert!(banco.envios_pendentes().expect("fila").is_empty());
    assert_eq!(servidor.puts(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_resposta_de_postagem_fica_embaixo_dela_e_sai_da_fila_com_a_postagem_relida() {
    let servidor = Servidor::subir(Modo::Lento).await;
    let banco = banco();
    let nucleo = montar(&servidor, Arc::clone(&banco)).await;
    let (observacao, mut lista) = observar(&nucleo);
    let mut respostas = observacao.assinar_respostas();
    let envio = nucleo.envio().expect("com banco");

    assert_eq!(
        envio.responder_postagem(CONVERSA, POSTAGEM, "  ").await,
        Err(ErroEnvio::Vazia)
    );
    let id_local = envio
        .responder_postagem(CONVERSA, POSTAGEM, "Estou dentro!")
        .await
        .expect("na fila");

    // Antes da resposta (a lenta): a minha embaixo da postagem, saindo, e fora do fluxo do chat.
    let na_fila = tokio::time::timeout(PRAZO, respostas.wait_for(|r| r.len() == 1))
        .await
        .expect("a resposta na fila")
        .expect("a observação continua")
        .clone();
    assert_eq!(na_fila[0].id, id_local);
    assert_eq!(na_fila[0].postagem_id, Some(POSTAGEM));
    assert!(na_fila[0].enviando && !na_fila[0].falhou);
    assert_eq!(texto(&na_fila[0]), "Estou dentro!");
    esperar_que("o PUT no ar", || servidor.puts() == 1).await;
    assert_eq!(
        lista.borrow().as_ref().map(|l| ids(l)),
        Some(Vec::new()),
        "a resposta não entra no fluxo"
    );

    // A resposta do servidor: a postagem relida entra (com a minha no resumo) e a otimista sai, de
    // uma vez.
    let depois = esperar(&mut lista, |l| ids(l) == [POSTAGEM]).await;
    let resumo = depois[0].postagem.as_ref().expect("o resumo da postagem");
    assert_eq!(resumo.respostas, 1);
    assert_eq!(ids(&resumo.ultimas), [PRIMEIRO_ID]);
    assert!(respostas.borrow().is_empty(), "a otimista saiu junto");
    let corpo = servidor.guardado.lock().expect("guardado").gravadas[0].1.clone();
    assert_eq!(
        corpo,
        serde_json::json!({"conversa_id": CONVERSA, "conteudos": [{"ordem": 1, "tipo": 1, "conteudo": "Estou dentro!"}], "postagem_id": POSTAGEM})
    );
    assert!(banco.envios_pendentes().expect("fila").is_empty());
    assert_eq!(servidor.puts(), 1);
}

/// O `PUT` aceito com o id ≤ 0: o servidor nunca dá esse id (é a marca da otimista). Gravada com
/// ele, a real ficaria como uma ainda saindo, para sempre, e o `local:` dela abriria o arquivo do
/// computador. A otimista sai da lista e da fila, sem ir de novo; a real vem com a conversa.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_put_aceito_com_o_id_menor_ou_igual_a_zero_nao_vira_a_real_e_nao_sai_de_novo() {
    for id in [-1, 0] {
        let servidor = Servidor::subir(Modo::ComOId(id)).await;
        let banco = banco();
        let nucleo = montar(&servidor, Arc::clone(&banco)).await;
        let (_observacao, mut lista) = observar(&nucleo);
        let envio = nucleo.envio().expect("com banco");
        let id_local = envio.enviar_texto(CONVERSA, "Oi, Bruno!").await.expect("na fila");
        assert_eq!(id_local, -1);
        esperar(&mut lista, |l| ids(l) == [-1]).await;
        esperar_que("o PUT no ar", || servidor.puts() == 1).await;

        esperar(&mut lista, <[Mensagem]>::is_empty).await;
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert!(
            lista.borrow().as_ref().is_some_and(|l| l.is_empty()),
            "nenhuma linha com o id {id}"
        );
        assert!(
            banco.envios_pendentes().expect("fila").is_empty(),
            "a fila sem ela ({id})"
        );
        assert_eq!(servidor.puts(), 1, "não sai de novo ({id})");
        assert!(
            servidor.http.recebidas_em("GET", "/api/mensagens").is_empty(),
            "nem a busca da real pelo id {id}"
        );
    }
}
