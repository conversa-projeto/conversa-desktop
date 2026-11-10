//! O `RealtimeClient` no servidor de desenvolvimento (TODO 1.14), pelo TLS de verdade e com a CA
//! do mkcert: `cargo test -p conversa-rede --test tempo_real_desenvolvimento -- --ignored
//! --nocapture` (uns 6 min).
//!
//! Faz **um** login (o limite de login do nginx vale para a rede inteira no desenvolvimento) com
//! `CONVERSA_LOGIN` e `CONVERSA_SENHA`, de uma conta de teste: a senha nunca vai ao repositório
//! nem ao registro. `CONVERSA_SERVIDOR` troca o endereço (padrão `https://localhost`),
//! `CONVERSA_CONTAINER_API` o container (padrão `api`) e `CONVERSA_OCIOSO_S` a espera parada
//! (padrão 300).
//!
//! 1. conecta e recebe um evento: o tipo 66, que o `PATCH /usuario` com o **mesmo** nome manda a
//!    todas as conexões abertas (nada muda na conta, e nenhuma outra conta recebe mensagem);
//! 2. `docker restart api` derruba o socket: ele reconecta sozinho e volta a receber;
//! 3. parado por 5 min (o nginx fecha a conexão ociosa com 65 s): continua conectado, sem
//!    reconectar, e recebendo;
//!
//! e nunca há dois sockets abertos (contados no abridor, em volta do `Tls` do app).

use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::task::{Context, Poll};
use std::time::Duration;

use conversa_rede::dto::LoginRequisicao;
use conversa_rede::http::{ClienteHttp, ConfigHttp, Method, Requisicao, Url};
use conversa_rede::tempo_real::{AbrindoFluxo, AbrirSocket, ConfigTempoReal, EstadoConexao, EventoSocket, Fluxo};
use conversa_rede::tls::Tls;
use conversa_rede::{AvisoDeSessao, ConversaApi, RealtimeClient, ServerConfig, Token};
use serde_json::json;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::sync::{broadcast, watch};

fn variavel(nome: &str) -> Option<String> {
    std::env::var(nome).ok().filter(|valor| !valor.trim().is_empty())
}

/// O `Tls` do app, contando os sockets abertos (o fluxo conta até ser solto).
struct Contador {
    tls: Tls,
    abertos: Arc<AtomicUsize>,
    maximo: AtomicUsize,
    aberturas: AtomicUsize,
}

impl AbrirSocket for Contador {
    fn abrir<'a>(&'a self, url: &'a Url) -> AbrindoFluxo<'a> {
        Box::pin(async move {
            let fluxo = self.tls.abrir(url).await?;
            let agora = self.abertos.fetch_add(1, Ordering::SeqCst) + 1;
            self.maximo.fetch_max(agora, Ordering::SeqCst);
            self.aberturas.fetch_add(1, Ordering::SeqCst);
            Ok(Box::new(Contado {
                fluxo,
                abertos: Arc::clone(&self.abertos),
            }) as Box<dyn Fluxo>)
        })
    }
}

struct Contado {
    fluxo: Box<dyn Fluxo>,
    abertos: Arc<AtomicUsize>,
}

impl Drop for Contado {
    fn drop(&mut self) {
        self.abertos.fetch_sub(1, Ordering::SeqCst);
    }
}

impl AsyncRead for Contado {
    fn poll_read(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &mut ReadBuf<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.fluxo).poll_read(cx, buf)
    }
}

impl AsyncWrite for Contado {
    fn poll_write(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &[u8]) -> Poll<std::io::Result<usize>> {
        Pin::new(&mut self.fluxo).poll_write(cx, buf)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.fluxo).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.fluxo).poll_shutdown(cx)
    }
}

async fn esperar(cliente: &RealtimeClient, esperado: EstadoConexao, prazo: Duration) {
    let mut estado = cliente.assinar_estado();
    tokio::time::timeout(prazo, estado.wait_for(|e| *e == esperado))
        .await
        .unwrap_or_else(|_| panic!("o estado não chegou a {esperado:?}: está {:?}", cliente.estado()))
        .expect("o cliente existe");
}

/// O `PATCH /usuario` com o mesmo nome: o servidor manda o tipo 66 a todas as conexões abertas.
/// Repete por até 30 s (logo depois do `docker restart`, a API ainda pode estar subindo).
async fn cutucar(http: &ClienteHttp, id: i64, nome: &str) {
    let corpo = json!({ "id": id, "nome": nome });
    for _ in 0..30 {
        let requisicao = Requisicao::api(Method::PATCH, "usuario").json(&corpo).expect("json");
        match http.sem_resposta(requisicao).await {
            Ok(()) => return,
            Err(erro) => {
                println!("o PATCH /usuario não foi ({erro}); de novo em 1 s");
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        }
    }
    panic!("o PATCH /usuario não foi em 30 s");
}

async fn recebe_o_66(eventos: &mut broadcast::Receiver<EventoSocket>, http: &ClienteHttp, id: i64, nome: &str) {
    // O que já estava na fila não conta.
    while eventos.try_recv().is_ok() {}
    cutucar(http, id, nome).await;
    let chegou = tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            match eventos.recv().await {
                Ok(EventoSocket::ContatosAtualizados) => return,
                Ok(outro) => println!("  (outro evento: {outro:?})"),
                Err(broadcast::error::RecvError::Lagged(_)) => {}
                Err(broadcast::error::RecvError::Closed) => panic!("o canal fechou"),
            }
        }
    })
    .await;
    assert!(chegou.is_ok(), "o tipo 66 não chegou pelo socket");
}

#[tokio::test]
#[ignore = "precisa do servidor de desenvolvimento no ar, do Docker e de uma conta de teste (CONVERSA_LOGIN e CONVERSA_SENHA)"]
async fn no_servidor_de_desenvolvimento_reconecta_e_continua_recebendo() {
    let endereco = variavel("CONVERSA_SERVIDOR").unwrap_or_else(|| "https://localhost".into());
    let login = variavel("CONVERSA_LOGIN").expect("CONVERSA_LOGIN: o login de uma conta de teste");
    let senha = variavel("CONVERSA_SENHA").expect("CONVERSA_SENHA: a senha da conta de teste");
    let container = variavel("CONVERSA_CONTAINER_API").unwrap_or_else(|| "api".into());
    let ocioso = variavel("CONVERSA_OCIOSO_S")
        .map(|s| s.parse::<u64>().expect("CONVERSA_OCIOSO_S em segundos"))
        .unwrap_or(300);

    let servidor = ServerConfig::a_partir_de(&endereco).expect("endereço válido");
    let tls = Tls::do_sistema().expect("tls");
    let token = Arc::new(Mutex::new(None::<Token>));
    let sessao = AvisoDeSessao::new();
    let http = ClienteHttp::novo(
        &tls,
        ConfigHttp::default(),
        {
            let api = servidor.api().clone();
            move || Some(api.clone())
        },
        {
            let token = Arc::clone(&token);
            move || token.lock().unwrap_or_else(PoisonError::into_inner).clone()
        },
        sessao.clone(),
    )
    .expect("cliente");
    let api = ConversaApi::new(http.clone());
    let conta = api
        .login(&LoginRequisicao {
            login,
            senha,
            dispositivo_id: None,
        })
        .await
        .expect("login da conta de teste");
    *token.lock().unwrap_or_else(PoisonError::into_inner) = Some(conta.token.clone());
    println!("login de {} (id {})", conta.nome, conta.id);

    let contador = Arc::new(Contador {
        tls,
        abertos: Arc::default(),
        maximo: AtomicUsize::new(0),
        aberturas: AtomicUsize::new(0),
    });
    let (_servidor, assinatura) = watch::channel(Some(servidor));
    let cliente = RealtimeClient::novo(
        tokio::runtime::Handle::current(),
        Arc::clone(&contador) as Arc<dyn AbrirSocket>,
        assinatura,
        sessao,
        ConfigTempoReal::default(),
    );
    // Cada mudança de estado, na ordem (a espera entre as tentativas dura ao menos 1 s).
    let estados = Arc::new(Mutex::new(Vec::new()));
    let mut assinatura_do_estado = cliente.assinar_estado();
    tokio::spawn({
        let estados = Arc::clone(&estados);
        async move {
            while assinatura_do_estado.changed().await.is_ok() {
                let estado = *assinatura_do_estado.borrow_and_update();
                println!("estado: {estado:?}");
                estados.lock().unwrap_or_else(PoisonError::into_inner).push(estado);
            }
        }
    });
    let mut eventos = cliente.assinar();

    // 1. Conecta e recebe.
    cliente.conectar(conta.token.clone());
    esperar(&cliente, EstadoConexao::Conectado, Duration::from_secs(15)).await;
    recebe_o_66(&mut eventos, &http, conta.id, &conta.nome).await;
    println!("1. conectado e recebendo");

    // 2. `docker restart api`: cai, reconecta sozinho e volta a receber.
    estados.lock().unwrap_or_else(PoisonError::into_inner).clear();
    let reinicio = tokio::task::spawn_blocking(move || {
        std::process::Command::new("docker")
            .args(["restart", &container])
            .status()
    })
    .await
    .expect("a tarefa do docker")
    .expect("docker no PATH");
    assert!(reinicio.success(), "docker restart: {reinicio}");
    esperar(&cliente, EstadoConexao::Conectado, Duration::from_secs(90)).await;
    let depois_do_reinicio = estados.lock().unwrap_or_else(PoisonError::into_inner).clone();
    assert!(
        depois_do_reinicio.contains(&EstadoConexao::Aguardando),
        "o socket não caiu com o reinício: {depois_do_reinicio:?}"
    );
    recebe_o_66(&mut eventos, &http, conta.id, &conta.nome).await;
    println!(
        "2. reconectou depois do docker restart ({} aberturas até agora)",
        contador.aberturas.load(Ordering::SeqCst)
    );

    // 3. Parado: continua conectado (os pings de 20 s seguram o nginx) e recebendo.
    estados.lock().unwrap_or_else(PoisonError::into_inner).clear();
    let aberturas = contador.aberturas.load(Ordering::SeqCst);
    println!("3. parado por {ocioso} s…");
    tokio::time::sleep(Duration::from_secs(ocioso)).await;
    assert_eq!(cliente.estado(), EstadoConexao::Conectado);
    assert_eq!(
        *estados.lock().unwrap_or_else(PoisonError::into_inner),
        Vec::<EstadoConexao>::new(),
        "o estado mudou enquanto estava parado"
    );
    assert_eq!(
        contador.aberturas.load(Ordering::SeqCst),
        aberturas,
        "reabriu enquanto estava parado"
    );
    recebe_o_66(&mut eventos, &http, conta.id, &conta.nome).await;
    println!("3. continua recebendo depois de {ocioso} s parado");

    assert_eq!(contador.maximo.load(Ordering::SeqCst), 1, "nunca dois sockets abertos");
    cliente.desconectar();
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(contador.abertos.load(Ordering::SeqCst), 0, "desligar fecha o socket");
}
