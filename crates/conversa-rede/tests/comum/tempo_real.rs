//! O cenário dos testes do `RealtimeClient` (`tempo_real.rs` e `tempo_real_registro.rs`): o
//! cliente de verdade sobre o socket falso do `conversa-testes`, com o servidor num `watch`, e os
//! auxiliares de espera.

use std::sync::Arc;
use std::time::Duration;

use conversa_rede::tempo_real::{AbrirSocket, ConfigTempoReal, EstadoConexao, EventoSocket, RealtimeClient};
use conversa_rede::{AvisoDeSessao, ServerConfig};
use conversa_testes::SocketFalso;
use tokio::sync::{broadcast, watch};

pub const PRAZO: Duration = Duration::from_secs(5);

pub fn config(texto: &str) -> ServerConfig {
    ServerConfig::a_partir_de(texto).expect("endereço válido")
}

/// As esperas curtas do `RealtimeClientTest.kt` (50 ms).
pub fn rapido() -> ConfigTempoReal {
    ConfigTempoReal {
        espera: |_| Duration::from_millis(50),
        ..ConfigTempoReal::default()
    }
}

pub struct Montado {
    pub cliente: RealtimeClient,
    pub servidor: watch::Sender<Option<ServerConfig>>,
    pub sessao: AvisoDeSessao,
    pub socket: Arc<SocketFalso>,
}

pub fn montar(config_do_cliente: ConfigTempoReal) -> Montado {
    let socket = SocketFalso::novo();
    let (servidor, assinatura) = watch::channel(Some(config("conversa.teste")));
    let sessao = AvisoDeSessao::new();
    let cliente = RealtimeClient::novo(
        tokio::runtime::Handle::current(),
        Arc::clone(&socket) as Arc<dyn AbrirSocket>,
        assinatura,
        sessao.clone(),
        config_do_cliente,
    );
    Montado {
        cliente,
        servidor,
        sessao,
        socket,
    }
}

pub async fn esperar_por(cliente: &RealtimeClient, esperado: EstadoConexao, prazo: Duration) {
    let mut estado = cliente.assinar_estado();
    tokio::time::timeout(prazo, estado.wait_for(|e| *e == esperado))
        .await
        .unwrap_or_else(|_| panic!("o estado não chegou a {esperado:?}: está {:?}", cliente.estado()))
        .expect("o cliente existe");
}

pub async fn esperar(cliente: &RealtimeClient, esperado: EstadoConexao) {
    esperar_por(cliente, esperado, PRAZO).await;
}

pub async fn proximo(eventos: &mut broadcast::Receiver<EventoSocket>) -> EventoSocket {
    tokio::time::timeout(PRAZO, eventos.recv())
        .await
        .expect("nenhum evento chegou")
        .expect("o canal está aberto")
}

pub fn login(token: &str) -> String {
    format!(r#"{{"tipo":1,"token":"{token}"}}"#)
}
