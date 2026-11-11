//! Teste da 2.11 (`TODO.md`, FC-208, CON-04; NOT-01…03): a regra dos avisos no núcleo, pelo
//! caminho de verdade (o socket falso conecta, a sincronização busca as mensagens novas no
//! servidor falso e manda o lote, e os avisos decidem). O toast e o som são da Etapa 5: aqui, o
//! [`Aviso`] que eles vão seguir.
//! - a mensagem nova numa arquivada não avisa (nem toast, nem som); a de outra conversa avisa;
//! - a conversa aberta com a janela focada não avisa;
//! - arquivar fecha o aviso aberto; a arquivada não conta no total de não lidas.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use conversa_banco::Banco;
use conversa_dados::{Aviso, ConfigDoNucleo, Nucleo};
use conversa_modelo::aviso::total_de_nao_lidas;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, EstadoConexao};
use conversa_rede::{RealtimeClient, ServerConfig};
use conversa_testes::{ConexaoFalsa, RespostaFalsa, ServidorHttpFalso, SocketFalso, fixtures, sincronizacao_vazia};
use tokio::sync::broadcast;
use tokio::sync::broadcast::error::TryRecvError;

const PRAZO: Duration = Duration::from_secs(5);
/// A 42 está arquivada; a 50 e a 51, não.
const CONVERSAS: &str = r#"[
    {"id":42,"descricao":"Arquivada","tipo":2,"mensagem_id":105,"mensagens_sem_visualizar":1,"arquivada_em":"2026-11-10T09:00:00.000Z"},
    {"id":50,"descricao":"Equipe","tipo":2,"mensagem_id":200,"mensagens_sem_visualizar":1},
    {"id":51,"descricao":"Família","tipo":2,"mensagem_id":300,"mensagens_sem_visualizar":0}
]"#;

/// O servidor falso: o `/mensagens/novas` e as mensagens de cada conversa que o teste põe, a
/// lista de [`CONVERSAS`] e o arquivar; o resto da ressincronização, vazio.
struct Servidor {
    http: ServidorHttpFalso,
    novas: Arc<Mutex<String>>,
    mensagens: Arc<Mutex<HashMap<String, String>>>,
}

impl Servidor {
    async fn subir() -> Self {
        let http = ServidorHttpFalso::subir().await;
        let novas = Arc::new(Mutex::new("[]".to_string()));
        let mensagens = Arc::new(Mutex::new(HashMap::new()));
        http.despachar({
            let novas = Arc::clone(&novas);
            let mensagens = Arc::clone(&mensagens);
            move |r| match (r.metodo.as_str(), r.caminho()) {
                ("GET", "/api/mensagens/novas") => Some(RespostaFalsa::json(200, &novas.lock().expect("novas"))),
                ("GET", "/api/mensagens") => {
                    let conversa = r.parametro("conversa").unwrap_or_default();
                    let lista = mensagens.lock().expect("mensagens").get(&conversa).cloned();
                    Some(RespostaFalsa::json(200, &lista.unwrap_or_else(|| "[]".to_string())))
                }
                ("GET", "/api/conversas") => Some(RespostaFalsa::json(200, CONVERSAS)),
                ("PATCH", "/api/conversa/arquivada") => Some(RespostaFalsa::json(200, r#"{"id":0,"arquivada":true}"#)),
                _ => sincronizacao_vazia(r),
            }
        });
        Self { http, novas, mensagens }
    }

    /// Mensagem nova de outra pessoa (a 8), não lida, em cada conversa: o `/mensagens/novas` e as
    /// mensagens delas.
    fn mensagem_nova_em(&self, conversas: &[(i64, i64)]) {
        let itens: Vec<String> = conversas
            .iter()
            .map(|(conversa, mensagem)| {
                format!(r#"{{"conversa_id":{conversa},"mensagem_id":{mensagem},"ate":"2026-11-11T12:00:00.000Z"}}"#)
            })
            .collect();
        *self.novas.lock().expect("novas") = format!("[{}]", itens.join(","));
        let mut mensagens = self.mensagens.lock().expect("mensagens");
        for (conversa, mensagem) in conversas {
            mensagens.insert(
                conversa.to_string(),
                format!(
                    r#"[{{"id":{mensagem},"remetente_id":8,"remetente":"Bruno","conversa_id":{conversa},
                        "inserida":"2026-11-11T12:00:00.000Z","visualizada":false,
                        "conteudos":[{{"id":{mensagem},"ordem":1,"tipo":1,"conteudo":"oi"}}]}}]"#
                ),
            );
        }
    }

    /// Quantos `GET /mensagens` da conversa chegaram.
    fn buscas_de(&self, conversa: i64) -> usize {
        self.http
            .recebidas()
            .iter()
            .filter(|r| r.caminho() == "/api/mensagens" && r.parametro("conversa") == Some(conversa.to_string()))
            .count()
    }
}

/// O núcleo com o banco e o socket falso, ainda fora da conta.
fn montar(servidor: &Servidor, socket: &Arc<SocketFalso>) -> Nucleo {
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            abrir_socket: Some(Arc::clone(socket) as Arc<dyn AbrirSocket>),
            banco: Some(Arc::new(Banco::em_memoria().expect("banco"))),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    nucleo
        .servidor()
        .salvar(ServerConfig::a_partir_de(&servidor.http.url("/")).expect("endereço"))
        .expect("servidor salvo");
    nucleo
}

/// Entra na conta da *fixture* e espera o socket conectar (conectar ressincroniza).
async fn entrar(nucleo: &Nucleo, servidor: &Servidor, socket: &Arc<SocketFalso>) -> ConexaoFalsa {
    servidor
        .http
        .responder(RespostaFalsa::json(200, &fixtures::ler("login.json")));
    nucleo
        .autenticacao()
        .entrar("ana.souza", "senha-de-teste")
        .await
        .expect("login aceito");
    // O ciclo da sessão liga o socket.
    let mut conexao = socket.proxima().await;
    let _login_do_socket = conexao.texto().await;
    esperar_o_socket(nucleo.tempo_real(), EstadoConexao::Conectado).await;
    conexao
}

/// Monta, entra e espera a lista de [`CONVERSAS`] da ressincronização da conexão.
async fn na_conta(servidor: &Servidor, socket: &Arc<SocketFalso>) -> (Nucleo, ConexaoFalsa) {
    let nucleo = montar(servidor, socket);
    let conexao = entrar(&nucleo, servidor, socket).await;
    esperar_que("a lista", || nucleo.conversas().atuais().len() == 3).await;
    (nucleo, conexao)
}

async fn esperar_o_socket(cliente: &RealtimeClient, esperado: EstadoConexao) {
    let mut estado = cliente.assinar_estado();
    tokio::time::timeout(PRAZO, estado.wait_for(|e| *e == esperado))
        .await
        .unwrap_or_else(|_| panic!("o socket não chegou a {esperado:?}"))
        .expect("o cliente existe");
}

async fn esperar_que(descricao: &str, condicao: impl Fn() -> bool) {
    let prazo = tokio::time::Instant::now() + PRAZO;
    while !condicao() {
        assert!(tokio::time::Instant::now() < prazo, "não aconteceu em 5 s: {descricao}");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

async fn proximo(avisos: &mut broadcast::Receiver<Aviso>) -> Aviso {
    tokio::time::timeout(PRAZO, avisos.recv())
        .await
        .expect("um aviso em 5 s")
        .expect("o canal dos avisos")
}

/// Nenhum aviso, nem depois de um tempo (a regra roda logo depois do lote).
async fn nenhum(avisos: &mut broadcast::Receiver<Aviso>) {
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(avisos.try_recv(), Err(TryRecvError::Empty));
}

/// Manda o WS 2 (o gatilho das mensagens novas) e espera a busca da conversa.
async fn ws2_e_esperar(servidor: &Servidor, conexao: &ConexaoFalsa, conversa: i64) {
    let antes = servidor.buscas_de(conversa);
    conexao.enviar(r#"{"tipo":2,"titulo":"Bruno","mensagem":"oi"}"#);
    esperar_que("a busca da conversa", || servidor.buscas_de(conversa) > antes).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_mensagem_na_arquivada_nao_avisa_e_a_de_outra_conversa_avisa() {
    let servidor = Servidor::subir().await;
    let socket = SocketFalso::novo();
    // Na ressincronização da conexão: mensagem nova só na arquivada. Assinado antes de entrar,
    // porque esse já é um lote.
    servidor.mensagem_nova_em(&[(42, 105)]);
    let nucleo = montar(&servidor, &socket);
    let mut avisos = nucleo.avisos().assinar();
    let conexao = entrar(&nucleo, &servidor, &socket).await;
    esperar_que("a busca da arquivada", || servidor.buscas_de(42) > 0).await;
    esperar_que("a lista com a arquivada", || nucleo.conversas().atuais().len() == 3).await;
    nenhum(&mut avisos).await;

    // Pelo WS 2: na arquivada e na 50. Só a 50 avisa, com um som só (e, se a 42 tivesse avisado
    // na conexão, o próximo aviso seria o dela).
    servidor.mensagem_nova_em(&[(42, 106), (50, 200)]);
    ws2_e_esperar(&servidor, &conexao, 50).await;
    assert_eq!(proximo(&mut avisos).await, Aviso::Mostrar(vec![50]));
    nenhum(&mut avisos).await;

    // O total do contador: a 50 conta, a arquivada (com 1 não lida) não.
    assert_eq!(total_de_nao_lidas(&nucleo.conversas().atuais()), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_conversa_aberta_com_a_janela_focada_nao_avisa() {
    let servidor = Servidor::subir().await;
    let socket = SocketFalso::novo();
    let (nucleo, conexao) = na_conta(&servidor, &socket).await;
    let mut avisos = nucleo.avisos().assinar();

    nucleo.avisos().definir_em_foco(Some(50));
    servidor.mensagem_nova_em(&[(50, 200), (51, 300)]);
    ws2_e_esperar(&servidor, &conexao, 51).await;
    assert_eq!(proximo(&mut avisos).await, Aviso::Mostrar(vec![51]));

    // A janela sem foco (ou outra conversa): a 50 avisa.
    nucleo.avisos().definir_em_foco(None);
    servidor.mensagem_nova_em(&[(50, 201)]);
    ws2_e_esperar(&servidor, &conexao, 50).await;
    assert_eq!(proximo(&mut avisos).await, Aviso::Mostrar(vec![50]));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn arquivar_fecha_o_aviso_aberto() {
    let servidor = Servidor::subir().await;
    let socket = SocketFalso::novo();
    let (nucleo, conexao) = na_conta(&servidor, &socket).await;
    let mut avisos = nucleo.avisos().assinar();
    servidor.mensagem_nova_em(&[(50, 200)]);
    ws2_e_esperar(&servidor, &conexao, 50).await;
    assert_eq!(proximo(&mut avisos).await, Aviso::Mostrar(vec![50]));

    // A 51 não tinha aviso: arquivar não fecha nada.
    nucleo.conversas().arquivar(51, true).await.expect("arquivou");
    nenhum(&mut avisos).await;
    // A 50 tinha: o aviso fecha, uma vez.
    nucleo.conversas().arquivar(50, true).await.expect("arquivou");
    assert_eq!(proximo(&mut avisos).await, Aviso::Fechar(50));
    nenhum(&mut avisos).await;
    assert_eq!(
        total_de_nao_lidas(&nucleo.conversas().atuais()),
        0,
        "as arquivadas não contam"
    );
}
