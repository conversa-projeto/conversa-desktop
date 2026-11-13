//! Teste da 2.13 (`TODO.md`, FC-211, CON-07; ≈ K `ConversasRepositorioTest.kt`, o grupo): criar o
//! grupo com o servidor falso.
//! - cria com o nome sem os espaços das pontas, põe eu e cada membro (sem repetir), um depois do
//!   outro, e recarrega a lista, com o grupo nela;
//! - a falha num membro deixa o grupo incompleto (S8), com os que faltam, e a lista recarregada; o
//!   "Tentar de novo" só põe os que faltam, no mesmo grupo;
//! - a falha ao criar (o 403 sem a permissão `grupo`) não põe ninguém; sem sessão, nada sai;
//! - o emoji escolhido (2.23, CON-15) vai depois dos membros e antes da recarga; se só ele falha,
//!   o grupo fica pronto; com o grupo incompleto, ele vai no "Tentar de novo".

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use conversa_banco::Banco;
use conversa_dados::{AvatarDoGrupo, ConfigDoNucleo, ErroDoGrupo, Nucleo};
use conversa_modelo::Segredo;
use conversa_modelo::sessao::Sessao;
use conversa_rede::http::ConfigHttp;
use conversa_rede::{ErroApi, ServerConfig};
use conversa_testes::{RespostaFalsa, ServidorHttpFalso};

const EU: i64 = 7;
const CRIADO: i64 = 77;
const RECUSADO: i64 = 9;
const PRAZO: Duration = Duration::from_secs(5);

/// Um grupo como o `GET /conversas` manda.
fn grupo(id: i64, nome: &str) -> String {
    format!(r#"{{"id":{id},"descricao":"{nome}","tipo":2,"mensagens_sem_visualizar":0}}"#)
}

/// O servidor falso: a lista que o teste troca, o `PUT /conversa` que cria o 77 (ou recusa com o
/// 403), o `PUT /conversa/usuario` que falha para o 9 quando o teste manda e o `PATCH /conversa`
/// do emoji (que falha com `avatar_fora`).
struct Servidor {
    http: ServidorHttpFalso,
    conversas: Arc<Mutex<String>>,
    recusar_o_membro: Arc<AtomicBool>,
    sem_permissao: Arc<AtomicBool>,
    avatar_fora: Arc<AtomicBool>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let conversas = Arc::new(Mutex::new(format!("[{}]", grupo(1, "Família"))));
        let recusar_o_membro = Arc::new(AtomicBool::new(false));
        let sem_permissao = Arc::new(AtomicBool::new(false));
        let avatar_fora = Arc::new(AtomicBool::new(false));
        http.despachar({
            let conversas = Arc::clone(&conversas);
            let recusar_o_membro = Arc::clone(&recusar_o_membro);
            let sem_permissao = Arc::clone(&sem_permissao);
            let avatar_fora = Arc::clone(&avatar_fora);
            move |r| match (r.metodo.as_str(), r.caminho()) {
                ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, &conversas.lock().expect("lista"))),
                ("PATCH", "/api/conversa") if avatar_fora.load(Ordering::SeqCst) => {
                    Some(RespostaFalsa::json(500, r#"{"error":"erro interno"}"#))
                }
                ("PATCH", "/api/conversa") => Some(RespostaFalsa::json(
                    200,
                    &format!(r#"{{"id":{CRIADO},"descricao":"Projeto","tipo":2,"criado_por":{EU}}}"#),
                )),
                ("PUT", "/api/conversa") if sem_permissao.load(Ordering::SeqCst) => {
                    Some(RespostaFalsa::json(403, r#"{"error":"Acesso negado!"}"#))
                }
                ("PUT", "/api/conversa") => Some(RespostaFalsa::json(
                    200,
                    &format!(
                        r#"{{"id":{CRIADO},"descricao":"Projeto","tipo":2,"inserida":"2026-11-11T12:00:00.000Z","criado_por":{EU}}}"#
                    ),
                )),
                ("PUT", "/api/conversa/usuario") => {
                    let do_recusado = r
                        .corpo_texto()
                        .is_some_and(|c| c.contains(&format!(r#""usuario_id":{RECUSADO}"#)));
                    if do_recusado && recusar_o_membro.load(Ordering::SeqCst) {
                        return Some(RespostaFalsa::json(500, r#"{"error":"erro interno"}"#));
                    }
                    Some(RespostaFalsa::json(
                        200,
                        &format!(r#"{{"id":500,"conversa_id":{CRIADO},"usuario_id":{EU}}}"#),
                    ))
                }
                _ => None,
            }
        });
        Self {
            http,
            conversas,
            recusar_o_membro,
            sem_permissao,
            avatar_fora,
        }
    }

    /// A lista do servidor passa a ter o grupo criado.
    fn com_o_grupo(&self) {
        *self.conversas.lock().expect("lista") = format!("[{},{}]", grupo(1, "Família"), grupo(CRIADO, "Projeto"));
    }

    /// Os pedidos, na ordem: `PUT /api/conversa {..}`, `GET /api/conversas`.
    fn pedidos(&self) -> Vec<String> {
        self.http
            .recebidas()
            .into_iter()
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

fn membro(usuario: i64) -> String {
    format!(r#"PUT /api/conversa/usuario {{"conversa_id":{CRIADO},"usuario_id":{usuario}}}"#)
}

/// O `PATCH` do emoji: os dois campos, a imagem `null`.
fn com_o_emoji(emoji: &str) -> String {
    format!(r#"PATCH /api/conversa {{"id":{CRIADO},"avatar_anexo_id":null,"emoji":"{emoji}"}}"#)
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

fn tem_o_grupo(nucleo: &Nucleo) -> bool {
    nucleo.conversas().atuais().iter().any(|c| c.id == CRIADO)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cria_poe_eu_e_cada_membro_um_por_vez_e_recarrega_a_lista() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor, Some(EU)).await;
    servidor.com_o_grupo();
    let antes = servidor.pedidos().len();

    // O nome sem os espaços das pontas; eu e o 8 repetidos entram uma vez só.
    let criado = nucleo
        .conversas()
        .criar_grupo("  Projeto ", &[8, RECUSADO, 8, EU], None)
        .await;
    assert_eq!(criado, Ok(CRIADO));
    assert_eq!(
        servidor.pedidos()[antes..],
        [
            r#"PUT /api/conversa {"descricao":"Projeto","tipo":2}"#.to_string(),
            membro(EU),
            membro(8),
            membro(RECUSADO),
            "GET /api/conversas".to_string(),
        ]
    );
    assert!(tem_o_grupo(&nucleo), "o grupo entrou na lista");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_falha_num_membro_deixa_o_grupo_incompleto_e_tentar_de_novo_so_poe_os_que_faltam() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor, Some(EU)).await;
    servidor.com_o_grupo();
    servidor.recusar_o_membro.store(true, Ordering::SeqCst);
    let antes = servidor.pedidos().len();

    // Com um emoji escolhido: ele só vai quando todos entrarem.
    let emoji = AvatarDoGrupo::Emoji("🚀".into());
    let erro = nucleo
        .conversas()
        .criar_grupo("Projeto", &[8, RECUSADO, 10], Some(&emoji))
        .await;
    match erro {
        Err(ErroDoGrupo::Incompleto {
            conversa_id,
            faltam,
            erro,
        }) => {
            assert_eq!(conversa_id, CRIADO);
            assert_eq!(faltam, [RECUSADO, 10], "o que falhou e os de depois");
            assert!(matches!(erro, ErroApi::Servidor { status: 500, .. }), "{erro:?}");
        }
        outro => panic!("devia ficar incompleto: {outro:?}"),
    }
    // Parou no que falhou, e a lista veio de novo: o grupo existe, comigo nele.
    assert_eq!(
        servidor.pedidos()[antes..],
        [
            r#"PUT /api/conversa {"descricao":"Projeto","tipo":2}"#.to_string(),
            membro(EU),
            membro(8),
            membro(RECUSADO),
            "GET /api/conversas".to_string(),
        ]
    );
    assert!(tem_o_grupo(&nucleo));

    // Tentar de novo: só os que faltam, no mesmo grupo, e o emoji depois deles.
    servidor.recusar_o_membro.store(false, Ordering::SeqCst);
    let antes = servidor.pedidos().len();
    assert_eq!(
        nucleo
            .conversas()
            .completar_grupo(CRIADO, &[RECUSADO, 10], Some(&emoji))
            .await,
        Ok(CRIADO)
    );
    assert_eq!(servidor.criacoes(), 1, "não criou outro");
    assert_eq!(
        servidor.pedidos()[antes..],
        [
            membro(RECUSADO),
            membro(10),
            com_o_emoji("🚀"),
            "GET /api/conversas".to_string()
        ]
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn o_emoji_vai_depois_dos_membros_e_se_so_ele_falha_o_grupo_fica_pronto() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor, Some(EU)).await;
    servidor.com_o_grupo();
    let antes = servidor.pedidos().len();

    let emoji = AvatarDoGrupo::Emoji("🏠".into());
    let criado = nucleo.conversas().criar_grupo("Projeto", &[8], Some(&emoji)).await;
    assert_eq!(criado, Ok(CRIADO));
    assert_eq!(
        servidor.pedidos()[antes..],
        [
            r#"PUT /api/conversa {"descricao":"Projeto","tipo":2}"#.to_string(),
            membro(EU),
            membro(8),
            com_o_emoji("🏠"),
            "GET /api/conversas".to_string(),
        ],
        "o grupo entra na lista já com o emoji"
    );

    // O emoji que falha não desfaz o grupo: ele fica pronto, e a lista vem.
    servidor.avatar_fora.store(true, Ordering::SeqCst);
    let antes = servidor.pedidos().len();
    let criado = nucleo.conversas().criar_grupo("Projeto", &[8], Some(&emoji)).await;
    assert_eq!(criado, Ok(CRIADO));
    assert_eq!(
        servidor.pedidos()[antes..].last().map(String::as_str),
        Some("GET /api/conversas")
    );
    assert!(tem_o_grupo(&nucleo));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sem_a_permissao_nada_e_criado_e_sem_sessao_nada_sai() {
    let servidor = Servidor::subir().await;
    let nucleo = montar(&servidor, Some(EU)).await;
    servidor.sem_permissao.store(true, Ordering::SeqCst);

    let erro = nucleo.conversas().criar_grupo("Projeto", &[8], None).await;
    match &erro {
        Err(ErroDoGrupo::Api(erro @ ErroApi::Servidor { status: 403, .. })) => {
            assert_eq!(erro.texto_do_servidor(), Some("Acesso negado!"));
        }
        outro => panic!("devia ser o 403: {outro:?}"),
    }
    assert!(servidor.http.recebidas_em("PUT", "/api/conversa/usuario").is_empty());
    assert_eq!(
        servidor.http.recebidas_em("GET", "/api/conversas").len(),
        1,
        "sem recarga"
    );

    // Sem sessão, nada sai (nem o completar).
    let sem_sessao = Servidor::subir().await;
    let nucleo = montar(&sem_sessao, None).await;
    assert_eq!(
        nucleo.conversas().criar_grupo("Projeto", &[8], None).await,
        Err(ErroDoGrupo::SemSessao)
    );
    assert_eq!(
        nucleo.conversas().completar_grupo(CRIADO, &[8], None).await,
        Err(ErroDoGrupo::SemSessao)
    );
    assert_eq!(sem_sessao.criacoes(), 0);
    assert!(sem_sessao.http.recebidas_em("PUT", "/api/conversa/usuario").is_empty());
}
