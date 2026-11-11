//! Teste da 2.8 (`TODO.md`, FC-210, CON-06, CON-11; ≈ K `ConversasRepositorioTest.kt`, os casos da
//! direta): os contatos e a conversa direta, com o servidor falso.
//! - os contatos vêm do banco sem o próprio usuário, e a troca de sessão separa o novo;
//! - a direta que existe é reaproveitada, sem nada ir ao servidor;
//! - a nova cria, põe a pessoa e o contato, nessa ordem, e recarrega a lista; abrir de novo não
//!   cria outra;
//! - a falha no segundo `PUT` deixa a direta incompleta (S8), e a nova tentativa só põe os membros
//!   nela; a falha ao criar não deixa nada.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use conversa_banco::Banco;
use conversa_dados::{ConfigDoNucleo, ErroDaDireta, Nucleo};
use conversa_modelo::Segredo;
use conversa_modelo::sessao::Sessao;
use conversa_rede::http::ConfigHttp;
use conversa_rede::{ErroApi, ServerConfig};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso};

const EU: i64 = 7;
const CONTATO: i64 = 20;
const CRIADA: i64 = 99;
const PRAZO: Duration = Duration::from_secs(5);

/// Uma direta como o `GET /conversas` manda.
fn direta(id: i64, destinatario: i64, nome: &str) -> String {
    format!(
        r#"{{"id":{id},"descricao":null,"nome":"{nome}","tipo":1,"destinatario_id":{destinatario},"mensagens_sem_visualizar":0}}"#
    )
}

fn lista(itens: &[String]) -> String {
    format!("[{}]", itens.join(","))
}

/// O servidor falso das conversas: a lista que o teste troca, o `PUT /conversa` que cria a 99 e o
/// `PUT /conversa/usuario` que falha para o contato quando o teste manda.
struct Servidor {
    http: ServidorHttpFalso,
    conversas: Arc<Mutex<String>>,
    recusar_o_contato: Arc<AtomicBool>,
    recusar_a_criacao: Arc<AtomicBool>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let conversas = Arc::new(Mutex::new(lista(&[direta(1, 8, "Bruno")])));
        let recusar_o_contato = Arc::new(AtomicBool::new(false));
        let recusar_a_criacao = Arc::new(AtomicBool::new(false));
        http.despachar({
            let conversas = Arc::clone(&conversas);
            let recusar_o_contato = Arc::clone(&recusar_o_contato);
            let recusar_a_criacao = Arc::clone(&recusar_a_criacao);
            move |r| match (r.metodo.as_str(), r.caminho()) {
                ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &conversas.lock().expect("lista"))),
                ("PUT", "/api/conversa") if recusar_a_criacao.load(Ordering::SeqCst) => {
                    Some(RespostaFalsa::json(500, r#"{"error":"erro interno"}"#))
                }
                ("PUT", "/api/conversa") => Some(RespostaFalsa::json(
                    200,
                    &format!(r#"{{"id":{CRIADA},"descricao":"","tipo":1,"inserida":"2026-11-10T12:00:00.000Z","criado_por":{EU}}}"#),
                )),
                ("PUT", "/api/conversa/usuario") => {
                    let do_contato = r.corpo_texto().is_some_and(|c| c.contains(&format!(r#""usuario_id":{CONTATO}"#)));
                    if do_contato && recusar_o_contato.load(Ordering::SeqCst) {
                        return Some(RespostaFalsa::fechar_sem_responder());
                    }
                    Some(RespostaFalsa::json(
                        200,
                        &format!(r#"{{"id":500,"conversa_id":{CRIADA},"usuario_id":{EU}}}"#),
                    ))
                }
                ("GET", "/api/usuario/contatos") => Some(RespostaFalsa::json(
                    200,
                    r#"[{"id":7,"nome":"Ana Souza","login":"ana.souza"},
                        {"id":8,"nome":"Bruno Lima","login":"bruno"},
                        {"id":9,"nome":"Carla Dias","login":"carla"}]"#,
                )),
                _ => None,
            }
        });
        Self {
            http,
            conversas,
            recusar_o_contato,
            recusar_a_criacao,
        }
    }

    fn trocar_a_lista(&self, corpo: String) {
        *self.conversas.lock().expect("lista") = corpo;
    }

    /// As escritas e as leituras da lista, na ordem: `PUT /api/conversa {..}`, `GET /api/conversas`.
    fn pedidos(&self) -> Vec<String> {
        self.http
            .recebidas()
            .into_iter()
            .filter(|r| r.caminho() != "/api/usuario/contatos")
            .map(|r| match r.corpo_texto() {
                Some(corpo) if !corpo.is_empty() => format!("{} {} {corpo}", r.metodo, r.caminho()),
                _ => format!("{} {}", r.metodo, r.caminho()),
            })
            .collect()
    }

    fn criacoes(&self) -> usize {
        self.http.recebidas_em("PUT", "/api/conversa").len()
    }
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

/// O núcleo com o banco, o servidor falso salvo e, com `usuario`, a sessão aberta; a lista de
/// conversas já carregada.
async fn montar(servidor: &Servidor, usuario: Option<i64>) -> Nucleo {
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            banco: Some(Arc::new(Banco::em_memoria().expect("banco"))),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    nucleo
        .servidor()
        .salvar(ServerConfig::a_partir_de(&servidor.http.url("/")).expect("endereço"))
        .expect("servidor salvo");
    if let Some(usuario) = usuario {
        nucleo.sessao().salvar(sessao(usuario)).await;
        let mut atual = nucleo.usuario();
        tokio::time::timeout(PRAZO, atual.wait_for(|u| *u == Some(usuario)))
            .await
            .expect("o usuário da sessão")
            .expect("o estado existe");
    }
    nucleo.conversas().atualizar().await.expect("a lista");
    nucleo
}

async fn esperar_que(descricao: &str, condicao: impl Fn() -> bool) {
    let prazo = tokio::time::Instant::now() + PRAZO;
    while !condicao() {
        assert!(tokio::time::Instant::now() < prazo, "não aconteceu em 5 s: {descricao}");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

fn ids(contatos: &[conversa_modelo::conversa::Contato]) -> Vec<i64> {
    contatos.iter().map(|c| c.id).collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn os_contatos_vem_do_banco_sem_o_proprio_usuario() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor, Some(EU)).await;
    let contatos = nucleo.contatos().expect("com o banco, os contatos").clone();

    assert!(contatos.atualizar().await, "o GET /usuario/contatos");
    esperar_que("os outros", || ids(&contatos.outros()) == [8, 9]).await;
    assert_eq!(contatos.eu().map(|c| c.nome), Some("Ana Souza".to_string()));

    // Outra conta entra: a lista do banco é a mesma, e o próprio passa a ser o novo.
    nucleo.sessao().salvar(sessao(8)).await;
    esperar_que("os outros da outra conta", || ids(&contatos.outros()) == [7, 9]).await;
    assert_eq!(contatos.eu().map(|c| c.id), Some(8));

    // O fim da sessão apaga o banco, e a lista vai junto.
    nucleo.sair_da_conta().await;
    esperar_que("a lista vazia", || contatos.outros().is_empty()).await;
    assert_eq!(contatos.eu(), None);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_direta_que_existe_e_reaproveitada_sem_ir_ao_servidor() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor, Some(EU)).await;
    let antes = servidor.pedidos();

    assert_eq!(nucleo.conversas().obter_ou_criar_direta(8).await, Ok(1));
    assert_eq!(servidor.pedidos(), antes, "nada foi ao servidor");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_direta_nova_cria_poe_eu_e_o_contato_e_abrir_de_novo_nao_cria_outra() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor, Some(EU)).await;
    servidor.trocar_a_lista(lista(&[direta(1, 8, "Bruno"), direta(CRIADA, CONTATO, "Daniel")]));
    let antes = servidor.pedidos().len();

    assert_eq!(nucleo.conversas().obter_ou_criar_direta(CONTATO).await, Ok(CRIADA));
    assert_eq!(
        servidor.pedidos()[antes..],
        [
            r#"PUT /api/conversa {"descricao":"","tipo":1}"#.to_string(),
            format!(r#"PUT /api/conversa/usuario {{"conversa_id":{CRIADA},"usuario_id":{EU}}}"#),
            format!(r#"PUT /api/conversa/usuario {{"conversa_id":{CRIADA},"usuario_id":{CONTATO}}}"#),
            "GET /api/conversas".to_string(),
        ]
    );
    // A direta entrou na lista, com o nome do contato.
    let nova = nucleo.conversas().atuais().into_iter().find(|c| c.id == CRIADA);
    assert_eq!(nova.and_then(|c| c.nome), Some("Daniel".to_string()));

    // Abrir de novo: a mesma, sem criar outra.
    assert_eq!(nucleo.conversas().obter_ou_criar_direta(CONTATO).await, Ok(CRIADA));
    assert_eq!(servidor.criacoes(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_falha_no_segundo_put_deixa_a_direta_incompleta_e_tentar_de_novo_nao_cria_outra() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor, Some(EU)).await;
    servidor.recusar_o_contato.store(true, Ordering::SeqCst);

    let erro = nucleo.conversas().obter_ou_criar_direta(CONTATO).await;
    match erro {
        Err(ErroDaDireta::Incompleta { conversa_id, erro }) => {
            assert_eq!(conversa_id, CRIADA);
            assert!(matches!(erro, ErroApi::SemConexao { .. }), "{erro:?}");
        }
        outro => panic!("devia ficar incompleta: {outro:?}"),
    }
    assert_eq!(servidor.criacoes(), 1);
    assert!(
        servidor.http.recebidas_em("GET", "/api/conversas").len() == 1,
        "sem recarga"
    );

    // Tentar de novo: só os membros, na que já foi criada.
    servidor.recusar_o_contato.store(false, Ordering::SeqCst);
    servidor.trocar_a_lista(lista(&[direta(1, 8, "Bruno"), direta(CRIADA, CONTATO, "Daniel")]));
    let antes = servidor.pedidos().len();
    assert_eq!(nucleo.conversas().obter_ou_criar_direta(CONTATO).await, Ok(CRIADA));
    assert_eq!(servidor.criacoes(), 1, "não criou outra");
    assert_eq!(
        servidor.pedidos()[antes..],
        [
            format!(r#"PUT /api/conversa/usuario {{"conversa_id":{CRIADA},"usuario_id":{EU}}}"#),
            format!(r#"PUT /api/conversa/usuario {{"conversa_id":{CRIADA},"usuario_id":{CONTATO}}}"#),
            "GET /api/conversas".to_string(),
        ]
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_falha_ao_criar_nao_deixa_nada_e_sem_sessao_nada_sai() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor, Some(EU)).await;
    servidor.recusar_a_criacao.store(true, Ordering::SeqCst);

    let erro = nucleo.conversas().obter_ou_criar_direta(CONTATO).await;
    assert!(
        matches!(erro, Err(ErroDaDireta::Api(ErroApi::Servidor { status: 500, .. }))),
        "{erro:?}"
    );
    assert!(servidor.http.recebidas_em("PUT", "/api/conversa/usuario").is_empty());

    // Depois da falha ao criar, a próxima tentativa cria do começo.
    servidor.recusar_a_criacao.store(false, Ordering::SeqCst);
    assert_eq!(nucleo.conversas().obter_ou_criar_direta(CONTATO).await, Ok(CRIADA));
    assert_eq!(servidor.criacoes(), 2);

    // Sem sessão, nada sai.
    let sem_sessao = Servidor::subir().await;
    let nucleo = montar(&sem_sessao, None).await;
    assert_eq!(
        nucleo.conversas().obter_ou_criar_direta(CONTATO).await,
        Err(ErroDaDireta::SemSessao)
    );
    assert_eq!(sem_sessao.criacoes(), 0);
}
