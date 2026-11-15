//! Teste da 2.7 (`TODO.md`, FC-205, CON-13): a lista em tempo real.
//! - o ciclo da sessão liga o socket com o token de cada sessão (a do login e a guardada, ao abrir)
//!   e o desliga no fim; outro token reabre a conexão;
//! - com o banco, a ressincronização da conexão e o WS 40 trazem a lista de novo, e quem não veio
//!   sai dela;
//! - o contorno da S43 (doc 08): o foco da janela recarrega a lista, mas não duas vezes seguidas, e
//!   a recarga periódica só sai com a janela visível; sem sessão, nada.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use conversa_banco::Banco;
use conversa_dados::{ConfigDaRecarga, ConfigDoNucleo, Nucleo};
use conversa_modelo::Segredo;
use conversa_modelo::conversa::Conversa;
use conversa_modelo::sessao::Sessao;
use conversa_rede::ServerConfig;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, EstadoConexao};
use conversa_sessao::{Cifrador, ErroCifra, SessaoStore};
use conversa_testes::{ConexaoFalsa, RespostaFalsa, ServidorHttpFalso, SocketFalso, sincronizacao_vazia};

const PRAZO: Duration = Duration::from_secs(5);
/// Quanto esperar para ter certeza de que algo **não** aconteceu.
const NADA_ACONTECE: Duration = Duration::from_millis(400);

/// Cifrador de mentira para o cofre da sessão guardada.
struct CifradorFalso;

impl Cifrador for CifradorFalso {
    fn cifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        Ok(dados.iter().map(|b| b ^ 0x5A).collect())
    }

    fn decifrar(&self, dados: &[u8]) -> Result<Vec<u8>, ErroCifra> {
        self.cifrar(dados)
    }
}

/// Uma sessão da Ana com o `token` dado (sem `exp`: não vence pelo relógio).
fn sessao(token: &str) -> Sessao {
    Sessao {
        token: Segredo::new(token.to_string()),
        usuario_id: 7,
        nome: "Ana Souza".into(),
        email: None,
        telefone: None,
        avatar_identificador: None,
        dispositivo_id: Some(12),
    }
}

/// O login do socket com o `token` (doc 01 §6.2).
fn login_do_socket(token: &str) -> String {
    format!(r#"{{"tipo":1,"token":"{token}"}}"#)
}

/// O servidor falso com a lista de conversas que o teste troca no meio (o resto da
/// ressincronização volta vazio).
struct Servidor {
    http: ServidorHttpFalso,
    conversas: Arc<Mutex<String>>,
}

impl Servidor {
    async fn subir(conversas: &str) -> Self {
        let http = ServidorHttpFalso::subir().await;
        let lista = Arc::new(Mutex::new(conversas.to_string()));
        http.despachar({
            let lista = Arc::clone(&lista);
            move |r| {
                if r.metodo == "GET" && r.caminho() == "/api/conversas" {
                    let corpo = lista.lock().expect("lista").clone();
                    return Some(RespostaFalsa::json(200, &corpo));
                }
                sincronizacao_vazia(r)
            }
        });
        Self { http, conversas: lista }
    }

    fn trocar_a_lista(&self, conversas: &str) {
        *self.conversas.lock().expect("lista") = conversas.to_string();
    }

    fn pedidos_da_lista(&self) -> usize {
        self.http.recebidas_em("GET", "/api/conversas").len()
    }

    async fn esperar_pedidos_da_lista(&self, quantos: usize) {
        esperar_que(&format!("{quantos} pedido(s) da lista"), || {
            self.pedidos_da_lista() >= quantos
        })
        .await;
    }
}

#[derive(Default)]
struct Opcoes {
    socket: Option<Arc<SocketFalso>>,
    banco: Option<Arc<Banco>>,
    cofre: Option<Arc<SessaoStore>>,
    recarga: ConfigDaRecarga,
}

fn montar(servidor: &Servidor, opcoes: Opcoes) -> Nucleo {
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            abrir_socket: opcoes.socket.map(|s| s as Arc<dyn AbrirSocket>),
            banco: opcoes.banco,
            sessao: opcoes.cofre,
            recarga: opcoes.recarga,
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

/// Sem a recarga periódica no meio do teste (só o foco).
fn so_o_foco(foco_minimo: Duration) -> ConfigDaRecarga {
    ConfigDaRecarga {
        a_cada: Duration::from_secs(3600),
        foco_minimo,
    }
}

async fn esperar_que(descricao: &str, condicao: impl Fn() -> bool) {
    let prazo = tokio::time::Instant::now() + PRAZO;
    while !condicao() {
        assert!(tokio::time::Instant::now() < prazo, "não aconteceu em 5 s: {descricao}");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

async fn esperar_o_socket(nucleo: &Nucleo, esperado: EstadoConexao) {
    let mut estado = nucleo.tempo_real().assinar_estado();
    tokio::time::timeout(PRAZO, estado.wait_for(|e| *e == esperado))
        .await
        .unwrap_or_else(|_| panic!("o socket não chegou a {esperado:?}"))
        .expect("o cliente existe");
}

/// A próxima conexão do socket falso, com o login dela conferido.
async fn conexao_com(socket: &SocketFalso, token: &str) -> ConexaoFalsa {
    let mut conexao = socket.proxima().await;
    assert_eq!(
        conexao.texto().await,
        login_do_socket(token),
        "o login do socket leva o token da sessão"
    );
    conexao
}

/// As descrições da lista, em ordem de id.
fn descricoes(nucleo: &Nucleo) -> Vec<(i64, String)> {
    let mut lista: Vec<(i64, String)> = nucleo
        .conversas()
        .atuais()
        .into_iter()
        .map(|c: Conversa| (c.id, c.descricao.unwrap_or_default()))
        .collect();
    lista.sort();
    lista
}

const DUAS: &str = r#"[{"id":42,"descricao":"Equipe","tipo":2,"mensagens_sem_visualizar":0},
                       {"id":50,"descricao":"Família","tipo":2,"mensagens_sem_visualizar":1}]"#;
const UMA_RENOMEADA: &str = r#"[{"id":42,"descricao":"Equipe nova","tipo":2,"mensagens_sem_visualizar":0}]"#;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_sessao_liga_o_socket_com_o_token_outro_token_reabre_e_o_fim_desliga() {
    let servidor = Servidor::subir("[]").await;
    let socket = SocketFalso::novo();
    let nucleo = montar(
        &servidor,
        Opcoes {
            socket: Some(Arc::clone(&socket)),
            ..Opcoes::default()
        },
    );
    let mut usuario = nucleo.usuario();

    // Sem sessão, o socket fica fechado.
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(socket.pedidas(), 0);
    assert_eq!(*usuario.borrow_and_update(), None);

    // O login: o socket abre com o token dele, e o usuário da sessão aparece.
    nucleo.sessao().salvar(sessao("tok-a")).await;
    let mut primeira = conexao_com(&socket, "tok-a").await;
    esperar_o_socket(&nucleo, EstadoConexao::Conectado).await;
    tokio::time::timeout(PRAZO, usuario.wait_for(|u| *u == Some(7)))
        .await
        .expect("o usuário da sessão")
        .expect("o estado existe");

    // A mesma sessão salva de novo não reabre; outro token reabre (o servidor não aceita outro
    // login na mesma conexão).
    nucleo.sessao().salvar(sessao("tok-a")).await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(socket.pedidas(), 1, "o mesmo token não reabre");
    nucleo.sessao().salvar(sessao("tok-b")).await;
    assert!(primeira.fim().await.is_some(), "a conexão do token antigo fecha");
    let mut segunda = conexao_com(&socket, "tok-b").await;
    esperar_o_socket(&nucleo, EstadoConexao::Conectado).await;

    // O fim da sessão desliga, e o socket não volta sozinho.
    nucleo.sair_da_conta().await;
    assert_eq!(nucleo.tempo_real().estado(), EstadoConexao::Desconectado);
    assert!(segunda.fim().await.is_some());
    tokio::time::timeout(PRAZO, usuario.wait_for(Option::is_none))
        .await
        .expect("o usuário sai com a sessão")
        .expect("o estado existe");
    tokio::time::sleep(NADA_ACONTECE).await;
    assert_eq!(socket.pedidas(), 2, "sem sessão, o socket fica fechado");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_sessao_guardada_liga_o_socket_e_o_40_traz_a_lista_de_novo() {
    let servidor = Servidor::subir(DUAS).await;
    let socket = SocketFalso::novo();
    let pasta = tempfile::tempdir().expect("pasta");
    let cofre = Arc::new(SessaoStore::novo(pasta.path().join("sessao.dat"), CifradorFalso));
    cofre.salvar(&sessao("tok-guardado")).expect("sessão guardada");
    let nucleo = montar(
        &servidor,
        Opcoes {
            socket: Some(Arc::clone(&socket)),
            banco: Some(Arc::new(Banco::em_memoria().expect("banco"))),
            cofre: Some(cofre),
            recarga: so_o_foco(Duration::from_secs(10)),
        },
    );
    assert!(
        nucleo.sincronizacao().is_some(),
        "com o banco, a sincronização vem junto"
    );

    // Ao abrir com a sessão guardada, o socket liga sozinho, e a conexão ressincroniza: a lista
    // chega pelo banco.
    let conexao = conexao_com(&socket, "tok-guardado").await;
    esperar_o_socket(&nucleo, EstadoConexao::Conectado).await;
    esperar_que("a lista da ressincronização", || descricoes(&nucleo).len() == 2).await;
    assert_eq!(
        descricoes(&nucleo),
        [(42, "Equipe".to_string()), (50, "Família".to_string())]
    );
    let pedidos = servidor.pedidos_da_lista();

    // O WS 40 (alguém mexeu numa conversa minha): a lista vem de novo, e a 50, que não veio, sai.
    servidor.trocar_a_lista(UMA_RENOMEADA);
    conexao.enviar(r#"{"tipo":40,"conversa_id":42,"usuario_id":8}"#);
    servidor.esperar_pedidos_da_lista(pedidos + 1).await;
    esperar_que("a lista nova", || {
        descricoes(&nucleo) == [(42, "Equipe nova".to_string())]
    })
    .await;

    // O fim da sessão apaga a lista com o resto.
    nucleo.sair_da_conta().await;
    assert!(nucleo.conversas().atuais().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn focar_a_janela_recarrega_a_lista_mas_nao_duas_vezes_seguidas() {
    let servidor = Servidor::subir(DUAS).await;
    let nucleo = montar(
        &servidor,
        Opcoes {
            recarga: so_o_foco(Duration::from_millis(600)),
            ..Opcoes::default()
        },
    );

    // Sem sessão (a tela do login), o foco não pede nada.
    nucleo.janela_focada();
    tokio::time::sleep(NADA_ACONTECE).await;
    assert_eq!(servidor.pedidos_da_lista(), 0);

    nucleo.sessao().salvar(sessao("tok-a")).await;
    nucleo.janela_focada();
    servidor.esperar_pedidos_da_lista(1).await;
    esperar_que("a lista", || descricoes(&nucleo).len() == 2).await;

    // Trocar de janela várias vezes seguidas não repete o pedido.
    nucleo.janela_focada();
    nucleo.janela_focada();
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(servidor.pedidos_da_lista(), 1);

    // Passado o mínimo, o foco recarrega de novo, sem aviso: a lista só muda.
    servidor.trocar_a_lista(UMA_RENOMEADA);
    tokio::time::sleep(Duration::from_millis(600)).await;
    nucleo.janela_focada();
    servidor.esperar_pedidos_da_lista(2).await;
    esperar_que("a lista nova", || {
        descricoes(&nucleo) == [(42, "Equipe nova".to_string())]
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_recarga_periodica_so_sai_com_sessao_e_a_janela_visivel() {
    let servidor = Servidor::subir(DUAS).await;
    let nucleo = montar(
        &servidor,
        Opcoes {
            recarga: ConfigDaRecarga {
                a_cada: Duration::from_millis(100),
                foco_minimo: Duration::from_secs(10),
            },
            ..Opcoes::default()
        },
    );

    // Sem sessão, nada.
    tokio::time::sleep(NADA_ACONTECE).await;
    assert_eq!(servidor.pedidos_da_lista(), 0);

    // Com a sessão e a janela à mostra, de tanto em tanto.
    nucleo.sessao().salvar(sessao("tok-a")).await;
    servidor.esperar_pedidos_da_lista(2).await;

    // Escondida (na bandeja, 2.19), para; a que estava saindo termina.
    nucleo.definir_janela_visivel(false);
    tokio::time::sleep(Duration::from_millis(150)).await;
    let escondida = servidor.pedidos_da_lista();
    tokio::time::sleep(NADA_ACONTECE).await;
    assert_eq!(
        servidor.pedidos_da_lista(),
        escondida,
        "escondida, a lista não vem de novo"
    );

    // À mostra de novo, volta.
    nucleo.definir_janela_visivel(true);
    servidor.esperar_pedidos_da_lista(escondida + 2).await;
}

/// Escondida, o relógio da recarga nem anda (TODO Q.5, FC-959): a volta da janela não traz a
/// recarga que o relógio teria dado no meio, e a próxima periódica sai um período inteiro depois da
/// volta. Antes, o relógio seguia tiquetaqueando escondido (só não pedia), e a primeira recarga
/// depois da volta saía no tique seguinte do relógio velho.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn escondida_o_relogio_da_recarga_para_e_a_volta_comeca_um_periodo_novo() {
    const PERIODO: Duration = Duration::from_secs(1);
    let servidor = Servidor::subir(DUAS).await;
    let nucleo = montar(
        &servidor,
        Opcoes {
            recarga: ConfigDaRecarga {
                a_cada: PERIODO,
                foco_minimo: Duration::from_secs(10),
            },
            ..Opcoes::default()
        },
    );
    nucleo.sessao().salvar(sessao("tok-a")).await;
    tokio::time::sleep(Duration::from_millis(300)).await;

    // Logo depois de uma recarga periódica, a janela vai para a bandeja por um período e meio.
    let antes = servidor.pedidos_da_lista();
    servidor.esperar_pedidos_da_lista(antes + 1).await;
    nucleo.definir_janela_visivel(false);
    tokio::time::sleep(PERIODO + PERIODO / 2).await;
    assert_eq!(servidor.pedidos_da_lista(), antes + 1, "escondida, nada");

    // A volta: o relógio velho daria a recarga meio período depois; o novo, um período inteiro.
    nucleo.definir_janela_visivel(true);
    tokio::time::sleep(PERIODO * 3 / 4).await;
    assert_eq!(
        servidor.pedidos_da_lista(),
        antes + 1,
        "o relógio recomeça na volta: nada antes de um período"
    );
    servidor.esperar_pedidos_da_lista(antes + 2).await;
}
