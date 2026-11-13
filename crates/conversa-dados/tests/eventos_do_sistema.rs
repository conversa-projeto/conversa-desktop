//! Os eventos do sistema no núcleo (TODO 1.18, FC-116; DSK-24): o `SistemaFalso` do
//! `conversa-testes` no lugar do Windows e o socket falso no lugar do servidor. Retomar e a rede
//! voltar reabrem o socket na hora (sem esperar o *backoff*), o desbloqueio reabre só fora do ar, e
//! cada evento vai ao registro com a reação.
//!
//! Cada teste começa pela captura do registro e roda numa thread só (o aviso do
//! `RegistroCapturado`). O desbloqueio que ressincroniza, com o `SyncManager`, está no
//! `tests/sincronizacao.rs`. Desde a 2.16 o núcleo ouve os eventos por dois: a reação do socket e o
//! uso do app (o bloqueio na minha presença, no `tests/minha_presenca.rs`).
//!
//! Aqui o socket é ligado à mão, sem sessão: a regra D14 (2.17) não vale. Com ela, o
//! `tests/regra_d14.rs`.

use std::sync::Arc;
use std::time::{Duration, Instant};

use conversa_dados::{ConfigDoNucleo, Nucleo, reagir_ao_sistema};
use conversa_modelo::sistema::EventoDoSistema;
use conversa_rede::http::ConfigHttp;
use conversa_rede::tempo_real::{AbrirSocket, ConfigTempoReal, EstadoConexao};
use conversa_rede::{RealtimeClient, ServerConfig, Token};
use conversa_testes::{ConexaoFalsa, RegistroCapturado, SistemaFalso, SocketFalso};

const LOGIN: &str = r#"{"tipo":1,"token":"tok-da-sessao"}"#;
/// O *backoff* dos testes: bem mais que o prazo de cada um (a reconexão "na hora" não o espera).
const BACKOFF: Duration = Duration::from_secs(60);
/// O bastante para uma reação que não devia acontecer aparecer.
const UM_TEMPO: Duration = Duration::from_millis(300);

fn nucleo(socket: &Arc<SocketFalso>) -> Nucleo {
    let nucleo = Nucleo::montar(
        tokio::runtime::Handle::current(),
        ConfigDoNucleo {
            http: ConfigHttp {
                repetir_apos: Vec::new(),
                ..ConfigHttp::default()
            },
            tempo_real: ConfigTempoReal {
                espera: |_| BACKOFF,
                ..ConfigTempoReal::default()
            },
            abrir_socket: Some(Arc::clone(socket) as Arc<dyn AbrirSocket>),
            ..ConfigDoNucleo::default()
        },
    )
    .expect("núcleo");
    nucleo
        .servidor()
        .salvar(ServerConfig::a_partir_de("um.teste").expect("endereço"))
        .expect("salva");
    nucleo
}

async fn esperar(cliente: &RealtimeClient, esperado: EstadoConexao) {
    let mut estado = cliente.assinar_estado();
    tokio::time::timeout(Duration::from_secs(5), estado.wait_for(|e| *e == esperado))
        .await
        .unwrap_or_else(|_| panic!("o estado não chegou a {esperado:?}"))
        .expect("o cliente existe");
}

/// Conecta e espera o `Conectado`.
async fn conectado(nucleo: &Nucleo, socket: &SocketFalso) -> ConexaoFalsa {
    nucleo.tempo_real().conectar(Token::new("tok-da-sessao"));
    let mut conexao = socket.proxima().await;
    assert_eq!(conexao.texto().await, LOGIN);
    esperar(nucleo.tempo_real(), EstadoConexao::Conectado).await;
    conexao
}

/// A próxima conexão, que tem de chegar bem antes do *backoff*.
async fn reabriu_na_hora(socket: &SocketFalso) -> ConexaoFalsa {
    let inicio = Instant::now();
    let mut conexao = socket.proxima().await;
    assert!(
        inicio.elapsed() < Duration::from_secs(2),
        "esperou: {:?}",
        inicio.elapsed()
    );
    assert_eq!(conexao.texto().await, LOGIN);
    conexao
}

async fn ate_que(o_que: &str, condicao: impl Fn() -> bool) {
    let inicio = Instant::now();
    while !condicao() {
        assert!(inicio.elapsed() < Duration::from_secs(5), "não aconteceu: {o_que}");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

/// As linhas "evento do sistema" do registro, todas no nível `INFO`: cada evento é um marco do dia
/// no registro (o arquivo guarda o `DEBUG` do app para cima; o `TRACE` nem chega lá).
fn eventos_no_registro(captura: &RegistroCapturado) -> Vec<String> {
    let linhas = captura.com("evento do sistema");
    let fora_do_nivel: Vec<_> = linhas
        .iter()
        .filter(|linha| !linha.starts_with("INFO conversa_dados::sistema:"))
        .collect();
    assert!(fora_do_nivel.is_empty(), "fora do INFO: {fora_do_nivel:?}");
    linhas
}

#[tokio::test]
async fn retomar_reabre_o_socket_na_hora_mesmo_parecendo_aberto() {
    let (captura, _guarda) = RegistroCapturado::instalar();
    let socket = SocketFalso::novo();
    let nucleo = nucleo(&socket);
    let mut antes = conectado(&nucleo, &socket).await;
    let sistema = SistemaFalso::novo();
    nucleo.ouvir_o_sistema(sistema.assinar());

    assert_eq!(
        sistema.acontecer(EventoDoSistema::Retomou),
        2,
        "o núcleo ouvia: a reação do socket e o uso do app (o bloqueio, 2.16)"
    );
    let _depois = reabriu_na_hora(&socket).await;
    esperar(nucleo.tempo_real(), EstadoConexao::Conectado).await;
    let _ = antes.fim().await;
    assert_eq!(socket.maximo_de_abertas(), 1, "o de antes fechou: nunca dois abertos");

    let linhas = eventos_no_registro(&captura);
    assert_eq!(linhas.len(), 1, "{linhas:?}");
    assert!(
        linhas[0].starts_with("INFO conversa_dados::sistema:")
            && linhas[0].contains("evento=retomou")
            && linhas[0].contains("reacao=reconectar agora")
            && linhas[0].contains("socket=Conectado"),
        "{linhas:?}"
    );
}

#[tokio::test]
async fn a_rede_voltar_nao_espera_o_backoff() {
    let (captura, _guarda) = RegistroCapturado::instalar();
    let socket = SocketFalso::novo();
    let nucleo = nucleo(&socket);
    let conexao = conectado(&nucleo, &socket).await;
    let sistema = SistemaFalso::novo();
    nucleo.ouvir_o_sistema(sistema.assinar());

    sistema.acontecer(EventoDoSistema::RedeCaiu);
    conexao.cair();
    esperar(nucleo.tempo_real(), EstadoConexao::Aguardando).await;
    assert!(socket.ja_chegou().await.is_none(), "esperando o backoff de 60 s");

    sistema.acontecer(EventoDoSistema::RedeVoltou);
    let _nova = reabriu_na_hora(&socket).await;
    esperar(nucleo.tempo_real(), EstadoConexao::Conectado).await;

    let linhas = eventos_no_registro(&captura);
    assert_eq!(linhas.len(), 2, "{linhas:?}");
    assert!(linhas[0].contains("evento=rede caiu") && linhas[0].contains("reacao=nenhuma"));
    assert!(
        linhas[1].contains("evento=rede voltou") && linhas[1].contains("reacao=reconectar agora"),
        "{linhas:?}"
    );
}

#[tokio::test]
async fn desbloquear_com_o_socket_aberto_nao_reabre_e_fora_do_ar_reabre() {
    let (captura, _guarda) = RegistroCapturado::instalar();
    let socket = SocketFalso::novo();
    let nucleo = nucleo(&socket);
    let conexao = conectado(&nucleo, &socket).await;
    let sistema = SistemaFalso::novo();
    nucleo.ouvir_o_sistema(sistema.assinar());

    sistema.acontecer(EventoDoSistema::SessaoBloqueada);
    sistema.acontecer(EventoDoSistema::SessaoDesbloqueada);
    tokio::time::sleep(UM_TEMPO).await;
    assert!(socket.ja_chegou().await.is_none(), "aberto: só ressincroniza");
    assert_eq!(socket.pedidas(), 1);
    assert_eq!(nucleo.tempo_real().estado(), EstadoConexao::Conectado);

    conexao.cair();
    esperar(nucleo.tempo_real(), EstadoConexao::Aguardando).await;
    sistema.acontecer(EventoDoSistema::SessaoBloqueada);
    sistema.acontecer(EventoDoSistema::SessaoDesbloqueada);
    let _nova = reabriu_na_hora(&socket).await;

    let linhas = eventos_no_registro(&captura);
    assert_eq!(linhas.len(), 4, "{linhas:?}");
    assert!(
        linhas[1].contains("evento=sessão desbloqueada") && linhas[1].contains("reacao=ressincronizar"),
        "{linhas:?}"
    );
    assert!(
        linhas[3].contains("evento=sessão desbloqueada")
            && linhas[3].contains("reacao=reconectar agora")
            && linhas[3].contains("socket=Aguardando"),
        "{linhas:?}"
    );
}

#[tokio::test]
async fn suspender_bloquear_e_a_rede_cair_so_vao_ao_registro() {
    let (captura, _guarda) = RegistroCapturado::instalar();
    let socket = SocketFalso::novo();
    let nucleo = nucleo(&socket);
    let _conexao = conectado(&nucleo, &socket).await;
    let sistema = SistemaFalso::novo();
    nucleo.ouvir_o_sistema(sistema.assinar());

    for evento in [
        EventoDoSistema::Suspendeu,
        EventoDoSistema::SessaoBloqueada,
        EventoDoSistema::RedeCaiu,
    ] {
        sistema.acontecer(evento);
    }
    tokio::time::sleep(UM_TEMPO).await;
    assert!(socket.ja_chegou().await.is_none());
    assert_eq!(
        nucleo.tempo_real().estado(),
        EstadoConexao::Conectado,
        "sem sessão (o socket ligado à mão), a regra D14 não vale"
    );

    let linhas = eventos_no_registro(&captura);
    assert_eq!(linhas.len(), 3, "{linhas:?}");
    for (linha, nome) in linhas.iter().zip(["suspendeu", "sessão bloqueada", "rede caiu"]) {
        assert!(
            linha.contains(&format!("evento={nome}")) && linha.contains("reacao=nenhuma"),
            "{linha}"
        );
    }
}

#[tokio::test]
async fn sem_sessao_reabrir_nao_abre_nada() {
    let (captura, _guarda) = RegistroCapturado::instalar();
    let socket = SocketFalso::novo();
    let nucleo = nucleo(&socket);
    let sistema = SistemaFalso::novo();
    nucleo.ouvir_o_sistema(sistema.assinar());

    sistema.acontecer(EventoDoSistema::Retomou);
    sistema.acontecer(EventoDoSistema::RedeVoltou);
    sistema.acontecer(EventoDoSistema::SessaoDesbloqueada);
    tokio::time::sleep(UM_TEMPO).await;
    assert_eq!(socket.pedidas(), 0, "sem token, nenhum socket");
    assert_eq!(nucleo.tempo_real().estado(), EstadoConexao::Desconectado);
    assert_eq!(eventos_no_registro(&captura).len(), 3);
}

#[tokio::test]
async fn eventos_perdidos_reabrem_o_socket() {
    let (captura, _guarda) = RegistroCapturado::instalar();
    let socket = SocketFalso::novo();
    let nucleo = nucleo(&socket);
    let _conexao = conectado(&nucleo, &socket).await;
    let sistema = SistemaFalso::novo();
    nucleo.ouvir_o_sistema(sistema.assinar());

    // Numa thread só, a tarefa do núcleo não roda enquanto o teste não espera: a fila enche.
    for _ in 0..SistemaFalso::CAPACIDADE + 8 {
        sistema.acontecer(EventoDoSistema::SessaoBloqueada);
    }
    let _nova = reabriu_na_hora(&socket).await;
    assert_eq!(captura.com("perdeu eventos do sistema").len(), 1);
    assert!(
        captura.com("perdeu eventos do sistema")[0].contains("perdidos=8"),
        "{:?}",
        captura.com("perdeu eventos do sistema")
    );
}

#[tokio::test]
async fn ouvir_de_novo_troca_a_fonte_e_o_nucleo_largado_para_de_ouvir() {
    let (_captura, _guarda) = RegistroCapturado::instalar();
    let socket = SocketFalso::novo();
    let nucleo = nucleo(&socket);
    let um = SistemaFalso::novo();
    nucleo.ouvir_o_sistema(um.assinar());
    assert_eq!(um.assinantes(), 2, "a reação do socket e o uso do app");

    let outro = SistemaFalso::novo();
    nucleo.ouvir_o_sistema(outro.assinar());
    ate_que("as tarefas antigas largarem o canal", || um.assinantes() == 0).await;
    assert_eq!(outro.assinantes(), 2);

    drop(nucleo);
    ate_que("o núcleo largado largar o canal", || outro.assinantes() == 0).await;
}

#[tokio::test]
async fn o_canal_fechado_encerra_a_tarefa() {
    let (_captura, _guarda) = RegistroCapturado::instalar();
    let socket = SocketFalso::novo();
    let nucleo = nucleo(&socket);
    let sistema = SistemaFalso::novo();
    let tarefa = reagir_ao_sistema(
        &tokio::runtime::Handle::current(),
        sistema.assinar(),
        nucleo.tempo_real().clone(),
        None,
        None,
    );
    drop(sistema);
    tokio::time::timeout(Duration::from_secs(2), tarefa)
        .await
        .expect("a tarefa acabou")
        .expect("sem pânico");
}
