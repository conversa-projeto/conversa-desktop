//! Teste da 4.13 (`TODO.md`, FC-409, ANX-12; portado de K `TranscricoesRepositorioTest.kt`; W
//! `TranscricaoAudio.vue`): o [`TranscricoesRepositorio`], com o banco local e o servidor falso do
//! `conversa-testes` (nada sai da máquina).
//! - pedir, acompanhar a cada intervalo e gravar o texto em todas as mensagens com o áudio;
//! - o `GET /recursos` sem transcritor desliga, e o da conta seguinte, com ele, liga;
//! - o 400 do servidor sem transcritor desliga, e o `limpar` (e o fim da sessão) religa;
//! - o erro do transcritor guarda o motivo, e tentar de novo o limpa;
//! - o pedido repetido enquanto o primeiro está no ar não sai.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use conversa_banco::Banco;
use conversa_dados::{ConfigDoAudio, ConfigDoNucleo, ConfigDosRecursos, Nucleo, TranscricoesRepositorio};
use conversa_modelo::Segredo;
use conversa_modelo::sessao::Sessao;
use conversa_rede::http::ConfigHttp;
use conversa_rede::{ErroApi, ServerConfig};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, fixtures};

/// A direta com o Bruno, da *fixture* da lista.
const CONVERSA: i64 = 42;
const PRAZO: Duration = Duration::from_secs(5);
/// A consulta da transcrição, curta no teste (no app, 3 s).
const INTERVALO: Duration = Duration::from_millis(100);
/// A resposta lenta do `PUT`: o bastante para o teste pedir de novo no meio.
const LENTA: Duration = Duration::from_millis(400);
const SEM_TRANSCRITOR: &str = r#"{"transcricao":false,"ia":false,"conhecimento":false}"#;
const COM_TRANSCRITOR: &str = r#"{"transcricao":true,"ia":false,"conhecimento":false}"#;
const NAO_CONFIGURADA: &str = r#"{"error":"Transcrição não configurada: defina o parâmetro transcritor_url."}"#;

/// O áudio `n` (o identificador de 64 caracteres em hexadecimal).
fn audio(n: u32) -> String {
    format!("{n:064x}")
}

/// As respostas de cada rota da transcrição, na ordem; a última se repete.
#[derive(Default)]
struct Respostas {
    put: VecDeque<(u16, String)>,
    get: VecDeque<(u16, String)>,
    lento: bool,
    recursos: Option<&'static str>,
}

fn proxima(fila: &mut VecDeque<(u16, String)>) -> RespostaFalsa {
    let (status, corpo) = if fila.len() > 1 {
        fila.pop_front().unwrap_or_default()
    } else {
        fila.front()
            .cloned()
            .unwrap_or((500, r#"{"error":"fora do teste"}"#.into()))
    };
    RespostaFalsa::json(status, &corpo)
}

fn transcricao(status: i32, texto: &str, erro: &str) -> (u16, String) {
    (
        200,
        serde_json::json!({"status": status, "texto": texto, "erro": erro}).to_string(),
    )
}

/// O servidor falso: três gravações do Bruno, as duas primeiras com o mesmo áudio (encaminhado).
struct Servidor {
    http: ServidorHttpFalso,
    respostas: Arc<Mutex<Respostas>>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let respostas: Arc<Mutex<Respostas>> = Arc::default();
        http.despachar({
            let respostas = Arc::clone(&respostas);
            move |r| {
                let mut respostas = respostas.lock().expect("respostas");
                match (r.metodo.as_str(), r.caminho()) {
                    ("PUT", "/api/anexo/transcricao") => {
                        let resposta = proxima(&mut respostas.put);
                        Some(if respostas.lento {
                            resposta.com_atraso(LENTA)
                        } else {
                            resposta
                        })
                    }
                    ("GET", "/api/anexo/transcricao") => Some(proxima(&mut respostas.get)),
                    ("GET", "/api/recursos") => respostas.recursos.map(|corpo| RespostaFalsa::json(200, corpo)),
                    ("GET", "/api/mensagens") => {
                        let lista = serde_json::json!([gravacao(1, 1), gravacao(2, 1), gravacao(3, 2)]);
                        Some(RespostaFalsa::json(200, &lista.to_string()))
                    }
                    ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &fixtures::ler("conversas-casos.json"))),
                    _ => None,
                }
            }
        });
        Self { http, respostas }
    }

    fn respostas(&self) -> std::sync::MutexGuard<'_, Respostas> {
        self.respostas.lock().expect("respostas")
    }

    /// Os identificadores dos `PUT`, na ordem.
    fn pedidos(&self) -> Vec<String> {
        self.http
            .recebidas_em("PUT", "/api/anexo/transcricao")
            .iter()
            .map(|r| {
                let corpo: serde_json::Value = serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("JSON");
                corpo["identificador"].as_str().unwrap_or_default().to_owned()
            })
            .collect()
    }

    /// Os identificadores dos `GET`, na ordem.
    fn consultas(&self) -> Vec<String> {
        self.http
            .recebidas_em("GET", "/api/anexo/transcricao")
            .iter()
            .map(|r| r.parametro("identificador").unwrap_or_default())
            .collect()
    }
}

/// Uma gravação do Bruno (tipo 5) com o áudio `n`, sem transcrição, no formato do `GET
/// /mensagens`.
fn gravacao(id: i64, n: u32) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "remetente_id": 8,
        "remetente": "Bruno",
        "conversa_id": CONVERSA,
        "inserida": "2026-11-15T14:00:01.000Z",
        "recebida": true,
        "visualizada": true,
        "reproduzida": false,
        "conteudos": [{
            "id": 9000 + id, "ordem": 1, "tipo": 5, "conteudo": audio(n),
            "nome": "audio.webm", "extensao": "webm", "transcricao_status": 0, "transcricao": "",
            "duracao": 2.94, "intensidade": null
        }],
    })
}

fn sessao(usuario_id: i64) -> Sessao {
    Sessao {
        token: Segredo::new(format!("tok-{usuario_id}")),
        usuario_id,
        nome: "Ana Souza".into(),
        email: None,
        telefone: None,
        avatar_identificador: None,
        dispositivo_id: Some(12),
    }
}

/// O núcleo na conta 7, com as mensagens no banco. `recursos`: ler o `GET /recursos`.
async fn montar(servidor: &Servidor, banco: Arc<Banco>, recursos: bool) -> Nucleo {
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            banco: Some(Arc::clone(&banco)),
            recursos: ConfigDosRecursos {
                ler: recursos,
                ..ConfigDosRecursos::default()
            },
            audio: ConfigDoAudio {
                intervalo_da_transcricao: INTERVALO,
                ..ConfigDoAudio::default()
            },
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    nucleo
        .servidor()
        .salvar(ServerConfig::a_partir_de(&servidor.http.url("/")).expect("endereço"))
        .expect("servidor salvo");
    entrar(&nucleo, 7).await;
    nucleo.conversas().atualizar().await.expect("a lista");
    nucleo
        .mensagens()
        .expect("com banco")
        .carregar_recentes(CONVERSA)
        .await
        .expect("as mensagens");
    nucleo
}

async fn entrar(nucleo: &Nucleo, usuario_id: i64) {
    nucleo.sessao().salvar(sessao(usuario_id)).await;
    let mut atual = nucleo.usuario();
    tokio::time::timeout(PRAZO, atual.wait_for(|u| *u == Some(usuario_id)))
        .await
        .expect("o usuário da sessão")
        .expect("o estado existe");
}

fn transcricoes(nucleo: &Nucleo) -> TranscricoesRepositorio {
    nucleo.transcricoes().expect("com banco").clone()
}

/// (status, texto) da transcrição de cada mensagem no banco.
fn no_banco(banco: &Banco) -> Vec<(i64, i32, String)> {
    banco
        .mensagens_da_conversa(CONVERSA)
        .expect("chat")
        .iter()
        .map(|m| {
            let c = &m.conteudos[0];
            (m.mensagem.id, c.transcricao_status, c.transcricao.clone())
        })
        .collect()
}

async fn esperar_que(descricao: &str, condicao: impl Fn() -> bool) {
    let prazo = tokio::time::Instant::now() + PRAZO;
    while !condicao() {
        assert!(tokio::time::Instant::now() < prazo, "não aconteceu em 5 s: {descricao}");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pedir_acompanhar_a_cada_intervalo_e_gravar_o_texto_em_todas_as_mensagens_com_o_audio() {
    let servidor = Servidor::subir().await;
    {
        let mut respostas = servidor.respostas();
        respostas.put.push_back(transcricao(1, "", ""));
        respostas.get.push_back(transcricao(1, "", ""));
        respostas.get.push_back(transcricao(2, "bom dia", ""));
    }
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = montar(&servidor, Arc::clone(&banco), false).await;
    let repositorio = transcricoes(&nucleo);

    repositorio.transcrever(&audio(1)).await.expect("pedida");
    assert_eq!(servidor.pedidos(), [audio(1)]);
    assert_eq!(
        no_banco(&banco),
        [(1, 1, String::new()), (2, 1, String::new()), (3, 0, String::new())],
        "processando nas duas com o áudio"
    );
    assert!(
        servidor.consultas().is_empty(),
        "a primeira consulta espera o intervalo"
    );

    esperar_que("o texto chegou", || no_banco(&banco)[0].1 == 2).await;
    assert_eq!(
        no_banco(&banco),
        [
            (1, 2, "bom dia".to_owned()),
            (2, 2, "bom dia".to_owned()),
            (3, 0, String::new())
        ]
    );
    // Terminou: não consulta mais.
    tokio::time::sleep(INTERVALO * 4).await;
    assert_eq!(servidor.consultas(), [audio(1), audio(1)]);
    assert!(repositorio.estado().atual().pedindo.is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn os_recursos_sem_transcritor_desligam_antes_de_pedir_e_com_ele_ligam() {
    let servidor = Servidor::subir().await;
    servidor.respostas().recursos = Some(SEM_TRANSCRITOR);
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = montar(&servidor, Arc::clone(&banco), true).await;
    let repositorio = transcricoes(&nucleo);

    esperar_que("os recursos sem transcritor", || repositorio.desligada()).await;
    assert!(servidor.pedidos().is_empty(), "nada foi pedido");

    // A conta seguinte, num servidor com o transcritor.
    nucleo.sair_da_conta().await;
    esperar_que("o fim esquece", || nucleo.recursos().recursos().atual().is_none()).await;
    assert!(!repositorio.desligada(), "sem saber, ligada");
    servidor.respostas().recursos = Some(COM_TRANSCRITOR);
    entrar(&nucleo, 8).await;
    esperar_que("os recursos com transcritor", || {
        nucleo.recursos().recursos().atual().is_some_and(|r| r.transcricao)
    })
    .await;
    assert!(!repositorio.desligada());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_servidor_sem_transcritor_desliga_e_o_limpar_e_o_fim_da_sessao_religam() {
    let servidor = Servidor::subir().await;
    servidor.respostas().put.push_back((400, NAO_CONFIGURADA.into()));
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = montar(&servidor, Arc::clone(&banco), false).await;
    let repositorio = transcricoes(&nucleo);
    assert!(!repositorio.desligada());

    let erro = repositorio.transcrever(&audio(2)).await.expect_err("recusada");
    assert!(matches!(erro, ErroApi::Servidor { status: 400, .. }), "{erro:?}");
    assert!(repositorio.desligada());
    assert!(repositorio.estado().atual().pedindo.is_empty());

    repositorio.limpar();
    assert!(!repositorio.desligada());

    // De novo, e o fim da sessão também religa (outro servidor pode ter o transcritor).
    repositorio.transcrever(&audio(2)).await.expect_err("recusada");
    assert!(repositorio.desligada());
    nucleo.sair_da_conta().await;
    esperar_que("o fim da sessão religa", || !repositorio.desligada()).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_erro_do_transcritor_guarda_o_motivo_e_tentar_de_novo_o_limpa() {
    let servidor = Servidor::subir().await;
    {
        let mut respostas = servidor.respostas();
        respostas.put.push_back(transcricao(3, "", "Arquivo sem áudio"));
        respostas.put.push_back(transcricao(2, "ok", ""));
    }
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = montar(&servidor, Arc::clone(&banco), false).await;
    let repositorio = transcricoes(&nucleo);

    repositorio.transcrever(&audio(2)).await.expect("respondida");
    assert_eq!(no_banco(&banco)[2], (3, 3, String::new()));
    assert_eq!(
        repositorio.estado().atual().erros.get(&audio(2)).map(String::as_str),
        Some("Arquivo sem áudio")
    );

    repositorio.transcrever(&audio(2)).await.expect("respondida");
    assert_eq!(no_banco(&banco)[2], (3, 2, "ok".to_owned()));
    assert!(!repositorio.estado().atual().erros.contains_key(&audio(2)));
    tokio::time::sleep(INTERVALO * 3).await;
    assert!(
        servidor.consultas().is_empty(),
        "nenhuma consulta: não ficou processando"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_pedido_repetido_no_ar_nao_sai() {
    let servidor = Servidor::subir().await;
    {
        let mut respostas = servidor.respostas();
        respostas.put.push_back(transcricao(2, "oi", ""));
        respostas.lento = true;
    }
    let banco = Arc::new(Banco::em_memoria().expect("banco"));
    let nucleo = montar(&servidor, Arc::clone(&banco), false).await;
    let repositorio = transcricoes(&nucleo);

    let primeiro = tokio::spawn({
        let repositorio = repositorio.clone();
        async move { repositorio.transcrever(&audio(2)).await }
    });
    esperar_que("o PUT no ar", || servidor.pedidos().len() == 1).await;
    assert!(
        repositorio.estado().atual().pedindo.contains(&audio(2)),
        "o botão desligado"
    );
    repositorio.transcrever(&audio(2)).await.expect("ignorado");
    primeiro.await.expect("a tarefa").expect("respondida");
    assert_eq!(servidor.pedidos(), [audio(2)], "um PUT só");
    assert!(repositorio.estado().atual().pedindo.is_empty());
    assert_eq!(no_banco(&banco)[2], (3, 2, "oi".to_owned()));
}
