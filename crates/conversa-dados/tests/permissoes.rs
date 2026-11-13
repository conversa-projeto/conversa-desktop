//! Teste da 2.20 (`TODO.md`, FC-814, GER-09; ≈ K `SistemaRepositorio`): as minhas permissões de
//! uso pelo núcleo, com o servidor falso.
//!
//! - antes da sessão, e antes de chegarem, tudo pode (como o web);
//! - o `GET /usuario/permissoes` no começo de cada sessão; o fim da sessão volta ao padrão (outra
//!   conta não herda), e a leitura presa da conta anterior não segura a da seguinte nem volta
//!   depois;
//! - a janela que volta a aparecer lê de novo (o administrador pode ter mudado); a que já estava à
//!   mostra, não; sem resposta, fica o que já se sabia;
//! - com a leitura desligada (os testes que não são dela), nenhuma busca.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use conversa_dados::{ConfigDoNucleo, Nucleo};
use conversa_modelo::Segredo;
use conversa_modelo::permissoes::{PermissoesDeUso, codigo};
use conversa_modelo::sessao::Sessao;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_testes::{RespostaFalsa, ServidorHttpFalso, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(5);
/// Quanto esperar para ter certeza de que algo **não** foi pedido.
const NADA_ACONTECE: Duration = Duration::from_millis(300);
const ROTA: &str = "/api/usuario/permissoes";
/// A conta cuja leitura fica presa: o servidor falso segura o corpo da resposta por
/// [`ATRASO_DA_LENTA`].
const LENTA: i64 = 70;
const ATRASO_DA_LENTA: Duration = Duration::from_secs(3);

/// O que o servidor responde no `GET /usuario/permissoes`: o status e a lista.
type Resposta = Arc<Mutex<(u16, Vec<&'static str>)>>;

async fn servidor(resposta: &Resposta) -> ServidorHttpFalso {
    let http = ServidorHttpFalso::subir().await;
    let resposta = Arc::clone(resposta);
    http.despachar(move |r| {
        if r.metodo == "GET" && r.caminho() == ROTA {
            let (status, codigos) = resposta.lock().unwrap_or_else(PoisonError::into_inner).clone();
            let corpo = if status == 200 {
                serde_json::to_string(&codigos).expect("json")
            } else {
                r#"{"error":"fora do ar"}"#.to_string()
            };
            let resposta = RespostaFalsa::json(status, &corpo);
            let da_lenta = r
                .cabecalho("authorization")
                .is_some_and(|valor| valor.ends_with(&token_de(LENTA)));
            return Some(if da_lenta {
                resposta.com_atraso(ATRASO_DA_LENTA)
            } else {
                resposta
            });
        }
        sincronizacao_vazia(r).or_else(|| Some(RespostaFalsa::json(500, r#"{"error":"fora do teste"}"#)))
    });
    http
}

fn nucleo(http: &ServidorHttpFalso, ler: bool) -> Nucleo {
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            ler_as_permissoes: ler,
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    nucleo
        .servidor()
        .salvar(ServerConfig::a_partir_de(&http.url("/")).expect("endereço"))
        .expect("salva");
    nucleo
}

fn token_de(usuario_id: i64) -> String {
    format!("tok-da-sessao-{usuario_id}")
}

fn sessao(usuario_id: i64) -> Sessao {
    Sessao {
        token: Segredo::new(token_de(usuario_id)),
        usuario_id,
        nome: "Ana Souza".into(),
        email: None,
        telefone: None,
        avatar_identificador: None,
        dispositivo_id: Some(12),
    }
}

fn pedidas(http: &ServidorHttpFalso) -> usize {
    http.recebidas_em("GET", ROTA).len()
}

async fn esperar(nucleo: &Nucleo, pronto: impl Fn(&PermissoesDeUso) -> bool) -> bool {
    let inicio = Instant::now();
    while inicio.elapsed() < PRAZO {
        if pronto(&nucleo.permissoes().de_uso().atual()) {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    false
}

fn mudar(resposta: &Resposta, status: u16, codigos: &[&'static str]) {
    *resposta.lock().unwrap_or_else(PoisonError::into_inner) = (status, codigos.to_vec());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn as_permissoes_chegam_a_cada_sessao_e_o_fim_volta_ao_padrao() {
    let resposta: Resposta = Arc::new(Mutex::new((200, vec![codigo::REAGIR, codigo::IMAGEM])));
    let http = servidor(&resposta).await;
    let nucleo = nucleo(&http, true);

    // Sem sessão: tudo pode, e nada é pedido.
    tokio::time::sleep(NADA_ACONTECE).await;
    let antes = nucleo.permissoes().de_uso().atual();
    assert!(!antes.carregou() && antes.pode(codigo::GRUPO));
    assert_eq!(pedidas(&http), 0);

    nucleo.sessao().salvar(sessao(7)).await;
    assert!(
        esperar(&nucleo, PermissoesDeUso::carregou).await,
        "as permissões não chegaram"
    );
    let de_uso = nucleo.permissoes().de_uso().atual();
    assert!(de_uso.pode(codigo::REAGIR) && de_uso.pode(codigo::IMAGEM));
    assert!(!de_uso.pode(codigo::GRUPO), "só as da lista");
    assert_eq!(pedidas(&http), 1);

    // O fim da sessão: o padrão de novo, e a conta seguinte lê as dela.
    nucleo.sair_da_conta().await;
    assert!(
        esperar(&nucleo, |p| !p.carregou()).await,
        "as da conta anterior ficaram"
    );
    mudar(&resposta, 200, &[codigo::GRUPO]);
    nucleo.sessao().salvar(sessao(8)).await;
    assert!(esperar(&nucleo, |p| p.carregou() && p.pode(codigo::GRUPO)).await);
    assert!(!nucleo.permissoes().de_uso().atual().pode(codigo::REAGIR));
    assert_eq!(pedidas(&http), 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_janela_que_volta_le_de_novo_e_sem_resposta_fica_o_que_ja_se_sabia() {
    let resposta: Resposta = Arc::new(Mutex::new((200, vec![codigo::REAGIR])));
    let http = servidor(&resposta).await;
    let nucleo = nucleo(&http, true);
    nucleo.sessao().salvar(sessao(7)).await;
    assert!(esperar(&nucleo, PermissoesDeUso::carregou).await);
    assert_eq!(pedidas(&http), 1);

    // À mostra de novo (o foco, o restaurar de quem já estava à mostra): nada.
    nucleo.definir_janela_visivel(true);
    tokio::time::sleep(NADA_ACONTECE).await;
    assert_eq!(pedidas(&http), 1, "a janela já estava à mostra");

    // Escondida (na bandeja, minimizada): nada; volta: lê de novo, e o que mudou vale.
    mudar(&resposta, 200, &[codigo::REAGIR, codigo::GRUPO]);
    nucleo.definir_janela_visivel(false);
    tokio::time::sleep(NADA_ACONTECE).await;
    assert_eq!(pedidas(&http), 1, "escondida, não lê");
    nucleo.definir_janela_visivel(true);
    assert!(
        esperar(&nucleo, |p| p.pode(codigo::GRUPO)).await,
        "a volta não leu de novo"
    );
    assert_eq!(pedidas(&http), 2);

    // O servidor fora: fica o que já se sabia.
    mudar(&resposta, 500, &[]);
    nucleo.definir_janela_visivel(false);
    nucleo.definir_janela_visivel(true);
    let inicio = Instant::now();
    while pedidas(&http) < 3 && inicio.elapsed() < PRAZO {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert_eq!(pedidas(&http), 3);
    tokio::time::sleep(NADA_ACONTECE).await;
    let de_uso = nucleo.permissoes().de_uso().atual();
    assert!(de_uso.carregou() && de_uso.pode(codigo::GRUPO) && !de_uso.pode(codigo::VIDEO));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_conta_seguinte_nao_espera_a_leitura_presa_da_anterior() {
    let resposta: Resposta = Arc::new(Mutex::new((200, vec![codigo::REAGIR])));
    let http = servidor(&resposta).await;
    let nucleo = nucleo(&http, true);
    nucleo.sessao().salvar(sessao(LENTA)).await;
    let inicio = Instant::now();
    while pedidas(&http) < 1 && inicio.elapsed() < PRAZO {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert_eq!(pedidas(&http), 1, "a leitura da conta lenta não saiu");

    // A leitura da lenta está presa; a conta seguinte lê as dela na hora.
    mudar(&resposta, 200, &[codigo::GRUPO]);
    nucleo.sair_da_conta().await;
    nucleo.sessao().salvar(sessao(8)).await;
    let troca = Instant::now();
    assert!(
        esperar(&nucleo, PermissoesDeUso::carregou).await,
        "as da conta seguinte não chegaram"
    );
    assert!(
        troca.elapsed() < ATRASO_DA_LENTA,
        "a conta seguinte esperou a leitura da anterior ({:?})",
        troca.elapsed()
    );
    let so_as_dela = |p: &PermissoesDeUso| p.pode(codigo::GRUPO) && !p.pode(codigo::REAGIR);
    assert!(so_as_dela(&nucleo.permissoes().de_uso().atual()));

    // O fim do prazo da lenta não traz as dela de volta.
    tokio::time::sleep(ATRASO_DA_LENTA).await;
    assert!(
        so_as_dela(&nucleo.permissoes().de_uso().atual()),
        "as da conta anterior ficaram"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn com_a_leitura_desligada_nenhuma_busca_e_tudo_pode() {
    let resposta: Resposta = Arc::new(Mutex::new((200, vec![])));
    let http = servidor(&resposta).await;
    let nucleo = nucleo(&http, false);
    nucleo.sessao().salvar(sessao(7)).await;
    nucleo.definir_janela_visivel(false);
    nucleo.definir_janela_visivel(true);
    tokio::time::sleep(NADA_ACONTECE).await;
    assert_eq!(pedidas(&http), 0);
    assert_eq!(nucleo.permissoes().de_uso().atual(), PermissoesDeUso::default());
}
